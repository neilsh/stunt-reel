//! The `bridge` recipe's `long_truss`: a long, flat truss bridge along `z` with two humps, seen from far off.
//!
//! Everything is a plate in the `z`-`y` plane spanning the full `x` width. The deck, the
//! faceted double-hump top chord and the support legs are essential; the verticals and the
//! zig-zag diagonals are each one group that draws whole or not at all.

use crate::prelude::*;

/// Deep red of the whole frame.
const RED: Colour = Colour::rgb(140, 40, 45);
/// Deck centre height as a share of the box height (25 m of 80 m).
const DECK_SHARE: f32 = 0.3125;
/// Deck depth as a share of the box height.
const DECK_DEPTH_SHARE: f32 = 0.035;
/// Top-chord depth as a share of the box height.
const CHORD_DEPTH_SHARE: f32 = 0.04;
/// How far the chord's end sits above the deck centre, as a share of the box height.
const CHORD_END_SHARE: f32 = 0.025;
/// Half the leg width in `z`, as a share of the box length.
const LEG_HALF_SHARE: f32 = 0.004;
/// Half the vertical width in `z`, as a share of the box length.
const VERT_HALF_SHARE: f32 = 0.003;
/// Vertical positions as shares along the length (the chord's quarter panels).
const VERT_S: [f32; 6] = [0.125, 0.25, 0.375, 0.625, 0.75, 0.875];
/// Chord samples per half (segments of the faceted humps).
const SEGMENTS: usize = 4;

/// The chord's top edge at share `s` along the length: a parabola per half, from just above
/// the deck at each end and at the middle valley to the box top at each half's middle.
fn chord_top(s: f32, deck_y: f32, y1: f32, height: f32) -> f32 {
    let t = if s < 0.5 { s * 2.0 } else { (s - 0.5) * 2.0 };
    let shape = 4.0 * t * (1.0 - t);
    let end_y = deck_y + CHORD_END_SHARE * height;
    end_y + (y1 - end_y) * shape
}

/// A `[y, z]` plate spanning the full `x` width of `bounds`, points clamped into the box.
fn plate(bounds: Box3, points: &[[f32; 2]]) -> Option<Solid> {
    let [x0, y0, z0] = bounds.min();
    let [x1, y1, z1] = bounds.max();
    if x1 <= x0 {
        return None;
    }
    let clamped: Vec<[f32; 2]> = points
        .iter()
        .map(|&[y, z]| [y.clamp(y0, y1), z.clamp(z0, z1)])
        .collect();
    let profile = Profile::poly(&clamped).ok()?;
    Solid::extrude(&profile, Axis::X, x0..x1, Caps::Both).ok()
}

/// An axis-aligned `[y, z]` rectangle plate.
fn rect_plate(bounds: Box3, y_lo: f32, y_hi: f32, z_lo: f32, z_hi: f32) -> Option<Solid> {
    plate(
        bounds,
        &[[y_lo, z_lo], [y_lo, z_hi], [y_hi, z_hi], [y_hi, z_lo]],
    )
}

/// Adds the long truss bridge.
pub(super) fn long_truss(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [_, y0, z0] = bounds.min();
    let [_, y1, z1] = bounds.max();
    let height = bounds.height();
    let length = bounds.length();
    let deck_y = y0 + DECK_SHARE * height;
    let deck_half = DECK_DEPTH_SHARE * height / 2.0;
    let chord_depth = CHORD_DEPTH_SHARE * height;
    let chord_bottom = |s: f32| chord_top(s, deck_y, y1, height) - chord_depth;

    // The deck chord: one rectangle the full length, under a third of the way up the box.
    if let Some(deck) = rect_plate(bounds, deck_y - deck_half, deck_y + deck_half, z0, z1) {
        m.try_add_solid(budget, deck, RED, Look::Flat);
    }

    // The top chord: one ribbon over both humps, its top edge a faceted parabola per half
    // reaching the box top at each half's middle, its underside the same curve dropped by
    // the chord depth. Its underside ends inside the deck's depth, so no edges coincide.
    let samples = 2 * SEGMENTS + 1;
    let mut chord_pts: Vec<[f32; 2]> = Vec::with_capacity(2 * samples);
    for i in 0..samples {
        let s = i as f32 / (samples - 1) as f32;
        chord_pts.push([chord_top(s, deck_y, y1, height), z0 + s * length]);
    }
    for i in (0..samples).rev() {
        let s = i as f32 / (samples - 1) as f32;
        chord_pts.push([chord_bottom(s), z0 + s * length]);
    }
    if let Some(chord) = plate(bounds, &chord_pts) {
        m.try_add_solid(budget, chord, RED, Look::Flat);
    }

    // Support legs down to the floor at both ends and the middle, tops buried in the deck.
    let leg_half = LEG_HALF_SHARE * length;
    let leg_top = deck_y + 0.008 * height;
    for (za, zb) in [
        (z0, z0 + 2.0 * leg_half),
        (z0 + length / 2.0 - leg_half, z0 + length / 2.0 + leg_half),
        (z1 - 2.0 * leg_half, z1),
    ] {
        if let Some(leg) = rect_plate(bounds, y0, leg_top, za, zb) {
            m.try_add_solid(budget, leg, RED, Look::Flat);
        }
    }

    // Verticals between deck and chord at the panel points, all or none.
    let vert_half = VERT_HALF_SHARE * length;
    let mut verticals = Model::new();
    for &s in &VERT_S {
        let z = z0 + s * length;
        if let Some(v) = rect_plate(
            bounds,
            deck_y - 0.008 * height,
            chord_bottom(s) + 0.01 * height,
            z - vert_half,
            z + vert_half,
        ) {
            verticals.add(v, RED, Look::Flat);
        }
    }
    m.try_add(budget, verticals);

    // Zig-zag diagonals, one per panel alternating slope, all or none. Each is a parallelogram
    // bar in the `z`-`y` plane whose ends run a little into the deck and the chord.
    let panels = 2 * SEGMENTS;
    let bar_half = 0.012 * height;
    let reach = 0.008 * height;
    let mut diagonals = Model::new();
    for k in 0..panels {
        let sa = k as f32 / panels as f32;
        let sb = (k + 1) as f32 / panels as f32;
        let (deck_s, chord_s) = if k % 2 == 0 { (sa, sb) } else { (sb, sa) };
        // Bar centreline points as `[z, y]`, extended past both ends.
        let a = [z0 + deck_s * length, deck_y];
        let b = [
            z0 + chord_s * length,
            chord_bottom(chord_s) + chord_depth / 4.0,
        ];
        let dz = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = (dz * dz + dy * dy).sqrt();
        if len <= 0.0 {
            continue;
        }
        let (uz, uy) = (dz / len, dy / len);
        let a = [a[0] - uz * reach, a[1] - uy * reach];
        let b = [b[0] + uz * reach, b[1] + uy * reach];
        // Perpendicular offset as `[z, y]`, applied on each side.
        let off = [-uy * bar_half, uz * bar_half];
        let quad = [
            [a[1] + off[1], a[0] + off[0]],
            [b[1] + off[1], b[0] + off[0]],
            [b[1] - off[1], b[0] - off[0]],
            [a[1] - off[1], a[0] - off[0]],
        ];
        if let Some(bar) = plate(bounds, &quad) {
            diagonals.add(bar, RED, Look::Flat);
        }
    }
    m.try_add(budget, diagonals);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real box: 0.1 m thick, 80 m high, 848 m long.
    fn truss_box() -> Box3 {
        Box3::try_new([-0.05, 0.0, -424.0], [0.05, 80.0, 424.0]).expect("the truss box")
    }

    /// Builds the truss in `bounds` under `tris`.
    fn built(bounds: Box3, tris: u32) -> Model {
        let mut m = Model::new();
        let mut budget = Budget(tris);
        long_truss(bounds, &mut budget, &mut m);
        m
    }

    fn assert_fills(bounds: Box3, tris: u32) {
        let m = built(bounds, tris);
        let got = m.bounds().expect("the truss's bounds");
        let [lo, hi] = [got.min(), got.max()];
        let [want_lo, want_hi] = [bounds.min(), bounds.max()];
        for a in 0..3 {
            assert!(
                (lo[a] - want_lo[a]).abs() < 1e-3,
                "axis {a} spans its low face"
            );
            assert!(
                (hi[a] - want_hi[a]).abs() < 1e-3,
                "axis {a} spans its high face"
            );
        }
    }

    #[test]
    fn the_essentials_fill_the_box_at_the_floor_budget() {
        let bounds = truss_box();
        assert_fills(bounds, 120);
        let m = built(bounds, 120);
        assert_eq!(m.tris(), 116, "deck, chord and legs alone");
    }

    #[test]
    fn the_full_truss_fills_the_box() {
        assert_fills(truss_box(), 100_000);
    }

    #[test]
    fn the_row_budget_drops_the_diagonals_whole() {
        let bounds = truss_box();
        assert_eq!(
            built(bounds, 200).tris(),
            188,
            "essentials plus the verticals"
        );
        assert_eq!(
            built(bounds, 100_000).tris(),
            284,
            "plus the diagonal group"
        );
    }

    #[test]
    fn every_solid_is_closed() {
        let bounds = truss_box();
        for tris in [120, 200, 100_000] {
            let mesh = built(bounds, tris).finish(bounds.size());
            assert!(crate::testing::is_closed(&mesh), "closed at budget {tris}");
        }
    }

    #[test]
    fn the_humps_reach_the_top_and_the_legs_the_floor() {
        let bounds = truss_box();
        let mesh = built(bounds, 120).finish(bounds.size());
        let verts: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter().copied())
            .collect();
        assert!(
            verts.iter().any(|p| (p[1] - 80.0).abs() < 1e-3),
            "a hump peak at the box top"
        );
        assert!(
            verts.iter().any(|p| p[1].abs() < 1e-3 && p[2].abs() < 5.0),
            "the middle leg on the floor"
        );
        assert!(
            verts
                .iter()
                .any(|p| (p[2] - 424.0).abs() < 1e-3 && (p[1] - 25.0).abs() < 4.0),
            "the deck at about 25 m at the far end"
        );
    }
}
