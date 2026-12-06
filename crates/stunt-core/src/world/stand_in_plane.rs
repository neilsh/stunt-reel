//! Clean-room low-poly plane stand-ins (issue #1850): one propeller plane and one jet, authored
//! here in a unit box and stretched to a plane prop's measured box. No game geometry.

use super::stand_in::{
    FLAGS_TWO_SIDED, PropStandIn, StandInBox, face_normal, push_box_shape, push_quad,
};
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

/// Appends the `kind` plane model, stretched to `p`'s box, to `ir` in `colour`.
pub(super) fn push_plane(ir: &mut SodModelIr, p: &PropStandIn, kind: PlaneKind, colour: u8) {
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
            colour,
        };
        push_box_shape(ir, &b, 0);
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
                push_slab(ir, plate.map(place), up, colour);
            }
            push_slab(
                ir,
                fin.map(place),
                [0.02 * (p.max[0] - p.min[0]), 0.0, 0.0],
                colour,
            );
            let ([x0, y0, _], [x1, y1, z1]) = JET_FUSELAGE;
            let apex = place(JET_NOSE);
            let [a, b, c, d] = [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]].map(place);
            for (from, to) in [(a, b), (b, c), (c, d), (d, a)] {
                let tri = [from, to, apex, apex];
                push_quad(ir, tri, face_normal(tri), colour, FLAGS_TWO_SIDED, 0);
            }
        }
    }
}

/// Appends `corners` as a closed slab swept by `offset`, so it fills from every side as a box
/// does; a lone quad drew only its outline from below.
fn push_slab(ir: &mut SodModelIr, corners: [[f32; 3]; 4], offset: [f32; 3], colour: u8) {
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
        push_quad(ir, quad, face_normal(quad), colour, FLAGS_TWO_SIDED, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
