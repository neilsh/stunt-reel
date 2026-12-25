//! The `bridge` recipe's `overpass`: a road deck on dark red girders between two end piers.
//!
//! The `-z` pier stops at deck level with short horns; the `+z` pier's horns reach the box
//! top. Under-deck girders, parapet rails, and pier coping and buttresses are decorative groups,
//! each drawn whole or not at all; each lane marking is painted on the slab on its own.

use crate::parts::mark::{On, mark, rect};
use crate::prelude::*;
use crate::recipes::bridge::SEAT;
use crate::solid::taper_box;

/// Pier tan-brick pink.
const PIER: Colour = Colour::rgb(165, 130, 115);
/// Darker pier tone for coping and buttresses.
const PIER_DARK: Colour = Colour::rgb(148, 112, 100);
/// Girder dark red.
const GIRDER: Colour = Colour::rgb(110, 20, 35);
/// Road slab grey; gets the tarmac ground mark.
const TARMAC: Colour = Colour::rgb(124, 124, 124);
/// Lane marking white.
const MARKING: Colour = Colour::rgb(210, 210, 200);
/// Parapet rail steel grey.
const RAIL: Colour = Colour::rgb(140, 140, 135);

/// Deck top height as a share of the box height (20 m of 32.5 m).
const DECK_TOP_SHARE: f32 = 0.615;
/// Road slab thickness as a share of the box height.
const SLAB_SHARE: f32 = 0.022;
/// Girder depth below the deck top as a share of the box height (2.5 m of 32.5 m).
const GIRDER_SHARE: f32 = 0.077;
/// Pier main top, just below the deck top, as a share of the box height.
const MAIN_TOP_SHARE: f32 = 0.605;
/// Short `-z` horn top as a share of the box height (23 m of 32.5 m).
const SOUTH_HORN_SHARE: f32 = 0.708;
/// Pier footprint along `z` at the floor and at the top, as shares of the box length.
const PIER_FOOT_SHARE: f32 = 0.17;
const PIER_TOP_INNER_SHARE: f32 = 0.115;
const PIER_TOP_OUTER_SHARE: f32 = 0.022;
/// Horn width at each `x` edge, as a share of the box width.
const HORN_W_SHARE: f32 = 0.16;

/// A closed solid from extruding a planar outline, or `None` when it degenerates.
fn extruded(points: &[[f32; 2]], axis: Axis, span: core::ops::Range<f32>) -> Option<Solid> {
    let p = Profile::poly(points).ok()?;
    Solid::extrude(&p, axis, span, Caps::Both).ok()
}

/// Adds a plain box solid to `child` when it has volume.
fn push_box(child: &mut Model, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    if let Ok(b) = Box3::try_new(lo, hi)
        && b.has_volume()
    {
        child.add(Solid::box_(b), colour, Look::Flat);
    }
}

/// Adds a tapered box (chamfered top) to `child` when it has volume.
fn push_tapered(child: &mut Model, lo: [f32; 3], hi: [f32; 3], insets: [f32; 4], colour: Colour) {
    if let Ok(b) = Box3::try_new(lo, hi)
        && b.has_volume()
    {
        child.add(taper_box(insets, true).fit_box(b), colour, Look::Flat);
    }
}

/// Adds the overpass structure into `bounds` as far as `budget` allows.
pub(super) fn overpass(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [x1, y1, z1] = bounds.max();
    let (w, h, l) = (bounds.width(), bounds.height(), bounds.length());
    let xf = |s: f32| x0 + s * w;
    let yf = |s: f32| y0 + s * h;
    let zf = |s: f32| z0 + s * l;
    let deck_top = yf(DECK_TOP_SHARE);
    let slab_bottom = deck_top - SLAB_SHARE * h;
    let main_top = yf(MAIN_TOP_SHARE);
    let girder_bottom = deck_top - GIRDER_SHARE * h;

    // Essential pier mains first: battered side profiles extruded across the full width.
    // The outer face also leans in toward the top, so both faces batter.
    let south_main = extruded(
        &[
            [y0, z0],
            [y0, zf(PIER_FOOT_SHARE)],
            [main_top, zf(PIER_TOP_INNER_SHARE)],
            [main_top, zf(PIER_TOP_OUTER_SHARE)],
        ],
        Axis::X,
        x0 + SEAT..x1 - SEAT,
    );
    let north_main = extruded(
        &[
            [y0, z1],
            [y0, zf(1.0 - PIER_FOOT_SHARE)],
            [main_top, zf(1.0 - PIER_TOP_INNER_SHARE)],
            [main_top, zf(1.0 - PIER_TOP_OUTER_SHARE)],
        ],
        Axis::X,
        x0 + SEAT..x1 - SEAT,
    );
    if let Some(solid) = north_main {
        m.try_add_solid(budget, solid, PIER, Look::Flat);
    }
    if let Some(solid) = south_main {
        m.try_add_solid(budget, solid, PIER, Look::Flat);
    }

    // Essential horns: chamfer-topped blocks at the pier `x` edges, seated into the pier
    // mains. The `+z` pair reaches the box top; the `-z` pair stops a little above the deck.
    let horn_bottom = main_top - 0.02 * h;
    // Horns are essential: add them one by one so all four fit the floor budget together
    // with the pier mains and the slab under it.
    let mut horn_solids: Vec<Solid> = Vec::new();
    for &(hx0, hx1) in &[
        (x0 + SEAT, xf(HORN_W_SHARE)),
        (xf(1.0 - HORN_W_SHARE), x1 - SEAT),
    ] {
        for (lo, hi) in [
            (
                [hx0, horn_bottom, zf(0.018)],
                [hx1, yf(SOUTH_HORN_SHARE), zf(0.12)],
            ),
            ([hx0, horn_bottom, zf(0.88)], [hx1, y1, zf(0.982)]),
        ] {
            if let Ok(b) = Box3::try_new(lo, hi)
                && b.has_volume()
            {
                horn_solids.push(taper_box([0.15, 0.15, 0.15, 0.15], true).fit_box(b));
            }
        }
    }
    // `+z` horns first so the tall pair is in even at a tight budget.
    horn_solids.sort_by(|a, b| b.bounds().1[1].total_cmp(&a.bounds().1[1]));
    for solid in horn_solids {
        m.try_add_solid(budget, solid, PIER, Look::Flat);
    }

    // Essential road slab: a chamfered-underside deck running over both piers to the box's ends.
    let (slab_x0, slab_x1) = (xf(0.04), xf(0.96));
    let chamfer_x = 0.03 * w;
    let chamfer_y = 0.45 * SLAB_SHARE * h;
    let slab = extruded(
        &[
            [slab_x0, slab_bottom + chamfer_y],
            [slab_x0 + chamfer_x, slab_bottom],
            [slab_x1 - chamfer_x, slab_bottom],
            [slab_x1, slab_bottom + chamfer_y],
            [slab_x1, deck_top],
            [slab_x0, deck_top],
        ],
        Axis::Z,
        z0..z1,
    );
    if let Some(solid) = slab
        && m.try_add_solid(budget, solid, TARMAC, Look::Flat)
    {
        m.ground(GroundKind::Tarmac, |c| c == TARMAC.0);
        paint_lanes(bounds, budget, m);
    }

    // Decorative group: three longitudinal girders and four cross beams under the deck.
    // The space between the piers stays open below them.
    let mut underdeck = Model::new();
    let girder_top = slab_bottom + 0.5 * SLAB_SHARE * h;
    for &cx in &[xf(0.25), xf(0.5), xf(0.75)] {
        let top_hw = 0.0175 * w;
        let bot_hw = 0.011 * w;
        if let Some(solid) = extruded(
            &[
                [cx - top_hw, girder_top],
                [cx + top_hw, girder_top],
                [cx + bot_hw, girder_bottom],
                [cx - bot_hw, girder_bottom],
            ],
            Axis::Z,
            zf(0.10)..zf(0.90),
        ) {
            underdeck.add(solid, GIRDER, Look::Flat);
        }
    }
    let beam_top = girder_bottom + 0.03 * h;
    let beam_bottom = girder_bottom - 0.025 * h;
    let beam_chamfer_y = 0.4 * (beam_top - beam_bottom);
    for &zc in &[zf(0.30), zf(0.433), zf(0.567), zf(0.70)] {
        let hw = 0.007 * l;
        let dz = 0.004 * l;
        if let Some(solid) = extruded(
            &[
                [beam_bottom + beam_chamfer_y, zc - hw],
                [beam_bottom, zc - hw + dz],
                [beam_bottom, zc + hw - dz],
                [beam_bottom + beam_chamfer_y, zc + hw],
                [beam_top, zc + hw],
                [beam_top, zc - hw],
            ],
            Axis::X,
            xf(0.05)..xf(0.95),
        ) {
            underdeck.add(solid, GIRDER, Look::Flat);
        }
    }
    m.try_add(budget, underdeck);

    // Decorative group: parapet railing along both deck edges between the piers.
    let mut parapet = Model::new();
    for &(rx0, rx1) in &[(xf(0.045), xf(0.059)), (xf(0.941), xf(0.955))] {
        push_tapered(
            &mut parapet,
            [rx0, deck_top + 0.020 * h, zf(0.18)],
            [rx1, deck_top + 0.035 * h, zf(0.82)],
            [0.15, 0.15, 0.02, 0.02],
            RAIL,
        );
        push_box(
            &mut parapet,
            [rx0, deck_top + 0.011 * h, zf(0.18)],
            [rx1, deck_top + 0.019 * h, zf(0.82)],
            RAIL,
        );
        for &zc in &[zf(0.24), zf(0.38), zf(0.52), zf(0.66), zf(0.80)] {
            push_box(
                &mut parapet,
                [rx0, deck_top - 0.008 * h, zc - 0.004 * l],
                [rx1, deck_top + 0.028 * h, zc + 0.004 * l],
                RAIL,
            );
        }
    }
    m.try_add(budget, parapet);

    // Decorative group: a coping course on each pier top and battered buttress wedges
    // climbing the inner pier faces.
    let mut trim = Model::new();
    push_box(
        &mut trim,
        [x0, main_top - 0.010 * h, zf(0.015)],
        [x1, main_top + 0.006 * h, zf(0.12)],
        PIER_DARK,
    );
    push_box(
        &mut trim,
        [x0, main_top - 0.010 * h, zf(0.88)],
        [x1, main_top + 0.006 * h, zf(0.985)],
        PIER_DARK,
    );
    for &cx in &[xf(0.25), xf(0.5), xf(0.75)] {
        let wedge_top = y0 + 0.50 * h;
        if let Some(solid) = extruded(
            &[[y0, zf(0.245)], [y0, zf(0.09)], [wedge_top, zf(0.09)]],
            Axis::X,
            (cx - 0.045 * w)..(cx + 0.045 * w),
        ) {
            trim.add(solid, PIER_DARK, Look::Flat);
        }
        if let Some(solid) = extruded(
            &[[y0, zf(0.755)], [y0, zf(0.91)], [wedge_top, zf(0.91)]],
            Axis::X,
            (cx - 0.045 * w)..(cx + 0.045 * w),
        ) {
            trim.add(solid, PIER_DARK, Look::Flat);
        }
    }
    m.try_add(budget, trim);
}

/// Paints the lane markings on the slab top: centre dashes and edge lines.
fn paint_lanes(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let dashes = (0..6).map(|k| {
        let za = 0.18 + 0.11 * k as f32;
        ([0.494, 0.506], [za, za + 0.055])
    });
    let edges = [[0.10, 0.11], [0.89, 0.90]].map(|x| (x, [0.16, 0.84]));
    for (x, z) in dashes.chain(edges) {
        mark(bounds, On::Top(DECK_TOP_SHARE), 1e-4, &rect(x, z), MARKING).lay(m, budget);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The model reaches every side of `bounds`, its piers a hair inside the two `x` sides.
    fn assert_fills(m: &Model, bounds: Box3) {
        let found = m.bounds().expect("a model");
        for (got, want) in found
            .min()
            .iter()
            .chain(&found.max())
            .zip(bounds.min().iter().chain(&bounds.max()))
        {
            assert!((got - want).abs() <= SEAT + 1e-4, "{found:?} in {bounds:?}");
        }
    }

    /// The overpass box: 16 m wide, 32.5 m high, 64 m long.
    fn overpass_box() -> Box3 {
        Box3::try_new([-8.0, 0.0, -32.0], [8.0, 32.5, 32.0]).expect("the overpass box")
    }

    /// Builds the overpass in `bounds` under `tris`.
    fn built(bounds: Box3, tris: u32) -> Model {
        let mut m = Model::new();
        let mut budget = Budget(tris);
        overpass(bounds, &mut budget, &mut m);
        m
    }

    #[test]
    fn the_essentials_reach_every_face_at_the_floor_budget() {
        let bounds = overpass_box();
        let m = built(bounds, 120);
        assert!(m.tris() > 0, "the essentials are drawn");
        assert!(m.tris() <= 120, "the essentials fit the floor budget");
        assert_fills(&m, bounds);
    }

    #[test]
    fn both_rows_draw_everything() {
        let bounds = overpass_box();
        let full = built(bounds, 100_000).tris();
        assert_eq!(
            built(bounds, 650).tris(),
            full,
            "the far row draws all pieces"
        );
        assert_eq!(
            built(bounds, 770).tris(),
            full,
            "the near row draws all pieces"
        );
        assert!(full <= 650, "everything fits the far row: {full}");
    }

    #[test]
    fn the_mesh_is_closed_and_the_space_under_the_deck_is_open() {
        let bounds = overpass_box();
        let mut mesh = built(bounds, 100_000).finish(bounds.size());
        mesh.triangles.truncate(mesh.triangles.len() - mesh.decals);
        assert!(crate::testing::is_closed(&mesh), "every solid is closed");
        let [_, y1, _] = bounds.max();
        let clearance = (DECK_TOP_SHARE - GIRDER_SHARE) * y1 - 1.5;
        let under = mesh
            .triangles
            .iter()
            .flat_map(|(tri, _)| tri.iter().copied())
            .filter(|p| p[1] < clearance && p[2].abs() < 10.0)
            .count();
        assert_eq!(under, 0, "no vertices in the clear space under the girders");
    }

    #[test]
    fn a_thin_box_still_fills_its_box_closed() {
        let bounds = Box3::try_new([-0.05, 0.0, -32.0], [0.05, 32.5, 32.0]).expect("a thin box");
        let m = built(bounds, 120);
        assert_fills(&m, bounds);
        let mut mesh = built(bounds, 100_000).finish(bounds.size());
        mesh.triangles.truncate(mesh.triangles.len() - mesh.decals);
        assert!(crate::testing::is_closed(&mesh), "every solid is closed");
    }
}
