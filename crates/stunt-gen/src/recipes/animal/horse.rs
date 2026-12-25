//! The horse: barrel, legs, neck and head lofted through oval sections, then ears and tail, and
//! as the budget allows a mane, hooves, muzzle, eyes and blaze.

use crate::parts::limb::{Section, frame, limb, s};
use crate::parts::mark::rect;
use crate::prelude::*;
use crate::solid::SideShading;

/// The bay coat of a row that names none, warm enough to take the island palette's wood anchors.
pub(super) const COAT: Colour = Colour::rgb(132, 84, 52);
/// The dark mane and tail.
pub(super) const HAIR: Colour = swatch::BLACK;
/// The hooves and eyes.
pub(super) const HOOF: Colour = swatch::BLACK;

/// The head's sections, poll to nose.
const HEAD: [Section; 4] = [
    s(0.785, 0.900, 0.15, 0.062),
    s(0.850, 0.880, 0.20, 0.085),
    s(0.925, 0.820, 0.13, 0.055),
    s(0.980, 0.775, 0.11, 0.045),
];

/// Where the four legs stand across, and whether each is a fore leg.
const LEGS: [(f32, bool); 4] = [(0.27, true), (0.73, true), (0.27, false), (0.73, false)];

/// The triangles the full barrel, legs, neck and head take; a smaller budget draws them coarse.
const FULL_FRAME: u32 = 420;

/// Builds the horse in `coat` into `m`, in budget order.
pub(super) fn build(b: Box3, coat: Colour, budget: &mut Budget, m: &mut Model) {
    let coarse = budget.left() < FULL_FRAME;
    // A coarse part keeps its first, middle and last sections and has four corners round.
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
    let body = part(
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
    m.try_add_solid(budget, body, coat, Look::Gouraud);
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
        m.try_add_solid(budget, part(x, 6, &sections), coat, Look::Gouraud);
    }
    let neck = part(
        0.5,
        6,
        &[
            s(0.615, 0.630, 0.26, 0.140),
            s(0.690, 0.735, 0.18, 0.115),
            s(0.750, 0.830, 0.14, 0.085),
            s(0.805, 0.895, 0.13, 0.068),
        ],
    );
    m.try_add_solid(budget, neck, coat, Look::Gouraud);
    // The head with its blaze painted on: the mane is not in this model yet, so the
    // blaze cannot paint it.
    let mut head = Model::new();
    head.add(part(0.5, 6, &HEAD), coat, Look::Gouraud);
    blaze(b, coarse, &mut head);
    m.try_add(budget, head);
    let mut ears = Model::new();
    let base = b.point_at([0.0, 0.925, 0.0])[1];
    for x in [0.40f32, 0.60] {
        let at = b.point_at([x, 0.0, 0.810]);
        let height = b.point_at([0.0, 1.0, 0.0])[1] - base;
        ears.add(
            Solid::cone(0.11 * b.width(), 0.0, height, 3).translate([at[0], base, at[2]]),
            coat,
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
    m.try_add_solid(budget, tail, HAIR, Look::Gouraud);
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
    ];
    let crest = Solid::plate(b, Axis::X, &outline, [0.46, 0.54]);
    if let Some(crest) = crest {
        m.try_add_solid(budget, crest, HAIR, Look::Flat);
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

/// Paints the white blaze on the head in `m`, one strip per pair of sections.
fn blaze(b: Box3, coarse: bool, m: &mut Model) {
    // The sections the head was lofted through, coarse or full.
    let kept: Vec<Section> = if coarse {
        [0, 2, 3]
            .iter()
            .filter_map(|&k| HEAD.get(k).copied())
            .collect()
    } else {
        HEAD.to_vec()
    };
    let count = if coarse { 2 } else { 3 };
    // Follows the face from section to section; each strip is a little thinner than the one
    // before, so the joints share no edge.
    let along: Vec<[f32; 3]> = (0..count)
        .filter_map(|k| {
            let (c, normal) = frame(b, 0.5, &kept, k)?;
            let half = kept.get(k)?.half;
            Some([c[0], c[1] + half * normal[1], c[2] + half * normal[2]])
        })
        .collect();
    for (pair, half) in along.windows(2).zip([0.013f32, 0.012]) {
        let &[from, to] = pair else {
            continue;
        };
        let frame = FaceFrame {
            o: [from[0] - half, from[1], from[2]],
            u: [to[0] - from[0], to[1] - from[1], to[2] - from[2]],
            v: [2.0 * half, 0.0, 0.0],
        };
        m.try_decal(
            &mut Budget(u32::MAX),
            &frame,
            0.025,
            &rect([0.0, 1.0], [0.0, 1.0]),
            swatch::WHITE,
        );
    }
}

/// Adds the muzzle and the eyes.
fn face(b: Box3, budget: &mut Budget, m: &mut Model) {
    let muzzle = limb(
        b,
        0.5,
        6,
        &[s(0.945, 0.805, 0.15, 0.062), s(0.995, 0.765, 0.125, 0.052)],
    );
    m.try_add_solid(budget, muzzle, HAIR, Look::Flat);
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
}
