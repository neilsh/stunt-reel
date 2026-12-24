//! A tiered garden fountain: a twelve-sided stone pool with a wider coping lip and recessed
//! water, a baluster stem carrying two or three shrinking cup bowls, thin falling streams
//! staggered between the tiers, and a gold bud with a water jet reaching the top of the box.

#![expect(
    clippy::indexing_slicing,
    reason = "tier tables indexed by the tier number, always within the three tiers listed"
)]

use crate::prelude::*;
use crate::solid::{BallTier, SideShading, ball};

/// Builds the fountain into `m`, spending from `budget` in piece order, so the pool tub and
/// the jet alone (96 + 22 triangles) already fill the box on every axis at the floor budget:
/// the tub's coping lip is the widest thing and stands on the floor, and the jet's tip is the
/// top of the box. Two bowls when the box is under a metre high, three when higher.
pub(super) fn fountain(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let [x0, y0, z0] = bounds.min();
    let [cx, cz] = [
        f32::midpoint(x0, bounds.max()[0]),
        f32::midpoint(z0, bounds.max()[2]),
    ];
    let [half_w, half_d] = [width / 2.0, depth / 2.0];
    let at_y = |fy: f32| fy.mul_add(height, y0);
    // Spins `stations` (`[y share of the height, radius share]`) about the box's centre axis,
    // with elliptical radii in metres at share 1 along `x` then `z`.
    let turned = |radii: [f32; 2],
                  sides: usize,
                  turn: f32,
                  stations: &[(f32, f32)],
                  caps: Caps,
                  shading: SideShading|
     -> Option<Solid> {
        let stations: Vec<[f32; 2]> = stations
            .iter()
            .map(|&(fy, share)| [fy.mul_add(height, y0), share])
            .collect();
        Solid::revolve(
            Round {
                axis: Axis::Y,
                centre: [cx, y0, cz],
                radii,
                sides,
                turn,
            },
            &stations,
            caps,
            shading,
        )
        .ok()
    };

    let tiers = if height < 1.0 { 2 } else { 3 };
    let rim_fys: [f32; 3] = [0.38, 0.58, 0.76];
    let rim_fys: [f32; 3] = if tiers == 2 {
        [0.48, 0.74, 0.74]
    } else {
        rim_fys
    };
    // Each bowl's rim radius as a share of the pool's half extent, shrinking upward.
    let rim_fracs = [0.50f32, 0.37, 0.25];
    let depth_f = 0.09f32;

    // The pool tub first: one twelve-sided loft from the floor centre out to the coping
    // underside, up the coping lip, over its top and down the inner cone to the inner floor
    // centre. The `turn` and `reach` scale put a flat coping facet exactly on each box face.
    let reach = 1.0 / (std::f32::consts::PI / 12.0).cos();
    let pool_radii = [half_w * reach, half_d * reach];
    let pool_top = 0.24f32;
    let pool_water_top = 0.19f32;
    if let Some(pool) = turned(
        pool_radii,
        12,
        0.5,
        &[
            (0.0, 0.0),
            (0.0, 0.93),
            (pool_top, 1.0),
            (pool_top, 0.82),
            (0.08, 0.80),
            (0.08, 0.0),
        ],
        Caps::Neither,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, pool, swatch::GREY, Look::Flat);
    }

    // The jet next, so the box top is reached within the floor budget: a smooth twelve-sided
    // water cone whose apex is the top of the box and whose base is buried in the gold bud.
    let top_rim = rim_fys[tiers - 1];
    let bud_base = top_rim + 0.055;
    let bud_top = bud_base + 0.11;
    let jet_base = bud_top - 0.02;
    let jet_r = 0.035 * width.min(depth);
    let jet_h = (1.0 - jet_base) * height;
    let jet = Solid::cone(jet_r, 0.0, jet_h, 12).translate([cx, at_y(jet_base), cz]);
    m.try_add_solid(budget, jet, swatch::WATER, Look::Gouraud);

    // The baluster stem: a foot flare in the pool, a bulb under the lowest bowl, then a neck
    // entering each bowl's underside and a knob swelling out of each bowl's water.
    let mut stem: Vec<(f32, f32)> = vec![(0.05, 0.0), (0.09, 1.4), (0.17, 0.8)];
    stem.push((rim_fys[0] - depth_f - 0.06, 1.05));
    for (i, &rim) in rim_fys.iter().enumerate().take(tiers) {
        stem.push((rim - depth_f - 0.015, 0.62));
        stem.push((rim + 0.035, if i + 1 == tiers { 0.82 } else { 0.88 }));
    }
    stem.push((bud_base + 0.02, 0.0));
    if let Some(stem_solid) = turned(
        [0.07 * width, 0.07 * depth],
        8,
        0.0,
        &stem,
        Caps::Neither,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, stem_solid, swatch::WALL, Look::Gouraud);
    }

    // The gold bud: a smooth ball stretched upright, its foot buried over the stem's top pole.
    let bud = ball(BallTier::Ring).fit(
        [cx - 0.055 * width, at_y(bud_base), cz - 0.055 * depth],
        [cx + 0.055 * width, at_y(bud_top), cz + 0.055 * depth],
    );
    m.try_add_solid(budget, bud, swatch::GOLD, Look::Gouraud);

    // The pool water: a twelve-sided disc recessed below the coping top, its edge buried in
    // the pool's inner cone and its foot inside the tub floor.
    let pool_water_radii = pool_radii.map(|r| r * 0.818);
    if let Some(water) = turned(
        pool_water_radii,
        12,
        0.5,
        &[(0.05, 1.0), (pool_water_top, 1.0)],
        Caps::Both,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, water, swatch::WATER, Look::Flat);
    }

    // A stepped plinth ring proud of the pool wall at the floor, its foot inside the tub.
    if let Some(plinth) = turned(
        pool_radii,
        12,
        0.5,
        &[(0.0, 0.97), (0.035, 0.95)],
        Caps::Both,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, plinth, swatch::GREY.darker(0.18), Look::Flat);
    }

    // The bowls, lowest first: a shallow cup lofted from its underside centre, over the rim
    // and down to the inner floor centre, each holding a level water disc whose edge is
    // buried in the cup wall.
    for i in 0..tiers {
        let rim = rim_fys[i];
        let radii = [rim_fracs[i] * half_w, rim_fracs[i] * half_d];
        if let Some(bowl) = turned(
            radii,
            10,
            0.0,
            &[
                (rim - depth_f, 0.0),
                (rim - 0.05, 0.74),
                (rim, 1.0),
                (rim, 0.87),
                (rim - 0.04, 0.60),
                (rim - 0.045, 0.0),
            ],
            Caps::Neither,
            SideShading::Smooth,
        ) {
            m.try_add_solid(budget, bowl, swatch::WALL, Look::Gouraud);
        }
        if let Some(water) = turned(
            radii.map(|r| r * 0.78),
            10,
            0.0,
            &[(rim - 0.055, 1.0), (rim - 0.02, 1.0)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            m.try_add_solid(budget, water, swatch::WATER, Look::Flat);
        }
    }

    // Falling streams: two square beams on a bent path from inside each bowl's rim, out over
    // the edge and down into the water below, three to a tier and staggered a half-step
    // between tiers so no stream lands on the one below.
    let stream_half = 0.0075 * width.min(depth);
    let on_circle = |frac: f32, fy: f32, angle: f32| {
        let (sin, cos) = angle.sin_cos();
        [cx + frac * half_w * cos, at_y(fy), cz + frac * half_d * sin]
    };
    for i in 0..tiers {
        let rim = rim_fys[i];
        let lower_top = if i == 0 {
            pool_water_top
        } else {
            rim_fys[i - 1] - 0.02
        };
        let lower_disc = if i == 0 {
            0.818 * reach
        } else {
            0.78 * rim_fracs[i - 1]
        };
        let end_frac = (0.92 * rim_fracs[i]).min(lower_disc * 0.88);
        let drop = rim - lower_top;
        for degrees in [25.0f32, 145.0, 265.0] {
            let angle = (degrees + 60.0 * i as f32).to_radians();
            let start = on_circle(0.88 * rim_fracs[i], rim - 0.008, angle);
            let mid = on_circle(1.02 * rim_fracs[i], rim - 0.35 * drop, angle);
            let end = on_circle(end_frac, lower_top - 0.015, angle);
            let (sin, cos) = angle.sin_cos();
            let tangent = [-sin, 0.0, cos];
            for (a, b) in [(start, mid), (mid, end)] {
                m.try_add_solid(
                    budget,
                    Solid::beam(a, b, tangent, stream_half),
                    swatch::WATER,
                    Look::Flat,
                );
            }
        }
    }

    // Mark every water face as plain: the modern look's water reflects the sky, which turns a
    // fountain this small grey.
    m.ground(GroundKind::Plain, |c| c == swatch::WATER.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::corners_in;

    const SMALL: [f32; 3] = [1.2, 0.87, 1.2];
    const LARGE: [f32; 3] = [1.66, 1.2, 1.66];

    fn model_at(size: [f32; 3], budget: u32) -> Model {
        let bounds = Box3::try_new([0.0; 3], size).expect("a box");
        let mut m = Model::new();
        fountain(bounds, &mut Budget(budget), &mut m);
        m
    }

    #[test]
    fn no_flickering_faces() {
        for size in [SMALL, LARGE] {
            let mesh = model_at(size, 2000).finish(size);
            assert_eq!(
                coplanar_colour_overlaps(&mesh, 1e-4),
                Vec::<String>::new(),
                "{size:?}"
            );
        }
    }

    #[test]
    fn every_piece_is_drawn_at_2000() {
        for size in [SMALL, LARGE] {
            assert_eq!(
                model_at(size, 2000).tris(),
                model_at(size, 10000).tris(),
                "{size:?}: every piece fits in 2000 triangles"
            );
            assert!(
                model_at(size, 2000).tris() <= 2000,
                "{size:?}: over the 2000 triangle budget"
            );
        }
    }

    #[test]
    fn the_first_pieces_fill_the_box_at_the_floor_budget() {
        for size in [SMALL, LARGE] {
            let bounds = model_at(size, 120).bounds().expect("a model");
            for axis in 0..3 {
                assert!(
                    (bounds.min()[axis] - 0.0).abs() < 1e-3,
                    "{size:?} axis {axis} low face: {:?}",
                    bounds.min()
                );
                assert!(
                    (bounds.max()[axis] - size[axis]).abs() < 1e-3,
                    "{size:?} axis {axis} high face: {:?}",
                    bounds.max()
                );
            }
        }
    }

    #[test]
    fn bowls_shrink_upward_and_the_tall_box_has_three() {
        // The level tops of the water-coloured discs (pool, then each bowl), lowest first:
        // each sits lower-bounded by the next, and their reaches shrink as they climb.
        for (size, bowls) in [(SMALL, 3usize), (LARGE, 4usize)] {
            let mesh = model_at(size, 2000).finish(size);
            let (lo, hi) = crate::solid::bounds(
                mesh.triangles
                    .iter()
                    .flat_map(|(corners, _)| corners.iter().copied()),
            );
            let half = [f32::midpoint(lo[0], hi[0]), f32::midpoint(lo[2], hi[2])];
            let half_size = [size[0] / 2.0, size[2] / 2.0];
            let mut levels: Vec<(f32, f32)> = Vec::new();
            for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                let up = crate::solid::facet(*corners)[1] > 0.0;
                let level = up
                    && colours.iter().all(|c| *c == swatch::WATER.0)
                    && corners.iter().all(|p| (p[1] - corners[0][1]).abs() < 1e-4);
                if level {
                    let y = corners[0][1];
                    let reach = corners
                        .iter()
                        .map(|p| {
                            let dx = (p[0] - half[0]) / half_size[0];
                            let dz = (p[2] - half[1]) / half_size[1];
                            (dx * dx + dz * dz).sqrt()
                        })
                        .fold(0.0f32, f32::max);
                    if let Some(entry) = levels.iter_mut().find(|(ly, _)| (*ly - y).abs() < 1e-4) {
                        entry.1 = entry.1.max(reach);
                    } else {
                        levels.push((y, reach));
                    }
                }
            }
            levels.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert_eq!(levels.len(), bowls, "{size:?}: water levels {levels:?}");
            assert!(
                levels
                    .iter()
                    .zip(levels.iter().skip(1))
                    .all(|(a, b)| a.1 > b.1),
                "{size:?}: each water disc is narrower than the one below: {levels:?}"
            );
            let gold = corners_in(&mesh, swatch::GOLD);
            assert!(!gold.is_empty(), "{size:?}: the gold bud");
            let top_water = levels.last().map_or(0.0, |(y, _)| *y);
            assert!(
                gold.iter().all(|p| p[1] > top_water),
                "{size:?}: the bud stands above the top bowl's water"
            );
        }
    }
}
