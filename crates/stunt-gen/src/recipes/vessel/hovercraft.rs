//! A landing hovercraft after the US Navy's LCAC, without its markings.

use std::f32::consts::{FRAC_PI_2, TAU};

use super::Params;
use super::common::{
    at, box_piece, rods_piece, round_piece, share_box, single, taper_piece, trim_colour,
};
use crate::parts::body;
use crate::prelude::*;
use crate::solid::{SideShading, facing};

/// A plan rectangle `[x0, x1, z0, z1]` in shares at height `y`, pulled in by `pull` `(x, z)`,
/// its corners rounded, the bow's more than the stern's.
fn plan_ring(b: Box3, [x0, x1, z0, z1]: [f32; 4], y: f32, pull: [f32; 2]) -> Vec<[f32; 3]> {
    const BOW: [f32; 2] = [0.24, 0.12];
    const STERN: [f32; 2] = [0.11, 0.05];
    let [px, pz] = pull;
    let (x0, x1, z0, z1) = (x0 + px, x1 - px, z0 + pz, z1 - pz);
    let corners = [
        ([x1, z0], STERN, [-1.0, 1.0], 3.0),
        ([x1, z1], BOW, [-1.0, -1.0], 0.0),
        ([x0, z1], BOW, [1.0, -1.0], 1.0),
        ([x0, z0], STERN, [1.0, 1.0], 2.0),
    ];
    let mut ring = Vec::with_capacity(16);
    for ([x, z], [rx, rz], [sx, sz], quarter) in corners {
        let centre = [x + sx * rx, z + sz * rz];
        for step in 0u8..4 {
            let (sin, cos) = ((quarter + f32::from(step) / 3.0) * FRAC_PI_2).sin_cos();
            ring.push(at(b, centre[0] + rx * cos, y, centre[1] + rz * sin));
        }
    }
    ring
}

/// The fat skirt, or a plain tapered slab when the budget cannot pay for its curves.
fn skirt(b: Box3, budget: &mut Budget, built: &mut Model) {
    let all = [0.0, 1.0, 0.0, 1.0];
    let rings = [
        (0.0, [0.07, 0.035]),
        (0.07, [0.012, 0.006]),
        (0.18, [0.0, 0.0]),
        (0.28, [0.025, 0.012]),
        (0.32, [0.07, 0.035]),
    ]
    .map(|(y, pull)| plan_ring(b, all, y, pull));
    if !built.try_add(budget, round_piece(&rings, Caps::Both, swatch::BLACK)) {
        built.try_add(
            budget,
            taper_piece(b, 0.0, 1.0, 0.0, 0.32, 0.0, 1.0, [0.06; 4], swatch::BLACK),
        );
    }
}

/// A ring of `sides` corners facing along `z`, centred on share `(x, y, z)`, `radius` metres.
fn duct_ring(b: Box3, centre: [f32; 3], radius: f32, sides: u8) -> Vec<[f32; 3]> {
    let [cx, cy, cz] = at(b, centre[0], centre[1], centre[2]);
    (0..sides)
        .map(|k| {
            let (s, c) = (TAU * f32::from(k) / f32::from(sides)).sin_cos();
            [cx + radius * c, cy + radius * s, cz]
        })
        .collect()
}

/// The flat ring between `outer` and `inner`, seen from both ends.
fn rim(outer: &[[f32; 3]], inner: &[[f32; 3]], colour: Colour) -> Model {
    let mut model = Model::new();
    let next = |ring: &[[f32; 3]], k: usize| ring.get((k + 1) % ring.len()).copied();
    for (k, (&a, &d)) in outer.iter().zip(inner).enumerate() {
        let (Some(b), Some(c)) = (next(outer, k), next(inner, k)) else {
            continue;
        };
        let mut quad = facing(&[a, b, c, d], [0.0, 0.0, -1.0]);
        quad.append(facing(&[a, b, c, d], [0.0, 0.0, 1.0]));
        model.push(single(quad, colour));
    }
    model
}

/// One ducted propeller at share `x` on the stern, with its red band.
fn duct(b: Box3, x: f32, radius: f32, budget: &mut Budget, built: &mut Model) {
    const SIDES: u8 = 16;
    let y = 0.685;
    let shell = swatch::NAVY_GREY.lighter(0.16);
    let ring = |z: f32, r: f32| duct_ring(b, [x, y, z], r, SIDES);
    let mut barrel = Model::new();
    // The band stands a little proud of the shell, so their edges never fight for depth.
    for (z0, z1, r, colour) in [
        (0.045, 0.11, radius, shell),
        (0.11, 0.135, 1.03 * radius, swatch::RED),
        (0.135, 0.17, radius, shell),
    ] {
        barrel.push(round_piece(
            &[ring(z0, r), ring(z1, r)],
            Caps::Neither,
            colour,
        ));
    }
    for z in [0.045, 0.17] {
        barrel.push(rim(
            &ring(z, radius),
            &ring(z, 0.86 * radius),
            shell.lighter(0.25),
        ));
    }
    built.try_add(budget, barrel);
    let blade = swatch::WHITE.darker(0.08);
    let mut rotor = Model::new();
    let [cx, cy, cz] = at(b, x, y, 0.105);
    for k in 0u8..5 {
        let angle = FRAC_PI_2 + TAU * f32::from(k) / 5.0;
        let tip = |turn: f32, reach: f32| {
            let (s, c) = (angle + turn).sin_cos();
            [cx + reach * radius * c, cy + reach * radius * s, cz]
        };
        let quad = [
            tip(-0.5, 0.18),
            tip(-0.2, 0.84),
            tip(0.16, 0.84),
            tip(0.5, 0.18),
        ];
        let mut face = facing(&quad, [0.0, 0.0, -1.0]);
        face.append(facing(&quad, [0.0, 0.0, 1.0]));
        rotor.push(single(face, blade));
    }
    rotor.push(round_piece(
        &[
            duct_ring(b, [x, y, 0.08], 0.10 * radius, 8),
            duct_ring(b, [x, y, 0.13], 0.22 * radius, 8),
        ],
        Caps::Both,
        swatch::BLACK,
    ));
    built.try_add(budget, rotor);
}

/// A bow thruster: a stub on the house roof bending into a round mouth that faces the bow.
fn thruster(b: Box3, x: f32, z: f32, colour: Colour) -> Model {
    const SIDES: u8 = 12;
    let radius = 0.062 * b.width();
    let bend = 1.15 * radius;
    let foot = at(b, x, 0.60, z);
    let [fx, fy, fz] = at(b, x, 0.665, z);
    let level = |c: [f32; 3], tilt: f32, r: f32| -> Vec<[f32; 3]> {
        let (ts, tc) = tilt.sin_cos();
        (0..SIDES)
            .map(|k| {
                let (s, o) = (TAU * f32::from(k) / f32::from(SIDES)).sin_cos();
                [c[0] + r * o, c[1] - r * s * ts, c[2] + r * s * tc]
            })
            .collect()
    };
    let mut rings = vec![level(foot, 0.0, radius)];
    for step in 0u8..4 {
        let tilt = FRAC_PI_2 * f32::from(step) / 3.0;
        let (s, c) = tilt.sin_cos();
        let centre = [fx, fy + bend * s, fz + bend * (1.0 - c)];
        rings.push(level(centre, tilt, radius));
    }
    let mut model = round_piece(&rings, Caps::Both, colour);
    let mouth = [fx, fy + bend, fz + bend + 0.02];
    let disc = level(mouth, FRAC_PI_2, 0.78 * radius);
    model.add(facing(&disc, [0.0, 0.0, 1.0]), swatch::BLACK, Look::Flat);
    model
}

/// An arched engine intake housing on a house roof, ribbed in two shades.
fn intake(b: Box3, x0: f32, x1: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    for k in 0u8..5 {
        let z = 0.34 + 0.052 * f32::from(k);
        let arch = |z: f32| -> Vec<[f32; 3]> {
            (0u8..6)
                .map(|i| {
                    let (s, c) = (std::f32::consts::PI * f32::from(i) / 5.0).sin_cos();
                    at(
                        b,
                        f32::midpoint(x0, x1) + 0.5 * (x1 - x0) * c,
                        0.615 + 0.12 * s,
                        z,
                    )
                })
                .collect()
        };
        let shade = if k % 2 == 0 {
            colour.lighter(0.22)
        } else {
            colour.darker(0.12)
        };
        model.push(round_piece(&[arch(z), arch(z + 0.052)], Caps::Both, shade));
    }
    model
}

/// A landing hovercraft: skirt, open cargo deck between two side houses, a control cab to
/// starboard, two ducted propellers with rudder vanes, and bow and stern ramps.
pub(super) fn hovercraft(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let deck = trim_colour(p, swatch::NAVY_GREY);
    let dark = swatch::NAVY_GREY;
    let pale = paint.lighter(0.18);
    skirt(b, budget, built);
    let hull = [0.04, 0.96, 0.018, 0.975];
    if let Ok(solid) = Solid::loft(
        &[
            plan_ring(b, hull, 0.32, [0.0, 0.0]),
            plan_ring(b, hull, 0.37, [0.012, 0.006]),
        ],
        Caps::Both,
        SideShading::Faceted,
    ) {
        built.try_add(budget, single(solid, paint.darker(0.1)));
    }
    // The floor stands clear of the hull's top so the two never fight for depth.
    // Each layer starts inside the one below, so no two faces fight for depth.
    let mut floor = box_piece(b, 0.27, 0.73, 0.365, 0.39, 0.06, 0.90, deck);
    floor.push(box_piece(
        b,
        0.492,
        0.508,
        0.38,
        0.41,
        0.08,
        0.88,
        swatch::YELLOW,
    ));
    floor.push(box_piece(
        b,
        0.29,
        0.71,
        0.38,
        0.408,
        0.66,
        0.668,
        swatch::YELLOW,
    ));
    built.try_add(budget, floor);
    for (x0, x1, outer) in [(0.045, 0.27, 0.045), (0.73, 0.955, 0.955)] {
        built.try_add(
            budget,
            taper_piece(
                b,
                x0,
                x1,
                0.37,
                0.615,
                0.22,
                0.80,
                [0.04, 0.04, 0.02, 0.02],
                paint,
            ),
        );
        // Louvred air inlets and a hatch row on the outboard face.
        let mut panels = Model::new();
        for z in [0.30, 0.37, 0.44] {
            panels.push(box_piece(
                b,
                outer - 0.006,
                outer + 0.006,
                0.42,
                0.57,
                z,
                z + 0.05,
                dark,
            ));
        }
        for z in [0.55, 0.62, 0.69] {
            panels.push(box_piece(
                b,
                outer - 0.004,
                outer + 0.004,
                0.45,
                0.55,
                z,
                z + 0.035,
                paint.darker(0.3),
            ));
        }
        built.try_add(budget, panels);
    }
    let radius = 0.155 * b.width();
    for x in [0.20, 0.80] {
        duct(b, x, radius, budget, built);
        // The drive shaft from the house, and the rudder vanes astern of the duct.
        built.try_add(
            budget,
            rods_piece(
                &[(at(b, x, 0.67, 0.12), at(b, x, 0.58, 0.25))],
                0.025 * b.width(),
                pale,
            ),
        );
        let mut vanes = Model::new();
        for offset in [-0.065, 0.065] {
            vanes.push(box_piece(
                b,
                x + offset - 0.008,
                x + offset + 0.008,
                0.44,
                0.93,
                0.004,
                0.038,
                pale,
            ));
        }
        built.try_add(budget, vanes);
    }
    // The control cab stands at the starboard bow, a lookout cupola at the port bow.
    if let Some(cab) = share_box(b, 0.045, 0.285, 0.37, 0.71, 0.79, 0.93) {
        built.try_add(budget, body::cab(cab, 0.3, pale, swatch::GLASS));
    }
    built.try_add(
        budget,
        taper_piece(
            b,
            0.73,
            0.955,
            0.37,
            0.55,
            0.80,
            0.92,
            [0.04, 0.04, 0.0, 0.2],
            paint,
        ),
    );
    if let Some(cupola) = share_box(b, 0.78, 0.90, 0.55, 0.68, 0.81, 0.88) {
        built.try_add(budget, body::cab(cupola, 0.25, pale, swatch::GLASS));
    }
    for (x0, x1) in [(0.06, 0.25), (0.75, 0.94)] {
        built.try_add(budget, intake(b, x0, x1, paint));
        built.try_add(
            budget,
            thruster(
                b,
                f32::midpoint(x0, x1),
                0.70,
                swatch::NAVY_GREY.lighter(0.12),
            ),
        );
    }
    // Bow ramp with its ribs, and the raised stern gate.
    let mut ramps = taper_piece(b, 0.285, 0.73, 0.37, 0.52, 0.915, 0.945, [0.0; 4], pale);
    for k in 0u8..7 {
        let x = 0.31 + 0.065 * f32::from(k);
        ramps.push(box_piece(b, x, x + 0.012, 0.38, 0.51, 0.945, 0.948, dark));
    }
    ramps.push(taper_piece(
        b, 0.36, 0.64, 0.37, 0.58, 0.02, 0.045, [0.0; 4], paint,
    ));
    ramps.push(box_piece(
        b,
        0.492,
        0.508,
        0.38,
        0.57,
        0.045,
        0.047,
        swatch::YELLOW,
    ));
    built.try_add(budget, ramps);
    // Mast and radar bar over the cab, and a life raft canister on each house.
    let mut fittings = rods_piece(
        &[(at(b, 0.10, 0.70, 0.815), at(b, 0.10, 0.92, 0.815))],
        0.008 * b.width(),
        swatch::WHITE,
    );
    fittings.push(box_piece(
        b,
        0.04,
        0.16,
        0.90,
        0.925,
        0.81,
        0.82,
        swatch::WHITE,
    ));
    for x in [0.10, 0.90] {
        fittings.push(rods_piece(
            &[(at(b, x, 0.645, 0.61), at(b, x, 0.645, 0.665))],
            0.024 * b.width(),
            swatch::WHITE,
        ));
    }
    built.try_add(budget, fittings);
}
