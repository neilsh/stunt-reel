//! Bridge towers and the viaduct for `bridge` (#2338).
//!
//! All three build in the final box orientation: the A-frame pylon and the tower wall are long in
//! `x` with their faces across `z`, so a road passes through them along `z`, and the viaduct
//! section runs along `z` with half arches at its ends, so sections placed end to end join into
//! whole arches.

use core::f32::consts::{FRAC_PI_2, PI};

use crate::parts::arcade::{Arcade, Head, arcade};
use crate::parts::cable::strut;
use crate::prelude::*;

// Per-prop likeness colours, by eye; no role names them.

/// The pylon's warm light-grey concrete.
const PYLON: Colour = Colour::hex(0xb8_b0_ac);
/// The tower wall's olive stone.
const OLIVE_STONE: Colour = Colour::hex(0x6a_6a_3a);
/// The tower wall's darker buttresses.
const OLIVE_BASE: Colour = Colour::hex(0x5e_5e_34);
/// The tower wall's dark cap band.
const OLIVE_CAP: Colour = Colour::hex(0x4a_4a_2a);
/// The viaduct's warm grey stone.
const STONE: Colour = Colour::hex(0x9c_94_90);
/// The viaduct's darker plinths and coping.
const STONE_DARK: Colour = Colour::hex(0x7e_76_74);

/// Adds `solid` in `colour`, flat-shaded, to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    let mut child = Model::new();
    child.add(solid, colour, Look::Flat);
    m.try_add(budget, child);
}

/// Adds a closed box over the shares `lo` to `hi` of `b` when `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, b: Box3, lo: [f32; 3], hi: [f32; 3], c: Colour) {
    if let Ok(piece) = Box3::try_new(b.point_at(lo), b.point_at(hi)) {
        add(m, budget, Solid::box_(piece), c);
    }
}

/// An A-frame pylon: two legs leaning in to a top crossbeam and a mid crossbeam, with a road
/// stub through it when `deck` and four stay cables from its head when `stays`.
pub(super) fn pylon_frame(b: Box3, deck: bool, stays: bool, budget: &mut Budget, m: &mut Model) {
    const BEAM_Y: f32 = 0.42;
    const HEAD_Y: f32 = 0.95;
    let width = b.width();
    for [foot, head] in [[0.08, 0.40], [0.92, 0.60]] {
        let leg = strut(
            b.point_at([foot, 0.0, 0.5]),
            b.point_at([head, HEAD_Y, 0.5]),
            width * 0.032,
            PYLON,
        );
        m.try_add(budget, leg);
    }
    add_box(m, budget, b, [0.35, 0.92, 0.38], [0.65, 1.0, 0.62], PYLON);
    // The legs' x share at the mid crossbeam's height.
    let inner = 0.08 + (0.40 - 0.08) * BEAM_Y / HEAD_Y;
    let beam = strut(
        b.point_at([inner, BEAM_Y - 0.035, 0.5]),
        b.point_at([1.0 - inner, BEAM_Y - 0.035, 0.5]),
        width * 0.018,
        PYLON,
    );
    m.try_add(budget, beam);
    if deck {
        add_box(
            m,
            budget,
            b,
            [0.20, BEAM_Y - 0.02, 0.0],
            [0.80, BEAM_Y + 0.02, 1.0],
            swatch::ROAD,
        );
        add_box(
            m,
            budget,
            b,
            [0.48, BEAM_Y + 0.02, 0.02],
            [0.52, BEAM_Y + 0.025, 0.98],
            swatch::WALL,
        );
    }
    if stays {
        let from = b.point_at([0.5, 0.95, 0.5]);
        for [x, z] in [[0.30, 0.0], [0.70, 0.0], [0.30, 1.0], [0.70, 1.0]] {
            let cable = strut(
                from,
                b.point_at([x, BEAM_Y + 0.02, z]),
                width * 0.005,
                swatch::CHROME,
            );
            m.try_add(budget, cable);
        }
    }
}

/// A tower wall with two pointed openings high up, stepped buttresses on both faces and a dark
/// cap band.
pub(super) fn tower_wall(b: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let spec = Arcade {
        openings: 2,
        opening_share: 0.62,
        spring: 0.80,
        head: Head::Pointed,
        sill: 0.55,
    };
    if let Ok(wall) = Box3::try_new(
        b.point_at([0.06, 0.0, 0.25]),
        b.point_at([0.94, 0.96, 0.75]),
    ) {
        let pierced = arcade(wall, Axis::X, spec, detail, OLIVE_STONE);
        if pierced.tris() == 0 || !m.try_add(budget, pierced) {
            add(m, budget, Solid::box_(wall), OLIVE_STONE);
        }
    }
    add_box(
        m,
        budget,
        b,
        [0.04, 0.96, 0.20],
        [0.96, 1.0, 0.80],
        OLIVE_CAP,
    );
    for [z0, z1] in [[0.0, 0.25], [0.75, 1.0]] {
        add_box(m, budget, b, [0.0, 0.0, z0], [1.0, 0.24, z1], OLIVE_BASE);
    }
    for [z0, z1] in [[0.12, 0.25], [0.75, 0.88]] {
        add_box(m, budget, b, [0.02, 0.24, z0], [0.98, 0.46, z1], OLIVE_BASE);
    }
}

/// The points of an elliptic arc about `centre` (`z`, `y` shares) with radii `radii`, from angle
/// `from` to angle `to` in `chords` steps.
fn arc(centre: [f32; 2], radii: [f32; 2], from: f32, to: f32, chords: u16) -> Vec<[f32; 2]> {
    (0..=chords)
        .map(|k| {
            let a = from + (to - from) * f32::from(k) / f32::from(chords);
            [
                centre[0] + radii[0] * a.cos(),
                centre[1] + radii[1] * a.sin(),
            ]
        })
        .collect()
}

/// A viaduct section: a deck on two piers with an elliptic arch between them and a half arch
/// beyond each, parapets along both sides.
pub(super) fn viaduct(b: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    const DECK_Y: f32 = 0.84;
    const SPRING: f32 = 0.34;
    const PIERS: [[f32; 2]; 2] = [[0.17, 0.29], [0.71, 0.83]];
    let chords = u16::try_from((detail.facets / 2).max(2)).unwrap_or(2);
    let [[a0, a1], [c0, c1]] = PIERS;
    // The side elevation as (z, y) shares: under the deck, the left half arch, a pier, the
    // middle arch, a pier and the right half arch.
    let mut outline = vec![[0.0, DECK_Y]];
    outline.extend(arc([0.0, SPRING], [a0, 0.36], FRAC_PI_2, 0.0, chords));
    outline.extend([[a0, 0.0], [a1, 0.0]]);
    outline.extend(arc(
        [f32::midpoint(a1, c0), SPRING],
        [(c0 - a1) * 0.5, 0.42],
        PI,
        0.0,
        chords * 2,
    ));
    outline.extend([[c0, 0.0], [c1, 0.0]]);
    outline.extend(arc([1.0, SPRING], [1.0 - c1, 0.36], PI, FRAC_PI_2, chords));
    outline.push([1.0, DECK_Y]);

    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[z, y]| {
            let p = b.point_at([0.0, y, z]);
            [p[1], p[2]]
        })
        .collect();
    let span = b.point_at([0.08, 0.0, 0.0])[0]..b.point_at([0.92, 0.0, 0.0])[0];
    if let Ok(profile) = Profile::poly(&points)
        && let Ok(body) = Solid::extrude(&profile, Axis::X, span, Caps::Both)
    {
        add(m, budget, body, STONE);
    }
    add_box(
        m,
        budget,
        b,
        [0.0, DECK_Y, 0.0],
        [1.0, 0.91, 1.0],
        STONE_DARK,
    );
    // Pulled in a hair from the deck's edges, so the closed boxes share no edge.
    for [x0, x1] in [[0.004, 0.07], [0.93, 0.996]] {
        add_box(m, budget, b, [x0, 0.91, 0.002], [x1, 1.0, 0.998], STONE);
    }
    for [z0, z1] in PIERS {
        add_box(
            m,
            budget,
            b,
            [0.02, 0.0, z0 - 0.012],
            [0.98, 0.07, z1 + 0.012],
            STONE_DARK,
        );
    }
}
