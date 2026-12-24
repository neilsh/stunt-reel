//! The `bridge` recipe's `mound_span`: a road bridge along `x` between two grassed mounds,
//! under a bow arch on each side.
//!
//! Each mound is a hexagonal frustum pointed along `x` and flat-sided in `z`, reaching the
//! box ends, both `z` faces and the floor.
//! The road ramps from the floor at each end up the mound slope to deck height at the
//! mound's flat top, then spans flat between the mounds, open underneath.
//! Each bow is a triangular-section loft of six straight bands, tapering to a point buried
//! in the deck at its feet and reaching the box top at mid-span, with hangers to the deck
//! and two tapered piers below it.

use crate::parts::cable::strut;
use crate::prelude::*;
use crate::solid::{SideShading, taper_box};

/// The mounds' flat-top height, as a share of the box height (4 m of 12 m).
const MOUND_TOP_SHARE: f32 = 1.0 / 3.0;
/// The road deck's top height, as a share of the box height (4.3 m of 12 m).
const DECK_TOP_SHARE: f32 = 4.3 / 12.0;
/// The road slab's thickness, as a share of the box height.
const ROAD_THICK_SHARE: f32 = 0.03;
/// Each mound's length, as a share of the box length (32 m of 128 m).
const MOUND_LEN_SHARE: f32 = 0.25;
/// A mound top's size as a share of its base.
const MOUND_TOP_SCALE: f32 = 0.55;
/// The road's half-width, as a share of the box width (a 9 m road in 32 m).
const ROAD_HALF_SHARE: f32 = 9.0 / 64.0;
/// A bow's offset from the box centre in `z`, as a share of the box width.
const BOW_OFFSET_SHARE: f32 = 0.125;
/// Straight bands in each bow.
const BOW_SEGMENTS: usize = 6;
/// A bow section's height, as a share of the box height.
const BOW_SECTION_H_SHARE: f32 = 0.045;
/// A bow section's width, as a share of the box width.
const BOW_SECTION_W_SHARE: f32 = 0.014;
/// Hanger positions along a bow, as shares of the deck span.
const HANGER_U: [f32; 3] = [0.25, 0.5, 0.75];
/// Pier positions along the deck span.
const PIER_U: [f32; 2] = [0.35, 0.65];

/// The grey of the road; it takes the tarmac ground mark.
const ROAD_COLOUR: Colour = Colour::rgb(124, 124, 124);
/// Steel blue of the bows and their hangers.
const STEEL: Colour = Colour::rgb(60, 90, 170);
/// Concrete of the piers.
const PIER_COLOUR: Colour = Colour::rgb(155, 150, 140);

/// The bow's top height at share `u` along the deck span: deck height at the ends, the box
/// top at the middle.
fn bow_top(u: f32, deck_top: f32, y1: f32) -> f32 {
    deck_top + (y1 - deck_top) * (4.0 * u * (1.0 - u))
}

/// One mound: a hexagonal frustum centred at `cx`, pointed along `x`, flat-sided in `z`.
fn mound(bounds: Box3, cx: f32) -> Option<Solid> {
    let [_, y0, z0] = bounds.min();
    let [_, _, z1] = bounds.max();
    let rx = bounds.width() * MOUND_LEN_SHARE / 2.0;
    let rz = (z1 - z0) / 2.0;
    let cz = f32::midpoint(z0, z1);
    let top_y = y0 + bounds.height() * MOUND_TOP_SHARE;
    let ring = |scale: f32, y: f32| {
        [
            [cx + rx * scale, y, cz],
            [cx + rx * scale / 2.0, y, cz + rz * scale],
            [cx - rx * scale / 2.0, y, cz + rz * scale],
            [cx - rx * scale, y, cz],
            [cx - rx * scale / 2.0, y, cz - rz * scale],
            [cx + rx * scale / 2.0, y, cz - rz * scale],
        ]
        .to_vec()
    };
    Solid::loft(
        &[ring(1.0, y0), ring(MOUND_TOP_SCALE, top_y)],
        Caps::Both,
        SideShading::Faceted,
    )
    .ok()
}

/// One bow at `zc`: a triangular-section loft of six bands on the deck span, its feet
/// tapering to points inside the road slab and its top touching the box top.
fn bow(bounds: Box3, zc: f32, deck_top: f32, deck_bot: f32) -> Option<Solid> {
    let [x0, y0, _] = bounds.min();
    let [_, y1, _] = bounds.max();
    let length = bounds.width();
    let deck_x0 = x0 + length * MOUND_LEN_SHARE;
    let deck_len = length * (1.0 - 2.0 * MOUND_LEN_SHARE);
    let sec_h = bounds.height() * BOW_SECTION_H_SHARE;
    let sec_w = bounds.length() * BOW_SECTION_W_SHARE;
    let pole_y = f32::midpoint(deck_top, deck_bot);
    let rings: Vec<Vec<[f32; 3]>> = (0..=BOW_SEGMENTS)
        .map(|i| {
            let u = i as f32 / BOW_SEGMENTS as f32;
            let x = deck_x0 + u * deck_len;
            if i == 0 || i == BOW_SEGMENTS {
                return vec![[x, pole_y, zc]; 3];
            }
            let top = bow_top(u, deck_top, y1).min(y1);
            let bot = (top - sec_h).max(y0);
            vec![
                [x, top, zc],
                [x, bot, zc + sec_w / 2.0],
                [x, bot, zc - sec_w / 2.0],
            ]
        })
        .collect();
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
}

/// Adds the mound span into `bounds` as far as `budget` allows.
pub(super) fn mound_span(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [x1, y1, z1] = bounds.max();
    let length = bounds.width();
    let width = bounds.length();
    let height = bounds.height();
    let cz = f32::midpoint(z0, z1);

    let deck_top = y0 + height * DECK_TOP_SHARE;
    let thick = height * ROAD_THICK_SHARE;
    let deck_bot = (deck_top - thick).max(y0);
    let road_half = width * ROAD_HALF_SHARE;
    let mound_rx = length * MOUND_LEN_SHARE / 2.0;
    let left_cx = x0 + mound_rx;
    let right_cx = x1 - mound_rx;
    // Where each ramp reaches deck height: the near tip of the mound's flat top.
    let ramp_x0 = left_cx - mound_rx * MOUND_TOP_SCALE;
    let ramp_x1 = right_cx + mound_rx * MOUND_TOP_SCALE;
    let deck_x0 = x0 + length * MOUND_LEN_SHARE;
    let deck_len = length * (1.0 - 2.0 * MOUND_LEN_SHARE);

    // The mounds first: they reach both x ends, both z faces and the floor.
    for cx in [left_cx, right_cx] {
        if let Some(mound) = mound(bounds, cx) {
            m.try_add_solid(budget, mound, swatch::GRASS, Look::Flat);
        }
    }

    // The road next: stem rings on the floor at both ends, deck height across the middle.
    // A stem ring needs no cap, so the ramps taper to a floor edge.
    let road_stations = [
        (x0, y0, y0),
        (ramp_x0, deck_top, deck_bot),
        (ramp_x1, deck_top, deck_bot),
        (x1, y0, y0),
    ];
    let road_rings: Vec<Vec<[f32; 3]>> = road_stations
        .iter()
        .map(|&(x, top, bot)| {
            vec![
                [x, bot, cz - road_half],
                [x, bot, cz + road_half],
                [x, top, cz + road_half],
                [x, top, cz - road_half],
            ]
        })
        .collect();
    if let Ok(road) = Solid::loft(&road_rings, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, road, ROAD_COLOUR, Look::Flat);
    }

    // The bows last of the essentials: they reach the box top.
    let bow_offset = width * BOW_OFFSET_SHARE;
    let sec_h = height * BOW_SECTION_H_SHARE;
    let sec_w = width * BOW_SECTION_W_SHARE;
    for bow_z in [cz - bow_offset, cz + bow_offset] {
        if let Some(bow) = bow(bounds, bow_z, deck_top, deck_bot) {
            m.try_add_solid(budget, bow, STEEL, Look::Flat);
        }
    }

    // Two tapered piers under the deck, tops buried in the slab, as one group.
    let mut piers = Model::new();
    let pier_hx = length * 0.01;
    let pier_hz = road_half * 0.72;
    let pier_top = (deck_bot + thick * 0.4).min(deck_top);
    if pier_top > y0 {
        for &u in &PIER_U {
            let px = deck_x0 + deck_len * u;
            if let Ok(pier_box) = Box3::try_new(
                [px - pier_hx, y0, cz - pier_hz],
                [px + pier_hx, pier_top, cz + pier_hz],
            ) {
                piers.add(
                    taper_box([0.15; 4], true).fit_box(pier_box),
                    PIER_COLOUR,
                    Look::Flat,
                );
            }
        }
    }
    m.try_add(budget, piers);

    // Hangers from each bow down into the deck, as one group.
    let mut hangers = Model::new();
    let hanger_half = (sec_w * 0.3).min(length * 0.02).min(width * 0.02);
    let hanger_bot = deck_bot + thick * 0.25;
    if hanger_half > 0.0 {
        for bow_z in [cz - bow_offset, cz + bow_offset] {
            for &u in &HANGER_U {
                let top = bow_top(u, deck_top, y1) - sec_h * 0.5;
                if top > hanger_bot {
                    let x = deck_x0 + deck_len * u;
                    hangers.push(strut(
                        [x, hanger_bot, bow_z],
                        [x, top, bow_z],
                        hanger_half,
                        STEEL,
                    ));
                }
            }
        }
    }
    m.try_add(budget, hangers);

    m.ground(GroundKind::Tarmac, |c| c == ROAD_COLOUR.0);
    m.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The span's box: 128 m long, 12 m high and 32 m wide, as `finish` settles it.
    fn span_box() -> Box3 {
        Box3::try_new([-64.0, 0.0, -16.0], [64.0, 12.0, 16.0]).expect("the span box")
    }

    /// Builds the span in `bounds` under `tris`.
    fn built(bounds: Box3, tris: u32) -> Model {
        let mut m = Model::new();
        let mut budget = Budget(tris);
        mound_span(bounds, &mut budget, &mut m);
        m
    }

    /// Asserts `m` fills `bounds` on every axis.
    fn assert_fills(m: &Model, bounds: Box3) {
        let got = m.bounds().expect("the span is drawn");
        for a in 0..3 {
            let span = bounds.max()[a] - bounds.min()[a];
            let tol = span * 0.01 + 1e-4;
            assert!(
                (got.min()[a] - bounds.min()[a]).abs() < tol,
                "axis {a} min: got {:?}, want {:?}",
                got.min(),
                bounds.min()
            );
            assert!(
                (got.max()[a] - bounds.max()[a]).abs() < tol,
                "axis {a} max: got {:?}, want {:?}",
                got.max(),
                bounds.max()
            );
        }
    }

    #[test]
    fn the_essentials_fill_the_box_at_the_floor_and_large_budgets() {
        let bounds = span_box();
        for tris in [120, 100_000] {
            let m = built(bounds, tris);
            assert!(m.tris() > 0, "drawn at budget {tris}");
            assert!(m.tris() <= tris, "within budget {tris}");
            assert_fills(&m, bounds);
        }
    }

    #[test]
    fn the_row_budget_draws_everything() {
        let bounds = span_box();
        let near = built(bounds, 220);
        let full = built(bounds, 100_000);
        assert_eq!(
            near.tris(),
            full.tris(),
            "row budget {} vs large budget {}",
            near.tris(),
            full.tris()
        );
        assert_eq!(
            full.tris(),
            120 + 24 + 72,
            "essentials 120 + piers 24 + hangers 72"
        );
    }

    #[test]
    fn the_solids_are_closed_at_each_budget() {
        let bounds = span_box();
        for tris in [120, 220, 100_000] {
            let mesh = built(bounds, tris).finish(bounds.size());
            assert!(
                crate::testing::is_closed(&mesh),
                "closed solids at budget {tris}"
            );
        }
    }

    #[test]
    fn odd_boxes_still_fill_and_close() {
        for bounds in [
            Box3::try_new([-2.0, 0.0, -2.0], [2.0, 6.0, 2.0]).expect("a thick box"),
            Box3::try_new([-64.0, 0.0, -0.05], [64.0, 12.0, 0.05]).expect("a narrow box"),
            Box3::try_new([-64.0, 0.0, -16.0], [64.0, 0.1, 16.0]).expect("a shallow box"),
            Box3::try_new([-0.05, 0.0, -16.0], [0.05, 12.0, 16.0]).expect("a short box"),
        ] {
            let m = built(bounds, 100_000);
            assert_fills(&m, bounds);
            let mesh = m.finish(bounds.size());
            assert!(
                crate::testing::is_closed(&mesh),
                "closed solids in {bounds:?}"
            );
        }
    }

    #[test]
    fn the_bow_reaches_the_top_and_the_deck_sits_below_it() {
        let bounds = span_box();
        let mesh = built(bounds, 100_000).finish(bounds.size());
        let corners: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(tri, _)| tri.iter().copied())
            .collect();
        assert!(
            corners
                .iter()
                .any(|p| (p[1] - 12.0).abs() < 1e-3 && p[0].abs() < 1.0),
            "a bow top reaches ymax at mid-span"
        );
        assert!(
            corners
                .iter()
                .any(|p| (p[1] - 4.3).abs() < 1e-3 && p[2].abs() < 4.6),
            "the deck top is at 4.3 m"
        );
    }
}
