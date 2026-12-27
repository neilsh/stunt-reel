//! The `drawn` and `footprint` kinds (#3453), and four drawings laid out by hand from the prop
//! sheet's top view: a rail bed, two town street grids and a pier-side plaza with pools.
//!
//! Every position is `(a, b)` in shares of that top view: `a` runs left to right, `b` top to
//! bottom. The sheet's top view draws `-x` to the right and `+z` up, so the one helper [`pt`]
//! maps `(a, b)` to the box shares `(1 - a, 1 - b)`; every piece below goes through it.
//!
//! Pieces tile without overlapping where they can (rail-bed strips, street crossings cut in
//! one direction, plaza and lawn bands split around pools, roofs and trees), each quad two
//! triangles at most, so the counts stay inside their budgets.

use serde::Deserialize;

use super::pieces;
use super::road::Paving;
use crate::prelude::*;

/// Which drawing a `drawn` tile draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Drawing {
    /// A town seen from far off: thin streets over bare ground, with roof and tree patches.
    TownGrid,
    /// A far town's streets over its whole extent, with sparse roofs and trees.
    FarTownGrid,
    /// A railway bed: ballast, two rails and the sleepers between them only.
    RailBed,
    /// A far railway bed: ballast and two rails, without sleepers.
    FarRailBed,
    /// Concrete with two pale bays (#3453).
    ConcreteBays,
    /// A grey square cut by a triangle, with edge and mark lines (#3453).
    CutJunction,
    /// A grey hexagon with two cuts (#3453).
    CutHexagon,
    /// A grey loop round a field, with edge and dash lines (#3453).
    GreyFieldLoop,
    /// The loop above mirrored, with a road out its far side (#3453).
    GreyFieldMirror,
    /// Two thin grey bands bending across the tile (#3453).
    PairedBands,
    /// The paired bands turned the other way (#3453).
    PairedBandsTurned,
    /// A grey and concrete yard with pale pads (#3453).
    ConcreteYard,
    /// A grass park crossed by pale paths (#3453).
    ParkPaths,
    /// A field yard with a clay diamond and white marks (#3453).
    DiamondYard,
    /// A pale yard with a field floor and a cyan pool (#3453).
    PoolYard,
    /// A pale yard with an earth khaki pond (#3453).
    PondYard,
    /// A pale yard with a field floor and a small water and white mark (#3453).
    PoolPondYard,
    /// A painted square loop with a tail running to the side (#3453).
    LoopTail,
    /// Concrete with two groups of short white lines (#3453).
    MarkedConcrete,
    /// One grey slant filling the tile (#3453).
    GreySlant,
    /// Apron and dark tarmac octagons (#3453).
    ApronOctagons,
}

/// Which drawn outline a `footprint` tile draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Footprint {
    /// A pier-side plaza and lawn with two pools and mooring booms.
    PoolSteps,
    /// An L of ridged roofs over warm paving.
    LShapedRoofs,
    /// A wider L of ridged roofs over warm paving.
    LWideRoofs,
    /// Three stepped bands of ridged roofs over warm paving.
    SteppedRoofs,
    /// A slanted ridged roof beside a triangular lawn.
    SlantRoofLawn,
    /// A notched paved block with a lawn and a rimmed pool.
    NotchPoolLawn,
    /// Three steps of ridged roofs on warm paving.
    StepDownRoofs,
    /// A park lawn with a rimmed pond and grey roads.
    ParkPond,
    /// A plant's yards, dark basin and thin lines.
    PlantYards,
    /// A dock basin: warm quays round dark water.
    DockBasin,
    /// A striped stadium field with white lines and goal boxes.
    StadiumField,
}

/// Warm paving, ballast and paving joints.
pub(super) const PAVING_WARM: Colour = Colour::rgb(133, 120, 120);
pub(super) const CONCRETE: Colour = Colour::rgb(136, 128, 128);
pub(super) const BALLAST: Colour = Colour::rgb(92, 80, 80);
pub(super) const PAVING_JOINT: Colour = Colour::rgb(150, 136, 134);

/// The canvas metre point `[x, z]` of the top-view share `(a, b)`.
fn pt(bounds: Box3, a: f32, b: f32) -> [f32; 2] {
    super::at(bounds, 1.0 - a, 1.0 - b)
}

/// Adds the quad `(a, b)` corners in perimeter order.
fn quad(c: &mut Paving, bounds: Box3, corners: [(f32, f32); 4], colour: Colour) {
    c.quad(corners.map(|(a, b)| pt(bounds, a, b)), colour);
}

/// Adds the axis-aligned rectangle `a0..a1` by `b0..b1`.
fn rect(c: &mut Paving, bounds: Box3, a0: f32, b0: f32, a1: f32, b1: f32, colour: Colour) {
    quad(c, bounds, [(a0, b0), (a1, b0), (a1, b1), (a0, b1)], colour);
}

/// Adds a thin line from `(a, b)` to `(a, b)`, `width_m` metres wide, ends cut square.
fn line(
    c: &mut Paving,
    bounds: Box3,
    from: (f32, f32),
    to: (f32, f32),
    width_m: f32,
    colour: Colour,
) {
    let (p, q) = (pt(bounds, from.0, from.1), pt(bounds, to.0, to.1));
    let d = [q[0] - p[0], q[1] - p[1]];
    let len = d[0].hypot(d[1]).max(1e-6);
    let n = [-d[1] / len * width_m * 0.5, d[0] / len * width_m * 0.5];
    let [hx, hz] = [bounds.size()[0] * 0.5, bounds.size()[2] * 0.5];
    c.quad(
        [
            [p[0] - n[0], p[1] - n[1]],
            [q[0] - n[0], q[1] - n[1]],
            [q[0] + n[0], q[1] + n[1]],
            [p[0] + n[0], p[1] + n[1]],
        ]
        .map(|[x, z]| [x.clamp(-hx, hx), z.clamp(-hz, hz)]),
        colour,
    );
}

/// Paints the `drawing` or `footprint` tile named.
pub(super) fn paint(bounds: Box3, drawing: Option<Drawing>, footprint: Option<Footprint>) -> Model {
    match (drawing, footprint) {
        (Some(Drawing::RailBed), _) => rail_bed(bounds),
        (Some(Drawing::FarRailBed), _) => far_rail_bed(bounds),
        (Some(Drawing::TownGrid), _) => town_grid(bounds),
        (Some(Drawing::FarTownGrid), _) => far_town_grid(bounds),
        (Some(drawing), _) => pieces::paint(bounds, drawing),
        (_, Some(Footprint::PoolSteps)) => pool_steps(bounds),
        (_, Some(footprint)) => super::footprints::paint(bounds, footprint),
        _ => Model::new(),
    }
}

/// The rail bed: ballast over the whole box, with rails at `b` 0.26 and 0.74 and, when
/// `sleepers` is set, twelve sleepers, each half a pitch wide, kept between them, all laid as
/// decals.
fn rail_bed_model(bounds: Box3, sleepers: bool) -> Model {
    let mut c = Paving::new(bounds);
    rect(&mut c, bounds, 0.0, 0.0, 1.0, 1.0, BALLAST);
    let mut m = c.into_model();
    let mut mark = |a0: f32, b0: f32, a1: f32, b1: f32, colour| {
        let ring = [(a0, b0), (a1, b0), (a1, b1), (a0, b1)].map(|(a, b)| pt(bounds, a, b));
        pieces::decal(&mut m, &ring, colour);
    };
    // Rails 0.05 wide in `b`.
    mark(0.0, 0.235, 1.0, 0.285, swatch::CHROME);
    mark(0.0, 0.715, 1.0, 0.765, swatch::CHROME);
    if sleepers {
        for k in 0..12u8 {
            let centre = (f32::from(k) + 0.5) / 12.0;
            let (a0, a1) = (centre - 1.0 / 48.0, centre + 1.0 / 48.0);
            mark(a0, 0.285, a1, 0.715, swatch::DARK_WOOD);
        }
    }
    m
}

/// The near rail bed: ballast, two rails and twelve sleepers.
fn rail_bed(bounds: Box3) -> Model {
    rail_bed_model(bounds, true)
}

/// The far rail bed: ballast and two rails without sleepers, so long boxes do not stretch them.
fn far_rail_bed(bounds: Box3) -> Model {
    rail_bed_model(bounds, false)
}

/// Horizontal streets as `(b, a from, a to)`.
const H_STREETS: [(f32, f32, f32); 6] = [
    (0.00, 0.55, 0.80),
    (0.22, 0.20, 0.90),
    (0.43, 0.00, 0.86),
    (0.64, 0.10, 0.70),
    (0.78, 0.62, 1.00),
    (1.00, 0.34, 0.62),
];

/// Vertical streets as `(a, b from, b to)`.
const V_STREETS: [(f32, f32, f32); 9] = [
    (0.72, 0.00, 0.43),
    (0.20, 0.22, 0.43),
    (0.44, 0.22, 0.43),
    (0.90, 0.22, 0.43),
    (0.10, 0.43, 0.64),
    (0.34, 0.43, 1.00),
    (0.62, 0.43, 1.00),
    (0.86, 0.43, 0.78),
    (1.00, 0.43, 0.78),
];

/// Small roofs inside the blocks as `(a0, b0, a1, b1, colour)`.
const ROOFS: [(f32, f32, f32, f32, Colour); 42] = [
    (0.671, 0.030, 0.693, 0.048, swatch::ROOF_BROWN),
    (0.667, 0.104, 0.695, 0.120, swatch::WALL),
    (0.581, 0.018, 0.595, 0.046, swatch::BRICK),
    (0.305, 0.379, 0.323, 0.401, swatch::ROOF_BROWN),
    (0.387, 0.317, 0.409, 0.335, swatch::ROOF_BROWN),
    (0.384, 0.244, 0.412, 0.260, swatch::WALL),
    (0.233, 0.308, 0.247, 0.336, swatch::BRICK),
    (0.311, 0.242, 0.329, 0.264, swatch::BRICK),
    (0.541, 0.309, 0.559, 0.331, swatch::BRICK),
    (0.677, 0.308, 0.695, 0.330, swatch::ROOF_BROWN),
    (0.675, 0.247, 0.703, 0.263, swatch::WALL),
    (0.471, 0.238, 0.485, 0.266, swatch::WALL),
    (0.671, 0.387, 0.699, 0.403, swatch::BRICK),
    (0.742, 0.251, 0.764, 0.269, swatch::ROOF_BROWN),
    (0.746, 0.387, 0.764, 0.409, swatch::WALL),
    (0.853, 0.315, 0.881, 0.331, swatch::WALL),
    (0.139, 0.523, 0.153, 0.551, swatch::WALL),
    (0.290, 0.530, 0.312, 0.548, swatch::WALL),
    (0.128, 0.456, 0.156, 0.472, swatch::ROOF_BROWN),
    (0.216, 0.452, 0.234, 0.474, swatch::ROOF_BROWN),
    (0.132, 0.596, 0.150, 0.618, swatch::BRICK),
    (0.434, 0.592, 0.452, 0.614, swatch::WALL),
    (0.436, 0.520, 0.450, 0.548, swatch::WALL),
    (0.576, 0.590, 0.594, 0.612, swatch::WALL),
    (0.369, 0.521, 0.391, 0.539, swatch::ROOF_BROWN),
    (0.580, 0.459, 0.598, 0.481, swatch::BRICK),
    (0.802, 0.459, 0.830, 0.475, swatch::ROOF_BROWN),
    (0.807, 0.527, 0.835, 0.543, swatch::BRICK),
    (0.659, 0.522, 0.673, 0.550, swatch::ROOF_BROWN),
    (0.651, 0.455, 0.669, 0.477, swatch::BRICK),
    (0.496, 0.665, 0.524, 0.681, swatch::WALL),
    (0.511, 0.950, 0.529, 0.972, swatch::WALL),
    (0.572, 0.952, 0.594, 0.970, swatch::WALL),
    (0.433, 0.947, 0.451, 0.969, swatch::BRICK),
    (0.367, 0.811, 0.389, 0.829, swatch::ROOF_BROWN),
    (0.573, 0.739, 0.601, 0.755, swatch::ROOF_BROWN),
    (0.723, 0.660, 0.745, 0.678, swatch::ROOF_BROWN),
    (0.651, 0.660, 0.665, 0.688, swatch::ROOF_BROWN),
    (0.737, 0.726, 0.751, 0.754, swatch::WALL),
    (0.958, 0.453, 0.972, 0.481, swatch::BRICK),
    (0.886, 0.672, 0.914, 0.688, swatch::BRICK),
    (0.952, 0.660, 0.970, 0.682, swatch::WALL),
];

/// Tree squares, smaller, also inside the blocks.
const TREES: [(f32, f32); 10] = [
    (0.588, 0.181),
    (0.244, 0.259),
    (0.476, 0.400),
    (0.748, 0.326),
    (0.294, 0.607),
    (0.509, 0.540),
    (0.736, 0.530),
    (0.583, 0.679),
    (0.372, 0.742),
    (0.900, 0.600),
];

/// The town grid: streets about 2.4 m wide over bare ground, verticals cut at the
/// crossings so no two quads overlap, plus hand-placed roof and tree patches in the blocks.
fn town_grid(bounds: Box3) -> Model {
    let [sx, _, sz] = bounds.size();
    let mut c = Paving::new(bounds);
    // Half the street width, as a share of the side it runs across.
    let (ha, hb) = (1.2 / sx, 1.2 / sz);
    let hband = |b: f32| ((b - hb).max(0.0), (b + hb).min(1.0));
    let vband = |a: f32| ((a - ha).max(0.0), (a + ha).min(1.0));
    for &(b, a0, a1) in &H_STREETS {
        let (b0, b1) = hband(b);
        rect(&mut c, bounds, a0, b0, a1, b1, swatch::ROAD);
    }
    for &(a, b0, b1) in &V_STREETS {
        let (a0, a1) = vband(a);
        // The spans of this street not under a horizontal one crossing it.
        let mut spans = vec![(b0, b1)];
        for &(hb_c, ha0, ha1) in &H_STREETS {
            if a1 < ha0 || a0 > ha1 {
                continue;
            }
            let (cb0, cb1) = hband(hb_c);
            let (cut0, cut1) = (cb0.max(b0), cb1.min(b1));
            if cut1 <= cut0 {
                continue;
            }
            spans = spans
                .iter()
                .flat_map(|&(s0, s1)| {
                    let mut out = Vec::new();
                    if cut0 > s0 {
                        out.push((s0, cut0.min(s1)));
                    }
                    if cut1 < s1 {
                        out.push((cut1.max(s0), s1));
                    }
                    out
                })
                .filter(|&(s0, s1)| s1 > s0)
                .collect();
        }
        for (s0, s1) in spans {
            rect(&mut c, bounds, a0, s0, a1, s1, swatch::ROAD);
        }
    }
    for &(a0, b0, a1, b1, colour) in &ROOFS {
        rect(&mut c, bounds, a0, b0, a1, b1, colour);
    }
    for &(a, b) in &TREES {
        rect(
            &mut c,
            bounds,
            a - 0.007,
            b - 0.008,
            a + 0.007,
            b + 0.008,
            swatch::FOLIAGE_DARK,
        );
    }
    c.into_model()
}

/// Horizontal streets of the far town as `(b, a from, a to)`, over the legacy extent.
const FAR_H_STREETS: [(f32, f32, f32); 8] = [
    (0.990, 0.313, 0.500),
    (0.823, 0.313, 0.500),
    (0.656, 0.146, 0.667),
    (0.490, 0.000, 1.000),
    (0.323, 0.000, 1.000),
    (0.156, 0.146, 0.833),
    (0.010, 0.479, 0.667),
    (0.010, 0.146, 0.333),
];

/// Vertical streets of the far town as `(a, b from, b to)`.
const FAR_V_STREETS: [(f32, f32, f32); 7] = [
    (0.990, 0.333, 0.500),
    (0.823, 0.167, 0.500),
    (0.656, 0.000, 0.667),
    (0.490, 0.000, 1.000),
    (0.323, 0.000, 1.000),
    (0.156, 0.000, 0.667),
    (0.010, 0.333, 0.500),
];

/// Sparse roofs in the far town's blocks, between its streets.
const FAR_ROOFS: [(f32, f32, f32, f32, Colour); 30] = [
    (0.190, 0.170, 0.212, 0.188, swatch::ROOF_BROWN),
    (0.270, 0.170, 0.292, 0.188, swatch::WALL),
    (0.340, 0.170, 0.362, 0.188, swatch::BRICK),
    (0.460, 0.170, 0.482, 0.188, swatch::ROOF_BROWN),
    (0.550, 0.130, 0.572, 0.148, swatch::WALL),
    (0.680, 0.170, 0.702, 0.188, swatch::BRICK),
    (0.770, 0.130, 0.792, 0.148, swatch::ROOF_BROWN),
    (0.100, 0.338, 0.122, 0.356, swatch::WALL),
    (0.210, 0.297, 0.232, 0.315, swatch::BRICK),
    (0.290, 0.338, 0.312, 0.356, swatch::ROOF_BROWN),
    (0.360, 0.297, 0.382, 0.315, swatch::WALL),
    (0.450, 0.338, 0.472, 0.356, swatch::BRICK),
    (0.550, 0.297, 0.572, 0.315, swatch::ROOF_BROWN),
    (0.700, 0.338, 0.722, 0.356, swatch::WALL),
    (0.860, 0.297, 0.882, 0.315, swatch::BRICK),
    (0.120, 0.464, 0.142, 0.482, swatch::ROOF_BROWN),
    (0.220, 0.505, 0.242, 0.523, swatch::WALL),
    (0.340, 0.464, 0.362, 0.482, swatch::BRICK),
    (0.430, 0.505, 0.452, 0.523, swatch::ROOF_BROWN),
    (0.600, 0.464, 0.622, 0.482, swatch::WALL),
    (0.710, 0.505, 0.732, 0.523, swatch::BRICK),
    (0.840, 0.464, 0.862, 0.482, swatch::ROOF_BROWN),
    (0.200, 0.630, 0.222, 0.648, swatch::WALL),
    (0.340, 0.672, 0.362, 0.690, swatch::BRICK),
    (0.500, 0.630, 0.522, 0.648, swatch::ROOF_BROWN),
    (0.620, 0.672, 0.642, 0.690, swatch::WALL),
    (0.340, 0.840, 0.362, 0.858, swatch::BRICK),
    (0.450, 0.797, 0.472, 0.815, swatch::ROOF_BROWN),
    (0.340, 0.964, 0.362, 0.982, swatch::WALL),
    (0.520, 0.030, 0.542, 0.048, swatch::BRICK),
];

/// The far town: thin streets about 2.4 m wide over bare ground across the legacy
/// drawing's whole extent, verticals cut at the crossings, with sparse roofs and trees.
fn far_town_grid(bounds: Box3) -> Model {
    let [sx, _, sz] = bounds.size();
    let mut c = Paving::new(bounds);
    let (ha, hb) = (1.2 / sx, 1.2 / sz);
    let hband = |b: f32| ((b - hb).max(0.0), (b + hb).min(1.0));
    let vband = |a: f32| ((a - ha).max(0.0), (a + ha).min(1.0));
    for &(b, a0, a1) in &FAR_H_STREETS {
        let (b0, b1) = hband(b);
        rect(&mut c, bounds, a0, b0, a1, b1, swatch::ROAD);
    }
    for &(a, b0, b1) in &FAR_V_STREETS {
        let (a0, a1) = vband(a);
        let mut spans = vec![(b0, b1)];
        for &(hb_c, ha0, ha1) in &FAR_H_STREETS {
            if a1 < ha0 || a0 > ha1 {
                continue;
            }
            let (cb0, cb1) = hband(hb_c);
            let (cut0, cut1) = (cb0.max(b0), cb1.min(b1));
            if cut1 <= cut0 {
                continue;
            }
            spans = spans
                .iter()
                .flat_map(|&(s0, s1)| {
                    let mut out = Vec::new();
                    if cut0 > s0 {
                        out.push((s0, cut0.min(s1)));
                    }
                    if cut1 < s1 {
                        out.push((cut1.max(s0), s1));
                    }
                    out
                })
                .filter(|&(s0, s1)| s1 > s0)
                .collect();
        }
        for (s0, s1) in spans {
            rect(&mut c, bounds, a0, s0, a1, s1, swatch::ROAD);
        }
    }
    for &(a0, b0, a1, b1, colour) in &FAR_ROOFS {
        rect(&mut c, bounds, a0, b0, a1, b1, colour);
    }
    for &(a, b) in &[
        (0.25, 0.24),
        (0.58, 0.24),
        (0.25, 0.57),
        (0.60, 0.74),
        (0.42, 0.74),
    ] {
        rect(
            &mut c,
            bounds,
            a - 0.007,
            b - 0.008,
            a + 0.007,
            b + 0.008,
            swatch::FOLIAGE_DARK,
        );
    }
    c.into_model()
}

/// One horizontal band of the plaza or lawn: `b0..b1` with its left and right `a` edges
/// running straight from `(l0, r0)` at `b0` to `(l1, r1)` at `b1`.
struct Band {
    b0: f32,
    b1: f32,
    l0: f32,
    r0: f32,
    l1: f32,
    r1: f32,
}

/// A rectangular hole in a band, as `(a0, b0, a1, b1)`; it may run past the band's ends.
type Hole = (f32, f32, f32, f32);

/// Paints `band`, split at every hole crossing it, so the holes' ground (a pool's rim and
/// water, a roof, a tree) lies in the gaps and nothing overlaps.
fn paint_band(c: &mut Paving, bounds: Box3, band: &Band, holes: &[Hole], colour: Colour) {
    let at = |b: f32, from: f32, to: f32| from + (to - from) * (b - band.b0) / (band.b1 - band.b0);
    let left = |b: f32| at(b, band.l0, band.l1);
    let right = |b: f32| at(b, band.r0, band.r1);
    let clamped: Vec<Hole> = holes
        .iter()
        .map(|&(a0, b0, a1, b1)| {
            (
                a0,
                b0.clamp(band.b0, band.b1),
                a1,
                b1.clamp(band.b0, band.b1),
            )
        })
        .filter(|&(_, b0, _, b1)| b1 > b0)
        .collect();
    let mut cuts = vec![band.b0, band.b1];
    cuts.extend(clamped.iter().flat_map(|&(_, b0, _, b1)| [b0, b1]));
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|x, y| (*x - *y).abs() < 1e-6);
    for (&bb0, &bb1) in cuts.iter().zip(cuts.iter().skip(1)) {
        let mid = f32::midpoint(bb0, bb1);
        let mut active: Vec<Hole> = clamped
            .iter()
            .copied()
            .filter(|&(_, b0, _, b1)| b0 <= mid && mid <= b1)
            .collect();
        active.sort_by(|x, y| x.0.total_cmp(&y.0));
        // Each piece runs from its left side to its right; the outer sides follow the band's
        // slanted edges and the others are hole edges.
        let lefts =
            core::iter::once((left(bb0), left(bb1))).chain(active.iter().map(|h| (h.2, h.2)));
        let rights = active
            .iter()
            .map(|h| (h.0, h.0))
            .chain(core::iter::once((right(bb0), right(bb1))));
        for ((l0, l1), (r0, r1)) in lefts.zip(rights) {
            if (r0 - l0).abs() > 1e-6 || (r1 - l1).abs() > 1e-6 {
                quad(
                    c,
                    bounds,
                    [(l0, bb0), (r0, bb0), (r1, bb1), (l1, bb1)],
                    colour,
                );
            }
        }
    }
}

/// The pier-side plaza: its paved polygon and the lawn below it as bands split around the
/// pools, the roofs and the trees, the pools framed in white, and four mooring booms.
fn pool_steps(bounds: Box3) -> Model {
    let [sx, _, sz] = bounds.size();
    let mut c = Paving::new(bounds);
    let plaza = PAVING_WARM;
    // The pools' water rectangles and the white rim's outer rectangle around each.
    let rim = |a0: f32, b0: f32, a1: f32, b1: f32| HolePair {
        water: (a0, b0, a1, b1),
        outer: (a0 - 1.8 / sx, b0 - 1.8 / sz, a1 + 1.8 / sx, b1 + 1.8 / sz),
    };
    let pool1 = rim(0.36, 0.325, 0.50, 0.39);
    let pool2 = rim(0.62, 0.235, 0.92, 0.275);
    // Two paving joints across the open plaza.
    let joint1: Hole = (0.04, 0.548, 0.60, 0.555);
    let joint2: Hole = (0.566, 0.45, 0.576, 0.54);
    // Ridged roofs in a row near the right edge, and trees on the lawn.
    let roofs: [Hole; 3] = [
        (0.70, 0.46, 0.90, 0.54),
        (0.70, 0.58, 0.90, 0.66),
        (0.70, 0.74, 0.90, 0.82),
    ];
    let tree1: Hole = (0.22, 0.735, 0.26, 0.76);
    let tree2: Hole = (0.68, 0.885, 0.72, 0.905);
    let tree3: Hole = (0.38, 0.79, 0.42, 0.81);
    // The plaza's bands, top to bottom, stepped down to the left.
    let [roof1, roof2, roof3] = roofs;
    let band = |b0, b1, l0, r0, l1, r1| Band {
        b0,
        b1,
        l0,
        r0,
        l1,
        r1,
    };
    let bands: [(Band, &[Hole]); 7] = [
        (band(0.21, 0.31, 0.55, 1.0, 0.55, 1.0), &[pool2.outer]),
        (band(0.31, 0.40, 0.30, 1.0, 0.30, 1.0), &[pool1.outer]),
        (
            band(0.40, 0.72, 0.0, 1.0, 0.0, 1.0),
            &[pool1.outer, roof1, roof2, joint1, joint2],
        ),
        (band(0.72, 0.77, 0.38, 1.0, 0.50, 1.0), &[roof3]),
        (band(0.77, 0.86, 0.50, 1.0, 0.50, 1.0), &[roof3]),
        (band(0.86, 0.93, 0.87, 1.0, 0.87, 1.0), &[]),
        (band(0.93, 1.0, 0.87, 1.0, 1.0, 1.0), &[]),
    ];
    for (band, holes) in &bands {
        paint_band(&mut c, bounds, band, holes, plaza);
    }
    for joint in [joint1, joint2] {
        rect(
            &mut c,
            bounds,
            joint.0,
            joint.1,
            joint.2,
            joint.3,
            PAVING_JOINT,
        );
    }
    for (a0, b0, a1, b1) in roofs {
        let ridge = f32::midpoint(b0, b1);
        rect(&mut c, bounds, a0, b0, a1, ridge, swatch::BRICK);
        rect(&mut c, bounds, a0, ridge, a1, b1, swatch::ROOF_BROWN);
    }
    // The lawn's bands: below the plaza's inner edge, above its diagonal from (0, 0.72).
    let lawn_bands: [(Band, &[Hole]); 4] = [
        (
            Band {
                b0: 0.72,
                b1: 0.77,
                l0: 0.0,
                r0: 0.38,
                l1: 0.05 / 0.28,
                r1: 0.50,
            },
            &[tree1],
        ),
        (
            Band {
                b0: 0.77,
                b1: 0.86,
                l0: 0.05 / 0.28,
                r0: 0.50,
                l1: 0.14 / 0.28,
                r1: 0.50,
            },
            &[tree3],
        ),
        (
            Band {
                b0: 0.86,
                b1: 0.93,
                l0: 0.14 / 0.28,
                r0: 0.87,
                l1: 0.21 / 0.28,
                r1: 0.87,
            },
            &[tree2],
        ),
        (
            Band {
                b0: 0.93,
                b1: 1.0,
                l0: 0.21 / 0.28,
                r0: 0.87,
                l1: 1.0,
                r1: 1.0,
            },
            &[],
        ),
    ];
    for (band, holes) in &lawn_bands {
        paint_band(&mut c, bounds, band, holes, swatch::GRASS);
    }
    // Each pool: a white rim frame in the hole the bands left, water inside it.
    for pool in [&pool1, &pool2] {
        let (oa0, ob0, oa1, ob1) = pool.outer;
        let (wa0, wb0, wa1, wb1) = pool.water;
        rect(&mut c, bounds, oa0, ob0, oa1, wb0, swatch::WHITE);
        rect(&mut c, bounds, oa0, wb1, oa1, ob1, swatch::WHITE);
        rect(&mut c, bounds, oa0, wb0, wa0, wb1, swatch::WHITE);
        rect(&mut c, bounds, wa1, wb0, oa1, wb1, swatch::WHITE);
        rect(&mut c, bounds, wa0, wb0, wa1, wb1, swatch::WATER);
    }
    for hole in [tree1, tree2, tree3] {
        rect(
            &mut c,
            bounds,
            hole.0,
            hole.1,
            hole.2,
            hole.3,
            swatch::FOLIAGE_DARK,
        );
    }
    // Straight finger piers up from the steps, each with a short head.
    for (a, root, tip) in [
        (0.14, 0.40, 0.17),
        (0.43, 0.31, 0.09),
        (0.68, 0.21, 0.0),
        (0.90, 0.21, 0.07),
    ] {
        line(
            &mut c,
            bounds,
            (a, root - 0.008),
            (a, tip + 0.012),
            3.0,
            swatch::CHROME,
        );
        rect(
            &mut c,
            bounds,
            a - 0.035,
            tip,
            a + 0.035,
            tip + 0.012,
            swatch::CHROME,
        );
    }
    c.into_model()
}

/// A pool's water rectangle and its rim's outer rectangle.
struct HolePair {
    water: Hole,
    outer: Hole,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_drawing_stays_within_its_triangle_limit() {
        type Case = (fn(Box3) -> Model, [f32; 3], usize);
        let cases: [Case; 4] = [
            (rail_bed, [4.0, 0.0, 1.0], 60),
            (far_rail_bed, [16.0, 0.0, 1.0], 12),
            (town_grid, [416.0, 0.0, 336.0], 200),
            (pool_steps, [336.0, 0.0, 588.0], 200),
        ];
        for (model, size, limit) in cases {
            let bounds = Box3::from_size(size).unwrap_or_else(|e| panic!("{e}"));
            let tris = model(bounds)
                .finish_with(size, FitMode::Exact)
                .triangles
                .len();
            assert!(tris <= limit, "{tris} > {limit}");
        }
    }

    #[test]
    fn far_rail_bed_keeps_ballast_and_rails_without_sleepers() {
        let count_colour = |model: fn(Box3) -> Model, size: [f32; 3], colour: Colour| {
            let bounds = Box3::from_size(size).unwrap_or_else(|e| panic!("{e}"));
            let mesh = model(bounds).finish_with(size, FitMode::Exact);
            mesh.corner_colours
                .iter()
                .filter(|tri| tri.iter().all(|c| *c == colour.0))
                .count()
        };
        assert_eq!(count_colour(far_rail_bed, [16.0, 0.0, 1.0], BALLAST), 2);
        assert_eq!(
            count_colour(far_rail_bed, [16.0, 0.0, 1.0], swatch::CHROME),
            4
        );
        assert_eq!(
            count_colour(far_rail_bed, [16.0, 0.0, 1.0], swatch::DARK_WOOD),
            0
        );
        assert_eq!(count_colour(rail_bed, [4.0, 0.0, 1.0], BALLAST), 2);
        assert_eq!(count_colour(rail_bed, [4.0, 0.0, 1.0], swatch::CHROME), 4);
        assert_eq!(
            count_colour(rail_bed, [4.0, 0.0, 1.0], swatch::DARK_WOOD),
            24
        );
    }
}
