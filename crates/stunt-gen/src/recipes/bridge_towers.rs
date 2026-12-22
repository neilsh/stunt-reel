//! Bridge towers and the viaduct for `bridge` (#2338).
//!
//! All three build in the final box orientation: the A-frame pylon and the tower wall are long in
//! `x` with their faces across `z`, so a road passes through them along `z`, and the viaduct
//! section runs along `z`, a deck on thin posts and splayed braces along both edges.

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
/// The viaduct's dark grey posts and braces.
const STRUT_GREY: Colour = Colour::hex(0x6a_60_5e);
/// The viaduct's darker deck.
const DECK_GREY: Colour = Colour::hex(0x56_50_50);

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

/// A viaduct section: a thin deck on posts of uneven depth along both edges, with a brace
/// splayed from each end of a middle strut down to the foot of the longest post on its side.
pub(super) fn viaduct(b: Box3, budget: &mut Budget, m: &mut Model) {
    const DECK_Y: f32 = 0.91;
    const STRUT_Y: f32 = 0.74;
    // The posts of one half as (z share, foot height share), longest first.
    const POSTS: [[f32; 2]; 4] = [[0.15, 0.0], [0.26, 0.24], [0.025, 0.46], [0.37, 0.58]];
    // Half the width of a post along the deck and across it.
    const HALF: [f32; 2] = [0.020, 0.028];
    add_box(m, budget, b, [0.0, DECK_Y, 0.0], [1.0, 1.0, 1.0], DECK_GREY);
    let width = b.width();
    for [z, foot] in POSTS {
        for z in [z, 1.0 - z] {
            for x in [HALF[1], 1.0 - HALF[1]] {
                add_box(
                    m,
                    budget,
                    b,
                    [x - HALF[1], foot, z - HALF[0]],
                    [x + HALF[1], DECK_Y, z + HALF[0]],
                    STRUT_GREY,
                );
            }
        }
    }
    for x in [0.04, 0.96] {
        let mut member = |from: [f32; 2], to: [f32; 2]| {
            let piece = strut(
                b.point_at([x, from[1], from[0]]),
                b.point_at([x, to[1], to[0]]),
                width * 0.04,
                STRUT_GREY,
            );
            m.try_add(budget, piece);
        };
        member([0.40, STRUT_Y], [0.19, 0.03]);
        member([0.60, STRUT_Y], [0.81, 0.03]);
        member([0.40, STRUT_Y], [0.60, STRUT_Y]);
    }
}
