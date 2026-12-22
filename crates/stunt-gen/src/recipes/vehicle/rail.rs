//! Rail kinds of the vehicle recipe: freight cars, a coach, a caboose and a diesel.

use super::{Cx, Feature, box_piece, night_box_piece, rod_piece, shade, tapered_piece};
use crate::parts::body::{Section, body};
use crate::parts::wheel::bogie;
use crate::prelude::*;
use crate::solid::{Caps, SideShading, Solid};

/// Two two-axle bogies under a rail car, as black-framed small wheels.
fn bogies(cx: &Cx) -> Vec<Model> {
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
    pieces.insert(
        2,
        tapered_piece(
            cx,
            [0.12, 0.88],
            [0.88, 0.97],
            [0.03, 0.97],
            [0.3, 0.3, 0.0, 0.0],
            shade(cx.paint, 0.15),
        ),
    );
    pieces
}

/// A box car's underframe, walls, bogies, door and ribs, without a roof.
fn box_car_body(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.22, 0.78], [0.14, 0.22], [0.02, 0.98], swatch::BLACK),
        box_piece(cx, [0.12, 0.88], [0.22, 0.88], [0.03, 0.97], cx.paint),
    ];
    pieces.extend(bogies(cx));
    if cx.has(Feature::Door) {
        for x in [[0.115, 0.12], [0.88, 0.885]] {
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
        for i in 0..8 {
            let z = 0.09 + i as f32 * 0.102;
            for x in [[0.116, 0.120], [0.880, 0.884]] {
                pieces.push(box_piece(
                    cx,
                    x,
                    [0.26, 0.86],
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
        box_piece(cx, [0.22, 0.78], [0.14, 0.20], [0.0, 1.0], swatch::BLACK),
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
            pieces.push(box_piece(cx, x, [0.12, 0.20], z, dark));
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
    let mut pieces = vec![
        box_piece(cx, [0.22, 0.78], [0.14, 0.22], [0.02, 0.98], swatch::BLACK),
        box_piece(cx, [0.12, 0.88], [0.22, 0.86], [0.02, 0.98], cx.paint),
        tapered_piece(
            cx,
            [0.12, 0.88],
            [0.86, 0.92],
            [0.02, 0.98],
            [0.22, 0.22, 0.0, 0.0],
            cx.paint,
        ),
    ];
    pieces.extend(bogies(cx));
    for i in 0..9 {
        let z = 0.08 + i as f32 * 0.10;
        for x in [[0.116, 0.120], [0.880, 0.884]] {
            pieces.push(box_piece(cx, x, [0.52, 0.74], [z, z + 0.06], swatch::GLASS));
        }
    }
    for z in [[0.12, 0.20], [0.80, 0.88]] {
        for x in [[0.112, 0.120], [0.880, 0.888]] {
            pieces.push(box_piece(cx, x, [0.26, 0.76], z, shade(cx.paint, 0.12)));
            pieces.push(box_piece(
                cx,
                x,
                [0.52, 0.70],
                [z[0] + 0.015, z[1] - 0.015],
                swatch::GLASS,
            ));
        }
    }
    for x in [[0.116, 0.120], [0.880, 0.884]] {
        pieces.push(box_piece(cx, x, [0.76, 0.80], [0.04, 0.96], cx.trim));
    }
    for z in [[0.0, 0.02], [0.98, 1.0]] {
        pieces.push(box_piece(cx, [0.45, 0.55], [0.22, 0.30], z, swatch::BLACK));
    }
    pieces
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
            cx.trim,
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
    for x in [[0.108, 0.124], [0.876, 0.892]] {
        pieces.push(box_piece(cx, x, [0.27, 0.30], [0.03, 0.90], swatch::RED));
    }
    pieces.push(box_piece(
        cx,
        [0.20, 0.80],
        [0.27, 0.30],
        [0.975, 1.0],
        swatch::RED,
    ));
    // Two windscreens lying on the cab slope, and a side window each side.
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
    for x in [[0.112, 0.124], [0.876, 0.888]] {
        pieces.push(box_piece(cx, x, [0.64, 0.76], [0.74, 0.80], swatch::GLASS));
        // Radiator louvres high on the hood.
        for z in [0.10, 0.18, 0.26, 0.34] {
            pieces.push(box_piece(cx, x, [0.66, 0.80], [z, z + 0.06], swatch::GREY));
        }
    }
    pieces.push(box_piece(
        cx,
        [0.34, 0.66],
        [0.88, 0.93],
        [0.14, 0.40],
        swatch::GREY,
    ));
    for x in [[0.43, 0.49], [0.51, 0.57]] {
        pieces.push(box_piece(cx, x, [0.40, 0.45], [0.975, 1.0], swatch::WHITE));
    }
    for x in [[0.27, 0.32], [0.68, 0.73]] {
        pieces.push(box_piece(cx, x, [0.32, 0.37], [0.975, 1.0], swatch::WHITE));
        pieces.push(box_piece(cx, x, [0.42, 0.46], [0.975, 1.0], swatch::RED));
    }
    pieces
}
