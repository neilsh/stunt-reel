//! Tug, ferry and tanker builders.

use super::Params;
use super::common::{
    at, box_piece, decked, painted_box, rods_piece, sec, taper_piece, trim_colour,
};
use crate::parts::bands::Patch;
use crate::parts::body;
use crate::parts::mark::{On, mark, rect};
use crate::prelude::*;

/// A compact tug with an olive-brown hull, red house, striped funnel and fender rails.
pub(super) fn tugboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.021, 0.125, 0.292, 0.467, 0.956, 1.0),
        sec(0.18, 0.0, 0.104, 0.25, 0.422, 0.822, 0.8),
        sec(0.78, 0.0, 0.104, 0.25, 0.422, 0.822, 0.8),
        sec(1.0, 0.125, 0.208, 0.354, 0.111, 0.333, 0.356),
    ];
    let deck = 0.2917;
    let mut marked = body::body(b, &decked(&hull, deck), paint);
    mark(
        b,
        On::Top(deck),
        0.004,
        &rect([0.189, 0.811], [0.08, 0.87]),
        paint.darker(0.2),
    )
    .lay(&mut marked, &mut Budget(u32::MAX));
    built.try_add(budget, marked);
    let windows = [Patch::new([0.12, 0.51, 0.88, 0.8], swatch::GLASS)];
    built.try_add(
        budget,
        painted_box(
            b,
            [0.3, 0.7, 0.25, 0.552, 0.18, 0.42],
            trim_colour(p, swatch::RED),
            &windows,
        ),
    );
    let stack = [Patch::new([0.0, 0.33, 1.0, 0.7], swatch::BLUE)];
    built.try_add(
        budget,
        painted_box(
            b,
            [0.389, 0.611, 0.25, 0.917, 0.54, 0.70],
            swatch::RED,
            &stack,
        ),
    );
    let mast = [
        (at(b, 0.5, 0.542, 0.28), at(b, 0.5, 1.0, 0.28)),
        (at(b, 0.5, 0.854, 0.28), at(b, 0.744, 0.854, 0.28)),
    ];
    built.try_add(budget, rods_piece(&mast, 0.0133 * b.width(), swatch::WHITE));
    let mut towgear = box_piece(b, 0.322, 0.678, 0.25, 0.375, 0.72, 0.89, swatch::DARK_RED);
    towgear.push(rods_piece(
        &[
            (at(b, 0.367, 0.375, 0.78), at(b, 0.367, 0.521, 0.78)),
            (at(b, 0.633, 0.375, 0.78), at(b, 0.633, 0.521, 0.78)),
            (at(b, 0.367, 0.521, 0.78), at(b, 0.633, 0.521, 0.78)),
        ],
        0.0133 * b.width(),
        swatch::BLACK,
    ));
    built.try_add(budget, towgear);
    let fenders = [
        (at(b, 0.167, 0.3017, 0.15), at(b, 0.167, 0.3017, 0.86)),
        (at(b, 0.833, 0.3017, 0.15), at(b, 0.833, 0.3017, 0.86)),
    ];
    built.try_add(
        budget,
        rods_piece(&fenders, 0.0111 * b.width(), swatch::BLACK),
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
    let trim = trim_colour(p, swatch::NAVY_GREY);
    let deck = 0.262;
    let mut marked = body::body(b, &decked(&hull, deck), paint);
    for (x, z) in [([0.12, 0.88], [0.17, 0.82]), ([0.22, 0.78], [0.82, 0.887])] {
        mark(b, On::Top(deck), 0.004, &rect(x, z), trim).lay(&mut marked, &mut Budget(u32::MAX));
    }
    built.try_add(budget, marked);
    let deck_band = [Patch::new([0.0, 0.3, 1.0, 0.41], trim)];
    built.try_add(
        budget,
        painted_box(
            b,
            [0.14, 0.86, 0.22, 0.508, 0.18, 0.83],
            swatch::WHITE,
            &deck_band,
        ),
    );
    let windows = [Patch::new([0.04, 0.52, 0.96, 0.72], trim)];
    built.try_add(
        budget,
        painted_box(
            b,
            [0.20, 0.80, 0.48, 0.6655, 0.26, 0.74],
            swatch::WHITE,
            &windows,
        ),
    );
    built.try_add(
        budget,
        box_piece(b, 0.25, 0.75, 0.784, 0.813, 0.34, 0.66, trim),
    );
    built.try_add(
        budget,
        painted_box(
            b,
            [0.28, 0.72, 0.66, 0.784, 0.34, 0.66],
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
    let (centre_y, centre_z, reach_y, reach_z) = (0.1835, 0.07, 0.167, 0.065);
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
        // Short of the upper hull's stern cap, so their end faces do not overlap.
        sec(0.001, 0.085, 0.17, 0.383, 0.326, 0.783, 0.891),
        sec(0.16, 0.0, 0.17, 0.383, 0.478, 0.978, 1.0),
        sec(0.84, 0.0, 0.17, 0.383, 0.478, 0.978, 1.0),
        sec(1.0, 0.255, 0.383, 0.468, 0.0, 0.0, 0.0),
    ];
    let upper = [
        sec(0.0, 0.34, 0.426, 0.638, 0.283, 0.739, 0.848),
        sec(0.16, 0.298, 0.383, 0.638, 0.435, 0.913, 0.957),
        sec(0.84, 0.298, 0.383, 0.638, 0.435, 0.913, 0.957),
        sec(1.0, 0.468, 0.596, 0.681, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &lower, trim));
    built.try_add(budget, body::body(b, &upper, paint));
    built.try_add(
        budget,
        box_piece(b, 0.13, 0.87, 0.638, 0.681, 0.18, 0.82, paint),
    );
    let bridge_band = [Patch::new([0.08, 0.28, 0.92, 0.62], swatch::GLASS)];
    built.try_add(
        budget,
        painted_box(
            b,
            [0.196, 0.804, 0.681, 0.936, 0.44, 0.78],
            paint,
            &bridge_band,
        ),
    );
    built.try_add(
        budget,
        taper_piece(
            b,
            0.424,
            0.576,
            0.766,
            0.957,
            0.34,
            0.44,
            [0.10, 0.10, 0.12, 0.02],
            trim,
        ),
    );
    built.try_add(
        budget,
        box_piece(b, 0.435, 0.565, 0.957, 1.0, 0.35, 0.42, trim),
    );
}

/// A long tanker with a red hull, deck piping and a low aft wheelhouse.
pub(super) fn tanker(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.054, 0.27, 0.595, 0.447, 0.957, 0.979),
        sec(0.12, 0.0, 0.216, 0.486, 0.83, 0.979, 1.0),
        sec(0.84, 0.0, 0.216, 0.486, 0.83, 0.979, 1.0),
        sec(1.0, 0.108, 0.351, 0.649, 0.0, 0.0, 0.0),
    ];
    let deck = 0.54;
    let mut marked = body::body(b, &decked(&hull, deck), paint);
    mark(
        b,
        On::Top(deck),
        0.004,
        // To where the sloped stern and bow rise through the deck's level.
        &rect([0.096, 0.904], [0.06, 0.893]),
        swatch::GREY,
    )
    .lay(&mut marked, &mut Budget(u32::MAX));
    built.try_add(budget, marked);
    built.try_add(
        budget,
        painted_box(
            b,
            [0.202, 0.798, 0.486, 0.892, 0.07, 0.24],
            paint.darker(0.18),
            &[Patch::new([0.10, 0.6, 0.90, 0.8], swatch::GLASS)],
        ),
    );
    built.try_add(
        budget,
        taper_piece(
            b,
            0.181,
            0.819,
            0.892,
            1.0,
            0.07,
            0.24,
            [0.06, 0.06, 0.10, 0.10],
            trim_colour(p, swatch::WHITE),
        ),
    );
    let pipes = [
        (at(b, 0.309, deck, 0.26), at(b, 0.309, deck, 0.90)),
        (at(b, 0.5, deck, 0.26), at(b, 0.5, deck, 0.90)),
        (at(b, 0.691, deck, 0.26), at(b, 0.691, deck, 0.90)),
    ];
    built.try_add(
        budget,
        rods_piece(&pipes, 0.0096 * b.width(), swatch::BLACK),
    );
}
