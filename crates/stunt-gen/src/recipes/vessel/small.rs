//! Small power and rowing boats.

use super::common::{
    at, both_windings, box_piece, has, rods_piece, sec, share_box, single, taper_piece, trim_colour,
};
use super::{Feature, Params};
use crate::parts::body;
use crate::parts::railing::{self, Railing};
use crate::prelude::*;

/// The palette index of a white lamp, as the other recipes use.
const LAMP_INDEX: u8 = 218;

/// A speedboat: a two-band hull, deck, raked windscreen, cabin top, seats, and bow rails.
pub(super) fn speedboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let lower_colour = trim_colour(p, paint.darker(0.3));
    let lower = [
        sec(0.0, 0.0, 0.14, 0.20, 0.50, 0.92, 0.92),
        sec(0.55, 0.0, 0.14, 0.20, 0.44, 1.0, 1.0),
        sec(0.85, 0.04, 0.18, 0.24, 0.12, 0.70, 0.70),
        sec(1.0, 0.14, 0.22, 0.26, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &lower, lower_colour));
    let upper = [
        sec(0.0, 0.20, 0.30, 0.40, 0.92, 0.92, 0.94),
        sec(0.55, 0.20, 0.30, 0.40, 1.0, 1.0, 1.0),
        sec(0.85, 0.24, 0.30, 0.40, 0.70, 0.70, 0.72),
        sec(1.0, 0.26, 0.40, 0.40, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &upper, paint));
    built.try_add(
        budget,
        box_piece(
            b,
            0.12,
            0.88,
            0.40,
            0.42,
            0.02,
            0.82,
            swatch::WHITE.darker(0.08),
        ),
    );
    let screen = share_box(b, 0.12, 0.88, 0.40, 0.56, 0.52, 0.60).map_or_else(Model::new, |s| {
        let [_, _, _, front, _, _] = crate::solid::taper_sides([0.0, 0.0, 0.0, 0.5], false);
        single(both_windings(front.fit_box(s)), swatch::GLASS)
    });
    built.try_add(budget, screen);
    built.try_add(
        budget,
        taper_piece(
            b,
            0.18,
            0.82,
            0.40,
            0.58,
            0.30,
            0.52,
            [0.1, 0.1, 0.0, 0.3],
            trim_colour(p, paint),
        ),
    );
    let mut seats = box_piece(
        b,
        0.20,
        0.44,
        0.42,
        0.50,
        0.18,
        0.30,
        swatch::WHITE.darker(0.2),
    );
    seats.push(box_piece(
        b,
        0.56,
        0.80,
        0.42,
        0.50,
        0.18,
        0.30,
        swatch::WHITE.darker(0.2),
    ));
    built.try_add(budget, seats);
    let bow = [
        at(b, 0.15, 0.42, 0.55),
        at(b, 0.08, 0.42, 0.82),
        at(b, 0.50, 0.42, 0.95),
        at(b, 0.92, 0.42, 0.82),
        at(b, 0.85, 0.42, 0.55),
    ];
    let mut rails = railing::railing(
        Path::new(&bow),
        Railing {
            post_spacing: 0.3 * b.width(),
            rails: 1,
            ..Railing::new(0.12 * b.height())
        },
        swatch::CHROME,
    );
    rails.lamp(at(b, 0.30, 0.46, 0.88), LAMP_INDEX);
    rails.lamp(at(b, 0.70, 0.46, 0.88), LAMP_INDEX);
    built.try_add(budget, rails);
}

/// A narrow open rowboat with three thwarts and oars when requested.
pub(super) fn rowboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.06, 0.13, 0.36, 0.16, 0.82, 0.86),
        sec(0.18, 0.0, 0.10, 0.32, 0.16, 0.98, 1.0),
        sec(0.82, 0.0, 0.10, 0.32, 0.16, 0.98, 1.0),
        sec(1.0, 0.04, 0.13, 0.36, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        box_piece(
            b,
            0.20,
            0.80,
            0.31,
            0.33,
            0.13,
            0.87,
            swatch::BLACK.darker(0.1),
        ),
    );
    let thwarts = [0.28, 0.50, 0.72]
        .into_iter()
        .fold(Model::new(), |mut model, z| {
            model.push(box_piece(
                b,
                0.16,
                0.84,
                0.33,
                0.39,
                z - 0.025,
                z + 0.025,
                swatch::WOOD,
            ));
            model
        });
    built.try_add(budget, thwarts);
    if has(p, Feature::Oars) {
        let oars = [
            (at(b, 0.43, 0.35, 0.34), at(b, 0.04, 0.36, 0.27)),
            (at(b, 0.57, 0.35, 0.66), at(b, 0.96, 0.36, 0.73)),
        ];
        let mut blades = rods_piece(&oars, 0.012 * b.width(), swatch::DARK_WOOD);
        blades.push(box_piece(
            b,
            0.00,
            0.12,
            0.35,
            0.37,
            0.23,
            0.31,
            swatch::DARK_WOOD,
        ));
        blades.push(box_piece(
            b,
            0.88,
            1.00,
            0.35,
            0.37,
            0.69,
            0.77,
            swatch::DARK_WOOD,
        ));
        built.try_add(budget, blades);
    }
}
