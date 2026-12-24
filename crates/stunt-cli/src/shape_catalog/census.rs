//! The static half of the catalog: what each stock shape is, from its `.RES` item alone.

use serde::Serialize;
use stunt_core::anchor::AnchorPoint;
use stunt_core::contracts::SodModelIr;
use stunt_core::link::{LinkError, SHAPE_INDEX_LIMIT, shape_chunks};
use stunt_core::sod::{ShadeLight, SodTrace, opcode_mnemonic, trace_sod};
use stunt_core::vfs::{ResRegions, chunk_name, res_archive_stem, res_names};

/// The palette's colour families, as `research/formats/concepts/palette-and-shading.md` § 3.1
/// groups them: inclusive index ranges, the composite 32-level ramps kept whole.
pub(crate) const FAMILIES: [(u8, u8, &str); 11] = [
    (0, 15, "shadow"),
    (16, 31, "crimson"),
    (32, 63, "gray"),
    (64, 95, "sand"),
    (96, 127, "olive"),
    (128, 143, "twilight"),
    (144, 159, "steel"),
    (160, 191, "grass"),
    (192, 207, "earth"),
    (208, 239, "sky-water"),
    (240, 255, "system"),
];

/// A family's share of a shape's triangles below which the catalog leaves it out.
pub(crate) const FAMILY_FLOOR: f64 = 0.05;

/// The family of palette index `index`.
pub(crate) fn family_of(index: u8) -> &'static str {
    FAMILIES
        .iter()
        .find(|(lo, hi, _)| (*lo..=*hi).contains(&index))
        .map_or("system", |(_, _, name)| name)
}

/// Polygon instructions one walk of a shape's `.SOD` executes, by kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct KindCounts {
    /// Flat `OP_POLYZ`.
    pub(crate) polyz: u32,
    /// Gouraud `OP_GVPOLY`.
    pub(crate) gvpoly: u32,
    /// Gouraud `OP_GVPOLY16`.
    pub(crate) gvpoly16: u32,
    /// `OP_SHADE1`, `OP_SHADE2`, `OP_SHADES`, `OP_SHADE16` and `OP_SHADE216`.
    pub(crate) shade: u32,
    /// `OP_SPHERE`.
    pub(crate) sphere: u32,
    /// `OP_PERFDISK`.
    pub(crate) disc: u32,
    /// `OP_BLOCK`.
    pub(crate) block: u32,
    /// `OP_ZLINETO` and `OP_DOT`.
    pub(crate) line: u32,
}

impl KindCounts {
    /// Counts the steps of `trace` by kind; every other instruction is not counted.
    pub(crate) fn of(trace: &SodTrace) -> Self {
        let mut counts = Self::default();
        for step in &trace.steps {
            let Some(name) = opcode_mnemonic(step.opcode) else {
                continue;
            };
            let slot = match name {
                "POLYZ" => &mut counts.polyz,
                "GVPOLY" => &mut counts.gvpoly,
                "GVPOLY16" => &mut counts.gvpoly16,
                "SPHERE" => &mut counts.sphere,
                "PERFDISK" => &mut counts.disc,
                "BLOCK" => &mut counts.block,
                "ZLINETO" | "DOT" => &mut counts.line,
                shade if shade.starts_with("SHADE") => &mut counts.shade,
                _ => continue,
            };
            *slot += 1;
        }
        counts
    }
}

/// One colour family's share of a shape's triangles.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct FamilyShare {
    /// A name from [`FAMILIES`].
    pub(crate) family: &'static str,
    /// Its share of the shape's triangles, `0..=1`.
    pub(crate) share: f64,
}

/// What the decoded geometry of a shape holds: its triangles, its decal triangles and the
/// families of the palette indices they are drawn in.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub(crate) struct Geometry {
    /// Triangles of every mesh slice, every level of detail and state included.
    pub(crate) triangles: u32,
    /// Those of them in decal slices (`[I5]`).
    pub(crate) decal_triangles: u32,
    /// The families holding at least [`FAMILY_FLOOR`] of the triangles, by each triangle's
    /// first vertex, largest share first.
    pub(crate) families: Vec<FamilyShare>,
}

impl Geometry {
    /// Counts `ir`'s triangles.
    pub(crate) fn of(ir: &SodModelIr) -> Self {
        let mut triangles = 0u32;
        let mut decal_triangles = 0u32;
        let mut by_family = [0u32; FAMILIES.len()];
        for mesh in ir.meshes() {
            for triangle in mesh.indices.as_chunks::<3>().0 {
                let Some(vertex) = triangle.first().and_then(|&i| ir.vertices.get(i as usize))
                else {
                    continue;
                };
                triangles += 1;
                if mesh.is_decal() {
                    decal_triangles += 1;
                }
                let family = family_of(vertex.palette_index);
                if let Some(slot) = FAMILIES
                    .iter()
                    .position(|(_, _, name)| *name == family)
                    .and_then(|i| by_family.get_mut(i))
                {
                    *slot += 1;
                }
            }
        }
        Self {
            triangles,
            decal_triangles,
            families: shares(&by_family, triangles),
        }
    }
}

/// The families of `counts` (one per [`FAMILIES`] entry) at or above [`FAMILY_FLOOR`] of
/// `total`, largest first, ties in palette order.
fn shares(counts: &[u32; FAMILIES.len()], total: u32) -> Vec<FamilyShare> {
    if total == 0 {
        return Vec::new();
    }
    let mut out: Vec<FamilyShare> = FAMILIES
        .iter()
        .zip(counts)
        .map(|((_, _, family), &count)| FamilyShare {
            family,
            share: f64::from(count) / f64::from(total),
        })
        .filter(|share| share.share >= FAMILY_FLOOR)
        .collect();
    out.sort_by(|a, b| b.share.total_cmp(&a.share));
    out
}

/// The static facts of one stock shape.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct StaticShape {
    /// Shape id, `(res_index << 8) | item`; the row writes it in hex.
    #[serde(skip)]
    pub(crate) id: u16,
    /// Retail `.RES` file stem (`PLANES`), or `RES 0xNN` for an index the catalog lacks.
    pub(crate) file: String,
    /// Region number in that file, `item - 1`, the `#N` the research notes use.
    pub(crate) region: u16,
    /// The file's name string for the region; `None` for scenery files and unnamed regions.
    pub(crate) name: Option<String>,
    /// Polygon instructions of one lenient walk.
    pub(crate) kinds: KindCounts,
    /// Why that walk stopped early, if it did.
    pub(crate) stop: Option<String>,
    /// The decoded geometry; `None` when the item did not decode.
    pub(crate) geometry: Option<Geometry>,
}

/// The static facts of every stock shape of `files` (the `RES` files of one game tree), by
/// id: every item an archive would name `MODEL_%04X.SOD`, as [`decode_res_shapes`] keeps them.
///
/// `decoded` gives the decoded shape of an id, if it decoded.
///
/// [`decode_res_shapes`]: stunt_core::scene::decode_res_shapes
pub(crate) fn census<'a>(
    files: &[ResRegions<'_>],
    anchors: &[AnchorPoint],
    decoded: impl Fn(u16) -> Option<&'a SodModelIr>,
) -> Result<Vec<StaticShape>, LinkError> {
    let anchors = (!anchors.is_empty()).then_some(anchors);
    let names = |index: u8| -> Vec<String> {
        files
            .iter()
            .filter(|file| file.index == index && index > 0x0F)
            .flat_map(res_names)
            .collect()
    };
    let mut out = Vec::new();
    for (id, payload) in shape_chunks(files)? {
        if !chunk_name(id, payload).starts_with("MODEL_") {
            continue;
        }
        let [item, index] = id.to_le_bytes();
        if index >= SHAPE_INDEX_LIMIT {
            continue;
        }
        let region = u16::from(item).saturating_sub(1);
        let name = names(index)
            .into_iter()
            .nth(usize::from(region))
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty() && region > 0);
        let trace = trace_sod(payload, anchors, ShadeLight::default());
        let stop = trace
            .stop
            .as_ref()
            .map(|stop| format!("0x{:04X} at 0x{:04X}", stop.opcode, stop.offset))
            .or_else(|| trace.error.as_ref().map(ToString::to_string));
        out.push(StaticShape {
            id,
            file: res_archive_stem(index)
                .map_or_else(|| format!("RES 0x{index:02X}"), str::to_string),
            region,
            name,
            kinds: KindCounts::of(&trace),
            stop,
            geometry: decoded(id).map(Geometry::of),
        });
    }
    Ok(out)
}
