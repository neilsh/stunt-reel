//! Clean-room low-poly plane stand-ins (issue #1850): one propeller plane and one jet, authored
//! here in a unit box and stretched to a plane prop's measured box. No game geometry.

use super::stand_in::{
    FLAGS_TWO_SIDED, PropStandIn, StandInBox, box_faces, face_normal, push_quad,
};
use crate::contracts::VERTEX_FLAG_PRESHADED;
use crate::contracts::shape::SodModelIr;

/// Which plane model a plane prop draws as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaneKind {
    /// Straight wing, propeller at the nose.
    Prop,
    /// Swept wing, pointed nose.
    Jet,
}

/// Unit-box boxes `(min, max)` of the propeller plane, nose toward `+z`.
const PROP_BOXES: [([f32; 3], [f32; 3]); 6] = [
    ([0.42, 0.20, 0.08], [0.58, 0.55, 0.90]), // fuselage
    ([0.40, 0.18, 0.80], [0.60, 0.58, 0.94]), // engine cowl
    ([0.00, 0.50, 0.55], [1.00, 0.56, 0.76]), // wing
    ([0.30, 0.42, 0.02], [0.70, 0.46, 0.16]), // tailplane
    ([0.49, 0.46, 0.00], [0.51, 0.95, 0.16]), // fin
    ([0.47, 0.30, 0.94], [0.53, 0.46, 0.97]), // spinner
];

/// Unit-box propeller blades: one cross of two thin plates at the nose.
const PROP_BLADES: [([f32; 3], [f32; 3]); 2] = [
    ([0.32, 0.36, 0.97], [0.68, 0.40, 0.98]),
    ([0.48, 0.00, 0.97], [0.52, 0.76, 0.98]),
];

/// Unit-box jet fuselage, whose front face is the nose cone's base.
const JET_FUSELAGE: ([f32; 3], [f32; 3]) = ([0.44, 0.20, 0.00], [0.56, 0.50, 0.82]);

/// Unit-box jet fuselage and canopy.
const JET_BOXES: [([f32; 3], [f32; 3]); 2] = [
    JET_FUSELAGE,
    ([0.47, 0.50, 0.55], [0.53, 0.58, 0.75]), // canopy
];

/// Unit-box jet flat surfaces, each four corners: swept wings, tailplanes, fin.
const JET_PLATES: [[[f32; 3]; 4]; 5] = [
    [
        [0.44, 0.32, 0.65],
        [0.00, 0.32, 0.22],
        [0.00, 0.32, 0.12],
        [0.44, 0.32, 0.25],
    ],
    [
        [0.56, 0.32, 0.65],
        [1.00, 0.32, 0.22],
        [1.00, 0.32, 0.12],
        [0.56, 0.32, 0.25],
    ],
    [
        [0.44, 0.38, 0.18],
        [0.24, 0.38, 0.02],
        [0.24, 0.38, 0.00],
        [0.44, 0.38, 0.02],
    ],
    [
        [0.56, 0.38, 0.18],
        [0.76, 0.38, 0.02],
        [0.76, 0.38, 0.00],
        [0.56, 0.38, 0.02],
    ],
    [
        [0.50, 0.50, 0.24],
        [0.50, 1.00, 0.04],
        [0.50, 1.00, 0.00],
        [0.50, 0.50, 0.02],
    ],
];

/// Apex of the jet's nose cone in the unit box; its base is the fuselage's front face.
const JET_NOSE: [f32; 3] = [0.50, 0.33, 1.00];

/// Appends the `kind` plane model, stretched to `p`'s box, to `ir`, pre-shaded on the grey ramp.
pub(super) fn push_plane(ir: &mut SodModelIr, p: &PropStandIn, kind: PlaneKind) {
    let place = |u: [f32; 3]| -> [f32; 3] {
        [
            p.min[0] + u[0] * (p.max[0] - p.min[0]),
            p.min[1] + u[1] * (p.max[1] - p.min[1]),
            p.min[2] + u[2] * (p.max[2] - p.min[2]),
        ]
    };
    let mut boxed = |lo: [f32; 3], hi: [f32; 3]| {
        let b = StandInBox {
            min: place(lo),
            max: place(hi),
            open: None,
            wall: 0.0,
            colour: GREY_RAMP,
        };
        for face in box_faces(&b) {
            push_lit(ir, face);
        }
    };
    match kind {
        PlaneKind::Prop => {
            for (lo, hi) in PROP_BOXES.into_iter().chain(PROP_BLADES) {
                boxed(lo, hi);
            }
        }
        PlaneKind::Jet => {
            for (lo, hi) in JET_BOXES {
                boxed(lo, hi);
            }
            let [wings @ .., fin] = JET_PLATES;
            let up = [0.0, 0.02 * (p.max[1] - p.min[1]), 0.0];
            for plate in wings {
                push_slab(ir, plate.map(place), up);
            }
            push_slab(ir, fin.map(place), [0.02 * (p.max[0] - p.min[0]), 0.0, 0.0]);
            let ([x0, y0, _], [x1, y1, z1]) = JET_FUSELAGE;
            let apex = place(JET_NOSE);
            let [a, b, c, d] = [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]].map(place);
            for (from, to) in [(a, b), (b, c), (c, d), (d, a)] {
                let tri = [from, to, apex, apex];
                push_lit(ir, tri);
            }
        }
    }
}

/// Fixed light direction the plane models are pre-shaded by: high, ahead and to the right.
const LIGHT: [f32; 3] = [0.37, 0.84, 0.40];

/// First index of the 32-level grey ramp the plane models are shaded on (`[I3]`).
const GREY_RAMP: u8 = 32;

/// The grey-ramp index of a face with unit `normal`: level 12 edge-on to [`LIGHT`] up to level 31
/// facing it or directly away, either side counting as the front of a two-sided face.
#[must_use]
fn grey_shade(normal: [f32; 3]) -> u8 {
    let lit = (normal[0] * LIGHT[0] + normal[1] * LIGHT[1] + normal[2] * LIGHT[2]).abs();
    let level = (12.0 + 19.0 * lit.clamp(0.0, 1.0)).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "level is clamped to 12..=31"
    )]
    let level = level as u8;
    GREY_RAMP.saturating_add(level)
}

/// Appends `quad` pre-shaded on the grey ramp by its facing.
fn push_lit(ir: &mut SodModelIr, quad: [[f32; 3]; 4]) {
    let normal = face_normal(quad);
    push_quad(
        ir,
        quad,
        normal,
        grey_shade(normal),
        FLAGS_TWO_SIDED | VERTEX_FLAG_PRESHADED,
        0,
    );
}

/// Appends `corners` as a closed slab swept by `offset`, so it fills from every side as a box
/// does; a lone quad drew only its outline from below.
fn push_slab(ir: &mut SodModelIr, corners: [[f32; 3]; 4], offset: [f32; 3]) {
    let lift = |c: [f32; 3]| [c[0] + offset[0], c[1] + offset[1], c[2] + offset[2]];
    let [a, b, c, d] = corners;
    let top = corners.map(lift);
    let [ta, tb, tc, td] = top;
    for quad in [
        corners,
        [td, tc, tb, ta],
        [a, ta, tb, b],
        [b, tb, tc, c],
        [c, tc, td, d],
        [d, td, ta, a],
    ] {
        push_lit(ir, quad);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_face_toward_the_light_is_brighter_than_one_edge_on() {
        assert_eq!(grey_shade([0.84, -0.37, 0.0]), 44, "edge-on");
        assert_eq!(grey_shade(LIGHT), 63);
        assert_eq!(
            grey_shade(LIGHT.map(|v| -v)),
            63,
            "the back of a two-sided face"
        );
    }

    #[test]
    fn every_unit_corner_lies_in_the_unit_box() {
        let corners = PROP_BOXES
            .iter()
            .chain(&PROP_BLADES)
            .chain(&JET_BOXES)
            .flat_map(|(a, b)| [*a, *b])
            .chain(JET_PLATES.iter().flatten().copied())
            .chain([JET_NOSE]);
        for c in corners {
            assert!(c.iter().all(|v| (0.0..=1.0).contains(v)), "{c:?}");
        }
    }
}
