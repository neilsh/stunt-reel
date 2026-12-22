//! Military vessels and carriers.

use super::common::{
    at, box_piece, has, marked_pad, painted_box, rods_piece, round_piece, sec, share_box, single,
    taper_piece, trim_colour,
};
use super::{Feature, Params};
use crate::parts::bands::Patch;
use crate::parts::body;
use crate::parts::paint::Paint;
use crate::parts::railing::{self, Railing};
use crate::parts::tiers;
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
    let mast = [(at(b, 0.5, 0.38, 0.54), at(b, 0.5, 0.72, 0.54))];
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
        box_piece(b, 0.10, 0.90, 0.18, 0.20, 0.06, 0.92, swatch::GREY),
    );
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
    let mast = [(at(b, 0.5, 0.48, 0.58), at(b, 0.5, 0.74, 0.58))];
    built.try_add(
        budget,
        rods_piece(&mast, 0.009 * b.width(), swatch::GREY.darker(0.12)),
    );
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
            [island_x0, island_x1, 0.44, 0.78, 0.48, 0.69],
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

/// `pieces` as one model, so a budget takes all of them or none.
fn together(pieces: impl IntoIterator<Item = Model>) -> Model {
    pieces.into_iter().fold(Model::new(), |mut model, piece| {
        model.push(piece);
        model
    })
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

/// A rectangle in plan with cut corners at share height `y`, pulled in by `pull` `(x, z)`.
fn cut_ring(b: Box3, [x0, x1, z0, z1]: [f32; 4], y: f32, pull: [f32; 2]) -> Vec<[f32; 3]> {
    const CUT: f32 = 0.16;
    let [px, pz] = pull;
    let (x0, x1, z0, z1) = (x0 + px, x1 - px, z0 + pz, z1 - pz);
    let (cx, cz) = (CUT * (x1 - x0), 0.6 * CUT * (z1 - z0));
    [
        [x0 + cx, z0],
        [x1 - cx, z0],
        [x1, z0 + cz],
        [x1, z1 - cz],
        [x1 - cx, z1],
        [x0 + cx, z1],
        [x0, z1 - cz],
        [x0, z0 + cz],
    ]
    .map(|[x, z]| at(b, x, y, z))
    .to_vec()
}

/// An ellipse of `sides` corners in the plane `z`, about share `(x, y)` with share radii `r`.
fn z_ring(b: Box3, x: f32, y: f32, z: f32, r: [f32; 2], sides: u8) -> Vec<[f32; 3]> {
    (0..sides)
        .map(|k| {
            let (s, c) = (std::f32::consts::TAU * f32::from(k) / f32::from(sides)).sin_cos();
            at(b, x + r[0] * c, y + r[1] * s, z)
        })
        .collect()
}

/// A hovercraft: a broad black skirt, a sunken well between raised sides, and two fan rings at
/// the stern. No cabin and no tail fins.
pub(super) fn hovercraft(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let all = [0.0, 1.0, 0.0, 1.0];
    built.try_add(
        budget,
        round_piece(
            &[
                cut_ring(b, all, 0.0, [0.05, 0.025]),
                cut_ring(b, all, 0.17, [0.0, 0.0]),
                cut_ring(b, all, 0.34, [0.04, 0.02]),
            ],
            Caps::Both,
            swatch::BLACK.darker(0.4),
        ),
    );
    let deck = [0.04, 0.96, 0.02, 0.97];
    if let Ok(solid) = Solid::loft(
        &[
            cut_ring(b, deck, 0.34, [0.0, 0.0]),
            cut_ring(b, deck, 0.46, [0.03, 0.015]),
        ],
        Caps::Both,
        crate::solid::SideShading::Faceted,
    ) {
        built.try_add(budget, single(solid, paint.darker(0.45)));
    }
    built.try_add(
        budget,
        box_piece(
            b,
            0.20,
            0.80,
            0.46,
            0.48,
            0.06,
            0.86,
            trim_colour(p, paint).darker(0.35),
        ),
    );
    let sides = paint.darker(0.25);
    for [x0, x1] in [[0.08, 0.22], [0.78, 0.92]] {
        built.try_add(
            budget,
            taper_piece(
                b,
                x0,
                x1,
                0.46,
                0.80,
                0.27,
                0.88,
                [0.18, 0.18, 0.04, 0.08],
                sides,
            ),
        );
    }
    built.try_add(
        budget,
        taper_piece(
            b,
            0.14,
            0.86,
            0.46,
            0.74,
            0.84,
            0.93,
            [0.0, 0.0, 0.0, 0.65],
            sides,
        ),
    );
    built.try_add(
        budget,
        taper_piece(
            b,
            0.08,
            0.24,
            0.80,
            0.94,
            0.68,
            0.80,
            [0.22, 0.22, 0.15, 0.25],
            sides.lighter(0.1),
        ),
    );
    for x in [0.15, 0.85] {
        let outer = [0.14, 0.28];
        let inner = [0.11, 0.22];
        let mut ring = round_piece(
            &[
                z_ring(b, x, 0.72, 0.01, outer, 12),
                z_ring(b, x, 0.72, 0.09, outer, 12),
            ],
            Caps::Neither,
            swatch::CHROME.lighter(0.28),
        );
        // The rim's two faces, so the duct reads as a thick ring from ahead and astern.
        for z in [0.01, 0.09] {
            let out = z_ring(b, x, 0.72, z, outer, 12);
            let within = z_ring(b, x, 0.72, z, inner, 12);
            for k in 0..12 {
                let next = (k + 1) % 12;
                let (Some(&a), Some(&c), Some(&d), Some(&e)) =
                    (out.get(k), out.get(next), within.get(next), within.get(k))
                else {
                    continue;
                };
                let mut rim = facing(&[a, c, d, e], [0.0, 0.0, -1.0]);
                rim.append(facing(&[a, c, d, e], [0.0, 0.0, 1.0]));
                ring.push(single(rim, swatch::CHROME.lighter(0.28)));
            }
        }
        built.try_add(budget, ring);
        let mut rotor = rods_piece(
            &[(at(b, x, 0.72, 0.03), at(b, x, 0.72, 0.27))],
            0.022 * b.width(),
            swatch::GREY,
        );
        rotor.push(box_piece(
            b,
            x - 0.011,
            x + 0.011,
            0.50,
            0.94,
            0.035,
            0.045,
            swatch::BLACK,
        ));
        rotor.push(box_piece(
            b,
            x - 0.11,
            x + 0.11,
            0.70,
            0.74,
            0.035,
            0.045,
            swatch::BLACK,
        ));
        rotor.push(box_piece(
            b,
            x - 0.025,
            x + 0.025,
            0.67,
            0.77,
            0.025,
            0.06,
            swatch::BLACK,
        ));
        built.try_add(budget, rotor);
    }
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
