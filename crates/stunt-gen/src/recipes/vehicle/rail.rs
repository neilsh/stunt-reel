//! Rail kinds of the vehicle recipe: freight cars, a coach, a caboose and a diesel.

use super::truck::pane;
use super::{Cx, Feature, box_piece, night_box_piece, rod_piece, shade, tapered_piece};
use crate::parts::body::{Section, body};
use crate::parts::wheel::bogie;
use crate::prelude::*;
use crate::solid::{Caps, SideShading, Solid, facing};

/// Two two-axle bogies under a rail car, as black-framed small wheels.
pub(super) fn bogies(cx: &Cx) -> Vec<Model> {
    let wheel = cx.wheel(0.09, 0.14, 0.4);
    vec![
        bogie(
            cx.at([0.10, 0.90], [0.0, 0.26], [0.04, 0.30]),
            wheel,
            swatch::BLACK,
            swatch::TYRE,
            swatch::CHROME,
        ),
        bogie(
            cx.at([0.10, 0.90], [0.0, 0.26], [0.70, 0.96]),
            wheel,
            swatch::BLACK,
            swatch::TYRE,
            swatch::CHROME,
        ),
    ]
}

/// A freight box car on two bogies: plain, ribbed, doored, or opened over a missile.
pub(super) fn box_car(cx: &Cx) -> Vec<Model> {
    if cx.has(Feature::Missile) {
        return missile_car(cx);
    }
    let mut pieces = box_car_body(cx);
    let roof = if cx.has(Feature::RoundRoof) {
        arch_roof(cx, [0.03, 0.97])
    } else {
        tapered_piece(
            cx,
            [0.12, 0.88],
            [0.88, 0.97],
            [0.03, 0.97],
            [0.3, 0.3, 0.0, 0.0],
            shade(cx.paint, 0.15),
        )
    };
    pieces.insert(2, roof);
    pieces
}

/// Walls bulging to the belt line, chamfered at both ends, from `y` 0.22 to 0.84.
fn bevelled_walls(cx: &Cx, z: [f32; 2]) -> Model {
    let ring = |at: f32, half: f32| Section {
        at,
        y0: 0.0,
        belt: 0.5,
        y1: 1.0,
        bottom: half,
        shoulder: half + 0.02,
        top: half,
    };
    body(
        cx.at([0.0, 1.0], [0.22, 0.84], z),
        &[
            ring(0.0, 0.66),
            ring(0.03, 0.76),
            ring(0.97, 0.76),
            ring(1.0, 0.66),
        ],
        cx.paint,
    )
}

/// A roof of five facets over the bevelled walls, in the trim or a darker paint.
fn arch_roof(cx: &Cx, z: [f32; 2]) -> Model {
    let colour = if cx.has_trim {
        cx.trim
    } else {
        shade(cx.paint, 0.2)
    };
    let ring = |z: f32| {
        [
            [0.10, 0.84],
            [0.90, 0.84],
            [0.84, 0.93],
            [0.64, 0.99],
            [0.36, 0.99],
            [0.16, 0.93],
        ]
        .map(|[x, y]| cx.pt(x, y, z))
        .to_vec()
    };
    let mut model = Model::new();
    if let Ok(solid) = Solid::loft(&[ring(z[0]), ring(z[1])], Caps::Both, SideShading::Faceted) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// How far a round-roofed car's side details move out to clear its bulging walls.
fn proud(cx: &Cx) -> f32 {
    if cx.has(Feature::RoundRoof) {
        0.012
    } else {
        0.0
    }
}

/// A box car's underframe, walls, bogies, door and ribs, without a roof.
fn box_car_body(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.22, 0.78], [0.14, 0.22], [0.02, 0.98], swatch::BLACK),
        if cx.has(Feature::RoundRoof) {
            bevelled_walls(cx, [0.03, 0.97])
        } else {
            box_piece(cx, [0.12, 0.88], [0.22, 0.88], [0.03, 0.97], cx.paint)
        },
    ];
    pieces.extend(bogies(cx));
    let out = proud(cx);
    if cx.has(Feature::Door) {
        for x in [[0.115 - out, 0.12 - out], [0.88 + out, 0.885 + out]] {
            pieces.push(box_piece(
                cx,
                x,
                [0.28, 0.80],
                [0.40, 0.60],
                shade(cx.paint, 0.12),
            ));
        }
    }
    if cx.has(Feature::Ribs) {
        // Ribs stop under a round roof's lower eaves.
        let rib_top = if cx.has(Feature::RoundRoof) {
            0.82
        } else {
            0.86
        };
        for i in 0..8 {
            let z = 0.09 + i as f32 * 0.102;
            for x in [[0.116 - out, 0.120 - out], [0.880 + out, 0.884 + out]] {
                pieces.push(box_piece(
                    cx,
                    x,
                    [0.26, rib_top],
                    [z, z + 0.03],
                    shade(cx.paint, 0.2),
                ));
            }
        }
    }
    pieces
}

/// The plain box car with its roof doors swung open over a missile.
fn missile_car(cx: &Cx) -> Vec<Model> {
    // The open doors widen the row's box, so the car keeps the plain box car's width inside it.
    let car = cx.narrowed([0.08, 0.92]);
    let mut pieces = box_car_body(&car);
    pieces.push(box_piece(
        &car,
        [0.15, 0.85],
        [0.88, 0.885],
        [0.045, 0.955],
        swatch::BLACK,
    ));
    let round = |at: f32| Section {
        at,
        y0: 0.0,
        belt: 0.5,
        y1: 1.0,
        bottom: 0.42,
        shoulder: 1.0,
        top: 0.42,
    };
    let point = Section {
        at: 1.0,
        y0: 0.44,
        belt: 0.5,
        y1: 0.56,
        bottom: 0.08,
        shoulder: 0.15,
        top: 0.08,
    };
    pieces.push(body(
        cx.at([0.36, 0.64], [0.73, 0.97], [0.08, 0.78]),
        &[round(0.0), round(1.0)],
        swatch::CHROME,
    ));
    pieces.push(body(
        cx.at([0.36, 0.64], [0.73, 0.97], [0.78, 0.94]),
        &[round(0.0), point],
        swatch::RED,
    ));
    for x in [[0.30, 0.36], [0.64, 0.70]] {
        pieces.push(box_piece(cx, x, [0.885, 0.905], [0.08, 0.20], swatch::RED));
    }
    for (hinge, tip) in [(0.18, 0.0), (0.82, 1.0)] {
        let ring = |z: f32| {
            [[hinge, 0.875], [tip, 0.94], [tip, 0.97], [hinge, 0.905]]
                .map(|[x, y]| cx.pt(x, y, z))
                .to_vec()
        };
        let mut door = Model::new();
        if let Ok(solid) = Solid::loft(&[ring(0.04), ring(0.96)], Caps::Both, SideShading::Faceted)
        {
            door.add(solid, shade(cx.paint, 0.15), Look::Flat);
        }
        pieces.push(door);
    }
    pieces
}

/// A wooden caboose with an overhanging roof, an off-centre cupola and railed end platforms.
pub(super) fn caboose(cx: &Cx) -> Vec<Model> {
    let glass = if cx.has_trim { cx.trim } else { swatch::GLASS };
    let dark = shade(cx.paint, 0.2);
    let mut pieces = vec![
        box_piece(
            cx,
            [0.22, 0.78],
            [0.14, 0.20],
            [0.012, 0.988],
            swatch::BLACK,
        ),
        box_piece(cx, [0.14, 0.86], [0.20, 0.68], [0.09, 0.91], cx.paint),
        box_piece(cx, [0.08, 0.92], [0.68, 0.73], [0.02, 0.98], dark),
        box_piece(cx, [0.20, 0.80], [0.73, 0.91], [0.60, 0.84], cx.paint),
        tapered_piece(
            cx,
            [0.14, 0.86],
            [0.91, 0.95],
            [0.56, 0.88],
            [0.15, 0.15, 0.0, 0.0],
            dark,
        ),
    ];
    pieces.extend(bogies(cx));
    // Green window frames with a pane proud of each, under a small awning.
    for z in [0.20, 0.34, 0.66, 0.80] {
        for (frame, pane, awning) in [
            ([0.128, 0.14], [0.122, 0.128], [0.09, 0.14]),
            ([0.86, 0.872], [0.872, 0.878], [0.86, 0.91]),
        ] {
            pieces.push(box_piece(
                cx,
                frame,
                [0.38, 0.57],
                [z - 0.045, z + 0.045],
                swatch::GREEN,
            ));
            pieces.push(box_piece(
                cx,
                pane,
                [0.405, 0.545],
                [z - 0.03, z + 0.03],
                glass,
            ));
            pieces.push(box_piece(
                cx,
                awning,
                [0.58, 0.61],
                [z - 0.055, z + 0.055],
                dark,
            ));
        }
    }
    for (frame, pane) in [
        ([0.188, 0.20], [0.182, 0.188]),
        ([0.80, 0.812], [0.812, 0.818]),
    ] {
        pieces.push(box_piece(
            cx,
            frame,
            [0.76, 0.89],
            [0.63, 0.81],
            swatch::GREEN,
        ));
        pieces.push(box_piece(cx, pane, [0.78, 0.87], [0.645, 0.795], glass));
    }
    for (frame, pane) in [
        ([0.594, 0.60], [0.590, 0.594]),
        ([0.84, 0.846], [0.846, 0.850]),
    ] {
        pieces.push(box_piece(
            cx,
            [0.30, 0.70],
            [0.76, 0.89],
            frame,
            swatch::GREEN,
        ));
        pieces.push(box_piece(cx, [0.34, 0.66], [0.78, 0.87], pane, glass));
    }
    // Black roof walks either side of the cupola.
    for x in [[0.28, 0.42], [0.58, 0.72]] {
        for z in [[0.03, 0.55], [0.89, 0.97]] {
            pieces.push(box_piece(cx, x, [0.73, 0.75], z, swatch::BLACK));
        }
    }
    // End doors, platform steps, gold railings and the curved grab rails.
    for z in [[0.084, 0.09], [0.91, 0.916]] {
        pieces.push(box_piece(cx, [0.40, 0.60], [0.22, 0.60], z, dark));
    }
    for x in [[0.14, 0.26], [0.74, 0.86]] {
        for z in [[0.0, 0.07], [0.93, 1.0]] {
            pieces.push(box_piece(cx, x, [0.08, 0.12], z, cx.paint));
            // Top below the underframe top (y 0.20) it overlaps, so the faces share no plane.
            pieces.push(box_piece(cx, x, [0.12, 0.19], z, dark));
        }
    }
    let thin = 0.014 * cx.b.width();
    for z in [0.012, 0.988] {
        for x in [0.20, 0.50, 0.80] {
            pieces.push(rod_piece(
                cx,
                [x, 0.20, z],
                [x, 0.44, z],
                thin,
                4,
                swatch::GOLD,
            ));
        }
        pieces.push(rod_piece(
            cx,
            [0.19, 0.44, z],
            [0.81, 0.44, z],
            thin,
            4,
            swatch::GOLD,
        ));
    }
    for x in [0.125, 0.875] {
        for (corner, foot) in [(0.10, 0.17), (0.90, 0.83)] {
            pieces.push(rod_piece(
                cx,
                [x, 0.50, corner],
                [x, 0.23, foot],
                thin,
                4,
                swatch::GOLD,
            ));
        }
    }
    pieces.push(box_piece(
        cx,
        [0.36, 0.64],
        [0.05, 0.14],
        [0.42, 0.58],
        swatch::BLACK,
    ));
    if cx.has(Feature::Stack) {
        for (y, radius) in [([0.73, 0.98], 0.025), ([0.98, 1.0], 0.04)] {
            pieces.push(rod_piece(
                cx,
                [0.66, y[0], 0.48],
                [0.66, y[1], 0.48],
                radius * cx.b.width(),
                6,
                swatch::BLACK,
            ));
        }
    }
    pieces
}

/// A passenger coach with a glass window band, two doors and coupler stubs.
pub(super) fn coach(cx: &Cx) -> Vec<Model> {
    let round = cx.has(Feature::RoundRoof);
    let mut pieces = vec![box_piece(
        cx,
        [0.22, 0.78],
        [0.14, 0.22],
        [0.02, 0.98],
        swatch::BLACK,
    )];
    if round {
        pieces.push(bevelled_walls(cx, [0.02, 0.98]));
        pieces.push(arch_roof(cx, [0.02, 0.98]));
    } else {
        pieces.push(box_piece(
            cx,
            [0.12, 0.88],
            [0.22, 0.86],
            [0.02, 0.98],
            cx.paint,
        ));
        pieces.push(tapered_piece(
            cx,
            [0.12, 0.88],
            [0.86, 0.92],
            [0.02, 0.98],
            [0.22, 0.22, 0.0, 0.0],
            cx.paint,
        ));
    }
    pieces.extend(bogies(cx));
    let out = proud(cx);
    for i in 0..9 {
        let z = 0.08 + i as f32 * 0.10;
        for x in [[0.116 - out, 0.120 - out], [0.880 + out, 0.884 + out]] {
            pieces.push(box_piece(cx, x, [0.52, 0.74], [z, z + 0.06], swatch::GLASS));
        }
    }
    for z in [[0.12, 0.20], [0.80, 0.88]] {
        // The door window stands proud of the door panel under it.
        for (x, window) in [
            ([0.112 - out, 0.120 - out], [0.100 - out, 0.120 - out]),
            ([0.880 + out, 0.888 + out], [0.880 + out, 0.900 + out]),
        ] {
            pieces.push(box_piece(cx, x, [0.26, 0.76], z, shade(cx.paint, 0.12)));
            pieces.push(box_piece(
                cx,
                window,
                [0.52, 0.70],
                [z[0] + 0.015, z[1] - 0.015],
                swatch::GLASS,
            ));
        }
    }
    // A round-roofed coach takes its trim on the roof, so it has no trim band.
    if !round {
        for x in [[0.116, 0.120], [0.880, 0.884]] {
            pieces.push(box_piece(cx, x, [0.76, 0.80], [0.04, 0.96], cx.trim));
        }
    }
    if cx.has(Feature::Star) {
        pieces.push(side_stars(cx, [0.11 - out, 0.89 + out]));
    }
    for z in [[0.0, 0.02], [0.98, 1.0]] {
        pieces.push(box_piece(cx, [0.45, 0.55], [0.22, 0.30], z, swatch::BLACK));
    }
    pieces
}

/// A five-point red star at mid-length on each side, on the planes at the `x` shares.
fn side_stars(cx: &Cx, x: [f32; 2]) -> Model {
    let [_, height, length] = cx.b.size();
    let radius = 0.11 * height;
    let mut model = Model::new();
    for (side, out) in [(x[0], -1.0f32), (x[1], 1.0)] {
        let at = |s: f32, t: f32| cx.pt(side, 0.39 + t / height, 0.5 + s / length);
        let mut ring = vec![at(0.0, 0.0)];
        for k in 0..=10 {
            let angle = std::f32::consts::TAU * (k % 10) as f32 / 10.0;
            let r = if k % 2 == 0 { radius } else { 0.4 * radius };
            ring.push(at(r * angle.sin(), r * angle.cos()));
        }
        model.add(facing(&ring, [out, 0.0, 0.0]), swatch::RED, Look::Flat);
    }
    model
}

/// A freight hood diesel with a short nose, a raised cab, railed walkways and a trim sill; a wedge
/// cab turns it into a passenger diesel.
pub(super) fn locomotive(cx: &Cx) -> Vec<Model> {
    if cx.has(Feature::WedgeCab) {
        return wedge_cab_diesel(cx);
    }
    let dark = shade(cx.paint, 0.2);
    let band = if cx.has_trim { cx.trim } else { cx.paint };
    let mut pieces = vec![
        box_piece(cx, [0.16, 0.84], [0.16, 0.24], [0.02, 0.98], swatch::BLACK),
        box_piece(cx, [0.12, 0.88], [0.24, 0.31], [0.03, 0.97], band),
        // Long hood, radiator wings at its tail, cab, then the short nose.
        box_piece(cx, [0.25, 0.75], [0.31, 0.76], [0.04, 0.64], cx.paint),
        box_piece(cx, [0.17, 0.83], [0.66, 0.82], [0.04, 0.19], cx.paint),
        box_piece(cx, [0.16, 0.84], [0.31, 0.93], [0.64, 0.80], cx.paint),
        tapered_piece(
            cx,
            [0.16, 0.84],
            [0.93, 1.0],
            [0.64, 0.80],
            [0.2, 0.2, 0.0, 0.0],
            dark,
        ),
        box_piece(cx, [0.24, 0.76], [0.31, 0.70], [0.80, 0.86], cx.paint),
        box_piece(cx, [0.24, 0.76], [0.31, 0.70], [0.86, 0.92], band),
    ];
    let wheel = cx.wheel(0.09, 0.12, 0.35);
    for z in [[0.06, 0.28], [0.68, 0.90]] {
        pieces.push(bogie(
            cx.at([0.10, 0.90], [0.0, 0.24], z),
            wheel,
            swatch::BLACK,
            swatch::TYRE,
            swatch::CHROME,
        ));
    }
    pieces.push(box_piece(
        cx,
        [0.26, 0.74],
        [0.03, 0.16],
        [0.36, 0.62],
        swatch::NAVY_GREY,
    ));
    // Snow plow under the front walkway and a plain pilot at the tail.
    pieces.push(tapered_piece(
        cx,
        [0.14, 0.86],
        [0.04, 0.20],
        [0.94, 1.0],
        [0.0, 0.0, 0.0, 0.5],
        swatch::BLACK,
    ));
    pieces.push(box_piece(
        cx,
        [0.20, 0.80],
        [0.10, 0.20],
        [0.0, 0.04],
        swatch::BLACK,
    ));
    // Windscreens above the nose and a side window each side.
    for x in [[0.22, 0.46], [0.54, 0.78]] {
        pieces.push(box_piece(cx, x, [0.74, 0.87], [0.80, 0.806], swatch::GLASS));
    }
    for x in [[0.150, 0.16], [0.84, 0.850]] {
        pieces.push(box_piece(cx, x, [0.70, 0.85], [0.68, 0.76], swatch::GLASS));
    }
    pieces.push(night_box_piece(
        cx,
        [0.44, 0.56],
        [0.88, 0.92],
        [0.80, 0.81],
        swatch::WHITE,
    ));
    // Louvre panels, radiator grilles and roof fans.
    for x in [[0.242, 0.25], [0.75, 0.758]] {
        for z in [[0.24, 0.30], [0.33, 0.39], [0.52, 0.60]] {
            pieces.push(box_piece(cx, x, [0.50, 0.70], z, dark));
        }
    }
    for x in [[0.164, 0.17], [0.83, 0.836]] {
        pieces.push(box_piece(cx, x, [0.69, 0.79], [0.06, 0.17], swatch::BLACK));
    }
    for z in [[0.07, 0.16], [0.24, 0.33]] {
        let y = if z[0] < 0.2 {
            [0.82, 0.85]
        } else {
            [0.76, 0.79]
        };
        pieces.push(box_piece(cx, [0.36, 0.64], y, z, swatch::GREY));
    }
    pieces.push(box_piece(
        cx,
        [0.40, 0.60],
        [0.76, 0.84],
        [0.44, 0.52],
        swatch::BLACK,
    ));
    // Handrails along both walkways and across both ends.
    let thin = 0.012 * cx.b.width();
    for x in [0.13, 0.87] {
        pieces.push(rod_piece(
            cx,
            [x, 0.52, 0.04],
            [x, 0.52, 0.63],
            thin,
            4,
            swatch::CHROME,
        ));
        for z in [0.04, 0.19, 0.34, 0.49, 0.63, 0.96] {
            pieces.push(rod_piece(
                cx,
                [x, 0.31, z],
                [x, 0.52, z],
                thin,
                4,
                swatch::CHROME,
            ));
        }
    }
    for z in [0.035, 0.965] {
        pieces.push(rod_piece(
            cx,
            [0.13, 0.52, z],
            [0.87, 0.52, z],
            thin,
            4,
            swatch::WHITE,
        ));
    }
    pieces
}

/// A passenger diesel with a sloped wedge cab: the hull in paint, the cab and roof sweep in trim,
/// a thin red stripe and two two-axle trucks.
fn wedge_cab_diesel(cx: &Cx) -> Vec<Model> {
    let section = |at: f32, y0: f32, y1: f32, half: f32| Section {
        at,
        y0,
        belt: f32::midpoint(y0, y1).max(y1 - 0.10),
        y1,
        bottom: half,
        shoulder: half,
        top: half * 0.76,
    };
    let hull = |sections: &[Section], colour: Colour| {
        body(
            cx.at([0.12, 0.88], [0.0, 1.0], [0.0, 1.0]),
            sections,
            colour,
        )
    };
    let streamlined = cx.has(Feature::Streamlined);
    let cab_paint = if streamlined { cx.paint } else { cx.trim };
    // The cab's lower edge falls toward the nose; the hull fills the space beneath it.
    let mut pieces = vec![
        hull(
            &[
                section(0.02, 0.22, 0.90, 1.0),
                section(0.56, 0.22, 0.90, 1.0),
                section(0.57, 0.22, 0.84, 1.0),
                section(0.72, 0.22, 0.52, 1.0),
                section(0.90, 0.22, 0.52, 1.0),
                section(0.985, 0.22, 0.46, 0.80),
            ],
            cx.paint,
        ),
        hull(
            &[
                section(0.57, 0.84, 0.90, 1.0),
                section(0.72, 0.52, 0.90, 1.0),
                section(0.80, 0.52, 0.90, 1.0),
                section(0.90, 0.52, 0.72, 1.0),
                section(0.985, 0.46, 0.53, 0.80),
            ],
            cab_paint,
        ),
        box_piece(cx, [0.18, 0.82], [0.14, 0.22], [0.02, 0.98], swatch::BLACK),
    ];
    let wheel = cx.wheel(0.09, 0.12, 0.35);
    for z in [[0.07, 0.29], [0.67, 0.89]] {
        pieces.push(bogie(
            cx.at([0.10, 0.90], [0.0, 0.24], z),
            wheel,
            swatch::BLACK,
            swatch::TYRE,
            swatch::CHROME,
        ));
    }
    // Fuel tank between the trucks and the pilot under the nose.
    pieces.push(box_piece(
        cx,
        [0.24, 0.76],
        [0.05, 0.16],
        [0.36, 0.60],
        swatch::GREY,
    ));
    pieces.push(box_piece(
        cx,
        [0.20, 0.80],
        [0.08, 0.22],
        [0.97, 1.0],
        swatch::BLACK,
    ));
    if !streamlined {
        for x in [[0.108, 0.124], [0.876, 0.892]] {
            pieces.push(box_piece(cx, x, [0.27, 0.30], [0.03, 0.90], swatch::RED));
        }
    }
    pieces.push(box_piece(
        cx,
        [0.20, 0.80],
        [0.27, 0.30],
        [0.975, 1.0],
        swatch::RED,
    ));
    // Two windscreens lying on the cab slope: glass, or trim on the streamlined cab.
    if streamlined {
        // The roof falls from (0.80, 0.90) to (0.90, 0.72), flat out to 0.76 of the cab's width.
        let slope = |x: f32, z: f32| cx.pt(x, 0.90 - 1.8 * (z - 0.80), z);
        for [left, right] in [[0.225, 0.485], [0.515, 0.775]] {
            let quad = [
                slope(left, 0.895),
                slope(right, 0.895),
                slope(right, 0.81),
                slope(left, 0.81),
            ];
            // One depth step at about 150 m.
            let proud = 0.016 * cx.b.height();
            let glass = pane(quad, [0.0, 1.0], [0.0, 1.0], [0.0, 1.0, 0.0], proud);
            let mut screen = Model::new();
            screen.add(glass, cx.trim, Look::Flat);
            pieces.push(screen);
        }
        for x in [[0.108, 0.124], [0.876, 0.892]] {
            pieces.push(box_piece(cx, x, [0.64, 0.74], [0.68, 0.82], cx.trim));
            // A broad low stripe in two steps, rising toward the nose.
            pieces.push(box_piece(cx, x, [0.32, 0.42], [0.04, 0.70], cx.trim));
            pieces.push(box_piece(cx, x, [0.38, 0.48], [0.70, 0.94], cx.trim));
        }
    } else {
        for x in [[0.25, 0.47], [0.53, 0.75]] {
            pieces.push(body(
                cx.at(x, [0.0, 1.0], [0.81, 0.89]),
                &[
                    section(0.0, 0.85, 0.895, 1.0),
                    section(1.0, 0.71, 0.755, 1.0),
                ],
                swatch::GLASS,
            ));
        }
    }
    for x in [[0.112, 0.124], [0.876, 0.888]] {
        if !streamlined {
            pieces.push(box_piece(cx, x, [0.64, 0.76], [0.74, 0.80], swatch::GLASS));
        }
        if streamlined {
            // Round portholes along the hood.
            let [face, proud] = if x[0] < 0.5 { [x[1], x[0]] } else { x };
            for z in [0.10, 0.21, 0.32, 0.43, 0.54] {
                pieces.push(rod_piece(
                    cx,
                    [face, 0.68, z],
                    [proud, 0.68, z],
                    0.075 * cx.b.height(),
                    10,
                    swatch::GLASS,
                ));
            }
        } else {
            // Radiator louvres high on the hood.
            for z in [0.10, 0.18, 0.26, 0.34] {
                pieces.push(box_piece(cx, x, [0.66, 0.80], [z, z + 0.06], swatch::GREY));
            }
        }
    }
    if streamlined {
        // Three round roof fans.
        for z in [0.10, 0.22, 0.34] {
            pieces.push(rod_piece(
                cx,
                [0.5, 0.89, z],
                [0.5, 0.94, z],
                0.2 * cx.b.width(),
                10,
                swatch::BLACK,
            ));
        }
    } else {
        pieces.push(box_piece(
            cx,
            [0.34, 0.66],
            [0.88, 0.93],
            [0.14, 0.40],
            swatch::GREY,
        ));
    }
    for x in [[0.43, 0.49], [0.51, 0.57]] {
        pieces.push(box_piece(cx, x, [0.40, 0.45], [0.975, 1.0], swatch::WHITE));
    }
    for x in [[0.27, 0.32], [0.68, 0.73]] {
        pieces.push(box_piece(cx, x, [0.32, 0.37], [0.975, 1.0], swatch::WHITE));
        pieces.push(box_piece(cx, x, [0.42, 0.46], [0.975, 1.0], swatch::RED));
    }
    pieces
}
