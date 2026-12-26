//! The tandem transport: a boxy chamfered fuselage with a swept-up tail, a low forward and a tall
//! aft pylon each under a three-blade rotor, then glazing, sponsons, wheels and engines.
//!
//! Both rotors turn on the propeller word, and no tail rotor.

use super::parts::{self, Arm, BLADE, GLASS, OVAL, Rotor, SECTION, glazed, hull, lofted, scale};
use crate::prelude::*;
use crate::solid::{SideShading, rod};

/// The airframe's colour.
const BODY: Colour = swatch::DESERT;
/// The box the metre lengths below are drawn for.
const DRAWN: [f32; 3] = [2.94, 1.92, 4.0];
/// Half of the square root of three.
const SIN_60: f32 = 0.866_025_4;
/// The aft rotor's blades, the first pointing forward at the other rotor.
const AFT: [Arm; 3] = [
    ([0.0, 1.0], [1.0, 0.0]),
    ([SIN_60, -0.5], [-0.5, -SIN_60]),
    ([-SIN_60, -0.5], [-0.5, SIN_60]),
];
/// The forward rotor's blades, the first pointing aft at the other rotor.
const FORWARD: [Arm; 3] = [
    ([0.0, -1.0], [-1.0, 0.0]),
    ([SIN_60, 0.5], [0.5, -SIN_60]),
    ([-SIN_60, 0.5], [0.5, SIN_60]),
];

/// The fuselage stations, `[z, bottom, top, half width]` in box shares.
const FUSELAGE: [[f32; 4]; 8] = [
    [0.030, 0.440, 0.540, 0.050],
    [0.130, 0.340, 0.585, 0.125],
    [0.250, 0.180, 0.585, 0.165],
    [0.500, 0.160, 0.585, 0.170],
    [0.750, 0.160, 0.585, 0.170],
    // Where the windscreen starts, in line with its neighbours.
    [0.848, 0.171, 0.556, 0.1555],
    [0.885, 0.175, 0.545, 0.150],
    [0.968, 0.240, 0.400, 0.070],
];

/// Builds the tandem into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let k = scale(b, DRAWN);
    let mut fuselage = hull(b, &SECTION, 0.5, &FUSELAGE);
    // The canopy is paint, above the section's shoulder on the nose.
    let colours = glazed(&fuselage, SECTION.len(), 5..7, 2..7, BODY);
    // Smooth glass shows a streak; the body keeps its facets.
    for (face, &colour) in fuselage.faces.iter_mut().zip(&colours) {
        face.smooth &= colour == GLASS.0;
    }
    let mut airframe = Model::new();
    airframe.add_painted(fuselage, colours, Look::Smooth);
    let painted = m.try_add(budget, airframe);
    if painted {
        parts::nose_glass(b, budget, m, &SECTION, FUSELAGE[7], 0.55);
    }
    pylon(
        b,
        budget,
        m,
        &[
            [0.52, 0.070, 0.345, 0.095],
            [0.72, 0.100, 0.305, 0.075],
            [0.885, 0.150, 0.260, 0.045],
        ],
    );
    pylon(
        b,
        budget,
        m,
        &[
            [0.52, 0.650, 0.872, 0.105],
            [0.66, 0.705, 0.858, 0.082],
            [0.765, 0.750, 0.840, 0.048],
        ],
    );

    // Within the width, and within twice a hub's 0.2 of the length from its end of the box.
    let radius = 0.95 * (0.55 * b.width()).min(0.38 * b.length());
    for (z, y, arms, from) in [
        (0.20f32, 0.930f32, &AFT, 0.86f32),
        (0.80, 0.820, &FORWARD, 0.74),
    ] {
        let rotor = Rotor {
            hub: [0.5, y, z],
            radius,
            coning: 0.015,
            arms,
            chord: 0.15 * k,
            thickness: 0.028 * k,
            sweep: 0.0,
            hub_radius: 0.13 * k,
            tip: None,
        };
        parts::main_rotor(b, budget, m, rotor);
        parts::mast(b, budget, m, rotor, from, 0.055 * k);
    }

    wheels(b, budget, m, k);
    sponsons(b, budget, m);
    engines(b, budget, m, k);
    if painted {
        portholes(b, budget, m, k);
    }
    m.ground(GroundKind::Plain, |c| c == GLASS.0)
        .sheen(Sheen::Glass, |c| c == GLASS.0);
}

/// Adds the four wheels, all or none.
fn wheels(b: Box3, budget: &mut Budget, m: &mut Model, k: f32) {
    let mut wheels = Model::new();
    let mut unpaid = Budget(u32::MAX);
    for z in [0.26f32, 0.73] {
        for x in [0.270f32, 0.730] {
            // The strut ends inside the fuselage, so it holds with the sponsons or without.
            let top = [0.5 + (x - 0.5) * 0.55, 0.22, z];
            parts::gear(b, &mut unpaid, &mut wheels, [x, z], 0.14 * k, top);
        }
    }
    m.try_add(budget, wheels);
}

/// Adds the two side sponsons, both or neither.
fn sponsons(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut pair = Model::new();
    for x in [0.305f32, 0.695] {
        let sponson = hull(
            b,
            &OVAL,
            x,
            &[
                [0.22, 0.190, 0.270, 0.025],
                [0.28, 0.140, 0.320, 0.058],
                [0.68, 0.140, 0.320, 0.058],
                [0.75, 0.190, 0.270, 0.025],
            ],
        );
        pair.add(sponson, BODY.darker(0.2), Look::Flat);
    }
    m.try_add(budget, pair);
}

/// Adds the two engine pods and their exhausts beside the aft pylon.
fn engines(b: Box3, budget: &mut Budget, m: &mut Model, k: f32) {
    let mut pods = Model::new();
    for x in [0.385f32, 0.615] {
        let pod = hull(
            b,
            &OVAL,
            x,
            &[
                [0.045, 0.610, 0.700, 0.026],
                [0.085, 0.575, 0.735, 0.048],
                [0.245, 0.575, 0.735, 0.048],
                [0.300, 0.610, 0.700, 0.024],
            ],
        );
        pods.add(pod, BODY.darker(0.3), Look::Flat);
        let pipe = rod(
            b.point_at([x, 0.655, 0.012]),
            b.point_at([x, 0.655, 0.060]),
            0.055 * k,
            6,
        );
        pods.add(pipe, BLADE, Look::Flat);
    }
    m.try_add(budget, pods);
}

/// Adds a six-sided pylon through `levels` of `[y, aft z, fore z, half width]`.
fn pylon(b: Box3, budget: &mut Budget, m: &mut Model, levels: &[[f32; 4]]) {
    let rings: Vec<_> = levels
        .iter()
        .map(|&[y, aft, fore, half]| {
            let nose = (fore - aft) * 0.25;
            [
                [0.5, aft],
                [0.5 + half, aft + nose],
                [0.5 + half, fore - nose],
                [0.5, fore],
                [0.5 - half, fore - nose],
                [0.5 - half, aft + nose],
            ]
            .iter()
            .map(|&[x, z]| b.point_at([x, y, z]))
            .collect::<Vec<_>>()
        })
        .collect();
    m.try_add_solid(
        budget,
        lofted(&rings, SideShading::Faceted),
        BODY,
        Look::Flat,
    );
}

/// Paints three six-sided windows along each side of the cabin.
fn portholes(b: Box3, budget: &mut Budget, m: &mut Model, k: f32) {
    for side in [-1.0f32, 1.0] {
        for z in [0.37f32, 0.52, 0.67] {
            let outline: Vec<[f32; 2]> = (0..6)
                .map(|i| {
                    let (sin, cos) = (std::f32::consts::TAU * i as f32 / 6.0).sin_cos();
                    [
                        0.355 + sin * 0.085 * k / b.height(),
                        z + cos * 0.11 * k / b.length(),
                    ]
                })
                .collect();
            parts::window(b, budget, m, &FUSELAGE, side, &outline);
        }
    }
}
