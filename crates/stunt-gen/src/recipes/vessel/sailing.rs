//! Junk, sailboat and brigantine builders.

use super::common::{
    at, box_piece, has, rods_piece, sec, single, taper_piece, transverse_sail, triangle_sail,
    trim_colour,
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
        sec(0.0, 0.02, 0.10, 0.16, 0.16, 0.42, 0.40),
        sec(0.18, 0.0, 0.07, 0.10, 0.48, 0.90, 0.92),
        sec(0.80, 0.0, 0.07, 0.10, 0.48, 0.90, 0.92),
        sec(1.0, 0.05, 0.12, 0.14, 0.16, 0.42, 0.40),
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
        let (main_sail, main_battens) = junk_sail(b, 0.35, 0.22, 0.92, -1.0, 0.28, sail_colour);
        let (fore_sail, fore_battens) = junk_sail(b, 0.68, 0.20, 0.78, 1.0, 0.26, sail_colour);
        let mut sails = main_sail;
        sails.push(fore_sail);
        built.try_add(budget, sails);
        let mut strips = main_battens;
        strips.push(fore_battens);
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

/// One bowed fan of junk canvas and its horizontal battens, from a mast edge to the leech.
fn junk_sail(
    b: Box3,
    mast_z: f32,
    bottom: f32,
    top: f32,
    direction: f32,
    reach: f32,
    colour: Colour,
) -> (Model, Model) {
    let span = top - bottom;
    let edge = [
        (bottom + 0.08 * span, 0.46),
        (bottom + 0.50 * span, 1.0),
        (top - 0.08 * span, 0.46),
    ];
    let mut outline = vec![at(b, 0.5, bottom, mast_z)];
    outline.extend(
        edge.map(|(y, reach_scale)| at(b, 0.5, y, mast_z + direction * reach * reach_scale)),
    );
    outline.push(at(b, 0.5, top, mast_z));
    let mut solid = facing(&outline, [1.0, 0.0, 0.0]);
    solid.append(facing(&outline, [-1.0, 0.0, 0.0]));
    let sail = single(solid, colour);
    let battens = [0.2, 0.4, 0.6, 0.8]
        .into_iter()
        .fold(Model::new(), |mut model, fraction| {
            let y = bottom + fraction * span;
            let reach_scale = if fraction < 0.5 {
                0.46 + fraction * 1.08
            } else {
                0.46 + (1.0 - fraction) * 1.08
            };
            model.push(rods_piece(
                &[(
                    at(b, 0.5, y, mast_z),
                    at(b, 0.5, y, mast_z + direction * reach * reach_scale),
                )],
                0.008 * b.width(),
                swatch::DARK_WOOD,
            ));
            model
        });
    (sail, battens)
}

/// A small V-hulled sailboat with a mainsail, optional jib and optional ketch rig.
pub(super) fn sailboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    // A gaff rig's bowsprit takes the last of the box, so its hull stops short.
    let bow = if has(p, Feature::Gaff) { 0.90 } else { 1.0 };
    let hull = if has(p, Feature::Jib) {
        [
            sec(0.0, 0.04, 0.12, 0.18, 0.12, 0.32, 0.34),
            sec(0.28, 0.0, 0.08, 0.13, 0.18, 0.82, 0.84),
            sec(0.78, 0.0, 0.08, 0.13, 0.18, 0.82, 0.84),
            sec(bow, 0.03, 0.12, 0.17, 0.0, 0.0, 0.0),
        ]
    } else {
        [
            sec(0.0, 0.04, 0.12, 0.18, 0.35, 0.88, 0.90),
            sec(0.28, 0.0, 0.08, 0.13, 0.18, 0.98, 1.0),
            sec(0.78, 0.0, 0.08, 0.13, 0.18, 0.98, 1.0),
            sec(1.0, 0.03, 0.12, 0.17, 0.0, 0.0, 0.0),
        ]
    };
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
        if has(p, Feature::Gaff) {
            let (sail, spars) = gaff_sail(b, z, aft);
            sails.push(sail);
            masts.push(spars);
        } else {
            sails.push(triangle_sail(
                b,
                0.505,
                [[0.28, aft], [height, z], [0.28, z]],
                swatch::WHITE,
            ));
        }
    }
    if has(p, Feature::Gaff) {
        masts.push(rods_piece(
            &[(at(b, 0.5, 0.15, 0.84), at(b, 0.5, 0.23, 1.0))],
            0.012 * b.width(),
            swatch::DARK_WOOD,
        ));
    }
    if has(p, Feature::Jib) {
        sails.push(triangle_sail(
            b,
            0.505,
            [[0.84, 0.53], [0.24, 0.96], [0.24, 0.60]],
            swatch::WHITE,
        ));
    }
    built.try_add(budget, masts);
    built.try_add(budget, sails);
}

/// A four-cornered sail abaft the mast at `z`, reaching `aft`, with its boom and gaff.
fn gaff_sail(b: Box3, z: f32, aft: f32) -> (Model, Model) {
    let (tack, clew) = ([0.28, z], [0.28, aft]);
    let (peak, throat) = ([0.80, aft + 0.08], [0.66, z]);
    let corners = [tack, clew, peak, throat].map(|[y, z]| at(b, 0.505, y, z));
    let mut solid = facing(&corners, [1.0, 0.0, 0.0]);
    solid.append(facing(&corners, [-1.0, 0.0, 0.0]));
    let spars = rods_piece(
        &[[tack, clew], [throat, peak]]
            .map(|[[y0, z0], [y1, z1]]| (at(b, 0.5, y0, z0), at(b, 0.5, y1, z1))),
        0.010 * b.width(),
        swatch::DARK_WOOD,
    );
    (single(solid, swatch::WHITE), spars)
}

/// A brigantine with square-rigged foremast, gaff mainsail, jib and bowsprit.
pub(super) fn brigantine(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.0, 0.10, 0.20, 0.12, 0.34, 0.36),
        sec(0.18, 0.0, 0.08, 0.16, 0.18, 0.42, 0.40),
        sec(0.78, 0.0, 0.08, 0.16, 0.18, 0.42, 0.40),
        sec(0.92, 0.05, 0.16, 0.23, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        box_piece(b, 0.30, 0.70, 0.16, 0.19, 0.04, 0.78, swatch::DIRT),
    );
    built.try_add(
        budget,
        box_piece(b, 0.34, 0.66, 0.16, 0.19, 0.78, 0.86, swatch::DIRT),
    );
    built.try_add(
        budget,
        box_piece(b, 0.39, 0.61, 0.16, 0.19, 0.86, 0.92, swatch::DIRT),
    );
    built.try_add(
        budget,
        box_piece(b, 0.34, 0.66, 0.19, 0.23, 0.03, 0.23, swatch::DIRT),
    );
    let bowsprit = rods_piece(
        &[(at(b, 0.5, 0.20, 0.78), at(b, 0.5, 0.25, 1.0))],
        0.012 * b.width(),
        swatch::DARK_WOOD,
    );
    built.try_add(budget, bowsprit);
    let mut spars = Model::new();
    let mut sails = Model::new();
    let main_z = 0.31;
    let fore_z = 0.64;
    for (z, top) in [(main_z, 0.90), (fore_z, 0.96)] {
        spars.push(rods_piece(
            &[(at(b, 0.5, 0.18, z), at(b, 0.5, top, z))],
            0.012 * b.width(),
            swatch::DARK_WOOD,
        ));
    }
    let tiers = [
        (0.34, 0.50, 0.27, 0.22, 0.008, 0.012),
        (0.50, 0.71, 0.44, 0.40, 0.012, 0.020),
        (0.71, 0.84, 0.25, 0.20, 0.008, 0.012),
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
        [[0.84, fore_z], [0.24, 0.98], [0.23, 0.82]],
        swatch::WHITE,
    ));
    built.try_add(budget, spars);
    built.try_add(budget, sails);
}
