//! Freight and steam rail stock of the vehicle recipe.

use super::{Cx, box_piece, night_box_piece, rod_piece, round_piece, stack_piece};
use crate::parts::bands::{self, Patch};
use crate::parts::body::{Section, body};
use crate::parts::wheel::{axle, bogie};
use crate::prelude::*;
use crate::solid::{Caps, SideShading, Solid};
use crate::space::BoxFace;

/// A section with the same bottom, belt and top half-widths about the centre line.
fn section(at: f32, y: [f32; 2], belt: f32, widths: [f32; 3]) -> Section {
    let [bottom, shoulder, top] = widths;
    Section {
        at,
        y0: y[0],
        belt,
        y1: y[1],
        bottom,
        shoulder,
        top,
    }
}

/// A steam engine at the nose with its coupled open tender at the tail.
///
/// Pieces come in budget order: boiler, cab, tender and wheels first, fittings last.
pub(super) fn steam_locomotive(cx: &Cx) -> Vec<Model> {
    let (paint, trim) = (cx.paint, cx.trim);
    let width = cx.b.width();
    let mut pieces = vec![
        round_piece(
            cx,
            [0.5, 0.58],
            [0.27, 0.20],
            &[[0.54, 1.0], [0.89, 1.0], [0.915, 0.72], [0.925, 0.0]],
            12,
            paint,
        ),
        box_piece(cx, [0.10, 0.90], [0.22, 0.56], [0.37, 0.55], paint),
    ];

    // The cab's window level, then its curved roof of five facets.
    let upper = cx.at([0.12, 0.88], [0.56, 0.86], [0.38, 0.54]);
    let mut windows = Model::new();
    for face in [BoxFace::E, BoxFace::W] {
        windows.push(bands::paint(
            &upper.face_frame(face),
            paint,
            &[
                Patch::new([0.10, 0.10, 0.46, 0.88], swatch::GLASS),
                Patch::new([0.54, 0.10, 0.90, 0.88], swatch::GLASS),
            ],
        ));
    }
    for face in [BoxFace::N, BoxFace::S] {
        windows.push(bands::paint(
            &upper.face_frame(face),
            paint,
            &[Patch::new([0.12, 0.35, 0.88, 0.85], swatch::GLASS)],
        ));
    }
    pieces.push(windows);
    let mut roof = Model::new();
    let arch = [
        [-1.0f32, 0.86],
        [-0.72, 0.95],
        [-0.28, 1.0],
        [0.28, 1.0],
        [0.72, 0.95],
        [1.0, 0.86],
    ];
    let ring = |z: f32| -> Vec<[f32; 3]> {
        arch.iter()
            .map(|&[x, y]| cx.pt(0.5 + 0.42 * x, y, z))
            .collect()
    };
    if let Ok(solid) = Solid::loft(&[ring(0.36), ring(0.56)], Caps::Both, SideShading::Faceted) {
        roof.add(solid, paint.lighter(0.12), Look::Flat);
    }
    pieces.push(roof);

    // The tender: sides flared at the top, open over a faceted heap of coal.
    pieces.push(body(
        cx.at([0.12, 0.88], [0.22, 0.62], [0.0, 0.32]),
        &[
            section(0.0, [0.0, 1.0], 0.6, [0.82, 0.92, 1.0]),
            section(1.0, [0.0, 1.0], 0.6, [0.82, 0.92, 1.0]),
        ],
        paint,
    ));
    let coal = swatch::BLACK.darker(0.2);
    pieces.push(body(
        cx.at([0.18, 0.82], [0.60, 0.76], [0.03, 0.29]),
        &[
            section(0.0, [0.0, 0.2], 0.1, [1.0, 1.0, 0.8]),
            section(0.3, [0.0, 1.0], 0.3, [1.0, 0.95, 0.3]),
            section(0.55, [0.0, 0.6], 0.25, [1.0, 0.95, 0.5]),
            section(0.8, [0.0, 0.9], 0.3, [1.0, 0.95, 0.25]),
            section(1.0, [0.0, 0.2], 0.1, [1.0, 1.0, 0.8]),
        ],
        coal,
    ));
    pieces.push(box_piece(
        cx,
        [0.46, 0.54],
        [0.26, 0.30],
        [0.31, 0.38],
        swatch::BLACK,
    ));

    let inner = cx.narrowed([0.08, 0.92]);
    let driver = inner.wheel(0.15, 0.10, 0.45);
    for z in [0.60, 0.68, 0.76] {
        pieces.push(axle(inner.b, z, driver, swatch::TYRE, trim));
    }
    let small = cx.narrowed([0.12, 0.88]);
    let pony = small.wheel(0.08, 0.10, 0.45);
    for z in [0.45, 0.87] {
        pieces.push(axle(small.b, z, pony, swatch::TYRE, trim));
    }
    for z in [[0.02, 0.14], [0.18, 0.30]] {
        let under = cx.at([0.14, 0.86], [0.0, 0.22], z);
        pieces.push(bogie(
            under,
            cx.wheel(0.08, 0.10, 0.45),
            swatch::BLACK,
            swatch::TYRE,
            trim,
        ));
    }

    // Running board, pilot wedge and the frame under the boiler.
    pieces.push(box_piece(
        cx,
        [0.14, 0.86],
        [0.34, 0.39],
        [0.53, 0.93],
        trim,
    ));
    pieces.push(box_piece(
        cx,
        [0.30, 0.70],
        [0.20, 0.42],
        [0.53, 0.90],
        swatch::BLACK,
    ));
    pieces.push(body(
        cx.at([0.18, 0.82], [0.04, 0.34], [0.92, 1.0]),
        &[
            section(0.0, [0.0, 1.0], 0.5, [1.0, 1.0, 0.8]),
            section(1.0, [0.0, 0.3], 0.15, [0.3, 0.3, 0.2]),
        ],
        trim,
    ));

    pieces.push(stack_piece(
        cx,
        [0.5, 0.83],
        &[[0.74, 0.07], [0.90, 0.08], [0.96, 0.13], [1.0, 0.13]],
        10,
        paint,
    ));
    pieces.push(stack_piece(
        cx,
        [0.5, 0.68],
        &[[0.74, 0.12], [0.84, 0.12], [0.88, 0.07]],
        10,
        trim,
    ));
    for x in [0.06, 0.94] {
        pieces.push(rod_piece(
            cx,
            [x, 0.15, 0.58],
            [x, 0.15, 0.78],
            0.018 * width,
            6,
            swatch::CHROME,
        ));
    }
    pieces.push(night_box_piece(
        cx,
        [0.43, 0.57],
        [0.62, 0.72],
        [0.915, 0.94],
        swatch::WHITE,
    ));
    pieces
}
