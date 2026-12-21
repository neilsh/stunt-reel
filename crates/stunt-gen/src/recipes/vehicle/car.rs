//! The sedan kind of the vehicle recipe.

use super::{Cx, box_piece, lamps, tapered_piece};
use crate::parts::body::{Section, body};
use crate::parts::paint::Paint;
use crate::parts::wheel::axle;
use crate::prelude::*;

/// The sedan's pieces in budget order: body first, lamps last.
///
/// Each section is `(at, y0, belt, y1, bottom, shoulder, top)`.
/// The roof and door panels take the trim colour when the row has a trim.
pub(super) fn sedan(cx: &Cx) -> Vec<Model> {
    let paint = cx.paint;
    let whole = cx.b;
    let mut pieces = vec![
        body(
            whole,
            &[
                Section {
                    at: 0.0,
                    y0: 0.14,
                    belt: 0.40,
                    y1: 0.50,
                    bottom: 0.92,
                    shoulder: 0.96,
                    top: 0.90,
                },
                Section {
                    at: 0.10,
                    y0: 0.12,
                    belt: 0.42,
                    y1: 0.54,
                    bottom: 1.0,
                    shoulder: 1.0,
                    top: 0.96,
                },
                Section {
                    at: 0.82,
                    y0: 0.12,
                    belt: 0.42,
                    y1: 0.52,
                    bottom: 1.0,
                    shoulder: 1.0,
                    top: 0.96,
                },
                Section {
                    at: 1.0,
                    y0: 0.16,
                    belt: 0.32,
                    y1: 0.40,
                    bottom: 0.90,
                    shoulder: 0.92,
                    top: 0.86,
                },
            ],
            paint,
        ),
        body(
            whole,
            &[
                Section {
                    at: 0.28,
                    y0: 0.50,
                    belt: 0.52,
                    y1: 0.52,
                    bottom: 0.86,
                    shoulder: 0.86,
                    top: 0.86,
                },
                Section {
                    at: 0.38,
                    y0: 0.50,
                    belt: 0.60,
                    y1: 0.84,
                    bottom: 0.86,
                    shoulder: 0.86,
                    top: 0.72,
                },
                Section {
                    at: 0.62,
                    y0: 0.50,
                    belt: 0.60,
                    y1: 0.84,
                    bottom: 0.86,
                    shoulder: 0.86,
                    top: 0.72,
                },
                Section {
                    at: 0.74,
                    y0: 0.50,
                    belt: 0.52,
                    y1: 0.52,
                    bottom: 0.86,
                    shoulder: 0.86,
                    top: 0.86,
                },
            ],
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            [0.16, 0.84],
            [0.82, 0.86],
            [0.38, 0.62],
            [0.05, 0.05, 0.0, 0.0],
            if cx.has_trim { cx.trim } else { paint },
        ),
    ];

    let wheel = cx.wheel(0.19, 0.15, 0.4);
    for z in [0.20, 0.80] {
        pieces.push(axle(cx.b, z, wheel, swatch::TYRE, swatch::CHROME));
    }

    if cx.has_trim {
        for x in [[0.0, 0.015], [0.985, 1.0]] {
            pieces.push(box_piece(cx, x, [0.14, 0.40], [0.36, 0.64], cx.trim));
        }
    }

    if cx.light_bar {
        // A red centre between ochre end lamps; no blue, which a level face would draw as water.
        let mut bar = Model::new();
        bar.push(box_piece(
            cx,
            [0.40, 0.60],
            [0.86, 0.92],
            [0.48, 0.56],
            swatch::RED,
        ));
        for x in [[0.30, 0.40], [0.60, 0.70]] {
            bar.push(box_piece(
                cx,
                x,
                [0.86, 0.92],
                [0.48, 0.56],
                Paint::Ochre.colour(),
            ));
        }
        pieces.push(bar);
    }

    pieces.push(lamps(cx, [0.30, 0.42]));
    pieces
}
