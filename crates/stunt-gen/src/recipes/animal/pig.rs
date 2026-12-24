//! The pig: a plump barrel body and short legs, a stubby head with a flat peach snout disc,
//! upright forward-tipping ears, and a curly corkscrew tail, added in budget order.

use crate::parts::limb::{Section, limb, s};
use crate::prelude::*;
use crate::solid::SideShading;

/// The lighter peach of the snout's flat front disc.
const SNOUT: Colour = Colour::rgb(213, 164, 158);
/// The duller peach of the snout barrel behind the disc and the inner ears.
const SKIN: Colour = Colour::rgb(195, 139, 128);
/// The dark trotters, eyes and nostrils.
const DARK: Colour = swatch::BLACK;

/// Where the four legs stand across, and whether each is a fore leg.
const LEGS: [(f32, bool); 4] = [(0.28, true), (0.72, true), (0.28, false), (0.72, false)];

/// The triangles the full barrel, legs, neck and head take; a smaller budget draws them coarse.
const FULL_FRAME: u32 = 360;

/// Builds the pig into `m`, head at `+z`, standing on its trotters, in budget order.
pub(super) fn build(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let coarse = budget.left() < FULL_FRAME;
    // A coarse part keeps its first, middle and last sections and has four corners round, so
    // the barrel, legs, neck and head still draw at a small budget.
    let part = |x: f32, sides: usize, sections: &[Section]| {
        if coarse {
            let ends = [0, sections.len() / 2, sections.len().saturating_sub(1)];
            let kept: Vec<Section> = ends
                .iter()
                .filter_map(|&k| sections.get(k).copied())
                .collect();
            limb(b, x, 4, &kept)
        } else {
            limb(b, x, sides, sections)
        }
    };
    let hh = b.height();
    // A deep barrel: a round rump at the tail end, a back at the top of the box and a round
    // belly hanging low between short legs, then narrowing at the shoulder.
    let body = part(
        0.5,
        8,
        &[
            s(0.015, 0.61, 0.28, hh * 0.20),
            s(0.06, 0.605, 0.45, hh * 0.30),
            s(0.15, 0.60, 0.50, hh * 0.345),
            s(0.30, 0.595, 0.50, hh * 0.355),
            s(0.44, 0.595, 0.49, hh * 0.35),
            s(0.54, 0.605, 0.45, hh * 0.32),
            s(0.62, 0.62, 0.33, hh * 0.24),
        ],
    );
    m.try_add_solid(budget, body, coat, Look::Gouraud);
    // Four short, sturdy legs sunk well into the belly; the hind legs carry a thicker thigh
    // and a slight hock bend.
    for (x, fore) in LEGS {
        let sections = if fore {
            [
                s(0.555, 0.50, 0.15, hh * 0.11),
                s(0.562, 0.30, 0.12, hh * 0.08),
                s(0.565, 0.14, 0.105, hh * 0.068),
                s(0.565, 0.03, 0.10, hh * 0.068),
            ]
        } else {
            [
                s(0.155, 0.52, 0.19, hh * 0.14),
                s(0.142, 0.34, 0.14, hh * 0.095),
                s(0.152, 0.15, 0.105, hh * 0.068),
                s(0.157, 0.03, 0.10, hh * 0.068),
            ]
        };
        m.try_add_solid(budget, part(x, 6, &sections), coat, Look::Gouraud);
    }
    // Almost no neck: a short thick piece sunk between the shoulder and the head.
    let neck = part(
        0.5,
        6,
        &[
            s(0.60, 0.615, 0.34, hh * 0.24),
            s(0.66, 0.61, 0.36, hh * 0.235),
            s(0.72, 0.605, 0.34, hh * 0.22),
        ],
    );
    m.try_add_solid(budget, neck, coat, Look::Gouraud);
    // The short, blunt head below the back line: wide cheeks tapering quickly to the snout,
    // with no long muzzle to read as a dog's.
    let head = part(
        0.5,
        6,
        &[
            s(0.68, 0.605, 0.36, hh * 0.22),
            s(0.76, 0.60, 0.37, hh * 0.215),
            s(0.83, 0.595, 0.31, hh * 0.20),
            s(0.89, 0.59, 0.24, hh * 0.17),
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
                s(0.66, 0.50, 0.12, hh * 0.09),
                s(0.76, 0.49, 0.15, hh * 0.10),
                s(0.84, 0.50, 0.10, hh * 0.07),
            ],
        );
        m.try_add_solid(budget, jowl, coat, Look::Gouraud);
    }
    // The short snout barrel in dull peach, ending in a flat lighter disc at z = 1.
    let snout = limb(
        b,
        0.5,
        6,
        &[
            s(0.85, 0.595, 0.20, hh * 0.11),
            s(0.955, 0.590, 0.205, hh * 0.10),
        ],
    );
    m.try_add_solid(budget, snout, SKIN, Look::Flat);
    let disc = limb(
        b,
        0.5,
        8,
        &[
            s(0.95, 0.590, 0.21, hh * 0.102),
            s(1.0, 0.589, 0.21, hh * 0.102),
        ],
    );
    m.try_add_solid(budget, disc, SNOUT, Look::Flat);
    ears(b, coat, budget, m);
    trotters(b, budget, m);
    tail(b, coat, budget, m);
    face(b, budget, m);
}

/// Adds the two short, broad ears folded forward and out from the poll, each with a smaller
/// peach inner ear on top. The tips are the model's top, at y = 1.
fn ears(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let mut outer = Model::new();
    let mut inner = Model::new();
    for (x, side) in [(0.27f32, -1.0f32), (0.73, 1.0)] {
        let ring = |y: f32, z: f32, half: f32, lean: f32| {
            let across = x + side * lean;
            [
                [across - half, y, z],
                [across, y - 0.03, z + 0.02],
                [across + half, y, z],
                [across, y + 0.03, z - 0.02],
            ]
            .map(|p| b.point_at(p))
            .to_vec()
        };
        let rings = [ring(0.80, 0.64, 0.17, 0.0), ring(0.97, 0.73, 0.02, 0.10)];
        outer.add(
            Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default(),
            coat,
            Look::Flat,
        );
        let rings = [ring(0.83, 0.68, 0.09, 0.02), ring(0.94, 0.74, 0.01, 0.08)];
        inner.add(
            Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default(),
            SKIN,
            Look::Flat,
        );
    }
    m.try_add(budget, outer);
    m.try_add(budget, inner);
}

/// Adds the four small dark trotters at the foot of each leg, barely wider than the leg.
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
                s(z, 0.055, 0.102, hh * 0.066),
                s(z, 0.001, 0.108, hh * 0.070),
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
        [0.50, 0.78, 0.050],
        [0.50, 0.85, 0.015],
        [0.525, 0.905, 0.002],
        [0.55, 0.95, 0.030],
        [0.53, 0.975, 0.070],
        [0.49, 0.95, 0.090],
        [0.48, 0.905, 0.070],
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
    for x in [0.455f32, 0.545] {
        let base = b.point_at([x, 0.59, 0.98]);
        marks.add(
            Solid::cone(0.022 * b.width(), 0.006, front - base[2] + 0.002, 4)
                .rotate_deg(Axis::X, 90.0)
                .translate(base),
            DARK,
            Look::Flat,
        );
    }
    for (x, turn) in [(0.19f32, 90.0f32), (0.81, -90.0)] {
        marks.add(
            Solid::cone(0.024 * b.width(), 0.0, 0.045 * b.width(), 4)
                .rotate_deg(Axis::Z, turn)
                .translate(b.point_at([x, 0.66, 0.78])),
            DARK,
            Look::Flat,
        );
    }
    m.try_add(budget, marks);
}
