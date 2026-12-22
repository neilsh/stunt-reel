//! Rail kinds of the vehicle recipe: freight cars, a coach, a caboose and a diesel.

use super::{Cx, Feature, box_piece, night_box_piece, rod_piece, shade, tapered_piece};
use crate::parts::body::{Section, body};
use crate::parts::wheel::{axle, bogie};
use crate::prelude::*;
use crate::solid::ball;

/// A ball piece fitted to the share ranges.
fn ball_piece(cx: &Cx, x: [f32; 2], y: [f32; 2], z: [f32; 2], colour: Colour) -> Model {
    let mut model = Model::new();
    model.add(
        ball(BallTier::Ico).fit_box(cx.at(x, y, z)),
        colour,
        Look::Flat,
    );
    model
}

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

/// A ribbed, doored or domed freight box car on two bogies.
pub(super) fn box_car(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.22, 0.78], [0.14, 0.22], [0.02, 0.98], swatch::BLACK),
        box_piece(cx, [0.12, 0.88], [0.22, 0.88], [0.03, 0.97], cx.paint),
        tapered_piece(
            cx,
            [0.12, 0.88],
            [0.88, 0.97],
            [0.03, 0.97],
            [0.3, 0.3, 0.0, 0.0],
            shade(cx.paint, 0.15),
        ),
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
    if cx.has(Feature::Dome) {
        pieces.push(ball_piece(
            cx,
            [0.40, 0.60],
            [0.92, 1.0],
            [0.45, 0.55],
            swatch::BLACK,
        ));
    }
    pieces
}

/// A maroon-style caboose with a cupola, side windows and end platforms.
pub(super) fn caboose(cx: &Cx) -> Vec<Model> {
    let windows = if cx.has_trim { cx.trim } else { swatch::GLASS };
    let mut pieces = vec![
        box_piece(cx, [0.22, 0.78], [0.14, 0.22], [0.02, 0.98], swatch::BLACK),
        box_piece(cx, [0.12, 0.88], [0.22, 0.72], [0.04, 0.96], cx.paint),
        box_piece(cx, [0.20, 0.80], [0.72, 0.92], [0.34, 0.66], cx.paint),
        tapered_piece(
            cx,
            [0.20, 0.80],
            [0.92, 0.96],
            [0.34, 0.66],
            [0.3, 0.3, 0.0, 0.0],
            shade(cx.paint, 0.15),
        ),
    ];
    pieces.extend(bogies(cx));
    for z in [0.12, 0.26, 0.74, 0.88] {
        for x in [[0.116, 0.120], [0.880, 0.884]] {
            pieces.push(box_piece(
                cx,
                x,
                [0.42, 0.58],
                [z - 0.04, z + 0.04],
                windows,
            ));
        }
    }
    for x in [[0.196, 0.20], [0.80, 0.804]] {
        pieces.push(box_piece(cx, x, [0.78, 0.90], [0.40, 0.60], windows));
    }
    for z in [[0.0, 0.03], [0.97, 1.0]] {
        pieces.push(box_piece(cx, [0.20, 0.80], [0.20, 0.23], z, swatch::BLACK));
    }
    if cx.has(Feature::Stack) {
        pieces.push(rod_piece(
            cx,
            [0.70, 0.72, 0.40],
            [0.70, 1.0, 0.40],
            0.02 * cx.b.width(),
            6,
            swatch::BLACK,
        ));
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

/// A diesel locomotive with a sloped nose, trim band, cab glass and three-axle bogies.
pub(super) fn locomotive(cx: &Cx) -> Vec<Model> {
    let section = |at: f32, y1: f32, top: f32| Section {
        at,
        y0: 0.22,
        belt: if at < 1.0 { 0.50 } else { 0.35 },
        y1,
        bottom: 0.75,
        shoulder: 0.78,
        top,
    };
    let mut pieces = vec![
        box_piece(cx, [0.18, 0.82], [0.14, 0.22], [0.02, 0.98], swatch::BLACK),
        body(
            cx.b,
            &[
                section(0.02, 0.78, 0.72),
                section(0.78, 0.78, 0.72),
                Section {
                    at: 1.0,
                    y0: 0.22,
                    belt: 0.35,
                    y1: 0.55,
                    bottom: 0.60,
                    shoulder: 0.65,
                    top: 0.50,
                },
            ],
            cx.paint,
        ),
    ];
    let wheel = cx.wheel(0.09, 0.12, 0.35);
    for z in [[0.03, 0.28], [0.62, 0.87]] {
        pieces.push(box_piece(cx, [0.25, 0.75], [0.09, 0.18], z, swatch::BLACK));
        let bogie_box = cx.at([0.10, 0.90], [0.0, 0.26], z);
        for share in [0.18, 0.50, 0.82] {
            pieces.push(axle(bogie_box, share, wheel, swatch::TYRE, swatch::CHROME));
        }
    }
    if cx.has_trim {
        let skirt = cx.has(Feature::Skirt);
        let y = if skirt { [0.36, 0.44] } else { [0.26, 0.32] };
        // The band lies on the straight hull (to z .78), half in it so it is proud of the side.
        for x in [[0.100, 0.118], [0.882, 0.900]] {
            pieces.push(box_piece(cx, x, y, [0.03, 0.78], cx.trim));
        }
        if skirt {
            let silver = swatch::CHROME.lighter(0.2);
            for x in [[0.12, 0.16], [0.84, 0.88]] {
                pieces.push(box_piece(cx, x, [0.16, 0.30], [0.05, 0.75], silver));
            }
        }
    }
    pieces.push(box_piece(
        cx,
        [0.30, 0.70],
        [0.58, 0.68],
        [0.82, 0.92],
        swatch::GLASS,
    ));
    for x in [[0.116, 0.125], [0.875, 0.884]] {
        pieces.push(box_piece(cx, x, [0.58, 0.72], [0.58, 0.72], swatch::GLASS));
    }
    pieces.push(box_piece(
        cx,
        [0.35, 0.65],
        [0.78, 0.84],
        [0.25, 0.45],
        swatch::GREY,
    ));
    pieces.push(rod_piece(
        cx,
        [0.50, 0.84, 0.30],
        [0.50, 0.98, 0.30],
        0.02 * cx.b.width(),
        6,
        swatch::BLACK,
    ));
    pieces.push(night_box_piece(
        cx,
        [0.44, 0.56],
        [0.38, 0.48],
        [0.98, 1.0],
        swatch::WHITE,
    ));
    pieces
}
