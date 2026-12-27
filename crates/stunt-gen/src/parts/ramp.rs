//! Ramps: a closed slab sloping up from a ground point to a top point, and roads on banks: a
//! grass bank, its road slab and the markings on it, each following a centreline of stations.

use crate::colour::Colour;
use crate::model::{Look, Model, ShadedSolid};
use crate::parts::mark::{UP, quad_frame, together};
use crate::recipe::Budget;
use crate::solid::{Face, Solid, dot, facet};
use crate::space::{Box3, Side};

/// How far off a mark's plane its slab's top may be, in metres: a mitred slab sags below its path
/// on a climbing bend.
const MARK_REACH: f32 = 1.0;

/// A mark's four corners, in order round it.
type Strip = [[f32; 3]; 4];

/// A mark and the index of the slab it lies on.
type OnSlab = (usize, Strip);

/// The greatest vertical thickness of a ramp slab, in metres.
const THICK: f32 = 0.1;

/// A ramp `width` across from the ground point `from`, its underside, up to the top point `to`,
/// its top, at most `THICK` thick.
///
/// Its thickness is limited to the available rise so its walking surface never slopes down. A
/// ramp with no rise or horizontal run, no positive width, or no representable slab is empty.
#[must_use]
pub fn ramp(from: [f32; 3], to: [f32; 3], width: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    let dx = to[0] - from[0];
    let dz = to[2] - from[2];
    let run = dx.hypot(dz);
    let w = width.abs();
    if !run.is_finite() || run <= 0.0 || !w.is_finite() || w <= 0.0 {
        return model;
    }
    let Some((low_y, high_y)) = ramp_levels(from[1], to[1]) else {
        return model;
    };
    // The slab is `w` across horizontally, its exact underside starts at `from` and its exact
    // top ends at `to`.
    let horizontal = w / 2.0;
    let side = [-dz / run * horizontal, dx / run * horizontal];
    let low = [from[0], from[2]];
    let high = [to[0], to[2]];
    let solid = closed_slab(
        [
            [low[0] - side[0], low[1] - side[1]],
            [low[0] + side[0], low[1] + side[1]],
        ],
        [
            [high[0] - side[0], high[1] - side[1]],
            [high[0] + side[0], high[1] + side[1]],
        ],
        low_y,
        high_y,
    );
    if nondegenerate(&solid) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// A ramp filling `bounds` and rising toward `rise_toward`, its low end on the opposite side.
///
/// For example, `Side::N` starts at `bounds.min()[2]` and reaches `bounds.max()[1]` at
/// `bounds.max()[2]`, spanning the full width in `x`. Returns an empty model when `bounds` has no
/// height or no horizontal footprint, or no representable slab thickness or width.
#[must_use]
pub fn ramp_in(bounds: Box3, rise_toward: Side, colour: Colour) -> Model {
    let mut model = Model::new();
    if bounds.height() <= 0.0 || bounds.width() <= 0.0 || bounds.length() <= 0.0 {
        return model;
    }
    let min = bounds.min();
    let max = bounds.max();
    let Some((low_y, high_y)) = ramp_levels(min[1], max[1]) else {
        return model;
    };
    let (low, high) = match rise_toward {
        Side::E => (
            [[min[0], min[2]], [min[0], max[2]]],
            [[max[0], min[2]], [max[0], max[2]]],
        ),
        Side::W => (
            [[max[0], max[2]], [max[0], min[2]]],
            [[min[0], max[2]], [min[0], min[2]]],
        ),
        Side::N => (
            [[max[0], min[2]], [min[0], min[2]]],
            [[max[0], max[2]], [min[0], max[2]]],
        ),
        Side::S => (
            [[min[0], max[2]], [max[0], max[2]]],
            [[min[0], min[2]], [max[0], min[2]]],
        ),
    };
    let solid = closed_slab(low, high, low_y, high_y);
    if nondegenerate(&solid) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// A point on a bank's centreline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    /// The plan position `[x, z]`, metres in the model frame.
    pub at: [f32; 2],
    /// The top height there, metres.
    pub top: f32,
}

/// Which sides of a bank slope down.
///
/// A side that does not slope stands vertical.
/// `Left` is the side toward `[d[1], -d[0]]` for a segment's plan direction `d = [dx, dz]`.
/// `Right` is the other side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flanks {
    /// Both sides slope.
    Both,
    /// Only the left side slopes.
    Left,
    /// Only the right side slopes.
    Right,
    /// Neither side slopes.
    None,
}

impl Flanks {
    /// Whether the `[left, right]` sides slope.
    const fn slopes(self) -> [bool; 2] {
        match self {
            Self::Both => [true, true],
            Self::Left => [true, false],
            Self::Right => [false, true],
            Self::None => [false, false],
        }
    }
}

/// A bank's cross-section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bank {
    /// Half the level top's width, metres.
    pub half_top: f32,
    /// The horizontal run of each sloping flank per metre of height.
    pub run: f32,
    /// The share of the height where each flank breaks into a steeper upper facet.
    ///
    /// Zero gives one facet.
    pub knee: f32,
    /// The share of `run` spent above the knee.
    pub knee_run: f32,
    /// The sides that slope.
    pub flanks: Flanks,
    /// The least top height, so a ground-level end keeps a face.
    pub lip: f32,
}

/// Flat road markings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marks {
    /// The edge lines' colour.
    pub edge: Colour,
    /// The centre dashes' colour.
    pub centre: Colour,
    /// The edge lines' distance in from the road edge, metres.
    pub inset: f32,
    /// The width of an edge line and of a centre dash, metres.
    pub width: f32,
    /// The length of a centre dash, metres.
    pub dash: f32,
    /// The gap between centre dashes, metres.
    pub gap: f32,
}

/// One non-zero segment of a path.
struct Segment {
    a: Station,
    b: Station,
    /// The plan direction, a unit vector.
    dir: [f32; 2],
    len: f32,
    /// The plan distance along the path to `a`, skipped segments not counted.
    start: f32,
}

impl Segment {
    /// The unit plan vector toward the left side.
    const fn left(&self) -> [f32; 2] {
        [self.dir[1], -self.dir[0]]
    }

    /// The plan point `u` metres along the segment and `s` metres to its left.
    fn plan(&self, u: f32, s: f32) -> [f32; 2] {
        let left = self.left();
        let t = u / self.len;
        [
            (self.b.at[0] - self.a.at[0]).mul_add(t, self.a.at[0]) + left[0] * s,
            (self.b.at[1] - self.a.at[1]).mul_add(t, self.a.at[1]) + left[1] * s,
        ]
    }

    /// The top height `u` metres along the segment.
    fn top_at(&self, u: f32) -> f32 {
        (self.b.top - self.a.top).mul_add(u / self.len, self.a.top)
    }
}

/// The segments of `path` with a plan length, in order.
///
/// A zero-length or non-finite segment is skipped.
fn segments(path: &[Station]) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut start = 0.0;
    for pair in path.windows(2) {
        let [a, b] = pair else { continue };
        let dx = b.at[0] - a.at[0];
        let dz = b.at[1] - a.at[1];
        let len = dx.hypot(dz);
        if !len.is_finite() || len <= 0.0 || !a.top.is_finite() || !b.top.is_finite() {
            continue;
        }
        out.push(Segment {
            a: *a,
            b: *b,
            dir: [dx / len, dz / len],
            len,
            start,
        });
        start += len;
    }
    out
}

/// A closed slab `u` metres along `seg`, spanning `s` (least, greatest) metres to its left, its
/// underside `lift` above the path's tops and `thick` thick, or `None` when it is degenerate.
fn slab_on(seg: &Segment, u: [f32; 2], s: [f32; 2], lift: f32, thick: f32) -> Option<Solid> {
    let edge = |u: f32| [seg.plan(u, s[1]), seg.plan(u, s[0])];
    let levels = |u: f32| {
        let y = seg.top_at(u) + lift;
        [y, y + thick]
    };
    let solid = closed_slab(edge(u[0]), edge(u[1]), levels(u[0]), levels(u[1]));
    nondegenerate(&solid).then_some(solid)
}

/// One side of a bank's profile from its foot up to its top edge, as `[distance from the
/// centreline, height]`.
fn flank(spec: &Bank, top: f32, slopes: bool) -> Vec<[f32; 2]> {
    if !slopes {
        return vec![[spec.half_top, 0.0], [spec.half_top, top]];
    }
    let mut points = vec![[spec.half_top + spec.run * top, 0.0]];
    if spec.knee > 0.0 {
        points.push([
            spec.half_top + spec.knee_run * spec.run * top,
            spec.knee * top,
        ]);
    }
    points.push([spec.half_top, top]);
    points
}

/// A bank's cross-section at `top` as `[distance to the left, height]` corners: the left flank
/// from its foot up, then the right flank from its top down; and how many belong to the left.
fn profile(spec: &Bank, top: f32) -> (Vec<[f32; 2]>, usize) {
    let [left, right] = spec.flanks.slopes();
    let left = flank(spec, top, left);
    let right = flank(spec, top, right);
    let split = left.len();
    let ring = left
        .into_iter()
        .chain(right.into_iter().rev().map(|[d, y]| [-d, y]))
        .collect();
    (ring, split)
}

/// The triangles capping a profile of `n` corners whose first `split` run up its left side and
/// whose rest run down its right, found by zipping the two chains from the bottom.
fn cap_tris(ring: &[[f32; 2]], split: usize) -> Vec<[usize; 3]> {
    let left: Vec<usize> = (0..split).collect();
    let right: Vec<usize> = (split..ring.len()).rev().collect();
    let height = |i: usize| ring.get(i).map_or(0.0, |p| p[1]);
    let mut tris = Vec::new();
    let (mut i, mut j) = (0, 0);
    while let (Some(&l), Some(&r)) = (left.get(i), right.get(j)) {
        match (left.get(i + 1), right.get(j + 1)) {
            (None, None) => break,
            (Some(&next), Some(&other)) if height(next) > height(other) => {
                tris.push([l, r, other]);
                j += 1;
            }
            (Some(&next), _) => {
                tris.push([l, r, next]);
                i += 1;
            }
            (None, Some(&next)) => {
                tris.push([l, r, next]);
                j += 1;
            }
        }
    }
    tris
}

/// The closed solid of one bank segment, or `None` when it is degenerate.
fn bank_segment(seg: &Segment, spec: &Bank) -> Option<Solid> {
    let rings: Vec<(Vec<[f32; 2]>, usize)> = [seg.a, seg.b]
        .map(|st| profile(spec, st.top.max(spec.lip)))
        .into();
    let [(ring_a, split), (ring_b, _)] = rings.as_slice() else {
        return None;
    };
    let n = ring_a.len();
    let corner = |st: Station, [s, y]: [f32; 2]| {
        let left = seg.left();
        [st.at[0] + left[0] * s, y, st.at[1] + left[1] * s]
    };
    let mut verts: Vec<[f32; 3]> = ring_a.iter().map(|p| corner(seg.a, *p)).collect();
    verts.extend(ring_b.iter().map(|p| corner(seg.b, *p)));
    let index = |i: usize| u32::try_from(i).unwrap_or(u32::MAX);
    let mut faces = Vec::new();
    for k in 0..n {
        let k1 = (k + 1) % n;
        let (a_k, a_k1, b_k, b_k1) = (index(k), index(k1), index(n + k), index(n + k1));
        for v in [[a_k, a_k1, b_k1], [a_k, b_k1, b_k]] {
            faces.push(Face { v, smooth: false });
        }
    }
    let along = [seg.dir[0], 0.0, seg.dir[1]];
    let mut solid = Solid { verts, faces };
    for (base, outward) in [(0, -1.0), (n, 1.0)] {
        for [a, b, c] in cap_tris(ring_a, *split) {
            let mut v = [a, b, c].map(|i| index(base + i));
            let normal = facet(solid.corners(Face { v, smooth: false }));
            if dot(normal, along) * outward < 0.0 {
                v.swap(1, 2);
            }
            solid.faces.push(Face { v, smooth: false });
        }
    }
    nondegenerate(&solid).then_some(solid)
}

/// The bank solids of `path`, one per segment, in order.
fn bank_solids(path: &[Station], spec: &Bank) -> Vec<Solid> {
    segments(path)
        .iter()
        .filter_map(|seg| bank_segment(seg, spec))
        .collect()
}

/// A grass bank along `path`: one closed solid per segment, in `colour`.
///
/// Each segment's cross-section, taken square to it in plan, is lofted linearly from one station to the next.
/// The level top is `half_top` either side of the centreline, at `max(top, lip)`.
/// Each sloping flank falls to the ground `run × top` beyond the top edge, in two facets when `knee > 0`.
/// The upper facet covers the top `1 − knee` of the height in a horizontal run of `knee_run × run × top`.
/// A side that does not slope stands vertical.
/// A zero-length segment is skipped, and fewer than two distinct stations give an empty model.
/// A segment costs 20 triangles with a knee and both flanks sloping, 12 without a knee.
#[must_use]
pub fn bank(path: &[Station], spec: Bank, colour: Colour) -> Model {
    let mut model = Model::new();
    for solid in bank_solids(path, &spec) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// The road slabs of `path`, one per segment, in order.
fn road_solids(path: &[Station], half: f32, thick: f32) -> Vec<Solid> {
    segments(path)
        .iter()
        .filter_map(|seg| slab_on(seg, [0.0, seg.len], [-half, half], 0.0, thick))
        .collect()
}

/// A road on `path`: one closed slab per segment, in `colour`.
///
/// Its underside is on the stations' tops and its top `thick` above them, `half` either side of the centreline.
/// A zero-length segment is skipped.
/// A segment costs 12 triangles.
/// A bank raises its top to its `lip`, so a caller whose tops can fall below the lip passes this path with them raised too.
#[must_use]
pub fn road(path: &[Station], half: f32, thick: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    for solid in road_solids(path, half, thick) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// The corners of a flat strip on `seg`'s top, `u` metres along it and spanning `s` (least,
/// greatest) metres to its left, or `None` when it has no area.
fn strip_on(seg: &Segment, u: [f32; 2], s: [f32; 2]) -> Option<[[f32; 3]; 4]> {
    if u[1] <= u[0] || s[1] <= s[0] {
        return None;
    }
    Some(
        [(u[0], s[0]), (u[1], s[0]), (u[1], s[1]), (u[0], s[1])].map(|(u, s)| {
            let [x, z] = seg.plan(u, s);
            [x, seg.top_at(u), z]
        }),
    )
}

/// Lays `strip` on `model` as a decal of `slab` alone, `false` when `budget` cannot pay for it.
///
/// Marking one slab keeps a mark from being laid twice where slabs overlap at a bend, and off a
/// road that branches from this one. A strip too small to lay is left out.
fn lay_strip(
    model: &mut Model,
    budget: &mut Budget,
    slab: &ShadedSolid,
    strip: Strip,
    colour: Colour,
) -> bool {
    let Some((frame, ring)) = quad_frame(strip, UP) else {
        return true;
    };
    let mut marked = Model::new();
    marked.solids.push(slab.clone());
    if !marked.takes_decal(&frame, MARK_REACH, &ring) {
        return true;
    }
    if !marked.try_decal(budget, &frame, MARK_REACH, &ring, colour) {
        return false;
    }
    marked.solids.retain(|s| s.decal.is_some());
    model.push(marked);
    true
}

/// The edge lines and the centre dashes of `path`'s road markings, each a flat strip on its top.
fn mark_strips(path: &[Station], half: f32, marks: &Marks) -> (Vec<OnSlab>, Vec<OnSlab>) {
    let segs = segments(path);
    let mut edges = Vec::new();
    for (i, seg) in segs.iter().enumerate() {
        let outer = half - marks.inset;
        let inner = outer - marks.width;
        for s in [[inner, outer], [-outer, -inner]] {
            edges.extend(strip_on(seg, [0.0, seg.len], s).map(|strip| (i, strip)));
        }
    }
    let mut dashes = Vec::new();
    let period = marks.dash + marks.gap;
    if marks.dash > 0.0
        && marks.width > 0.0
        && marks.gap >= 0.0
        && period.is_finite()
        && period > 0.0
    {
        let dash_half = marks.width / 2.0;
        'path: for (i, seg) in segs.iter().enumerate() {
            // The first dash starting at or after this segment's start; a dash that runs past
            // its segment's end stops there.
            let mut k = (seg.start / period).ceil();
            loop {
                // Past 2^24 dashes a step of one no longer moves `k`.
                if k + 1.0 <= k {
                    break 'path;
                }
                let t = k * period - seg.start;
                if t >= seg.len {
                    break;
                }
                let from = t.max(0.0);
                let to = (t + marks.dash).min(seg.len);
                k += 1.0;
                let dash = strip_on(seg, [from, to], [-dash_half, dash_half]);
                dashes.extend(dash.map(|strip| (i, strip)));
            }
        }
    }
    (edges, dashes)
}

/// Lays road markings on `model`'s road, `half` either side of `path`: edge lines, then centre
/// dashes.
///
/// `slabs` is that road: one slab per segment of `path`, in order, before any other solid.
/// `path`'s tops are the road's top surface, so the caller adds its road's `thick`.
/// There are two continuous edge lines `inset` in from each road edge, `width` wide, one per segment.
/// Centre dashes are `dash` long every `dash + gap` along the whole path, and one that runs past its segment's end stops there.
/// Each mark is a decal ([`Model::try_decal`]) of its segment's slab, costing two triangles, or more where the slab's own faces split it.
/// The edge lines are laid all or none; dashes follow in path order while `budget` can pay.
/// A zero-length segment is skipped.
pub fn road_marks(
    model: &mut Model,
    budget: &mut Budget,
    slabs: &Model,
    path: &[Station],
    half: f32,
    marks: Marks,
) {
    let (edges, dashes) = mark_strips(path, half, &marks);
    let before = budget.left();
    together(model, budget, |m, free| {
        for &(i, strip) in &edges {
            if let Some(slab) = slabs.solids.get(i) {
                lay_strip(m, free, slab, strip, marks.edge);
            }
        }
    });
    // Nothing spent: the edge lines did not fit, so there are no marks at all.
    if budget.left() == before {
        return;
    }
    for (i, strip) in dashes {
        if let Some(slab) = slabs.solids.get(i)
            && !lay_strip(model, budget, slab, strip, marks.centre)
        {
            break;
        }
    }
}

/// Lays a continuous line `half` either side of `path` on `model`'s road `slabs`, as
/// [`road_marks`] takes them, one decal per segment, all or none.
pub fn road_line(
    model: &mut Model,
    budget: &mut Budget,
    slabs: &Model,
    path: &[Station],
    half: f32,
    colour: Colour,
) {
    together(model, budget, |m, free| {
        for (seg, slab) in segments(path).iter().zip(&slabs.solids) {
            if let Some(strip) = strip_on(seg, [0.0, seg.len], [-half, half]) {
                lay_strip(m, free, slab, strip, colour);
            }
        }
    });
}

/// The exact bottom and top elevations at a ramp's low and high ends, or `None` when its rise or
/// representable thickness collapses.
fn ramp_levels(from: f32, to: f32) -> Option<([f32; 2], [f32; 2])> {
    let rise = to - from;
    if !rise.is_finite() || rise <= 0.0 {
        return None;
    }
    let thick = THICK.min(rise);
    let low_bottom = from;
    let low_top = (from + thick).min(to);
    let high_bottom = (to - thick).max(from);
    let high_top = to;
    if low_top <= low_bottom || high_bottom >= high_top {
        return None;
    }
    Some(([low_bottom, low_top], [high_bottom, high_top]))
}

/// A closed slab with horizontal edges `low` and `high` (each `[left, right]`) and the given
/// bottom and top elevations at its low and high ends.
fn closed_slab(
    low: [[f32; 2]; 2],
    high: [[f32; 2]; 2],
    low_y: [f32; 2],
    high_y: [f32; 2],
) -> Solid {
    Solid::box_(Box3::unit()).map(|p| {
        let high_end = p[0] > 0.0;
        let top = p[1] > 0.0;
        let right = p[2] > 0.0;
        let edge = match (high_end, right) {
            (false, false) => low[0],
            (false, true) => low[1],
            (true, false) => high[0],
            (true, true) => high[1],
        };
        let y = match (high_end, top) {
            (false, false) => low_y[0],
            (false, true) => low_y[1],
            (true, false) => high_y[0],
            (true, true) => high_y[1],
        };
        [edge[0], y, edge[1]]
    })
}

/// Whether every face of `solid` spans a nonzero area.
fn nondegenerate(solid: &Solid) -> bool {
    solid.faces.iter().all(|face| {
        let n = facet(solid.corners(*face));
        dot(n, n) > 0.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use crate::solid::cross;

    #[test]
    fn a_ramp_spans_from_its_ground_point_to_its_top() {
        let from = [1.0, 0.0, 2.0];
        let to = [7.0, 3.0, 5.0];
        let model = ramp(from, to, 2.0, Colour([140, 130, 120]));
        let bounds = model.bounds().expect("a ramp has geometry");
        assert!(
            (bounds.min()[1] - from[1]).abs() < 1e-5,
            "the foot is {:?}",
            bounds.min()
        );
        assert!(
            (bounds.max()[1] - to[1]).abs() < 1e-5,
            "the top is {:?}",
            bounds.max()
        );
        assert_eq!(model.tris(), 12, "a closed beam has twelve triangles");
    }

    #[test]
    fn ramp_in_fills_the_box_and_rises_toward_its_side() {
        let bounds = Box3::from_min_max([1.0, 2.0, 3.0], [7.0, 5.0, 11.0]).expect("a valid box");
        for side in [Side::N, Side::S, Side::E, Side::W] {
            let model = ramp_in(bounds, side, Colour([180, 170, 160]));
            let got = model.bounds().expect("a ramp in a box has geometry");
            for axis in 0..3 {
                assert!(
                    (got.min()[axis] - bounds.min()[axis]).abs() < 1e-4,
                    "{side:?} min axis {axis}"
                );
                assert!(
                    (got.max()[axis] - bounds.max()[axis]).abs() < 1e-4,
                    "{side:?} max axis {axis}"
                );
            }
            let mesh = model.finish_with([1.0; 3], FitMode::Exact);
            let high: fn([f32; 3]) -> bool = match side {
                Side::N => |p: [f32; 3]| p[2] > 10.0,
                Side::S => |p: [f32; 3]| p[2] < 4.0,
                Side::E => |p: [f32; 3]| p[0] > 6.0,
                Side::W => |p: [f32; 3]| p[0] < 2.0,
            };
            assert!(
                mesh.triangles
                    .iter()
                    .flat_map(|(corners, _)| corners.iter())
                    .filter(|p| high(**p))
                    .any(|p| (p[1] - bounds.max()[1]).abs() < 1e-4),
                "{side:?} reaches the top at its high end"
            );
        }
    }

    #[test]
    fn short_ramps_stay_in_their_box_and_never_slope_down() {
        let bounds = Box3::from_min_max([1.0, 2.0, 3.0], [7.0, 2.05, 11.0]).expect("a valid box");
        for side in [Side::N, Side::S, Side::E, Side::W] {
            let model = ramp_in(bounds, side, Colour([180, 170, 160]));
            let got = model.bounds().expect("a short ramp has geometry");
            for axis in 0..3 {
                assert!(
                    got.min()[axis] >= bounds.min()[axis] - 1e-5,
                    "{side:?} min axis {axis}: {:?} below {:?}",
                    got.min(),
                    bounds.min()
                );
                assert!(
                    got.max()[axis] <= bounds.max()[axis] + 1e-5,
                    "{side:?} max axis {axis}: {:?} above {:?}",
                    got.max(),
                    bounds.max()
                );
            }
            let (axis, low, high) = match side {
                Side::N => (2, bounds.min()[2], bounds.max()[2]),
                Side::S => (2, bounds.max()[2], bounds.min()[2]),
                Side::E => (0, bounds.min()[0], bounds.max()[0]),
                Side::W => (0, bounds.max()[0], bounds.min()[0]),
            };
            let mesh = model.finish_with([1.0; 3], FitMode::Exact);
            let mut low_top = f32::MIN;
            let mut high_top = f32::MIN;
            for p in mesh
                .triangles
                .iter()
                .flat_map(|(corners, _)| corners.iter())
            {
                if (p[axis] - low).abs() < 1e-4 {
                    low_top = low_top.max(p[1]);
                }
                if (p[axis] - high).abs() < 1e-4 {
                    high_top = high_top.max(p[1]);
                }
            }
            assert!(
                low_top > f32::MIN && high_top > f32::MIN,
                "{side:?} has vertices at both ends"
            );
            assert!(
                high_top >= low_top - 1e-5,
                "{side:?} low top {low_top} is above high top {high_top}"
            );
        }
    }

    #[test]
    fn zero_height_ramps_are_empty() {
        let bounds = Box3::from_min_max([1.0, 2.0, 3.0], [7.0, 2.0, 11.0]).expect("a valid box");
        let colour = Colour([180, 170, 160]);
        for side in [Side::N, Side::S, Side::E, Side::W] {
            let model = ramp_in(bounds, side, colour);
            assert_eq!(model.tris(), 0, "{side:?}");
            assert!(model.bounds().is_none(), "{side:?}");
        }
        for to in [[3.0, 2.0, 5.0], [3.0, 1.0, 5.0]] {
            let model = ramp([1.0, 2.0, 3.0], to, 2.0, colour);
            assert_eq!(model.tris(), 0, "ramp to {to:?}");
            assert!(model.bounds().is_none(), "ramp to {to:?}");
        }
    }

    #[test]
    fn high_ramps_stay_inside_a_one_ulp_box() {
        let colour = Colour([180, 170, 160]);
        let one_ulp: f32 = 1.0 / 8_192.0;
        for rise in [one_ulp, 2.0 * one_ulp, 1.0] {
            let bounds = Box3::from_min_max([1.0, 1_024.0, 3.0], [7.0, 1_024.0 + rise, 11.0])
                .expect("a valid box");
            for side in [Side::N, Side::S, Side::E, Side::W] {
                let model = ramp_in(bounds, side, colour);
                let got = model.bounds().expect("a nondegenerate ramp");
                assert_eq!(got, bounds, "{side:?} rise {rise}");
                assert_eq!(model.tris(), 12, "{side:?} rise {rise}");
            }
        }
    }

    #[test]
    fn ramps_with_no_representable_slab_are_empty() {
        let colour = Colour([180, 170, 160]);
        // A tenth of a metre is below one ULP at 1e8, so the thick slab collapses.
        let bounds =
            Box3::from_min_max([0.0, 1.0e8, 0.0], [4.0, 1.0e8 + 8.0, 2.0]).expect("a valid box");
        let model = ramp_in(bounds, Side::E, colour);
        assert_eq!(model.tris(), 0);
        assert!(model.bounds().is_none());
        // A metre of width is below one ULP at 1e8, so the slab has no horizontal width.
        let model = ramp([1.0e8, 0.0, 1.0e8], [1.0e8 + 8.0, 1.0, 1.0e8], 1.0, colour);
        assert_eq!(model.tris(), 0);
        assert!(model.bounds().is_none());
    }

    const GRASS: Colour = Colour([60, 130, 60]);
    const TARMAC: Colour = Colour([70, 70, 75]);
    /// The triangles of a closed slab: a road segment or one marking.
    const SLAB: u32 = 12;

    fn station(x: f32, z: f32, top: f32) -> Station {
        Station { at: [x, z], top }
    }

    /// A path along `+x` with three stations, one of them below the lip.
    fn run_x() -> Vec<Station> {
        vec![
            station(0.0, 0.0, 3.0),
            station(10.0, 0.0, 0.2),
            station(20.0, 0.0, 5.0),
        ]
    }

    fn spec(flanks: Flanks, knee: f32) -> Bank {
        Bank {
            half_top: 4.0,
            run: 1.5,
            knee,
            knee_run: 0.2,
            flanks,
            lip: 0.5,
        }
    }

    const ALL_FLANKS: [Flanks; 4] = [Flanks::Both, Flanks::Left, Flanks::Right, Flanks::None];

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    /// The corners of `solids` at plan `x`.
    fn at_x(solids: &[Solid], x: f32) -> Vec<[f32; 3]> {
        solids
            .iter()
            .flat_map(|s| s.verts.iter().copied())
            .filter(|p| near(p[0], x))
            .collect()
    }

    fn volume(solids: &[Solid]) -> f32 {
        solids
            .iter()
            .flat_map(|s| {
                s.faces.iter().map(|f| {
                    let [a, b, c] = s.corners(*f);
                    dot(a, cross(b, c)) / 6.0
                })
            })
            .sum()
    }

    #[test]
    fn a_bank_segment_is_closed_and_nondegenerate() {
        for flanks in ALL_FLANKS {
            for knee in [0.0, 0.45] {
                let bank_spec = spec(flanks, knee);
                // Neighbouring segments share their ring's edges, so check one on its own.
                let one = bank(&run_x()[..2], bank_spec, GRASS);
                crate::parts::assert_closed(&one);
                let model = bank(&run_x(), bank_spec, GRASS);
                let solids = bank_solids(&run_x(), &bank_spec);
                assert_eq!(solids.len(), 2, "{flanks:?} knee {knee}");
                for solid in &solids {
                    assert!(nondegenerate(solid), "{flanks:?} knee {knee}");
                }
                assert!(volume(&solids) > 0.0, "{flanks:?} knee {knee} winds inward");
                let per_segment = match (knee > 0.0, flanks) {
                    (true, Flanks::Both) => 20,
                    (true, Flanks::Left | Flanks::Right) => 16,
                    _ => 12,
                };
                assert_eq!(model.tris(), 2 * per_segment, "{flanks:?} knee {knee}");
            }
        }
    }

    #[test]
    fn a_bank_fills_its_cross_section() {
        let path = [station(0.0, 0.0, 4.0), station(10.0, 0.0, 4.0)];
        for flanks in ALL_FLANKS {
            for knee in [0.0, 0.45] {
                let bank_spec = spec(flanks, knee);
                let (ring, _) = profile(&bank_spec, 4.0);
                let area = ring
                    .iter()
                    .zip(ring.iter().cycle().skip(1))
                    .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
                    .sum::<f32>()
                    .abs()
                    / 2.0;
                let got = volume(&bank_solids(&path, &bank_spec));
                assert!(
                    (got - area * 10.0).abs() < 1e-2,
                    "{flanks:?} knee {knee}: volume {got} for area {area}"
                );
            }
        }
    }

    #[test]
    fn a_bank_top_follows_its_stations() {
        for flanks in ALL_FLANKS {
            let solids = bank_solids(&run_x(), &spec(flanks, 0.45));
            for st in run_x() {
                let highest = at_x(&solids, st.at[0])
                    .iter()
                    .map(|p| p[1])
                    .fold(f32::MIN, f32::max);
                assert!(near(highest, st.top.max(0.5)), "{flanks:?} at {:?}", st.at);
            }
        }
    }

    #[test]
    fn a_bank_foot_spreads_with_height() {
        for (flanks, knee) in ALL_FLANKS.into_iter().flat_map(|f| [(f, 0.0), (f, 0.45)]) {
            let bank_spec = spec(flanks, knee);
            let solids = bank_solids(&run_x(), &bank_spec);
            let [left, right] = flanks.slopes();
            for st in run_x() {
                let top = st.top.max(bank_spec.lip);
                let foot = |slopes: bool| 4.0 + if slopes { 1.5 * top } else { 0.0 };
                let ground: Vec<f32> = at_x(&solids, st.at[0])
                    .iter()
                    .filter(|p| near(p[1], 0.0))
                    .map(|p| p[2])
                    .collect();
                let least = ground.iter().copied().fold(f32::MAX, f32::min);
                let most = ground.iter().copied().fold(f32::MIN, f32::max);
                // Left is -z for a path running +x.
                assert!(near(least, -foot(left)), "{flanks:?} left at {:?}", st.at);
                assert!(near(most, foot(right)), "{flanks:?} right at {:?}", st.at);
            }
        }
    }

    #[test]
    fn a_knee_breaks_each_flank() {
        for flanks in ALL_FLANKS {
            let solids = bank_solids(&run_x(), &spec(flanks, 0.45));
            let sloping = flanks.slopes().into_iter().filter(|s| *s).count();
            for st in run_x() {
                let top = st.top.max(0.5);
                let mut knees: Vec<f32> = at_x(&solids, st.at[0])
                    .into_iter()
                    .filter(|p| near(p[1], 0.45 * top))
                    .map(|p| p[2])
                    .collect();
                // A station between two segments is a corner of both.
                knees.sort_by(f32::total_cmp);
                knees.dedup_by(|a, b| near(*a, *b));
                assert_eq!(knees.len(), sloping, "{flanks:?} at {:?}", st.at);
                for z in knees {
                    assert!(near(z.abs(), 4.0 + 0.2 * 1.5 * top), "{flanks:?} {z}");
                }
            }
        }
    }

    #[test]
    fn a_bent_bank_is_closed_and_fills_its_cross_section() {
        let bend = [
            station(0.0, 0.0, 4.0),
            station(6.0, 8.0, 4.0),
            station(6.0, 20.0, 4.0),
        ];
        let lengths = [10.0, 12.0];
        for flanks in ALL_FLANKS {
            let bank_spec = spec(flanks, 0.45);
            let (ring, _) = profile(&bank_spec, 4.0);
            let area = ring
                .iter()
                .zip(ring.iter().cycle().skip(1))
                .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
                .sum::<f32>()
                .abs()
                / 2.0;
            for (i, len) in lengths.into_iter().enumerate() {
                let one = bank_solids(&bend[i..=i + 1], &bank_spec);
                assert!(
                    (volume(&one) - area * len).abs() < 1e-2,
                    "{flanks:?} segment {i}"
                );
                crate::parts::assert_closed(&bank(&bend[i..=i + 1], bank_spec, GRASS));
            }
        }
    }

    #[test]
    fn flanks_name_their_side() {
        let path = [station(0.0, 0.0, 2.0), station(10.0, 0.0, 2.0)];
        for (flanks, slope_z) in [(Flanks::Left, -1.0f32), (Flanks::Right, 1.0)] {
            let solids = bank_solids(&path, &spec(flanks, 0.0));
            let feet: Vec<f32> = solids
                .iter()
                .flat_map(|s| s.verts.iter())
                .filter(|p| near(p[1], 0.0))
                .map(|p| p[2])
                .collect();
            let sloped = feet.iter().map(|z| z * slope_z).fold(f32::MIN, f32::max);
            let vertical = feet.iter().map(|z| -z * slope_z).fold(f32::MIN, f32::max);
            assert!(
                near(sloped, 4.0 + 1.5 * 2.0),
                "{flanks:?} slopes toward z {slope_z}"
            );
            assert!(
                near(vertical, 4.0),
                "{flanks:?} is vertical on the other side"
            );
        }
    }

    #[test]
    fn a_road_stands_on_its_bank() {
        let solids = road_solids(&run_x(), 3.0, 0.25);
        assert_eq!(solids.len(), 2);
        assert!(volume(&solids) > 0.0, "the road winds outward");
        for st in run_x() {
            let corners = at_x(&solids, st.at[0]);
            let low = corners.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
            let high = corners.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            assert!(near(low, st.top), "underside at {:?}", st.at);
            assert!(near(high, st.top + 0.25), "top at {:?}", st.at);
            assert!(corners.iter().all(|p| near(p[2].abs(), 3.0)));
        }
        let model = road(&run_x(), 3.0, 0.25, TARMAC);
        crate::parts::assert_closed(&road(&run_x()[..2], 3.0, 0.25, TARMAC));
        assert_eq!(model.tris(), 2 * SLAB);
    }

    fn marks() -> Marks {
        Marks {
            edge: Colour([240, 240, 240]),
            centre: Colour([230, 200, 40]),
            inset: 0.3,
            width: 0.2,
            dash: 2.0,
            gap: 3.0,
        }
    }

    /// The road's top surface at plan `x` along `run_x`.
    fn top_at(x: f32) -> f32 {
        let path = run_x();
        for pair in path.windows(2) {
            if let [a, b] = pair
                && x <= b.at[0]
            {
                return (b.top - a.top).mul_add((x - a.at[0]) / (b.at[0] - a.at[0]), a.top);
            }
        }
        0.0
    }

    /// `path`'s road, 3 m either side, with `marks` laid from a budget of `max` triangles, and the
    /// triangles they cost.
    fn marked(path: &[Station], marks: Marks, max: u32) -> (Model, u32) {
        let mut model = road(path, 3.0, 0.2, TARMAC);
        let surface: Vec<Station> = path
            .iter()
            .map(|s| station(s.at[0], s.at[1], s.top + 0.2))
            .collect();
        let mut budget = Budget(max);
        let slabs = model.clone();
        road_marks(&mut model, &mut budget, &slabs, &surface, 3.0, marks);
        (model, max - budget.left())
    }

    /// Each mark is an unsplit quad.
    const MARK: u32 = 2;

    #[test]
    fn marks_lie_flat_on_the_road_and_inside_it() {
        let (edges, dashes) = mark_strips(&run_x(), 3.0, &marks());
        assert_eq!(edges.len(), 4, "two edge lines a segment");
        assert_eq!(dashes.len(), 4, "a dash every 5 m along 20 m");
        for p in edges.iter().chain(&dashes).flat_map(|(_, strip)| strip) {
            assert!(
                (p[1] - top_at(p[0])).abs() < 1e-4,
                "{p:?} is off the road's top"
            );
            assert!(p[2].abs() <= 3.0, "{p:?} is off the road");
        }
        let (model, spent) = marked(&run_x(), marks(), 1000);
        assert_eq!(
            spent,
            model.tris() - road(&run_x(), 3.0, 0.2, TARMAC).tris()
        );
        assert!(spent >= 8 * MARK, "four edges and four dashes: {spent}");
        assert!(model.solids.iter().filter(|s| s.decal.is_some()).count() >= 8);
    }

    #[test]
    fn dashes_drop_first_when_short() {
        let path = [station(0.0, 0.0, 1.0), station(20.0, 0.0, 1.0)];
        let edges = 2 * MARK;
        assert_eq!(marked(&path, marks(), edges + 2 * MARK).1, edges + 2 * MARK);
        assert_eq!(
            marked(&path, marks(), edges + 3 * MARK - 1).1,
            edges + 2 * MARK
        );
        assert_eq!(marked(&path, marks(), edges).1, edges);
    }

    #[test]
    fn no_marks_when_edges_do_not_fit() {
        let path = [station(0.0, 0.0, 1.0), station(20.0, 0.0, 1.0)];
        for max in [0, 1, 2 * MARK - 1] {
            let (model, spent) = marked(&path, marks(), max);
            assert_eq!((model.tris(), spent), (12, 0), "max {max}");
        }
    }

    #[test]
    fn a_line_is_one_decal_per_segment_all_or_none() {
        let path = [
            station(0.0, 0.0, 0.2),
            station(10.0, 0.0, 0.2),
            station(20.0, 0.0, 0.2),
        ];
        for (max, spent) in [(2 * MARK - 1, 0), (2 * MARK, 2 * MARK)] {
            let under = [station(0.0, 0.0, 0.0), station(20.0, 0.0, 0.0)];
            let mut model = Model::new();
            let mut budget = Budget(max);
            let slabs = road(
                &[under[0], station(10.0, 0.0, 0.0), under[1]],
                3.0,
                0.2,
                TARMAC,
            );
            road_line(&mut model, &mut budget, &slabs, &path, 0.1, marks().edge);
            assert_eq!(max - budget.left(), spent, "max {max}");
            assert_eq!(model.tris(), spent, "max {max}");
        }
    }

    #[test]
    fn degenerate_dashes_end() {
        let path = [
            station(0.0, 0.0, 1.0),
            station(20.0, 0.0, 1.0),
            station(40.0, 0.0, 1.0),
        ];
        let tiny = Marks {
            width: 0.0,
            dash: 1e-6,
            gap: 0.0,
            ..marks()
        };
        let (_, dashes) = mark_strips(&path, 3.0, &tiny);
        assert!(dashes.is_empty());
    }

    #[test]
    fn short_paths_are_empty() {
        let a = station(1.0, 2.0, 3.0);
        let paths: [Vec<Station>; 4] = [vec![], vec![a], vec![a, a], vec![a, a, a]];
        for path in &paths {
            assert_eq!(bank(path, spec(Flanks::Both, 0.45), GRASS).tris(), 0);
            assert_eq!(road(path, 3.0, 0.2, TARMAC).tris(), 0);
            assert_eq!(mark_strips(path, 3.0, &marks()), (vec![], vec![]));
        }
    }

    #[test]
    fn a_zero_length_segment_adds_nothing() {
        let plain = run_x();
        let mut doubled = plain.clone();
        doubled.insert(2, plain[1]);
        assert_eq!(
            bank(&doubled, spec(Flanks::Both, 0.45), GRASS),
            bank(&plain, spec(Flanks::Both, 0.45), GRASS)
        );
        assert_eq!(
            road(&doubled, 3.0, 0.2, TARMAC),
            road(&plain, 3.0, 0.2, TARMAC)
        );
        assert_eq!(
            mark_strips(&doubled, 3.0, &marks()),
            mark_strips(&plain, 3.0, &marks())
        );
    }
}
