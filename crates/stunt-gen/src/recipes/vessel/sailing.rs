//! Junk, sailboat and brigantine builders.

use super::common::{
    at, battens, box_piece, has, rods_piece, sail, sec, single, taper_piece, transverse_sail,
    triangle_sail, trim_colour,
};
use super::{Feature, Params};
use crate::parts::body;
use crate::prelude::*;
use crate::solid::facing;

/// A junk with a raised stern, high bow post, two masts and battened sails.
pub(super) fn junk(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let trim = trim_colour(p, paint);
    let hull = [
        sec(0.0, 0.02, 0.10, 0.16, 0.40, 0.90, 0.90),
        sec(0.18, 0.0, 0.07, 0.10, 0.55, 1.0, 1.0),
        sec(0.80, 0.0, 0.07, 0.10, 0.55, 1.0, 1.0),
        sec(1.0, 0.05, 0.12, 0.14, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        taper_piece(
            b,
            0.1,
            0.9,
            0.10,
            0.22,
            0.0,
            0.20,
            [0.1, 0.1, 0.3, 0.0],
            trim,
        ),
    );
    built.try_add(
        budget,
        taper_piece(
            b,
            0.3,
            0.7,
            0.10,
            0.18,
            0.88,
            1.0,
            [0.3, 0.3, 0.0, 0.0],
            trim,
        ),
    );
    let radius = 0.015 * b.width();
    let masts = [
        (at(b, 0.5, 0.10, 0.35), at(b, 0.5, 0.95, 0.35)),
        (at(b, 0.5, 0.10, 0.68), at(b, 0.5, 0.80, 0.68)),
    ];
    built.try_add(budget, rods_piece(&masts, radius, swatch::DARK_WOOD));
    if has(p, Feature::Sails) {
        let sail_colour = swatch::BLUE.lighter(0.45);
        let mut sails = sail(b, 0.5, 0.12, 0.42, 0.20, 0.38, 0.25, 0.92, sail_colour);
        sails.push(sail(
            b,
            0.5,
            0.52,
            0.80,
            0.60,
            0.76,
            0.22,
            0.76,
            sail_colour,
        ));
        built.try_add(budget, sails);
        let mut strips = battens(b, 0.12, 0.42, 0.20, 0.38, 0.25, 0.92);
        strips.push(battens(b, 0.52, 0.80, 0.60, 0.76, 0.22, 0.76));
        built.try_add(budget, strips);
    }
    built.try_add(
        budget,
        taper_piece(
            b,
            0.4,
            0.6,
            0.0,
            0.14,
            0.0,
            0.06,
            [0.2, 0.2, 0.0, 0.3],
            swatch::DARK_WOOD,
        ),
    );
}

/// A small V-hulled sailboat with a single sail or a two-mast ketch rig.
pub(super) fn sailboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.04, 0.12, 0.18, 0.35, 0.88, 0.90),
        sec(0.28, 0.0, 0.08, 0.13, 0.18, 0.98, 1.0),
        sec(0.78, 0.0, 0.08, 0.13, 0.18, 0.98, 1.0),
        sec(1.0, 0.03, 0.12, 0.17, 0.0, 0.0, 0.0),
    ];
    let deck_colour = trim_colour(p, swatch::DIRT);
    let mut hull_model = body::body(b, &hull, paint);
    if p.paint == crate::parts::paint::Paint::Blue {
        hull_model = hull_model.recolour_level(paint, swatch::GREY.darker(0.25));
    }
    built.try_add(budget, hull_model);
    built.try_add(
        budget,
        box_piece(b, 0.18, 0.82, 0.13, 0.15, 0.14, 0.87, deck_colour),
    );
    built.try_add(
        budget,
        taper_piece(
            b,
            0.34,
            0.66,
            0.15,
            0.28,
            0.08,
            0.24,
            [0.08, 0.08, 0.12, 0.10],
            swatch::WHITE.darker(0.1),
        ),
    );
    let rig = if has(p, Feature::Ketch) {
        [(0.34, 0.68), (0.68, 0.80)]
    } else {
        [(0.53, 0.86), (0.0, 0.0)]
    };
    let mut masts = Model::new();
    let mut sails = Model::new();
    for (index, (z, height)) in rig.into_iter().enumerate() {
        if index == 1 && !has(p, Feature::Ketch) {
            continue;
        }
        masts.push(rods_piece(
            &[(at(b, 0.5, 0.16, z), at(b, 0.5, height, z))],
            0.014 * b.width(),
            swatch::DARK_WOOD,
        ));
        let aft = (z - 0.32).max(0.06);
        sails.push(triangle_sail(
            b,
            0.505,
            [[0.28, aft], [height, z], [0.28, z]],
            swatch::WHITE,
        ));
    }
    built.try_add(budget, masts);
    built.try_add(budget, sails);
}

/// A brigantine with square-rigged foremast, gaff mainsail, jib and bowsprit.
pub(super) fn brigantine(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.0, 0.10, 0.20, 0.28, 0.82, 0.86),
        sec(0.18, 0.0, 0.08, 0.16, 0.16, 0.98, 1.0),
        sec(0.78, 0.0, 0.08, 0.16, 0.16, 0.98, 1.0),
        sec(1.0, 0.05, 0.16, 0.23, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        box_piece(b, 0.12, 0.88, 0.16, 0.19, 0.04, 0.78, swatch::DIRT),
    );
    built.try_add(
        budget,
        box_piece(b, 0.20, 0.80, 0.16, 0.19, 0.78, 0.86, swatch::DIRT),
    );
    built.try_add(
        budget,
        box_piece(b, 0.32, 0.68, 0.16, 0.19, 0.86, 0.92, swatch::DIRT),
    );
    built.try_add(
        budget,
        box_piece(b, 0.14, 0.86, 0.19, 0.23, 0.03, 0.23, swatch::DIRT),
    );
    let bowsprit = rods_piece(
        &[(at(b, 0.5, 0.20, 0.84), at(b, 0.5, 0.25, 1.0))],
        0.012 * b.width(),
        swatch::DARK_WOOD,
    );
    built.try_add(budget, bowsprit);
    let mut spars = Model::new();
    let mut sails = Model::new();
    let main_z = 0.31;
    let fore_z = 0.64;
    for (z, top) in [(main_z, 0.96), (fore_z, 0.90)] {
        spars.push(rods_piece(
            &[(at(b, 0.5, 0.18, z), at(b, 0.5, top, z))],
            0.012 * b.width(),
            swatch::DARK_WOOD,
        ));
    }
    let tiers = [
        (0.40, 0.56, 0.34, 0.30, 0.010, 0.018),
        (0.58, 0.73, 0.27, 0.22, 0.008, 0.014),
    ];
    for (bottom, top, bottom_width, top_width, notch, billow) in tiers {
        sails.push(transverse_sail(
            b,
            fore_z,
            bottom,
            top,
            bottom_width,
            top_width,
            notch,
            billow,
            swatch::WHITE,
        ));
        spars.push(rods_piece(
            &[(
                at(b, 0.5 - top_width, top, fore_z),
                at(b, 0.5 + top_width, top, fore_z),
            )],
            0.008 * b.width(),
            swatch::DARK_WOOD,
        ));
    }
    // The mainmast carries a four-sided gaff sail aft of its mast.
    let gaff = [
        at(b, 0.505, 0.34, main_z),
        at(b, 0.505, 0.34, 0.09),
        at(b, 0.505, 0.73, 0.13),
        at(b, 0.505, 0.66, main_z),
    ];
    let mut mainsail = facing(&gaff, [1.0, 0.0, 0.0]);
    mainsail.append(facing(&gaff, [-1.0, 0.0, 0.0]));
    sails.push(single(mainsail, swatch::WHITE));
    spars.push(rods_piece(
        &[
            (at(b, 0.5, 0.34, main_z), at(b, 0.5, 0.34, 0.09)),
            (at(b, 0.5, 0.66, main_z), at(b, 0.5, 0.73, 0.13)),
        ],
        0.009 * b.width(),
        swatch::DARK_WOOD,
    ));
    // The jib reaches from high on the foremast to the bowsprit tip and its foot.
    sails.push(triangle_sail(
        b,
        0.505,
        [[0.90, fore_z], [0.25, 1.0], [0.20, 0.84]],
        swatch::WHITE,
    ));
    built.try_add(budget, spars);
    built.try_add(budget, sails);
}
