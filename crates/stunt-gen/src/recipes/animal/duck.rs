//! The duck: a lofted body, neck and head, folded wings, a dark cap, a flat bill and an
//! upturned tail.

use crate::parts::limb::{Section, limb, s};
use crate::prelude::*;
use crate::solid::SideShading;

/// The body's white.
pub(super) const DOWN: Colour = swatch::WHITE;
/// The bill's yellow.
pub(super) const BILL: Colour = swatch::YELLOW;
/// The folded wings' grey-green.
pub(super) const WING: Colour = swatch::OLIVE_DRAB;
/// The cap, wing tips and eyes.
const DARK: Colour = swatch::BLACK;
/// The breast patch.
const BREAST: Colour = swatch::DARK_WOOD;

/// Adds `solid` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour, look: Look) {
    let mut child = Model::new();
    child.add(solid, colour, look);
    m.try_add(budget, child);
}

/// The closed loft through four-cornered `rings` of box shares.
fn wedge(b: Box3, rings: [[[f32; 3]; 4]; 2]) -> Solid {
    let rings = rings.map(|ring| ring.map(|p| b.point_at(p)).to_vec());
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default()
}

/// Builds the duck into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let h = b.height();
    let sec = |z, y, half_x, half: f32| -> Section { s(z, y, half_x, half * h) };
    let body = limb(
        b,
        0.5,
        8,
        &[
            sec(0.09, 0.42, 0.10, 0.08),
            sec(0.17, 0.36, 0.30, 0.21),
            sec(0.31, 0.30, 0.45, 0.29),
            sec(0.46, 0.29, 0.50, 0.30),
            sec(0.60, 0.31, 0.45, 0.29),
            sec(0.72, 0.36, 0.32, 0.25),
            sec(0.80, 0.41, 0.14, 0.14),
        ],
    );
    add(m, budget, body, DOWN, Look::Flat);
    let neck = limb(
        b,
        0.5,
        6,
        &[
            sec(0.680, 0.43, 0.22, 0.17),
            sec(0.750, 0.66, 0.15, 0.11),
            sec(0.775, 0.82, 0.16, 0.11),
        ],
    );
    add(m, budget, neck, DOWN, Look::Flat);
    let head = limb(
        b,
        0.5,
        6,
        &[
            sec(0.720, 0.850, 0.14, 0.095),
            sec(0.795, 0.855, 0.24, 0.135),
            sec(0.875, 0.825, 0.15, 0.090),
        ],
    );
    add(m, budget, head, DOWN, Look::Flat);
    for x in [0.11f32, 0.89] {
        let wing = limb(
            b,
            x,
            6,
            &[
                sec(0.14, 0.46, 0.035, 0.045),
                sec(0.30, 0.44, 0.095, 0.150),
                sec(0.54, 0.41, 0.105, 0.175),
                sec(0.69, 0.40, 0.050, 0.085),
            ],
        );
        add(m, budget, wing, WING, Look::Flat);
    }
    let cap = limb(
        b,
        0.5,
        6,
        &[
            sec(0.715, 0.925, 0.11, 0.050),
            sec(0.795, 0.940, 0.175, 0.062),
            sec(0.872, 0.895, 0.12, 0.045),
        ],
    );
    add(m, budget, cap, DARK, Look::Flat);
    bill(b, budget, m);
    let tail = wedge(
        b,
        [
            [
                [0.28, 0.36, 0.17],
                [0.72, 0.36, 0.17],
                [0.66, 0.54, 0.19],
                [0.34, 0.54, 0.19],
            ],
            [
                [0.43, 0.70, 0.00],
                [0.57, 0.70, 0.00],
                [0.57, 0.73, 0.015],
                [0.43, 0.73, 0.015],
            ],
        ],
    );
    add(m, budget, tail, DOWN, Look::Flat);
    let mut tips = Model::new();
    for x in [0.11f32, 0.89] {
        let inward = if x < 0.5 { 0.14 } else { -0.14 };
        tips.add(
            wedge(
                b,
                [
                    [
                        [x - 0.045, 0.45, 0.19],
                        [x, 0.40, 0.19],
                        [x + 0.045, 0.45, 0.19],
                        [x, 0.53, 0.19],
                    ],
                    [
                        [x + inward - 0.008, 0.565, 0.035],
                        [x + inward, 0.555, 0.035],
                        [x + inward + 0.008, 0.565, 0.035],
                        [x + inward, 0.575, 0.035],
                    ],
                ],
            ),
            DARK,
            Look::Flat,
        );
    }
    m.try_add(budget, tips);
    // Eight-sided like the body and a little outside it, so it meets the white in a clean ring.
    let breast = limb(
        b,
        0.5,
        8,
        &[
            sec(0.700, 0.343, 0.362, 0.277),
            sec(0.765, 0.366, 0.285, 0.232),
            sec(0.822, 0.398, 0.140, 0.142),
        ],
    );
    add(m, budget, breast, BREAST, Look::Flat);
    let mut eyes = Model::new();
    for (inner, outer) in [(0.34f32, 0.265f32), (0.66, 0.735)] {
        let square = |x: f32, half: f32| {
            [
                [x, 0.855 - half, 0.825 - half * 0.6],
                [x, 0.855, 0.825 - half * 1.1],
                [x, 0.855 + half, 0.825 - half * 0.6],
                [x, 0.855, 0.825 + half * 0.4],
            ]
        };
        eyes.add(
            wedge(b, [square(inner, 0.040), square(outer, 0.018)]),
            DARK,
            Look::Flat,
        );
    }
    m.try_add(budget, eyes);
}

/// Adds the flat spoon of a bill.
fn bill(b: Box3, budget: &mut Budget, m: &mut Model) {
    let outline = [
        [0.39, 0.855],
        [0.61, 0.855],
        [0.62, 0.925],
        [0.66, 0.975],
        [0.58, 1.000],
        [0.42, 1.000],
        [0.34, 0.975],
        [0.38, 0.925],
    ]
    .map(|[x, z]| {
        let p = b.point_at([x, 0.0, z]);
        [p[0], p[2]]
    });
    let span = b.point_at([0.0, 0.765, 0.0])[1]..b.point_at([0.0, 0.825, 0.0])[1];
    if let Some(bill) = Profile::poly(&outline)
        .ok()
        .and_then(|p| Solid::extrude(&p, Axis::Y, span, Caps::Both).ok())
    {
        add(m, budget, bill, BILL, Look::Flat);
    }
}
