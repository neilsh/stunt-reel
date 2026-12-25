//! The island airfield's own ground tiles, ported from the legacy `flat:air` and
//! `flat:apron:stands` painters in `stunt-core`: two parallel runways with their taxiway
//! strips, the `26` runway designator and the stands apron.
//!
//! The runway and designator layouts are the legacy canvas rectangles in 48ths of a side,
//! laid on the box through [`plan::square`], which turns a square a quarter onto a box
//! longer in `z` exactly as the legacy fit did. The stands layout is the legacy apron's
//! own metre grid on its 48 by 80 box, laid out as side-by-side rectangles: a filled
//! canvas cut by every joint and marking drew over the 200-triangle floor, so the slab
//! joints are fewer than the legacy draw's (three along `z`, the verticals only across the stand zones)
//! and the lead-in lines, stop bars, stand dividers and service road keep their places.

use serde::Deserialize;
use stunt_core::world::GLYPHS;

use super::LEGACY_ROAD;
use super::plan::{self, P};
use super::road::Paving;
use crate::prelude::*;

/// The legacy painter's white marking, yellow line and designator paint, so each tile keeps
/// the look of the rows still beside it.
const MARKING: Colour = Colour::rgb(233, 245, 255);
const YELLOW: Colour = Colour::rgb(188, 147, 111);
const PAINT: Colour = Colour::rgb(171, 182, 198);

/// Which airfield layout a tile draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    /// Two parallel runways between taxiway strips: the legacy pieces
    /// `grey@0-6,0-48:grey@42-48,0-48:runway@8-19,0-48:runway@29-40,0-48`.
    ParallelRunways,
    /// The `26` designator filling its tile: `paint@t26/2/0-48,0-48`.
    #[serde(rename = "designator_26")]
    Designator26,
    /// The stands apron: `flat:apron:stands:48x80:2`.
    Stands,
}

/// A runway's edge lamps, palette 219: the warm white of the always-lit lamps, as the
/// legacy painter drew them.
const EDGE_LAMP: u8 = 219;
/// The spacing of a runway's edge lamps along it, in 48ths of a side, on a grid fixed to
/// the tile so a runway crossing tiles keeps its rows.
const EDGE_LAMP_STEP_48: f32 = 8.0;
/// A dashed centre line's half width, in shares of a side (the legacy `LINE`).
const LINE_SHARE: f32 = 0.008;
/// A dashed centre line's period and first dash's start, in 48ths of a side: the legacy
/// painter's 0.12 period and 0.03 start, in shares.
const DASH_PERIOD: f32 = 5.76;
const DASH_START: f32 = 1.44;

/// The taxiway strips of [`Plan::ParallelRunways`], canvas `x` spans in 48ths; each runs
/// the tile's whole `z`.
const STRIPS_48: [[f32; 2]; 2] = [[0.0, 6.0], [42.0, 48.0]];
/// The runways of [`Plan::ParallelRunways`], canvas `x` spans in 48ths.
const RUNWAYS_48: [[f32; 2]; 2] = [[8.0, 19.0], [29.0, 40.0]];
/// Every strip and runway runs the tile's whole `z`, in 48ths.
const FULL_Z1: f32 = 48.0;

/// The designator's text, its quarter-turns toward `+x`, and its rectangle in 48ths.
const DESIGNATOR: &str = "26";
const DESIGNATOR_TURN: u8 = 2;
const DESIGNATOR_RECT_48: [f32; 4] = [0.0, 0.0, 48.0, 48.0];
/// A glyph's cap height and the gap between stacked lines, in font units.
const CAP: f32 = 900.0;
const LINE_GAP: f32 = 450.0;

/// The stands apron's box in metres: `x` across, `z` along.
const STAND_W: f32 = 48.0;
const STAND_L: f32 = 80.0;
/// The slab concrete and its joints: the legacy palette's 46 and 43, so the apron keeps
/// the shade its neighbouring tiedown apron sets.
const SLAB: Colour = Colour::rgb(152, 144, 144);
const JOINT: Colour = Colour::rgb(136, 128, 128);

/// Breaks of the stands partition across `x`, in metres from the box's low corner: the
/// stand dividers, the lead-in lines, the stop bars' ends and the slab joints.
const STAND_X: [f32; 22] = [
    0.0, 0.3, 7.9, 8.1, 9.5, 11.7, 12.3, 14.5, 15.9, 16.1, 23.7, 24.3, 31.9, 32.1, 33.5, 35.7,
    36.3, 38.5, 39.9, 40.1, 47.7, 48.0,
];
/// Breaks of the stands partition along `z`, in the same metres: where the lead-ins and
/// dividers start and stop, the stop bars, the service road's lines and the slab joints.
const STAND_Z: [f32; 18] = [
    0.0, 1.0, 15.9, 16.1, 31.5, 32.5, 35.7, 36.3, 39.9, 40.1, 43.7, 44.3, 47.5, 48.5, 63.9, 64.1,
    79.0, 80.0,
];

/// Paints the airfield layout `plan` on `bounds`.
pub(super) fn paint(bounds: Box3, plan: Plan) -> Model {
    match plan {
        Plan::ParallelRunways => parallel_runways(bounds),
        Plan::Designator26 => designator_26(bounds),
        Plan::Stands => stands(bounds),
    }
}

/// The canvas point `[x, z]` in 48ths of a side, laid on `bounds` as the legacy fit laid
/// its square mesh: [`plan::square`].
fn at48(bounds: Box3, x48: f32, z48: f32) -> P {
    plan::square(bounds, [x48 / 48.0, z48 / 48.0])
}

/// Lays the canvas rectangle `[x0, z0, x1, z1]` (48ths) as one quad on `paving`.
fn quad48(paving: &mut Paving, bounds: Box3, [x0, z0, x1, z1]: [f32; 4], colour: Colour) {
    paving.quad(
        [
            at48(bounds, x0, z0),
            at48(bounds, x1, z0),
            at48(bounds, x1, z1),
            at48(bounds, x0, z1),
        ],
        colour,
    );
}

/// Paints [`Plan::ParallelRunways`]: the grey strips, then each runway as its two grey
/// halves either side of a centre strip laid dash and gap side by side, with its edge
/// lamps on the tile's grid.
fn parallel_runways(bounds: Box3) -> Model {
    let mut paving = Paving::new(bounds);
    let mut lamps: Vec<P> = Vec::new();
    for [x0, x1] in STRIPS_48 {
        quad48(&mut paving, bounds, [x0, 0.0, x1, FULL_Z1], LEGACY_ROAD);
    }
    for [x0, x1] in RUNWAYS_48 {
        runway(&mut paving, bounds, [x0, 0.0, x1, FULL_Z1], &mut lamps);
    }
    let mut model = paving.into_model();
    for at in lamps {
        model.lamp([at[0], LAMP_HEIGHT_M, at[1]], EDGE_LAMP);
    }
    model
}

/// One runway filling the canvas rectangle `[x0, z0, x1, z1]` (48ths): grey, a dashed
/// white centre line down its long middle, and a row of edge lamps down each long side,
/// exactly as the legacy `runway` piece drew them. Its canvas lamps are collected in
/// `lamps` as box points.
fn runway(paving: &mut Paving, bounds: Box3, rect: [f32; 4], lamps: &mut Vec<P>) {
    let [x0, z0, x1, z1] = rect;
    let long_z = z1 - z0 >= x1 - x0;
    let (along0, along1) = if long_z { (z0, z1) } else { (x0, x1) };
    let length = along1 - along0;
    // The centre strip's segments along the runway: gaps in the grey, dashes in white.
    let mut segments: Vec<(f32, f32, Colour)> = Vec::new();
    let mut cursor = 0.0;
    for k in 0..16u8 {
        let start = DASH_START + f32::from(k) * DASH_PERIOD;
        if start >= length {
            break;
        }
        let end = (start + DASH_PERIOD * 0.5).min(length);
        if start > cursor {
            segments.push((cursor, start, LEGACY_ROAD));
        }
        segments.push((start, end, MARKING));
        cursor = end;
    }
    if cursor < length {
        segments.push((cursor, length, LEGACY_ROAD));
    }
    if long_z {
        let mid = f32::midpoint(x0, x1);
        let half = LINE_SHARE * 48.0;
        quad48(paving, bounds, [x0, z0, mid - half, z1], LEGACY_ROAD);
        quad48(paving, bounds, [mid + half, z0, x1, z1], LEGACY_ROAD);
        for (from, to, colour) in segments {
            quad48(
                paving,
                bounds,
                [mid - half, z0 + from, mid + half, z0 + to],
                colour,
            );
        }
    } else {
        let mid = f32::midpoint(z0, z1);
        let half = LINE_SHARE * 48.0;
        quad48(paving, bounds, [x0, z0, x1, mid - half], LEGACY_ROAD);
        quad48(paving, bounds, [x0, mid + half, x1, z1], LEGACY_ROAD);
        for (from, to, colour) in segments {
            quad48(
                paving,
                bounds,
                [x0 + from, mid - half, x0 + to, mid + half],
                colour,
            );
        }
    }
    for k in 0..8u8 {
        let s48 = (f32::from(k) + 0.5) * EDGE_LAMP_STEP_48;
        if s48 < along0 || s48 > along1 {
            continue;
        }
        for across in if long_z { [x0, x1] } else { [z0, z1] } {
            lamps.push(if long_z {
                at48(bounds, across, s48)
            } else {
                at48(bounds, s48, across)
            });
        }
    }
}

/// Paints [`Plan::Designator26`]: the glyphs of [`DESIGNATOR`] stretched to fill the
/// tile, turned as the legacy `t26/2` piece turned them, each convex piece on a canvas
/// of its own so no piece cuts another.
fn designator_26(bounds: Box3) -> Model {
    let [rx0, rz0, rx1, rz1] = DESIGNATOR_RECT_48.map(|v| v / 48.0);
    let mut pieces: Vec<Vec<[f32; 2]>> = Vec::new();
    let mut baseline = 0.0;
    for line in DESIGNATOR.split('.') {
        let first = pieces.len();
        let mut pen = 0.0;
        for c in line.chars() {
            let Some(&(_, advance, glyph)) = GLYPHS.iter().find(|g| g.0 == c) else {
                continue;
            };
            pieces.extend(
                glyph
                    .iter()
                    .map(|piece| piece.iter().map(|[x, y]| [pen + x, baseline + y]).collect()),
            );
            pen += advance;
        }
        if let Some(set) = pieces.get_mut(first..)
            && let Some((left, right)) = extent(set.iter().flatten().map(|p| p[0]))
        {
            let shift = -f32::midpoint(left, right);
            for point in set.iter_mut().flatten() {
                point[0] += shift;
            }
        }
        baseline -= CAP + LINE_GAP;
    }
    let Some((u0, u1)) = extent(pieces.iter().flatten().map(|p| p[0])) else {
        return Model::new();
    };
    let Some((v0, v1)) = extent(pieces.iter().flatten().map(|p| p[1])) else {
        return Model::new();
    };
    let [w, h] = [rx1 - rx0, rz1 - rz0];
    let place = |[x, y]: [f32; 2]| {
        let (u, v) = ((x - u0) / (u1 - u0), (y - v0) / (v1 - v0));
        let canvas: P = match DESIGNATOR_TURN {
            0 => [u.mul_add(w, rx0), (-v).mul_add(h, rz1)],
            1 => [v.mul_add(w, rx0), u.mul_add(h, rz0)],
            2 => [(-u).mul_add(w, rx1), v.mul_add(h, rz0)],
            _ => [(-v).mul_add(w, rx1), (-u).mul_add(h, rz1)],
        };
        plan::square(bounds, canvas)
    };
    let mut model = Model::new();
    for piece in pieces {
        let outline: Vec<P> = piece.into_iter().map(place).collect();
        let mut canvas = Canvas::blank(bounds);
        canvas.paint_convex(&outline, PAINT);
        model.push(canvas.into_model());
    }
    model
}

/// The least and greatest of `values`, if they differ.
fn extent(values: impl Iterator<Item = f32>) -> Option<(f32, f32)> {
    let (low, high) = values.fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
        (lo.min(v), hi.max(v))
    });
    (low < high).then_some((low, high))
}

/// The colour of the stands apron at box point `[x, z]` in metres from its low corner,
/// markings over joints over slab, as the legacy `stands` apron overpainted them.
fn stands_colour([x, z]: [f32; 2]) -> Colour {
    for centre in [12.0, 36.0] {
        let lead =
            (x - centre).abs() <= 0.3 && ((1.0..=32.0).contains(&z) || (48.0..=79.0).contains(&z));
        let stop = (centre - 2.5..=centre + 2.5).contains(&x)
            && ((31.5..=32.5).contains(&z) || (47.5..=48.5).contains(&z));
        if lead || stop {
            return YELLOW;
        }
    }
    if (35.7..=36.3).contains(&z) || (43.7..=44.3).contains(&z) {
        return MARKING;
    }
    let divider = x <= 0.3 || (23.7..=24.3).contains(&x) || x >= 47.7;
    if divider && ((1.0..=32.0).contains(&z) || (48.0..=79.0).contains(&z)) {
        return MARKING;
    }
    if [16.0, 40.0, 64.0].iter().any(|&j| (z - j).abs() <= 0.1) {
        return JOINT;
    }
    let in_stand = (1.0..=32.0).contains(&z) || (48.0..=79.0).contains(&z);
    if in_stand
        && [8.0, 16.0, 24.0, 32.0, 40.0]
            .iter()
            .any(|&j| (x - j).abs() <= 0.1)
    {
        return JOINT;
    }
    SLAB
}

/// Paints [`Plan::Stands`] as side-by-side rectangles: the partition of [`STAND_X`] by
/// [`STAND_Z`], runs of one colour joined along `x` and then down `z`, so no rectangle lies
/// on another and no filled canvas is cut.
fn stands(bounds: Box3) -> Model {
    let mut paving = Paving::new(bounds);
    let at = |x: f32, z: f32| super::at(bounds, x / STAND_W, z / STAND_L);
    let mut quad = |x0: f32, x1: f32, z0: f32, z1: f32, c: Colour| {
        paving.quad([at(x0, z0), at(x1, z0), at(x1, z1), at(x0, z1)], c);
    };
    // The runs still growing down `z`: `x0`, `x1`, where each began and its colour.
    let mut open: Vec<(f32, f32, f32, Colour)> = Vec::new();
    for rows in STAND_Z.windows(2) {
        let &[z0, z1] = rows else { continue };
        let zc = f32::midpoint(z0, z1);
        let mut runs: Vec<(f32, f32, f32, Colour)> = Vec::new();
        for cols in STAND_X.windows(2) {
            let &[x0, x1] = cols else { continue };
            let colour = stands_colour([f32::midpoint(x0, x1), zc]);
            match runs.last_mut() {
                Some(run) if run.3 == colour => run.1 = x1,
                _ => runs.push((x0, x1, z0, colour)),
            }
        }
        for &(x0, x1, from, c) in &open {
            match runs.iter_mut().find(|r| {
                r.0.to_bits() == x0.to_bits() && r.1.to_bits() == x1.to_bits() && r.3 == c
            }) {
                Some(run) => run.2 = from,
                None => quad(x0, x1, from, z0, c),
            }
        }
        open = runs;
    }
    for (x0, x1, from, c) in open {
        quad(x0, x1, from, STAND_L, c);
    }
    let mut model = paving.into_model();
    model.ground(GroundKind::Tarmac, |c| c == SLAB.0 || c == JOINT.0);
    model
}

#[cfg(test)]
mod tests {
    use super::super::{FlatTile, Kind, Params};
    use super::*;
    use stunt_core::world::OpenModelMesh;

    /// The real box of the row drawing `plan`, and its kind.
    fn row(plan: Plan) -> (Kind, [f32; 3]) {
        match plan {
            Plan::ParallelRunways => (Kind::Airfield, [64.0, 0.0, 84.0]),
            Plan::Designator26 => (Kind::Airfield, [4.0, 0.0, 6.0]),
            Plan::Stands => (Kind::Apron, [48.0, 0.0, 80.0]),
        }
    }

    fn params(plan: Plan) -> Params {
        Params {
            kind: row(plan).0,
            road: Vec::new(),
            features: Vec::new(),
            bands: Vec::new(),
            base: None,
            jag: None,
            dash_count: None,
            link: Vec::new(),
            style: None,
            curve: None,
            layout: None,
            plan: Some(plan),
        }
    }

    /// The mesh of `plan` in its row's box at `budget`.
    fn mesh(plan: Plan, budget: u32) -> OpenModelMesh {
        let (_, size) = row(plan);
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        let mut model = Model::new();
        FlatTile::build(&params(plan), &site, &mut model);
        model.finish_with(size, FlatTile::FIT)
    }

    #[test]
    fn each_plan_draws_the_same_at_its_floor_budget_as_at_a_huge_one() {
        for plan in [Plan::ParallelRunways, Plan::Designator26, Plan::Stands] {
            let at_floor = mesh(plan, 200);
            let at_huge = mesh(plan, 100_000);
            assert_eq!(
                at_floor.triangles.len(),
                at_huge.triangles.len(),
                "{plan:?} draws a different triangle count at budget 200 than at 100000"
            );
            assert!(
                at_floor.triangles.len() <= 200,
                "{plan:?} draws {} triangles, over the 200 floor",
                at_floor.triangles.len()
            );
            assert!(!at_floor.triangles.is_empty(), "{plan:?} draws nothing");
        }
    }

    /// The solid colour covering `p` in `mesh`, if any triangle does.
    fn colour_at(mesh: &OpenModelMesh, p: [f32; 2]) -> Option<[u8; 3]> {
        let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
            (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        };
        let mut found = None;
        for (index, (tri, _)) in mesh.triangles.iter().enumerate() {
            let q = tri.map(|v| [v[0], v[2]]);
            let area = cross(q[0], q[1], q[2]);
            if area.abs() <= 1e-12 {
                continue;
            }
            let sign = if area > 0.0 { 1.0 } else { -1.0 };
            if sign * cross(q[0], q[1], p) >= -1e-4
                && sign * cross(q[1], q[2], p) >= -1e-4
                && sign * cross(q[2], q[0], p) >= -1e-4
            {
                let colours = &mesh.corner_colours[index];
                if let Some(existing) = found {
                    assert_eq!(existing, colours[0], "triangles disagree at {p:?}");
                } else {
                    found = Some(colours[0]);
                }
            }
        }
        found
    }

    /// The legacy mesh of `name` fitted to `size`, as the legacy draw placed it.
    fn legacy(name: &str, size: [f32; 3]) -> OpenModelMesh {
        let mesh = stunt_core::world::generator_mesh(name).expect("a legacy mesh");
        mesh.fitted(
            [-size[0] / 2.0, 0.0, -size[2] / 2.0],
            [size[0] / 2.0, 0.0, size[2] / 2.0],
        )
    }

    /// The covered area of `mesh`.
    fn covered(mesh: &OpenModelMesh) -> f32 {
        mesh.triangles
            .iter()
            .map(|([a, b, c], _)| {
                let (u, v) = ([b[0] - a[0], b[2] - a[2]], [c[0] - a[0], c[2] - a[2]]);
                0.5 * (u[0] * v[1] - u[1] * v[0]).abs()
            })
            .sum()
    }

    #[test]
    fn the_runways_and_designator_cover_what_the_legacy_draw_covered() {
        for (plan, name) in [
            (
                Plan::ParallelRunways,
                "flat:air:grey@0-6,0-48:grey@42-48,0-48:runway@8-19,0-48:runway@29-40,0-48",
            ),
            (Plan::Designator26, "flat:air:paint@t26/2/0-48,0-48"),
        ] {
            let (_, size) = row(plan);
            let (ours, theirs) = (mesh(plan, 200), legacy(name, size));
            let (ours_area, theirs_area) = (covered(&ours), covered(&theirs));
            assert!(
                (ours_area - theirs_area).abs() <= 1e-3 * theirs_area.max(1.0),
                "{plan:?} covers {ours_area}, the legacy draw {theirs_area}"
            );
            // Every third legacy triangle's middle carries our colour for its palette:
            // the legacy grey as our grey, its white marking as our white.
            for (tri, palette) in theirs.triangles.iter().skip(1).step_by(3) {
                let mid = [
                    (tri[0][0] + tri[1][0] + tri[2][0]) / 3.0,
                    (tri[0][2] + tri[1][2] + tri[2][2]) / 3.0,
                ];
                let want = match palette {
                    38 => LEGACY_ROAD.0,
                    52 => PAINT.0,
                    63 => MARKING.0,
                    other => panic!("unexpected legacy palette {other}"),
                };
                assert_eq!(colour_at(&ours, mid), Some(want), "{plan:?} at {mid:?}");
            }
        }
    }

    #[test]
    fn the_parallel_runways_carry_their_lamps_on_the_tile_grid() {
        let ours = mesh(Plan::ParallelRunways, 200);
        let theirs = legacy(
            "flat:air:grey@0-6,0-48:grey@42-48,0-48:runway@8-19,0-48:runway@29-40,0-48",
            row(Plan::ParallelRunways).1,
        );
        assert_eq!(ours.lamps.len(), theirs.lamps.len(), "lamp counts differ");
        assert!(!ours.lamps.is_empty());
        for (at, index) in &ours.lamps {
            assert_eq!(*index, EDGE_LAMP);
            assert!(
                theirs
                    .lamps
                    .iter()
                    .any(|(other, _)| (other[0] - at[0]).abs() < 1e-3
                        && (other[2] - at[2]).abs() < 1e-3),
                "no legacy lamp at {at:?}: ours {:?}, theirs {:?}",
                ours.lamps,
                theirs.lamps
            );
        }
    }

    #[test]
    fn the_stands_keep_their_markings_and_slabs() {
        let (_, size) = row(Plan::Stands);
        let bounds = Box3::from_size(size).expect("a box");
        let ours = mesh(Plan::Stands, 200);
        // Box metres from the low corner, as the legacy apron was authored.
        let at_m = |x: f32, z: f32| super::super::at(bounds, x / STAND_W, z / STAND_L);
        for (x, z, want, what) in [
            (4.0, 10.0, SLAB.0, "slab"),
            (4.0, 34.0, SLAB.0, "middle slab"),
            (4.0, 31.7, SLAB.0, "slab beside a stop bar"),
            (24.0, 16.0, MARKING.0, "a divider across a joint"),
            (16.0, 10.0, JOINT.0, "a vertical joint"),
            (8.0, 70.0, JOINT.0, "an 8 m joint"),
            (4.0, 16.0, JOINT.0, "a horizontal joint"),
            (4.0, 40.0, JOINT.0, "the middle joint"),
            (12.0, 10.0, YELLOW.0, "a lead-in line"),
            (36.0, 60.0, YELLOW.0, "the far lead-in line"),
            (12.0, 32.0, YELLOW.0, "a stop bar"),
            (24.0, 10.0, MARKING.0, "a stand divider"),
            (0.15, 10.0, MARKING.0, "the edge divider"),
            (4.0, 36.0, MARKING.0, "a service road line"),
            (4.0, 44.0, MARKING.0, "the other service road line"),
        ] {
            assert_eq!(
                colour_at(&ours, at_m(x, z)),
                Some(want),
                "{what} at ({x}, {z})"
            );
        }
        // The apron covers its whole tile, as the legacy fill did.
        let area = size[0] * size[2];
        assert!(
            (covered(&ours) - area).abs() <= 1e-3 * area,
            "the stands cover {} of {area}",
            covered(&ours)
        );
    }
}
