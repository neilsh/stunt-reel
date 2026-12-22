//! Tug, ferry and tanker builders.

use super::Params;
use super::common::{at, box_piece, painted_box, rods_piece, sec, taper_piece, trim_colour};
use crate::parts::bands::Patch;
use crate::parts::body;
use crate::prelude::*;

/// A compact tug with an olive-brown hull, red house, striped funnel and fender rails.
pub(super) fn tugboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.02, 0.12, 0.28, 0.42, 0.86, 0.90),
        sec(0.18, 0.0, 0.10, 0.24, 0.38, 0.74, 0.72),
        sec(0.78, 0.0, 0.10, 0.24, 0.38, 0.74, 0.72),
        sec(1.0, 0.12, 0.20, 0.34, 0.10, 0.30, 0.32),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    let deck = paint.darker(0.2);
    built.try_add(
        budget,
        box_piece(b, 0.22, 0.78, 0.25, 0.28, 0.08, 0.90, deck),
    );
    let windows = [Patch::new([0.12, 0.46, 0.88, 0.78], swatch::GLASS)];
    built.try_add(
        budget,
        painted_box(
            b,
            [0.32, 0.68, 0.28, 0.53, 0.18, 0.42],
            trim_colour(p, swatch::RED),
            &windows,
        ),
    );
    let stack = [Patch::new([0.0, 0.3, 1.0, 0.68], swatch::BLUE)];
    built.try_add(
        budget,
        painted_box(b, [0.40, 0.60, 0.28, 0.88, 0.54, 0.70], swatch::RED, &stack),
    );
    let mast = [
        (at(b, 0.5, 0.52, 0.28), at(b, 0.5, 0.96, 0.28)),
        (at(b, 0.5, 0.82, 0.28), at(b, 0.72, 0.82, 0.28)),
    ];
    built.try_add(budget, rods_piece(&mast, 0.012 * b.width(), swatch::WHITE));
    let mut towgear = box_piece(b, 0.34, 0.66, 0.28, 0.36, 0.72, 0.89, swatch::DARK_RED);
    towgear.push(rods_piece(
        &[
            (at(b, 0.38, 0.36, 0.78), at(b, 0.38, 0.50, 0.78)),
            (at(b, 0.62, 0.36, 0.78), at(b, 0.62, 0.50, 0.78)),
            (at(b, 0.38, 0.50, 0.78), at(b, 0.62, 0.50, 0.78)),
        ],
        0.012 * b.width(),
        swatch::BLACK,
    ));
    built.try_add(budget, towgear);
    let fenders = [
        (at(b, 0.20, 0.25, 0.15), at(b, 0.20, 0.25, 0.86)),
        (at(b, 0.80, 0.25, 0.15), at(b, 0.80, 0.25, 0.86)),
    ];
    built.try_add(
        budget,
        rods_piece(&fenders, 0.01 * b.width(), swatch::BLACK),
    );
}

/// A sternwheel riverboat with white decks, a navy stripe, stepped cabins and twin tall funnels.
pub(super) fn riverboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.10, 0.02, 0.14, 0.28, 0.50, 0.92, 0.92),
        sec(0.24, 0.0, 0.10, 0.22, 0.84, 1.0, 1.0),
        sec(0.82, 0.0, 0.10, 0.22, 0.84, 1.0, 1.0),
        sec(1.0, 0.06, 0.16, 0.30, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    let trim = trim_colour(p, swatch::NAVY_GREY);
    built.try_add(
        budget,
        box_piece(b, 0.12, 0.88, 0.22, 0.25, 0.14, 0.82, trim),
    );
    built.try_add(
        budget,
        box_piece(b, 0.22, 0.78, 0.22, 0.25, 0.82, 0.90, trim),
    );
    let deck_band = [Patch::new([0.0, 0.22, 1.0, 0.34], trim)];
    built.try_add(
        budget,
        painted_box(
            b,
            [0.14, 0.86, 0.25, 0.50, 0.18, 0.83],
            swatch::WHITE,
            &deck_band,
        ),
    );
    let windows = [Patch::new([0.04, 0.52, 0.96, 0.72], trim)];
    built.try_add(
        budget,
        painted_box(
            b,
            [0.20, 0.80, 0.48, 0.66, 0.26, 0.74],
            swatch::WHITE,
            &windows,
        ),
    );
    built.try_add(
        budget,
        box_piece(b, 0.25, 0.75, 0.78, 0.81, 0.34, 0.66, trim),
    );
    built.try_add(
        budget,
        painted_box(
            b,
            [0.28, 0.72, 0.66, 0.78, 0.34, 0.66],
            swatch::WHITE,
            &windows,
        ),
    );
    let stacks = [0.34, 0.66].map(|x| (at(b, x, 0.50, 0.77), at(b, x, 0.95, 0.77)));
    built.try_add(
        budget,
        rods_piece(&stacks, 0.045 * b.width(), swatch::BLACK),
    );
    let crowns = [0.34, 0.66].map(|x| (at(b, x, 0.95, 0.77), at(b, x, 1.0, 0.77)));
    built.try_add(
        budget,
        rods_piece(&crowns, 0.07 * b.width(), swatch::DARK_RED),
    );
    built.try_add(budget, paddle_wheel(b));
}

/// An eight-bladed stern wheel on an east-west axle, in the box's after tenth.
fn paddle_wheel(b: Box3) -> Model {
    let (centre_y, centre_z, reach_y, reach_z) = (0.17, 0.07, 0.17, 0.065);
    let mut spokes = Vec::new();
    let mut blades = Model::new();
    for step in 0u8..8 {
        let angle = f32::from(step) * std::f32::consts::FRAC_PI_4;
        let (sin, cos) = angle.sin_cos();
        let (y, z) = (centre_y + reach_y * sin, centre_z + reach_z * cos);
        for x in [0.22, 0.78] {
            spokes.push((at(b, x, centre_y, centre_z), at(b, x, y, z)));
        }
        blades.push(rods_piece(
            &[(at(b, 0.14, y, z), at(b, 0.86, y, z))],
            0.022 * b.width(),
            swatch::RED,
        ));
    }
    blades.push(rods_piece(&spokes, 0.012 * b.width(), swatch::DARK_WOOD));
    blades
}

/// A compact white cruise ship with a low passenger deck and tapered red funnel.
pub(super) fn liner(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let trim = trim_colour(p, swatch::DARK_RED).darker(0.12);
    let lower = [
        sec(0.0, 0.04, 0.08, 0.18, 0.30, 0.72, 0.82),
        sec(0.16, 0.0, 0.08, 0.18, 0.44, 0.90, 0.92),
        sec(0.84, 0.0, 0.08, 0.18, 0.44, 0.90, 0.92),
        sec(1.0, 0.12, 0.18, 0.22, 0.0, 0.0, 0.0),
    ];
    let upper = [
        sec(0.0, 0.16, 0.20, 0.30, 0.26, 0.68, 0.78),
        sec(0.16, 0.14, 0.18, 0.30, 0.40, 0.84, 0.88),
        sec(0.84, 0.14, 0.18, 0.30, 0.40, 0.84, 0.88),
        sec(1.0, 0.22, 0.28, 0.32, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &lower, trim));
    built.try_add(budget, body::body(b, &upper, paint));
    built.try_add(
        budget,
        box_piece(b, 0.16, 0.84, 0.30, 0.32, 0.18, 0.82, paint),
    );
    let bridge_band = [Patch::new([0.08, 0.28, 0.92, 0.62], swatch::GLASS)];
    built.try_add(
        budget,
        painted_box(b, [0.22, 0.78, 0.32, 0.44, 0.44, 0.78], paint, &bridge_band),
    );
    built.try_add(
        budget,
        taper_piece(
            b,
            0.43,
            0.57,
            0.36,
            0.45,
            0.34,
            0.44,
            [0.10, 0.10, 0.12, 0.02],
            trim,
        ),
    );
    built.try_add(
        budget,
        box_piece(b, 0.44, 0.56, 0.45, 0.47, 0.35, 0.42, trim),
    );
}

/// A long tanker with a red hull, deck piping and a low aft wheelhouse.
pub(super) fn tanker(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.02, 0.10, 0.22, 0.42, 0.90, 0.92),
        sec(0.12, 0.0, 0.08, 0.18, 0.78, 0.92, 0.94),
        sec(0.84, 0.0, 0.08, 0.18, 0.78, 0.92, 0.94),
        sec(1.0, 0.04, 0.13, 0.24, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        box_piece(b, 0.12, 0.88, 0.18, 0.20, 0.05, 0.96, swatch::GREY),
    );
    built.try_add(
        budget,
        painted_box(
            b,
            [0.22, 0.78, 0.20, 0.33, 0.07, 0.24],
            paint.darker(0.18),
            &[Patch::new([0.10, 0.52, 0.90, 0.76], swatch::GLASS)],
        ),
    );
    built.try_add(
        budget,
        taper_piece(
            b,
            0.20,
            0.80,
            0.33,
            0.37,
            0.07,
            0.24,
            [0.06, 0.06, 0.10, 0.10],
            trim_colour(p, swatch::WHITE),
        ),
    );
    let pipes = [
        (at(b, 0.32, 0.20, 0.26), at(b, 0.32, 0.20, 0.90)),
        (at(b, 0.50, 0.20, 0.26), at(b, 0.50, 0.20, 0.90)),
        (at(b, 0.68, 0.20, 0.26), at(b, 0.68, 0.20, 0.90)),
    ];
    built.try_add(budget, rods_piece(&pipes, 0.009 * b.width(), swatch::BLACK));
}
