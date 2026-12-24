//! Military vessels and carriers.

use super::common::{
    at, box_piece, cut_ring, has, knob, lofted, marked_pad, painted_box, rods_piece, sec,
    share_box, sheet, single, taper_piece, together, trim_colour,
};
use super::{Feature, Params};
use crate::parts::bands::Patch;
use crate::parts::body;
use crate::parts::paint::Paint;
use crate::parts::railing::{self, Railing};
use crate::parts::tiers;
use crate::parts::truss::{self, Pattern};
use crate::prelude::*;
use crate::solid::{facing, tube};

/// A grey-green gunboat with a low bridge, funnel, mast, two turrets and rails.
pub(super) fn gunboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.0, 0.10, 0.16, 0.55, 0.96, 0.96),
        sec(0.70, 0.0, 0.10, 0.16, 0.55, 1.0, 1.0),
        sec(0.92, 0.02, 0.12, 0.18, 0.18, 0.64, 0.70),
        sec(1.0, 0.17, 0.17, 0.17, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        box_piece(
            b,
            0.06,
            0.94,
            0.16,
            0.17,
            0.03,
            0.78,
            trim_colour(p, paint).darker(0.2),
        ),
    );
    let bridge_colour = swatch::NAVY_GREY;
    let bridge = share_box(b, 0.32, 0.68, 0.17, 0.38, 0.46, 0.62).map_or_else(Model::new, |s| {
        tiers::tiers(s, Side::N, 3, None, bridge_colour)
    });
    built.try_add(budget, bridge);
    built.try_add(
        budget,
        taper_piece(
            b,
            0.38,
            0.62,
            0.17,
            0.46,
            0.30,
            0.40,
            [0.15, 0.15, 0.2, 0.0],
            paint.darker(0.2),
        ),
    );
    // Down into the bridge's middle tier (its top is at 0.31), so the mast stands on it.
    let mast = [(at(b, 0.5, 0.28, 0.54), at(b, 0.5, 0.72, 0.54))];
    built.try_add(
        budget,
        rods_piece(&mast, 0.009 * b.width(), swatch::NAVY_GREY.darker(0.12)),
    );
    let gun_radius = 0.02 * b.width();
    let mut turrets = taper_piece(
        b,
        0.32,
        0.68,
        0.17,
        0.28,
        0.72,
        0.86,
        [0.2, 0.2, 0.2, 0.2],
        paint.lighter(0.1),
    );
    turrets.push(rods_piece(
        &[(at(b, 0.5, 0.24, 0.86), at(b, 0.5, 0.24, 1.0))],
        gun_radius,
        paint.lighter(0.1),
    ));
    turrets.push(taper_piece(
        b,
        0.32,
        0.68,
        0.17,
        0.28,
        0.08,
        0.20,
        [0.2, 0.2, 0.2, 0.2],
        paint.lighter(0.1),
    ));
    turrets.push(rods_piece(
        &[(at(b, 0.5, 0.24, 0.20), at(b, 0.5, 0.24, 0.30))],
        gun_radius,
        paint.lighter(0.1),
    ));
    built.try_add(budget, turrets);
    if has(p, Feature::Rails) {
        let left = [at(b, 0.06, 0.17, 0.05), at(b, 0.06, 0.17, 0.85)];
        let right = [at(b, 0.94, 0.17, 0.05), at(b, 0.94, 0.17, 0.85)];
        let spec = Railing::new(0.12 * b.height());
        let mut rails = railing::railing(Path::new(&left), spec, swatch::GREY);
        rails.push(railing::railing(Path::new(&right), spec, swatch::GREY));
        built.try_add(budget, rails);
    }
    let mut lamp = Model::new();
    lamp.lamp(at(b, 0.5, 0.74, 0.54), 218);
    built.try_add(budget, lamp);
}

/// A frigate with a stepped bridge, mast, fore gun and aft helideck marking.
pub(super) fn warship(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.08, 0.16, 0.28, 0.18, 0.66, 0.82),
        sec(0.56, 0.03, 0.13, 0.27, 0.16, 0.78, 1.0),
        sec(0.88, 0.04, 0.15, 0.29, 0.12, 0.68, 0.82),
        sec(1.0, 0.12, 0.20, 0.30, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        box_piece(
            b,
            0.10,
            0.90,
            0.18,
            0.20,
            0.06,
            0.92,
            trim_colour(p, swatch::GREY),
        ),
    );
    // The hull's own top hides the plate above, so a named deck colour lies on that top.
    if p.trim.is_some() {
        built.try_add(budget, deck_top(b, trim_colour(p, swatch::GREY)));
    }
    if has(p, Feature::Stepped) {
        built.try_add(budget, stepped_house(b));
    } else {
        built.try_add(
            budget,
            taper_piece(
                b,
                0.27,
                0.73,
                0.27,
                0.42,
                0.45,
                0.72,
                [0.22, 0.22, 0.18, 0.18],
                swatch::GREY,
            ),
        );
        built.try_add(
            budget,
            taper_piece(
                b,
                0.36,
                0.64,
                0.42,
                0.48,
                0.49,
                0.67,
                [0.1, 0.1, 0.12, 0.12],
                swatch::GREY,
            ),
        );
    }
    masts(p, b, budget, built);
    let masted = [Feature::TallMast, Feature::LatticeMast, Feature::TowerMast];
    if masted.iter().any(|&f| has(p, f)) {
        let slope = [0.14, 0.14, 0.10, 0.10];
        built.try_add(
            budget,
            taper_piece(b, 0.28, 0.72, 0.27, 0.38, 0.27, 0.43, slope, swatch::GREY),
        );
    }
    let gun = taper_piece(
        b,
        0.35,
        0.65,
        0.20,
        0.28,
        0.78,
        0.88,
        [0.2, 0.2, 0.2, 0.2],
        paint,
    );
    let gun_barrel = rods_piece(
        &[(at(b, 0.5, 0.25, 0.86), at(b, 0.5, 0.25, 1.0))],
        0.016 * b.width(),
        paint,
    );
    let mut guns = gun;
    guns.push(gun_barrel);
    built.try_add(budget, guns);
    if has(p, Feature::Helideck) {
        built.try_add(
            budget,
            marked_pad(b, swatch::BLACK, swatch::RED.lighter(0.5)),
        );
    }
    if has(p, Feature::Foredeck) {
        // Above the gunwale, so the bow's own facets never hide it.
        let deck = [
            [0.14, 0.314, 0.66],
            [0.86, 0.314, 0.66],
            [0.78, 0.314, 0.84],
            [0.5, 0.314, 0.93],
            [0.22, 0.314, 0.84],
        ];
        built.try_add(budget, sheet(b, &deck, swatch::NAVY_GREY.darker(0.2)));
    }
    if has(p, Feature::BridgeBand) {
        built.try_add(budget, bridge_band(b));
    }
}

/// The hull's top, a rim in from each side.
fn deck_top(b: Box3, colour: Colour) -> Model {
    // `(z, half width, height)` shares along the warship's hull sections.
    let outline = [
        (0.0, 0.38, 0.284),
        (0.56, 0.46, 0.274),
        (0.88, 0.37, 0.294),
        (0.985, 0.02, 0.302),
    ];
    together(outline.windows(2).filter_map(|pair| {
        let &[(z0, w0, y0), (z1, w1, y1)] = pair else {
            return None;
        };
        let corners = [
            [0.5 - w0, y0, z0],
            [0.5 + w0, y0, z0],
            [0.5 + w1, y1, z1],
            [0.5 - w1, y1, z1],
        ];
        Some(sheet(b, &corners, colour))
    }))
}

/// Three tapered tiers and a flared funnel, in place of the plain superstructure.
fn stepped_house(b: Box3) -> Model {
    let grey = swatch::GREY;
    let slope = [0.14, 0.14, 0.06, 0.22];
    together([
        taper_piece(b, 0.18, 0.82, 0.27, 0.42, 0.22, 0.74, slope, grey),
        taper_piece(
            b,
            0.24,
            0.76,
            0.42,
            0.58,
            0.30,
            0.66,
            slope,
            grey.lighter(0.12),
        ),
        taper_piece(b, 0.32, 0.68, 0.58, 0.70, 0.42, 0.58, slope, grey),
        lofted(
            &[
                cut_ring(b, [0.37, 0.63, 0.32, 0.40], 0.58, [0.05, 0.05]),
                cut_ring(b, [0.37, 0.63, 0.30, 0.40], 0.76, [0.0, 0.0]),
            ],
            swatch::NAVY_GREY,
        ),
    ])
}

/// A blue stripe on the sloped front and sides of the upper bridge tier.
fn bridge_band(b: Box3) -> Model {
    // The upper tier's left, right, back, front and height at height share `t`, a hair proud.
    let at_height = |t: f32| {
        let pull = 0.1 * 0.28 * t - 0.004;
        let back = 0.49 + 0.12 * 0.18 * t;
        let front = 0.67 - 0.12 * 0.18 * t + 0.003;
        [0.36 + pull, 0.64 - pull, back, front, 0.42 + 0.06 * t]
    };
    let [ax0, ax1, az0, az1, ay] = at_height(0.2);
    let [bx0, bx1, bz0, bz1, by] = at_height(0.8);
    let blue = swatch::BLUE;
    together([
        sheet(
            b,
            &[
                [ax0, ay, az1],
                [ax1, ay, az1],
                [bx1, by, bz1],
                [bx0, by, bz1],
            ],
            blue,
        ),
        sheet(
            b,
            &[
                [ax0, ay, az0],
                [ax0, ay, az1],
                [bx0, by, bz1],
                [bx0, by, bz0],
            ],
            blue,
        ),
        sheet(
            b,
            &[
                [ax1, ay, az0],
                [ax1, ay, az1],
                [bx1, by, bz1],
                [bx1, by, bz0],
            ],
            blue,
        ),
    ])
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
            &[(at(b, 0.5, y1 - 0.02, z), at(b, 0.5, top, z))],
            0.012 * b.width(),
            steel,
        ),
        lofted(
            &[
                cut_ring(b, plate, top - 0.015, [0.0, 0.0]),
                cut_ring(b, plate, top + 0.015, [0.0, 0.0]),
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
            0.46,
            0.74,
            0.51,
            0.61,
            [0.25; 4],
            swatch::GREY,
        );
        built.try_add(budget, together([tower, pole(0.72, 1.0, 0.56, 0.024)]));
    } else if has(p, Feature::LatticeMast) {
        built.try_add(
            budget,
            lattice_mast(b, [0.28, 0.72, 0.52, 0.62], 0.46, 0.89),
        );
        if has(p, Feature::SecondMast) {
            built.try_add(
                budget,
                lattice_mast(b, [0.35, 0.65, 0.32, 0.40], 0.20, 0.62),
            );
        }
    } else if has(p, Feature::TowerMast) {
        let dark = swatch::BLACK.lighter(0.1);
        let tower = taper_piece(
            b,
            0.30,
            0.70,
            0.46,
            0.84,
            0.50,
            0.62,
            [0.32, 0.32, 0.25, 0.25],
            dark,
        );
        let arms = [(0.80, 0.30), (0.90, 0.20), (0.97, 0.12)].map(|(y, half)| {
            rods_piece(
                &[(at(b, 0.5 - half, y, 0.56), at(b, 0.5 + half, y, 0.56))],
                0.016 * b.width(),
                dark,
            )
        });
        built.try_add(
            budget,
            together([tower, pole(0.82, 1.0, 0.56, 0.02), together(arms)]),
        );
    } else {
        built.try_add(budget, pole(0.48, 0.74, 0.58, 0.009));
    }
}

/// A patrol boat with a low bridge and a gun at each end.
pub(super) fn patrol_boat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.0, 0.12, 0.20, 0.48, 0.92, 0.96),
        sec(0.62, 0.0, 0.12, 0.20, 0.48, 1.0, 1.0),
        sec(0.90, 0.02, 0.14, 0.22, 0.20, 0.70, 0.74),
        sec(1.0, 0.12, 0.18, 0.24, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        box_piece(
            b,
            0.10,
            0.90,
            0.20,
            0.22,
            0.05,
            0.92,
            trim_colour(p, swatch::GREEN),
        ),
    );
    built.try_add(
        budget,
        painted_box(
            b,
            [0.30, 0.70, 0.22, 0.40, 0.43, 0.68],
            swatch::NAVY_GREY.lighter(0.06),
            &[Patch::new([0.08, 0.40, 0.92, 0.72], swatch::BLACK)],
        ),
    );
    if has(p, Feature::Guns) {
        let mounts = [
            taper_piece(
                b,
                0.37,
                0.63,
                0.22,
                0.35,
                0.77,
                0.90,
                [0.2, 0.2, 0.2, 0.2],
                swatch::RED.darker(0.3),
            ),
            taper_piece(
                b,
                0.37,
                0.63,
                0.22,
                0.35,
                0.10,
                0.23,
                [0.2, 0.2, 0.2, 0.2],
                swatch::RED.darker(0.3),
            ),
        ]
        .into_iter()
        .fold(Model::new(), |mut model, mount| {
            model.push(mount);
            model
        });
        let barrels = [
            (at(b, 0.5, 0.32, 0.88), at(b, 0.5, 0.32, 0.99)),
            (at(b, 0.5, 0.32, 0.12), at(b, 0.5, 0.32, 0.01)),
        ];
        let mut guns = mounts;
        guns.push(rods_piece(&barrels, 0.018 * b.width(), swatch::BLACK));
        built.try_add(budget, guns);
    }
    if has(p, Feature::Buoys) {
        let radius = 0.12 * b.width();
        let floats = [0.12, 0.88].map(|x| knob(b, [x, 0.22, 0.42], radius, swatch::RED));
        let barrels = [(0.32, 0.16), (0.68, 0.84)].map(|(from, to)| {
            rods_piece(
                &[(at(b, from, 0.33, 0.62), at(b, to, 0.46, 0.70))],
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
        sec(0.0, 0.04, 0.08, 0.25, 0.28, 0.74, 0.78),
        sec(0.18, 0.02, 0.06, 0.22, 0.78, 1.0, 1.0),
        sec(0.82, 0.02, 0.06, 0.22, 0.78, 1.0, 1.0),
        sec(1.0, 0.08, 0.12, 0.26, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &casing, paint));
    built.try_add(
        budget,
        taper_piece(
            b,
            0.33,
            0.67,
            0.22,
            0.56,
            0.44,
            0.60,
            [0.14, 0.14, 0.12, 0.12],
            paint,
        ),
    );
    let planes = [(at(b, 0.14, 0.42, 0.53), at(b, 0.86, 0.42, 0.53))];
    built.try_add(
        budget,
        rods_piece(&planes, 0.012 * b.width(), paint.darker(0.15)),
    );
    let rudder = [
        (at(b, 0.5, 0.20, 0.02), at(b, 0.5, 0.44, 0.02)),
        (at(b, 0.34, 0.34, 0.02), at(b, 0.66, 0.34, 0.02)),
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
        0.495
    } else {
        0.45
    };
    let under = top - 0.04;
    let hull = [
        sec(0.0, 0.0, 0.10, under, 0.34, 0.86, 0.90),
        sec(0.12, 0.0, 0.08, under, 0.78, 1.0, 1.0),
        sec(0.82, 0.0, 0.08, under, 0.78, 1.0, 1.0),
        sec(1.0, 0.04, 0.12, under + 0.02, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    // No underside: a camera in the hull below looks up through the deck.
    let deck = [0.02, 0.98, under, top, 0.04, 0.96];
    built.try_add(budget, painted_box(b, deck, paint.darker(0.06), &[]));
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
            [island_x0, island_x1, top, 0.78, 0.48, 0.69],
            island_colour,
            &island_patches,
        ),
    );
    built.try_add(
        budget,
        painted_box(
            b,
            [island_x0 + 0.04, island_x1 - 0.04, 0.78, 0.85, 0.52, 0.66],
            island_colour,
            &[Patch::new([0.0, 0.26, 1.0, 0.40], island_band)],
        ),
    );
    let mast = [(at(b, island_x, 0.85, 0.56), at(b, island_x, 0.96, 0.56))];
    built.try_add(budget, rods_piece(&mast, 0.008 * b.width(), swatch::BLACK));
    // Flat faces just above the deck, so they too have no underside.
    let mut marks = Model::new();
    for [x0, x1, z0, z1] in [
        [0.16, 0.18, 0.20, 0.80],
        [0.82, 0.84, 0.20, 0.42],
        [0.82, 0.84, 0.58, 0.80],
    ] {
        let face = [
            at(b, x0, top + 0.005, z0),
            at(b, x1, top + 0.005, z0),
            at(b, x1, top + 0.005, z1),
            at(b, x0, top + 0.005, z1),
        ];
        marks.push(single(facing(&face, [0.0, 1.0, 0.0]), swatch::WHITE));
    }
    built.try_add(budget, marks);
}

/// A plan polygon of share points `(x, z)`, extruded between the share heights `y0` and `y1`.
fn slab(b: Box3, plan: &[[f32; 2]], y0: f32, y1: f32, colour: Colour) -> Model {
    let points: Vec<[f32; 2]> = plan
        .iter()
        .map(|&[x, z]| {
            let [x, _, z] = at(b, x, 0.0, z);
            [x, z]
        })
        .collect();
    let [_, lo, _] = at(b, 0.0, y0, 0.0);
    let [_, hi, _] = at(b, 0.0, y1, 0.0);
    Profile::poly(&points)
        .ok()
        .and_then(|p| Solid::extrude(&p, Axis::Y, lo..hi, Caps::Both).ok())
        .map_or_else(Model::new, |s| single(s, colour))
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
    built.try_add(
        budget,
        slab(b, &deck, 0.40, 0.45, swatch::NAVY_GREY.darker(0.35)),
    );
    // The angled landing strip, from the stern across to the port bow.
    let line = |t: f32, off: f32| [0.52 + 0.38 * t + off, 0.02 + 0.64 * t];
    let stripe = |t0: f32, t1: f32, off: f32, w: f32, colour: Colour| {
        let (a, c) = (line(t0, off), line(t1, off));
        let plan = [
            [a[0] - w, a[1]],
            [a[0] + w, a[1]],
            [c[0] + w, c[1]],
            [c[0] - w, c[1]],
        ];
        slab(b, &plan, 0.448, 0.456, colour)
    };
    built.try_add(
        budget,
        together([-0.115, 0.095].map(|off| stripe(0.0, 1.0, off, 0.007, swatch::WHITE))),
    );
    built.try_add(
        budget,
        together((0u8..8).map(|k| {
            let t = 0.03 + 0.12 * f32::from(k);
            stripe(t, t + 0.075, -0.01, 0.010, swatch::YELLOW)
        })),
    );
    // Two bow catapults.
    built.try_add(
        budget,
        together([cx - 0.055, cx + 0.055].map(|x| {
            let plan = [
                [x - 0.007, 0.74],
                [x + 0.007, 0.74],
                [x + 0.007, 0.97],
                [x - 0.007, 0.97],
            ];
            slab(b, &plan, 0.448, 0.456, swatch::RED)
        })),
    );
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
            slab(b, &jet, 0.46, 0.485, swatch::GREY.lighter(0.2))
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
