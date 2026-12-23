//! The complex landmarks: the Pentagon, the Taj Mahal and Tower Bridge.

use core::f32::consts::TAU;

use crate::parts::bands::paint;
use crate::parts::cable::strut;
use crate::prelude::*;
use crate::solid::{strip, taper_box};

use super::{add, add_box, add_outline_tier, part, upright};

/// Likeness colour: Indiana limestone walls.
const LIMESTONE: Colour = Colour::hex(0xb8_ac_94);
/// Likeness colour: flat slate-grey roofs.
const SLATE: Colour = Colour::hex(0x6e_72_7a);
/// Likeness colour: the small central plaza paving.
const PLAZA: Colour = Colour::hex(0xc8_c0_a8);
/// Likeness colour: white marble.
const MARBLE: Colour = swatch::WHITE;
/// Likeness colour: red sandstone.
const SANDSTONE: Colour = Colour::hex(0xa0_50_3c);
/// Likeness colour: the dark pointed arches.
const ARCH_DARK: Colour = Colour::hex(0x4a_4a_52);
/// Likeness colour: granite and Portland stone cladding.
const STONE: Colour = Colour::hex(0x8c_8a_88);
/// Likeness colour: steep slate roofs.
const SLATE_ROOF: Colour = Colour::hex(0x4e_54_60);
/// Likeness colour: blue-painted ironwork, on walkway and girder faces only.
const IRON_BLUE: Colour = Colour::hex(0x4a_72_b0);

/// A regular pentagon in `[x, z]` shares at `scale` (1 fills the box; a vertex points at `+x`
/// and the centroid is at `(0.4472, 0.5)`).
fn pent(scale: f32) -> [[f32; 2]; 5] {
    let mut points = [[0.0; 2]; 5];
    for (k, point) in points.iter_mut().enumerate() {
        let a = TAU * k as f32 / 5.0;
        *point = [
            0.4472 + scale * ((a.cos() + 0.809) / 1.809 - 0.4472),
            0.5 + scale * ((a.sin() + 0.951) / 1.902 - 0.5),
        ];
    }
    points
}

/// The closed loop of `points` (`[x, z]` shares) at height share `y` of `b`, in world points,
/// first point repeated.
fn closed_loop(b: Box3, points: &[[f32; 2]], y: f32) -> Vec<[f32; 3]> {
    let mut loop_points: Vec<[f32; 3]> =
        points.iter().map(|&[x, z]| b.point_at([x, y, z])).collect();
    if let Some(&first) = loop_points.first() {
        loop_points.push(first);
    }
    loop_points
}

/// The Pentagon in `b`: five concentric pentagonal rings (A to E) of five storeys with light
/// courts between them, joined by radial corridors, round a pentagonal courtyard with a
/// small central plaza; Indiana limestone walls under flat slate-grey roofs.
pub(super) fn pentagon(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_outline_tier(
        m,
        budget,
        b,
        &pent(1.0),
        [0.0, 0.08],
        [1.0, 1.0],
        swatch::GRASS.darker(0.1),
    );
    for (out, inn) in [
        (1.00, 0.93),
        (0.89, 0.82),
        (0.78, 0.71),
        (0.67, 0.60),
        (0.56, 0.49),
    ] {
        let (outer, inner) = (pent(out), pent(inn));
        let top_outer = closed_loop(b, &outer, 1.0);
        let foot_outer = closed_loop(b, &outer, 0.08);
        add(m, budget, strip(&top_outer, &foot_outer), LIMESTONE);
        let top_inner = closed_loop(b, &inner, 1.0);
        let foot_inner = closed_loop(b, &inner, 0.08);
        add(
            m,
            budget,
            strip(&top_inner, &foot_inner),
            LIMESTONE.darker(0.14),
        );
        add(m, budget, strip(&top_outer, &top_inner), SLATE);
    }
    add_outline_tier(
        m,
        budget,
        b,
        &pent(0.49),
        [0.08, 0.10],
        [1.0, 1.0],
        swatch::GRASS.lighter(0.1),
    );
    add_outline_tier(m, budget, b, &pent(0.12), [0.10, 0.13], [1.0, 1.0], PLAZA);
    m.ground(GroundKind::Grass, |c| {
        c == swatch::GRASS.darker(0.1).0 || c == swatch::GRASS.lighter(0.1).0
    })
    .ground(GroundKind::Tarmac, |c| c == PLAZA.0);
    // Five radial corridors on the vertex directions, widened by ±0.02 shares across.
    let inner = pent(0.49);
    let outer = pent(0.93);
    for (k, (&inn, &out)) in inner.iter().zip(outer.iter()).enumerate() {
        let a = TAU * k as f32 / 5.0;
        let perp = [a.sin(), -a.cos()];
        let widen = |point: [f32; 2], sign: f32| {
            [
                point[0] + sign * 0.02 * perp[0],
                point[1] + sign * 0.02 * perp[1],
            ]
        };
        let quad = [
            widen(inn, 1.0),
            widen(out, 1.0),
            widen(out, -1.0),
            widen(inn, -1.0),
        ];
        add_outline_tier(
            m,
            budget,
            b,
            &quad,
            [0.08, 0.55],
            [1.0, 1.0],
            LIMESTONE.darker(0.08),
        );
    }
}

/// Adds a dark pointed-arch panel: the `[x, y]` share profile `profile` extruded along `z`
/// over the share range `z`, just proud of an iwan's `±z` face, when `budget` can pay.
fn add_arch_z(m: &mut Model, budget: &mut Budget, b: Box3, profile: &[[f32; 2]], z: [f32; 2]) {
    let points: Vec<[f32; 2]> = profile
        .iter()
        .map(|&[x, y]| {
            let p = b.point_at([x, y, 0.0]);
            [p[0], p[1]]
        })
        .collect();
    let span = b.point_at([0.0, 0.0, z[0]])[2]..b.point_at([0.0, 0.0, z[1]])[2];
    if let Ok(outline) = Profile::poly(&points)
        && let Ok(solid) = Solid::extrude(&outline, Axis::Z, span, Caps::Both)
    {
        add(m, budget, solid, ARCH_DARK);
    }
}

/// Adds a dark pointed-arch panel: the `[y, z]` share profile `profile` extruded along `x`
/// over the share range `x`, just proud of an iwan's `±x` face, when `budget` can pay.
fn add_arch_x(m: &mut Model, budget: &mut Budget, b: Box3, profile: &[[f32; 2]], x: [f32; 2]) {
    let points: Vec<[f32; 2]> = profile
        .iter()
        .map(|&[y, z]| {
            let p = b.point_at([0.0, y, z]);
            [p[1], p[2]]
        })
        .collect();
    let span = b.point_at([x[0], 0.0, 0.0])[0]..b.point_at([x[1], 0.0, 0.0])[0];
    if let Ok(outline) = Profile::poly(&points)
        && let Ok(solid) = Solid::extrude(&outline, Axis::X, span, Caps::Both)
    {
        add(m, budget, solid, ARCH_DARK);
    }
}

/// The Taj Mahal in `b`: a white marble mausoleum on a square plinth, its square body with
/// chamfered corners carrying a bulbous central dome on a drum between four small domed
/// chhatris, a tall pointed arch (iwan) in the middle of each face, and a slender minaret at
/// each plinth corner; the red sandstone mosque and its twin, the jawab, flank the platform.
pub(super) fn taj_mahal(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        b,
        [0.20, 0.0, 0.0],
        [0.80, 0.06, 1.0],
        MARBLE.darker(0.06),
    );
    let body: [[f32; 2]; 8] = [
        [0.39, 0.14],
        [0.61, 0.14],
        [0.68, 0.24],
        [0.68, 0.76],
        [0.61, 0.86],
        [0.39, 0.86],
        [0.32, 0.76],
        [0.32, 0.24],
    ];
    add_outline_tier(m, budget, b, &body, [0.06, 0.50], [1.0, 1.0], MARBLE);
    add_outline_tier(
        m,
        budget,
        b,
        &body,
        [0.50, 0.53],
        [1.0, 0.97],
        MARBLE.darker(0.05),
    );
    // The drum and the bulbous central dome with its gold finial.
    add(
        m,
        budget,
        upright(b, [0.5, 0.5], [0.53, 0.62], 1.45, 1.0, 8),
        MARBLE.darker(0.04),
    );
    for (y, r, top) in [
        ([0.62, 0.72], 1.55, 0.95),
        ([0.72, 0.775], 1.47, 0.78),
        ([0.775, 0.83], 1.15, 0.52),
        ([0.83, 0.875], 0.60, 0.30),
    ] {
        add(m, budget, upright(b, [0.5, 0.5], y, r, top, 8), MARBLE);
    }
    add(
        m,
        budget,
        upright(b, [0.5, 0.5], [0.875, 1.0], 0.10, 0.3, 6),
        swatch::GOLD,
    );
    // A slender minaret at each plinth corner.
    for at in [[0.22, 0.04], [0.78, 0.04], [0.22, 0.96], [0.78, 0.96]] {
        add(
            m,
            budget,
            upright(b, at, [0.06, 0.80], 0.38, 0.78, 8),
            MARBLE,
        );
        add(
            m,
            budget,
            upright(b, at, [0.80, 0.84], 0.45, 1.0, 8),
            MARBLE,
        );
        add(
            m,
            budget,
            upright(b, at, [0.84, 0.90], 0.42, 0.2, 8),
            MARBLE.darker(0.04),
        );
    }
    // The protruding iwan slabs in the middle of each face.
    for (lo, hi) in [
        ([0.40, 0.06, 0.10], [0.60, 0.52, 0.14]),
        ([0.40, 0.06, 0.86], [0.60, 0.52, 0.90]),
        ([0.29, 0.06, 0.40], [0.32, 0.52, 0.60]),
        ([0.68, 0.06, 0.40], [0.71, 0.52, 0.60]),
    ] {
        add_box(m, budget, b, lo, hi, MARBLE.darker(0.02));
    }
    // The dark pointed arches on the iwan faces.
    let arch_z: [[f32; 2]; 5] = [
        [0.43, 0.06],
        [0.57, 0.06],
        [0.57, 0.30],
        [0.50, 0.46],
        [0.43, 0.30],
    ];
    add_arch_z(m, budget, b, &arch_z, [0.90, 0.904]);
    add_arch_z(m, budget, b, &arch_z, [0.096, 0.10]);
    let arch_x: [[f32; 2]; 5] = [
        [0.06, 0.45],
        [0.06, 0.55],
        [0.30, 0.55],
        [0.46, 0.50],
        [0.30, 0.45],
    ];
    add_arch_x(m, budget, b, &arch_x, [0.286, 0.29]);
    add_arch_x(m, budget, b, &arch_x, [0.71, 0.714]);
    // The four small domed chhatris round the drum.
    for [x, z] in [[0.38, 0.24], [0.62, 0.24], [0.38, 0.76], [0.62, 0.76]] {
        add_box(
            m,
            budget,
            b,
            [x - 0.03, 0.53, z - 0.045],
            [x + 0.03, 0.60, z + 0.045],
            MARBLE,
        );
        add(
            m,
            budget,
            upright(b, [x, z], [0.60, 0.68], 0.55, 0.35, 8),
            MARBLE.darker(0.03),
        );
    }
    // The flanking sandstone halls with their marble domes.
    for (x_centre, lo, hi) in [
        (0.09, [0.0, 0.0, 0.20], [0.18, 0.22, 0.80]),
        (0.91, [0.82, 0.0, 0.20], [1.0, 0.22, 0.80]),
    ] {
        add_box(m, budget, b, lo, hi, SANDSTONE);
        for (z, y, r) in [
            (0.35, [0.22, 0.30], 0.55),
            (0.50, [0.22, 0.32], 0.65),
            (0.65, [0.22, 0.30], 0.55),
        ] {
            add(m, budget, upright(b, [x_centre, z], y, r, 0.70, 6), MARBLE);
        }
    }
}

/// Adds the girder box over the shares `lo` to `hi` of `b`: blue-painted ironwork on its side
/// faces and `level` on its top and bottom, so no level face draws as water, when `budget` can
/// pay for each face.
fn add_girder(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    level: Colour,
) {
    if let Some(piece) = part(b, lo, hi) {
        for face in [BoxFace::N, BoxFace::S, BoxFace::E, BoxFace::W] {
            m.try_add(budget, paint(&piece.face_frame(face), IRON_BLUE, &[]));
        }
        m.try_add(budget, paint(&piece.face_frame(BoxFace::Top), level, &[]));
        m.try_add(
            budget,
            paint(&piece.face_frame(BoxFace::Bottom), level, &[]),
        );
    }
}

/// Tower Bridge in `b`: two Gothic Revival towers about 65 m high, clad in granite and Portland
/// stone with a turret at each corner and a steep slate roof, joined at the top by high-level
/// walkways, the bascule roadway passing between them and a suspension side span running out
/// from each tower to the shore; the ironwork is painted blue and white.
pub(super) fn tower_bridge(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        b,
        [0.18, 0.14, 0.0],
        [0.82, 0.17, 1.0],
        swatch::ASPHALT,
    );
    m.ground(GroundKind::Tarmac, |c| c == swatch::ASPHALT.0);
    for (z0, z1) in [(0.20, 0.33), (0.67, 0.80)] {
        add_box(m, budget, b, [0.0, 0.0, z0], [0.30, 0.74, z1], STONE);
        add_box(m, budget, b, [0.70, 0.0, z0], [1.0, 0.74, z1], STONE);
        add_box(
            m,
            budget,
            b,
            [0.30, 0.50, z0],
            [0.70, 0.74, z1],
            STONE.darker(0.05),
        );
        add_box(
            m,
            budget,
            b,
            [0.04, 0.74, z0 + 0.01],
            [0.96, 0.84, z1 - 0.01],
            STONE.lighter(0.08),
        );
        if let Some(roof) = part(b, [0.12, 0.84, z0 + 0.015], [0.88, 1.0, z1 - 0.015]) {
            add(
                m,
                budget,
                taper_box([0.25, 0.25, 0.25, 0.25], true).fit_box(roof),
                SLATE_ROOF,
            );
        }
        for [x, z] in [
            [0.07, z0 + 0.015],
            [0.93, z0 + 0.015],
            [0.07, z1 - 0.015],
            [0.93, z1 - 0.015],
        ] {
            add(
                m,
                budget,
                upright(b, [x, z], [0.74, 0.90], 0.20, 0.8, 6),
                STONE.lighter(0.04),
            );
            add(
                m,
                budget,
                upright(b, [x, z], [0.90, 0.96], 0.22, 0.0, 6),
                SLATE_ROOF,
            );
        }
    }
    // The high-level walkway between the towers: a dark deck, its top where the films stand
    // people, over girders with blue sides.
    add_box(
        m,
        budget,
        b,
        [0.10, 0.58, 0.33],
        [0.90, 0.63, 0.67],
        swatch::ASPHALT,
    );
    add_girder(
        m,
        budget,
        b,
        [0.10, 0.54, 0.33],
        [0.90, 0.58, 0.67],
        swatch::WHITE.darker(0.1),
    );
    // The bascule roadway girders between the towers.
    add_girder(
        m,
        budget,
        b,
        [0.14, 0.10, 0.33],
        [0.20, 0.20, 0.67],
        swatch::ASPHALT,
    );
    add_girder(
        m,
        budget,
        b,
        [0.80, 0.10, 0.33],
        [0.86, 0.20, 0.67],
        swatch::ASPHALT,
    );
    // The suspension chains out from each tower to the shore.
    for x in [0.04, 0.96] {
        m.try_add(
            budget,
            strut(
                b.point_at([x, 0.70, 0.20]),
                b.point_at([x, 0.19, 0.0]),
                0.05,
                IRON_BLUE.darker(0.1),
            ),
        );
        m.try_add(
            budget,
            strut(
                b.point_at([x, 0.70, 0.80]),
                b.point_at([x, 0.19, 1.0]),
                0.05,
                IRON_BLUE.darker(0.1),
            ),
        );
    }
}
