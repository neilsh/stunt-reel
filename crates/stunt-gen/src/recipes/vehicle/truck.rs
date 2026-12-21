//! The tow truck and monster truck kinds of the vehicle recipe.

use super::{Cx, box_piece, lamps, rod_piece, tapered_piece};
use crate::parts::body::{Section, body, cab};
use crate::parts::paint::Paint;
use crate::parts::wheel::axle;
use crate::prelude::*;
use crate::solid::Solid;

/// The tow truck's pieces in budget order: chassis first, lamps last.
///
/// The boom rises toward the tail: its high end is at `z` share 0.04 and its low end at 0.32.
pub(super) fn tow_truck(cx: &Cx) -> Vec<Model> {
    let paint = cx.paint;
    let trim = cx.trim;
    let width = cx.b.width();
    let mut pieces = vec![
        box_piece(cx, [0.10, 0.90], [0.14, 0.24], [0.02, 0.98], swatch::BLACK),
        cab(
            cx.at([0.04, 0.96], [0.22, 0.82], [0.66, 0.90]),
            0.30,
            paint,
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            [0.06, 0.94],
            [0.22, 0.56],
            [0.90, 1.0],
            [0.0, 0.0, 0.0, 0.15],
            paint,
        ),
        tapered_piece(
            cx,
            [0.03, 0.97],
            [0.24, 0.33],
            [0.02, 0.64],
            [0.03, 0.03, 0.0, 0.0],
            paint.darker(0.15),
        ),
    ];

    let wheel = cx.wheel(0.17, 0.14, 0.4);
    for z in [0.17, 0.80] {
        pieces.push(axle(cx.b, z, wheel, swatch::TYRE, swatch::CHROME));
    }

    pieces.push(tapered_piece(
        cx,
        [0.38, 0.62],
        [0.33, 0.55],
        [0.24, 0.36],
        [0.2, 0.2, 0.0, 0.0],
        trim,
    ));
    pieces.push(rod_piece(
        cx,
        [0.5, 0.50, 0.32],
        [0.5, 0.84, 0.04],
        0.03 * width,
        8,
        trim.darker(0.2),
    ));

    let mut hook = rod_piece(
        cx,
        [0.5, 0.84, 0.04],
        [0.5, 0.58, 0.04],
        0.01 * width,
        6,
        swatch::BLACK,
    );
    hook.push(box_piece(
        cx,
        [0.47, 0.53],
        [0.53, 0.59],
        [0.01, 0.07],
        swatch::BLACK,
    ));
    pieces.push(hook);

    pieces.push(lamps(cx, [0.30, 0.44]));
    pieces
}

/// The monster truck's pieces in budget order: wheels first, light bar last.
pub(super) fn monster_truck(cx: &Cx) -> Vec<Model> {
    let paint = cx.paint;
    let trim = cx.trim;
    let width = cx.b.width();
    let mut pieces = Vec::new();

    let mut wheel = cx.wheel(0.27, 0.22, 0.45);
    if cx.detail.tier == DetailTier::High {
        wheel.sides = 10;
    }
    for z in [0.22, 0.78] {
        pieces.push(axle(cx.b, z, wheel, swatch::TYRE, swatch::CHROME));
    }

    pieces.push(box_piece(
        cx,
        [0.25, 0.75],
        [0.40, 0.50],
        [0.08, 0.92],
        swatch::BLACK,
    ));
    pieces.push(body(
        cx.at([0.0, 1.0], [0.0, 1.0], [0.05, 0.98]),
        &[
            Section {
                at: 0.0,
                y0: 0.50,
                belt: 0.66,
                y1: 0.72,
                bottom: 0.80,
                shoulder: 0.84,
                top: 0.82,
            },
            Section {
                at: 1.0,
                y0: 0.50,
                belt: 0.62,
                y1: 0.66,
                bottom: 0.80,
                shoulder: 0.82,
                top: 0.78,
            },
        ],
        paint,
    ));
    pieces.push(cab(
        cx.at([0.12, 0.88], [0.70, 0.94], [0.44, 0.74]),
        0.30,
        paint,
        swatch::GLASS,
    ));

    // Two jagged bands, one proud of each side of the body, alternating up and down by draw.
    let mut rng = cx.rng.clone();
    let mut flashes = Model::new();
    for k in 0..6 {
        let z0 = 0.10 + 0.12 * k as f32;
        let y = if rng.chance(0.5) {
            [0.58, 0.615]
        } else {
            [0.625, 0.66]
        };
        for x in [[0.06, 0.09], [0.91, 0.94]] {
            flashes.add(Solid::box_(cx.at(x, y, [z0, z0 + 0.12])), trim, Look::Flat);
        }
    }
    pieces.push(flashes);

    // Shocks from the frame to each hub.
    let mut shocks = Model::new();
    for z in [0.22, 0.78] {
        for (frame_x, hub_x) in [(0.28, 0.14), (0.72, 0.86)] {
            shocks.push(rod_piece(
                cx,
                [frame_x, 0.45, z],
                [hub_x, 0.26, z],
                0.015 * width,
                6,
                swatch::CHROME,
            ));
        }
    }
    pieces.push(shocks);

    if cx.light_bar {
        pieces.push(box_piece(
            cx,
            [0.25, 0.75],
            [0.94, 0.98],
            [0.55, 0.62],
            Paint::Ochre.colour(),
        ));
    }
    pieces
}
