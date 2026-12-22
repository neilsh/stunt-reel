//! The horse: barrel, legs, neck and head lofted through oval sections, then ears and tail, and
//! as the budget allows a mane, hooves, muzzle, eyes and blaze.

use crate::prelude::*;
use crate::solid::{SideShading, unit};

/// The bay coat, warm enough to take the island palette's wood anchors.
pub(super) const COAT: Colour = Colour::rgb(132, 84, 52);
/// The dark mane and tail.
pub(super) const HAIR: Colour = swatch::BLACK;
/// The hooves and eyes.
pub(super) const HOOF: Colour = swatch::BLACK;

/// One section of a limb or body: the shares along and up of its centre, its half width as a
/// share of the box width, and its half depth in metres, measured square to the run of sections.
#[derive(Clone, Copy)]
struct Section {
    z: f32,
    y: f32,
    half_x: f32,
    half: f32,
}

/// A [`Section`] in brief.
const fn s(z: f32, y: f32, half_x: f32, half: f32) -> Section {
    Section { z, y, half_x, half }
}

/// The centre of section `k` at the share `x` across, and the unit normal, up the face, square
/// to the line between its neighbours.
fn frame(b: Box3, x: f32, sections: &[Section], k: usize) -> Option<([f32; 3], [f32; 3])> {
    let centre = |c: &Section| b.point_at([x, c.y, c.z]);
    let last = sections.len().saturating_sub(1);
    let before = centre(sections.get(k.saturating_sub(1))?);
    let after = centre(sections.get((k + 1).min(last))?);
    let run = unit([0.0, after[1] - before[1], after[2] - before[2]]);
    Some((centre(sections.get(k)?), [0.0, run[2], -run[1]]))
}

/// The loft of `sides`-cornered ovals through `sections`, centred at the share `x` across, each
/// oval square to the line between its neighbours.
fn limb(b: Box3, x: f32, sides: usize, sections: &[Section]) -> Solid {
    let rings: Vec<Vec<[f32; 3]>> = sections
        .iter()
        .enumerate()
        .filter_map(|(k, here)| {
            let (c, normal) = frame(b, x, sections, k)?;
            Some(
                (0..sides)
                    .map(|i| {
                        let (sin, cos) =
                            (std::f32::consts::TAU * i as f32 / sides as f32).sin_cos();
                        [
                            c[0] + cos * here.half_x * b.width(),
                            c[1] + sin * here.half * normal[1],
                            c[2] + sin * here.half * normal[2],
                        ]
                    })
                    .collect(),
            )
        })
        .collect();
    Solid::loft(&rings, Caps::Both, SideShading::Smooth).unwrap_or_default()
}

/// Adds `solid` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour, look: Look) {
    let mut child = Model::new();
    child.add(solid, colour, look);
    m.try_add(budget, child);
}

/// The head's sections, poll to nose.
const HEAD: [Section; 4] = [
    s(0.785, 0.900, 0.15, 0.062),
    s(0.850, 0.880, 0.20, 0.085),
    s(0.925, 0.820, 0.13, 0.055),
    s(0.980, 0.775, 0.11, 0.045),
];

/// Where the four legs stand across, and whether each is a fore leg.
const LEGS: [(f32, bool); 4] = [(0.27, true), (0.73, true), (0.27, false), (0.73, false)];

/// Builds the horse into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let body = limb(
        b,
        0.5,
        8,
        &[
            s(0.10, 0.625, 0.22, 0.075),
            s(0.16, 0.620, 0.40, 0.140),
            s(0.27, 0.605, 0.37, 0.130),
            s(0.37, 0.575, 0.45, 0.145),
            s(0.47, 0.575, 0.50, 0.155),
            s(0.58, 0.590, 0.44, 0.165),
            s(0.66, 0.610, 0.24, 0.080),
        ],
    );
    add(m, budget, body, COAT, Look::Gouraud);
    for (x, fore) in LEGS {
        let sections = if fore {
            [
                s(0.610, 0.52, 0.13, 0.075),
                s(0.615, 0.36, 0.09, 0.045),
                s(0.622, 0.24, 0.085, 0.036),
                s(0.610, 0.12, 0.065, 0.024),
                s(0.620, 0.055, 0.075, 0.024),
            ]
        } else {
            [
                s(0.180, 0.55, 0.15, 0.140),
                s(0.165, 0.42, 0.12, 0.085),
                s(0.125, 0.28, 0.085, 0.042),
                s(0.150, 0.10, 0.065, 0.024),
                s(0.162, 0.055, 0.075, 0.024),
            ]
        };
        add(m, budget, limb(b, x, 6, &sections), COAT, Look::Gouraud);
    }
    let neck = limb(
        b,
        0.5,
        6,
        &[
            s(0.615, 0.630, 0.26, 0.140),
            s(0.690, 0.735, 0.18, 0.115),
            s(0.750, 0.830, 0.14, 0.085),
            s(0.805, 0.895, 0.13, 0.068),
        ],
    );
    add(m, budget, neck, COAT, Look::Gouraud);
    add(m, budget, limb(b, 0.5, 6, &HEAD), COAT, Look::Gouraud);
    let mut ears = Model::new();
    let base = b.point_at([0.0, 0.925, 0.0])[1];
    for x in [0.40f32, 0.60] {
        let at = b.point_at([x, 0.0, 0.810]);
        let height = b.point_at([0.0, 1.0, 0.0])[1] - base;
        ears.add(
            Solid::cone(0.11 * b.width(), 0.0, height, 3).translate([at[0], base, at[2]]),
            COAT,
            Look::Flat,
        );
    }
    m.try_add(budget, ears);
    let tail = limb(
        b,
        0.5,
        5,
        &[
            s(0.110, 0.685, 0.07, 0.030),
            s(0.042, 0.540, 0.13, 0.058),
            s(0.012, 0.250, 0.03, 0.016),
        ],
    );
    add(m, budget, tail, HAIR, Look::Gouraud);
    mane(b, budget, m);
    hooves(b, budget, m);
    face(b, budget, m);
}

/// Adds the crest of hair along the top of the neck.
fn mane(b: Box3, budget: &mut Budget, m: &mut Model) {
    let outline = [
        [0.720, 0.615],
        [0.850, 0.650],
        [0.940, 0.720],
        [0.985, 0.792],
        [0.940, 0.805],
        [0.860, 0.728],
        [0.730, 0.665],
    ]
    .map(|[y, z]| {
        let p = b.point_at([0.0, y, z]);
        [p[1], p[2]]
    });
    let span = b.point_at([0.46, 0.0, 0.0])[0]..b.point_at([0.54, 0.0, 0.0])[0];
    let crest = Profile::poly(&outline)
        .ok()
        .and_then(|p| Solid::extrude(&p, Axis::X, span, Caps::Both).ok());
    if let Some(crest) = crest {
        add(m, budget, crest, HAIR, Look::Flat);
    }
}

/// Adds the four hooves, six-sided and flaring to the floor.
fn hooves(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut hooves = Model::new();
    for (x, fore) in LEGS {
        let z = if fore { 0.622 } else { 0.164 };
        let ring = |y: f32, half: f32| {
            let c = b.point_at([x, y, z]);
            (0..6)
                .map(|i| {
                    let (sin, cos) = (std::f32::consts::TAU * i as f32 / 6.0).sin_cos();
                    let r = half * b.width();
                    [c[0] + cos * r, c[1], c[2] + sin * r]
                })
                .collect::<Vec<_>>()
        };
        let rings = [ring(0.0, 0.17), ring(0.07, 0.11)];
        hooves.add(
            Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default(),
            HOOF,
            Look::Flat,
        );
    }
    m.try_add(budget, hooves);
}

/// Adds the muzzle, the eyes and the white blaze.
fn face(b: Box3, budget: &mut Budget, m: &mut Model) {
    let muzzle = limb(
        b,
        0.5,
        6,
        &[s(0.945, 0.805, 0.15, 0.062), s(0.995, 0.765, 0.125, 0.052)],
    );
    add(m, budget, muzzle, HAIR, Look::Flat);
    let mut eyes = Model::new();
    for (x, turn) in [(0.34f32, 90.0f32), (0.66, -90.0)] {
        eyes.add(
            Solid::cone(0.018, 0.0, 0.08 * b.width(), 4)
                .rotate_deg(Axis::Z, turn)
                .translate(b.point_at([x, 0.905, 0.852])),
            HOOF,
            Look::Flat,
        );
    }
    m.try_add(budget, eyes);
    // Follows the face from section to section; each length is a little thinner than the one
    // before, so the joints share no edge.
    let along: Vec<[f32; 3]> = (0..3)
        .filter_map(|k| {
            let (c, normal) = frame(b, 0.5, &HEAD, k)?;
            let half = HEAD.get(k)?.half;
            Some([c[0], c[1] + half * normal[1], c[2] + half * normal[2]])
        })
        .collect();
    let mut blaze = Model::new();
    for (pair, half) in along.windows(2).zip([0.013f32, 0.012]) {
        let &[from, to] = pair else {
            continue;
        };
        blaze.add(
            Solid::beam(from, to, [1.0, 0.0, 0.0], half),
            swatch::WHITE,
            Look::Flat,
        );
    }
    m.try_add(budget, blaze);
}
