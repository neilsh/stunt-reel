//! Where the island's props stand: the **scenery walk** over `SCENERY.scn`, then dedup, and
//! the sub-pixel test the world applies once each placement has its model
//! (GLOSSARY.md: **Placement**, **Scenery walk**).
//!
//! [`place_props`] and [`EyePath`] are the whole interface. The walk starts at the tree's root, keeps both
//! branches of each `SP_1NODE` the camera path comes near enough to need (its LOD gate, tested
//! per frame by the renderer) and only the far stand-in of the rest, and keeps only shapes the
//! archive holds. Placements map raw island coordinates to `[I1]` as
//! `(-x, -y, z)`. Why the walk reads the tree this way: `research/formats/auxiliary/scenery.md`
//! and `research/playone-exe/lod.md`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::contracts::SodModelIr;

/// A scenery tree in either of its forms; both walk alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneryTree<'a> {
    /// `SCENERY.scn`: the tree widened to 32-bit words, a `0` word in front, every non-zero
    /// link 2 higher (`research/formats/auxiliary/scenery.md` section 1).
    Scn(&'a [u8]),
    /// The tree as `PLAYONE`'s image holds it: 16-bit words from its stack segment
    /// ([`crate::island::PlayerIsland::tree`]).
    Image(&'a [u8]),
}

impl SceneryTree<'_> {
    /// The tree as 32-bit words with a leading `0`, so word `n` is the node a link of `2 n`
    /// names, and the bias to add to a non-zero link first: 0 for [`Self::Scn`], whose links
    /// carry it, and 2 for [`Self::Image`]. Every 16-bit word is zero-extended, as
    /// `SCENERY.scn`'s are.
    pub(super) fn words(self) -> (Vec<i32>, u32) {
        match self {
            Self::Scn(bytes) => {
                let (chunks, _) = bytes.as_chunks::<4>();
                (chunks.iter().map(|c| i32::from_le_bytes(*c)).collect(), 0)
            }
            Self::Image(bytes) => {
                let (chunks, _) = bytes.as_chunks::<2>();
                let words = std::iter::once(0)
                    .chain(chunks.iter().map(|c| i32::from(u16::from_le_bytes(*c))))
                    .collect();
                (words, 2)
            }
        }
    }
}

impl<'a> From<&'a [u8]> for SceneryTree<'a> {
    /// Bytes alone are `SCENERY.scn`.
    fn from(bytes: &'a [u8]) -> Self {
        Self::Scn(bytes)
    }
}

/// One prop the world draws: a shape standing at a position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placement {
    /// Resource ID of the shape, a key of the archive's shapes.
    pub(crate) shape: u16,
    /// Where the shape's origin stands, in `[I1]` metres.
    pub(crate) position: [f32; 3],
    /// Index into [`Placements::chains`] of the `SP_1NODE` branches the prop stands behind;
    /// 0 is the empty chain, a prop drawn on every frame.
    pub(crate) chain: u32,
    /// The position as the walk accumulates it: raw island units, DOS axes.
    pub(crate) raw: [i32; 3],
    /// The node that places the shape: an `SP_LEAF`, or the `SP_1NODE` of a stand-in.
    pub(crate) node: ScnNode,
    /// True when [`Self::node`] is an `SP_1NODE`.
    pub(crate) stand_in: bool,
    /// Index into [`Placements::steps`] of the last partition node on the way to
    /// [`Self::node`]; `None` when no partition node lies above it.
    pub(crate) path: Option<u32>,
    /// The shape's `scale_index` when `PLAYONE`'s distance cut (image `0x1B28`) may drop the
    /// prop on some frame, which the renderer then tests per frame
    /// ([`crate::contracts::VisibilityCondition::ScaleReach`]); `None` when it never can.
    pub(crate) reach: Option<u8>,
}

#[cfg(test)]
impl Placement {
    /// A placement behind gate chain `chain`, under no partition node, as tests build one.
    pub(crate) fn bare(shape: u16, position: [f32; 3], chain: u32) -> Self {
        Self {
            shape,
            position,
            chain,
            raw: [0; 3],
            node: ScnNode(1),
            stand_in: false,
            path: None,
            reach: None,
        }
    }
}

/// A node of `SCENERY.scn`, by its word index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ScnNode(pub u32);

impl ScnNode {
    /// The node's byte offset in `SCENERY.scn`, four bytes a word, as [`ScnStop::offset`]
    /// counts.
    #[must_use]
    pub fn scn_offset(self) -> usize {
        (self.0 as usize).saturating_mul(4)
    }

    /// The node's byte offset in `PLAYONE`'s tree segment, which keeps the file's words as
    /// 16 bits without its leading word: the offsets the research notes name nodes by
    /// (`research/playone-exe/scene-walk-actors.md`). `None` for word 0, which is no node.
    #[must_use]
    pub fn tree_offset(self) -> Option<usize> {
        (self.0 as usize)
            .checked_sub(1)
            .map(|w| w.saturating_mul(2))
    }
}

/// What a partition node splits on, with its words as the tree stores them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Split {
    /// `SP_2NODE`: the draw walk sends actors only to the second child.
    Pair,
    /// `SP_XPLANE`: the plane `x = origin + sortvalue`, raw island units in DOS axes.
    XPlane {
        /// The `x` the walk has accumulated at the node.
        origin: i32,
        /// The node's `sortvalue` word.
        sortvalue: i16,
    },
    /// `SP_ZPLANE`: the plane `z = origin + sortvalue`.
    ZPlane {
        /// The `z` the walk has accumulated at the node.
        origin: i32,
        /// The node's `sortvalue` word.
        sortvalue: i16,
    },
    /// `SP_HSLOPE`: a line in `x`, `z` from its two words.
    HSlope {
        /// The node's `slope` word.
        slope: i16,
        /// The node's `coord` word.
        coord: i16,
    },
    /// `SP_VSLOPE`: a line in `z`, `x` from its two words.
    VSlope {
        /// The node's `slope` word.
        slope: i16,
        /// The node's `coord` word.
        coord: i16,
    },
    /// `SP_GROUND`: its finer patches, then the chain after it.
    Ground,
    /// `SP_LIST`: its children, each walked in turn.
    List,
}

/// One partition node on the way from the tree's root to a placement, and the child the
/// placement lies under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PartitionStep {
    /// The node.
    pub node: ScnNode,
    /// What it splits on.
    pub split: Split,
    /// The child: 0 is the pointer at word `+1` (`SP_GROUND`: `+6`), 1 the one at `+2`
    /// (`+7`), and an `SP_LIST`'s children count from 0.
    pub child: u16,
    /// The step above it, an index into the same steps; `None` at the root.
    pub parent: Option<u32>,
}

/// One `SP_1NODE` branch a placement stands behind, which the renderer tests per frame as a
/// `VisibilityCondition::LodBranch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct LodGate {
    /// The node's accumulated position in raw island units.
    pub(crate) raw: [i32; 3],
    /// The node's extent word.
    pub(crate) ext: i32,
    /// The node's signed split distance, times the walk's `detail` unless the gate kept
    /// `PLAYONE`'s ([`place_props`]).
    pub(crate) splitdist: i32,
    /// True for the subtree (drawn while near), false for the stand-in (drawn while far).
    pub(crate) near: bool,
}

/// Which branches of one `SP_1NODE` the walk keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LodChoice {
    /// Descend into the subtree only: there is no camera path to test.
    Near,
    /// Draw the stand-in only.
    Far,
    /// Keep both, each behind a gate the renderer tests per frame.
    Both,
}

/// What [`place_props`] found.
#[derive(Clone, Debug, Default)]
pub(crate) struct Placements {
    /// The placements in walk order, without repeats.
    pub(crate) props: Vec<Placement>,
    /// Gate chains the placements index; entry 0 is empty.
    pub(crate) chains: Vec<Vec<LodGate>>,
    /// The partition steps the placements' paths are made of, each shared prefix once.
    pub(crate) steps: Vec<PartitionStep>,
    /// The `SP_GROUND` nodes the walk reached, by node index.
    pub(crate) grounds: Vec<GroundNode>,
    /// The Ground polygons the walk reached, in walk order.
    pub(crate) ground_leaves: Vec<GroundLeaf>,
    /// Why the walk ended before the end of the tree, if it did; the props gathered before
    /// the stop are kept.
    pub(crate) stop: Option<ScnStop>,
}

/// One Ground polygon of the tree: an `SP_GLEAF`'s, or an `SP_GROUND`'s coarse one, which the
/// tree holds inline after the node's words (`research/playone-exe/world-scene.md` section 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GroundLeaf {
    /// The word index of the leaf: an `SP_GLEAF` node, or six words into its `SP_GROUND`.
    pub(crate) leaf: usize,
    /// Index into [`Placements::steps`] of the last partition node on the way to the
    /// polygon; `None` when no partition node lies above it.
    pub(crate) path: Option<u32>,
    /// The polygon's colour, the low byte of its colour word.
    pub(crate) colour: u8,
    /// The anchor indices of its corners, in order.
    pub(crate) anchors: Vec<usize>,
    /// Its plane's normal words and 32-bit distance: `PLAYONE` draws it only from an eye
    /// with `normal . floor(eye) - distance < 0` (image `0x23C5..0x23EC`).
    pub(crate) plane: ([i32; 3], i32),
}

/// One `SP_GROUND` node: a coarse ground patch and the finer ones that replace it within its
/// split distance (`research/playone-exe/world-scene.md` section 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GroundNode {
    /// The node's word index.
    pub(crate) node: usize,
    /// The node's signed split distance.
    pub(crate) splitdist: i32,
    /// The node's centre in raw island units: signed `x`, `y`, `z` words.
    pub(crate) centre: [i32; 3],
    /// The nodes on its `ptr` chain.
    pub(crate) patches: usize,
    /// Whether every one of them is an `SP_GLEAF`.
    pub(crate) all_leaves: bool,
    /// The word index of its coarse leaf ([`GroundLeaf::leaf`]).
    pub(crate) coarse_leaf: usize,
    /// The word indices of the `SP_GLEAF`s on its `ptr` chain, in order.
    pub(crate) fine_leaves: Vec<usize>,
}

/// Why a `SCENERY.scn` walk was cut short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ScnStopReason {
    /// A pointer led back to a node the walk was still inside, so following it would never
    /// end (a list that contains itself, or a chain that loops).
    Cycle,
    /// The walk visited more nodes than `SCN_VISITS_PER_WORD` per tree word allows without repeating an
    /// ancestor, such as a heavily shared tree that fans out exponentially.
    Budget,
    /// Subtrees nested deeper than `SCN_MAX_DEPTH`.
    Depth,
    /// A node the walk could not follow: a pointer outside the file, operands cut off by the
    /// end of the file, an unknown opcode, or a position that overflows. The chain ends there
    /// and the walk goes on with later siblings.
    Malformed,
}

impl std::fmt::Display for ScnStopReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cycle => f.write_str("pointer cycle"),
            Self::Budget => f.write_str("node budget"),
            Self::Depth => f.write_str("nesting too deep"),
            Self::Malformed => f.write_str("malformed node"),
        }
    }
}

/// Where and why a `SCENERY.scn` walk stopped early.
///
/// Modelled on the shape decode record's `SodStop`. A stop that ends the walk (cycle, budget) is
/// the one reported; otherwise the first skipped subtree or malformed node (depth, malformed) is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ScnStop {
    /// Byte offset in `SCENERY.scn` of the node the stop is charged to: the one whose visit was
    /// refused, or, for [`ScnStopReason::Malformed`], the one holding the bad operand or pointer.
    pub offset: usize,
    /// That node's opcode word.
    pub opcode: i32,
    /// Why the walk stopped.
    pub reason: ScnStopReason,
}

/// Distinct non-zero shape IDs referenced across `SCENERY.scn`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SceneryShapes {
    /// Distinct non-zero shape IDs from `SP_LEAF` and far `SP_1NODE` stand-ins.
    pub shapes: BTreeSet<u16>,
    /// Why the walk ended early, if it did; shapes visited before the stop are kept.
    pub stop: Option<ScnStop>,
}

/// A stretch of the camera path for the level-of-detail walk.
///
/// The segment `a`-`b` (a point when equal), the largest depth shift `0x229E` any camera on it
/// gives, and the smallest corner depth ratio of any frame drawn on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LodSpan {
    /// The stretch's first camera eye, in `[I1]` metres.
    pub a: [f32; 3],
    /// The stretch's second camera eye, in `[I1]` metres; equal to [`Self::a`] for a point.
    pub b: [f32; 3],
    /// The largest depth shift `0x229E` of any lens on the stretch.
    pub shift: u8,
    /// The smallest view-space depth over distance of any frame drawn on the stretch.
    pub corner_depth: f32,
}

impl LodSpan {
    /// The polyline through `eyes` joined end to end, every span with the same `shift` and
    /// `corner_depth`: one point span for a single eye, none for no eyes.
    #[must_use]
    pub fn path(eyes: &[[f32; 3]], shift: u8, corner_depth: f32) -> Vec<Self> {
        match eyes {
            [] => Vec::new(),
            [only] => vec![Self {
                a: *only,
                b: *only,
                shift,
                corner_depth,
            }],
            _ => eyes
                .iter()
                .zip(eyes.iter().skip(1))
                .map(|(&a, &b)| Self {
                    a,
                    b,
                    shift,
                    corner_depth,
                })
                .collect(),
        }
    }
}

/// The placements of `scenery` (`SCENERY.scn` bytes) seen along the camera path `spans`.
///
/// Only keys of `shapes` are placed. An `SP_1NODE` some span comes within [`lod_reach`] of,
/// under that span's own shift and corner depth, keeps both branches, each placement behind it
/// carrying its gate chain ([`Placements::chains`]) for the renderer to test per frame; one
/// farther away keeps only its stand-in. With no spans every subtree is kept ungated. Nothing is
/// culled here: a prop's size is known only once it has its model, which for an `OP_TAP` shape
/// depends on its placement, so the caller culls with [`EyePath::reaches_a_pixel`].
///
/// `detail` multiplies each gate's split distance, 1 keeping `PLAYONE`'s level of detail
/// ([`scaled_split`]). Above 1, a node only the scaled split distance reaches keeps both
/// branches only if some span passes within [`MODERN_DETAIL_REACH`] plus half its extent.
/// A film's archive can lack a node's finer models, so a
/// gate keeps its own split distance when more of the shapes directly behind it (behind no
/// inner gate) are missing from `shapes` than are placed.
pub(crate) fn place_props<'a>(
    scenery: impl Into<SceneryTree<'a>>,
    shapes: &HashMap<u16, SodModelIr>,
    spans: &[LodSpan],
    detail: u8,
) -> Placements {
    let models: HashSet<u16> = shapes.keys().copied().collect();
    place_props_among(scenery.into(), &models, spans, detail)
}

/// How far from the camera path, in metres, a scenery detail above 1 keeps finer models.
///
/// It is the Modern look's fog end for an eye near the ground, past which every pixel draws in
/// the fog colour, so finer models there could change only a silhouette against the sky.
/// A higher eye sees farther, and the stand-ins with it.
pub const MODERN_DETAIL_REACH: f32 = 8_000.0;

/// [`place_props`] with only the shape ids `models` placeable, for a caller that knows which
/// shapes exist before it decodes them.
pub(crate) fn place_props_among(
    scenery: SceneryTree<'_>,
    models: &HashSet<u16>,
    spans: &[LodSpan],
    detail: u8,
) -> Placements {
    place_props_within(scenery, models, spans, spans, detail)
}

/// [`place_props_among`] for `spans` that are part of the path `film`: a node some span
/// reaches by its scaled split distance keeps both branches wherever the walk of all of `film`
/// keeps them, by the fog's reach or by a node's own split distance.
pub(crate) fn place_props_within(
    scenery: SceneryTree<'_>,
    models: &HashSet<u16>,
    spans: &[LodSpan],
    film: &[LodSpan],
    detail: u8,
) -> Placements {
    let (words, link_bias) = scenery.words();
    let chunks = SpanChunks::new(spans);
    // A load's walk has one path for both, whose chunks are built once.
    let whole = (!std::ptr::eq(spans, film)).then(|| SpanChunks::new(film));
    let film_chunks = whole.as_ref().unwrap_or(&chunks);
    let near = |pos: [f32; 3], ext: i32, splitdist: i32| {
        if spans.is_empty() {
            return LodChoice::Near;
        }
        let keep = if detail > 1 {
            // Past the fog's end a node's finer models are fogged out for an eye near the ground.
            chunks.any_within(pos, ext, splitdist)
                || (chunks.any_within(pos, ext, scaled_split(splitdist, detail))
                    && (film_chunks.any_near(pos, MODERN_DETAIL_REACH + (ext >> 1) as f32)
                        || film_chunks.any_within(pos, ext, splitdist)))
        } else {
            chunks.any_within(pos, ext, splitdist)
        };
        if keep {
            LodChoice::Both
        } else {
            LodChoice::Far
        }
    };
    let mut walk = ScnWalk {
        words: &words,
        link_bias,
        models,
        record_shapes: None,
        near: &near,
        found: Vec::new(),
        chain: Vec::new(),
        chain_frame_ids: Vec::new(),
        chain_ids: HashMap::from([(Vec::new(), 0)]),
        chains: vec![Vec::new()],
        on_path: HashSet::default(),
        visits: 0,
        budget: words.len().saturating_mul(SCN_VISITS_PER_WORD),
        stop: None,
        halted: false,
        path: Vec::new(),
        steps: Vec::new(),
        grounds: BTreeMap::new(),
        ground_leaves: Vec::new(),
        under_gate: HashMap::new(),
    };
    walk.walk_scn(1, (0, 0, 0), 0);
    let ScnWalk {
        found,
        stop,
        mut chains,
        steps,
        grounds,
        ground_leaves,
        under_gate,
        ..
    } = walk;
    if detail > 1 {
        // Heuristic: a subtree that would show more holes than shapes stays at `PLAYONE`'s
        // level of detail, where the film's archive holds what its camera sees.
        let mostly_missing = |gate: &LodGate| {
            under_gate
                .get(&LodGate {
                    near: true,
                    ..*gate
                })
                .is_some_and(|&(placed, missing)| missing > placed)
        };
        for gate in chains.iter_mut().flatten() {
            if !mostly_missing(gate) {
                gate.splitdist = scaled_split(gate.splitdist, detail);
            }
        }
    }
    Placements {
        props: dedup(found),
        chains,
        steps,
        grounds: grounds.into_values().collect(),
        ground_leaves,
        stop,
    }
}

/// Every distinct non-zero shape ID referenced by `scenery` (`SCENERY.scn` bytes), taking both
/// branches of every `SP_1NODE` so far stand-ins and near subtrees are both visited.
#[must_use]
pub fn scenery_shape_ids<'a>(scenery: impl Into<SceneryTree<'a>>) -> SceneryShapes {
    let (words, link_bias) = scenery.into().words();
    let models = HashSet::new();
    let mut shapes = BTreeSet::new();
    let near = |_: [f32; 3], _: i32, _: i32| LodChoice::Both;
    let mut walk = ScnWalk {
        words: &words,
        link_bias,
        models: &models,
        record_shapes: Some(&mut shapes),
        near: &near,
        found: Vec::new(),
        chain: Vec::new(),
        chain_frame_ids: Vec::new(),
        chain_ids: HashMap::new(),
        chains: Vec::new(),
        on_path: HashSet::default(),
        visits: 0,
        budget: words.len().saturating_mul(SCN_VISITS_PER_WORD),
        stop: None,
        halted: false,
        path: Vec::new(),
        steps: Vec::new(),
        grounds: BTreeMap::new(),
        ground_leaves: Vec::new(),
        under_gate: HashMap::new(),
    };
    walk.walk_scn(1, (0, 0, 0), 0);
    let stop = walk.stop;
    SceneryShapes { shapes, stop }
}

/// PLAYONE's focal length in raster pixels at the default lens, equal on both axes
/// (square raster pixels; see `PLAYONE_FOV_Y_DEGREES` in `contracts::trajectory`).
const FOCAL_PIXELS: f32 = 256.0;

/// Smallest view-space depth over distance inside the default frame: at its corner,
/// `256 / hypot(256, 160, 100)` = 0.80498, rounded down. The cull measures distance, so it divides by this to never
/// under-size an off-axis prop; a zoomed frame is narrower, so the floor stays conservative.
const CORNER_DEPTH_FLOOR: f32 = 0.804;

/// A prop whose bounding radius never covers more than this many pixels along the camera
/// path is dropped from the world. `PLAYONE` drops far scenery by another test, distance
/// against the shape's `scale_index`, which the renderer applies per frame
/// ([`scale_reach_may_drop`]); on the seven reference films this cull drops nothing they draw
/// (research/playone-exe/world-scene-residuals.md section 6.4).
const MIN_PROP_PIXELS: f32 = 0.5;

/// `splitdist` times `detail`: the split distance of a gate drawn at `detail` times
/// `PLAYONE`'s level of detail, near what the `si-8x` patch does with 8
/// (research/playone-exe/lod.md section 1).
/// A split distance that is not positive stays as it is.
fn scaled_split(splitdist: i32, detail: u8) -> i32 {
    if splitdist > 0 {
        splitdist.saturating_mul(i32::from(detail.max(1)))
    } else {
        splitdist
    }
}

/// How far the camera path may pass from an `SP_1NODE` with extent `ext` and split distance
/// `splitdist`, seen through a lens whose depth shift `0x229E` is at most `max_lod_shift`,
/// and still need its subtree.
///
/// [`CameraTransform::lod_keeps_subtree`](crate::contracts::trajectory::CameraTransform::lod_keeps_subtree)
/// keeps it while `floor(depth / 2^(0x229E + 1))` is at most a threshold no larger than
/// `splitdist` or half `ext`, so only at a view-space depth below `2^(0x229E + 1)` times one
/// more than the larger of them (research/playone-exe/lod.md section 2.2). The field of view
/// does not enter the gate. Depth is shorter than distance off axis, so the bound is in
/// distance: PLAYONE tests the frustum before the gate, so a node it keeps lies within half
/// its `ext` of the frame, where depth is at least `min_corner_depth` of distance. A ratio that
/// is not positive and finite bounds nothing, so the reach is then infinite.
fn lod_reach(max_lod_shift: u8, min_corner_depth: f32, ext: i32, splitdist: i32) -> f32 {
    let slope = reach_slope(max_lod_shift, min_corner_depth);
    if slope.is_finite() {
        slope * (splitdist.max(ext >> 1).saturating_add(1)) as f32 + (ext >> 1) as f32
    } else {
        // No frame bound to turn depth into distance: never prune.
        f32::INFINITY
    }
}

/// The distance [`lod_reach`] grows by per unit of `max(splitdist, ext / 2) + 1`: the depth
/// unit `2 << shift` over the corner depth, infinite for a corner depth that is not positive
/// and finite.
fn reach_slope(shift: u8, corner_depth: f32) -> f32 {
    if corner_depth > 0.0 && corner_depth.is_finite() {
        f32::from(2u16 << shift.min(3)) / corner_depth.min(1.0)
    } else {
        f32::INFINITY
    }
}

/// A run of at most 32 spans, with the box round every endpoint and the largest reach slope.
struct SpanChunk<'a> {
    /// The run's spans, in their given order.
    spans: &'a [LodSpan],
    /// The lowest corner of the box round every `a` and `b` in the run.
    min: [f32; 3],
    /// The highest corner of that box.
    max: [f32; 3],
    /// The largest `(2 << shift.min(3)) / corner_depth.min(1.0)` over the run.
    factor: f32,
}

/// The spans cut into consecutive [`SpanChunk`]s, so a query skips runs no span can reach.
struct SpanChunks<'a> {
    chunks: Vec<SpanChunk<'a>>,
}

impl<'a> SpanChunks<'a> {
    /// Cuts `spans` into runs of 32, recording each run's box and largest reach slope.
    fn new(spans: &'a [LodSpan]) -> Self {
        let chunks = spans
            .chunks(32)
            .map(|run| {
                let (min, max) = box_around(run.iter().flat_map(|span| [span.a, span.b]));
                let factor = run
                    .iter()
                    .map(|span| reach_slope(span.shift, span.corner_depth))
                    .fold(0.0f32, f32::max);
                SpanChunk {
                    spans: run,
                    min,
                    max,
                    factor,
                }
            })
            .collect();
        Self { chunks }
    }

    /// Whether some span comes within its own [`lod_reach`] of `pos`, for `ext` and the already
    /// scaled `splitdist`: the exact test, run only on chunks the box bound admits.
    fn any_within(&self, pos: [f32; 3], ext: i32, splitdist: i32) -> bool {
        let half_ext = ext >> 1;
        let depth = splitdist.max(half_ext).saturating_add(1) as f32;
        self.chunks.iter().any(|chunk| {
            // The slack covers rounding between this bound and `lod_reach`'s, so the box
            // never rejects a chunk the exact test would accept. A chunk with an infinite
            // slope, or a malformed node whose depth term is not positive, skips the box.
            let bound = (chunk.factor * depth + half_ext as f32) * 1.001 + 1.0;
            let boxed = chunk.factor.is_finite() && depth > 0.0;
            (!boxed || box_distance(pos, chunk.min, chunk.max) <= bound)
                && chunk.spans.iter().any(|span| {
                    point_segment_distance(pos, span.a, span.b)
                        <= lod_reach(span.shift, span.corner_depth, ext, splitdist)
                })
        })
    }

    /// Whether some span passes within `metres` of `pos`.
    fn any_near(&self, pos: [f32; 3], metres: f32) -> bool {
        self.chunks.iter().any(|chunk| {
            box_distance(pos, chunk.min, chunk.max) <= metres
                && chunk
                    .spans
                    .iter()
                    .any(|span| point_segment_distance(pos, span.a, span.b) <= metres)
        })
    }
}

/// The lowest and highest corners of the box around `points`.
fn box_around(points: impl Iterator<Item = [f32; 3]>) -> ([f32; 3], [f32; 3]) {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for point in points {
        for ((low, high), p) in min.iter_mut().zip(&mut max).zip(point) {
            *low = low.min(p);
            *high = high.max(p);
        }
    }
    (min, max)
}

/// Distance from `point` to the box `min`-`max`, zero inside it.
fn box_distance(point: [f32; 3], min: [f32; 3], max: [f32; 3]) -> f32 {
    let squared = point
        .iter()
        .zip(min.iter().zip(&max))
        .map(|(&p, (&low, &high))| {
            let gap = (low - p).max(p - high).max(0.0);
            gap * gap
        })
        .sum::<f32>();
    squared.sqrt()
}

/// Node visits one walk may make, per word of `SCENERY.scn`. A tree walked once visits at
/// most one node per two words, so this leaves room for subtrees shared several times over
/// while keeping the bound proportional to the input. A fixed ceiling would be too loose: a
/// visit costs more than a constant (an `SP_1NODE` measures path distance against every
/// camera eye), so a corrupt fan-out could otherwise run for minutes. The real
/// `SCENERY.scn` (29,559 words) makes 291,589 visits with every node near, 9.9 per word, so
/// 64 leaves about 6.5 times the headroom (367,365 visits, 12.4 per word, before an `SP_LIST`
/// stopped at its terminator).
const SCN_VISITS_PER_WORD: usize = 64;

/// Deepest nesting of subtrees the walk follows.
const SCN_MAX_DEPTH: usize = 128;

/// Drops repeated `(shape, position)` placements, keeping first occurrences in order, each
/// with the node and path it was first reached by.
///
/// `-0.0` and `0.0` compare equal so a mirrored zero coordinate cannot duplicate a prop.
fn dedup(placements: Vec<Placement>) -> Vec<Placement> {
    let norm_zero = |v: f32| if v == 0.0 { 0.0f32 } else { v };
    let mut seen = HashSet::new();
    let mut unique = Vec::with_capacity(placements.len());
    for placement in placements {
        let pos = placement.position;
        let key = (
            placement.shape,
            norm_zero(pos[0]).to_bits(),
            norm_zero(pos[1]).to_bits(),
            norm_zero(pos[2]).to_bits(),
            placement.chain,
        );
        if seen.insert(key) {
            unique.push(placement);
        }
    }
    unique
}

/// Distance from `point` to the segment `a`-`b`.
fn point_segment_distance(point: [f32; 3], a: [f32; 3], b: [f32; 3]) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ap = [point[0] - a[0], point[1] - a[1], point[2] - a[2]];
    let len_sq = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
    let t = if len_sq > 1e-12 {
        ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let d = [ap[0] - ab[0] * t, ap[1] - ab[1] * t, ap[2] - ab[2] * t];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// A run of consecutive camera-path segments inside one box.
struct EyeRun<'a> {
    /// The eyes the segments join; one eye alone is a segment of no length.
    eyes: &'a [[f32; 3]],
    /// The lowest corner of the box around them.
    min: [f32; 3],
    /// The highest corner of that box.
    max: [f32; 3],
}

impl EyeRun<'_> {
    /// Whether some segment of the run passes a point at a distance `near` accepts.
    fn any_segment(&self, point: [f32; 3], near: impl Fn(f32) -> bool) -> bool {
        if let &[only] = self.eyes {
            return near(point_segment_distance(point, only, only));
        }
        self.eyes
            .iter()
            .zip(self.eyes.iter().skip(1))
            .any(|(&a, &b)| near(point_segment_distance(point, a, b)))
    }
}

/// The camera path through a film's eyes, cut into runs so a per-prop test skips the stretches
/// too far away to matter.
///
/// Consecutive eyes are joined by segments, so a camera cut only makes a test more conservative.
pub(crate) struct EyePath<'a> {
    runs: Vec<EyeRun<'a>>,
}

impl<'a> EyePath<'a> {
    /// The path through `eyes`, in order; every test on it has its own answer for no eyes.
    pub(crate) fn new(eyes: &'a [[f32; 3]]) -> Self {
        /// Segments in one run.
        const RUN: usize = 32;
        let runs = (0..eyes.len().saturating_sub(1).max(1))
            .step_by(RUN)
            .filter_map(|start| {
                // Neighbouring runs share an eye, so no segment falls between them.
                let end = start.saturating_add(RUN).saturating_add(1).min(eyes.len());
                let run = eyes.get(start..end).filter(|run| !run.is_empty())?;
                let (min, max) = box_around(run.iter().copied());
                Some(EyeRun {
                    eyes: run,
                    min,
                    max,
                })
            })
            .collect();
        Self { runs }
    }

    /// Whether a prop of bounding `radius` (metres about its origin) standing at `position`
    /// covers at least [`MIN_PROP_PIXELS`] somewhere along the path, seen at up to `zoom` times
    /// PLAYONE's default magnification (below 1 counts as 1). True with no eyes.
    ///
    /// The distance is reduced to the corner depth ([`CORNER_DEPTH_FLOOR`]).
    pub(crate) fn reaches_a_pixel(&self, radius: f32, position: [f32; 3], zoom: f32) -> bool {
        let pixels = radius * FOCAL_PIXELS * zoom.max(1.0);
        let shows =
            |distance: f32| pixels >= MIN_PROP_PIXELS * (CORNER_DEPTH_FLOOR * distance).max(1.0);
        // The slack covers rounding, so a box never rejects a run whose segments would show it.
        let reach = pixels / (MIN_PROP_PIXELS * CORNER_DEPTH_FLOOR) * 1.001 + 1.0;
        self.runs.is_empty()
            || self.runs.iter().any(|run| {
                box_distance(position, run.min, run.max) <= reach
                    && run.any_segment(position, shows)
            })
    }

    /// Whether `PLAYONE`'s distance cut (image `0x1B28`) may drop a shape of `scale_index` at
    /// `position` somewhere along the path: whether some eye puts the largest of its coordinates
    /// relative to `position` at `2^(22 - scale_index)` metres or more, where the cut falls at
    /// the smallest lens shift `0x229E`, 0. False with no eyes.
    ///
    /// The largest coordinate is convex along each segment between eyes, so the eyes bound it,
    /// and on each axis the farthest eye is one end of its run's box.
    pub(crate) fn scale_reach_may_drop(&self, scale_index: u8, position: [f32; 3]) -> bool {
        let reach = 2f32.powi(22i32.saturating_sub(i32::from(scale_index)));
        self.runs.iter().any(|run| {
            [run.min, run.max].iter().any(|end| {
                position
                    .iter()
                    .zip(end)
                    .any(|(p, e)| (p - e).abs() >= reach)
            })
        })
    }
}

/// One scenery walk: its inputs, what it has placed, and the state shared by every frame.
struct ScnWalk<'a> {
    /// The tree's words, a leading 0 then the tree's own ([`SceneryTree::words`]).
    words: &'a [i32],
    /// What to add to a link before halving it ([`SceneryTree::words`]).
    link_bias: u32,
    /// Shapes that can be placed.
    models: &'a HashSet<u16>,
    /// When `Some`, collects every distinct non-zero shape ID without building placements.
    record_shapes: Option<&'a mut BTreeSet<u16>>,
    /// The LOD gate: which branches of an `SP_1NODE` at `pos` with `ext` and `splitdist` to keep.
    near: &'a dyn Fn([f32; 3], i32, i32) -> LodChoice,
    /// Placements in walk order, repeats included.
    found: Vec<Placement>,
    /// The gates the node being walked stands behind.
    chain: Vec<LodGate>,
    /// The id in `chains` of `chain`'s first `i + 1` gates, once `place` has looked it up, else
    /// `None`; always as long as `chain`.
    chain_frame_ids: Vec<Option<u32>>,
    /// Index of each chain seen so far in `chains`.
    chain_ids: HashMap<Vec<LodGate>, u32>,
    /// Every distinct chain, in first-seen order; entry 0 is empty.
    chains: Vec<Vec<LodGate>>,
    /// Nodes the active frames are inside, to catch a pointer back to an ancestor. A node
    /// reached again from a sibling branch is not an ancestor and is walked again.
    on_path: HashSet<usize, crate::hash::FxBuild>,
    /// Node visits so far.
    visits: usize,
    /// Visits allowed before the walk stops with [`ScnStopReason::Budget`].
    budget: usize,
    /// The stop to report, if any: the first skipped subtree, replaced by a stop that ends the
    /// walk.
    stop: Option<ScnStop>,
    /// Set by a stop that ends the walk; a skipped subtree leaves it clear.
    halted: bool,
    /// The partition steps above the node being walked, root first, each with its index in
    /// `steps` once a placement has needed it.
    path: Vec<(PartitionStep, Option<u32>)>,
    /// The steps placements' paths use, each prefix once.
    steps: Vec<PartitionStep>,
    /// The `SP_GROUND` nodes reached, by node index.
    grounds: BTreeMap<usize, GroundNode>,
    /// The Ground polygons reached, in walk order.
    ground_leaves: Vec<GroundLeaf>,
    /// For each `near` gate, how many shapes directly behind it (behind no inner `near` gate)
    /// the walk placed and how many `models` lacked.
    under_gate: HashMap<LodGate, (u32, u32)>,
}

impl ScnWalk<'_> {
    /// A link operand as a word index: a byte offset into the 16-bit tree plus
    /// [`Self::link_bias`], halved. A null link stays 0.
    fn link(&self, word: i32) -> usize {
        if word == 0 {
            return 0;
        }
        (word.cast_unsigned().saturating_add(self.link_bias) as usize) / 2
    }

    /// Pushes `gate` and marks its chain as not yet looked up in this frame.
    fn push_gate(&mut self, gate: LodGate) {
        self.chain.push(gate);
        self.chain_frame_ids.push(None);
    }

    /// Pops the innermost gate and its lookup slot.
    fn pop_gate(&mut self) {
        self.chain.pop();
        self.chain_frame_ids.pop();
    }

    /// Keeps the first `n` gates and their lookup slots.
    fn truncate_gates(&mut self, n: usize) {
        self.chain.truncate(n);
        self.chain_frame_ids.truncate(n);
    }

    /// The stop charged to the node at `ni`.
    fn stop_at(&self, ni: usize, reason: ScnStopReason) -> ScnStop {
        ScnStop {
            offset: ni.saturating_mul(4),
            opcode: self.words.get(ni).copied().unwrap_or_default(),
            reason,
        }
    }

    /// Records the stop unless an earlier one already holds, without ending the walk.
    fn note(&mut self, ni: usize, reason: ScnStopReason) {
        if self.stop.is_none() {
            self.stop = Some(self.stop_at(ni, reason));
        }
    }

    /// Records the stop and ends the walk: every frame unwinds at its next check. It
    /// replaces a skipped-subtree stop, which did not end the walk, but not an earlier halt.
    fn halt(&mut self, ni: usize, reason: ScnStopReason) {
        if !self.halted {
            self.stop = Some(self.stop_at(ni, reason));
        }
        self.halted = true;
    }

    /// Admits a visit to the node at `ni`, or records why not.
    fn enter(&mut self, ni: usize) -> bool {
        if self.halted {
            return false;
        }
        self.visits = self.visits.saturating_add(1);
        if self.visits > self.budget {
            self.halt(ni, ScnStopReason::Budget);
            return false;
        }
        if !self.on_path.insert(ni) {
            self.halt(ni, ScnStopReason::Cycle);
            return false;
        }
        true
    }

    /// Places `obj` at the raw island position `(cx, cy, cz)` if it is a shape the archive holds,
    /// for the node at `ni`. A gate chain stored for the first time costs one visit per gate,
    /// so a long run of `SP_1NODE`s, whose chains grow by one gate a node, halts on the budget
    /// rather than storing gates in the square of its length.
    fn place(&mut self, ni: usize, obj: u16, (cx, cy, cz): (i32, i32, i32)) {
        if let Some(shapes) = self.record_shapes.as_deref_mut() {
            if obj != 0 {
                shapes.insert(obj);
            }
            return;
        }
        if self.models.contains(&obj) {
            let chain = match self.chain_frame_ids.last().copied().flatten() {
                Some(id) => id,
                None => {
                    if let Some(id) = self.chain_ids.get(&self.chain).copied() {
                        id
                    } else {
                        self.visits = self.visits.saturating_add(self.chain.len());
                        if self.visits > self.budget {
                            self.halt(ni, ScnStopReason::Budget);
                            return;
                        }
                        let next_id = u32::try_from(self.chains.len()).unwrap_or(u32::MAX);
                        self.chain_ids.insert(self.chain.clone(), next_id);
                        self.chains.push(self.chain.clone());
                        next_id
                    }
                }
            };
            if let Some(slot) = self.chain_frame_ids.last_mut() {
                *slot = Some(chain);
            }
            self.tally_under_gate(true);
            let path = self.intern_path();
            self.found.push(Placement {
                shape: obj,
                position: [-(cx as f32), -(cy as f32), cz as f32],
                chain,
                raw: [cx, cy, cz],
                node: ScnNode(u32::try_from(ni).unwrap_or(u32::MAX)),
                // Only `SP_1NODE` (opcode 2) and `SP_LEAF` place a shape.
                stand_in: self.words.get(ni) == Some(&2),
                path,
                reach: None,
            });
        } else if obj != 0 {
            self.tally_under_gate(false);
        }
    }

    /// Counts a placed (`held`) or missing shape against the innermost `near` gate it stands
    /// behind, the gate that opens onto it.
    fn tally_under_gate(&mut self, held: bool) {
        if let Some(gate) = self.chain.iter().rev().find(|gate| gate.near) {
            let (placed, missing) = self.under_gate.entry(*gate).or_default();
            let count = if held { placed } else { missing };
            *count = count.saturating_add(1);
        }
    }

    /// The index in `steps` of the last step on the current path, storing the steps not yet
    /// stored; `None` for an empty path.
    fn intern_path(&mut self) -> Option<u32> {
        let mut parent = None;
        for (step, id) in &mut self.path {
            let index = *id.get_or_insert_with(|| {
                let index = u32::try_from(self.steps.len()).unwrap_or(u32::MAX);
                self.steps.push(PartitionStep { parent, ..*step });
                index
            });
            parent = Some(index);
        }
        parent
    }

    /// Enters child `child` of the partition node at `ni`.
    fn push_step(&mut self, ni: usize, split: Split, child: u16) {
        self.path.push((
            PartitionStep {
                node: ScnNode(u32::try_from(ni).unwrap_or(u32::MAX)),
                split,
                child,
                parent: None,
            },
            None,
        ));
    }

    /// One frame of the walk: follows the chain starting at `ni` from position `pos`,
    /// recursing into subtrees.
    fn walk_scn(&mut self, ni: usize, pos: (i32, i32, i32), depth: usize) {
        if ni == 0 || self.words.get(ni).is_none() {
            // No node here (a null or out-of-range pointer): nothing to walk, so nothing to report.
            return;
        }
        if depth > SCN_MAX_DEPTH {
            // Skip just this subtree and keep walking its siblings; the first one is recorded.
            self.note(ni, ScnStopReason::Depth);
            return;
        }
        let mut entered = Vec::new();
        let gates = self.chain.len();
        let steps = self.path.len();
        self.walk_chain(ni, pos, depth, &mut entered);
        self.truncate_gates(gates);
        self.path.truncate(steps);
        // This frame is done, so its nodes stop being ancestors of whatever is walked next.
        for node in entered {
            self.on_path.remove(&node);
        }
    }

    /// Follows the nodes chained from `ni` in one frame, adding each to `entered` so
    /// [`Self::walk_scn`] can drop them from the ancestor set when the frame ends.
    fn walk_chain(
        &mut self,
        mut ni: usize,
        (mut cx, mut cy, mut cz): (i32, i32, i32),
        depth: usize,
        entered: &mut Vec<usize>,
    ) {
        let words = self.words;
        // A recursion counter, bounded by the guard in `walk_scn`, so it never clamps.
        let deeper = depth.saturating_add(1);
        // The last node visited, which holds the `next` pointer if the loop ends on a bad one.
        let mut last = ni;
        while ni != 0
            && let Some(&op) = words.get(ni)
        {
            if !self.enter(ni) {
                return;
            }
            entered.push(ni);
            last = ni;
            match op {
                0 => {
                    // SP_POS: x, y, z, next
                    let Some([x, y, z, next]) = scn_operands(words, ni) else {
                        self.note(ni, ScnStopReason::Malformed);
                        break;
                    };
                    let (Some(nx), Some(ny), Some(nz)) = (
                        cx.checked_add(scn_i16(x)),
                        cy.checked_add(scn_i16(y)),
                        cz.checked_add(scn_i16(z)),
                    ) else {
                        self.note(ni, ScnStopReason::Malformed);
                        break;
                    };
                    (cx, cy, cz) = (nx, ny, nz);
                    ni = self.link(next);
                }
                22 => {
                    // SP_POSXZ: x, z, next. Like PLAYONE (image 0x1EA8) it keeps the height the
                    // ancestors set; nothing samples the terrain (scenery.md section 3.3).
                    let Some([x, z, next]) = scn_operands(words, ni) else {
                        self.note(ni, ScnStopReason::Malformed);
                        break;
                    };
                    let (Some(nx), Some(nz)) =
                        (cx.checked_add(scn_i16(x)), cz.checked_add(scn_i16(z)))
                    else {
                        self.note(ni, ScnStopReason::Malformed);
                        break;
                    };
                    (cx, cz) = (nx, nz);
                    ni = self.link(next);
                }
                2 => {
                    // SP_1NODE: obj, ext, splitdist, next. PLAYONE descends `next` when the node
                    // is near and otherwise draws `obj` as a stand-in for the whole subtree
                    // (image `0x2121`, research/playone-exe/lod.md section 1). Kept both ways,
                    // each placement carries the gate of its branch.
                    let Some([obj, ext, splitdist, next]) = scn_operands(words, ni) else {
                        self.note(ni, ScnStopReason::Malformed);
                        break;
                    };
                    let ext = i32::from(scn_u16(ext));
                    let splitdist = scn_i16(splitdist);
                    let gate = |near| LodGate {
                        raw: [cx, cy, cz],
                        ext,
                        splitdist,
                        near,
                    };
                    let obj = scn_u16(obj);
                    match (self.near)([-(cx as f32), -(cy as f32), cz as f32], ext, splitdist) {
                        LodChoice::Near => ni = self.link(next),
                        LodChoice::Far => {
                            if obj != 0 {
                                self.place(ni, obj, (cx, cy, cz));
                            }
                            break;
                        }
                        LodChoice::Both => {
                            if obj != 0 {
                                self.push_gate(gate(false));
                                self.place(ni, obj, (cx, cy, cz));
                                self.pop_gate();
                            }
                            self.push_gate(gate(true));
                            ni = self.link(next);
                        }
                    }
                }
                4 | 6 | 8 | 16 | 18 => {
                    // SP_2NODE, SP_XPLANE, SP_ZPLANE, SP_HSLOPE, SP_VSLOPE: ptr, next, then
                    // a plane's sortvalue or a slope's slope and coord.
                    let split = match op {
                        6 | 8 => scn_operands(words, ni).map(|[_, _, sortvalue]| {
                            let sortvalue = scn_u16(sortvalue).cast_signed();
                            if op == 6 {
                                Split::XPlane {
                                    origin: cx,
                                    sortvalue,
                                }
                            } else {
                                Split::ZPlane {
                                    origin: cz,
                                    sortvalue,
                                }
                            }
                        }),
                        16 | 18 => scn_operands(words, ni).map(|[_, _, slope, coord]| {
                            let (slope, coord) =
                                (scn_u16(slope).cast_signed(), scn_u16(coord).cast_signed());
                            if op == 16 {
                                Split::HSlope { slope, coord }
                            } else {
                                Split::VSlope { slope, coord }
                            }
                        }),
                        _ => Some(Split::Pair),
                    };
                    let (Some(split), Some([ptr, next])) = (split, scn_operands(words, ni)) else {
                        self.note(ni, ScnStopReason::Malformed);
                        break;
                    };
                    self.note_dangling(ni, self.link(ptr));
                    self.push_step(ni, split, 0);
                    self.walk_scn(self.link(ptr), (cx, cy, cz), deeper);
                    self.path.pop();
                    self.push_step(ni, split, 1);
                    ni = self.link(next);
                }
                10 => {
                    // SP_LEAF: obj
                    if let Some([obj]) = scn_operands(words, ni) {
                        self.place(ni, scn_u16(obj), (cx, cy, cz));
                    } else {
                        self.note(ni, ScnStopReason::Malformed);
                    }
                    break;
                }
                12 => {
                    // SP_GROUND
                    let Some([splitdist, _, x, y, z, ptr, next]) = scn_operands(words, ni) else {
                        self.note(ni, ScnStopReason::Malformed);
                        break;
                    };
                    self.note_ground(
                        ni,
                        scn_i16(splitdist),
                        [scn_i16(x), scn_i16(y), scn_i16(z)],
                        self.link(ptr),
                    );
                    self.note_dangling(ni, self.link(ptr));
                    // `PLAYONE` draws this coarse polygon or the finer patches below, never both
                    // (`0x239C`); both are recorded, and their areas ranked alike.
                    self.note_ground_leaf(ni.saturating_add(GROUND_COARSE_LEAF));
                    self.push_step(ni, Split::Ground, 0);
                    self.walk_scn(self.link(ptr), (cx, cy, cz), deeper);
                    self.path.pop();
                    self.push_step(ni, Split::Ground, 1);
                    ni = self.link(next);
                }
                14 => {
                    // SP_GLEAF: draws its polygon, then continues (image `0x23F6`, `0x23FC`).
                    let Some([next]) = scn_operands(words, ni) else {
                        self.note(ni, ScnStopReason::Malformed);
                        break;
                    };
                    self.note_ground_leaf(ni);
                    ni = self.link(next);
                }
                20 => {
                    // SP_LIST: child nodes up to a 0 word. It has no `next`, so the branch ends
                    // at the terminator; the word after it is the list's own child in retail
                    // data, and walking on would walk that child twice.
                    let Some(mut curr) = ni.checked_add(1) else {
                        self.note(ni, ScnStopReason::Malformed);
                        break;
                    };
                    let mut index = 0u16;
                    while let Some(&child) = words.get(curr)
                        && child != 0
                    {
                        self.note_dangling(ni, self.link(child));
                        self.push_step(ni, Split::List, index);
                        self.walk_scn(self.link(child), (cx, cy, cz), deeper);
                        self.path.pop();
                        index = index.saturating_add(1);
                        if self.halted {
                            return;
                        }
                        let Some(next) = curr.checked_add(1) else {
                            return;
                        };
                        curr = next;
                    }
                    // A list cut off by the end of the file has no terminator.
                    if words.get(curr).is_none() {
                        self.note(ni, ScnStopReason::Malformed);
                    }
                    break;
                }
                _ => {
                    self.note(ni, ScnStopReason::Malformed);
                    break;
                }
            }
        }
        // A `next` pointer that left the file ended the loop; a null one is the normal end.
        self.note_dangling(last, ni);
    }

    /// Records the Ground polygon of the leaf laid out at word `leaf` (an `SP_GLEAF`, or an
    /// `SP_GROUND`'s coarse leaf), with the current path; a leaf without a polygon (colour
    /// word 0) or cut off by the end of the file is skipped.
    fn note_ground_leaf(&mut self, leaf: usize) {
        if self.record_shapes.is_some() {
            return;
        }
        let word = |k: usize| self.words.get(leaf.checked_add(k)?).copied();
        let (Some(colour), Some(count)) = (word(LEAF_COLOUR), word(LEAF_COLOUR.saturating_add(1)))
        else {
            return;
        };
        let colour = scn_u16(colour);
        let count = usize::from(scn_u16(count));
        if colour == 0 || count > LEAF_MAX_CORNERS {
            return;
        }
        let Some(anchors) = (0..count)
            .map(|k| {
                word(LEAF_COLOUR.saturating_add(2).saturating_add(k))
                    .map(|w| usize::from(scn_u16(w)) / ANCHOR_STRIDE)
            })
            .collect::<Option<Vec<usize>>>()
        else {
            return;
        };
        let (Some(nx), Some(ny), Some(nz), Some(lo), Some(hi)) =
            (word(2), word(3), word(4), word(5), word(6))
        else {
            return;
        };
        let distance = i32::from(scn_u16(lo)) | (i32::from(scn_u16(hi)) << 16);
        let plane = ([scn_i16(nx), scn_i16(ny), scn_i16(nz)], distance);
        let path = self.intern_path();
        let [colour, _] = colour.to_le_bytes();
        self.ground_leaves.push(GroundLeaf {
            leaf,
            path,
            colour,
            anchors,
            plane,
        });
    }

    /// Records the `SP_GROUND` node at `ni`, once, with the chain of patches at `first`.
    fn note_ground(&mut self, ni: usize, splitdist: i32, centre: [i32; 3], first: usize) {
        let words = self.words;
        let (mut patches, mut all_leaves) = (0usize, true);
        let mut fine_leaves = Vec::new();
        let mut at = first;
        // A chain longer than the file holds a cycle.
        while at != 0 && patches <= words.len() {
            patches = patches.saturating_add(1);
            let Some(&op) = words.get(at) else {
                all_leaves = false;
                break;
            };
            if op == 14 {
                fine_leaves.push(at);
            } else {
                all_leaves = false;
            }
            let link = match op {
                14 => words.get(at.saturating_add(1)),
                12 => words.get(at.saturating_add(7)),
                _ => break,
            };
            let Some(&link) = link else { break };
            at = self.link(link);
        }
        self.grounds.entry(ni).or_insert_with(|| GroundNode {
            node: ni,
            splitdist,
            centre,
            patches,
            all_leaves,
            coarse_leaf: ni.saturating_add(GROUND_COARSE_LEAF),
            fine_leaves,
        });
    }

    /// Records [`ScnStopReason::Malformed`] against the node at `holder` when `target` is a
    /// non-null pointer outside the file. A null pointer is the normal end of a chain and records
    /// nothing.
    fn note_dangling(&mut self, holder: usize, target: usize) {
        if target != 0 && self.words.get(target).is_none() {
            self.note(holder, ScnStopReason::Malformed);
        }
    }
}

/// The `N` operand words after the `SCENERY.scn` opcode at `ni`, or `None` past the end.
pub(super) fn scn_operands<const N: usize>(words: &[i32], ni: usize) -> Option<[i32; N]> {
    words.get(ni.checked_add(1)?..)?.first_chunk().copied()
}

/// The low half of a `SCENERY.scn` word, where the format keeps a 16-bit operand.
pub(super) fn scn_u16(word: i32) -> u16 {
    let [lo, hi, ..] = word.to_le_bytes();
    u16::from_le_bytes([lo, hi])
}

/// The low half of a `SCENERY.scn` word read as a signed 16-bit operand.
pub(super) fn scn_i16(word: i32) -> i32 {
    i32::from(scn_u16(word).cast_signed())
}

/// Words from a Ground leaf's type word to its colour word; the count and the anchor
/// pointers follow it (`research/playone-exe/world-scene.md` section 2: byte `+0x0E`).
const LEAF_COLOUR: usize = 7;
/// Words from an `SP_GROUND` node to its coarse leaf (image `0x23BC`: `add bp, 0x0C`).
const GROUND_COARSE_LEAF: usize = 6;
/// Bytes per anchor record: a polygon's anchor pointer is this times the anchor's index.
const ANCHOR_STRIDE: usize = 0x1C;
/// The most corners a Ground polygon is read with; `MAP.BIN` holds eight slots a record.
const LEAF_MAX_CORNERS: usize = 8;

#[cfg(test)]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "the fixture builders index and offset small constant word layouts"
)]
mod tests;

/// The chain-id cache in `place`: a chain revisited after a nested chain was popped reuses its
/// id, and siblings under one chain share it.
#[cfg(test)]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "the fixture builder indexes and offsets small constant word layouts"
)]
mod chain_cache_tests {
    use super::*;
    use crate::contracts::{NodeKind, SodVertex, VisibilityCondition};

    /// Stand-in shape of the outer `SP_1NODE`.
    const OUTER: u16 = 0x0200;
    /// Stand-in shape of the inner `SP_1NODE`.
    const INNER: u16 = 0x0300;
    /// Shapes of the three leaves; distinct so `dedup` keeps each.
    const L1: u16 = 0x0105;
    const L2: u16 = 0x0106;
    const L3: u16 = 0x0107;

    /// `words` as `SCENERY.scn` bytes.
    fn scn(words: &[i32]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    /// A byte pointer to word `word`.
    fn ptr(word: usize) -> i32 {
        i32::try_from(word * 2).unwrap()
    }

    /// A one-vertex shape, enough for the archive to hold an id.
    fn shape() -> SodModelIr {
        let mut ir = SodModelIr::new("PROP");
        ir.vertices.push(SodVertex {
            position: [1.0, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            palette_index: 1,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        });
        ir.allocate_node(
            "BASE",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 1,
                index_offset: 0,
                index_count: 0,
                is_decal: false,
            },
        );
        ir
    }

    #[test]
    fn a_chain_revisited_after_a_nested_chain_reuses_its_id() {
        // SP_POS(-300, 0, 0) -> outer SP_1NODE (OUTER, ext 10, split 105) -> SP_LIST of
        // [L1, inner SP_1NODE (INNER, ext 400, split 50) -> L2, L3]. An eye at x = 600 keeps
        // both branches of both nodes.
        let words = [
            0, // 0: the leading word
            0, // 1: SP_POS
            -300,
            0,
            0,                // 2..4: to raw x = -300
            ptr(6),           // 5: next
            2,                // 6: outer SP_1NODE
            i32::from(OUTER), // 7
            10,               // 8: ext
            105,              // 9: splitdist
            ptr(11),          // 10: the near branch
            20,               // 11: SP_LIST
            ptr(16),          // 12: L1
            ptr(18),          // 13: inner SP_1NODE
            ptr(25),          // 14: L3
            0,                // 15: list terminator
            10,               // 16: L1 leaf
            i32::from(L1),    // 17
            2,                // 18: inner SP_1NODE
            i32::from(INNER), // 19
            400,              // 20: ext
            50,               // 21: splitdist
            ptr(23),          // 22: its near branch
            10,               // 23: L2 leaf
            i32::from(L2),    // 24
            10,               // 25: L3 leaf
            i32::from(L3),    // 26
        ];
        let shapes: HashMap<u16, SodModelIr> = [OUTER, INNER, L1, L2, L3]
            .into_iter()
            .map(|id| (id, shape()))
            .collect();
        let placements = place_props(
            scn(&words).as_slice(),
            &shapes,
            &LodSpan::path(&[[600.0, 0.0, 0.0]], 1, CORNER_DEPTH_FLOOR),
            1,
        );
        let outer_far = LodGate {
            raw: [-300, 0, 0],
            ext: 10,
            splitdist: 105,
            near: false,
        };
        let outer_near = LodGate {
            near: true,
            ..outer_far
        };
        let inner_far = LodGate {
            raw: [-300, 0, 0],
            ext: 400,
            splitdist: 50,
            near: false,
        };
        let inner_near = LodGate {
            near: true,
            ..inner_far
        };
        assert_eq!(
            placements.props.iter().map(|p| p.shape).collect::<Vec<_>>(),
            [OUTER, L1, INNER, L2, L3]
        );
        assert_eq!(
            placements.props.iter().map(|p| p.chain).collect::<Vec<_>>(),
            [1, 2, 3, 4, 2]
        );
        assert_eq!(
            placements.chains,
            [
                Vec::new(),
                vec![outer_far],
                vec![outer_near],
                vec![outer_near, inner_far],
                vec![outer_near, inner_near],
            ]
        );
        assert_first_seen(&placements);
    }

    /// The old lookup's contract, which the cache must keep: `chains` holds each chain once,
    /// the empty one first, and the placements name new chains in first-seen order.
    fn assert_first_seen(placements: &Placements) {
        let mut seen = vec![Vec::new()];
        for p in &placements.props {
            let chain = placements
                .chains
                .get(p.chain as usize)
                .expect("an id in chains");
            if !seen.contains(chain) {
                seen.push(chain.clone());
            }
            assert_eq!(seen.iter().position(|c| c == chain), Some(p.chain as usize));
        }
        assert_eq!(seen, placements.chains);
    }
}
