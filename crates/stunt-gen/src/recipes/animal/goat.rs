//! The goat: a lean lofted body on long thin legs, a raised neck and wedge head, then horns
//! sweeping back, beard, ears, an upturned tail and dark hooves, all inside 200 triangles.

use crate::parts::limb::{Section, limb, s};
use crate::prelude::*;

/// The ochre-grey of the horns, distinct from a pale coat.
pub(super) const HORN: Colour = Colour::rgb(168, 140, 92);
/// The dark hooves.
const DARK: Colour = swatch::BLACK;

/// Where the four legs stand across, and whether each is a fore leg.
const LEGS: [(f32, bool); 4] = [(0.30, true), (0.70, true), (0.30, false), (0.70, false)];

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
        0.5,
        5,
        &[
            s(0.005, 0.605, 0.09, 0.026),
            s(0.07, 0.600, 0.28, 0.065),
            s(0.20, 0.590, 0.42, 0.115),
            s(0.42, 0.585, 0.44, 0.120),
            s(0.58, 0.600, 0.34, 0.100),
            s(0.67, 0.615, 0.14, 0.052),
        ],
    );
    m.try_add_solid(budget, body, coat, Look::Gouraud);
    // Long thin three-sided legs: fore legs straight (two sections), hind legs angled at the
    // hock. Each foot section sits on the floor (y = 0) and is narrower than its hoof.
    let fore_leg = [s(0.54, 0.58, 0.135, 0.052), s(0.54, 0.00, 0.085, 0.030)];
    let hind_leg = [
        s(0.18, 0.60, 0.165, 0.072),
        s(0.12, 0.30, 0.105, 0.038),
        s(0.16, 0.00, 0.085, 0.030),
    ];
    for (x, fore) in LEGS {
        let sections: &[Section] = if fore { &fore_leg } else { &hind_leg };
        // Smooth, not Gouraud: the modern look streaks a thin grey Gouraud leg with a highlight.
        m.try_add_solid(budget, part(x, 3, sections), coat, Look::Smooth);
    }
    // A raised neck climbing forward from the shoulder to above the back line.
    let neck = part(
        0.5,
        4,
        &[
            s(0.56, 0.63, 0.32, 0.105),
            s(0.69, 0.79, 0.23, 0.080),
            s(0.80, 0.905, 0.175, 0.062),
        ],
    );
    m.try_add_solid(budget, neck, coat, Look::Gouraud);
    // A wedge head: broad poll at the neck top, tapering through the face to the nose at z = 1.
    let head = part(
        0.5,
        4,
        &[
            s(0.78, 0.910, 0.200, 0.065),
            s(0.89, 0.875, 0.155, 0.052),
            s(1.00, 0.825, 0.115, 0.040),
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
    for x in [0.41f32, 0.59] {
        let horn = limb(
            b,
            x,
            3,
            &[
                s(0.84, 0.900, 0.055, 0.014),
                s(0.74, 0.952, 0.045, 0.011),
                s(0.63, 0.990, 0.012, 0.004),
            ],
        );
        m.try_add_solid(budget, horn, HORN, Look::Flat);
    }
}

/// Adds the short beard under the chin: a wide flattened cone whose base sits inside the head
/// so it grows out of the chin.
fn beard(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let beard = Solid::cone(0.032, 0.0, 0.080, 3)
        .scale([0.55, 1.0, 1.15])
        .rotate_deg(Axis::X, 180.0)
        .translate(b.point_at([0.5, 0.820, 0.925]));
    m.try_add_solid(budget, beard, coat, Look::Flat);
}

/// Adds the small ears: flattened pointed cones from inside the head, sticking out sideways
/// and drooping at the tips.
fn ears(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    for (x, turn) in [(0.38f32, 118.0f32), (0.62, -118.0)] {
        let ear = Solid::cone(0.028, 0.0, 0.080, 3)
            .scale([1.0, 1.0, 0.45])
            .rotate_deg(Axis::Z, turn)
            .translate(b.point_at([x, 0.880, 0.800]));
        m.try_add_solid(budget, ear, coat, Look::Flat);
    }
}

/// Adds the short upturned tail: a flattened cone from the rump pointing up and back, its tip
/// reaching the tail end of the box.
fn tail(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let tail = Solid::cone(0.024, 0.0, 0.090, 3)
        .scale([0.7, 1.0, 1.0])
        .rotate_deg(Axis::X, -35.0)
        .translate(b.point_at([0.5, 0.645, 0.070]));
    m.try_add_solid(budget, tail, coat, Look::Gouraud);
}

/// Adds the four dark hooves: small cones flaring from the floor around each foot, their apexes
/// buried inside the leg above.
fn hooves(b: Box3, budget: &mut Budget, m: &mut Model) {
    for (x, fore) in LEGS {
        let z = if fore { 0.54 } else { 0.16 };
        let hoof = Solid::cone(0.032, 0.0, 0.090, 3)
            .scale([0.95, 1.0, 1.25])
            .translate(b.point_at([x, 0.0, z]));
        m.try_add_solid(budget, hoof, DARK, Look::Flat);
    }
}
