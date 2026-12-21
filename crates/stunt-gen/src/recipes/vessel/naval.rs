//! Military vessels and carriers.

use super::common::{
    at, box_piece, has, marked_pad, painted_box, rods_piece, sec, share_box, taper_piece,
    trim_colour,
};
use super::{Feature, Params};
use crate::parts::bands::{self, Patch};
use crate::parts::body;
use crate::parts::paint::Paint;
use crate::parts::railing::{self, Railing};
use crate::parts::tiers;
use crate::prelude::*;

/// A grey-green gunboat with bridge, funnel, mast, two turrets, rails and portholes.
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
    let bridge_colour = swatch::WHITE.darker(0.1);
    let bridge = share_box(b, 0.25, 0.75, 0.17, 0.42, 0.42, 0.66).map_or_else(Model::new, |s| {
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
    let mast = [
        (at(b, 0.5, 0.42, 0.56), at(b, 0.5, 1.0, 0.56)),
        (at(b, 0.18, 0.84, 0.56), at(b, 0.82, 0.84, 0.56)),
        (at(b, 0.5, 0.84, 0.44), at(b, 0.5, 0.84, 0.68)),
    ];
    built.try_add(budget, rods_piece(&mast, 0.012 * b.width(), swatch::WHITE));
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
        let mut rails = railing::railing(Path::new(&left), spec, swatch::WHITE);
        rails.push(railing::railing(Path::new(&right), spec, swatch::WHITE));
        built.try_add(budget, rails);
    }
    built.try_add(budget, portholes(b, bridge_colour));
    let mut lamp = Model::new();
    lamp.lamp(at(b, 0.5, 1.0, 0.56), 218);
    built.try_add(budget, lamp);
}

/// Portholes in one row on each long side of the bridge.
#[must_use]
fn portholes(b: Box3, base: Colour) -> Model {
    let y0 = at(b, 0.5, 0.17, 0.5)[1];
    let y1 = at(b, 0.5, 0.42, 0.5)[1];
    let z0 = at(b, 0.5, 0.5, 0.42)[2];
    let z1 = at(b, 0.5, 0.5, 0.66)[2];
    let east = FaceFrame {
        o: [at(b, 0.752, 0.17, 0.66)[0], y0, z1],
        u: [0.0, 0.0, z0 - z1],
        v: [0.0, y1 - y0, 0.0],
    };
    let west = FaceFrame {
        o: [at(b, 0.248, 0.17, 0.42)[0], y0, z0],
        u: [0.0, 0.0, z1 - z0],
        v: [0.0, y1 - y0, 0.0],
    };
    let patches = bands::windows(swatch::BLACK, 1, 5, 0.08);
    let mut model = bands::paint(&east, base, &patches);
    model.push(bands::paint(&west, base, &patches));
    model
}

/// A frigate with low bridge, mast, fore gun and aft helideck marking.
pub(super) fn warship(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.0, 0.10, 0.18, 0.52, 0.96, 0.98),
        sec(0.56, 0.0, 0.10, 0.18, 0.52, 1.0, 1.0),
        sec(0.88, 0.02, 0.12, 0.22, 0.22, 0.74, 0.78),
        sec(1.0, 0.12, 0.20, 0.28, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        box_piece(b, 0.10, 0.90, 0.18, 0.20, 0.06, 0.92, swatch::GREY),
    );
    built.try_add(
        budget,
        taper_piece(
            b,
            0.27,
            0.73,
            0.20,
            0.48,
            0.45,
            0.72,
            [0.12, 0.12, 0.1, 0.1],
            swatch::WHITE.darker(0.08),
        ),
    );
    built.try_add(
        budget,
        taper_piece(
            b,
            0.36,
            0.64,
            0.48,
            0.64,
            0.49,
            0.67,
            [0.1, 0.1, 0.1, 0.1],
            swatch::WHITE,
        ),
    );
    let mast = [
        (at(b, 0.5, 0.61, 0.58), at(b, 0.5, 0.98, 0.58)),
        (at(b, 0.22, 0.85, 0.58), at(b, 0.78, 0.85, 0.58)),
    ];
    built.try_add(budget, rods_piece(&mast, 0.012 * b.width(), swatch::WHITE));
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
            marked_pad(b, swatch::GREY.darker(0.08), Paint::Pink.colour()),
        );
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
            [0.28, 0.72, 0.22, 0.50, 0.43, 0.68],
            swatch::WHITE.darker(0.08),
            &[Patch::new([0.08, 0.42, 0.92, 0.72], swatch::BLACK)],
        ),
    );
    if has(p, Feature::Guns) {
        let mounts = [
            taper_piece(
                b,
                0.37,
                0.63,
                0.22,
                0.30,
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
                0.30,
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
            (at(b, 0.5, 0.27, 0.88), at(b, 0.5, 0.27, 0.98)),
            (at(b, 0.5, 0.27, 0.12), at(b, 0.5, 0.27, 0.02)),
        ];
        let mut guns = mounts;
        guns.push(rods_piece(&barrels, 0.012 * b.width(), swatch::BLACK));
        built.try_add(budget, guns);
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
    let planes = [
        (at(b, 0.12, 0.20, 0.18), at(b, 0.88, 0.20, 0.18)),
        (at(b, 0.12, 0.20, 0.82), at(b, 0.88, 0.20, 0.82)),
    ];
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
    let paint = p.paint.colour();
    let port_island = has(p, Feature::PortIsland);
    let hull = [
        sec(0.0, 0.0, 0.10, 0.40, 0.34, 0.86, 0.90),
        sec(0.12, 0.0, 0.08, 0.40, 0.78, 1.0, 1.0),
        sec(0.82, 0.0, 0.08, 0.40, 0.78, 1.0, 1.0),
        sec(1.0, 0.04, 0.12, 0.42, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        box_piece(b, 0.02, 0.98, 0.40, 0.44, 0.04, 0.96, paint.darker(0.06)),
    );
    let island_colour = swatch::WHITE.darker(0.1);
    let island_band = p.trim.map_or(swatch::BLACK, Paint::colour);
    let island_patches = [Patch::new([0.0, 0.32, 1.0, 0.43], island_band)];
    let (island_x0, island_x1) = if port_island {
        (0.12, 0.32)
    } else {
        (0.68, 0.88)
    };
    let island_x = f32::midpoint(island_x0, island_x1);
    built.try_add(
        budget,
        painted_box(
            b,
            [island_x0, island_x1, 0.44, 0.70, 0.48, 0.69],
            island_colour,
            &island_patches,
        ),
    );
    let mast = [
        (at(b, island_x, 0.70, 0.56), at(b, island_x, 0.94, 0.56)),
        (
            at(b, island_x - 0.08, 0.84, 0.56),
            at(b, island_x + 0.08, 0.84, 0.56),
        ),
    ];
    built.try_add(budget, rods_piece(&mast, 0.008 * b.width(), swatch::BLACK));
    let marks = [
        box_piece(b, 0.16, 0.18, 0.44, 0.45, 0.20, 0.80, swatch::WHITE),
        box_piece(b, 0.82, 0.84, 0.44, 0.45, 0.20, 0.42, swatch::WHITE),
        box_piece(b, 0.82, 0.84, 0.44, 0.45, 0.58, 0.80, swatch::WHITE),
    ]
    .into_iter()
    .fold(Model::new(), |mut model, mark| {
        model.push(mark);
        model
    });
    built.try_add(budget, marks);
}
