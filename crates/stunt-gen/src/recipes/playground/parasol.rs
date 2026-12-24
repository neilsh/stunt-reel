//! A leaning beach parasol for prop `0x3F36`: a star plinth with a peaked roof, a tilted
//! eight-gore canopy on a wooden pole, with valances, ribs, a finial and four capped posts.
//!
//! Everything is built in design metres (the prop's own 3.42 x 3.90 x 3.42 box, `x`/`z`
//! centred, `y` above the floor) and mapped onto the row's box, so the design sizes below are
//! exact on the prop box and proportional on any other.

use crate::prelude::*;
use crate::solid::{Caps, SideShading};

fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    [ax + bx, ay + by, az + bz]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    [ax - bx, ay - by, az - bz]
}

fn scaled(a: [f32; 3], s: f32) -> [f32; 3] {
    let [ax, ay, az] = a;
    [ax * s, ay * s, az * s]
}

fn midway(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    scaled(add(a, b), 0.5)
}

/// Builds the parasol into `m`, spending from `budget` in piece order, so the plinth, its roof
/// and the topmost gore alone already fill the box on every axis at the floor budget.
pub(super) fn parasol(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let [min_x, min_y, min_z] = bounds.min();
    let w = |p: [f32; 3]| {
        let [x, y, z] = p;
        [
            min_x + (x + 1.71) / 3.42 * width,
            min_y + y / 3.90 * height,
            min_z + (z + 1.71) / 3.42 * depth,
        ]
    };

    // The star plinth: long points at the four side midpoints, shorter points toward the
    // corners, valleys between, extruded 0.45 m. It fills the box in `x` and `z`.
    let star: Vec<[f32; 2]> = (0..16u32)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 16.0;
            let radius = if !k.is_multiple_of(2) {
                1.04
            } else if k.is_multiple_of(4) {
                1.71
            } else {
                1.50
            };
            let (sin, cos) = angle.sin_cos();
            let [x, _, z] = w([radius * cos, 0.0, radius * sin]);
            [x, z]
        })
        .collect();
    if let Ok(profile) = Profile::poly(&star)
        && let Ok(plinth) = Solid::extrude(
            &profile,
            Axis::Y,
            min_y..min_y + 0.45 / 3.90 * height,
            Caps::Both,
        )
    {
        m.try_add_solid(budget, plinth, swatch::CONCRETE, Look::Flat);
    }

    // A low sixteen-sided peaked roof on the plinth, rising to 0.85 m in the middle.
    let roof_ring: Vec<[f32; 3]> = (0..16u32)
        .map(|k| {
            let angle = std::f32::consts::TAU * (k as f32 + 0.5) / 16.0;
            let (sin, cos) = angle.sin_cos();
            w([cos, 0.45, sin])
        })
        .collect();
    let roof_apex: Vec<[f32; 3]> = std::iter::repeat_with(|| w([0.0, 0.85, 0.0]))
        .take(16)
        .collect();
    if let Ok(roof) = Solid::loft(&[roof_ring, roof_apex], Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, roof, swatch::DARK_BLUE, Look::Flat);
    }

    // The canopy: a shallow eight-gore cone, rim radius 1.65 m, apex 0.40 m above the rim
    // plane, tilted 33 degrees toward `+z` so the high side of the rim is at `-z`. The rim
    // centre sits at `y` 2.95, putting the highest rim point just under the box top.
    let (sin_tilt, cos_tilt) = 33.0f32.to_radians().sin_cos();
    let axis = [0.0, cos_tilt, sin_tilt];
    let side = [1.0, 0.0, 0.0];
    let across = [0.0, sin_tilt, -cos_tilt];
    let rim_centre = [0.0, 2.95, 0.0];
    let apex = add(rim_centre, scaled(axis, 0.40));
    let rim: Vec<[f32; 3]> = (0..8u32)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 8.0;
            let (sin, cos) = angle.sin_cos();
            add(
                rim_centre,
                add(scaled(side, 1.65 * cos), scaled(across, 1.65 * sin)),
            )
        })
        .collect();
    // A gore of the shells: the triangle in design points, dropped `along` metres under the
    // canopy plane (opposite the tilted axis) and mapped onto the box.
    let gore_ring = |triangle: &[[f32; 3]; 3], along: f32| -> Vec<[f32; 3]> {
        triangle
            .iter()
            .map(|&p| w(sub(p, scaled(axis, along))))
            .collect()
    };
    let gore_colour = |i: usize| {
        if i.is_multiple_of(2) {
            swatch::RED
        } else {
            swatch::WHITE
        }
    };
    // Gore 2 holds the highest rim point, so it goes first for the floor budget.
    let gore_order = [2usize, 3, 4, 5, 6, 7, 0, 1];
    for &i in &gore_order {
        let next = (i + 1) % 8;
        let Some(&rim_i) = rim.get(i) else { continue };
        let Some(&rim_next) = rim.get(next) else {
            continue;
        };
        let triangle = [apex, rim_i, rim_next];
        if let Ok(top) = Solid::loft(
            &[gore_ring(&triangle, 0.0), gore_ring(&triangle, 0.02)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            m.try_add_solid(budget, top, gore_colour(i), Look::Flat);
        }
        if let Ok(under) = Solid::loft(
            &[gore_ring(&triangle, 0.021), gore_ring(&triangle, 0.026)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            m.try_add_solid(budget, under, gore_colour(i).darker(0.18), Look::Flat);
        }
    }

    // The pole: an octagonal tapered shaft from inside the roof's peak to the canopy apex.
    let pole_foot = [0.0, 0.72, 0.0];
    let pole_dir_raw = sub(apex, pole_foot);
    let [pdx, pdy, pdz] = pole_dir_raw;
    let pole_len = (pdx * pdx + pdy * pdy + pdz * pdz).sqrt().max(1e-6);
    let pole_dir = [pdx / pole_len, pdy / pole_len, pdz / pole_len];
    let pole_top = sub(apex, scaled(pole_dir, 0.03));
    let [_, pole_dy, pole_dz] = pole_dir;
    let pole_across = [0.0, pole_dz, -pole_dy];
    let pole_ring = |centre: [f32; 3], radius: f32| -> Vec<[f32; 3]> {
        (0..8u32)
            .map(|k| {
                let angle = std::f32::consts::TAU * k as f32 / 8.0 + std::f32::consts::FRAC_PI_8;
                let (sin, cos) = angle.sin_cos();
                w(add(
                    centre,
                    add(
                        scaled(side, radius * cos),
                        scaled(pole_across, radius * sin),
                    ),
                ))
            })
            .collect()
    };
    if let Ok(pole) = Solid::loft(
        &[pole_ring(pole_foot, 0.055), pole_ring(pole_top, 0.034)],
        Caps::Both,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, pole, swatch::WOOD, Look::Gouraud);
    }

    // A hanging triangular valance under each gore's outer edge, centred in the canopy's
    // thickness so its top edge is buried in the rim, in the gore's colour.
    for &i in &gore_order {
        let next = (i + 1) % 8;
        let (Some(&rim_i), Some(&rim_next)) = (rim.get(i), rim.get(next)) else {
            continue;
        };
        let dropped = add(midway(rim_i, rim_next), [0.0, -0.18, 0.0]);
        let triangle = [
            sub(rim_i, scaled(axis, 0.013)),
            sub(rim_next, scaled(axis, 0.013)),
            sub(dropped, scaled(axis, 0.013)),
        ];
        if let Ok(valance) = Solid::loft(
            &[gore_ring(&triangle, -0.007), gore_ring(&triangle, 0.007)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            m.try_add_solid(budget, valance, gore_colour(i), Look::Flat);
        }
    }

    // Ribs under the canopy, from a hub on the pole to each rim corner, ending inside the
    // canopy shells at the corner.
    let hub = sub(apex, scaled(pole_dir, 0.30));
    for &rim_point in &rim {
        m.try_add_solid(
            budget,
            Solid::beam(
                w(hub),
                w(sub(rim_point, scaled(axis, 0.016))),
                [1.0, 0.0, 0.0],
                0.011,
            ),
            swatch::DARK_WOOD,
            Look::Flat,
        );
    }

    // The finial: a pointed spike along the canopy's tilted axis above the apex, its
    // base buried in the canopy shells at the apex.
    let finial_base: Vec<[f32; 3]> = (0..8u32)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 8.0 + std::f32::consts::FRAC_PI_8;
            let (sin, cos) = angle.sin_cos();
            w(add(
                sub(apex, scaled(axis, 0.015)),
                add(scaled(side, 0.08 * cos), scaled(across, 0.08 * sin)),
            ))
        })
        .collect();
    let finial_tip: Vec<[f32; 3]> = std::iter::repeat_with(|| w(add(apex, scaled(axis, 0.46))))
        .take(8)
        .collect();
    if let Ok(finial) = Solid::loft(&[finial_base, finial_tip], Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, finial, swatch::GOLD, Look::Flat);
    }

    // A short wooden post with a dark red pointed cap near each long star point.
    for [x, z] in [[1.45f32, 0.0f32], [0.0, 1.45], [-1.45, 0.0], [0.0, -1.45]] {
        let ring = |y: f32, half: f32| {
            vec![
                w([x - half, y, z - half]),
                w([x + half, y, z - half]),
                w([x + half, y, z + half]),
                w([x - half, y, z + half]),
            ]
        };
        let mut bollard = Model::new();
        if let Ok(shaft) = Solid::loft(
            &[ring(0.44, 0.06), ring(0.90, 0.045)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            bollard.add(shaft, swatch::WOOD, Look::Flat);
        }
        if let Ok(cap) = Solid::loft(
            &[ring(0.89, 0.09), ring(1.05, 0.005)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            bollard.add(cap, swatch::DARK_RED, Look::Flat);
        }
        m.try_add(budget, bollard);
    }

    // Paint all over, so no level face draws as water or lawn in the modern look.
    m.ground(GroundKind::Plain, |_| true);
}
