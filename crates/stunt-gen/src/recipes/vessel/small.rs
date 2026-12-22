//! Small power and rowing boats.

use super::common::{
    at, both_windings, box_piece, has, rods_piece, sec, share_box, single, taper_piece, trim_colour,
};
use super::{Feature, Params};
use crate::parts::body;
use crate::prelude::*;

/// A low planing boat with a raised wedge bow, raked windscreen, and open cockpit.
pub(super) fn speedboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let lower_colour = trim_colour(p, paint.darker(0.3));
    let hull = [
        sec(0.0, 0.04, 0.12, 0.23, 0.08, 0.20, 0.18),
        sec(0.14, 0.03, 0.12, 0.22, 0.28, 0.64, 0.62),
        sec(0.55, 0.03, 0.12, 0.23, 0.38, 0.88, 0.78),
        sec(0.84, 0.02, 0.12, 0.22, 0.16, 0.58, 0.52),
        sec(0.96, 0.08, 0.17, 0.27, 0.08, 0.30, 0.40),
        sec(1.0, 0.12, 0.18, 0.25, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, lower_colour));
    built.try_add(
        budget,
        box_piece(b, 0.25, 0.75, 0.23, 0.25, 0.08, 0.89, paint.darker(0.08)),
    );
    let screen = share_box(b, 0.22, 0.78, 0.25, 0.37, 0.48, 0.58).map_or_else(Model::new, |s| {
        let [_, _, _, front, _, _] = crate::solid::taper_sides([0.0, 0.0, 0.0, 0.5], false);
        single(both_windings(front.fit_box(s)), swatch::BLUE)
    });
    built.try_add(budget, screen);
    built.try_add(
        budget,
        box_piece(b, 0.43, 0.57, 0.25, 0.29, 0.17, 0.29, trim_colour(p, paint)),
    );
    let mut seats = box_piece(
        b,
        0.31,
        0.41,
        0.25,
        0.28,
        0.33,
        0.42,
        swatch::WHITE.darker(0.2),
    );
    seats.push(box_piece(
        b,
        0.59,
        0.69,
        0.25,
        0.28,
        0.33,
        0.42,
        swatch::WHITE.darker(0.2),
    ));
    built.try_add(budget, seats);
}

/// A narrow open rowboat with three thwarts and long outboard oars when requested.
pub(super) fn rowboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.06, 0.13, 0.36, 0.10, 0.22, 0.16),
        sec(0.18, 0.0, 0.10, 0.32, 0.14, 0.31, 0.30),
        sec(0.82, 0.0, 0.10, 0.32, 0.14, 0.31, 0.30),
        sec(1.0, 0.04, 0.13, 0.36, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        box_piece(
            b,
            0.37,
            0.63,
            0.32,
            0.335,
            0.15,
            0.85,
            swatch::BLACK.darker(0.1),
        ),
    );
    let thwarts = [0.28, 0.50, 0.72]
        .into_iter()
        .fold(Model::new(), |mut model, z| {
            model.push(box_piece(
                b,
                0.34,
                0.66,
                0.32,
                0.36,
                z - 0.025,
                z + 0.025,
                swatch::WOOD,
            ));
            model
        });
    built.try_add(budget, thwarts);
    if has(p, Feature::Oars) {
        let oars = [
            (at(b, 0.36, 0.37, 0.57), at(b, 0.02, 0.16, 0.39)),
            (at(b, 0.64, 0.37, 0.57), at(b, 0.98, 0.16, 0.39)),
        ];
        let mut blades = rods_piece(&oars, 0.008 * b.width(), swatch::DARK_WOOD);
        blades.push(taper_piece(
            b,
            0.02,
            0.08,
            0.14,
            0.18,
            0.34,
            0.40,
            [0.1, 0.1, 0.0, 0.1],
            swatch::DARK_WOOD,
        ));
        blades.push(taper_piece(
            b,
            0.92,
            0.98,
            0.14,
            0.18,
            0.34,
            0.40,
            [0.1, 0.1, 0.0, 0.1],
            swatch::DARK_WOOD,
        ));
        built.try_add(budget, blades);
    }
}
