//! Shape loading: a film's `.ALL` archive or the game's `RES` files into decoded models.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::anchor::AnchorPoint;
use crate::contracts::{SodModelIr, SodVertex};
use crate::link::{LinkError, shape_chunks};
use crate::sod::{
    AngleBank, DecodeMode, ShadeLight, SodError, SodStopReason, decode_sod_lit, decode_sod_painted,
    decode_sod_posed, decode_sod_sealed, pose_joints,
};
use crate::sprite::SpriteImage;
use crate::vfs::{ResRegions, VfsError};

/// Most pixels all sprite images of one decoded shape source may hold together: a resource
/// guard for untrusted archives so many small blank span grids cannot multiply into gigabytes.
/// Frames past the cap are left absent, as for a missing chunk.
const MAX_ARCHIVE_SPRITE_PIXELS: usize = 1 << 24;

/// Most bytes the vertices, indices and sprite frame ids of all shapes of one source may retain
/// together: a resource guard, not a format limit.
///
/// Every `stuntisl/RES` shape decoded together through `decode_res_shapes` (the 21 files, no
/// anchor table) retains 35,471,788 bytes, so `1 << 29` is the smallest power of two with an
/// 8x margin.
const MAX_ARCHIVE_RETAINED_BYTES: usize = 1 << 29;

/// Where a scene's shapes come from.
#[derive(Clone, Copy, Debug)]
pub enum ShapeSource<'a> {
    /// `.ALL` archive bytes carrying the `MODEL_%04X.SOD` shapes.
    Archive(&'a [u8]),
    /// The game's `RES` files, split, read as [`decode_res_shapes`] reads them; files without
    /// shapes are ignored.
    Res(&'a [ResRegions<'a>]),
    /// The shapes of a `.ALL` archive whose ids `ids` holds; stand-ins draw every other one.
    Custom {
        /// The archive's bytes.
        archive: &'a [u8],
        /// The shape ids to decode.
        ids: &'a HashSet<u16>,
    },
}

/// A `MODEL_*.SOD` chunk that could not be decoded at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedChunk {
    /// Archive entry name, e.g. `MODEL_0042.SOD`; a `RES` item is named as its chunk would be.
    pub name: String,
    /// The decode failure.
    pub error: SodError,
}

/// Shapes decoded from one [`ShapeSource`].
#[derive(Debug, Clone, Default)]
pub struct ArchiveShapes {
    /// Decoded models keyed by the resource ID in their chunk name.
    ///
    /// A shape that stopped at an unrecognized opcode is still here: its
    /// [`crate::contracts::SodModelIr::decode`] record carries the stop, so partiality
    /// travels with the shape rather than as a parallel list.
    pub shapes: HashMap<u16, SodModelIr>,
    /// Chunks that failed to decode.
    pub skipped: Vec<SkippedChunk>,
    /// Streams of the shapes that run `OP_TAP`, kept only when anchors were supplied. A tapped
    /// point depends on where the shape is placed, so the world decodes these again per
    /// placement ([`crate::world::WorldInputs::anchored_shapes`]).
    pub anchored: HashMap<u16, Vec<u8>>,
    /// The image frames the shapes' sprites name (`OP_ANIMATE`), keyed by resource id; a
    /// frame the source lacks, or whose chunk is not an image, is absent.
    pub images: HashMap<u16, SpriteImage>,
    /// The chunk name and stream of every shape that decoded without `OP_TAP`, so a scene
    /// can decode an actor's shape again under its own light ([`RelitShapes`]).
    pub streams: HashMap<u16, (String, Vec<u8>)>,
}

/// The streams of the shapes actors draw, decoded again under each actor's own light and
/// angle bank.
///
/// `OP_SHADES` bakes the light into a shape's colours as it decodes, and `PLAYONE` lights a
/// rotated actor by its own rotation ([`ShadeLight::for_actor`]), so an actor's colours
/// change with its pose. Its `ROT*` turn its articulated parts by the bank as it decodes, so
/// its geometry changes with the bank's words.
#[derive(Debug, Clone, Default)]
pub struct RelitShapes {
    streams: HashMap<u16, (String, Vec<u8>)>,
    light: ShadeLight,
    /// Whether each shape is decoded painted ([`decode_sod_painted`]).
    painted: bool,
    /// Whether a painted shape's seams are closed ([`decode_sod_sealed`]).
    sealed: bool,
    /// Authored shapes whose [`crate::contracts::JointTurn`]s the bank poses, by shape id.
    posable: HashMap<u16, SodModelIr>,
}

impl RelitShapes {
    /// Keeps `streams` (shape id to chunk name and stream), whose shapes the scene decoded
    /// under the world light `light`.
    #[must_use]
    pub fn new(streams: HashMap<u16, (String, Vec<u8>)>, light: ShadeLight) -> Self {
        Self {
            streams,
            light,
            painted: false,
            sealed: false,
            posable: HashMap::new(),
        }
    }

    /// These shapes, plus the authored `shapes` that have joint turns, which [`Self::decode`]
    /// poses by the bank instead of decoding; a kept stream wins over an authored shape.
    #[must_use]
    pub fn with_posable<'a>(
        mut self,
        shapes: impl IntoIterator<Item = (u16, &'a SodModelIr)>,
    ) -> Self {
        self.posable.extend(
            shapes
                .into_iter()
                .filter(|(_, s)| s.decode().is_none() && s.joint_turns().next().is_some())
                .map(|(id, s)| (id, s.clone())),
        );
        self
    }

    /// These shapes, decoded painted ([`decode_sod_painted`]) when `painted` is set.
    #[must_use]
    pub fn with_paint(mut self, painted: bool) -> Self {
        self.painted = painted;
        self
    }

    /// These shapes, their seams closed ([`decode_sod_sealed`]) when `sealed` is set and they
    /// are painted.
    #[must_use]
    pub fn with_seams_closed(mut self, sealed: bool) -> Self {
        self.sealed = sealed;
        self
    }

    /// Whether these shapes decode with their seams closed.
    #[must_use]
    pub const fn seals(&self) -> bool {
        self.painted && self.sealed
    }

    /// Keeps shape `shape_id` as [`Self::new`] and [`Self::with_posable`] would: its game
    /// `stream`, else `shape` when the bank poses it.
    pub(super) fn insert(
        &mut self,
        shape_id: u16,
        stream: Option<(String, Vec<u8>)>,
        shape: &SodModelIr,
    ) {
        match stream {
            Some(stream) => {
                self.streams.insert(shape_id, stream);
            }
            None if shape.decode().is_none() && shape.joint_turns().next().is_some() => {
                self.posable.insert(shape_id, shape.clone());
            }
            None => {}
        }
    }

    /// Whether shape `shape_id` decodes from a kept stream.
    pub(super) fn streams_hold(&self, shape_id: u16) -> bool {
        self.streams.contains_key(&shape_id)
    }

    /// Forgets shape `shape_id`.
    pub(super) fn remove(&mut self, shape_id: u16) {
        self.streams.remove(&shape_id);
        self.posable.remove(&shape_id);
    }

    /// The opening-slice decode light the scene's load-time shapes were decoded under, not
    /// the current tick's light.
    #[must_use]
    pub const fn light(&self) -> ShadeLight {
        self.light
    }

    /// Shape `shape_id` decoded leniently under `light` with its parts posed by `bank`, or
    /// `None` when no stream is kept for it or it fails to decode. An authored shape kept by
    /// [`Self::with_posable`] is posed by `bank` alone: its colours carry no light.
    #[must_use]
    pub fn decode(&self, shape_id: u16, light: ShadeLight, bank: AngleBank) -> Option<SodModelIr> {
        let Some((name, data)) = self.streams.get(&shape_id) else {
            let shape = self.posable.get(&shape_id)?;
            return pose_joints(shape, bank);
        };
        let decode = match (self.painted, self.sealed) {
            (true, true) => decode_sod_sealed,
            (true, false) => decode_sod_painted,
            (false, _) => decode_sod_posed,
        };
        decode(data, name, None, DecodeMode::Lenient, light, bank).ok()
    }
}

/// Decodes every `MODEL_%04X.SOD` chunk of `.ALL` bytes, resolving `OP_TAP` against `anchors`
/// and shading `OP_SHADES` normals against `light`.
///
/// Other chunks are ignored. An empty `anchors` table is treated as absent.
///
/// # Errors
/// Returns the [`VfsError`] from [`crate::vfs::parse_all`] if `archive` is not a well-formed
/// `.ALL` container. A single chunk that fails to decode is not an error: it is listed in
/// [`ArchiveShapes::skipped`].
pub fn decode_archive_shapes(
    archive: &[u8],
    anchors: &[AnchorPoint],
    light: ShadeLight,
) -> Result<ArchiveShapes, VfsError> {
    decode_archive_shapes_painted(archive, anchors, light, |_| false)
}

/// [`decode_archive_shapes`], decoding the shapes whose ids `painted` picks painted
/// ([`decode_sod_painted`]).
///
/// # Errors
/// As [`decode_archive_shapes`].
pub fn decode_archive_shapes_painted(
    archive: &[u8],
    anchors: &[AnchorPoint],
    light: ShadeLight,
    painted: impl Fn(u16) -> bool,
) -> Result<ArchiveShapes, VfsError> {
    decode_archive_shapes_among(archive, anchors, light, |_| true, painted)
}

/// [`decode_archive_shapes_painted`], decoding only the shapes whose ids `keep` picks.
///
/// # Errors
/// As [`decode_archive_shapes`].
pub(super) fn decode_archive_shapes_among(
    archive: &[u8],
    anchors: &[AnchorPoint],
    light: ShadeLight,
    keep: impl Fn(u16) -> bool,
    painted: impl Fn(u16) -> bool,
) -> Result<ArchiveShapes, VfsError> {
    let archive = crate::vfs::parse_all(archive)?;
    let chunks = archive.entries.values().filter_map(|entry| {
        model_shape_id(&entry.name)
            .filter(|&id| keep(id))
            .map(|id| (id, entry.name.clone(), entry.data.as_slice()))
    });
    let mut decoded = decode_chunks(chunks, anchors, light, painted);
    let payloads: HashMap<u16, &[u8]> = archive
        .entries
        .values()
        .filter_map(|entry| resource_id(&entry.name).map(|id| (id, entry.data.as_slice())))
        .collect();
    decoded.images = sprite_images(&decoded.shapes, |id| payloads.get(&id).copied());
    Ok(decoded)
}

/// Decodes every item of the shape files among `files` as [`decode_archive_shapes`] decodes an
/// archive's chunks.
///
/// The same ids, names, anchors, light and lenient decoding, and only the items an archive would
/// name `MODEL_%04X.SOD`.
///
/// # Errors
/// Returns the [`LinkError`] from [`crate::link::shape_chunks`]: two shape files share an
/// index, or one has more than 255 items. A single item that fails to decode is not an error:
/// it is listed in [`ArchiveShapes::skipped`].
pub fn decode_res_shapes(
    files: &[ResRegions<'_>],
    anchors: &[AnchorPoint],
    light: ShadeLight,
) -> Result<ArchiveShapes, LinkError> {
    decode_res_shapes_among(files, anchors, light, |_| None, |_| false)
}

/// [`decode_res_shapes`], decoding only the shapes `choose` picks, and those whose ids
/// `painted` picks painted ([`decode_sod_painted`]).
///
/// `choose` gets the ids of every item a shape could come from and returns the ids to decode,
/// or `None` for all of them; the shapes it leaves out are neither decoded nor skipped.
///
/// # Errors
/// As [`decode_res_shapes`].
pub fn decode_res_shapes_among(
    files: &[ResRegions<'_>],
    anchors: &[AnchorPoint],
    light: ShadeLight,
    choose: impl FnOnce(&HashSet<u16>) -> Option<HashSet<u16>>,
    painted: impl Fn(u16) -> bool,
) -> Result<ArchiveShapes, LinkError> {
    let items = shape_chunks(files)?;
    let named: Vec<(u16, String, &[u8])> = items
        .iter()
        .filter_map(|(&id, &payload)| {
            let name = crate::vfs::chunk_name(id, payload);
            model_shape_id(&name).map(|id| (id, name, payload))
        })
        .collect();
    let wanted = choose(&named.iter().map(|(id, _, _)| *id).collect());
    let chunks = named
        .into_iter()
        .filter(|(id, _, _)| wanted.as_ref().is_none_or(|ids| ids.contains(id)));
    let mut decoded = decode_chunks(chunks, anchors, light, painted);
    decoded.images = sprite_images(&decoded.shapes, |id| items.get(&id).copied());
    Ok(decoded)
}

/// The image of every frame a sprite of `shapes` names, read from the chunk `payload` gives
/// for its id; a missing chunk or one that is not an image is left out.
fn sprite_images<'a>(
    shapes: &HashMap<u16, SodModelIr>,
    payload: impl Fn(u16) -> Option<&'a [u8]>,
) -> HashMap<u16, SpriteImage> {
    let mut images = HashMap::new();
    let mut pixels = 0usize;
    let ids: BTreeSet<u16> = shapes
        .values()
        .flat_map(|shape| &shape.sprites)
        .flat_map(|sprite| &sprite.frames)
        .copied()
        .collect();
    for id in ids {
        let Some(image) = payload(id).and_then(SpriteImage::parse) else {
            continue;
        };
        let Some(total) = pixels.checked_add(image.pixels.len()) else {
            continue;
        };
        if total > MAX_ARCHIVE_SPRITE_PIXELS {
            continue;
        }
        pixels = total;
        images.insert(id, image);
    }
    images
}

/// The bytes `ir`'s vertices, indices and sprite frame ids occupy.
fn retained_ir_bytes(ir: &SodModelIr) -> usize {
    let vertices = ir.vertices.len().saturating_mul(size_of::<SodVertex>());
    let indices = ir.indices.len().saturating_mul(size_of::<u32>());
    let frames = ir
        .sprites
        .iter()
        .map(|sprite| sprite.frames.len().saturating_mul(size_of::<u16>()))
        .fold(0usize, usize::saturating_add);
    vertices.saturating_add(indices).saturating_add(frames)
}

/// Decodes `(shape id, chunk name, payload)` chunks leniently, keeping failures as skipped;
/// a shape whose id `painted` picks is decoded painted ([`decode_sod_painted`]).
fn decode_chunks<'a>(
    chunks: impl Iterator<Item = (u16, String, &'a [u8])>,
    anchors: &[AnchorPoint],
    light: ShadeLight,
    painted: impl Fn(u16) -> bool,
) -> ArchiveShapes {
    decode_chunks_within(chunks, anchors, light, painted, MAX_ARCHIVE_RETAINED_BYTES)
}

/// [`decode_chunks`], keeping only the shapes that fit within `limit` retained bytes together.
fn decode_chunks_within<'a>(
    chunks: impl Iterator<Item = (u16, String, &'a [u8])>,
    anchors: &[AnchorPoint],
    light: ShadeLight,
    painted: impl Fn(u16) -> bool,
    limit: usize,
) -> ArchiveShapes {
    let anchor_slice = (!anchors.is_empty()).then_some(anchors);
    let mut out = ArchiveShapes::default();
    let mut retained = 0usize;
    for (shape_id, name, data) in chunks {
        let paint = painted(shape_id);
        let decode = |data: &[u8], name: &str, anchors, mode, light| {
            if paint {
                decode_sod_painted(data, name, anchors, mode, light, AngleBank::REST)
            } else {
                decode_sod_lit(data, name, anchors, mode, light)
            }
        };
        // Anchors only matter to `OP_TAP`; a first pass without them shows which shapes tap.
        let mut decoded = decode(data, &name, None, DecodeMode::Lenient, light);
        let taps = decoded.as_ref().is_ok_and(|ir| {
            ir.decode()
                .and_then(|record| record.stop.as_ref())
                .is_some_and(|stop| stop.reason == SodStopReason::MissingAnchors)
        });
        if taps && anchor_slice.is_some() {
            decoded = decode(data, &name, anchor_slice, DecodeMode::Lenient, light);
        }
        if let Ok(ir) = &decoded {
            let Some(total) = retained
                .checked_add(retained_ir_bytes(ir))
                .filter(|&total| total <= limit)
            else {
                out.skipped.push(SkippedChunk {
                    name,
                    error: SodError::ArchiveRetainedLimit { retained, limit },
                });
                continue;
            };
            retained = total;
        }
        if taps && anchor_slice.is_some() {
            out.anchored.insert(shape_id, data.to_vec());
        } else if !taps && decoded.is_ok() {
            out.streams.insert(shape_id, (name.clone(), data.to_vec()));
        }
        match decoded {
            Ok(ir) => {
                out.shapes.insert(shape_id, ir);
            }
            Err(error) => out.skipped.push(SkippedChunk { name, error }),
        }
    }
    out
}

/// Extracts the resource ID from a `MODEL_%04X.SOD` archive entry name.
fn model_shape_id(name: &str) -> Option<u16> {
    let hex = name.strip_prefix("MODEL_")?.strip_suffix(".SOD")?;
    u16::from_str_radix(hex, 16).ok()
}

/// The resource ID of a `RES_%04X.BIN` archive entry: a chunk that is neither a film nor a
/// shape ([`crate::vfs::chunk_name`]).
fn resource_id(name: &str) -> Option<u16> {
    let hex = name.strip_prefix("RES_")?.strip_suffix(".BIN")?;
    u16::from_str_radix(hex, 16).ok()
}

#[cfg(test)]
mod posable_tests {
    use super::*;
    use crate::contracts::{JointTurn, NodeKind, SodVertex, VisibilityCondition};

    /// An authored shape with joint turns is posed by the bank; one without, or a shape the
    /// streams lack, has no decode.
    #[test]
    fn a_posable_shape_decodes_posed_by_the_bank() {
        let mut spinning = SodModelIr::new("SPIN");
        spinning.vertices.push(SodVertex {
            position: [1.0, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            palette_index: 7,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        });
        spinning.allocate_node(
            "PART",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::ArticulatedJoint {
                joint_tag: String::new(),
                rest_matrix: [0.0; 16],
                turn: Some(JointTurn {
                    operand: 0x14,
                    pivot: [0.0, 0.0, 0.0],
                    axis: [0.0, 0.0, 1.0],
                    vertex_offset: 0,
                    vertex_count: 1,
                }),
            },
        );
        let mut rigid = SodModelIr::new("RIGID");
        rigid.vertices = spinning.vertices.clone();
        let relit = RelitShapes::new(HashMap::new(), ShadeLight::WORLD_0X2D)
            .with_posable([(1, &spinning), (2, &rigid)]);
        let bank = AngleBank::REST.with(0x14, 0x4000);
        let posed = relit
            .decode(1, ShadeLight::WORLD_0X2D, bank)
            .expect("the spinning shape poses");
        assert_ne!(posed.vertices, spinning.vertices, "the joint turned");
        assert_eq!(
            relit.decode(1, ShadeLight::WORLD_0X2D, AngleBank::REST),
            Some(spinning)
        );
        assert_eq!(relit.decode(2, ShadeLight::WORLD_0X2D, bank), None);
        assert_eq!(relit.decode(3, ShadeLight::WORLD_0X2D, bank), None);
    }
}

#[cfg(test)]
mod sprite_image_tests {
    use crate::contracts::shape::{ShapeSprite, VisibilityCondition};
    use crate::sod::decode_sod;

    use super::*;

    /// `synthetic_minimal.sod`, the fixture the decode tests use.
    const MINIMAL_SOD: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic_minimal.sod");

    /// A span-coded image just under the per-image cap: 65535 × 16 pixels, all blank, encoded
    /// by 16 zero row terminators.
    fn blank_span_sprite() -> Vec<u8> {
        let mut data = vec![0xFF, 0xFF, 0x10, 0x00, 0x02, 0x00];
        data.extend(std::iter::repeat_n(0u8, 16));
        data
    }

    #[test]
    fn sprite_images_stop_at_the_archive_pixel_budget() {
        let mut shape = decode_sod(MINIMAL_SOD, "MINIMAL", None, DecodeMode::Lenient)
            .expect("synthetic minimal SOD decodes");
        shape.sprites.push(ShapeSprite {
            anchor: [0.0; 3],
            size: 1.0,
            selector: 0,
            frames: (1..=17).collect(),
            visibility: VisibilityCondition::Always,
        });
        let shapes = HashMap::from([(1, shape)]);
        let payload = blank_span_sprite();
        let payloads: HashMap<u16, Vec<u8>> = (1..=17).map(|id| (id, payload.clone())).collect();
        let images = sprite_images(&shapes, |id| payloads.get(&id).map(Vec::as_slice));
        // Sixteen fit; the seventeenth would pass the 16 MiB-pixel archive cap.
        assert_eq!(
            images.len(),
            16,
            "the archive pixel budget bounds stored images"
        );
        assert!(
            !images.contains_key(&17),
            "the over-budget image is skipped"
        );
    }

    #[test]
    fn decode_chunks_keeps_shapes_within_the_retained_limit() {
        let one_shape = decode_chunks_within(
            [(1, "MODEL_0001.SOD".to_string(), MINIMAL_SOD)].into_iter(),
            &[],
            ShadeLight::default(),
            |_| false,
            usize::MAX,
        );
        let one = retained_ir_bytes(&one_shape.shapes[&1]);
        assert!(one > 0, "the minimal shape retains geometry");
        let chunks = [
            (1, "MODEL_0001.SOD"),
            (2, "MODEL_0002.SOD"),
            (3, "MODEL_0003.SOD"),
        ]
        .into_iter()
        .map(|(id, name)| (id, name.to_string(), MINIMAL_SOD));
        let decoded = decode_chunks_within(chunks, &[], ShadeLight::default(), |_| false, 2 * one);
        let kept: HashSet<u16> = decoded.shapes.keys().copied().collect();
        assert_eq!(kept, HashSet::from([1, 2]), "the earlier shapes are kept");
        assert_eq!(
            decoded.skipped,
            vec![SkippedChunk {
                name: "MODEL_0003.SOD".to_string(),
                error: SodError::ArchiveRetainedLimit {
                    retained: 2 * one,
                    limit: 2 * one,
                },
            }],
            "the later chunk is skipped at the retained limit"
        );
        assert!(
            !decoded.streams.contains_key(&3),
            "the capped chunk keeps no stream"
        );
        assert!(
            !decoded.anchored.contains_key(&3),
            "the capped chunk keeps no anchor"
        );
    }
}
