//! The skyline landmarks: the Empire State Building, the Chrysler Building, Big Ben, the Eiffel
//! Tower and Los Angeles City Hall.

use crate::parts::bands::{Patch, paint, stripes};
use crate::parts::cable::strut;
use crate::prelude::*;

use super::{add, add_box, part, upright};

/// A tier of a stepped tower: its height shares `y`, and its `x` and `z` shares of the box.
type Tier = ([f32; 2], [f32; 2], [f32; 2]);

/// Adds `tier` of `b` as a box with `n` vertical piers of `dark` on `light` down its four walls
/// (none for `n == 0`), when `budget` can pay; its roof is `light` darkened.
#[expect(
    clippy::too_many_arguments,
    reason = "the tier's shape and its painted foot"
)]
fn tier_box(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    tier: Tier,
    light: Colour,
    dark: Colour,
    n: u8,
    foot: Option<(f32, Colour)>,
) {
    let ([y0, y1], [x0, x1], [z0, z1]) = tier;
    let Some(piece) = part(b, [x0, y0, z0], [x1, y1, z1]) else {
        return;
    };
    let mut patches = if n == 0 {
        Vec::new()
    } else {
        stripes(&[dark, light], n, false)
    };
    if let Some((share, colour)) = foot {
        patches.push(Patch::new([0.0, 0.0, 1.0, share / (y1 - y0)], colour));
    }
    for face in [BoxFace::N, BoxFace::S, BoxFace::E, BoxFace::W] {
        m.try_add(budget, paint(&piece.face_frame(face), light, &patches));
    }
    m.try_add(
        budget,
        paint(&piece.face_frame(BoxFace::Top), light.darker(0.12), &[]),
    );
}

/// The Empire State Building in `b`: the 102-storey limestone Art Deco tower of New York (1931),
/// a five-storey base over a shaft of vertical window and pier lines that steps in at the 21st
/// floor and again near the top, then a stepped crown, the mooring mast and the antenna.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn empire_state(b: Box3, budget: &mut Budget, m: &mut Model) {
    let stone = swatch::WHITE;
    let pier = stone.darker(0.10);
    let tiers: [(Tier, u8); 6] = [
        (([0.0, 0.12], [0.0, 1.0], [0.0, 1.0]), 14),
        (([0.12, 0.19], [0.05, 0.95], [0.12, 0.88]), 14),
        (([0.19, 0.62], [0.12, 0.88], [0.20, 0.80]), 20),
        (([0.62, 0.72], [0.23, 0.77], [0.30, 0.70]), 12),
        (([0.72, 0.78], [0.31, 0.69], [0.37, 0.63]), 8),
        (([0.78, 0.84], [0.38, 0.62], [0.42, 0.58]), 0),
    ];
    for (tier, n) in tiers {
        // The dark lobby band, painted round the foot of the base.
        let foot = (tier.0[0] == 0.0).then(|| (0.02, pier.darker(0.2)));
        tier_box(m, budget, b, tier, stone, pier, n, foot);
    }
    // The crown's lantern, the mooring mast and the antenna.
    let r = b.width();
    add(
        m,
        budget,
        upright(b, [0.5, 0.5], [0.84, 0.89], 0.10 * r, 0.8, 8),
        stone.lighter(0.05),
    );
    add(
        m,
        budget,
        upright(b, [0.5, 0.5], [0.89, 0.94], 0.045 * r, 0.9, 8),
        swatch::GREY,
    );
    add(
        m,
        budget,
        upright(b, [0.5, 0.5], [0.94, 1.0], 0.02 * r, 0.0, 4),
        swatch::GREY.darker(0.2),
    );
}

/// The Chrysler Building in `b`: the 77-storey Art Deco tower of New York (1930), a pale brick
/// shaft with two setbacks and corner eagle gargoyles, under a stainless-steel crown of seven
/// stacked terraced arches and a needle spire.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn chrysler_building(b: Box3, budget: &mut Budget, m: &mut Model) {
    let brick = swatch::WHITE;
    let dark = brick.darker(0.10);
    let steel = Colour::hex(0xb4_b8_c0);
    let tiers: [(Tier, u8); 4] = [
        (([0.0, 0.46], [0.0, 1.0], [0.0, 1.0]), 16),
        (([0.46, 0.62], [0.08, 0.92], [0.08, 0.92]), 14),
        (([0.62, 0.72], [0.18, 0.82], [0.18, 0.82]), 10),
        (([0.72, 0.76], [0.26, 0.74], [0.26, 0.74]), 0),
    ];
    for (tier, n) in tiers {
        tier_box(m, budget, b, tier, brick, dark, n, None);
    }
    // The crown: terraced rings of steel, each a step narrower than the one below.
    let w = b.width();
    for k in 0..7u8 {
        let kf = f32::from(k);
        let (y0, y1) = (0.76 + 0.0223 * kf, 0.76 + 0.0223 * (kf + 1.0));
        let r = w * (0.34 - 0.03 * kf);
        let colour = if k % 2 == 0 { steel } else { steel.darker(0.2) };
        add(
            m,
            budget,
            upright(b, [0.5, 0.5], [y0, y1], r, 0.88, 8),
            colour,
        );
    }
    add(
        m,
        budget,
        upright(b, [0.5, 0.5], [0.916, 1.0], 0.03 * w, 0.0, 4),
        steel,
    );
    // The eagle gargoyles on the corners of the first setback's upper floors, seated on its walls.
    for (x, z) in [(0.05, 0.05), (0.89, 0.05), (0.05, 0.89), (0.89, 0.89)] {
        add_box(
            m,
            budget,
            b,
            [x, 0.58, z],
            [x + 0.06, 0.63, z + 0.06],
            steel.darker(0.3),
        );
    }
}

/// Big Ben in `b`: the clock tower of the Palace of Westminster, London (1859), a square shaft
/// of honey stone with a plinth, a clock stage with a white dial on each face, a belfry with
/// tall openings and corner pinnacles, and a cast-iron-tiled pyramid roof with a gilt finial.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn big_ben(b: Box3, budget: &mut Budget, m: &mut Model) {
    let stone = swatch::OCHRE.lighter(0.12);
    let slit = stone.darker(0.35);
    let slits = [
        Patch::new([0.42, 0.10, 0.58, 0.38], slit),
        Patch::new([0.42, 0.50, 0.58, 0.88], slit),
    ];
    let faces = [BoxFace::N, BoxFace::S, BoxFace::E, BoxFace::W];
    if let Some(plinth) = part(b, [0.0, 0.0, 0.0], [1.0, 0.10, 1.0]) {
        for face in faces {
            m.try_add(
                budget,
                paint(&plinth.face_frame(face), stone.darker(0.1), &[]),
            );
        }
    }
    if let Some(shaft) = part(b, [0.04, 0.10, 0.04], [0.96, 0.55, 0.96]) {
        for face in faces {
            m.try_add(budget, paint(&shaft.face_frame(face), stone, &slits));
        }
    }
    // The clock stage, a dial with a dark rim and two hands on each face.
    let dial = [
        Patch::new([0.08, 0.10, 0.92, 0.90], swatch::GLASS),
        Patch::new([0.15, 0.17, 0.85, 0.83], swatch::WHITE),
        Patch::new([0.48, 0.50, 0.52, 0.78], swatch::GLASS),
        Patch::new([0.50, 0.46, 0.74, 0.54], swatch::GLASS),
    ];
    if let Some(stage) = part(b, [0.0, 0.55, 0.0], [1.0, 0.72, 1.0]) {
        for face in faces {
            m.try_add(budget, paint(&stage.face_frame(face), stone, &dial));
        }
        m.try_add(
            budget,
            paint(&stage.face_frame(BoxFace::Top), stone.darker(0.2), &[]),
        );
    }
    // The belfry: tall dark openings between corner piers.
    let openings = [Patch::new([0.22, 0.12, 0.78, 0.82], slit)];
    if let Some(belfry) = part(b, [0.06, 0.72, 0.06], [0.94, 0.79, 0.94]) {
        for face in faces {
            m.try_add(budget, paint(&belfry.face_frame(face), stone, &openings));
        }
        m.try_add(
            budget,
            paint(&belfry.face_frame(BoxFace::Top), stone.darker(0.2), &[]),
        );
    }
    // A small pinnacle on each corner of the belfry.
    for (x, z) in [(0.08, 0.08), (0.92, 0.08), (0.08, 0.92), (0.92, 0.92)] {
        add(
            m,
            budget,
            upright(b, [x, z], [0.79, 0.86], 0.11 * b.width(), 0.0, 4),
            stone.darker(0.1),
        );
    }
    // The pyramid roof and its gilt finial.
    let slate = swatch::GREY.darker(0.4); // the tiled roof's dark grey
    add(
        m,
        budget,
        upright(b, [0.5, 0.5], [0.79, 0.975], 0.62 * b.width(), 0.0, 4),
        slate,
    );
    add(
        m,
        budget,
        upright(b, [0.5, 0.5], [0.965, 1.0], 0.05 * b.width(), 0.0, 4),
        swatch::GOLD,
    );
}

/// The profile of the Eiffel Tower's outer leg edge: height share and its half width from the
/// axis, in shares of the box width.
pub(super) const EIFFEL_LEG: [[f32; 2]; 5] = [
    [0.007_526, 0.464],
    [0.17, 0.306],
    [0.35, 0.158],
    [0.55, 0.060],
    [0.84, 0.028],
];

/// The arches under the first platform: `(share along the face, share up)` from leg to leg.
pub(super) const EIFFEL_ARCH: [(f32, f32); 6] = [
    (0.073, 0.02),
    (0.277, 0.09),
    (0.389, 0.14),
    (0.611, 0.14),
    (0.723, 0.09),
    (0.927, 0.02),
];

/// The Eiffel Tower in `b`: the 330 m wrought-iron lattice tower of Paris (1889), four curved
/// legs on a square base joined by arches under the first platform, the second platform higher
/// up, the legs meeting in one slender shaft to the third platform, a cabin and the spire.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn eiffel_tower(b: Box3, budget: &mut Budget, m: &mut Model) {
    let iron = swatch::ROOF_WOOD;
    let half = 0.028 * b.width();
    let at = |sx: f32, sz: f32, w: f32, y: f32| b.point_at([0.5 + sx * w, y, 0.5 + sz * w]);
    // The platforms.
    for (y0, y1, reach) in [
        (0.165, 0.19, 0.306),
        (0.345, 0.365, 0.176),
        (0.84, 0.86, 0.051),
    ] {
        add_box(
            m,
            budget,
            b,
            [0.5 - reach, y0, 0.5 - reach],
            [0.5 + reach, y1, 0.5 + reach],
            iron.lighter(0.12),
        );
    }
    // The four legs, each an outer and an inner edge that merge by the second platform.
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        for (&[y0, w0], &[y1, w1]) in EIFFEL_LEG.iter().zip(&EIFFEL_LEG[1..]) {
            let inner = |y: f32, w: f32| w - 0.065 * (1.0 - y / 0.45).max(0.0) - 0.011;
            m.try_add(
                budget,
                strut(at(sx, sz, w0, y0), at(sx, sz, w1, y1), half, iron),
            );
            m.try_add(
                budget,
                strut(
                    at(sx, sz, inner(y0, w0), y0),
                    at(sx, sz, inner(y1, w1), y1),
                    half,
                    iron,
                ),
            );
        }
    }
    // The arches between the legs, under the first platform, on each of the four faces.
    let arch = EIFFEL_ARCH;
    for (alongx, edge) in [(true, 0.073), (true, 0.927), (false, 0.073), (false, 0.927)] {
        let point = |s: f32, y: f32| {
            if alongx {
                b.point_at([s, y, edge])
            } else {
                b.point_at([edge, y, s])
            }
        };
        for (&(s0, y0), &(s1, y1)) in arch.iter().zip(&arch[1..]) {
            m.try_add(
                budget,
                strut(point(s0, y0), point(s1, y1), 0.8 * half, iron),
            );
        }
        m.try_add(
            budget,
            strut(point(0.389, 0.14), point(0.611, 0.14), 0.8 * half, iron),
        );
    }
    // The cabin and the spire above the third platform.
    add_box(
        m,
        budget,
        b,
        [0.444, 0.86, 0.444],
        [0.556, 0.895, 0.556],
        iron.lighter(0.1),
    );
    add(
        m,
        budget,
        upright(b, [0.5, 0.5], [0.895, 1.0], 0.02 * b.width(), 0.0, 4),
        iron,
    );
}

/// Los Angeles City Hall in `b`: the 28-storey Art Deco civic tower of 1928, a broad white
/// podium of four low wings round the tower, a slim square tower with fine vertical piers that
/// steps in twice, a colonnade stage, a stepped pyramid roof and the beacon on top.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn la_city_hall(b: Box3, budget: &mut Budget, m: &mut Model) {
    let wall = swatch::WHITE;
    let pier = wall.darker(0.10);
    // The podium: a wing across `x` and a deeper one across `z`, meeting under the tower.
    let wings: [(Tier, u8); 2] = [
        (([0.0, 0.15], [0.0, 1.0], [0.26, 0.74]), 14),
        (([0.0, 0.14], [0.26, 0.74], [0.0, 1.0]), 12),
    ];
    for (tier, n) in wings {
        tier_box(m, budget, b, tier, wall, pier, n, None);
    }
    let tiers: [(Tier, u8); 4] = [
        (([0.15, 0.52], [0.32, 0.68], [0.30, 0.70]), 8),
        (([0.52, 0.72], [0.37, 0.63], [0.36, 0.64]), 6),
        (([0.72, 0.78], [0.40, 0.60], [0.39, 0.61]), 0),
        (([0.78, 0.82], [0.37, 0.63], [0.37, 0.63]), 0),
    ];
    for (tier, n) in tiers {
        tier_box(m, budget, b, tier, wall, pier, n, None);
    }
    // The stepped pyramid roof, three steps, and the beacon.
    for (y0, y1, reach) in [(0.82, 0.86, 0.11), (0.86, 0.90, 0.08), (0.90, 0.94, 0.05)] {
        add_box(
            m,
            budget,
            b,
            [0.5 - reach, y0, 0.5 - reach],
            [0.5 + reach, y1, 0.5 + reach],
            wall.darker(0.22),
        );
    }
    add(
        m,
        budget,
        upright(b, [0.5, 0.5], [0.94, 1.0], 0.04 * b.width(), 0.3, 8),
        swatch::GOLD,
    );
}
