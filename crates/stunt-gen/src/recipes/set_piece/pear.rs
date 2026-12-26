//! The prickly pear: flat egg-shaped pads branching from one another, red fruit on the upper
//! rims and short spines. Drawn in metres, then brought to its box's proportions.

use super::lofted;
use crate::prelude::*;
use crate::solid::{Round, SideShading, cross, unit};

/// The paler pads.
const PAD: Colour = swatch::GREEN;
/// The fruit.
const FRUIT: Colour = swatch::RED;
/// The spines.
const SPINE: Colour = swatch::SAND;

/// A pad's outline, `[across, along]` shares of its half width and length, narrow at the joint.
const OUTLINE: [[f32; 2]; 8] = [
    [0.0, 0.0],
    [0.55, 0.14],
    [1.0, 0.56],
    [0.74, 0.90],
    [0.0, 1.0],
    [-0.74, 0.90],
    [-1.0, 0.56],
    [-0.55, 0.14],
];

/// One pad: its joint, its lean from upright toward `-x` in degrees, its turn about the upright
/// in degrees, its length, half width and half thickness.
#[derive(Clone, Copy)]
struct Pad {
    joint: [f32; 3],
    lean: f32,
    turn: f32,
    long: f32,
    wide: f32,
    thick: f32,
}

/// A [`Pad`] in brief.
const fn pad(joint: [f32; 3], lean: f32, turn: f32, long: f32, wide: f32, thick: f32) -> Pad {
    Pad {
        joint,
        lean,
        turn,
        long,
        wide,
        thick,
    }
}

/// The pads, the trunk first so a short budget keeps the lower ones.
const PADS: [Pad; 9] = [
    pad([0.000, 0.000, 0.000], 0.0, 8.0, 0.088, 0.036, 0.011),
    pad([-0.012, 0.070, 0.003], 30.0, -18.0, 0.080, 0.030, 0.009),
    pad([0.016, 0.068, -0.004], -26.0, 22.0, 0.078, 0.031, 0.009),
    pad([-0.046, 0.132, 0.006], 50.0, 20.0, 0.058, 0.022, 0.007),
    pad([-0.036, 0.130, -0.002], 3.0, 30.0, 0.070, 0.025, 0.008),
    pad([0.045, 0.128, -0.001], -6.0, -24.0, 0.068, 0.025, 0.008),
    pad([0.028, 0.052, 0.008], -66.0, -30.0, 0.058, 0.022, 0.007),
    pad([-0.014, 0.036, -0.009], 62.0, 34.0, 0.056, 0.021, 0.007),
    pad([0.050, 0.182, -0.002], -30.0, 14.0, 0.050, 0.018, 0.006),
];

impl Pad {
    /// The point `across` half widths, `along` lengths and `out` half thicknesses from the joint.
    fn point(self, across: f32, along: f32, out: f32) -> [f32; 3] {
        let (sin, cos) = self.lean.to_radians().sin_cos();
        let (u, v, w) = (across * self.wide, along * self.long, out * self.thick);
        let (x, y) = (u * cos - v * sin, u * sin + v * cos);
        let (s, c) = self.turn.to_radians().sin_cos();
        [
            self.joint[0] + x * c + w * s,
            self.joint[1] + y,
            self.joint[2] + w * c - x * s,
        ]
    }

    /// The pad's outline shrunk to `share` about its middle, `out` half thicknesses off it.
    fn ring(self, share: f32, out: f32) -> Vec<[f32; 3]> {
        OUTLINE
            .iter()
            .map(|&[across, along]| self.point(across * share, 0.5 + (along - 0.5) * share, out))
            .collect()
    }
}

/// Builds the pear into `m`, in budget order: pads, fruit, then spines.
pub(super) fn build(budget: &mut Budget, m: &mut Model) {
    let mut clump = Model::new();
    for (k, p) in PADS.into_iter().enumerate() {
        let solid = lofted(&[p.ring(0.72, -1.0), p.ring(1.0, 0.0), p.ring(0.72, 1.0)]);
        let colour = if k % 2 == 0 { PAD.darker(0.15) } else { PAD };
        clump.try_add_solid(budget, solid, colour, Look::Flat);
    }
    fruit(budget, &mut clump);
    spines(budget, &mut clump);
    // Drawn in metres: shrunk or grown to the box's proportions.
    let mut clump = clump.scale([1.0 / 1.106, 1.0 / 0.95, 1.0 / 1.174]);
    clump.seat();
    m.push(clump);
}

/// Adds the fruit along the upper pads' rims.
fn fruit(budget: &mut Budget, m: &mut Model) {
    for (pad, across, along) in [
        (8usize, 0.05f32, 1.04f32),
        (4, -0.35, 1.02),
        (5, 0.60, 0.97),
        (3, -0.20, 1.03),
    ] {
        let Some(p) = PADS.get(pad) else {
            continue;
        };
        let c = p.point(across, along, 0.0);
        let round = Round {
            axis: Axis::Y,
            centre: c,
            radii: [0.0072; 2],
            sides: 6,
            turn: 0.0,
        };
        let solid = Solid::revolve(
            round,
            &[[-0.008, 0.0], [0.001, 1.0], [0.011, 0.0]],
            Caps::Both,
            SideShading::Faceted,
        )
        .unwrap_or_default();
        m.try_add_solid(budget, solid, FRUIT, Look::Flat);
    }
}

/// A three-sided spine from `from` to `to`, its foot `r` round.
fn spine(from: [f32; 3], to: [f32; 3], r: f32) -> Solid {
    let [x, y, z] = from;
    let [tx, ty, tz] = to;
    let along = unit([tx - x, ty - y, tz - z]);
    let [_, _, az] = along;
    let helper = if az.abs() < 0.8 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let [ux, uy, uz] = unit(cross(along, helper));
    let [vx, vy, vz] = cross(along, [ux, uy, uz]);
    let foot: Vec<_> = (0..3)
        .map(|i| {
            let (sin, cos) = (std::f32::consts::TAU * i as f32 / 3.0).sin_cos();
            [
                x + r * (cos * ux + sin * vx),
                y + r * (cos * uy + sin * vy),
                z + r * (cos * uz + sin * vz),
            ]
        })
        .collect();
    lofted(&[foot, vec![to; 3]])
}

/// Adds short spines round the rims and on both faces of the pads.
fn spines(budget: &mut Budget, m: &mut Model) {
    let r = 0.0022;
    for p in PADS {
        for [across, along] in [[1.0f32, 0.56f32], [-1.0, 0.56], [0.74, 0.90]] {
            let from = p.point(across * 0.94, 0.5 + (along - 0.5) * 0.94, 0.0);
            let to = p.point(across * 1.34, 0.5 + (along - 0.5) * 1.24, 0.0);
            m.try_add_solid(budget, spine(from, to, r), SPINE, Look::Flat);
        }
        for (across, along, side) in [(-0.35f32, 0.68f32, 1.0f32), (0.38, 0.42, -1.0)] {
            let from = p.point(across, along, side * 0.6);
            let to = p.point(across * 1.2, along + 0.06, side * 2.0);
            m.try_add_solid(budget, spine(from, to, r), SPINE, Look::Flat);
        }
    }
}
