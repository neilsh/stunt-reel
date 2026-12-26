//! The goat: a lean lofted body on long thin legs, a raised neck and wedge head, then horns
//! sweeping back, beard, ears, an upturned tail and dark hooves, all inside 200 triangles.

use crate::parts::limb::{Section, limb, s};
use crate::prelude::*;

/// The tan of the horns, distinct from a pale coat.
pub(super) const HORN: Colour = Colour::rgb(168, 140, 92);
/// The dark hooves.
const DARK: Colour = swatch::BLACK;

/// Where the four legs stand across, and whether each is a fore leg.
const LEGS: [(f32, bool); 4] = [(0.24, true), (0.715, true), (0.24, false), (0.715, false)];

/// The triangles the full body, legs, neck and head take; a smaller budget draws them coarse.
const FULL_FRAME: u32 = 140;

/// Builds the goat into `m`, head at `+z`, in budget order: body, legs, neck and head first
/// (140 triangles), then horns, beard, ears, tail and hooves.
pub(super) fn build(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let coarse = budget.left() < FULL_FRAME;
    // A coarse part keeps only its end sections (and the middle of a long part) and drops a
    // corner round, so the whole frame still fits a small budget.
    let part = |x: f32, sides: usize, sections: &[Section]| {
        if coarse {
            let last = sections.len().saturating_sub(1);
            let ends: Vec<usize> = if sections.len() > 3 {
                vec![0, sections.len() / 2, last]
            } else {
                vec![0, last]
            };
            let kept: Vec<Section> = ends
                .iter()
                .filter_map(|&k| sections.get(k).copied())
                .collect();
            limb(b, x, (sides - 1).max(3), &kept)
        } else {
            limb(b, x, sides, sections)
        }
    };
    // A lean barrel, five-sided: a tiny tapered section beyond the rump and beyond the chest
    // so neither end cap is flat, then the tucked belly between them.
    let body = part(
        0.478,
        5,
        &[
            s(0.002, 0.605, 0.107, 0.026),
            s(0.066, 0.600, 0.332, 0.065),
            s(0.194, 0.590, 0.499, 0.115),
            s(0.411, 0.585, 0.522, 0.120),
            s(0.569, 0.600, 0.404, 0.100),
            s(0.658, 0.615, 0.166, 0.052),
        ],
    );
    m.try_add_solid(budget, body, coat, Look::Gouraud);
    // Long thin three-sided legs: fore legs straight (two sections), hind legs angled at the
    // hock. Each foot section sits on the floor (y = 0) and is narrower than its hoof.
    let fore_leg = [s(0.530, 0.58, 0.160, 0.052), s(0.530, 0.00, 0.101, 0.030)];
    let hind_leg = [
        s(0.175, 0.60, 0.196, 0.072),
        s(0.115, 0.30, 0.125, 0.038),
        s(0.155, 0.0054, 0.101, 0.030),
    ];
    for (x, fore) in LEGS {
        let sections: &[Section] = if fore { &fore_leg } else { &hind_leg };
        // Smooth, not Gouraud: the modern look streaks a thin grey Gouraud leg with a highlight.
        m.try_add_solid(budget, part(x, 3, sections), coat, Look::Smooth);
    }
    // A raised neck climbing forward from the shoulder to above the back line.
    let neck = part(
        0.478,
        4,
        &[
            s(0.549, 0.63, 0.380, 0.105),
            s(0.678, 0.79, 0.273, 0.080),
            s(0.786, 0.905, 0.208, 0.062),
        ],
    );
    m.try_add_solid(budget, neck, coat, Look::Gouraud);
    // A wedge head: broad poll at the neck top, tapering through the face to the nose at z = 1.
    let head = part(
        0.478,
        4,
        &[
            s(0.766, 0.910, 0.237, 0.065),
            s(0.875, 0.875, 0.184, 0.052),
            s(0.983, 0.825, 0.136, 0.040),
        ],
    );
    m.try_add_solid(budget, head, coat, Look::Gouraud);
    horns(b, budget, m);
    beard(b, coat, budget, m);
    ears(b, coat, budget, m);
    tail(b, coat, budget, m);
    hooves(b, budget, m);
}

/// Adds the two horns: three-sided lofts from inside the poll sweeping back and up, tapering
/// to tips near the top of the box.
fn horns(b: Box3, budget: &mut Budget, m: &mut Model) {
    for x in [0.371f32, 0.584] {
        let horn = limb(
            b,
            x,
            3,
            &[
                s(0.826, 0.900, 0.065, 0.014),
                s(0.727, 0.952, 0.053, 0.011),
                s(0.618, 0.990, 0.014, 0.004),
            ],
        );
        m.try_add_solid(budget, horn, HORN, Look::Flat);
    }
}

/// Adds the short beard under the chin: a wide flattened cone whose base sits inside the head
/// so it grows out of the chin.
fn beard(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let beard = Solid::cone(0.032, 0.0, 0.080, 3)
        .scale([0.653, 1.0, 1.15])
        .rotate_deg(Axis::X, 180.0)
        .translate(b.point_at([0.478, 0.820, 0.909]));
    m.try_add_solid(budget, beard, coat, Look::Flat);
}

/// Adds the small ears: flattened pointed cones from inside the head, sticking out sideways
/// and drooping at the tips.
fn ears(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    for (x, turn) in [(0.335f32, 118.0f32), (0.62, -118.0)] {
        let ear = Solid::cone(0.028, 0.0, 0.080, 3)
            .scale([1.0, 1.0, 0.45])
            .rotate_deg(Axis::Z, turn)
            .scale([1.187, 1.0, 1.0])
            .translate(b.point_at([x, 0.880, 0.786]));
        m.try_add_solid(budget, ear, coat, Look::Flat);
    }
}

/// Adds the short upturned tail: a flattened cone from the rump pointing up and back, its tip
/// reaching the tail end of the box.
fn tail(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let tail = Solid::cone(0.024, 0.0, 0.090, 3)
        .scale([0.831, 1.0, 1.0])
        .rotate_deg(Axis::X, -35.0)
        .translate(b.point_at([0.478, 0.645, 0.066]));
    m.try_add_solid(budget, tail, coat, Look::Gouraud);
}

/// Adds the four dark hooves: small cones flaring from the floor around each foot, their apexes
/// buried inside the leg above.
fn hooves(b: Box3, budget: &mut Budget, m: &mut Model) {
    for (x, fore) in LEGS {
        let z = if fore { 0.53 } else { 0.155 };
        let hoof = Solid::cone(0.032, 0.0, 0.090, 3)
            .scale([1.128, 1.0, 1.25])
            .translate(b.point_at([x, 0.0, z]));
        m.try_add_solid(budget, hoof, DARK, Look::Flat);
    }
}
