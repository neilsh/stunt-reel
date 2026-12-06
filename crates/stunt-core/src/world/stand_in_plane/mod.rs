//! Clean-room low-poly plane stand-ins (issue #1850): one propeller plane and one jet, authored
//! here in a unit box and stretched to a plane prop's measured box. No game geometry.

mod build;
mod presets;
mod spec;

#[cfg_attr(
    not(test),
    expect(
        unused_imports,
        reason = "re-exported for the next step's plane mapping"
    )
)]
pub(super) use build::push_spec;
#[cfg_attr(
    not(test),
    expect(
        unused_imports,
        reason = "re-exported for the next step's plane mapping"
    )
)]
#[expect(
    unreachable_pub,
    reason = "the presets are re-exported through the private plane module"
)]
pub use presets::{jet_preset, prop_preset};
pub use spec::{
    Canopy, CanopyKind, Engine, EngineKind, Fuselage, Gear, Nose, PlaneSpec, Profile, Ramp, Tail,
    TailKind, Wing,
};

use super::stand_in::{
    FLAGS_TWO_SIDED, PropStandIn, StandInBox, box_faces, face_normal, push_quad,
};
use crate::contracts::shape::{SodModelIr, SodVertex, VERTEX_FLAG_DISC};
use crate::contracts::{JointTurn, arena_index};

/// Which plane model a plane prop draws as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaneKind {
    /// Straight wing, propeller at the nose.
    Prop,
    /// Swept wing, pointed nose.
    Jet,
}

/// A palette ramp a part is shaded on (`[I3]`): its first index, and the levels its faces span
/// from edge-on to facing [`LIGHT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Paint {
    pub(super) base: u8,
    pub(super) dim: u8,
    pub(super) bright: u8,
}

/// The body: the 32-level grey ramp, levels 12 to 31.
pub(super) const BODY: Paint = Paint {
    base: 32,
    dim: 12,
    bright: 31,
};

/// The tail fin: the 16-level red ramp, levels 7 to 13.
pub(super) const TAIL: Paint = Paint {
    base: 16,
    dim: 7,
    bright: 13,
};

/// The canopy: the dark end of the grey ramp.
pub(super) const GLASS: Paint = Paint {
    base: 32,
    dim: 0,
    bright: 6,
};

/// The propeller and exhaust: the upper shadow ramp, about as dark as the canopy's darkest greys.
pub(super) const DARK: Paint = Paint {
    base: 0,
    dim: 6,
    bright: 9,
};

/// One cross-section of a lofted body: unit-box `z`, centre `y`, and half-width and half-height.
pub(super) type Ring = [f32; 4];

/// The propeller plane's fuselage, tail to nose (`+z`), centred on `x = 0.5`.
const PROP_FUSELAGE: [Ring; 6] = [
    [0.00, 0.52, 0.015, 0.03],
    [0.18, 0.46, 0.045, 0.08],
    [0.55, 0.38, 0.085, 0.17],
    [0.85, 0.38, 0.095, 0.18],
    [0.93, 0.38, 0.080, 0.15],
    [0.95, 0.38, 0.050, 0.09],
];

/// The propeller spinner, ahead of the cowl.
const PROP_SPINNER: [Ring; 2] = [[0.95, 0.38, 0.03, 0.06], [0.99, 0.38, 0.0, 0.0]];

/// The propeller plane's flat parts as unit boxes: wing, tailplane.
const PROP_BOXES: [([f32; 3], [f32; 3]); 2] = [
    ([0.00, 0.50, 0.55], [1.00, 0.56, 0.76]),
    ([0.30, 0.47, 0.02], [0.70, 0.50, 0.16]),
];

/// The propeller plane's fin.
const PROP_FIN: ([f32; 3], [f32; 3]) = ([0.49, 0.50, 0.00], [0.51, 0.95, 0.16]);

/// The propeller plane's canopy.
const PROP_CANOPY: ([f32; 3], [f32; 3]) = ([0.44, 0.54, 0.60], [0.56, 0.64, 0.78]);

/// The prop plane's main wheels: unit-box centre of each, on axles along `x`.
pub(super) const PROP_WHEELS: [[f32; 3]; 2] = [[0.36, 0.07, 0.72], [0.64, 0.07, 0.72]];

/// A wheel's radius as a share of the box's height.
pub(super) const WHEEL_RADIUS: f32 = 0.07;

/// The legs from the fuselage down to each wheel.
pub(super) const PROP_LEGS: [([f32; 3], [f32; 3]); 2] = [
    ([0.38, 0.07, 0.715], [0.40, 0.30, 0.725]),
    ([0.60, 0.07, 0.715], [0.62, 0.30, 0.725]),
];

/// Rim corners of a stand-in wheel disc.
const WHEEL_SEGMENTS: usize = 16;

/// The tyres: the dark end of the shadow ramp.
const TYRE: Paint = Paint {
    base: 0,
    dim: 2,
    bright: 4,
};

/// The propeller blades: one cross of two thin plates at the nose.
const PROP_BLADES: [([f32; 3], [f32; 3]); 2] = [
    ([0.34, 0.37, 0.97], [0.66, 0.39, 0.975]),
    ([0.49, 0.05, 0.97], [0.51, 0.71, 0.975]),
];

/// The jet's fuselage, tail to the nose point, centred on `x = 0.5`.
const JET_FUSELAGE: [Ring; 6] = [
    [0.00, 0.36, 0.050, 0.08],
    [0.10, 0.36, 0.065, 0.12],
    [0.55, 0.36, 0.065, 0.13],
    [0.75, 0.35, 0.055, 0.11],
    [0.90, 0.34, 0.030, 0.06],
    [1.00, 0.33, 0.000, 0.00],
];

/// The jet's canopy, a smaller loft riding on the fuselage.
const JET_CANOPY: [Ring; 4] = [
    [0.55, 0.47, 0.000, 0.00],
    [0.62, 0.48, 0.035, 0.05],
    [0.72, 0.47, 0.030, 0.04],
    [0.80, 0.45, 0.000, 0.00],
];

/// The jet's flat surfaces, each four corners: swept wings, tailplanes, fin.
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
        [0.50, 0.46, 0.24],
        [0.50, 1.00, 0.04],
        [0.50, 1.00, 0.00],
        [0.50, 0.46, 0.02],
    ],
];

/// Sides of a lofted body's cross-section.
pub(super) const RING_SIDES: usize = 8;

/// The bank operand whose word is a propeller's phase, which every prop plane's `ROTZ` reads
/// (`stuntreel sod-census --rot`).
pub const PROPELLER_OPERAND: u16 = 0x14;

/// The propeller's hub in the unit box: the spinner's axis at the blades.
const PROP_HUB: [f32; 3] = [0.5, 0.38, 0.97];

/// Appends the `kind` plane model, stretched to `p`'s box, to `ir`, each part shaded on its ramp,
/// and returns its turning parts: a prop plane's spinner and blades on [`PROPELLER_OPERAND`]
/// about `+z`, as the game's `ROTZ` turns them.
pub(super) fn push_plane(ir: &mut SodModelIr, p: &PropStandIn, kind: PlaneKind) -> Vec<JointTurn> {
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let boxed = |ir: &mut SodModelIr, part: ([f32; 3], [f32; 3]), paint: Paint| {
        push_box(ir, &place, part, paint);
    };
    let loft = |ir: &mut SodModelIr, rings: &[Ring], paint: Paint, tail_cap: Paint| {
        push_loft(ir, &place, rings, paint, tail_cap);
    };
    let thin_x = 0.02 * (p.max[0] - p.min[0]);
    let thin_y = 0.02 * (p.max[1] - p.min[1]);
    match kind {
        PlaneKind::Prop => {
            loft(ir, &PROP_FUSELAGE, BODY, BODY);
            for part in PROP_BOXES {
                boxed(ir, part, BODY);
            }
            boxed(ir, PROP_FIN, TAIL);
            boxed(ir, PROP_CANOPY, GLASS);
            for leg in PROP_LEGS {
                boxed(ir, leg, DARK);
            }
            let radius = WHEEL_RADIUS * (p.max[1] - p.min[1]);
            for centre in PROP_WHEELS {
                push_wheel(ir, place(centre), radius);
            }
            let start = arena_index(ir.vertices.len());
            loft(ir, &PROP_SPINNER, DARK, DARK);
            for blade in PROP_BLADES {
                boxed(ir, blade, DARK);
            }
            vec![JointTurn {
                operand: PROPELLER_OPERAND,
                pivot: place(PROP_HUB),
                axis: [0.0, 0.0, 1.0],
                vertex_offset: start,
                vertex_count: arena_index(ir.vertices.len()).saturating_sub(start),
            }]
        }
        PlaneKind::Jet => {
            loft(ir, &JET_FUSELAGE, BODY, DARK);
            loft(ir, &JET_CANOPY, GLASS, GLASS);
            let [wings @ .., fin] = JET_PLATES;
            for plate in wings {
                push_slab(ir, plate.map(place), [0.0, thin_y, 0.0], BODY);
            }
            push_slab(ir, fin.map(place), [thin_x, 0.0, 0.0], TAIL);
            Vec::new()
        }
    }
}

/// The point at unit-box `u` in `p`'s box, in model metres.
#[must_use]
pub(super) fn unit_to_box(p: &PropStandIn, u: [f32; 3]) -> [f32; 3] {
    [
        p.min[0] + u[0] * (p.max[0] - p.min[0]),
        p.min[1] + u[1] * (p.max[1] - p.min[1]),
        p.min[2] + u[2] * (p.max[2] - p.min[2]),
    ]
}

/// Appends the unit-box cuboid `(lo, hi)`, placed by `place`, lit on `paint`.
pub(super) fn push_box(
    ir: &mut SodModelIr,
    place: &impl Fn([f32; 3]) -> [f32; 3],
    (lo, hi): ([f32; 3], [f32; 3]),
    paint: Paint,
) {
    let b = StandInBox {
        min: place(lo),
        max: place(hi),
        open: None,
        wall: 0.0,
        colour: paint.base,
    };
    for face in box_faces(&b) {
        push_lit(ir, face, paint);
    }
}

/// Appends a closed loft through unit-box `rings` (each `[z, y, half_width, half_height]`,
/// centred on `x = 0.5`), placed by `place`: sides and nose cap on `paint`, tail cap on `tail_cap`.
pub(super) fn push_loft(
    ir: &mut SodModelIr,
    place: &impl Fn([f32; 3]) -> [f32; 3],
    rings: &[Ring],
    paint: Paint,
    tail_cap: Paint,
) {
    let ring_at = |[z, y, rx, ry]: Ring| -> [[f32; 3]; RING_SIDES] {
        core::array::from_fn(|i| {
            #[expect(clippy::cast_precision_loss, reason = "i and RING_SIDES are below 8")]
            let a = core::f32::consts::TAU * i as f32 / RING_SIDES as f32;
            place([0.5 + rx * a.cos(), y + ry * a.sin(), z])
        })
    };
    let placed: Vec<_> = rings.iter().map(|&r| ring_at(r)).collect();
    for (back, front) in placed.iter().zip(placed.iter().skip(1)) {
        for (((&b0, &b1), &f0), &f1) in back
            .iter()
            .zip(back.iter().cycle().skip(1))
            .zip(front)
            .zip(front.iter().cycle().skip(1))
        {
            // Start the quad at a corner whose first triangle has area, so a segment from a
            // point ring still takes its own normal.
            let point_back = b0.iter().zip(b1).all(|(a, b)| (a - b).abs() < 1e-6);
            let quad = if point_back {
                [b1, f1, f0, b0]
            } else {
                [b0, b1, f1, f0]
            };
            push_lit(ir, quad, paint);
        }
    }
    for (cap, cap_paint) in [(placed.first(), tail_cap), (placed.last(), paint)] {
        let Some([hub, rest @ ..]) = cap else {
            continue;
        };
        for (&a, &b) in rest.iter().zip(rest.iter().skip(1)) {
            push_lit(ir, [*hub, a, b, b], cap_paint);
        }
    }
}

/// Fixed light direction the plane models are shaded by: high, ahead and to the right.
pub(super) const LIGHT: [f32; 3] = [0.37, 0.84, 0.40];

/// The index on `paint`'s ramp of a face with unit `normal`: its dim level edge-on to [`LIGHT`]
/// up to its bright level facing it or directly away, either side counting as the front of a
/// two-sided face.
#[must_use]
pub(super) fn shade(normal: [f32; 3], paint: Paint) -> u8 {
    let lit = (normal[0] * LIGHT[0] + normal[1] * LIGHT[1] + normal[2] * LIGHT[2]).abs();
    let span = f32::from(paint.bright.saturating_sub(paint.dim));
    let step = (span * lit.clamp(0.0, 1.0)).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "step is clamped to 0..=span, below 32"
    )]
    let step = step as u8;
    paint.base.saturating_add(paint.dim).saturating_add(step)
}

/// Appends `quad` on `paint`'s ramp by its facing, which the Mode 13h look draws as is; left
/// unmarked as pre-shaded so the modern look lights it by its normal too.
pub(super) fn push_lit(ir: &mut SodModelIr, quad: [[f32; 3]; 4], paint: Paint) {
    let normal = face_normal(quad);
    push_quad(ir, quad, normal, shade(normal, paint), FLAGS_TWO_SIDED, 0);
}

/// Appends `corners` as a closed slab swept by `offset`, so it fills from every side as a box
/// does; a lone quad drew only its outline from below.
pub(super) fn push_slab(
    ir: &mut SodModelIr,
    corners: [[f32; 3]; 4],
    offset: [f32; 3],
    paint: Paint,
) {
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
        push_lit(ir, quad, paint);
    }
}

/// Appends an `OP_PERFDISK`-style disc of `radius` metres about `centre`, upright and facing
/// along `x`, wound both ways: a [`VERTEX_FLAG_DISC`] fan whose corners' normals point to the
/// centre, so the renderer draws it as a disc as it does a game wheel.
pub(super) fn push_wheel(ir: &mut SodModelIr, centre: [f32; 3], radius: f32) {
    let colour = shade([1.0, 0.0, 0.0], TYRE);
    let rim: [[f32; 3]; WHEEL_SEGMENTS] = core::array::from_fn(|i| {
        #[expect(
            clippy::cast_precision_loss,
            reason = "i and WHEEL_SEGMENTS are below 16"
        )]
        let a = core::f32::consts::TAU * i as f32 / WHEEL_SEGMENTS as f32;
        [
            centre[0],
            centre[1] + radius * a.sin(),
            centre[2] + radius * a.cos(),
        ]
    });
    for reversed in [false, true] {
        let start = arena_index(ir.vertices.len());
        let corners: Vec<[f32; 3]> = if reversed {
            rim.iter().rev().copied().collect()
        } else {
            rim.to_vec()
        };
        for position in corners {
            ir.vertices.push(SodVertex {
                position,
                normal: [
                    centre[0] - position[0],
                    centre[1] - position[1],
                    centre[2] - position[2],
                ],
                palette_index: colour,
                flags: VERTEX_FLAG_DISC,
                scenery_class: 0,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
            });
        }
        for i in 1..arena_index(WHEEL_SEGMENTS).saturating_sub(1) {
            ir.indices.extend_from_slice(&[
                start,
                start.saturating_add(i),
                start.saturating_add(i).saturating_add(1),
            ]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_face_toward_the_light_is_brighter_than_one_edge_on() {
        assert_eq!(shade([0.84, -0.37, 0.0], BODY), 44, "edge-on");
        assert_eq!(shade(LIGHT, BODY), 63);
        assert_eq!(
            shade(LIGHT.map(|v| -v), BODY),
            63,
            "the back of a two-sided face"
        );
        assert_eq!(shade(LIGHT, TAIL), 29, "the fin's brightest red");
    }

    #[test]
    fn every_unit_corner_lies_in_the_unit_box() {
        let boxes = PROP_BOXES
            .iter()
            .chain(&PROP_BLADES)
            .chain(&PROP_LEGS)
            .chain([&PROP_FIN, &PROP_CANOPY])
            .flat_map(|(a, b)| [*a, *b]);
        let rings = PROP_FUSELAGE
            .iter()
            .chain(&PROP_SPINNER)
            .chain(&JET_FUSELAGE)
            .chain(&JET_CANOPY)
            .flat_map(|&[z, y, rx, ry]| [[0.5 - rx, y - ry, z], [0.5 + rx, y + ry, z]]);
        let corners = boxes
            .chain(rings)
            .chain(JET_PLATES.iter().flatten().copied());
        for c in corners {
            assert!(c.iter().all(|v| (0.0..=1.0).contains(v)), "{c:?}");
        }
    }
}
