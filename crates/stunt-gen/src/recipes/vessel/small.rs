//! Small power and rowing boats.

use super::common::{
    at, box_piece, decked, has, rods_piece, sec, share_box, single, taper_piece, together,
    trim_colour,
};
use super::{Feature, Params};
use crate::parts::body;
use crate::parts::mark::{On, mark, rect};
use crate::prelude::*;

/// A low planing boat with a raised wedge bow, raked windscreen, and open cockpit.
pub(super) fn speedboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let lower_colour = trim_colour(p, paint.darker(0.3));
    let hull = [
        sec(0.0, 0.057, 0.286, 0.6, 0.091, 0.227, 0.205),
        sec(0.14, 0.029, 0.286, 0.571, 0.3182, 0.727, 0.705),
        sec(0.55, 0.029, 0.286, 0.6, 0.432, 1.0, 0.886),
        sec(0.84, 0.0, 0.286, 0.571, 0.182, 0.659, 0.591),
        sec(0.96, 0.171, 0.429, 0.714, 0.091, 0.341, 0.455),
        sec(1.0, 0.286, 0.457, 0.657, 0.0, 0.0, 0.0),
    ];
    let deck = 0.657;
    let mut marked = body::body(b, &decked(&hull, deck), lower_colour);
    mark(
        b,
        On::Top(deck),
        0.004,
        &rect([0.216, 0.784], [0.08, 0.89]),
        paint.darker(0.08),
    )
    .lay(&mut marked, &mut Budget(u32::MAX));
    built.try_add(budget, marked);
    let screen = share_box(b, 0.182, 0.818, 0.571, 1.0, 0.48, 0.58).map_or_else(Model::new, |s| {
        let [_, _, _, front, _, _] = crate::solid::taper_sides([0.0, 0.0, 0.0, 0.5], false);
        single(front.fit_box(s).two_sided(), swatch::BLUE)
    });
    built.try_add(budget, screen);
    built.try_add(
        budget,
        box_piece(
            b,
            0.42,
            0.58,
            0.571,
            0.771,
            0.17,
            0.29,
            trim_colour(p, paint),
        ),
    );
    let seat = |x0: f32, x1: f32| {
        let cloth = swatch::WHITE.darker(0.2);
        box_piece(b, x0, x1, 0.571, 0.743, 0.33, 0.42, cloth)
    };
    built.try_add(budget, together([seat(0.284, 0.398), seat(0.602, 0.716)]));
}

/// A narrow open rowboat with three thwarts and long outboard oars when requested.
pub(super) fn rowboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.157, 0.341, 0.945, 0.103, 0.227, 0.165),
        sec(0.18, 0.0, 0.262, 0.84, 0.145, 0.32, 0.31),
        sec(0.82, 0.0, 0.262, 0.84, 0.145, 0.32, 0.31),
        sec(1.0, 0.105, 0.341, 0.945, 0.0, 0.0, 0.0),
    ];
    let mut marked = body::body(b, &hull, paint);
    mark(
        b,
        On::Top(0.86),
        0.11,
        &rect([0.366, 0.634], [0.15, 0.85]),
        swatch::BLACK.darker(0.1),
    )
    .lay(&mut marked, &mut Budget(u32::MAX));
    built.try_add(budget, marked);
    let thwarts = together([0.28, 0.50, 0.72].map(|z| {
        box_piece(
            b,
            0.335,
            0.665,
            0.84,
            0.945,
            z - 0.025,
            z + 0.025,
            swatch::WOOD,
        )
    }));
    built.try_add(budget, thwarts);
    if has(p, Feature::Oars) {
        let oars = [
            (at(b, 0.355, 0.971, 0.57), at(b, 0.004, 0.42, 0.39)),
            (at(b, 0.645, 0.971, 0.57), at(b, 0.996, 0.42, 0.39)),
        ];
        let mut blades = rods_piece(&oars, 0.00826 * b.width(), swatch::DARK_WOOD);
        for [x0, x1] in [[0.004, 0.066], [0.934, 0.996]] {
            blades.push(taper_piece(
                b,
                x0,
                x1,
                0.367,
                0.472,
                0.34,
                0.40,
                [0.1, 0.1, 0.0, 0.1],
                swatch::DARK_WOOD,
            ));
        }
        // A rowlock on each gunwale holds its oar.
        for [x0, x1] in [[0.34, 0.365], [0.635, 0.66]] {
            blades.push(box_piece(
                b,
                x0,
                x1,
                0.84,
                0.95,
                0.555,
                0.585,
                swatch::DARK_WOOD,
            ));
        }
        built.try_add(budget, blades);
    }
}
