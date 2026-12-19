//! The tower landmarks: the World Trade Center, the Transamerica Pyramid and Coit Tower.

use core::f32::consts::{FRAC_PI_4, TAU};

use crate::parts::bands::{Patch, paint, stripes};
use crate::parts::cable::strut;
use crate::prelude::*;
use crate::solid::{BallTier, ball, taper_box};

use super::{add, add_box, add_tier, part, upright};

/// A tower's pale silver-grey walls.
const SILVER: Colour = Colour::hex(0xb4_b8_c0);
/// The dark of its pinstripes and lobby band.
const SILVER_DARK: Colour = Colour::hex(0x8a_8e_98);

/// Paints the four walls and the roof of `tower` in pinstripes of `dark` on `light`, with a dark
/// lobby band at the foot, when `budget` can pay.
fn pinstriped(m: &mut Model, budget: &mut Budget, tower: Box3, light: Colour, dark: Colour) {
    let mut patches = stripes(&[dark, light], 14, false);
    patches.push(Patch::new([0.0, 0.0, 1.0, 0.035], dark.darker(0.25)));
    for face in [BoxFace::N, BoxFace::S, BoxFace::E, BoxFace::W] {
        m.try_add(budget, paint(&tower.face_frame(face), light, &patches));
    }
    m.try_add(budget, paint(&tower.face_frame(BoxFace::Top), dark, &[]));
}

/// The World Trade Center in `b`: the two 110-storey Twin Towers of lower Manhattan (1973), each
/// a 63 m (208 ft) square of fine silver-grey vertical pinstripes under a flat roof, standing on
/// one plaza with a lobby band at the foot of each; the north tower alone carried a tall
/// broadcast antenna (the real one had it on the north tower, which here is the `+x` one).
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn world_trade_center(b: Box3, budget: &mut Budget, m: &mut Model) {
    let plaza_top = 0.012;
    let roof = 0.86;
    for (x0, x1) in [(0.0, 0.36), (0.64, 1.0)] {
        if let Some(tower) = part(b, [x0, plaza_top, 0.0], [x1, roof, 1.0]) {
            pinstriped(m, budget, tower, SILVER, SILVER_DARK);
        }
    }
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [1.0, plaza_top, 1.0],
        swatch::CONCRETE.lighter(0.2),
    );
    // The antenna: a mast on a short base, on the `+x` tower only.
    add_box(
        m,
        budget,
        b,
        [0.78, roof, 0.42],
        [0.86, roof + 0.015, 0.58],
        SILVER_DARK,
    );
    add_box(
        m,
        budget,
        b,
        [0.815, roof + 0.015, 0.485],
        [0.825, 1.0, 0.515],
        swatch::GREY.darker(0.2),
    );
    // A darker parapet round each roof.
    for (x0, x1) in [(0.005, 0.355), (0.645, 0.995)] {
        add_box(
            m,
            budget,
            b,
            [x0, roof, 0.01],
            [x1, roof + 0.008, 0.99],
            SILVER_DARK.darker(0.1),
        );
    }
}

/// The face-to-face half width of the pyramid body at the height share `y`, in shares of the box.
fn pyramid_half(y: f32) -> f32 {
    0.40 - 0.23 * (y - 0.07) / 0.71
}

/// The Transamerica Pyramid in `b`: the 260 m (853 ft) white four-sided pyramid of San Francisco
/// (1972), 53 m square at its foot and tapering to 22 m, with a thin spire; two vertical wings (an
/// elevator shaft and a stair and smoke tower) rise from the 29th floor on its east and west
/// faces; the first five storeys stand on an exoskeleton of A-shaped trusses. Window lines show
/// as slightly darker bands.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn transamerica_pyramid(b: Box3, budget: &mut Budget, m: &mut Model) {
    let white = swatch::WHITE;
    let (base, top) = (0.07, 0.78);
    // The body in six bands, alternating a shade.
    for k in 0..6u8 {
        let (y0, y1) = (
            base + (top - base) * f32::from(k) / 6.0,
            base + (top - base) * f32::from(k + 1) / 6.0,
        );
        let (h0, h1) = (pyramid_half(y0), pyramid_half(y1));
        if let Some(piece) = part(b, [0.5 - h0, y0, 0.5 - h0], [0.5 + h0, y1, 0.5 + h0]) {
            let inset = (h0 - h1) / (2.0 * h0);
            let colour = if k % 2 == 0 { white } else { white.darker(0.1) };
            add(
                m,
                budget,
                taper_box([inset; 4], k == 0).fit_box(piece),
                colour,
            );
        }
    }
    // The wings on the east and west faces, from the 29th floor up past the roof line.
    let outer = 0.5 + pyramid_half(0.47) + 0.01;
    add_box(
        m,
        budget,
        b,
        [0.55, 0.47, 0.41],
        [outer, 0.80, 0.59],
        white.lighter(0.1),
    );
    add_box(
        m,
        budget,
        b,
        [1.0 - outer, 0.47, 0.41],
        [0.45, 0.80, 0.59],
        white.lighter(0.1),
    );
    // The crown and the spire.
    add_box(
        m,
        budget,
        b,
        [0.405, top, 0.405],
        [0.595, 0.83, 0.595],
        white,
    );
    add(
        m,
        budget,
        upright(b, [0.5, 0.5], [0.83, 1.0], 0.04 * b.width(), 0.0, 4),
        white.darker(0.05),
    );
    // The ground plaza, so the foot reads as standing on a lot.
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [1.0, 0.01, 1.0],
        swatch::CONCRETE.lighter(0.2),
    );
    // The A-shaped trusses under each face.
    let half = 0.012 * b.width();
    for (alongx, edge) in [(true, 0.90), (true, 0.10), (false, 0.90), (false, 0.10)] {
        for (a, c) in [(0.14, 0.40), (0.60, 0.86)] {
            let mid = f32::midpoint(a, c);
            let at = |s: f32, y: f32| {
                if alongx {
                    b.point_at([s, y, edge])
                } else {
                    b.point_at([edge, y, s])
                }
            };
            for end in [a, c] {
                m.try_add(budget, strut(at(end, 0.01), at(mid, 0.09), half, white));
            }
        }
    }
}

/// Telegraph Hill's outline, `[x, z]` shares: steep on the east, grassy to the west.
const HILL: [[f32; 2]; 10] = [
    [0.15, 0.05],
    [0.50, 0.00],
    [0.85, 0.08],
    [1.00, 0.35],
    [0.95, 0.70],
    [0.80, 0.95],
    [0.50, 1.00],
    [0.20, 0.92],
    [0.03, 0.65],
    [0.00, 0.30],
];

/// Adds a fluted round column about the share `at` (`x`, `z`) of `b`, `r` metres in radius at the
/// height share `y[0]` and `scale` times that at `y[1]`, its `lobes` flutes cut to `depth` of
/// the radius, when `budget` can pay.
fn fluted(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    (at, r): ([f32; 2], f32),
    y: [f32; 2],
    (scale, lobes, depth): (f32, usize, f32),
    colour: Colour,
) {
    let [cx, y0, cz] = b.point_at([at[0], y[0], at[1]]);
    let y1 = b.point_at([0.0, y[1], 0.0])[1];
    let points: Vec<[f32; 2]> = (0..2 * lobes)
        .map(|k| {
            let angle = core::f32::consts::PI * k as f32 / lobes as f32;
            let reach = if k % 2 == 0 { r } else { r * depth };
            [cx + reach * angle.cos(), cz + reach * angle.sin()]
        })
        .collect();
    if let Ok(profile) = Profile::poly(&points)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Y, y0..y1, Caps::Both)
    {
        let tapered = solid.map(|[x, py, z]| {
            let k = 1.0 + (scale - 1.0) * (py - y0) / (y1 - y0);
            [cx + (x - cx) * k, py, cz + (z - cz) * k]
        });
        add(m, budget, tapered, colour);
    }
}

/// Coit Tower in `b`: the 64 m (210 ft) fluted concrete column on Telegraph Hill, San Francisco
/// (1933), pale cream, with an open arched loggia of eight piers round its top under a flat cap
/// and a small cupola; `hill` stands it on the tan-and-green hill with a few trees.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn coit_tower(b: Box3, hill: bool, budget: &mut Budget, m: &mut Model) {
    let cream = swatch::WALL;
    let r = if hill { 0.11 } else { 0.46 } * b.width();
    // The shaft's radius at its head, as a share of its foot: a bare tower flares more.
    let scale = if hill { 0.93 } else { 0.72 };
    // The loggia and cap are sized by the head's radius, in units of `r` as the hill version had it.
    let rl = r * scale / 0.93;
    let (foot, shaft_top) = if hill { (0.20, 0.80) } else { (0.0, 0.80) };
    let centre = [0.5, 0.5];
    fluted(
        m,
        budget,
        b,
        (centre, r),
        [foot, shaft_top],
        (scale, 12, 0.93),
        cream,
    );
    // The loggia: a dark core between eight piers.
    add(
        m,
        budget,
        upright(b, centre, [shaft_top, 0.90], 0.85 * rl, 1.0, 12),
        swatch::GLASS,
    );
    for k in 0..8u8 {
        let a = TAU * f32::from(k) / 8.0 + FRAC_PI_4 / 2.0;
        let (px, pz) = (
            0.5 + 0.93 * rl * a.cos() / b.width(),
            0.5 + 0.93 * rl * a.sin() / b.length(),
        );
        let (hx, hz) = (0.06 * rl / b.width(), 0.06 * rl / b.length());
        add_box(
            m,
            budget,
            b,
            [px - hx, shaft_top, pz - hz],
            [px + hx, 0.90, pz + hz],
            cream,
        );
    }
    add(
        m,
        budget,
        upright(b, centre, [0.90, 0.93], 1.1 * rl, 1.0, 12),
        cream,
    );
    add(
        m,
        budget,
        upright(b, centre, [0.93, 0.985], 0.5 * rl, 0.9, 8),
        cream,
    );
    add(
        m,
        budget,
        upright(b, centre, [0.985, 1.0], 0.3 * rl, 0.0, 8),
        cream.darker(0.1),
    );
    if hill {
        let earth = Colour::hex(0xa8_a0_88);
        add_tier(m, budget, b, &HILL, [0.0, 0.10], [1.0, 0.88], earth);
        add_tier(
            m,
            budget,
            b,
            &HILL,
            [0.10, foot],
            [0.88, 0.45],
            swatch::GRASS,
        );
        for (x, z, y) in [
            (0.22, 0.30, 0.10),
            (0.30, 0.75, 0.10),
            (0.72, 0.80, 0.10),
            (0.80, 0.30, 0.10),
            (0.62, 0.62, 0.17),
        ] {
            let at = b.point_at([x, y, z]);
            let tree = ball(BallTier::Ring).scale([1.3, 1.6, 1.3]).translate(at);
            add(m, budget, tree, swatch::FOLIAGE);
        }
    }
}
