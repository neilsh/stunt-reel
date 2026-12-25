//! A road checkpoint: a thin asphalt slab with dashed lane lines, two booths on kerb islands
//! between the lanes under a sign gantry, raised barrier arms, striped rails by the gantry and
//! a guard hut with a pitched roof on the strip beside the road. Traffic drives through along
//! `z`; every lane stays open under the gantry.

use crate::parts::mark::{On, mark, rect};
use crate::prelude::*;
use crate::solid::{SideShading, rod, taper_box};

/// The height the gantry panel starts at, as a share of the box height (1.08 m of 1.46 m).
const CLEAR: f32 = 1.08 / 1.46;
/// The road's right edge, as a share of the box width.
const ROAD_END: f32 = 0.84;

/// Builds the checkpoint into `m`, spending from `budget` in piece order, so the slab, gantry
/// and hut alone already fill the box on every axis at the floor budget.
pub(super) fn build(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let at = |fx: f32, fy: f32, fz: f32| {
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(depth, bounds.min()[2]),
        ]
    };
    let mx = |v: f32| v / width;
    let my = |v: f32| v / height;
    let mz = |v: f32| v / depth;

    // The asphalt slab: the whole `z` face-to-face, the road's share of `x`, about 0.04 m thick,
    // with the dashed white lane lines painted on its top.
    let mut road = Model::new();
    add_box(
        &mut road,
        &mut Budget(u32::MAX),
        at(0.0, 0.0, 0.0),
        at(ROAD_END, my(0.04), 1.0),
        swatch::ASPHALT,
    );
    for fx in [ROAD_END / 3.0, 2.0 * ROAD_END / 3.0] {
        for fz in [0.16f32, 0.46] {
            let ring = rect(
                [fx - mx(0.05), fx + mx(0.05)],
                [fz - mz(0.62), fz + mz(0.62)],
            );
            mark(bounds, On::Top(my(0.04)), 0.002, &ring, swatch::WHITE)
                .lay(&mut road, &mut Budget(u32::MAX));
        }
    }
    m.try_add(budget, road);

    // The sign gantry across the road at the `+z` end: a wide panel from the clearance height
    // to the top of the box on two end posts whose feet are buried in the slab and whose heads
    // end inside the panel.
    let panel_z = 0.955;
    let panel_half = mz(0.035);
    // The panel with our pictogram painted on both faces: a plain white down-arrow over the
    // middle lane, its shaft and head arms as flat strips.
    let mut panel = Model::new();
    add_box(
        &mut panel,
        &mut Budget(u32::MAX),
        at(0.0, CLEAR, panel_z - panel_half),
        at(ROAD_END, 1.0, panel_z + panel_half),
        swatch::DARK_BLUE,
    );
    let arrow_x = ROAD_END / 2.0;
    let share = |fx: f32, metres_y: f32| [fx, my(metres_y)];
    let apex = share(arrow_x, 1.16);
    let mut arrow_rings: Vec<Vec<[f32; 2]>> = vec![vec![
        [arrow_x - mx(0.024), my(1.24)],
        [arrow_x + mx(0.024), my(1.24)],
        [arrow_x + mx(0.024), my(1.38)],
        [arrow_x - mx(0.024), my(1.38)],
    ]];
    for sign in [-1.0f32, 1.0] {
        let from = share(arrow_x + sign * mx(0.55), 1.27);
        // The arm's half width, square to its run in metres, back in shares.
        let (dx, dy) = ((apex[0] - from[0]) * width, (apex[1] - from[1]) * height);
        let len = dx.hypot(dy).max(f32::EPSILON);
        let (px, py) = (-dy / len * 0.024 / width, dx / len * 0.024 / height);
        arrow_rings.push(vec![
            [from[0] + px, from[1] + py],
            [apex[0] + px, apex[1] + py],
            [apex[0] - px, apex[1] - py],
            [from[0] - px, from[1] - py],
        ]);
    }
    // Not required: in a box taller than the row's the metre arrow misses the panel face.
    for ring in &arrow_rings {
        for on in [
            On::Front(panel_z + panel_half),
            On::Back(panel_z - panel_half),
        ] {
            let arrow = mark(bounds, on, 0.001, ring, swatch::WHITE);
            panel.try_decal_on_any(
                &mut Budget(u32::MAX),
                &arrow.frame,
                arrow.reach,
                &arrow.ring,
                swatch::WHITE,
                false,
            );
        }
    }
    m.try_add(budget, panel);
    for (fx0, fx1) in [
        (mx(0.02), mx(0.14)),
        (ROAD_END - mx(0.14), ROAD_END - mx(0.02)),
    ] {
        add_taper(
            m,
            budget,
            at(fx0, my(0.02), panel_z - mz(0.025)),
            at(fx1, CLEAR + my(0.05), panel_z + mz(0.025)),
            [0.15, 0.15, 0.0, 0.0],
            swatch::GREY,
        );
    }

    // The guard hut on the strip beside the road, reaching the `+x` face: a pale body under an
    // overhanging pitched roof (a triangular prism along `z`, its foot buried in the body top),
    // a door and a window plate facing the road, both buried in its road-side wall.
    let hut = (0.852f32, 0.988f32, 0.16f32, 0.50f32);
    // The hut body with its door and window painted on its road-side wall: the wall leans
    // back as it rises, so the reach covers the lean over the door and window.
    let hut_face = hut.0 - mx(0.02);
    let mut hut_body = Model::new();
    hut_body.add(
        taper_box([0.05, 0.05, 0.03, 0.03], true)
            .fit(at(hut.0, 0.0, hut.2), at(hut.1, my(0.92), hut.3)),
        swatch::WALL,
        Look::Flat,
    );
    let door_ring = rect([0.30, 0.38], [my(0.06), my(0.62)]);
    mark(
        bounds,
        On::Left(hut_face),
        0.009,
        &door_ring,
        swatch::DARK_WOOD,
    )
    .lay(&mut hut_body, &mut Budget(u32::MAX));
    let window_ring = rect([0.41, 0.48], [my(0.48), my(0.74)]);
    mark(
        bounds,
        On::Left(hut_face),
        0.009,
        &window_ring,
        swatch::GLASS,
    )
    .lay(&mut hut_body, &mut Budget(u32::MAX));
    m.try_add(budget, hut_body);
    let roof_ring = |fz: f32| {
        vec![
            at(ROAD_END, my(0.88), fz),
            at(1.0, my(0.88), fz),
            at(f32::midpoint(hut.0, hut.1), my(1.32), fz),
        ]
    };
    add_loft(
        m,
        budget,
        &[roof_ring(0.145), roof_ring(0.515)],
        swatch::ROOF_BROWN,
    );
    // Two booths on raised kerb islands between the lanes, under the gantry: a blue tapered
    // body buried in its island with a dark window band painted on its walls all round, a flat
    // roof slab overhanging it. Each island carries a barrier housing at its far end with a
    // short red-and-white arm raised nearly upright over the next lane, its tip well below the
    // gantry panel, so every lane stays open.
    for fx in [ROAD_END / 3.0, 2.0 * ROAD_END / 3.0] {
        add_taper(
            m,
            budget,
            at(fx - mx(0.31), my(0.02), 0.66),
            at(fx + mx(0.31), my(0.10), 0.88),
            [0.12, 0.12, 0.05, 0.05],
            swatch::GREY,
        );
        // The window band painted on each wall of the tapered body: the reach covers the
        // wall's lean over the band (about 0.023 m on the `x` walls, 0.037 m on the `z` walls).
        let mut booth = Model::new();
        add_taper(
            &mut booth,
            &mut Budget(u32::MAX),
            at(fx - mx(0.24), my(0.06), 0.70),
            at(fx + mx(0.24), my(0.80), 0.84),
            [0.06, 0.06, 0.04, 0.04],
            swatch::BLUE,
        );
        let band_x = rect([0.70 - mz(0.02), 0.84 + mz(0.02)], [my(0.42), my(0.64)]);
        let band_z = rect([fx - mx(0.26), fx + mx(0.26)], [my(0.42), my(0.64)]);
        for (on, ring, reach) in [
            (On::Right(fx + mx(0.24)), &band_x, 0.03 / width),
            (On::Left(fx - mx(0.24)), &band_x, 0.03 / width),
            (On::Front(0.84), &band_z, 0.045 / depth),
            (On::Back(0.70), &band_z, 0.045 / depth),
        ] {
            mark(bounds, on, reach, ring, swatch::GLASS).lay(&mut booth, &mut Budget(u32::MAX));
        }
        m.try_add(budget, booth);
        add_taper(
            m,
            budget,
            at(fx - mx(0.30), my(0.76), 0.685),
            at(fx + mx(0.30), my(0.85), 0.855),
            [0.08, 0.08, 0.04, 0.04],
            swatch::CHROME,
        );
        add_box(
            m,
            budget,
            at(fx - mx(0.15), my(0.08), 0.85),
            at(fx + mx(0.15), my(0.40), 0.885),
            swatch::NAVY_GREY,
        );
        let base = at(fx + mx(0.04), my(0.34), 0.8675);
        let mid = at(fx + mx(0.13), my(0.62), 0.8675);
        let tip = at(fx + mx(0.22), my(0.89), 0.8675);
        let shade = |p: [f32; 3], q: [f32; 3], t: f32| {
            p.iter()
                .zip(q.iter())
                .map(|(&a, &b)| (b - a).mul_add(t, a))
                .collect::<Vec<_>>()
                .try_into()
                .unwrap_or_default()
        };
        m.try_add_solid(
            budget,
            rod(shade(base, mid, -0.08), shade(base, mid, 1.06), 0.036, 3),
            swatch::RED,
            Look::Flat,
        );
        m.try_add_solid(
            budget,
            rod(shade(base, mid, 0.94), shade(mid, tip, 1.02), 0.030, 3),
            swatch::WHITE,
            Look::Flat,
        );
    }

    // Low striped guard rails along the two outer road edges near the gantry: a red and a white
    // panel on each edge, their feet buried in the slab.
    for fx in [mx(0.09), ROAD_END - mx(0.09)] {
        for (fz0, fz1, half, top, colour) in [
            (0.80f32, 0.88f32, 0.035f32, 0.36f32, swatch::RED),
            (0.89f32, 0.94f32, 0.031f32, 0.352f32, swatch::WHITE),
        ] {
            add_taper(
                m,
                budget,
                at(fx - mx(half), my(0.02), fz0),
                at(fx + mx(half), my(top), fz1),
                [0.10, 0.10, 0.04, 0.04],
                colour,
            );
        }
    }

    // The asphalt is tarmac; the blue booths and panel are paint, not water.
    m.ground(GroundKind::Tarmac, |c| c == swatch::ASPHALT.0);
    m.ground(GroundKind::Plain, |c| {
        c == swatch::BLUE.0 || c == swatch::DARK_BLUE.0
    });
}

/// Adds a closed flat-shaded box from `lo` to `hi` when `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    m.try_add_box(budget, lo, hi, colour);
}

/// Adds a closed tapered box (its top pulled in by `insets`) when `budget` can pay for it.
fn add_taper(
    m: &mut Model,
    budget: &mut Budget,
    lo: [f32; 3],
    hi: [f32; 3],
    insets: [f32; 4],
    colour: Colour,
) {
    m.try_add_solid(
        budget,
        taper_box(insets, true).fit(lo, hi),
        colour,
        Look::Flat,
    );
}

/// Adds a closed faceted loft through `rings` when `budget` can pay for it and it builds.
fn add_loft(m: &mut Model, budget: &mut Budget, rings: &[Vec<[f32; 3]>], colour: Colour) {
    if let Ok(solid) = Solid::loft(rings, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_overlap::coplanar_colour_overlaps;

    const SIZE: [f32; 3] = [9.94, 1.46, 8.38];

    fn mesh_at(budget: u32) -> stunt_core::world::OpenModelMesh {
        let bounds = Box3::try_new(
            [-SIZE[0] / 2.0, 0.0, -SIZE[2] / 2.0],
            [SIZE[0] / 2.0, SIZE[1], SIZE[2] / 2.0],
        )
        .expect("the nominal box");
        let mut m = Model::new();
        let mut budget = Budget(budget);
        build(bounds, &mut budget, &mut m);
        m.finish(SIZE)
    }

    #[test]
    fn no_flicker() {
        let mesh = mesh_at(400);
        assert_eq!(coplanar_colour_overlaps(&mesh, 1e-4), Vec::<String>::new());
    }

    #[test]
    fn every_piece_is_drawn_at_budget_400() {
        assert_eq!(
            mesh_at(400).triangles.len(),
            mesh_at(10_000).triangles.len(),
            "every piece is drawn at budget 400"
        );
    }

    #[test]
    fn lane_lines_and_booth_windows_are_painted_on_their_faces() {
        let mesh = mesh_at(400);
        let x0 = -SIZE[0] / 2.0;
        let z0 = -SIZE[2] / 2.0;
        // White lane dashes flat on the slab top (its 0.04 m face, lifted a decal's width).
        for fx in [ROAD_END / 3.0, 2.0 * ROAD_END / 3.0] {
            let cx = x0 + fx * SIZE[0];
            let dashes = mesh
                .triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.iter().all(|c| *c == swatch::WHITE.0))
                .filter(|((corners, _), _)| {
                    corners.iter().all(|p| (p[1] - 0.04).abs() < 0.0035)
                        && corners.iter().all(|p| (p[0] - cx).abs() < 0.06)
                })
                .count();
            assert!(
                dashes >= 2,
                "lane dashes at {fx} painted on the slab top: {dashes}"
            );
        }
        // The glass band on all four walls of each booth, inside the body's nominal faces.
        let cz = z0 + 0.77 * SIZE[2];
        let half_depth = 0.07 * SIZE[2];
        for fx in [ROAD_END / 3.0, 2.0 * ROAD_END / 3.0] {
            let cx = x0 + fx * SIZE[0];
            let glass: Vec<[f32; 3]> = mesh
                .triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.iter().all(|c| *c == swatch::GLASS.0))
                .flat_map(|((corners, _), _)| *corners)
                .filter(|p| p[1] > 0.40 && p[1] < 0.66)
                .filter(|p| (p[0] - cx).abs() < 0.30 && (p[2] - cz).abs() < half_depth + 0.05)
                .collect();
            assert!(!glass.is_empty(), "booth glass at {fx}");
            for p in &glass {
                assert!(
                    (p[0] - cx).abs() <= 0.2435 && (p[2] - cz).abs() <= half_depth + 0.0035,
                    "glass stands proud of the booth body: {p:?}"
                );
            }
            assert!(
                glass.iter().any(|p| p[0] > cx + 0.18) && glass.iter().any(|p| p[0] < cx - 0.18),
                "glass on both side walls at {fx}"
            );
            assert!(
                glass.iter().any(|p| p[2] > cz + 0.40) && glass.iter().any(|p| p[2] < cz - 0.40),
                "glass on both end walls at {fx}"
            );
        }
    }

    #[test]
    fn lanes_stay_clear_to_the_gantry_and_the_hut_reaches_the_far_face() {
        let mesh = mesh_at(400);
        // The finished mesh is centred in `x`/`z`; the road runs from the `-x` face to 0.84.
        let x0 = -SIZE[0] / 2.0;
        let lane = ROAD_END * SIZE[0] / 3.0;
        for (corners, _) in &mesh.triangles {
            let lo_x = corners.iter().fold(f32::INFINITY, |v, p| v.min(p[0]));
            let hi_x = corners.iter().fold(f32::NEG_INFINITY, |v, p| v.max(p[0]));
            let lo_y = corners.iter().fold(f32::INFINITY, |v, p| v.min(p[1]));
            let hi_y = corners.iter().fold(f32::NEG_INFINITY, |v, p| v.max(p[1]));
            for k in 0..3 {
                // The lane interiors, kept 0.35 m clear of the boundaries the islands and
                // raised arms stand on.
                let in_lane = lo_x < x0 + (lane * (k as f32 + 1.0) - 0.35)
                    && hi_x > x0 + (lane * k as f32 + 0.35);
                assert!(
                    !in_lane || hi_y <= 0.10 + 1e-3 || lo_y >= 1.08 - 1e-3,
                    "triangle {corners:?} hangs over lane {k}",
                );
            }
        }
        let reached_x = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter())
            .fold(f32::NEG_INFINITY, |v, p| v.max(p[0]));
        assert!(
            (reached_x - SIZE[0] / 2.0).abs() < 1e-3,
            "the hut reaches the +x face: {reached_x}",
        );
    }

    #[test]
    fn the_panel_faces_carry_the_arrow_on_both_sides_below_the_top() {
        let mesh = mesh_at(400);
        let panel_z = -SIZE[2] / 2.0 + 0.955 * SIZE[2];
        let mut below = false;
        let mut above = false;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            if colours.iter().all(|c| *c == swatch::WHITE.0)
                && corners.iter().all(|p| p[1] > 1.08 && p[1] < SIZE[1])
            {
                for p in corners {
                    below |= p[2] < panel_z;
                    above |= p[2] > panel_z;
                }
            }
        }
        assert!(below && above, "the arrow stands proud of both panel faces");
    }
}
