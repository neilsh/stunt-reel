//! The models of the statue and monument landmark kinds (#2804).

use crate::parts::mark::{On, mark, rect};
use std::f32::consts::TAU;

use crate::parts::cable::strut;
use crate::prelude::*;
use crate::solid::{Caps, SideShading, dot, facet, facing, taper_box, tube, unit};

use super::figures::{add_front, add_side, add_taper};
use super::{add, add_box, part};

/// Liberty's weathered copper.
const COPPER: Colour = Colour::hex(0x58_a0_70);

/// The granite of Liberty's pedestal and Fort Wood.
const GRANITE: Colour = Colour::hex(0xb0_ae_b0);

/// The tiers of El Castillo, and the share of its height where the top platform begins.
const TIERS: usize = 9;
const TOP: f32 = 0.80;

/// The palette entry the torch's lamp glows in, as on every lantern in the crate.
const LAMP_INDEX: u8 = 218;

/// The sandy limestone of the Sphinx and the pyramid of Chichén Itzá.
const LIMESTONE: Colour = Colour::hex(0xc4_ac_78);

/// The shares of `b` for a square footprint `half` of the box width either side of its middle:
/// `[x0, x1, z0, z1]`, so the plan stays square when the box is not.
pub(super) fn square(b: Box3, half: f32) -> [f32; 4] {
    let half_z = half * b.width() / b.length();
    [0.5 - half, 0.5 + half, 0.5 - half_z, 0.5 + half_z]
}

/// Adds a flat-topped taper box on the square footprint `half` at the height shares `y`, its top
/// edges pulled in so its top footprint is `top_half`, when `budget` can pay.
pub(super) fn add_square_tier(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    y: [f32; 2],
    (half, top_half): (f32, f32),
    colour: Colour,
) {
    let [x0, x1, z0, z1] = square(b, half);
    let inset = ((half - top_half) / (2.0 * half)).max(0.0);
    add_taper(
        m,
        budget,
        b,
        [x0, y[0], z0],
        [x1, y[1], z1],
        [inset; 4],
        colour,
    );
}

/// Adds a star prism of `points` points over the height shares `y`, spanning `scale` of the box
/// footprint, its valleys at `inner` of its tips' radius, when `budget` can pay.
fn add_star(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    y: [f32; 2],
    (points, inner, scale): (usize, f32, f32),
    colour: Colour,
) {
    let [cx, _, cz] = b.point_at([0.5, 0.0, 0.5]);
    let (rx, rz) = (0.5 * scale * b.width(), 0.5 * scale * b.length());
    let outline: Vec<[f32; 2]> = (0..2 * points)
        .map(|k| {
            let angle = TAU * k as f32 / (2 * points) as f32 + std::f32::consts::FRAC_PI_2;
            let r = if k % 2 == 0 { 1.0 } else { inner };
            [cx + rx * r * angle.cos(), cz + rz * r * angle.sin()]
        })
        .collect();
    let (y0, y1) = (
        b.point_at([0.0, y[0], 0.0])[1],
        b.point_at([0.0, y[1], 0.0])[1],
    );
    if let Ok(profile) = Profile::poly(&outline)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Y, y0..y1, Caps::Both)
    {
        add(m, budget, solid, colour);
    }
}

/// The Statue of Liberty in `b`, facing `-x` like the game's statue, after the real monument on Liberty Island: an
/// eleven-pointed granite star (Fort Wood) under a stepped foundation and a tall granite
/// pedestal with a loggia and cornice, carrying the 46 m copper-green robed Liberty, her right
/// arm raised with the gold torch, a tablet on her left arm, and a diadem of seven rays.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn statue_of_liberty(b: Box3, budget: &mut Budget, m: &mut Model) {
    // The torch arm's side of the figure, set to match the game's statue: in the film frame (LIBERTY.FLM
    // tick 852) the torch stands on the same side as ours, whichever hand the world frame calls it.
    const TORCH_SIDE: f32 = 1.0;
    // The way she faces along `x`: `-1` for `-x`, as the game's statue does.
    const FACE: f32 = -1.0;
    // The star's points reach from 0.02 to 1.0 of the length, so lengths are taken in a box that
    // puts them on both ends.
    let [x0, y0, z0] = b.min();
    let [x1, y1, _] = b.max();
    let length = b.length() / 0.98;
    let z0 = z0 - 0.02 * length;
    let b = Box3::from_min_max([x0, y0, z0], [x1, y1, z0 + length]).unwrap_or(b);
    let [cx, _, cz] = b.point_at([0.5, 0.0, 0.5]);
    let (w, h) = (b.width(), b.height());
    let at = |x: f32, y: f32, z: f32| b.point_at([x, y, z]);
    let side = |x: f32| 0.5 + TORCH_SIDE * x;

    // The pedestal and Fort Wood.
    let wall = GRANITE.darker(0.12);
    add_star(m, budget, b, [0.0, 0.035], (11, 0.80, 1.0), wall);
    add_square_tier(
        m,
        budget,
        b,
        [0.043, 0.105],
        (0.40, 0.36),
        GRANITE.darker(0.05),
    );
    add_square_tier(
        m,
        budget,
        b,
        [0.105, 0.118],
        (0.36, 0.36),
        GRANITE.lighter(0.1),
    );
    add_square_tier(m, budget, b, [0.118, 0.395], (0.33, 0.25), GRANITE);
    add_square_tier(
        m,
        budget,
        b,
        [0.395, 0.43],
        (0.24, 0.24),
        GRANITE.darker(0.4),
    );
    add_square_tier(
        m,
        budget,
        b,
        [0.43, 0.447],
        (0.31, 0.31),
        GRANITE.lighter(0.12),
    );
    add_star(
        m,
        budget,
        b,
        [0.447, 0.463],
        (11, 0.72, 0.46),
        GRANITE.lighter(0.05),
    );
    // The lawn ringing the star, and the door and steps at the foot of the pedestal.
    add_star(
        m,
        budget,
        b,
        [0.035, 0.043],
        (11, 0.80, 0.92),
        swatch::GRASS,
    );
    m.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
    // Everything below is drawn facing `+z`, then turned a quarter about the pedestal's axis so
    // she faces along `x` like the game's statue (`FACE` is the way: `-1` faces `-x`).
    let turn = |p: [f32; 3]| [cx + FACE * (p[2] - cz), p[1], cz - FACE * (p[0] - cx)];
    let solid = |m: &mut Model, budget: &mut Budget, s: Solid, colour: Colour| {
        add(m, budget, s.map(turn), colour);
    };
    let boxed = |m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour| {
        if let Some(piece) = part(b, lo, hi) {
            solid(m, budget, Solid::box_(piece), colour);
        }
    };
    let beam = |m: &mut Model,
                budget: &mut Budget,
                from: [f32; 3],
                to: [f32; 3],
                half: f32,
                colour: Colour| {
        let (a, z) = (
            turn(at(from[0], from[1], from[2])),
            turn(at(to[0], to[1], to[2])),
        );
        m.try_add(budget, strut(a, z, half * w, colour));
    };
    // The door and steps at the foot of the pedestal, on the side she faces.
    let [x0, x1, _, z1] = square(b, 0.05);
    let (door, steps) = (GRANITE.darker(0.55), GRANITE.lighter(0.1));
    boxed(
        m,
        budget,
        [x0, 0.118, z1 + 0.09],
        [x1, 0.200, z1 + 0.105],
        door,
    );
    boxed(
        m,
        budget,
        [x0 - 0.03, 0.105, z1 + 0.10],
        [x1 + 0.03, 0.125, z1 + 0.16],
        steps,
    );

    // The robed figure, a tube of rings from the hem to the shoulders.
    let ring = |y: f32, r: f32| ([cx, at(0.5, y, 0.5)[1], cz], r * w);
    let robe = tube(
        &[
            ring(0.463, 0.282),
            ring(0.50, 0.258),
            ring(0.56, 0.204),
            ring(0.62, 0.174),
            ring(0.68, 0.186),
            ring(0.74, 0.210),
            ring(0.785, 0.216),
            ring(0.80, 0.120),
        ],
        10,
        0.3,
    );
    solid(m, budget, robe, COPPER);
    // The leading foot, stepping forward under the hem.
    boxed(
        m,
        budget,
        [0.36, 0.463, 0.58],
        [0.52, 0.495, 0.80],
        COPPER.darker(0.1),
    );
    // Neck, head and the diadem.
    let upright =
        |r: f32, height: f32, y: f32| Solid::cylinder(r * w, height * h, 8).at(at(0.5, y, 0.5));
    add(m, budget, upright(0.08, 0.03, 0.795), COPPER);
    add(
        m,
        budget,
        upright(0.125, 0.055, 0.815),
        COPPER.lighter(0.08),
    );
    add(m, budget, upright(0.14, 0.014, 0.850), COPPER.darker(0.12));
    // Seven rays fanned across the front of the diadem, each a thin beam.
    for k in 0..7 {
        let angle = (-66.0 + 22.0 * k as f32).to_radians();
        let (s, c) = (angle.sin(), angle.cos());
        let base = [0.5 + 0.12 * s, 0.862 + 0.002 * c, 0.5];
        let tip = [0.5 + 0.31 * s, 0.862 + 0.058 * c, 0.5];
        beam(m, budget, base, tip, 0.012, COPPER.lighter(0.15));
    }
    // The raised arm, the torch's gallery and the gold flame with its lamp.
    let hand = [side(0.30), 0.93, 0.52];
    beam(m, budget, [side(0.20), 0.775, 0.5], hand, 0.055, COPPER);
    let grip = turn(at(hand[0], hand[1], hand[2]));
    let gallery = Solid::cylinder(0.10 * w, 0.012 * h, 8).at(grip);
    add(m, budget, gallery, COPPER.darker(0.15));
    let tip = turn(at(hand[0], 0.942, hand[2]));
    let mut flame = Model::new();
    flame.add(
        Solid::cone(0.07 * w, 0.0, 0.06 * h, 6).at(tip),
        swatch::GOLD,
        Look::Flat,
    );
    flame.lamp([tip[0], tip[1] + 0.02 * h, tip[2]], LAMP_INDEX);
    m.try_add(budget, flame);
    // The tablet on the left arm, held against her side and leaning back a little.
    let tablet = Solid::cuboid(0.16 * w, 0.078 * h, 0.022 * b.length())
        .rotate_deg(Axis::X, -12.0)
        .at(at(side(-0.22), 0.665, 0.60));
    solid(m, budget, tablet, COPPER.lighter(0.06));
    beam(
        m,
        budget,
        [side(-0.19), 0.77, 0.5],
        [side(-0.22), 0.70, 0.58],
        0.045,
        COPPER,
    );
}

/// The directions the Sphinx's left-out faces look.
const DOWN: [f32; 3] = [0.0, -1.0, 0.0];
const LEFT: [f32; 3] = [-1.0, 0.0, 0.0];
const RIGHT: [f32; 3] = [1.0, 0.0, 0.0];

/// `solid` without the faces that look along any of the unit directions `open`.
fn without(mut solid: Solid, open: &[[f32; 3]]) -> Solid {
    let faces = std::mem::take(&mut solid.faces);
    solid.faces = faces
        .into_iter()
        .filter(|&face| {
            let normal = unit(facet(solid.corners(face)));
            open.iter().all(|&out| dot(normal, out) < 0.9)
        })
        .collect();
    solid
}

/// [`add_taper`] over the shares `lo` to `hi` without the faces that look along `open`.
fn add_open(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    (lo, hi): ([f32; 3], [f32; 3]),
    insets: [f32; 4],
    colour: Colour,
    open: &[[f32; 3]],
) {
    if let Some(piece) = part(b, lo, hi) {
        let solid = taper_box(insets, true).fit_box(piece);
        add(m, budget, without(solid, open), colour);
    }
}

/// The Great Sphinx of Giza in `b`, facing `+z`, after the real monument carved from the Giza
/// plateau's limestone for Khafre: a recumbent lion 73 m long with the forepaws stretched out, a
/// human head in the striped nemes headdress with its two lappets on the chest, the nose long
/// lost, the body lower than the head, in a sandy sunken enclosure.
///
/// Films put a camera inside the head, beside a paw tip and under the floor, where the game's
/// shape hides nothing, so the faces nobody sees from outside are left out: the undersides at the
/// ground and the walls of the hollow behind the face.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn great_sphinx(b: Box3, budget: &mut Budget, m: &mut Model) {
    let rock = LIMESTONE;
    // The sandy floor of the enclosure.
    add_open(
        m,
        budget,
        b,
        ([0.0, 0.0, 0.0], [1.0, 0.07, 1.0]),
        [0.0; 4],
        swatch::SAND.darker(0.12),
        &[DOWN],
    );
    m.ground(GroundKind::Sand, |c| c == swatch::SAND.darker(0.12).0);
    // The body, a lion lying down: the haunch, the long back, the shoulders and the chest.
    let body = [
        [0.07, 0.02],
        [0.30, 0.00],
        [0.46, 0.12],
        [0.50, 0.30],
        [0.50, 0.50],
        [0.52, 0.62],
        [0.36, 0.67],
        [0.07, 0.72],
    ];
    if let Some(solid) = Solid::plate(b, Axis::X, &body, [0.24, 0.76]) {
        add(m, budget, without(solid, &[DOWN]), rock);
    }
    // The flanks slope out toward the ground, as the lion's sides do.
    add_open(
        m,
        budget,
        b,
        ([0.20, 0.07, 0.04], [0.80, 0.498, 0.64]),
        [0.12, 0.12, 0.0, 0.0],
        rock.darker(0.05),
        &[DOWN],
    );
    // The forepaws, stretched out in front with a gap between them, and their toes.
    for (lo, hi) in [(0.27, 0.40), (0.60, 0.73)] {
        add_open(
            m,
            budget,
            b,
            ([lo, 0.07, 0.60], [hi, 0.20, 0.95]),
            [0.1, 0.1, 0.0, 0.45],
            rock,
            &[DOWN],
        );
        add_open(
            m,
            budget,
            b,
            ([lo, 0.07, 0.85], [hi, 0.12, 0.95]),
            [0.0; 4],
            rock.lighter(0.1),
            &[DOWN],
        );
    }
    // The curled tail along one haunch.
    add_open(
        m,
        budget,
        b,
        ([0.74, 0.07, 0.042], [0.80, 0.30, 0.30]),
        [0.3, 0.0, 0.0, 0.5],
        rock.lighter(0.06),
        &[DOWN],
    );
    // The neck, and the back of the headdress falling behind it.
    add_taper(
        m,
        budget,
        b,
        [0.38, 0.48, 0.52],
        [0.62, 0.66, 0.70],
        [0.1, 0.1, 0.0, 0.0],
        rock,
    );
    add_taper(
        m,
        budget,
        b,
        [0.32, 0.56, 0.44],
        [0.68, 0.84, 0.56],
        [0.05, 0.05, 0.5, 0.0],
        rock.darker(0.08),
    );
    // The face: broad brow and cheeks over a narrower jaw, a blunt stub where the nose was
    // broken off, a brow ridge shading the eyes, full lips and a chin.
    let skin = rock.lighter(0.05);
    let shade = rock.darker(0.55);
    add_open(
        m,
        budget,
        b,
        ([0.41, 0.70, 0.58], [0.59, 0.84, 0.74]),
        [0.0; 4],
        skin,
        &[LEFT, RIGHT, DOWN],
    );
    add_taper(
        m,
        budget,
        b,
        [0.42, 0.60, 0.60],
        [0.58, 0.70, 0.74],
        [0.08, 0.08, 0.0, 0.0],
        skin,
    );
    // The brow ridge over deep eye sockets, the cheeks, and the blunt stub of the nose.
    add_box(
        m,
        budget,
        b,
        [0.42, 0.785, 0.735],
        [0.58, 0.812, 0.756],
        rock.lighter(0.14),
    );
    for (lo, hi) in [(0.44, 0.478), (0.522, 0.56)] {
        add_box(m, budget, b, [lo, 0.752, 0.738], [hi, 0.775, 0.748], shade);
    }
    for (lo, hi) in [(0.42, 0.465), (0.535, 0.58)] {
        add_box(
            m,
            budget,
            b,
            [lo, 0.685, 0.738],
            [hi, 0.73, 0.752],
            skin.lighter(0.08),
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.478, 0.67, 0.738],
        [0.522, 0.77, 0.776],
        skin.darker(0.06),
    );
    add_box(
        m,
        budget,
        b,
        [0.479, 0.662, 0.738],
        [0.521, 0.676, 0.772],
        shade,
    );
    // The full lips with the dark line of the mouth between them, and the chin.
    add_box(
        m,
        budget,
        b,
        [0.455, 0.648, 0.738],
        [0.545, 0.662, 0.758],
        rock.lighter(0.16),
    );
    add_box(
        m,
        budget,
        b,
        [0.455, 0.639, 0.738],
        [0.545, 0.648, 0.752],
        shade,
    );
    add_box(
        m,
        budget,
        b,
        [0.46, 0.622, 0.738],
        [0.54, 0.639, 0.758],
        rock.lighter(0.12),
    );
    add_box(
        m,
        budget,
        b,
        [0.47, 0.60, 0.738],
        [0.53, 0.622, 0.752],
        skin,
    );
    // The weathered strata of the body, bands of harder and softer layers following the flanks.
    for k in 0..4 {
        let y = 0.14 + 0.09 * k as f32;
        let edge = (0.20 + 0.072 * (y - 0.07) / 0.43).min(0.24);
        for (lo, hi, inner) in [
            (edge - 0.004, edge + 0.012, RIGHT),
            (0.988 - edge, 1.004 - edge, LEFT),
        ] {
            add_open(
                m,
                budget,
                b,
                ([lo, y, 0.06], [hi, y + 0.025, 0.62]),
                [0.0; 4],
                rock.darker(0.14),
                &[DOWN, inner],
            );
        }
    }
    // The nemes' wings, flaring out behind the face with their outer edges sloping and ridged in
    // horizontal folds.
    for (lo, hi, left) in [(0.29, 0.35, true), (0.65, 0.71, false)] {
        let insets = if left {
            [0.5, 0.0, 0.1, 0.1]
        } else {
            [0.0, 0.5, 0.1, 0.1]
        };
        let inner = if left { RIGHT } else { LEFT };
        add_open(
            m,
            budget,
            b,
            ([lo, 0.62, 0.50], [hi, 0.87, 0.68]),
            insets,
            rock,
            &[inner],
        );
        for k in 0..5 {
            let y = 0.65 + 0.05 * k as f32;
            let slide = 0.03 * (y - 0.62) / 0.25;
            let (x0, x1) = if left {
                (lo + slide - 0.004, lo + slide + 0.01)
            } else {
                (hi - slide - 0.01, hi - slide + 0.004)
            };
            add_open(
                m,
                budget,
                b,
                ([x0, y, 0.52], [x1, y + 0.018, 0.66]),
                [0.0; 4],
                rock.darker(0.2),
                &[DOWN, inner],
            );
        }
    }
    // The nemes: the cloth over the crown with its stripes following its slope, and the two
    // lappets falling either side of the face onto the chest.
    add_open(
        m,
        budget,
        b,
        ([0.33, 0.82, 0.46], [0.67, 1.0, 0.76]),
        [0.2, 0.2, 0.15, 0.2],
        rock,
        &[DOWN],
    );
    // The underside of the cloth, over the brow only.
    let brim = [[0.33, 0.70], [0.67, 0.70], [0.67, 0.76], [0.33, 0.76]]
        .map(|[x, z]| b.point_at([x, 0.82, z]));
    add(m, budget, facing(&brim, DOWN), rock);
    for k in 0..5 {
        let y = 0.835 + 0.032 * k as f32;
        let half = 0.17 - 0.068 * (y - 0.82) / 0.18 - 0.012;
        let front = 0.76 - 0.2 * 0.30 * (y - 0.82) / 0.18;
        add_box(
            m,
            budget,
            b,
            [0.5 - half, y, front - 0.004],
            [0.5 + half, y + 0.012, front + 0.007],
            rock.darker(0.2),
        );
    }
    // Each lappet meets the cheek with no gap, so nothing shows behind the face.
    for (lo, hi, insets) in [
        (0.33, 0.41, [0.2, 0.0, 0.0, 0.0]),
        (0.59, 0.67, [0.0, 0.2, 0.0, 0.0]),
    ] {
        add_taper(
            m,
            budget,
            b,
            [lo, 0.52, 0.66],
            [hi, 0.84, 0.74],
            insets,
            rock.lighter(0.1),
        );
        for x in [lo + 0.02, lo + 0.05] {
            add_box(
                m,
                budget,
                b,
                [x, 0.52, 0.74],
                [x + 0.012, 0.82, 0.748],
                rock.darker(0.2),
            );
        }
    }
}

/// El Castillo, the Temple of Kukulcán at Chichén Itzá, in `b`, with the serpent balustrade of
/// the staircase on `+z`: a nine-tier stepped limestone pyramid, a staircase up the middle of
/// each of its four sides, and the square temple on top with a doorway in every face.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn el_castillo(b: Box3, budget: &mut Budget, m: &mut Model) {
    let rock = LIMESTONE.darker(0.12);
    let step = TOP / TIERS as f32;
    // The nine tiers, each a vertical-walled box narrower than the one below it.
    for k in 0..TIERS {
        // The lowest tier stands just inside the stairs' feet, so they share no wall.
        let inset = (0.04375 * k as f32).max(0.002);
        let colour = if k % 2 == 0 { rock } else { rock.lighter(0.08) };
        add_box(
            m,
            budget,
            b,
            [inset, step * k as f32, inset],
            [1.0 - inset, step * (k + 1) as f32, 1.0 - inset],
            colour,
        );
    }
    // A staircase up the middle of each side, stopping at the top platform.
    let stair = rock.lighter(0.16);
    let run = 0.35;
    let rise = |top: f32| [[0.0, 0.0], [step, 0.0], [top, run], [0.0, run]];
    let mirror_z = |outline: [[f32; 2]; 4]| outline.map(|[y, z]| [y, 1.0 - z]);
    add_side(m, budget, b, &rise(TOP), [0.42, 0.58], stair);
    add_side(m, budget, b, &mirror_z(rise(TOP)), [0.42, 0.58], stair);
    let sideways = [[0.0, 0.0], [0.0, step], [run, TOP], [run, 0.0]];
    add_front(m, budget, b, &sideways, [0.42, 0.58], stair);
    add_front(
        m,
        budget,
        b,
        &sideways.map(|[x, y]| [1.0 - x, y]),
        [0.42, 0.58],
        stair,
    );
    // The serpent balustrades on the stair facing `+z`, and the serpent heads at its foot.
    for (lo, hi, head) in [(0.40, 0.42, [0.39, 0.419]), (0.58, 0.60, [0.581, 0.61])] {
        add_side(
            m,
            budget,
            b,
            &mirror_z(rise(TOP + 0.012)).map(|[y, z]| [y, z - 0.001]),
            [lo, hi],
            rock.darker(0.1),
        );
        add_box(
            m,
            budget,
            b,
            [head[0], 0.0, 0.95],
            [head[1], 0.045, 1.0],
            rock.darker(0.2),
        );
    }
    // The temple on the platform, its doorways dark and its cornice a little proud.
    let (t0, t1) = (0.375, 0.625);
    let temple = add_box(
        m,
        budget,
        b,
        [t0, TOP, t0],
        [t1, 0.94, t1],
        rock.lighter(0.1),
    );
    add_box(
        m,
        budget,
        b,
        [t0 - 0.012, 0.94, t0 - 0.012],
        [t1 + 0.012, 0.97, t1 + 0.012],
        rock.darker(0.1),
    );
    add_box(
        m,
        budget,
        b,
        [0.42, 0.97, 0.42],
        [0.58, 1.0, 0.58],
        rock.lighter(0.1),
    );
    let dark = rock.darker(0.6);
    // The serpent columns framing the north doorway.
    for (lo, hi) in [(0.468, 0.478), (0.522, 0.532)] {
        add_box(
            m,
            budget,
            b,
            [lo, TOP, t1 - 0.012],
            [hi, 0.90, t1 + 0.012],
            rock.lighter(0.12),
        );
    }
    if temple {
        // The doorways, painted on the temple's four walls.
        let door = rect([0.455, 0.545], [TOP, 0.898]);
        for side in [On::Front(t1), On::Back(t0), On::Left(t0), On::Right(t1)] {
            mark(b, side, 0.004, &door, dark).lay(m, budget);
        }
    }
}

/// An original mourning angel in `b`, facing `+x`: a white figure on a
/// plinth and lawn, head bowed into both hands, in a fluted robe, its wings spread behind.
/// Spends `budget` in the order below, so the last pieces (the upper arms) drop first.
pub(super) fn mourning_angel(b: Box3, budget: &mut Budget, m: &mut Model) {
    let stone = swatch::WHITE;
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [1.0, 0.045, 1.0],
        swatch::GRASS,
    );
    m.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
    add_taper(
        m,
        budget,
        b,
        [0.24, 0.045, 0.24],
        [0.76, 0.24, 0.76],
        [0.08; 4],
        stone.darker(0.25),
    );
    // The robe: six-sided rings, every other corner pulled in at the hem for folds.
    add_rings(
        m,
        budget,
        b,
        &[
            (0.50, 0.24, [0.22, 0.25], 0.72),
            (0.50, 0.46, [0.13, 0.16], 0.80),
            (0.50, 0.63, [0.11, 0.12], 1.0),
            (0.50, 0.76, [0.11, 0.18], 1.0),
        ],
        stone,
    );
    // The wings, spread past the shoulders so they show from the front, tips at the top.
    let wing = [
        [0.72, 0.43],
        [0.95, 0.30],
        [1.00, 0.17],
        [0.93, 0.07],
        [0.76, 0.04],
        [0.30, 0.22],
        [0.55, 0.36],
    ];
    for outline in [wing, wing.map(|[y, z]| [y, 1.0 - z])] {
        add_side(m, budget, b, &outline, [0.34, 0.40], stone);
    }
    // The bowed head, its crown pushed forward, a tone darker than the hands.
    add_rings(
        m,
        budget,
        b,
        &[
            (0.51, 0.75, [0.05, 0.05], 1.0),
            (0.55, 0.86, [0.10, 0.10], 1.0),
            (0.55, 0.93, [0.04, 0.05], 1.0),
        ],
        stone.darker(0.2),
    );
    // Both hands over the face.
    for z in [[0.40, 0.492], [0.508, 0.60]] {
        add_taper(
            m,
            budget,
            b,
            [0.62, 0.76, z[0]],
            [0.69, 0.89, z[1]],
            [0.15; 4],
            stone,
        );
    }
    // The arms: forearms up to the hands, then upper arms from the shoulders to the elbows.
    let half = 0.034 * b.width();
    let elbow = |z: f32| b.point_at([0.66, 0.62, z]);
    for (hand, joint) in [(0.45, 0.36), (0.55, 0.64)] {
        let fore = strut(elbow(joint), b.point_at([0.65, 0.78, hand]), half, stone);
        m.try_add(budget, fore);
    }
    for (shoulder, joint) in [(0.34, 0.36), (0.66, 0.64)] {
        let upper = strut(
            b.point_at([0.50, 0.74, shoulder]),
            elbow(joint),
            half,
            stone.darker(0.05),
        );
        m.try_add(budget, upper);
    }
}

/// Adds a closed six-sided loft through `rings` (the centre's `x` share, the height share, the
/// `[x, z]` radii as shares, and the share of the radius every other corner keeps) when `budget`
/// can pay.
fn add_rings(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    rings: &[(f32, f32, [f32; 2], f32)],
    colour: Colour,
) {
    let rings: Vec<Vec<[f32; 3]>> = rings
        .iter()
        .map(|&(x, y, [rx, rz], pinch)| {
            (0..6u8)
                .map(|k| {
                    let angle = TAU * f32::from(k) / 6.0;
                    let r = if k % 2 == 0 { 1.0 } else { pinch };
                    b.point_at([x + r * rx * angle.cos(), y, 0.5 + r * rz * angle.sin()])
                })
                .collect()
        })
        .collect();
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        add(m, budget, solid, colour);
    }
}
