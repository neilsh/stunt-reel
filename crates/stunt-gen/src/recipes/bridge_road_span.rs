//! The `bridge` recipe's `road_span`: a level road deck along `x` with a lattice side rail on each `z` edge.
//!
//! The deck slab is a trapezoid-section extrusion (its underside narrower than its top) taking
//! the lower 0.4 m of a tall box. Each `z` edge carries a blue rail up to the box top: a top
//! rail on a zig-zag lattice between two end posts, with a dashed centre line between them. A
//! box under 0.5 m tall is a far, flat piece: the slab fills it almost whole and carries edge
//! lines and the dashes, no rails.

use crate::prelude::*;
use crate::solid::SideShading;

/// Tarmac grey of the deck slab; the `bridge` recipe marks this exact colour as tarmac.
const ASPHALT: Colour = Colour::rgb(124, 124, 124);
/// Blue of the side rails.
const RAIL_BLUE: Colour = Colour::rgb(60, 90, 170);
/// White of the dashed centre line.
const WHITE_LINE: Colour = Colour::rgb(220, 220, 210);
/// Deck slab depth in a tall box, metres.
const DECK_DEPTH: f32 = 0.4;
/// A box shorter than this is the flat far version, with no rails.
const FLAT_MAX_H: f32 = 0.5;
/// How far the deck's underside pulls in from each `z` face, metres.
const DECK_INSET: f32 = 0.35;
/// Raised marking height, metres.
const MARK_H: f32 = 0.008;
/// Top rail height, metres.
const RAIL_TOP_H: f32 = 0.09;
/// Rail band thickness in `z`, metres.
const RAIL_BAND: f32 = 0.12;
/// Post half-width along `x`, metres.
const POST_HALF_X: f32 = 0.06;
/// Diagonal half-thickness, metres.
const DIAG_HALF: f32 = 0.05;
/// How far posts sink into the deck top, metres, so the joint overlaps instead of sharing edges.
const POST_SINK: f32 = 0.02;
/// Edge-line width, metres.
const EDGE_LINE_W: f32 = 0.15;
/// Centre-dash width, metres.
const CENTRE_LINE_W: f32 = 0.18;

/// A one-box model from `lo` to `hi` in `colour`.
fn box_model(lo: [f32; 3], hi: [f32; 3], colour: Colour) -> Model {
    let mut child = Model::new();
    if let Ok(b) = Box3::try_new(lo, hi) {
        child.add(Solid::box_(b), colour, Look::Flat);
    }
    child
}

/// Struts of the zig-zag along one side rail.
const WEB: u16 = 6;

/// A triangular strut from `a` to `b` in the `x`-`y` plane, its flat face at `z_in` and its
/// point at `z_out`.
fn web_strut(a: [f32; 2], b: [f32; 2], half: f32, z_in: f32, z_out: f32) -> Option<Solid> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx.hypot(dy);
    if length <= 0.0 || half <= 0.0 {
        return None;
    }
    let (vx, vy) = (-dy / length * half, dx / length * half);
    let ring = |p: [f32; 2]| {
        vec![
            [p[0] + vx, p[1] + vy, z_in],
            [p[0] - vx, p[1] - vy, z_in],
            [p[0], p[1], z_out],
        ]
    };
    let rings = if z_out > z_in {
        [ring(b), ring(a)]
    } else {
        [ring(a), ring(b)]
    };
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
}

/// One lattice side rail under its top rail, as a single child model: a triangular post at
/// each end and a zig-zag of struts between the deck and the top rail.
///
/// `outward` is `-1` for the `z0` side and `+1` for the `z1` side.
fn rail_side(
    bounds: Box3,
    deck_top: f32,
    z_edge: f32,
    outward: f32,
    band_t: f32,
    post_half_x: f32,
    top_h: f32,
) -> Model {
    let [x0, _, _] = bounds.min();
    let [x1, y_top, _] = bounds.max();
    let mut rail = Model::new();
    let rail_h = y_top - deck_top;
    if rail_h <= 0.0 || band_t <= 0.0 {
        return rail;
    }
    let post_bottom = (deck_top - POST_SINK).max(deck_top - rail_h * 0.1);
    let z_in = z_edge - outward * band_t * 0.9;
    let z_out = z_edge - outward * band_t * 0.1;
    let foot_y = deck_top + rail_h * 0.08;
    let head_y = y_top - top_h * 0.6;
    for px in [x0 + post_half_x, x1 - post_half_x] {
        if let Some(post) = web_strut(
            [px, post_bottom],
            [px, y_top - top_h * 0.5],
            post_half_x,
            z_in,
            z_out,
        ) {
            rail.add(post, RAIL_BLUE, Look::Flat);
        }
    }
    let start = x0 + post_half_x * 3.0;
    let step = (x1 - x0 - post_half_x * 6.0) / f32::from(WEB);
    for k in 0..WEB {
        let (mut from, mut to) = (foot_y, head_y);
        if k % 2 == 1 {
            std::mem::swap(&mut from, &mut to);
        }
        let xa = start + step * f32::from(k);
        // Each strut stops short of the next, so no two share an edge.
        if let Some(strut) = web_strut(
            [xa, from],
            [xa + step * 0.96, to],
            DIAG_HALF.min(band_t * 0.5),
            z_in,
            z_out,
        ) {
            rail.add(strut, RAIL_BLUE, Look::Flat);
        }
    }
    rail
}

/// Adds the road span structure into `bounds` as far as `budget` allows.
pub(super) fn road_span(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [x1, y1, z1] = bounds.max();
    let len_x = x1 - x0;
    let height = y1 - y0;
    let width_z = z1 - z0;
    if len_x <= 0.0 || height <= 0.0 || width_z <= 0.0 {
        return;
    }
    let flat = height < FLAT_MAX_H;
    let mark_h = MARK_H.min(height * 0.2);
    // Deck top: 0.4 m up a tall box; just under the top of a flat one, leaving room for the
    // raised markings to reach `y1` themselves.
    let deck_top = if flat {
        y1 - mark_h
    } else {
        y0 + (DECK_DEPTH.min(height * 0.4))
    };
    let deck_h = deck_top - y0;
    if deck_h <= 0.0 {
        return;
    }

    // Essentials first: the deck slab, then (tall only) each top rail. Together they alone
    // reach every face of the box well within the 120-triangle floor budget.
    let inset_z = DECK_INSET.min(width_z * 0.15).min(width_z * 0.45);
    let deck = match Profile::poly(&[
        [y0, z0 + inset_z],
        [y0, z1 - inset_z],
        [deck_top, z1],
        [deck_top, z0],
    ]) {
        Ok(profile) => Solid::extrude(&profile, Axis::X, x0..x1, Caps::Both).ok(),
        Err(_) => None,
    };
    let deck = deck.or_else(|| {
        Box3::try_new([x0, y0, z0], [x1, deck_top, z1])
            .ok()
            .map(Solid::box_)
    });
    if let Some(deck) = deck {
        m.try_add_solid(budget, deck, ASPHALT, Look::Flat);
    }

    let band_t = RAIL_BAND.min(width_z * 0.12);
    let top_h = if flat {
        0.0
    } else {
        RAIL_TOP_H.min((y1 - deck_top) * 0.4)
    };
    if !flat && top_h > 0.0 {
        for &(z_lo, z_hi) in &[(z0, z0 + band_t), (z1 - band_t, z1)] {
            m.try_add_solid(
                budget,
                Solid::box_(
                    Box3::try_new([x0, y1 - top_h, z_lo], [x1, y1, z_hi]).unwrap_or(bounds),
                ),
                RAIL_BLUE,
                Look::Flat,
            );
        }
    }

    // The rest of each lattice side rail (posts and diagonals), all or nothing per side.
    if !flat {
        let post_half_x = POST_HALF_X.min(len_x * 0.05);
        for &(z_edge, outward) in &[(z0, -1.0f32), (z1, 1.0f32)] {
            let side = rail_side(
                bounds,
                deck_top,
                z_edge,
                outward,
                band_t,
                post_half_x,
                top_h,
            );
            if side.tris() > 0 {
                m.try_add(budget, side);
            }
        }
    }

    // Markings, one all-or-nothing group: white centre dashes, and edge lines on the flat
    // piece, whose rails do not mark its edges. Tall markings sit a few millimetres proud of
    // the deck; flat ones rise to the box top.
    let mark_top = if flat { y1 } else { deck_top + mark_h };
    if mark_top > deck_top && mark_top <= y1 + 1e-6 {
        let mut markings = Model::new();
        if flat {
            let edge_gap = 0.25f32.min(width_z * 0.08);
            let edge_w = EDGE_LINE_W.min(width_z * 0.06);
            let gap_x = 0.05f32.min(len_x * 0.02);
            for (lo, hi) in [
                (z0 + edge_gap, z0 + edge_gap + edge_w),
                (z1 - edge_gap - edge_w, z1 - edge_gap),
            ] {
                markings.push(box_model(
                    [x0 + gap_x, deck_top, lo],
                    [x1 - gap_x, mark_top, hi],
                    WHITE_LINE,
                ));
            }
        }
        let centre_w = CENTRE_LINE_W.min(width_z * 0.06);
        let zc = f32::midpoint(z0, z1);
        let dashes: u16 = if flat { 6 } else { 3 };
        let cell = len_x / f32::from(dashes);
        for k in 0..dashes {
            let cell_lo = x0 + cell * f32::from(k);
            markings.push(box_model(
                [cell_lo + cell * 0.225, deck_top, zc - centre_w / 2.0],
                [cell_lo + cell * 0.775, mark_top, zc + centre_w / 2.0],
                WHITE_LINE,
            ));
        }
        m.try_add(budget, markings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tall box: 8 x 1 x 8 m.
    fn tall_box() -> Box3 {
        Box3::try_new([-4.0, 0.0, -4.0], [4.0, 1.0, 4.0]).expect("the tall box")
    }

    /// The flat far box: 32 x 0.1 x 8 m.
    fn flat_box() -> Box3 {
        Box3::try_new([-16.0, 0.0, -4.0], [16.0, 0.1, 4.0]).expect("the flat box")
    }

    /// Builds the span in `bounds` under `tris`.
    fn built(bounds: Box3, tris: u32) -> Model {
        let mut m = Model::new();
        let mut budget = Budget(tris);
        road_span(bounds, &mut budget, &mut m);
        m
    }

    #[test]
    fn both_boxes_fill_their_box_at_the_floor_budget() {
        for bounds in [tall_box(), flat_box()] {
            let m = built(bounds, 120);
            assert_eq!(m.bounds(), Some(bounds), "the span fills its box at 120");
            assert!(m.tris() <= 120, "the span alone fits the floor budget");
        }
    }

    #[test]
    fn row_budget_200_draws_everything() {
        for bounds in [tall_box(), flat_box()] {
            let at_row = built(bounds, 200).tris();
            let at_full = built(bounds, 100_000).tris();
            assert_eq!(at_row, at_full, "budget 200 draws the same as unlimited");
            assert!(at_full <= 200, "the whole span fits the row budget");
        }
    }

    #[test]
    fn the_solids_are_closed() {
        for bounds in [tall_box(), flat_box()] {
            let mesh = built(bounds, 100_000).finish(bounds.size());
            assert!(
                crate::testing::is_closed(&mesh),
                "closed solids in {bounds:?}"
            );
        }
    }

    #[test]
    fn the_tall_span_has_blue_rails_and_the_flat_one_has_none() {
        let bounds = tall_box();
        let mesh = built(bounds, 200).finish(bounds.size());
        assert!(
            mesh.corner_colours
                .iter()
                .flatten()
                .any(|c| *c == RAIL_BLUE.0),
            "blue rails on the tall span"
        );
        assert!(
            mesh.corner_colours
                .iter()
                .flatten()
                .any(|c| *c == ASPHALT.0),
            "tarmac deck on the tall span"
        );
        let bounds = flat_box();
        let mesh = built(bounds, 200).finish(bounds.size());
        assert!(
            !mesh
                .corner_colours
                .iter()
                .flatten()
                .any(|c| *c == RAIL_BLUE.0),
            "no rails on the flat span"
        );
        assert!(
            mesh.corner_colours
                .iter()
                .flatten()
                .any(|c| *c == ASPHALT.0),
            "tarmac deck on the flat span"
        );
    }
}
