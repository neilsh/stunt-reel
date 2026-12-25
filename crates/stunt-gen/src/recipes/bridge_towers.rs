//! Bridge towers and the viaduct for `bridge` (#2338).
//!
//! All three build in the final box orientation: the A-frame pylon and the tower wall are long in
//! `x` with their faces across `z`, so a road passes through them along `z`, and the viaduct
//! section runs along `z`, a deck on thin posts and an arched brace along both edges.

use crate::parts::cable::strut;
use crate::parts::mark::{On, mark, rect};
use crate::prelude::*;
use crate::recipes::bridge::{Feature, SEAT};
use crate::solid::taper_box;

// Per-prop likeness colours, by eye; no role names them.

/// The pylon's warm light-grey concrete.
const PYLON: Colour = Colour::hex(0xb8_b0_ac);
/// The tower wall's olive stone.
const OLIVE_STONE: Colour = Colour::hex(0x6a_6a_3a);
/// The tower wall's darker base.
const OLIVE_BASE: Colour = Colour::hex(0x5e_5e_34);
/// The tower wall's dark cap band.
const OLIVE_CAP: Colour = Colour::hex(0x4a_4a_2a);
/// The viaduct's dark grey posts and braces.
const STRUT_GREY: Colour = Colour::hex(0x6a_60_5e);
/// The viaduct's darker deck.
const DECK_GREY: Colour = Colour::hex(0x56_50_50);

/// Adds `solid` in `colour`, flat-shaded, to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    m.try_add_solid(budget, solid, colour, Look::Flat);
}

/// Adds a closed box over the shares `lo` to `hi` of `b` when `budget` can pay for it, and says
/// whether it did.
fn add_box(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    c: Colour,
) -> bool {
    m.try_add_box(budget, b.point_at(lo), b.point_at(hi), c)
}

/// Paints the pale centre strip between the width shares `x` on the deck top at height share
/// `top`, the deck's whole length.
fn paint_lane(m: &mut Model, budget: &mut Budget, b: Box3, top: f32, x: [f32; 2]) {
    mark(b, On::Top(top), 1e-4, &rect(x, [0.0, 1.0]), swatch::WALL).lay(m, budget);
}

/// A closed box between two level rectangles, each given as `x` and `z` shares of `b`, at the
/// height shares `y`; `None` when it has no volume.
fn taper(b: Box3, y: [f32; 2], low: [[f32; 2]; 2], high: [[f32; 2]; 2]) -> Option<Solid> {
    let unit = Box3::try_new([0.0; 3], [1.0; 3]).ok()?;
    (y[1] > y[0]).then(|| {
        Solid::box_(unit).map(|[u, t, w]| {
            let at = |axis: usize, s: f32| {
                let [low, high] = [low, high].map(|r| {
                    let [from, to] = r.get(axis).copied().unwrap_or_default();
                    from + (to - from) * s
                });
                low + (high - low) * t
            };
            b.point_at([at(0, u), y[0] + (y[1] - y[0]) * t, at(1, w)])
        })
    })
}

/// Adds a [`taper`] in `colour` when `budget` can pay for it.
fn add_taper(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    y: [f32; 2],
    [low, high]: [[[f32; 2]; 2]; 2],
    colour: Colour,
) {
    if let Some(solid) = taper(b, y, low, high) {
        add(m, budget, solid, colour);
    }
}

/// An A-frame pylon: two legs leaning in to a top crossbeam and a mid crossbeam, with a road
/// stub through it when `deck` and, when `stays`, a cable over each road edge from the top
/// crossbeam down to both ends of the box, where the next span's main cable starts.
pub(super) fn pylon_frame(b: Box3, deck: bool, stays: bool, budget: &mut Budget, m: &mut Model) {
    /// The road surface, level with the adjoining spans' decks.
    const ROAD_Y: f32 = 0.42;
    const DECK_BOTTOM: f32 = 0.385;
    /// The road's edges, as wide as the adjoining spans.
    const ROAD_X: [f32; 2] = [0.25, 0.75];
    const HEAD_Y: f32 = 0.95;
    /// The adjoining main cable's height at the ends of the box.
    const STAY_END_Y: f32 = 0.84;
    let width = b.width();
    for mirrored in [false, true] {
        let x = |lo: f32, hi: f32| {
            if mirrored {
                [1.0 - hi, 1.0 - lo]
            } else {
                [lo, hi]
            }
        };
        let foot = [x(0.0, 0.12), [0.38, 0.62]];
        let head = [x(0.29, 0.37), [0.43, 0.57]];
        add_taper(m, budget, b, [0.0, HEAD_Y], [foot, head], PYLON);
    }
    let soffit = [[0.23, 0.77], [0.41, 0.59]];
    let top = [[0.18, 0.82], [0.40, 0.60]];
    add_taper(m, budget, b, [0.92, 1.0], [soffit, top], PYLON);
    // Its ends run inside the legs and its top carries the deck.
    let (lo, hi) = ([0.18, DECK_BOTTOM - 0.035, 0.45], [0.82, DECK_BOTTOM, 0.55]);
    add_box(m, budget, b, lo, hi, PYLON);
    if deck {
        let (lo, hi) = (
            [ROAD_X[0], DECK_BOTTOM, 0.0],
            [ROAD_X[1], ROAD_Y - 0.003, 1.0],
        );
        if add_box(m, budget, b, lo, hi, swatch::ROAD) {
            paint_lane(m, budget, b, ROAD_Y - 0.003, [0.48, 0.52]);
        }
    }
    if stays {
        for x in ROAD_X {
            for z in [0.0, 1.0] {
                let from = b.point_at([x, HEAD_Y, 0.5]);
                let to = b.point_at([x, STAY_END_Y, z]);
                m.try_add(budget, strut(from, to, width * 0.005, swatch::CHROME));
            }
        }
        for x in ROAD_X {
            for z in [0.25, 0.75] {
                let from = b.point_at([x, f32::midpoint(HEAD_Y, STAY_END_Y), z]);
                let to = b.point_at([x, DECK_BOTTOM + 0.01, z]);
                m.try_add(budget, strut(from, to, width * 0.003, swatch::CHROME));
            }
        }
    }
}

/// A tower wall: a solid tapered base up to the road and the road over it. `opening` shapes what
/// stands on the base. `twin_arches` and `window`, named for the openings of the game's shapes,
/// draw two tapered edge piers carrying pyramid pinnacles, joined by a level tie beam, and
/// `twin_arches` adds a peaked pair of rafters and a king post over the tie. `notch` draws a
/// tapered horn at each end, closed by a top beam on a thin centre post carried down to the
/// road, forking into two knee braces under the beam.
/// All of them carry our own cornice blocks, a string course at deck height on their piers or
/// horns, and cutwater ribs on the base faces where it meets the water.
pub(super) fn tower_wall(b: Box3, opening: Feature, budget: &mut Budget, m: &mut Model) {
    /// The road surface, level with the adjoining spans' decks.
    const ROAD_Y: f32 = 0.50;
    const BASE_TOP: f32 = 0.49;
    let foot = [[0.0, 1.0], [0.0, 1.0]];
    let shelf = [[0.03, 0.97], [0.10, 0.90]];
    add_taper(m, budget, b, [0.0, BASE_TOP], [foot, shelf], OLIVE_BASE);
    if opening == Feature::Notch {
        for [low, high] in [[[0.03, 0.18], [0.03, 0.07]], [[0.82, 0.97], [0.93, 0.97]]] {
            let (low, high) = ([low, [0.14, 0.86]], [high, [0.25, 0.75]]);
            add_taper(
                m,
                budget,
                b,
                [BASE_TOP - 0.01, 1.0],
                [low, high],
                OLIVE_STONE,
            );
        }
        // A thin top beam joining the horn tips, on a thin centre post on the centre
        // line carried down into the road surface (0.50), its foot tucked a hair into
        // the road slab so the two solids overlap. The post forks under the beam into
        // two knee braces meeting its underside either side of the centre line.
        let (lo, hi) = ([0.02, 0.91, 0.40], [0.98, 0.98, 0.60]);
        add_box(m, budget, b, lo, hi, OLIVE_CAP);
        let (lo, hi) = ([0.475, BASE_TOP - 0.002, 0.44], [0.525, 0.805, 0.56]);
        add_box(m, budget, b, lo, hi, OLIVE_CAP);
        let fork = b.point_at([0.5, 0.79, 0.5]);
        for x in [0.36, 0.64] {
            let beam_end = b.point_at([x, 0.92, 0.5]);
            add(
                m,
                budget,
                Solid::beam(fork, beam_end, [0.0, 0.0, 1.0], b.width() * 0.022),
                OLIVE_CAP,
            );
        }
        // Our own detail on the horns, as on the opened walls' piers: a projecting
        // cornice block under the beam ends and a string block at deck height, both
        // proud of the horn faces yet inside the base shelf's projection.
        for ([cx0, cx1], [sx0, sx1]) in [([0.02, 0.11], [0.02, 0.19]), ([0.89, 0.98], [0.81, 0.98])]
        {
            let (lo, hi) = ([cx0, 0.895, 0.18], [cx1, 0.935, 0.82]);
            add_box(m, budget, b, lo, hi, OLIVE_CAP);
            let (lo, hi) = ([sx0, 0.515, 0.12], [sx1, 0.555, 0.88]);
            add_box(m, budget, b, lo, hi, OLIVE_CAP);
        }
    } else {
        // Two tapered edge piers from inside the base to about nine tenths of the height,
        // their inner faces vertical so the road between them stays clear, then a four-sided
        // pyramid pinnacle on each. The pinnacles' feet sit a hair inside the piers.
        for [low, high] in [
            [[[0.02, 0.155], [0.14, 0.86]], [[0.04, 0.155], [0.25, 0.75]]],
            [[[0.845, 0.98], [0.14, 0.86]], [[0.845, 0.96], [0.25, 0.75]]],
        ] {
            add_taper(
                m,
                budget,
                b,
                [BASE_TOP - 0.01, 0.90],
                [low, high],
                OLIVE_STONE,
            );
        }
        for [x0, x1] in [[0.04, 0.155], [0.845, 0.96]] {
            if let Ok(pinnacle) =
                Box3::try_new(b.point_at([x0, 0.89, 0.25]), b.point_at([x1, 1.0, 0.75]))
            {
                add(
                    m,
                    budget,
                    taper_box([0.5; 4], true).fit_box(pinnacle),
                    OLIVE_CAP,
                );
            }
        }
        // A level tie beam across between the piers, its ends tucked inside them, above the
        // clear road. Over it, two sloping rafters meet at the centre and a thin king post
        // rises from the tie to their meeting; the rafters' feet are tucked inside the piers.
        let (lo, hi) = ([0.08, 0.74, 0.32], [0.92, 0.79, 0.68]);
        add_box(m, budget, b, lo, hi, OLIVE_CAP);
        // The near walls roof the tie with the gable; the far one stops at the tie.
        if opening == Feature::TwinArches {
            let apex = b.point_at([0.5, 0.93, 0.5]);
            for x in [0.10, 0.90] {
                let foot = b.point_at([x, 0.77, 0.5]);
                add(
                    m,
                    budget,
                    Solid::beam(foot, apex, [0.0, 0.0, 1.0], b.width() * 0.022),
                    OLIVE_CAP,
                );
            }
            let (lo, hi) = ([0.487, 0.77, 0.44], [0.513, 0.925, 0.56]);
            add_box(m, budget, b, lo, hi, OLIVE_CAP);
        }
        // Our own detail on the edge piers only, so the opening is not crossed: a projecting
        // cornice block below each pinnacle and a string course at deck height, both proud
        // of the pier faces yet inside the box.
        for &[x0, x1] in &[[0.025, 0.162], [0.838, 0.975]] {
            let (lo, hi) = ([x0, 0.845, 0.20], [x1, 0.885, 0.80]);
            add_box(m, budget, b, lo, hi, OLIVE_CAP);
            let (lo, hi) = ([x0, 0.515, 0.12], [x1, 0.555, 0.88]);
            add_box(m, budget, b, lo, hi, OLIVE_CAP);
        }
    }
    // Cutwater ribs on the base's two long faces, on every opening: centred tapers
    // that stand proud of the sloping face as it falls back, narrowing upward
    // inside the footprint.
    add_taper(
        m,
        budget,
        b,
        [0.03, 0.40],
        [[[0.41, 0.59], [0.90, 1.0]], [[0.475, 0.525], [0.88, 0.95]]],
        OLIVE_CAP,
    );
    add_taper(
        m,
        budget,
        b,
        [0.03, 0.40],
        [[[0.41, 0.59], [0.0, 0.10]], [[0.475, 0.525], [0.05, 0.12]]],
        OLIVE_CAP,
    );
    let (lo, hi) = ([0.13, BASE_TOP - 0.005, 0.0], [0.87, ROAD_Y - 0.003, 1.0]);
    if add_box(m, budget, b, lo, hi, swatch::ROAD) {
        paint_lane(m, budget, b, ROAD_Y - 0.003, [0.473, 0.527]);
    }
}

/// A viaduct section: a thin deck with a centre line on posts of uneven depth along both edges,
/// with one flat brace a side arching from foot to foot of its longest posts. Our own detail:
/// light stone pier caps on the longest posts, a contrasting stone band under both deck edges,
/// and a low parapet rail with posts along the deck top edges.
pub(super) fn viaduct(b: Box3, budget: &mut Budget, m: &mut Model) {
    const DECK_Y: f32 = 0.955;
    const DECK_TOP: f32 = 0.99;
    // The posts of one half as (z share, foot height share), longest first; the
    // inner two end inside the brace.
    const POSTS: [[f32; 2]; 4] = [[0.15, 0.0], [0.26, 0.335], [0.025, 0.46], [0.37, 0.67]];
    // Half the width of a post along the deck and across it.
    const HALF: [f32; 2] = [0.025, 0.028];
    // The brace's outline as (y, z) shares, its feet inside the longest posts.
    const BRACE: [[f32; 2]; 8] = [
        [0.0, 0.130],
        [0.0, 0.170],
        [0.70, 0.405],
        [0.70, 0.595],
        [0.0, 0.830],
        [0.0, 0.870],
        [0.81, 0.610],
        [0.81, 0.390],
    ];
    let (lo, hi) = ([0.0, DECK_Y, 0.0], [1.0, DECK_TOP, 1.0]);
    let deck = add_box(m, budget, b, lo, hi, DECK_GREY);
    // Pieces of another colour than the deck stand a hair inside its sides, and the grey stone
    // a hair behind the dark grey, so no two colours show in one plane.
    let [iron, stone] = [SEAT / 2.0, SEAT].map(|d| d / b.width());
    for [z, foot] in POSTS {
        for z in [z, 1.0 - z] {
            for x in [HALF[1] + iron, 1.0 - HALF[1] - iron] {
                let lo = [x - HALF[1], foot, z - HALF[0]];
                let hi = [x + HALF[1], DECK_Y, z + HALF[0]];
                add_box(m, budget, b, lo, hi, STRUT_GREY);
            }
        }
    }
    for x in [0.008, 0.952] {
        if let Some(brace) = Solid::plate(b, Axis::X, &BRACE, [x, x + 0.040]) {
            add(m, budget, brace, STRUT_GREY);
        }
    }
    if deck {
        paint_lane(m, budget, b, DECK_TOP, [0.48, 0.52]);
    }
    // Pier caps on the longest posts (foot at the ground), wider than the post and the
    // stone band in `x`, sitting between the brace head and the deck underside.
    for z in [0.15, 0.85] {
        for [x0, x1] in [[stone, 0.095], [0.905, 1.0 - stone]] {
            let (lo, hi) = ([x0, 0.885, z - 0.06], [x1, DECK_Y + 0.005, z + 0.06]);
            add_box(m, budget, b, lo, hi, swatch::GREY);
        }
    }
    // A contrasting stone band under both deck edges, the full length. Each new piece
    // overlaps its neighbour a hair, so no two solids share an edge endpoint pair.
    for [x0, x1] in [[stone, 0.045], [0.955, 1.0 - stone]] {
        let (lo, hi) = ([x0, 0.915, 0.002], [x1, DECK_Y + 0.004, 0.998]);
        add_box(m, budget, b, lo, hi, swatch::GREY);
    }
    // A low parapet along the deck top edges: a rail flush with its top, with short
    // posts standing slightly wider at intervals; both stay inside the box.
    for [x0, x1] in [[iron, 0.04], [0.96, 1.0 - iron]] {
        let (lo, hi) = ([x0, DECK_TOP - 0.004, 0.002], [x1, 1.0, 0.998]);
        add_box(m, budget, b, lo, hi, STRUT_GREY);
    }
    for z in [0.125, 0.375, 0.625, 0.875] {
        for [x0, x1] in [[iron, 0.055], [0.945, 1.0 - iron]] {
            let (lo, hi) = ([x0, DECK_TOP - 0.004, z - 0.02], [x1, 1.0, z + 0.02]);
            add_box(m, budget, b, lo, hi, STRUT_GREY);
        }
    }
}
