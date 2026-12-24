//! The pig: a plump barrel body and short legs, a stubby head with a flat pink snout disc,
//! upright forward-tipping ears, and a curly corkscrew tail, added in budget order.

use crate::parts::limb::{limb, s};
use crate::prelude::*;

/// The brighter pink of the snout's flat front disc.
const SNOUT: Colour = Colour::rgb(213, 164, 158);
/// The duller pink of the snout barrel behind the disc and the inner ears.
const SKIN: Colour = Colour::rgb(195, 139, 128);
/// The dark trotters, eyes and nostrils.
const DARK: Colour = swatch::BLACK;

/// Where the four legs stand across, and whether each is a fore leg.
const LEGS: [(f32, bool); 4] = [(0.28, true), (0.72, true), (0.28, false), (0.72, false)];

/// Builds the pig into `m`, head at `+z`, standing on its trotters, in budget order.
pub(super) fn build(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let hh = b.height();
    // A plump barrel: a round rump at the tail end swelling to a deep, level belly, then
    // narrowing at the shoulder where the head sits almost on the body, with no neck.
    let body = limb(
        b,
        0.5,
        8,
        &[
            s(0.015, 0.59, 0.26, hh * 0.16),
            s(0.06, 0.585, 0.44, hh * 0.27),
            s(0.15, 0.575, 0.50, hh * 0.30),
            s(0.30, 0.565, 0.50, hh * 0.305),
            s(0.44, 0.56, 0.49, hh * 0.30),
            s(0.54, 0.575, 0.45, hh * 0.28),
            s(0.62, 0.60, 0.32, hh * 0.19),
        ],
    );
    m.try_add_solid(budget, body, coat, Look::Gouraud);
    // Four short, sturdy legs sunk well into the belly; the hind legs carry a thicker thigh
    // and a slight hock bend.
    for (x, fore) in LEGS {
        let sections = if fore {
            [
                s(0.555, 0.48, 0.15, hh * 0.10),
                s(0.562, 0.28, 0.12, hh * 0.075),
                s(0.565, 0.12, 0.11, hh * 0.066),
                s(0.565, 0.03, 0.115, hh * 0.070),
            ]
        } else {
            [
                s(0.155, 0.50, 0.19, hh * 0.135),
                s(0.142, 0.32, 0.14, hh * 0.092),
                s(0.152, 0.14, 0.11, hh * 0.066),
                s(0.157, 0.03, 0.115, hh * 0.070),
            ]
        };
        m.try_add_solid(budget, limb(b, x, 6, &sections), coat, Look::Gouraud);
    }
    // The stubby head, level with the back and overlapping the shoulder: wide cheeks and
    // jowls, tapering quickly to the short snout.
    let head = limb(
        b,
        0.5,
        6,
        &[
            s(0.58, 0.615, 0.33, hh * 0.20),
            s(0.66, 0.63, 0.40, hh * 0.215),
            s(0.75, 0.625, 0.39, hh * 0.215),
            s(0.83, 0.605, 0.31, hh * 0.19),
            s(0.90, 0.59, 0.21, hh * 0.145),
        ],
    );
    m.try_add_solid(budget, head, coat, Look::Gouraud);
    // Jowl pouches bulging low on each cheek, clear of the snout.
    for x in [0.30f32, 0.70] {
        let jowl = limb(
            b,
            x,
            6,
            &[
                s(0.64, 0.52, 0.11, hh * 0.09),
                s(0.74, 0.51, 0.15, hh * 0.10),
                s(0.82, 0.52, 0.09, hh * 0.07),
            ],
        );
        m.try_add_solid(budget, jowl, coat, Look::Gouraud);
    }
    // The short snout barrel in dull pink, ending in a flat brighter-pink disc at z = 1.
    let snout = limb(
        b,
        0.5,
        6,
        &[
            s(0.86, 0.60, 0.175, hh * 0.10),
            s(0.955, 0.590, 0.17, hh * 0.088),
        ],
    );
    m.try_add_solid(budget, snout, SKIN, Look::Flat);
    let disc = limb(
        b,
        0.5,
        8,
        &[
            s(0.95, 0.589, 0.17, hh * 0.089),
            s(1.0, 0.587, 0.17, hh * 0.089),
        ],
    );
    m.try_add_solid(budget, disc, SNOUT, Look::Flat);
    ears(b, coat, budget, m);
    trotters(b, budget, m);
    tail(b, coat, budget, m);
    face(b, budget, m);
}

/// Adds the two triangular ears standing up from the poll and tipping forward, each with a
/// smaller pink inner ear on its front face. The tips are the model's top, at y = 1.
fn ears(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let tilt = 28.0f32;
    let top = b.point_at([0.0, 1.0, 0.0])[1];
    let mut outer = Model::new();
    let mut inner = Model::new();
    for x in [0.32f32, 0.68] {
        let base = b.point_at([x, 0.78, 0.66]);
        let height = (top - base[1]) / tilt.to_radians().cos();
        outer.add(
            Solid::cone(0.20 * b.width(), 0.0, height, 3)
                .scale([0.70, 1.0, 1.05])
                .rotate_deg(Axis::X, tilt)
                .translate(base),
            coat,
            Look::Flat,
        );
        let inner_base = b.point_at([x, 0.795, 0.705]);
        inner.add(
            Solid::cone(0.11 * b.width(), 0.0, height * 0.62, 3)
                .scale([0.65, 1.0, 0.85])
                .rotate_deg(Axis::X, tilt)
                .translate(inner_base),
            SKIN,
            Look::Flat,
        );
    }
    m.try_add(budget, outer);
    m.try_add(budget, inner);
}

/// Adds the four dark trotters flaring to the floor at the foot of each leg.
fn trotters(b: Box3, budget: &mut Budget, m: &mut Model) {
    let hh = b.height();
    let mut model = Model::new();
    for (x, fore) in LEGS {
        let z = if fore { 0.565 } else { 0.157 };
        let hoof = limb(
            b,
            x,
            6,
            &[
                s(z, 0.075, 0.12, hh * 0.072),
                s(z, 0.001, 0.125, hh * 0.078),
            ],
        );
        model.add(hoof, DARK, Look::Flat);
    }
    m.try_add(budget, model);
}

/// Adds the curly tail: a short chain of thin square beams spiralling up from the rump and
/// curling back in on itself, twisting slightly across as it goes.
fn tail(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let path: [[f32; 3]; 7] = [
        [0.50, 0.69, 0.060],
        [0.50, 0.75, 0.018],
        [0.525, 0.80, 0.004],
        [0.55, 0.85, 0.028],
        [0.535, 0.89, 0.064],
        [0.495, 0.885, 0.082],
        [0.475, 0.845, 0.068],
    ];
    let points: Vec<[f32; 3]> = path.iter().map(|&p| b.point_at(p)).collect();
    let mut model = Model::new();
    for pair in points.windows(2) {
        let &[from, to] = pair else {
            continue;
        };
        model.add(
            Solid::beam(from, to, [1.0, 0.0, 0.0], 0.008),
            coat,
            Look::Flat,
        );
    }
    m.try_add(budget, model);
}

/// Adds the two dark nostrils on the snout disc and the small dark eyes on the head's sides.
fn face(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut marks = Model::new();
    let front = b.point_at([0.0, 0.0, 1.0])[2];
    for x in [0.435f32, 0.565] {
        let base = b.point_at([x, 0.59, 0.98]);
        marks.add(
            Solid::cone(0.04 * b.width(), 0.012, front - base[2] + 0.003, 4)
                .rotate_deg(Axis::X, 90.0)
                .translate(base),
            DARK,
            Look::Flat,
        );
    }
    for (x, turn) in [(0.19f32, 90.0f32), (0.81, -90.0)] {
        marks.add(
            Solid::cone(0.028 * b.width(), 0.0, 0.05 * b.width(), 4)
                .rotate_deg(Axis::Z, turn)
                .translate(b.point_at([x, 0.685, 0.77])),
            DARK,
            Look::Flat,
        );
    }
    m.try_add(budget, marks);
}
