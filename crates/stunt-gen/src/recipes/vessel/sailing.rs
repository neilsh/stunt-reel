//! Sailing craft builders: junk, sailboat, brigantine and tall ship.

use super::common::{
    at, box_piece, has, painted_box, rods_piece, round_piece, sec, sheet, single, taper_piece,
    together, transverse_sail, triangle_sail, trim_colour,
};
use super::{Feature, Params};
use crate::parts::bands::Patch;
use crate::parts::body;
use crate::parts::paint::Paint;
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
    // Proud of the hull's bow cap (at z 1.0), so its face never shares that plane.
    built.try_add(
        budget,
        taper_piece(
            b,
            0.3,
            0.7,
            0.10,
            0.18,
            0.88,
            1.01,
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
    // The rudder stands proud aft of the hull's stern cap (at z 0), so its back
    // face never shares that plane either.
    built.try_add(
        budget,
        taper_piece(
            b,
            0.4,
            0.6,
            0.0,
            0.14,
            -0.01,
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
    if p.paint == Paint::Blue {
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

/// A brigantine under full sail: four bellied square sails forward, a gaff mainsail and topsail
/// aft, staysails and two jibs, with a gunport strake, glazed sterncastle and masthead pennants.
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
    let trim = trim_colour(p, swatch::DARK_RED);
    built.try_add(budget, sterncastle(b, trim));
    built.try_add(budget, gunport_strake(b));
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
    for (z, top) in [(main_z, 0.96), (fore_z, 0.96)] {
        spars.push(rods_piece(
            &[(at(b, 0.5, 0.18, z), at(b, 0.5, top, z))],
            0.012 * b.width(),
            swatch::DARK_WOOD,
        ));
    }
    let tiers = [
        (0.30, 0.50, 0.42, 0.37, 0.025, 0.035),
        (0.51, 0.70, 0.46, 0.38, 0.025, 0.055),
        (0.71, 0.83, 0.34, 0.26, 0.015, 0.040),
        (0.86, 0.93, 0.22, 0.16, 0.010, 0.025),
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
    // The gaff topsail fills the mainmast above the gaff.
    sails.push(triangle_sail(
        b,
        0.505,
        [[0.68, main_z], [0.76, 0.13], [0.90, main_z]],
        swatch::WHITE,
    ));
    // Two jibs run down to the bowsprit, a hair apart so they never share a plane.
    for (x, corners) in [
        (0.495, [[0.76, fore_z], [0.24, 0.93], [0.23, 0.76]]),
        (0.515, [[0.92, fore_z], [0.26, 1.0], [0.40, 0.84]]),
    ] {
        sails.push(triangle_sail(b, x, corners, swatch::WHITE));
    }
    // Staysails fill the gap between the masts.
    for corners in [
        [[0.60, fore_z - 0.01], [0.24, 0.58], [0.30, 0.36]],
        [[0.84, fore_z - 0.01], [0.62, 0.60], [0.70, 0.34]],
    ] {
        sails.push(triangle_sail(b, 0.49, corners, swatch::WHITE));
    }
    built.try_add(budget, spars);
    built.try_add(budget, sails);
    built.try_add(
        budget,
        box_piece(b, 0.43, 0.57, 0.835, 0.855, 0.61, 0.67, swatch::WOOD),
    );
    let mut pennants = triangle_sail(
        b,
        0.5,
        [[0.99, main_z], [0.96, main_z - 0.13], [0.93, main_z]],
        trim,
    );
    pennants.push(triangle_sail(
        b,
        0.5,
        [[1.0, fore_z], [0.97, fore_z - 0.13], [0.94, fore_z]],
        trim,
    ));
    built.try_add(budget, pennants);
}

/// The raised stern cabin, glazed on every side under a plank roof.
fn sterncastle(b: Box3, colour: Colour) -> Model {
    let windows = [Patch::new([0.12, 0.40, 0.88, 0.72], swatch::GLASS)];
    let mut castle = painted_box(b, [0.31, 0.69, 0.19, 0.30, 0.03, 0.23], colour, &windows);
    castle.push(box_piece(
        b,
        0.29,
        0.71,
        0.30,
        0.32,
        0.02,
        0.24,
        swatch::DIRT,
    ));
    castle
}

/// A cream strake down each side of the hull, with a row of dark gunports.
fn gunport_strake(b: Box3) -> Model {
    let mut model = Model::new();
    for (x0, x1) in [(0.285, 0.305), (0.695, 0.715)] {
        model.push(box_piece(
            b,
            x0,
            x1,
            0.09,
            0.13,
            0.18,
            0.78,
            swatch::WHITE.darker(0.1),
        ));
    }
    for z in [0.26, 0.38, 0.50, 0.62, 0.70] {
        for (x0, x1) in [(0.275, 0.30), (0.70, 0.725)] {
            model.push(box_piece(
                b,
                x0,
                x1,
                0.095,
                0.125,
                z,
                z + 0.035,
                swatch::BLACK,
            ));
        }
    }
    model
}

/// A three-masted sailing ship with its yards crossed, under sail when the row says so.
pub(super) fn tall_ship(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let trim = trim_colour(p, paint);
    let lower = [
        sec(0.10, 0.07, 0.10, 0.12, 0.0, 0.02, 0.04),
        sec(0.22, 0.0, 0.06, 0.12, 0.14, 0.42, 0.48),
        sec(0.70, 0.0, 0.06, 0.12, 0.14, 0.42, 0.48),
        sec(0.86, 0.09, 0.11, 0.12, 0.0, 0.02, 0.04),
    ];
    built.try_add(budget, body::body(b, &lower, paint));
    let middle = [
        sec(0.0, 0.12, 0.16, 0.20, 0.30, 0.38, 0.38),
        sec(0.18, 0.12, 0.16, 0.20, 0.48, 0.50, 0.50),
        sec(0.72, 0.12, 0.16, 0.20, 0.48, 0.50, 0.50),
        sec(0.92, 0.18, 0.19, 0.20, 0.0, 0.02, 0.03),
    ];
    built.try_add(budget, body::body(b, &middle, trim));
    let deck = [
        [0.31, 0.205, 0.02],
        [0.69, 0.205, 0.02],
        [0.74, 0.205, 0.20],
        [0.74, 0.205, 0.72],
        [0.5, 0.205, 0.91],
        [0.26, 0.205, 0.72],
        [0.26, 0.205, 0.20],
    ];
    built.try_add(budget, sheet(b, &deck, swatch::DARK_WOOD));
    // The masts, stern to bow.
    let masts = [0.24, 0.45, 0.66];
    let ring = |z: f32, y: f32, radius: f32| -> Vec<[f32; 3]> {
        let [cx, cy, cz] = at(b, 0.5, y, z);
        (0u8..8)
            .map(|k| {
                let (s, c) = (std::f32::consts::TAU * f32::from(k) / 8.0).sin_cos();
                [cx + radius * c, cy, cz + radius * s]
            })
            .collect()
    };
    built.try_add(
        budget,
        together(masts.map(|z| {
            round_piece(
                &[
                    ring(z, 0.20, 0.028 * b.width()),
                    ring(z, 1.0, 0.012 * b.width()),
                ],
                Caps::Both,
                swatch::WOOD,
            )
        })),
    );
    for (y, half) in [(0.30, 0.50), (0.44, 0.50), (0.68, 0.32), (0.92, 0.25)] {
        built.try_add(
            budget,
            rods_piece(
                &masts.map(|z| (at(b, 0.5 - half, y, z), at(b, 0.5 + half, y, z))),
                0.008 * b.width(),
                swatch::DARK_WOOD,
            ),
        );
    }
    built.try_add(
        budget,
        rods_piece(
            &[
                (at(b, 0.5, 0.21, 0.86), at(b, 0.5, 0.30, 1.0)),
                (at(b, 0.5, 0.27, 0.24), at(b, 0.5, 0.27, 0.0)),
                (at(b, 0.5, 0.36, 0.24), at(b, 0.5, 0.44, 0.02)),
            ],
            0.008 * b.width(),
            swatch::DARK_WOOD,
        ),
    );
    built.try_add(
        budget,
        together([(0.10, 0.20), (0.52, 0.60)].map(|(z0, z1)| {
            taper_piece(
                b,
                0.38,
                0.62,
                0.20,
                0.27,
                z0,
                z1,
                [0.08, 0.08, 0.1, 0.1],
                paint.lighter(0.1),
            )
        })),
    );
    for z in masts {
        let shrouds: Vec<([f32; 3], [f32; 3])> = [0.26, 0.74]
            .into_iter()
            .flat_map(|x| [-0.045, -0.012, 0.022].map(|back| (x, back)))
            .map(|(x, back)| (at(b, x, 0.21, z + back), at(b, 0.5, 0.66, z)))
            .collect();
        built.try_add(
            budget,
            rods_piece(&shrouds, 0.002 * b.width(), swatch::BLACK),
        );
    }
    // The gunwale stands either side of the deck, its outer face proud of the hull's
    // side (which runs at x 0.25 and 0.75) so the two never share a plane.
    let gunwale = Paint::Tan.colour();
    built.try_add(
        budget,
        together(
            [(0.24, 0.27), (0.73, 0.76)]
                .map(|(x0, x1)| box_piece(b, x0, x1, 0.19, 0.25, 0.16, 0.74, gunwale)),
        ),
    );
    if has(p, Feature::Sails) {
        let white = swatch::WHITE;
        for (y0, y1, low, high) in [
            (0.31, 0.43, 0.46, 0.46),
            (0.45, 0.67, 0.46, 0.30),
            (0.69, 0.91, 0.30, 0.23),
        ] {
            built.try_add(
                budget,
                together(
                    masts.map(|z| {
                        transverse_sail(b, z + 0.008, y0, y1, low, high, 0.02, 0.045, white)
                    }),
                ),
            );
        }
        let gaff = [
            [0.5, 0.28, 0.23],
            [0.5, 0.28, 0.02],
            [0.5, 0.43, 0.03],
            [0.5, 0.355, 0.23],
        ];
        built.try_add(budget, sheet(b, &gaff, white));
    }
}
