//! Military vessels and carriers.

use super::common::{
    at, box_piece, cut_ring, decked, face_frame, has, knob, lofted, painted_box, rods_piece, sec,
    share_box, single, taper_piece, together, trim_colour,
};
use super::{Feature, Params};
use crate::parts::bands::Patch;
use crate::parts::body;
use crate::parts::mark::{On, mark, rect};
use crate::parts::paint::Paint;
use crate::parts::railing::{self, Railing};
use crate::parts::tiers;
use crate::parts::truss::{self, Pattern};
use crate::prelude::*;
use crate::solid::tube;

/// A grey-green gunboat with a low bridge, funnel, mast, two turrets and rails.
pub(super) fn gunboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.0, 0.139, 0.222, 0.55, 0.96, 0.96),
        sec(0.70, 0.0, 0.139, 0.222, 0.55, 1.0, 1.0),
        sec(0.92, 0.028, 0.167, 0.25, 0.18, 0.64, 0.70),
        sec(1.0, 0.236, 0.236, 0.236, 0.0, 0.0, 0.0),
    ];
    let deck = 0.2361;
    let mut marked = body::body(b, &decked(&hull, deck), paint);
    mark(
        b,
        On::Top(deck),
        0.004,
        &rect([0.06, 0.94], [0.03, 0.78]),
        trim_colour(p, paint).darker(0.2),
    )
    .lay(&mut marked, &mut Budget(u32::MAX));
    built.try_add(budget, marked);
    let bridge_colour = swatch::NAVY_GREY;
    let bridge = share_box(b, 0.32, 0.68, 0.222, 0.528, 0.46, 0.62).map_or_else(Model::new, |s| {
        tiers::tiers(s, Side::N, 3, None, bridge_colour)
    });
    built.try_add(budget, bridge);
    built.try_add(
        budget,
        taper_piece(
            b,
            0.38,
            0.62,
            0.222,
            0.639,
            0.30,
            0.40,
            [0.15, 0.15, 0.2, 0.0],
            paint.darker(0.2),
        ),
    );
    // Down into the bridge's middle tier (its top is at 0.43), so the mast stands on it.
    let mast = [(at(b, 0.5, 0.389, 0.54), at(b, 0.5, 1.0, 0.54))];
    built.try_add(
        budget,
        rods_piece(&mast, 0.009 * b.width(), swatch::NAVY_GREY.darker(0.12)),
    );
    let gun_radius = 0.02 * b.width();
    let mut turrets = taper_piece(
        b,
        0.32,
        0.68,
        0.222,
        0.389,
        0.72,
        0.86,
        [0.2, 0.2, 0.2, 0.2],
        paint.lighter(0.1),
    );
    turrets.push(rods_piece(
        &[(at(b, 0.5, 0.333, 0.86), at(b, 0.5, 0.333, 1.0))],
        gun_radius,
        paint.lighter(0.1),
    ));
    turrets.push(taper_piece(
        b,
        0.32,
        0.68,
        0.222,
        0.389,
        0.08,
        0.20,
        [0.2, 0.2, 0.2, 0.2],
        paint.lighter(0.1),
    ));
    turrets.push(rods_piece(
        &[(at(b, 0.5, 0.333, 0.20), at(b, 0.5, 0.333, 0.30))],
        gun_radius,
        paint.lighter(0.1),
    ));
    built.try_add(budget, turrets);
    if has(p, Feature::Rails) {
        let left = [at(b, 0.06, deck, 0.05), at(b, 0.06, deck, 0.85)];
        let right = [at(b, 0.94, deck, 0.05), at(b, 0.94, deck, 0.85)];
        let spec = Railing::new(0.167 * b.height());
        let mut rails = railing::railing(Path::new(&left), spec, swatch::GREY);
        rails.push(railing::railing(Path::new(&right), spec, swatch::GREY));
        built.try_add(budget, rails);
    }
    let mut lamp = Model::new();
    lamp.lamp(at(b, 0.5, 1.028, 0.54), 218);
    built.try_add(budget, lamp);
}

/// The warship's height shares, one set for each thing a ship can end at: its mast, funnel or pole.
/// Films stand props on the decks, so they keep these heights.
struct Heights {
    /// Bottom edge, belt and top edge of each hull section, stern first.
    hull: [[f32; 3]; 4],
    /// The level the deck marks are laid from, and how far they reach to the sloping hull top.
    deck: [f32; 2],
    /// Where the superstructure stands, and its two tiers' tops.
    house: [f32; 3],
    /// The fore gun's foot, roof and barrel.
    gun: [f32; 3],
    /// The top of the raised foredeck.
    foredeck: f32,
    /// The top of the helicopter pad.
    pad: f32,
}

/// [`Heights`] with a `tall_mast` or `tower_mast`.
const TALL: Heights = Heights {
    hull: [
        [0.052, 0.134, 0.258],
        [0.0, 0.103, 0.247],
        [0.01, 0.124, 0.268],
        [0.093, 0.175, 0.278],
    ],
    deck: [0.263, 0.031],
    house: [0.247, 0.402, 0.464],
    gun: [0.175, 0.258, 0.227],
    foredeck: 0.2928,
    pad: 0.2887,
};

/// [`Heights`] with a `lattice_mast`.
const LATTICE: Heights = Heights {
    hull: [
        [0.054, 0.1403, 0.2698],
        [0.0, 0.1079, 0.259],
        [0.0108, 0.1295, 0.2806],
        [0.0971, 0.1835, 0.2914],
    ],
    deck: [0.2752, 0.033],
    house: [0.259, 0.4209, 0.4856],
    gun: [0.1835, 0.2698, 0.2374],
    foredeck: 0.3065,
    pad: 0.3022,
};

/// [`Heights`] of a `stepped` ship.
const STEPPED: Heights = Heights {
    hull: [
        [0.068, 0.178, 0.342],
        [0.0, 0.137, 0.329],
        [0.014, 0.164, 0.356],
        [0.123, 0.233, 0.37],
    ],
    deck: [0.349, 0.041],
    house: [0.329, 0.534, 0.616],
    gun: [0.233, 0.342, 0.301],
    foredeck: 0.389,
    pad: 0.3836,
};

/// [`Heights`] of a ship with one plain pole.
const PLAIN: Heights = Heights {
    hull: [
        [0.0704, 0.1831, 0.3521],
        [0.0, 0.1408, 0.338],
        [0.0141, 0.169, 0.3662],
        [0.1268, 0.2394, 0.3803],
    ],
    deck: [0.3592, 0.042],
    house: [0.338, 0.5493, 0.6338],
    gun: [0.2394, 0.3521, 0.3099],
    foredeck: 0.4,
    pad: 0.3944,
};

/// A frigate with a stepped bridge, mast, fore gun and aft helideck marking.
pub(super) fn warship(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let lattice = has(p, Feature::LatticeMast);
    let masted = lattice || has(p, Feature::TallMast) || has(p, Feature::TowerMast);
    let heights = if lattice {
        LATTICE
    } else if masted {
        TALL
    } else if has(p, Feature::Stepped) {
        STEPPED
    } else {
        PLAIN
    };
    // A named deck colour is a deck laid on the hull.
    let planks = match (p.trim, masted) {
        (None, _) => 0.0,
        (Some(_), true) => 0.0041,
        (Some(_), false) => 0.0055,
    };
    let [s0, s1, s2, s3] = heights.hull;
    let section = |at: f32, [y0, belt, y1]: [f32; 3], [bottom, shoulder, top]: [f32; 3]| {
        sec(at, y0, belt, y1 + planks, bottom, shoulder, top)
    };
    let hull = [
        section(0.0, s0, [0.18, 0.66, 0.82]),
        section(0.56, s1, [0.16, 0.78, 1.0]),
        section(0.88, s2, [0.12, 0.68, 0.82]),
        section(1.0, s3, [0.0, 0.0, 0.0]),
    ];
    let mut marked = body::body(b, &hull, paint);
    mark_decks(p, b, heights.deck, &mut marked);
    built.try_add(budget, marked);
    let [foot, middle, roof] = heights.house;
    if has(p, Feature::Stepped) {
        built.try_add(budget, stepped_house(b));
    } else {
        built.try_add(
            budget,
            taper_piece(
                b,
                0.27,
                0.73,
                foot,
                middle,
                0.45,
                0.72,
                [0.22, 0.22, 0.18, 0.18],
                swatch::GREY,
            ),
        );
        let mut bridge = taper_piece(
            b,
            0.36,
            0.64,
            middle,
            roof,
            0.49,
            0.67,
            [0.1, 0.1, 0.12, 0.12],
            swatch::GREY,
        );
        if has(p, Feature::BridgeBand) {
            bridge_band(b, [middle, roof], &mut bridge);
        }
        built.try_add(budget, bridge);
    }
    masts(p, b, budget, built);
    if masted {
        let slope = [0.14, 0.14, 0.10, 0.10];
        let shelter = if lattice { 0.3777 } else { 0.361 };
        built.try_add(
            budget,
            taper_piece(
                b,
                0.28,
                0.72,
                foot,
                shelter,
                0.27,
                0.43,
                slope,
                swatch::GREY,
            ),
        );
    }
    let [low, high, bore] = heights.gun;
    let mut guns = taper_piece(
        b,
        0.35,
        0.65,
        low,
        high,
        0.78,
        0.88,
        [0.2, 0.2, 0.2, 0.2],
        paint,
    );
    guns.push(rods_piece(
        &[(at(b, 0.5, bore, 0.86), at(b, 0.5, bore, 1.0))],
        0.016 * b.width(),
        paint,
    ));
    built.try_add(budget, guns);
    if has(p, Feature::Helideck) {
        let (rim, centre) = (swatch::BLACK, swatch::RED.lighter(0.5));
        let mut pad = box_piece(b, 0.22, 0.78, low, heights.pad, 0.12, 0.30, rim);
        for (x, z, colour) in [
            ([0.25, 0.75], [0.15, 0.27], centre),
            ([0.30, 0.70], [0.18, 0.24], rim),
        ] {
            mark(b, On::Top(heights.pad), 0.004, &rect(x, z), colour)
                .lay(&mut pad, &mut Budget(u32::MAX));
        }
        built.try_add(budget, pad);
    }
    if has(p, Feature::Foredeck) {
        let plan = [
            [0.14, 0.66],
            [0.86, 0.66],
            [0.78, 0.84],
            [0.5, 0.93],
            [0.22, 0.84],
        ];
        let colour = swatch::NAVY_GREY.darker(0.2);
        built.try_add(budget, slab(b, &plan, low, heights.foredeck, colour));
    }
}

/// A named deck colour, flat on the warship's hull's top.
fn mark_decks(p: &Params, b: Box3, [level, reach]: [f32; 2], hull: &mut Model) {
    let mut lay = |ring: &[[f32; 2]], colour: Colour| {
        mark(b, On::Top(level), reach, ring, colour).lay(hull, &mut Budget(u32::MAX));
    };
    if p.trim.is_some() {
        // `(z, half width)` shares along the hull sections, a rim in from each side.
        let outline = [(0.0, 0.38), (0.56, 0.46), (0.88, 0.37), (0.985, 0.02)];
        for pair in outline.windows(2) {
            let &[(z0, w0), (z1, w1)] = pair else {
                continue;
            };
            let ring = [
                [0.5 - w0, z0],
                [0.5 + w0, z0],
                [0.5 + w1, z1],
                [0.5 - w1, z1],
            ];
            lay(&ring, trim_colour(p, swatch::GREY));
        }
    }
}

/// Three tapered tiers and a flared funnel, in place of the plain superstructure.
fn stepped_house(b: Box3) -> Model {
    let grey = swatch::GREY;
    let slope = [0.14, 0.14, 0.06, 0.22];
    together([
        taper_piece(b, 0.18, 0.82, 0.329, 0.534, 0.22, 0.74, slope, grey),
        taper_piece(
            b,
            0.24,
            0.76,
            0.534,
            0.753,
            0.30,
            0.66,
            slope,
            grey.lighter(0.12),
        ),
        taper_piece(b, 0.32, 0.68, 0.753, 0.918, 0.42, 0.58, slope, grey),
        lofted(
            &[
                cut_ring(b, [0.37, 0.63, 0.32, 0.40], 0.753, [0.05, 0.05]),
                cut_ring(b, [0.37, 0.63, 0.30, 0.40], 1.0, [0.0, 0.0]),
            ],
            swatch::NAVY_GREY,
        ),
    ])
}

/// A blue stripe on the sloped front and sides of `bridge`, whose tier runs from `y0` to `y1`.
fn bridge_band(b: Box3, [y0, y1]: [f32; 2], bridge: &mut Model) {
    // The tier's `+z`, `+x` and `-x` faces: a bottom corner, its neighbour, the top corner above
    // it and the share of the face's width its top is pulled in by at each end.
    let faces = [
        ([0.36f32, 0.67], [0.64, 0.67], [0.388, 0.6484], 0.1),
        ([0.64, 0.67], [0.64, 0.49], [0.612, 0.6484], 0.12),
        ([0.36, 0.49], [0.36, 0.67], [0.388, 0.5116], 0.12),
    ];
    for ([x, z], [nx, nz], [tx, tz], pull) in faces {
        // Up the slope of the face, square to its bottom edge.
        let top = if x.total_cmp(&nx).is_ne() {
            [x, y1, tz]
        } else {
            [tx, y1, z]
        };
        let frame = face_frame(b, [x, y0, z], [nx, y0, nz], top);
        let edge = |t: f32| pull * t;
        let ring = [
            [edge(0.2), 0.2],
            [1.0 - edge(0.2), 0.2],
            [1.0 - edge(0.8), 0.8],
            [edge(0.8), 0.8],
        ];
        bridge.try_decal(&mut Budget(u32::MAX), &frame, 0.002, &ring, swatch::BLUE);
    }
}

/// A lattice mast over the plan `[x0, x1, z0, z1]` from `y0` to `y1`, a radar plate on a stem.
fn lattice_mast(b: Box3, [x0, x1, z0, z1]: [f32; 4], y0: f32, y1: f32) -> Model {
    let steel = swatch::NAVY_GREY.lighter(0.1);
    let tower = share_box(b, x0, x1, y0, y1, z0, z1).map_or_else(Model::new, |s| {
        truss::lattice_tower(s, 0.4, 3, Pattern::Cross, 0.014 * b.width(), steel)
    });
    let z = f32::midpoint(z0, z1);
    let top = y1 + 0.12 * (y1 - y0);
    let plate = [x0 - 0.02, x1 + 0.02, z - 0.012, z + 0.012];
    together([
        tower,
        rods_piece(
            &[(at(b, 0.5, y1 - 0.021, z), at(b, 0.5, top, z))],
            0.012 * b.width(),
            steel,
        ),
        lofted(
            &[
                cut_ring(b, plate, top - 0.0155, [0.0, 0.0]),
                cut_ring(b, plate, top + 0.0155, [0.0, 0.0]),
            ],
            swatch::GREY.lighter(0.15),
        ),
    ])
}

/// The masts a warship row names, or its one plain pole.
fn masts(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let pole = |y0: f32, y1: f32, z: f32, radius: f32| {
        rods_piece(
            &[(at(b, 0.5, y0, z), at(b, 0.5, y1, z))],
            radius * b.width(),
            swatch::GREY.darker(0.12),
        )
    };
    if has(p, Feature::TallMast) {
        let tower = taper_piece(
            b,
            0.38,
            0.62,
            0.443,
            0.732,
            0.51,
            0.61,
            [0.25; 4],
            swatch::GREY,
        );
        built.try_add(budget, together([tower, pole(0.711, 1.0, 0.56, 0.024)]));
    } else if has(p, Feature::LatticeMast) {
        built.try_add(
            budget,
            lattice_mast(b, [0.28, 0.72, 0.52, 0.62], 0.464, 0.928),
        );
        if has(p, Feature::SecondMast) {
            built.try_add(
                budget,
                lattice_mast(b, [0.35, 0.65, 0.32, 0.40], 0.1835, 0.6367),
            );
        }
    } else if has(p, Feature::TowerMast) {
        let dark = swatch::BLACK.lighter(0.1);
        let tower = taper_piece(
            b,
            0.30,
            0.70,
            0.443,
            0.835,
            0.50,
            0.62,
            [0.32, 0.32, 0.25, 0.25],
            dark,
        );
        let arms = [(0.794, 0.30), (0.897, 0.20), (0.969, 0.12)].map(|(y, half)| {
            rods_piece(
                &[(at(b, 0.5 - half, y, 0.56), at(b, 0.5 + half, y, 0.56))],
                0.016 * b.width(),
                dark,
            )
        });
        built.try_add(
            budget,
            together([tower, pole(0.814, 1.0, 0.56, 0.02), together(arms)]),
        );
    } else {
        built.try_add(budget, pole(0.616, 1.0, 0.58, 0.009));
    }
}

/// The patrol boat's height shares. One with guns ends at its cabin, one with buoys at its
/// raised barrels.
struct PatrolHeights {
    /// Bottom edge, belt and top edge of each hull section, stern first.
    hull: [[f32; 3]; 4],
    /// The main deck.
    deck: f32,
    /// The cabin's foot, in the hull, and its roof.
    cabin: [f32; 2],
    /// The cabin window's foot and head, as shares of the cabin's height.
    window: [f32; 2],
}

/// [`PatrolHeights`] with `guns`, and of a boat with neither fitting.
const ARMED: PatrolHeights = PatrolHeights {
    hull: [
        [0.0, 0.3, 0.5],
        [0.0, 0.3, 0.5],
        [0.05, 0.35, 0.55],
        [0.3, 0.45, 0.6],
    ],
    deck: 0.55,
    cabin: [0.5, 1.0],
    window: [0.46, 0.75],
};

/// [`PatrolHeights`] with `buoys`.
const BUOYED: PatrolHeights = PatrolHeights {
    hull: [
        [0.0, 0.256, 0.426],
        [0.0, 0.256, 0.426],
        [0.043, 0.299, 0.469],
        [0.256, 0.384, 0.512],
    ],
    deck: 0.46,
    cabin: [0.426, 0.853],
    window: [0.46, 0.75],
};

/// A patrol boat with a low bridge and a gun at each end.
pub(super) fn patrol_boat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let heights = if has(p, Feature::Buoys) {
        BUOYED
    } else {
        ARMED
    };
    let [s0, s1, s2, s3] = heights.hull;
    let section = |at: f32, [y0, belt, y1]: [f32; 3], [bottom, shoulder, top]: [f32; 3]| {
        sec(at, y0, belt, y1, bottom, shoulder, top)
    };
    let hull = [
        section(0.0, s0, [0.48, 0.92, 0.96]),
        section(0.62, s1, [0.48, 1.0, 1.0]),
        section(0.90, s2, [0.20, 0.70, 0.74]),
        section(1.0, s3, [0.0, 0.0, 0.0]),
    ];
    let mut marked = body::body(b, &decked(&hull, heights.deck), paint);
    mark(
        b,
        On::Top(heights.deck),
        0.004,
        &rect([0.10, 0.90], [0.05, 0.92]),
        trim_colour(p, swatch::GREEN),
    )
    .lay(&mut marked, &mut Budget(u32::MAX));
    built.try_add(budget, marked);
    let [floor, roof] = heights.cabin;
    let [sill, head] = heights.window;
    built.try_add(
        budget,
        painted_box(
            b,
            [0.30, 0.70, floor, roof, 0.43, 0.68],
            swatch::NAVY_GREY.lighter(0.06),
            &[Patch::new([0.08, sill, 0.92, head], swatch::BLACK)],
        ),
    );
    if has(p, Feature::Guns) {
        let mounts = [[0.77, 0.90], [0.10, 0.23]].map(|[z0, z1]| {
            taper_piece(
                b,
                0.37,
                0.63,
                0.5,
                0.875,
                z0,
                z1,
                [0.2, 0.2, 0.2, 0.2],
                swatch::RED.darker(0.3),
            )
        });
        let barrels = [
            (at(b, 0.5, 0.8, 0.88), at(b, 0.5, 0.8, 0.99)),
            (at(b, 0.5, 0.8, 0.12), at(b, 0.5, 0.8, 0.01)),
        ];
        let mut guns = together(mounts);
        guns.push(rods_piece(&barrels, 0.018 * b.width(), swatch::BLACK));
        built.try_add(budget, guns);
    }
    if has(p, Feature::Buoys) {
        let radius = 0.12 * b.width();
        let floats = [0.12, 0.88].map(|x| knob(b, [x, 0.469, 0.42], radius, swatch::RED));
        let barrels = [(0.32, 0.16), (0.68, 0.84)].map(|(from, to)| {
            rods_piece(
                &[(at(b, from, 0.704, 0.62), at(b, to, 0.981, 0.70))],
                0.022 * b.width(),
                swatch::BLACK,
            )
        });
        built.try_add(budget, together(floats));
        built.try_add(budget, together(barrels));
    }
}

/// A surfaced submarine casing and sail; its whole model stays above the waterline.
pub(super) fn submarine(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let casing = [
        sec(0.0, 0.037, 0.111, 0.426, 0.28, 0.74, 0.78),
        sec(0.18, 0.0, 0.074, 0.37, 0.78, 1.0, 1.0),
        sec(0.82, 0.0, 0.074, 0.37, 0.78, 1.0, 1.0),
        sec(1.0, 0.111, 0.185, 0.444, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &casing, paint));
    built.try_add(
        budget,
        taper_piece(
            b,
            0.33,
            0.67,
            0.37,
            1.0,
            0.44,
            0.60,
            [0.14, 0.14, 0.12, 0.12],
            paint,
        ),
    );
    let planes = [(at(b, 0.14, 0.741, 0.53), at(b, 0.86, 0.741, 0.53))];
    built.try_add(
        budget,
        rods_piece(&planes, 0.012 * b.width(), paint.darker(0.15)),
    );
    let rudder = [
        (at(b, 0.5, 0.333, 0.02), at(b, 0.5, 0.778, 0.02)),
        (at(b, 0.34, 0.593, 0.02), at(b, 0.66, 0.593, 0.02)),
    ];
    built.try_add(
        budget,
        rods_piece(&rudder, 0.012 * b.width(), paint.darker(0.15)),
    );
}

/// A carrier with a broad flight deck, offset island and deck markings.
pub(super) fn carrier(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    if has(p, Feature::AngledDeck) {
        return angled_carrier(p, b, budget, built);
    }
    let paint = p.paint.colour();
    let starboard_island = has(p, Feature::StarboardIsland);
    // The deck's top, where the films park aircraft.
    let top = if has(p, Feature::HighDeck) {
        0.516
    } else {
        0.469
    };
    let under = top - 0.042;
    let hull = [
        sec(0.0, 0.0, 0.104, under, 0.34, 0.86, 0.90),
        sec(0.12, 0.0, 0.083, under, 0.78, 1.0, 1.0),
        sec(0.82, 0.0, 0.083, under, 0.78, 1.0, 1.0),
        sec(1.0, 0.042, 0.125, under + 0.021, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    // No underside: a camera in the hull below looks up through the deck.
    let mut deck = painted_box(
        b,
        [0.02, 0.98, under, top, 0.04, 0.96],
        paint.darker(0.06),
        &[],
    );
    for [x0, x1, z0, z1] in [
        [0.16, 0.18, 0.20, 0.80],
        [0.82, 0.84, 0.20, 0.42],
        [0.82, 0.84, 0.58, 0.80],
    ] {
        let line = rect([x0, x1], [z0, z1]);
        mark(b, On::Top(top), 0.002, &line, swatch::WHITE).lay(&mut deck, &mut Budget(u32::MAX));
    }
    built.try_add(budget, deck);
    let island_colour = swatch::WHITE.darker(0.1);
    let island_band = p.trim.map_or(swatch::BLACK, Paint::colour);
    let island_patches = [Patch::new([0.0, 0.32, 1.0, 0.43], island_band)];
    let (island_x0, island_x1) = if starboard_island {
        (0.10, 0.40)
    } else {
        (0.60, 0.90)
    };
    let island_x = f32::midpoint(island_x0, island_x1);
    built.try_add(
        budget,
        painted_box(
            b,
            [island_x0, island_x1, top, 0.813, 0.48, 0.69],
            island_colour,
            &island_patches,
        ),
    );
    built.try_add(
        budget,
        painted_box(
            b,
            [island_x0 + 0.04, island_x1 - 0.04, 0.813, 0.885, 0.52, 0.66],
            island_colour,
            &[Patch::new([0.0, 0.26, 1.0, 0.40], island_band)],
        ),
    );
    let mast = [(at(b, island_x, 0.885, 0.56), at(b, island_x, 1.0, 0.56))];
    built.try_add(budget, rods_piece(&mast, 0.008 * b.width(), swatch::BLACK));
}

/// A plan polygon of share points `(x, z)`, extruded between the share heights `y0` and `y1`.
fn slab(b: Box3, plan: &[[f32; 2]], y0: f32, y1: f32, colour: Colour) -> Model {
    Solid::plate(b, Axis::Y, plan, [y0, y1]).map_or_else(Model::new, |s| single(s, colour))
}

/// A carrier with a diagonal landing strip, its island on an outrigger to starboard (`-x`).
fn angled_carrier(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let island = trim_colour(p, swatch::NAVY_GREY);
    // The hull is centred on the ship; the island's outrigger takes the last of `-x`.
    let cx = 0.572;
    let Some(ship) = share_box(b, cx - 0.428, 1.0, 0.0, 1.0, 0.0, 1.0) else {
        return;
    };
    let hull = |y0: f32, belt: f32, y1: f32, keel: f32| {
        [
            sec(0.0, y0, belt, y1, 0.50, 0.62, 0.66),
            sec(0.08, y0, belt, y1, 0.58, 0.70, 0.76),
            sec(0.72, y0, belt, y1, 0.56, 0.68, 0.76),
            sec(0.90, y0, belt, y1, 0.22, 0.34, 0.46),
            sec(1.0, keel, y1 - 0.01, y1, 0.0, 0.02, 0.10),
        ]
    };
    // The waterline boot's top is as wide as the hull's keel, so no ledge shows.
    let boot = [
        sec(0.0, 0.0, 0.06, 0.13, 0.40, 0.50, 0.50),
        sec(0.08, 0.0, 0.06, 0.13, 0.46, 0.58, 0.58),
        sec(0.72, 0.0, 0.06, 0.13, 0.45, 0.56, 0.56),
        sec(0.90, 0.0, 0.06, 0.13, 0.18, 0.22, 0.22),
        sec(1.0, 0.12, 0.125, 0.13, 0.0, 0.02, 0.02),
    ];
    built.try_add(budget, body::body(ship, &boot, swatch::ROOF_BROWN));
    built.try_add(
        budget,
        body::body(ship, &hull(0.13, 0.26, 0.41, 0.14), paint),
    );
    // The deck outline: narrow bow, port sponson for the strip, starboard bulge.
    let deck = [
        [cx - 0.10, 1.0],
        [cx - 0.21, 0.90],
        [cx - 0.30, 0.76],
        [0.19, 0.70],
        [0.17, 0.26],
        [0.28, 0.0],
        [0.90, 0.0],
        [0.91, 0.20],
        [1.0, 0.34],
        [1.0, 0.68],
        [cx + 0.30, 0.78],
        [cx + 0.21, 0.90],
        [cx + 0.10, 1.0],
    ];
    // Clear of the hull's top at 0.41, so their end faces do not overlap.
    let mut marked = slab(b, &deck, 0.4101, 0.45, swatch::NAVY_GREY.darker(0.35));
    let mut lay = |ring: &[[f32; 2]], colour: Colour| {
        mark(b, On::Top(0.45), 0.002, ring, colour).lay(&mut marked, &mut Budget(u32::MAX));
    };
    // The angled landing strip, from the stern across to the port bow.
    let line = |t: f32, off: f32| [0.52 + 0.38 * t + off, 0.02 + 0.64 * t];
    let stripe = |t0: f32, t1: f32, off: f32, w: f32| {
        let (a, c) = (line(t0, off), line(t1, off));
        [
            [a[0] - w, a[1]],
            [a[0] + w, a[1]],
            [c[0] + w, c[1]],
            [c[0] - w, c[1]],
        ]
    };
    for off in [-0.115, 0.095] {
        lay(&stripe(0.0, 1.0, off, 0.007), swatch::WHITE);
    }
    for k in 0u8..8 {
        let t = 0.03 + 0.12 * f32::from(k);
        lay(&stripe(t, t + 0.075, -0.01, 0.010), swatch::YELLOW);
    }
    // Two bow catapults.
    for x in [cx - 0.055, cx + 0.055] {
        lay(&rect([x - 0.007, x + 0.007], [0.74, 0.97]), swatch::RED);
    }
    built.try_add(budget, marked);
    // The island: stepped, sloped blocks on an outrigger, a glazed band, a radar and a mast.
    let light = island.lighter(0.25);
    let blocks = [
        (
            [0.16, 0.36, 0.45, 0.62, 0.34, 0.50],
            [0.08, 0.08, 0.06, 0.10],
            island,
        ),
        ([0.10, 0.38, 0.62, 0.68, 0.36, 0.48], [0.05; 4], light),
        (
            [0.12, 0.36, 0.68, 0.72, 0.365, 0.475],
            [0.0; 4],
            swatch::BLACK,
        ),
        (
            [0.10, 0.38, 0.72, 0.78, 0.36, 0.48],
            [0.15, 0.15, 0.10, 0.10],
            light,
        ),
        ([0.0, 0.14, 0.63, 0.67, 0.40, 0.44], [0.0; 4], island),
    ];
    for ([x0, x1, y0, y1, z0, z1], insets, colour) in blocks {
        built.try_add(
            budget,
            taper_piece(b, x0, x1, y0, y1, z0, z1, insets, colour),
        );
    }
    let mut mast = rods_piece(
        &[(at(b, 0.24, 0.76, 0.42), at(b, 0.24, 1.0, 0.42))],
        0.5,
        swatch::NAVY_GREY,
    );
    mast.push(rods_piece(
        &[(at(b, 0.17, 0.92, 0.42), at(b, 0.31, 0.92, 0.42))],
        0.3,
        swatch::NAVY_GREY,
    ));
    built.try_add(budget, mast);
    let radius = 2.6;
    let dish = tube(
        &[
            ([0.0, 0.0, 0.0], 0.35 * radius),
            ([0.0, 0.22 * radius, 0.0], 0.8 * radius),
            ([0.0, 0.34 * radius, 0.0], radius),
        ],
        8,
        0.0,
    )
    .rotate_deg(Axis::X, 75.0)
    .translate(at(b, 0.24, 0.80, 0.45));
    built.try_add(budget, single(dish, swatch::WHITE.darker(0.1)));
    // Three parked aircraft, wedges with swept wings.
    built.try_add(
        budget,
        together([(0.26, 0.60), (0.26, 0.66), (0.26, 0.26)].map(|(x, z)| {
            let jet = [
                [x, z + 0.028],
                [x - 0.045, z - 0.012],
                [x - 0.012, z - 0.010],
                [x - 0.024, z - 0.026],
                [x + 0.024, z - 0.026],
                [x + 0.012, z - 0.010],
                [x + 0.045, z - 0.012],
            ];
            slab(b, &jet, 0.4501, 0.485, swatch::GREY.lighter(0.2))
        })),
    );
}

/// A submarine's outline painted on the water: casing, deck strip, tower and dive planes.
pub(super) fn flat_sub(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let tower = trim_colour(p, swatch::GREY);
    let plan = |x: f32, z: f32| {
        let [x, _, z] = at(b, x, 0.0, z);
        [x, z]
    };
    let mut canvas = Canvas::blank(b);
    canvas.paint_convex(
        &[
            plan(0.5, 1.0),
            plan(0.86, 0.90),
            plan(1.0, 0.72),
            plan(1.0, 0.18),
            plan(0.72, 0.06),
            plan(0.5, 0.0),
            plan(0.28, 0.06),
            plan(0.0, 0.18),
            plan(0.0, 0.72),
            plan(0.14, 0.90),
        ],
        paint,
    );
    canvas.paint_convex(
        &[
            plan(0.5, 0.92),
            plan(0.72, 0.80),
            plan(0.72, 0.20),
            plan(0.5, 0.08),
            plan(0.28, 0.20),
            plan(0.28, 0.80),
        ],
        paint.lighter(0.15),
    );
    canvas.paint_convex(
        &[
            plan(0.5, 0.63),
            plan(0.66, 0.57),
            plan(0.66, 0.45),
            plan(0.5, 0.41),
            plan(0.34, 0.45),
            plan(0.34, 0.57),
        ],
        tower,
    );
    let mut winged = canvas.clone();
    // At the stern, so they cannot read as a cross with the tower.
    for [x0, x1] in [[0.20, 0.40], [0.60, 0.80]] {
        winged.paint_rect(plan(x0, 0.10), plan(x1, 0.14), paint.lighter(0.15));
    }
    // The planes are the first thing a small budget drops.
    if !built.try_add(budget, winged.into_model()) {
        built.try_add(budget, canvas.into_model());
    }
}
