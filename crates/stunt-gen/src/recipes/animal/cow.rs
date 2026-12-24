//! The cow: a deep-barrel body and four legs, a short thick neck dropping to a long lowered
//! face, then horns, ears, udder, tail, hooves and hide patches as the budget allows.

use crate::parts::limb::{Section, limb, s};
use crate::prelude::*;
use crate::solid::SideShading;

/// The darker pink-grey of the muzzle.
const MUZZLE: Colour = Colour::rgb(198, 128, 122);
/// The pink of the udder and teats.
const UDDER: Colour = Colour::rgb(213, 164, 158);
/// The pale horn.
const HORN: Colour = Colour::rgb(232, 220, 192);
/// The hooves, eyes, nostrils and tail tuft.
const DARK: Colour = swatch::BLACK;

/// Where the four legs stand across, and whether each is a fore leg.
const LEGS: [(f32, bool); 4] = [(0.28, true), (0.72, true), (0.28, false), (0.72, false)];

/// Builds the cow into `m`, head at `+z`, in budget order.
pub(super) fn build(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    // A deep barrel: level back near the top of the box, a slight hip ridge at the rear,
    // and a belly hanging well down between the legs. The first section sits at the tail end.
    let body = limb(
        b,
        0.5,
        8,
        &[
            s(0.02, 0.68, 0.30, 0.135),
            s(0.10, 0.69, 0.44, 0.160),
            s(0.32, 0.68, 0.49, 0.162),
            s(0.52, 0.68, 0.48, 0.165),
            s(0.66, 0.69, 0.43, 0.155),
            s(0.74, 0.68, 0.31, 0.125),
        ],
    );
    m.try_add_solid(budget, body, coat, Look::Gouraud);
    for (x, fore) in LEGS {
        let sections = if fore {
            [
                s(0.630, 0.600, 0.110, 0.060),
                s(0.630, 0.350, 0.085, 0.042),
                s(0.635, 0.140, 0.075, 0.034),
                s(0.635, 0.045, 0.080, 0.036),
            ]
        } else {
            [
                s(0.185, 0.620, 0.130, 0.085),
                s(0.155, 0.380, 0.100, 0.055),
                s(0.140, 0.150, 0.075, 0.036),
                s(0.150, 0.045, 0.080, 0.036),
            ]
        };
        m.try_add_solid(budget, limb(b, x, 5, &sections), coat, Look::Gouraud);
    }
    // Short thick neck, dropping steeply from the shoulder so the head grazes.
    let neck = limb(
        b,
        0.5,
        5,
        &[
            s(0.700, 0.660, 0.280, 0.140),
            s(0.775, 0.565, 0.230, 0.115),
            s(0.835, 0.485, 0.200, 0.100),
            s(0.870, 0.440, 0.200, 0.095),
        ],
    );
    m.try_add_solid(budget, neck, coat, Look::Gouraud);
    // Long face running down-forward: broad forehead, then tapering to the muzzle at z = 1,
    // well below the back line.
    let head = limb(
        b,
        0.5,
        5,
        &[
            s(0.845, 0.460, 0.220, 0.095),
            s(0.890, 0.400, 0.235, 0.092),
            s(0.930, 0.350, 0.210, 0.084),
            s(0.965, 0.310, 0.200, 0.078),
            s(1.000, 0.280, 0.210, 0.075),
        ],
    );
    m.try_add_solid(budget, head, coat, Look::Gouraud);
    headgear(b, coat, budget, m);
    udder(b, budget, m);
    tail(b, coat, budget, m);
    patches(b, coat, budget, m);
    hooves(b, budget, m);
    face(b, budget, m);
}

/// The four cloven hooves: two dark toes at the foot of each leg, flaring to the floor.
fn hooves(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut model = Model::new();
    for (x, fore) in LEGS {
        let z = if fore { 0.635 } else { 0.150 };
        for toe in [-1.0f32, 1.0] {
            let cx = x + toe * 0.038;
            let ring = |y: f32, r: f32| {
                let c = b.point_at([cx, y, z]);
                [
                    [c[0] + r, c[1], c[2]],
                    [c[0], c[1], c[2] + r * 1.15],
                    [c[0] - r, c[1], c[2]],
                    [c[0], c[1], c[2] - r * 1.15],
                ]
                .to_vec()
            };
            let rings = [ring(0.0, 0.017), ring(0.065, 0.012)];
            model.add(
                Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default(),
                DARK,
                Look::Flat,
            );
        }
    }
    m.try_add(budget, model);
}

/// Adds the curved horns and the leaf-shaped ears sticking out sideways.
fn headgear(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let mut horns = Model::new();
    for right in [true, false] {
        // Out from the poll, then curving up to the tip. The base sits inside the forehead.
        let path: [[f32; 3]; 3] = if right {
            [
                [0.660, 0.555, 0.855],
                [0.780, 0.625, 0.870],
                [0.835, 0.680, 0.880],
            ]
        } else {
            [
                [0.340, 0.555, 0.855],
                [0.220, 0.625, 0.870],
                [0.165, 0.680, 0.880],
            ]
        };
        let radii = [0.015f32, 0.009, 0.002];
        let centres: Vec<[f32; 3]> = path.iter().map(|&p| b.point_at(p)).collect();
        let rings: Vec<Vec<[f32; 3]>> = centres
            .iter()
            .enumerate()
            .map(|(k, &c)| {
                let before = centres.get(k.saturating_sub(1)).copied().unwrap_or(c);
                let after = centres
                    .get((k + 1).min(centres.len().saturating_sub(1)))
                    .copied()
                    .unwrap_or(c);
                let t = [after[0] - before[0], after[1] - before[1], 0.0];
                let len = (t[0] * t[0] + t[1] * t[1]).sqrt().max(f32::EPSILON);
                let u = [-t[1] / len, t[0] / len, 0.0];
                let r = radii.get(k).copied().unwrap_or(0.003);
                (0..4)
                    .map(|i| {
                        let a =
                            std::f32::consts::TAU * i as f32 / 4.0 + std::f32::consts::FRAC_PI_4;
                        let (sin, cos) = a.sin_cos();
                        [c[0] + r * cos * u[0], c[1] + r * cos * u[1], c[2] + r * sin]
                    })
                    .collect()
            })
            .collect();
        horns.add(
            Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default(),
            HORN,
            Look::Flat,
        );
    }
    m.try_add(budget, horns);
    // Leaf ears: a tapered diamond loft from inside the head out to a drooping tip,
    // below and behind each horn.
    let mut ears = Model::new();
    for right in [true, false] {
        let ring = |x: f32, y: f32, z: f32, hw: f32, hz: f32| {
            [
                [x, y, z - hz],
                [x, y + hw * 0.45, z],
                [x, y, z + hz],
                [x, y - hw * 0.45, z],
            ]
            .map(|p| b.point_at(p))
            .to_vec()
        };
        let (inner, tip) = if right {
            (0.600f32, 0.970f32)
        } else {
            (0.400f32, 0.030f32)
        };
        let rings = [
            ring(inner, 0.460, 0.865, 0.110, 0.075),
            ring(tip, 0.395, 0.885, 0.022, 0.024),
        ];
        ears.add(
            Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default(),
            coat,
            Look::Flat,
        );
    }
    m.try_add(budget, ears);
}

/// Adds the pink udder with four teats between the hind legs.
fn udder(b: Box3, budget: &mut Budget, m: &mut Model) {
    let bag = limb(
        b,
        0.5,
        5,
        &[
            s(0.110, 0.440, 0.190, 0.035),
            s(0.150, 0.370, 0.240, 0.055),
            s(0.195, 0.355, 0.250, 0.062),
            s(0.240, 0.370, 0.230, 0.055),
            s(0.275, 0.440, 0.160, 0.035),
        ],
    );
    m.try_add_solid(budget, bag, UDDER, Look::Gouraud);
    let mut teats = Model::new();
    for x in [0.44f32, 0.56] {
        for z in [0.175f32, 0.225] {
            teats.add(
                Solid::cone(0.012, 0.0, 0.040, 4)
                    .rotate_deg(Axis::X, 180.0)
                    .translate(b.point_at([x, 0.250, z])),
                UDDER,
                Look::Flat,
            );
        }
    }
    m.try_add(budget, teats);
}

/// Adds the thin tail hanging at the rear, ending in a dark tuft that reaches z = 0.
fn tail(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let rope = limb(
        b,
        0.5,
        4,
        &[
            s(0.040, 0.750, 0.038, 0.013),
            s(0.020, 0.520, 0.032, 0.011),
            s(0.018, 0.320, 0.028, 0.010),
        ],
    );
    m.try_add_solid(budget, rope, coat, Look::Gouraud);
    let tuft = limb(
        b,
        0.5,
        4,
        &[
            s(0.022, 0.340, 0.042, 0.017),
            s(0.020, 0.240, 0.052, 0.019),
            s(0.022, 0.155, 0.034, 0.016),
        ],
    );
    m.try_add_solid(budget, tuft, DARK, Look::Gouraud);
}

/// Adds a few darker hide patches lying on the flanks: thin lenses sunk into the barrel so
/// they meet it along a clean outline, a little proud of the hide.
fn patches(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let patch = coat.darker(0.35);
    // (centre across, sections along the flank)
    let spots: [(f32, [Section; 3]); 3] = [
        (
            0.945,
            [
                s(0.300, 0.675, 0.045, 0.035),
                s(0.410, 0.655, 0.055, 0.082),
                s(0.510, 0.680, 0.040, 0.030),
            ],
        ),
        (
            0.930,
            [
                s(0.140, 0.630, 0.040, 0.028),
                s(0.210, 0.620, 0.048, 0.060),
                s(0.270, 0.635, 0.036, 0.026),
            ],
        ),
        (
            0.055,
            [
                s(0.340, 0.660, 0.045, 0.032),
                s(0.450, 0.645, 0.052, 0.075),
                s(0.540, 0.665, 0.038, 0.028),
            ],
        ),
    ];
    for (x, sections) in spots {
        m.try_add_solid(budget, limb(b, x, 4, &sections), patch, Look::Flat);
    }
}

/// Adds the darker muzzle, the nostrils on its front and the dark eyes on the head's sides.
fn face(b: Box3, budget: &mut Budget, m: &mut Model) {
    let muzzle = limb(
        b,
        0.5,
        6,
        &[s(0.955, 0.305, 0.205, 0.080), s(1.000, 0.278, 0.220, 0.076)],
    );
    m.try_add_solid(budget, muzzle, MUZZLE, Look::Flat);
    let mut marks = Model::new();
    for x in [0.40f32, 0.60] {
        marks.add(
            Solid::cone(0.012, 0.0, 0.035, 4)
                .rotate_deg(Axis::X, 90.0)
                .translate(b.point_at([x, 0.285, 0.965])),
            DARK,
            Look::Flat,
        );
    }
    for (x, turn) in [(0.660f32, -90.0f32), (0.340, 90.0)] {
        marks.add(
            Solid::cone(0.016, 0.0, 0.026, 4)
                .rotate_deg(Axis::Z, turn)
                .translate(b.point_at([x, 0.360, 0.920])),
            DARK,
            Look::Flat,
        );
    }
    m.try_add(budget, marks);
}
