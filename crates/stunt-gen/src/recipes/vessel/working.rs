//! Tug, ferry and tanker builders.

use super::Params;
use super::common::{
    at, box_piece, painted_box, rods_piece, sec, single, taper_piece, trim_colour,
};
use crate::parts::bands::{self, Patch};
use crate::parts::body;
use crate::prelude::*;

/// A compact tug with an olive-brown hull, red house, striped funnel and fender rails.
pub(super) fn tugboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.02, 0.12, 0.28, 0.42, 0.86, 0.90),
        sec(0.18, 0.0, 0.10, 0.24, 0.52, 1.0, 1.0),
        sec(0.78, 0.0, 0.10, 0.24, 0.52, 1.0, 1.0),
        sec(1.0, 0.12, 0.20, 0.34, 0.18, 0.78, 0.82),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    let deck = paint.darker(0.2);
    built.try_add(
        budget,
        box_piece(b, 0.14, 0.86, 0.25, 0.28, 0.08, 0.90, deck),
    );
    let windows = [Patch::new([0.12, 0.46, 0.88, 0.78], swatch::GLASS)];
    built.try_add(
        budget,
        painted_box(
            b,
            [0.28, 0.72, 0.28, 0.53, 0.18, 0.42],
            trim_colour(p, swatch::RED),
            &windows,
        ),
    );
    let stack = [Patch::new([0.0, 0.3, 1.0, 0.68], swatch::BLUE)];
    built.try_add(
        budget,
        painted_box(b, [0.37, 0.63, 0.28, 0.88, 0.54, 0.70], swatch::RED, &stack),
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
        (at(b, 0.06, 0.27, 0.15), at(b, 0.06, 0.27, 0.86)),
        (at(b, 0.94, 0.27, 0.15), at(b, 0.94, 0.27, 0.86)),
    ];
    built.try_add(
        budget,
        rods_piece(&fenders, 0.02 * b.width(), swatch::BLACK),
    );
}

/// A passenger riverboat with white decks, a navy stripe and a gabled cabin.
pub(super) fn riverboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.02, 0.14, 0.28, 0.50, 0.92, 0.92),
        sec(0.20, 0.0, 0.10, 0.22, 0.84, 1.0, 1.0),
        sec(0.82, 0.0, 0.10, 0.22, 0.84, 1.0, 1.0),
        sec(1.0, 0.06, 0.16, 0.30, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    let trim = trim_colour(p, swatch::NAVY_GREY);
    built.try_add(
        budget,
        box_piece(b, 0.12, 0.88, 0.22, 0.25, 0.08, 0.82, trim),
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
    let windows = [Patch::new([0.04, 0.52, 0.96, 0.72], swatch::DARK_RED)];
    built.try_add(
        budget,
        painted_box(
            b,
            [0.23, 0.77, 0.50, 0.70, 0.30, 0.72],
            swatch::WHITE,
            &windows,
        ),
    );
    built.try_add(
        budget,
        gabled_roof(
            b,
            0.27,
            0.73,
            0.86,
            0.97,
            0.37,
            0.67,
            swatch::RED.darker(0.12),
        ),
    );
    built.try_add(
        budget,
        painted_box(
            b,
            [0.31, 0.69, 0.70, 0.86, 0.40, 0.64],
            swatch::WHITE,
            &windows,
        ),
    );
    let stacks = [
        (at(b, 0.39, 0.82, 0.55), at(b, 0.39, 0.98, 0.55)),
        (at(b, 0.61, 0.82, 0.55), at(b, 0.61, 0.98, 0.55)),
    ];
    built.try_add(
        budget,
        rods_piece(&stacks, 0.035 * b.width(), swatch::BLACK),
    );
}

/// A long white passenger liner with a red lower hull, windowed decks and a short raked funnel.
pub(super) fn liner(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let trim = trim_colour(p, swatch::DARK_RED).darker(0.12);
    let lower = [
        sec(0.0, 0.02, 0.10, 0.22, 0.34, 0.82, 0.82),
        sec(0.16, 0.0, 0.08, 0.18, 0.56, 1.0, 1.0),
        sec(0.84, 0.0, 0.08, 0.18, 0.56, 1.0, 1.0),
        sec(1.0, 0.12, 0.20, 0.30, 0.0, 0.0, 0.0),
    ];
    let upper = [
        sec(0.0, 0.22, 0.28, 0.40, 0.82, 0.86, 0.86),
        sec(0.16, 0.18, 0.28, 0.42, 1.0, 1.0, 0.94),
        sec(0.84, 0.18, 0.28, 0.42, 1.0, 1.0, 0.94),
        sec(1.0, 0.30, 0.36, 0.42, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &lower, trim));
    built.try_add(budget, body::body(b, &upper, paint));
    built.try_add(
        budget,
        box_piece(b, 0.12, 0.88, 0.39, 0.41, 0.08, 0.92, paint),
    );
    let passenger_windows = bands::windows(swatch::BLACK, 1, 7, 0.08);
    built.try_add(
        budget,
        painted_box(
            b,
            [0.14, 0.86, 0.41, 0.52, 0.12, 0.86],
            paint,
            &passenger_windows,
        ),
    );
    let bridge_band = bands::windows(swatch::BLACK, 1, 3, 0.12);
    built.try_add(
        budget,
        painted_box(b, [0.24, 0.76, 0.52, 0.63, 0.60, 0.82], paint, &bridge_band),
    );
    built.try_add(
        budget,
        taper_piece(
            b,
            0.42,
            0.58,
            0.52,
            0.66,
            0.48,
            0.58,
            [0.08, 0.08, 0.12, 0.0],
            trim,
        ),
    );
    built.try_add(
        budget,
        box_piece(b, 0.433, 0.567, 0.66, 0.68, 0.492, 0.58, trim),
    );
}

/// A gable-roof prism across the local box's long axis.
#[expect(
    clippy::too_many_arguments,
    reason = "the roof bounds and heights are the caller's contract"
)]
fn gabled_roof(
    b: Box3,
    x0: f32,
    x1: f32,
    eave: f32,
    ridge: f32,
    z0: f32,
    z1: f32,
    colour: Colour,
) -> Model {
    let left = at(b, x0, eave, z0);
    let right = at(b, x1, eave, z0);
    let high = at(b, f32::midpoint(x0, x1), ridge, z0);
    let outline = [[left[0], left[1]], [right[0], right[1]], [high[0], high[1]]];
    let Ok(profile) = Profile::poly(&outline) else {
        return Model::new();
    };
    let start = at(b, 0.5, eave, z0)[2];
    let end = at(b, 0.5, eave, z1)[2];
    let Ok(solid) = Solid::extrude(&profile, Axis::Z, start..end, Caps::Both) else {
        return Model::new();
    };
    single(solid, colour)
}

/// A long tanker with red hull, grey deck piping and a white aft house.
pub(super) fn tanker(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.02, 0.10, 0.22, 0.42, 0.90, 0.92),
        sec(0.12, 0.0, 0.08, 0.18, 0.80, 1.0, 1.0),
        sec(0.84, 0.0, 0.08, 0.18, 0.80, 1.0, 1.0),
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
            [0.24, 0.76, 0.20, 0.62, 0.07, 0.20],
            trim_colour(p, swatch::WHITE),
            &[Patch::new([0.10, 0.52, 0.90, 0.76], swatch::GLASS)],
        ),
    );
    let pipes = [
        (at(b, 0.32, 0.20, 0.26), at(b, 0.32, 0.20, 0.90)),
        (at(b, 0.50, 0.20, 0.26), at(b, 0.50, 0.20, 0.90)),
        (at(b, 0.68, 0.20, 0.26), at(b, 0.68, 0.20, 0.90)),
    ];
    built.try_add(budget, rods_piece(&pipes, 0.009 * b.width(), swatch::BLACK));
}
