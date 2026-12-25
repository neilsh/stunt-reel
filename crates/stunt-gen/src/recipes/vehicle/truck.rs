//! Utility, tow, semi, and monster-truck kinds of the vehicle recipe.

use super::{
    Cx, Feature, box_piece, lamps_at, lamps_split, night_box_piece, painted, painted_sides,
    rod_piece, round_piece, tapered_piece,
};
use crate::parts::body::{Section, body, cab};
use crate::parts::mark::{On, rect};
use crate::parts::paint::Paint;
use crate::parts::wheel::{Wheel, axle, wheel};
use crate::prelude::*;
use crate::solid::{SideShading, Solid, dot, facet, facing, unit};
use crate::space::FaceFrame;

/// Paints a red cross on a white ambulance panel on both sides of `body`, whose walls stand at the
/// `x` shares: two equal arms about 0.8 of the panel's height.
fn red_cross(body: &mut Model, cx: &Cx) {
    let (z, y) = ([0.20, 0.53], [0.34, 0.73]);
    let [_, height, length] = cx.b.size();
    let up = (y[1] - y[0]) * height;
    let (mz, my) = (f32::midpoint(z[0], z[1]), f32::midpoint(y[0], y[1]));
    let arm = |along: f32, tall: f32| {
        let (dz, dy) = (along * up / length / 2.0, tall * up / height / 2.0);
        ([mz - dz, mz + dz], [my - dy, my + dy])
    };
    painted_sides(body, cx, [0.07, 0.93], z, y, swatch::WHITE);
    for (z, y) in [arm(0.27, 0.8), arm(0.8, 0.27)] {
        painted_sides(body, cx, [0.07, 0.93], z, y, swatch::RED);
    }
}

/// The tow truck's pieces in budget order: chassis first, lamps last.
///
/// The boom rises toward the tail: its high end is at `z` share 0.04 and its low end at 0.32.
pub(super) fn tow_truck(cx: &Cx) -> Vec<Model> {
    let paint = cx.paint;
    let trim = cx.trim;
    let width = cx.b.width();
    let mut pieces = vec![
        box_piece(cx, [0.10, 0.90], [0.14, 0.24], [0.02, 0.98], swatch::BLACK),
        cab(
            cx.at([0.04, 0.96], [0.22, 0.82], [0.66, 0.90]),
            0.30,
            paint,
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            [0.06, 0.94],
            [0.22, 0.56],
            [0.90, 1.0],
            [0.0, 0.0, 0.0, 0.15],
            paint,
        ),
        tapered_piece(
            cx,
            [0.03, 0.97],
            [0.24, 0.33],
            [0.02, 0.64],
            [0.03, 0.03, 0.0, 0.0],
            paint.darker(0.15),
        ),
    ];

    let wheel = cx.wheel(0.17, 0.14, 0.4);
    for z in [0.20, 0.80] {
        pieces.push(axle(cx.b, z, wheel, swatch::TYRE, swatch::CHROME));
    }

    pieces.push(tapered_piece(
        cx,
        [0.38, 0.62],
        [0.33, 0.55],
        [0.24, 0.36],
        [0.2, 0.2, 0.0, 0.0],
        trim,
    ));
    pieces.push(rod_piece(
        cx,
        [0.5, 0.50, 0.32],
        [0.5, 0.84, 0.04],
        0.03 * width,
        8,
        trim.darker(0.2),
    ));

    let mut hook = rod_piece(
        cx,
        [0.5, 0.84, 0.04],
        [0.5, 0.58, 0.04],
        0.01 * width,
        6,
        swatch::BLACK,
    );
    hook.push(box_piece(
        cx,
        [0.47, 0.53],
        [0.53, 0.59],
        [0.01, 0.07],
        swatch::BLACK,
    ));
    pieces.push(hook);

    cx.shine(&mut pieces, &[paint, trim], swatch::GLASS);
    pieces.push(lamps_at(cx, [0.25, 0.29], 0.02));
    pieces
}

/// A tank truck: a tapered chassis, a round tank with dished ends behind a cab and bonnet, and
/// with `hazard` an orange line and a fire diamond on each side of the tank.
fn tanker(cx: &Cx) -> Vec<Model> {
    let tank = |stations: &[[f32; 2]], swell: f32, colour: Colour| {
        round_piece(
            cx,
            [0.5, 0.60],
            [0.46 * swell, 0.27 * swell],
            stations,
            12,
            colour,
        )
    };
    let mut body = tank(
        &[[0.0, 0.65], [0.035, 1.0], [0.565, 1.0], [0.60, 0.65]],
        1.0,
        cx.trim,
    );
    if cx.has(Feature::Hazard) {
        hazard_marks(&mut body, cx);
    }
    let mut pieces = vec![
        tapered_piece(
            cx,
            // Inboard of the tail lamps' outer faces.
            [0.155, 0.845],
            [0.20, 0.34],
            [0.01, 0.97],
            [0.0; 4],
            swatch::BLACK,
        ),
        body,
        cab(
            cx.at([0.08, 0.92], [0.24, 0.82], [0.62, 0.90]),
            0.28,
            cx.paint,
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            [0.08, 0.92],
            [0.22, 0.52],
            [0.86, 1.0],
            [0.02, 0.02, 0.0, 0.16],
            cx.paint,
        ),
    ];
    let wheel = cx.wheel(0.18, 0.16, 0.42);
    for z in [0.115, 0.255, 0.85] {
        pieces.push(axle(cx.b, z, wheel, swatch::TYRE, swatch::GREY));
    }
    for z in [0.19, 0.40] {
        pieces.push(tank(&[[z, 1.0], [z + 0.015, 1.0]], 1.02, swatch::GREY));
    }
    pieces.push(box_piece(
        cx,
        [0.38, 0.62],
        [0.86, 0.93],
        [0.26, 0.34],
        swatch::GREY,
    ));
    cx.shine(&mut pieces, &[cx.paint, cx.trim], swatch::GLASS);
    pieces.push(lamps_at(cx, [0.27, 0.335], 0.02));
    pieces
}

/// Paints the orange line and the fire diamond (white rim, red field, three-tongue flame) on each
/// side of `tank`.
fn hazard_marks(tank: &mut Model, cx: &Cx) {
    let [_, height, length] = cx.b.size();
    // The tank curves away under the diamond, so the marks reach further than on a flat wall.
    let reach = 0.13;
    for on in [On::Left(0.038), On::Right(0.962)] {
        let mut plate = |points: &[[f32; 2]], colour: Colour| {
            // `s` metres along the length and `t` metres up from the diamond's centre.
            let ring: Vec<[f32; 2]> = points
                .iter()
                .map(|&[s, t]| [0.30 + s / length, 0.60 + t / height])
                .collect();
            painted(tank, cx, on, reach, &ring, colour);
        };
        let (s0, s1) = ((0.04 - 0.30) * length, (0.56 - 0.30) * length);
        let (t0, t1) = (-0.028 * height, 0.028 * height);
        plate(
            &[[s0, t0], [s1, t0], [s1, t1], [s0, t1]],
            swatch::SIGNAL_ORANGE,
        );
        // Small enough that the tips stay on facets facing the side.
        let d = 0.19 * height;
        let diamond = |r: f32| [[0.0, -r], [r, 0.0], [0.0, r], [-r, 0.0]];
        plate(&diamond(d), swatch::WHITE);
        plate(&diamond(0.82 * d), cx.paint);
        let u = d / 0.20;
        let mut flame = |points: &[[f32; 2]]| {
            let points: Vec<[f32; 2]> = points.iter().map(|&[s, t]| [s * u, t * u]).collect();
            plate(&points, swatch::YELLOW);
        };
        flame(&[
            [-0.050, -0.090],
            [0.050, -0.090],
            [0.075, -0.030],
            [-0.075, -0.030],
        ]);
        flame(&[[-0.075, -0.030], [-0.020, -0.030], [-0.065, 0.050]]);
        flame(&[[-0.042, -0.030], [0.042, -0.030], [0.004, 0.105]]);
        flame(&[[0.020, -0.030], [0.075, -0.030], [0.062, 0.062]]);
    }
}

/// A flat deck stacked two by two with plank-sided crates, each with two dark straps.
fn crate_stack(cx: &Cx) -> Vec<Model> {
    let dark = swatch::DARK_WOOD;
    let mut pieces = vec![box_piece(
        cx,
        [0.04, 0.96],
        [0.23, 0.36],
        [0.02, 0.67],
        cx.paint.darker(0.1),
    )];
    for z in [0.025, 0.345] {
        for y in [0.36, 0.68] {
            // The upper crates sit a little inboard, so the two layers read apart.
            let inset = if y > 0.5 { 0.11 } else { 0.09 };
            let x = [inset, 1.0 - inset];
            let top = y + 0.31;
            pieces.push(tapered_piece(
                cx,
                x,
                [y, top],
                [z, z + 0.29],
                [0.05, 0.05, 0.05, 0.05],
                swatch::OCHRE,
            ));
            for k in [0.035, 0.225] {
                pieces.push(box_piece(
                    cx,
                    [x[0] - 0.008, x[1] + 0.008],
                    [y + 0.01, top - 0.012],
                    [z + k, z + k + 0.03],
                    dark,
                ));
            }
            pieces.push(box_piece(
                cx,
                [x[0] - 0.004, x[1] + 0.004],
                [y + 0.12, y + 0.18],
                [z + 0.015, z + 0.275],
                dark,
            ));
        }
    }
    pieces
}

/// A dump truck: a wide open bin with a heaped load behind a cab, on big wheels.
///
/// With `half_cab` the nose is a low hood with a small cab on its `-x` side.
fn tipper(cx: &Cx) -> Vec<Model> {
    let paint = cx.paint;
    let flare = |at: f32, y0: f32| Section {
        at,
        y0,
        belt: 0.62,
        y1: 0.84,
        bottom: 0.62,
        shoulder: 0.85,
        top: 0.95,
    };
    let mut pieces = vec![
        tapered_piece(
            cx,
            [0.16, 0.84],
            [0.22, 0.42],
            [0.02, 0.96],
            [0.1, 0.1, 0.0, 0.04],
            swatch::NAVY_GREY.darker(0.3),
        ),
        body(
            cx.b,
            &[
                flare(0.0, 0.52),
                flare(0.10, 0.34),
                flare(0.60, 0.34),
                flare(0.70, 0.60),
            ],
            paint,
        ),
    ];
    for z in [0.16, 0.84] {
        pieces.push(axle(
            cx.b,
            z,
            cx.wheel(0.30, 0.30, 0.5),
            swatch::TYRE,
            swatch::OCHRE,
        ));
    }
    let heap = |at: f32, y1: f32, top: f32| Section {
        at,
        y0: 0.0,
        belt: 0.30,
        y1,
        bottom: 0.84,
        shoulder: 0.80,
        top,
    };
    pieces.push(body(
        cx.at([0.0, 1.0], [0.82, 1.0], [0.03, 0.62]),
        &[
            heap(0.0, 0.35, 0.60),
            heap(0.35, 1.0, 0.30),
            heap(0.65, 0.85, 0.42),
            heap(1.0, 0.35, 0.60),
        ],
        Paint::Brown.colour().darker(0.15),
    ));
    for z in [0.18, 0.36, 0.54] {
        for x in [[0.015, 0.06], [0.94, 0.985]] {
            // Tops above the bin rim (y 0.84), so no top face shares the rim plane.
            pieces.push(box_piece(
                cx,
                x,
                [0.42, 0.875],
                [z, z + 0.035],
                paint.darker(0.25),
            ));
        }
    }
    if cx.has(Feature::HalfCab) {
        // The spill guard over the hood, the low hood and the one-sided cab.
        pieces.push(tapered_piece(
            cx,
            [0.10, 0.90],
            [0.84, 0.90],
            [0.62, 0.725],
            [0.0, 0.0, 0.0, 0.1],
            paint.darker(0.15),
        ));
        let hood = |at: f32, top: f32, half: [f32; 3]| Section {
            at,
            y0: 0.30,
            belt: 0.40,
            y1: top,
            bottom: half[0],
            shoulder: half[1],
            top: half[2],
        };
        pieces.push(body(
            cx.b,
            &[
                hood(0.70, 0.52, [0.60, 0.72, 0.64]),
                hood(0.93, 0.50, [0.60, 0.72, 0.62]),
                hood(1.0, 0.44, [0.52, 0.62, 0.54]),
            ],
            paint,
        ));
        pieces.push(cab(
            cx.at([0.16, 0.46], [0.49, 0.90], [0.74, 0.95]),
            0.36,
            paint,
            swatch::BLUE,
        ));
        pieces.push(rod_piece(
            cx,
            [0.78, 0.48, 0.76],
            [0.78, 0.86, 0.76],
            0.025 * cx.b.width(),
            8,
            swatch::BLACK,
        ));
    } else {
        pieces.push(cab(
            cx.at([0.14, 0.86], [0.40, 0.88], [0.70, 0.95]),
            0.30,
            paint,
            swatch::GLASS,
        ));
        pieces.push(tapered_piece(
            cx,
            [0.14, 0.86],
            [0.30, 0.54],
            [0.92, 1.0],
            [0.02, 0.02, 0.0, 0.16],
            paint,
        ));
    }
    let glass = if cx.has(Feature::HalfCab) {
        swatch::BLUE
    } else {
        swatch::GLASS
    };
    cx.shine(&mut pieces, &[paint], glass);
    for x in [0.30, 0.70] {
        // Front faces proud of the hood cap (z 1.0) under them.
        pieces.push(night_box_piece(
            cx,
            [x - 0.04, x + 0.04],
            [0.355, 0.425],
            [0.965, 1.008],
            swatch::YELLOW,
        ));
    }
    pieces
}

/// A utility truck with a cab and one of its supported cargo bodies.
pub(super) fn truck(cx: &Cx) -> Vec<Model> {
    if cx.has(Feature::Tank) {
        return tanker(cx);
    }
    if cx.has(Feature::Tipper) {
        return tipper(cx);
    }
    let lowboy = cx.has(Feature::Lowboy);
    // A deck that starts at z 0.02 stands proud of the chassis end below it.
    let chassis_z = if lowboy {
        [0.68, 0.98]
    } else if cx.has(Feature::Flatbed) || cx.has(Feature::CrateStack) {
        [0.03, 0.98]
    } else {
        [0.02, 0.98]
    };
    let chassis_y = if lowboy { [0.24, 0.36] } else { [0.12, 0.24] };
    let cab_y = if lowboy { [0.36, 0.86] } else { [0.24, 0.72] };
    let hood_y = if lowboy { [0.34, 0.59] } else { [0.22, 0.50] };
    let mut pieces = vec![
        box_piece(cx, [0.10, 0.90], chassis_y, chassis_z, swatch::BLACK),
        cab(
            cx.at([0.08, 0.92], cab_y, [0.68, 0.93]),
            0.28,
            cx.paint,
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            [0.08, 0.92],
            hood_y,
            [0.88, 1.0],
            [0.02, 0.02, 0.0, 0.16],
            cx.paint,
        ),
    ];
    let axles = if cx.has(Feature::Lowboy) {
        vec![0.18, 0.28, 0.67, 0.82]
    } else if cx.has(Feature::Flatbed) {
        // A rigid deck on a rear tandem, like the game's 0x3E36.
        vec![0.10, 0.26, 0.78]
    } else if cx.has(Feature::Mixer) {
        vec![0.17, 0.32, 0.78]
    } else {
        vec![0.18, 0.78]
    };

    if lowboy {
        // A dropped centre deck sits below the tractor's raised rear axle shelf.
        let deck = cx.paint.darker(0.12);
        pieces.push(box_piece(
            cx,
            [0.08, 0.92],
            [0.06, 0.10],
            [0.08, 0.62],
            deck,
        ));
        pieces.push(box_piece(
            cx,
            [0.08, 0.92],
            [0.10, 0.14],
            [0.08, 0.63],
            deck,
        ));
        // A short tail ramp reaches the low deck just ahead of the trailer tandem.
        pieces.push(body(
            cx.at([0.08, 0.92], [0.10, 0.14], [0.0, 0.12]),
            &[
                Section {
                    at: 0.0,
                    y0: 0.0,
                    belt: 0.08,
                    y1: 0.16,
                    bottom: 0.86,
                    shoulder: 0.86,
                    top: 0.86,
                },
                Section {
                    at: 1.0,
                    y0: 0.30,
                    belt: 0.68,
                    y1: 1.0,
                    bottom: 0.86,
                    shoulder: 0.86,
                    top: 0.86,
                },
            ],
            deck,
        ));
        pieces.push(tapered_piece(
            cx,
            [0.30, 0.70],
            [0.18, 0.44],
            [0.56, 0.74],
            [0.0, 0.10, 0.10, 0.0],
            deck,
        ));
        for x in [[0.0, 0.14], [0.86, 1.0]] {
            for z in [[0.62, 0.73], [0.76, 0.87]] {
                pieces.push(box_piece(cx, x, [0.365, 0.395], z, cx.paint.darker(0.08)));
            }
        }
    } else if cx.has(Feature::Flatbed) {
        // One thick, dark, straight deck runs from the cab to the tail on the full chassis.
        pieces.push(box_piece(
            cx,
            [0.04, 0.96],
            [0.23, 0.36],
            [0.02, 0.69],
            cx.paint.darker(0.35),
        ));
        pieces.push(box_piece(
            cx,
            [0.04, 0.96],
            [0.36, 0.40],
            [0.02, 0.69],
            cx.paint.darker(0.2),
        ));
    } else if cx.has(Feature::Crates) {
        pieces.push(box_piece(
            cx,
            [0.04, 0.96],
            [0.23, 0.31],
            [0.04, 0.68],
            swatch::GREY,
        ));
        for z in [0.14, 0.32, 0.50] {
            pieces.push(box_piece(
                cx,
                [0.12, 0.88],
                [0.31, 0.62],
                [z, z + 0.14],
                Paint::Wood.colour(),
            ));
        }
    } else if cx.has(Feature::CrateStack) {
        pieces.extend(crate_stack(cx));
    } else if cx.has(Feature::Canvas) {
        pieces.push(box_piece(
            cx,
            [0.06, 0.94],
            [0.23, 0.33],
            // Short of the canvas's front end, so the two share no plane.
            [0.04, 0.65],
            swatch::GREY,
        ));
        pieces.push(body(
            cx.at([0.08, 0.92], [0.30, 0.84], [0.06, 0.66]),
            &[
                Section {
                    at: 0.0,
                    y0: 0.0,
                    belt: 0.35,
                    y1: 0.70,
                    bottom: 0.88,
                    shoulder: 0.92,
                    top: 0.72,
                },
                Section {
                    at: 0.5,
                    y0: 0.0,
                    belt: 0.42,
                    y1: 0.78,
                    bottom: 0.92,
                    shoulder: 0.94,
                    top: 0.98,
                },
                Section {
                    at: 1.0,
                    y0: 0.0,
                    belt: 0.35,
                    y1: 0.70,
                    bottom: 0.88,
                    shoulder: 0.92,
                    top: 0.72,
                },
            ],
            cx.trim,
        ));
        // Stand proud of the grey bed box sides (x 0.06 and 0.94) and its front face (z 0.66).
        for x in [[0.044, 0.12], [0.88, 0.956]] {
            pieces.push(box_piece(
                cx,
                x,
                [0.28, 0.40],
                [0.06, 0.672],
                cx.paint.darker(0.08),
            ));
        }
        for (z, edge, crown) in [
            (0.18, 0.18, 0.705),
            (0.35, 0.14, 0.735),
            (0.52, 0.18, 0.705),
        ] {
            pieces.push(rod_piece(
                cx,
                [0.08, 0.45, z],
                [edge, crown, z],
                0.012,
                6,
                cx.trim.darker(0.2),
            ));
            pieces.push(rod_piece(
                cx,
                [edge, crown, z],
                [1.0 - edge, crown, z],
                0.012,
                6,
                cx.trim.darker(0.2),
            ));
            pieces.push(rod_piece(
                cx,
                [1.0 - edge, crown, z],
                [0.92, 0.45, z],
                0.012,
                6,
                cx.trim.darker(0.2),
            ));
        }
        for x in [0.06, 0.94] {
            for z in [0.18, 0.78] {
                // Wide and high enough to show round the round wheel under it.
                for (y0, z0, y1, z1) in [
                    (0.18, z - 0.085, 0.34, z - 0.062),
                    (0.34, z - 0.062, 0.46, z),
                    (0.46, z, 0.34, z + 0.062),
                    (0.34, z + 0.062, 0.18, z + 0.085),
                ] {
                    pieces.push(rod_piece(
                        cx,
                        [x, y0, z0],
                        [x, y1, z1],
                        0.012,
                        6,
                        swatch::GREY,
                    ));
                }
            }
        }
    } else if cx.has(Feature::Mixer) {
        pieces.push(box_piece(
            cx,
            // Inboard of the chassis sides.
            [0.11, 0.89],
            [0.23, 0.32],
            [0.08, 0.72],
            swatch::GREY,
        ));
        // The faceted load tapers at the tail and broadens toward the cab.
        pieces.push(body(
            cx.at([0.08, 0.92], [0.28, 0.98], [0.08, 0.62]),
            &[
                Section {
                    at: 0.0,
                    y0: 0.38,
                    belt: 0.46,
                    y1: 0.55,
                    bottom: 0.22,
                    shoulder: 0.48,
                    top: 0.20,
                },
                Section {
                    at: 0.30,
                    y0: 0.14,
                    belt: 0.42,
                    y1: 0.68,
                    bottom: 0.38,
                    shoulder: 0.65,
                    top: 0.48,
                },
                Section {
                    at: 0.72,
                    y0: 0.12,
                    belt: 0.50,
                    y1: 0.93,
                    bottom: 0.48,
                    shoulder: 0.96,
                    top: 0.60,
                },
                Section {
                    at: 1.0,
                    y0: 0.10,
                    belt: 0.38,
                    y1: 0.72,
                    bottom: 0.40,
                    shoulder: 0.70,
                    top: 0.42,
                },
            ],
            cx.trim,
        ));
        // Two small saddles meet the deck and drum belly.
        pieces.push(box_piece(
            cx,
            [0.24, 0.76],
            [0.25, 0.43],
            [0.18, 0.24],
            cx.trim,
        ));
        pieces.push(box_piece(
            cx,
            [0.24, 0.76],
            [0.25, 0.37],
            [0.54, 0.60],
            cx.trim,
        ));
        pieces.push(tapered_piece(
            cx,
            [0.28, 0.72],
            [0.32, 0.52],
            [0.02, 0.16],
            [0.10, 0.10, 0.0, 0.0],
            cx.trim.darker(0.15),
        ));
        pieces.push(rod_piece(
            cx,
            [0.50, 0.40, 0.10],
            [0.50, 0.20, 0.08],
            0.035 * cx.b.width(),
            6,
            cx.trim,
        ));
    } else if cx.has(Feature::Box) {
        let mut load = box_piece(cx, [0.07, 0.93], [0.23, 0.87], [0.06, 0.68], cx.paint);
        let door = rect([0.44, 0.56], [0.30, 0.80]);
        painted(
            &mut load,
            cx,
            On::Back(0.06),
            0.02,
            &door,
            cx.paint.darker(0.15),
        );
        if cx.has(Feature::Mark) {
            red_cross(&mut load, cx);
        }
        pieces.push(load);
    }

    for z in axles {
        pieces.push(axle(
            cx.b,
            z,
            cx.wheel(0.18, 0.16, 0.42),
            swatch::TYRE,
            swatch::CHROME,
        ));
    }

    // The trim is the load: canvas or a mixer drum.
    cx.shine(&mut pieces, &[cx.paint], swatch::GLASS);
    if cx.light_bar {
        pieces.push(box_piece(
            cx,
            [0.22, 0.78],
            [0.69, 0.74],
            [0.77, 0.86],
            swatch::BLACK,
        ));
        pieces.push(box_piece(
            cx,
            [0.31, 0.69],
            [0.76, 0.84],
            [0.78, 0.85],
            swatch::RED,
        ));
        pieces.push(box_piece(
            cx,
            [0.23, 0.31],
            [0.72, 0.78],
            [0.78, 0.85],
            Paint::Ochre.colour(),
        ));
        pieces.push(box_piece(
            cx,
            [0.69, 0.77],
            [0.72, 0.78],
            [0.78, 0.85],
            Paint::Ochre.colour(),
        ));
    }
    let tail_edge = if cx.has(Feature::Lowboy) || cx.has(Feature::Mixer) {
        0.08
    } else if cx.has(Feature::Box) {
        0.05
    } else if cx.has(Feature::Flatbed)
        || cx.has(Feature::Crates)
        || cx.has(Feature::CrateStack)
        || cx.has(Feature::Canvas)
    {
        0.04
    } else {
        0.06
    };
    let (head_y, tail_y) = if cx.has(Feature::Lowboy) {
        ([0.18, 0.26], [0.115, 0.175])
    } else {
        ([0.24, 0.35], [0.24, 0.35])
    };
    pieces.push(lamps_split(cx, head_y, tail_y, tail_edge));
    pieces
}

/// The closed faceted loft of `rings`, in `colour`; empty on error.
fn lofted(rings: &[Vec<[f32; 3]>], colour: Colour) -> Model {
    let mut model = Model::new();
    if let Ok(solid) = Solid::loft(rings, Caps::Both, SideShading::Faceted) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// A closed prism along `x` over the width shares `x`, through `(z, y)` share corners.
fn side_prism(cx: &Cx, x: [f32; 2], outline: &[(f32, f32)], colour: Colour) -> Model {
    let points: Vec<[f32; 2]> = outline.iter().map(|&(z, y)| [y, z]).collect();
    let mut model = Model::new();
    if let Some(solid) = Solid::plate(cx.b, Axis::X, &points, x) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// The eight-corner outline of the compactor body at length share `z`: `i` pulls in its upper
/// sides, `top` and `lo` are the roof and floor heights.
fn body_ring(cx: &Cx, i: f32, top: f32, lo: f32, z: f32) -> Vec<[f32; 3]> {
    [
        (0.14, lo),
        (0.86, lo),
        (1.0 - i, 0.42),
        (1.0 - i, 0.80),
        (0.84, top),
        (0.16, top),
        (i, 0.80),
        (i, 0.42),
    ]
    .iter()
    .map(|&(x, y)| cx.pt(x, y, z))
    .collect()
}

/// The six-corner cab outline at height share `y`, its front corners cut at length share `front`.
fn cab_ring(cx: &Cx, y: f32, x: f32, front: f32) -> Vec<[f32; 3]> {
    [
        (x, 0.70),
        (1.0 - x, 0.70),
        (1.0 - x, front - 0.05),
        (0.9 - x, front),
        (x + 0.1, front),
        (x, front - 0.05),
    ]
    .iter()
    .map(|&(across, along)| cx.pt(across, y, along))
    .collect()
}

/// A window on the planar quad `quad` (bottom-left, bottom-right, top-right, top-left), covering
/// the `u` (across) and `v` (up) shares and standing just proud of it toward `hint`.
pub(super) fn pane(
    quad: [[f32; 3]; 4],
    u: [f32; 2],
    v: [f32; 2],
    hint: [f32; 3],
    proud: f32,
) -> Solid {
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| {
        let [ax, ay, az] = a;
        let [bx, by, bz] = b;
        [ax + (bx - ax) * t, ay + (by - ay) * t, az + (bz - az) * t]
    };
    let [bl, br, tr, tl] = quad;
    let at = |u: f32, v: f32| mix(mix(bl, br, u), mix(tl, tr, u), v);
    let mut normal = unit(facet([bl, br, tr]));
    if dot(normal, hint) < 0.0 {
        normal = normal.map(|c| -c);
    }
    let ring = [
        at(u[0], v[0]),
        at(u[1], v[0]),
        at(u[1], v[1]),
        at(u[0], v[1]),
    ]
    .map(|[x, y, z]| {
        let [nx, ny, nz] = normal;
        [x + nx * proud, y + ny * proud, z + nz * proud]
    });
    facing(&ring, normal)
}

/// Paints the four-cornered window on `quad` (bottom-left, bottom-right, top-right, top-left of a
/// cab face) over its `u` (across) and `v` (up) shares, facing toward `hint`.
fn glaze(
    cab: &mut Model,
    quad: [[f32; 3]; 4],
    u: [f32; 2],
    v: [f32; 2],
    hint: [f32; 3],
    colour: Colour,
) {
    let mix = |[ax, ay, az]: [f32; 3], [bx, by, bz]: [f32; 3], t: f32| {
        [ax + (bx - ax) * t, ay + (by - ay) * t, az + (bz - az) * t]
    };
    let [bl, br, tr, tl] = quad;
    let at = |u: f32, v: f32| mix(mix(bl, br, u), mix(tl, tr, u), v);
    let sub = |[ax, ay, az]: [f32; 3], [bx, by, bz]: [f32; 3]| [ax - bx, ay - by, az - bz];
    let (mut right, mut up) = (sub(br, bl), sub(tl, bl));
    let mut frame = FaceFrame {
        o: bl,
        u: right,
        v: up,
    };
    if dot(frame.normal(), hint) < 0.0 {
        std::mem::swap(&mut right, &mut up);
        (frame.u, frame.v) = (right, up);
    }
    // Each corner's `(s, t)`: the least-squares coordinates on the frame's two edges.
    let (uu, uv, vv) = (
        dot(frame.u, frame.u),
        dot(frame.u, frame.v),
        dot(frame.v, frame.v),
    );
    let det = (uu * vv - uv * uv).max(1e-12);
    let mut ring: Vec<[f32; 2]> = [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]
        .iter()
        .map(|&(a, b)| {
            let d = sub(at(a, b), bl);
            let (du, dv) = (dot(d, frame.u), dot(d, frame.v));
            [(du * vv - dv * uv) / det, (dv * uu - du * uv) / det]
        })
        .collect();
    let twice_area: f32 = ring
        .iter()
        .zip(ring.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum();
    if twice_area < 0.0 {
        ring.reverse();
    }
    cab.try_decal(&mut Budget(u32::MAX), &frame, 0.02, &ring, colour);
}

/// Paints the cab's glass and grille on its faces.
fn cab_marks(cab: &mut Model, rings: &[Vec<[f32; 3]>; 4]) {
    let [sill, belt, glass_top, _] = rings;
    // The face of the band from `lo` to `hi` between ring corners `a` and `b`.
    let quad = |lo: &[[f32; 3]], hi: &[[f32; 3]], a: usize, b: usize| {
        let at = |ring: &[[f32; 3]], k: usize| ring.get(k).copied().unwrap_or_default();
        [at(lo, a), at(lo, b), at(hi, b), at(hi, a)]
    };
    // Windscreen, the two angled corner windows, then the side windows.
    for (a, b, u, v, hint) in [
        (4, 3, [0.04, 0.96], [0.10, 0.90], [0.0, 0.0, 1.0]),
        (3, 2, [0.10, 0.90], [0.10, 0.90], [1.0, 0.0, 0.5]),
        (5, 4, [0.10, 0.90], [0.10, 0.90], [-1.0, 0.0, 0.5]),
        (1, 2, [0.22, 0.92], [0.06, 0.90], [1.0, 0.0, 0.0]),
        (0, 5, [0.22, 0.92], [0.06, 0.90], [-1.0, 0.0, 0.0]),
    ] {
        glaze(cab, quad(belt, glass_top, a, b), u, v, hint, swatch::GLASS);
    }
    glaze(
        cab,
        quad(sill, belt, 4, 3),
        [0.02, 0.98],
        [0.30, 0.80],
        [0.0, 0.0, 1.0],
        swatch::BLACK,
    );
}

/// A rear-loading garbage truck: a cab in the trim colour, a hooped eight-sided compactor body
/// and a bulging tailgate over a dark open hopper.
pub(super) fn garbage_truck(cx: &Cx) -> Vec<Model> {
    let paint = cx.paint;
    let trim = cx.trim;
    let dark = paint.darker(0.20);
    let cab = [
        cab_ring(cx, 0.20, 0.10, 0.97),
        cab_ring(cx, 0.45, 0.09, 0.985),
        cab_ring(cx, 0.71, 0.13, 0.925),
        cab_ring(cx, 0.77, 0.18, 0.885),
    ];
    // The body keeps its outline to z .615, then shrinks about (.5, .62) toward the cab.
    let front = body_ring(cx, 0.035, 0.965, 0.30, 0.68);
    let centre = cx.pt(0.5, 0.62, 0.68);
    let [cx0, cy0, _] = centre;
    let front: Vec<[f32; 3]> = front
        .iter()
        .map(|&[x, y, z]| [cx0 + (x - cx0) * 0.86, cy0 + (y - cy0) * 0.86, z])
        .collect();
    let mut tailgate = side_prism(
        cx,
        [0.06, 0.94],
        &[
            (0.20, 0.18),
            (0.075, 0.18),
            // Just ahead of the side cheeks' tail faces at z 0.012.
            (0.014, 0.27),
            (0.014, 0.38),
            (0.03, 0.38),
            (0.10, 0.30),
            (0.20, 0.30),
        ],
        dark,
    );
    for stripe in 0..6u8 {
        let x = 0.09 + 0.142 * f32::from(stripe);
        let ring = [
            [x, 0.285],
            [x + 0.065, 0.285],
            [x + 0.11, 0.375],
            [x + 0.045, 0.375],
        ];
        painted(
            &mut tailgate,
            cx,
            On::Back(0.014),
            0.005,
            &ring,
            swatch::YELLOW,
        );
    }
    let mut glazed_cab = lofted(&cab, trim);
    cab_marks(&mut glazed_cab, &cab);
    let mut pieces = vec![
        box_piece(cx, [0.22, 0.78], [0.13, 0.31], [0.10, 0.93], swatch::BLACK),
        lofted(
            &[
                body_ring(cx, 0.035, 0.965, 0.30, 0.20),
                body_ring(cx, 0.035, 0.965, 0.30, 0.615),
                front,
            ],
            paint,
        ),
        glazed_cab,
        box_piece(
            cx,
            [0.09, 0.91],
            [0.30, 0.70],
            [0.125, 0.205],
            swatch::BLACK,
        ),
        side_prism(
            cx,
            [0.06, 0.94],
            &[
                (0.215, 0.95),
                (0.215, 0.67),
                (0.05, 0.67),
                (0.02, 0.72),
                (0.085, 0.90),
            ],
            dark,
        ),
        tailgate,
    ];
    for x in [[0.02, 0.09], [0.91, 0.98]] {
        pieces.push(side_prism(
            cx,
            x,
            &[
                (0.215, 0.24),
                (0.055, 0.24),
                (0.012, 0.30),
                (0.012, 0.40),
                (0.12, 0.50),
                (0.12, 0.58),
                (0.03, 0.69),
                (0.085, 0.88),
                (0.215, 0.93),
            ],
            paint,
        ));
    }
    let radius = 0.155 * cx.b.height();
    let tyre = Wheel {
        radius,
        width: 0.15 * cx.b.width(),
        hub: 0.42,
        sides: 8,
    };
    let axle_height = tyre.drop() / cx.b.height();
    for z in [0.305, 0.525, 0.83] {
        for (x, outer) in [(0.09, Side::W), (0.91, Side::E)] {
            pieces.push(wheel(
                cx.pt(x, axle_height, z),
                tyre,
                outer,
                swatch::TYRE,
                swatch::CHROME,
            ));
        }
    }
    for z in [0.225, 0.33, 0.435, 0.54] {
        pieces.push(lofted(
            &[
                body_ring(cx, 0.0, 1.0, 0.285, z),
                body_ring(cx, 0.0, 1.0, 0.285, z + 0.028),
            ],
            dark,
        ));
    }
    for x in [[0.0, 0.17], [0.83, 1.0]] {
        let c = 0.83;
        pieces.push(side_prism(
            cx,
            x,
            &[
                (c - 0.155, 0.24),
                (c - 0.09, 0.38),
                (c + 0.09, 0.38),
                (c + 0.145, 0.26),
                (c + 0.11, 0.26),
                (c + 0.07, 0.335),
                (c - 0.07, 0.335),
                (c - 0.12, 0.24),
            ],
            dark,
        ));
    }
    pieces.push(tapered_piece(
        cx,
        [0.05, 0.95],
        [0.13, 0.235],
        [0.92, 1.0],
        [0.04, 0.04, 0.0, 0.25],
        swatch::NAVY_GREY,
    ));
    pieces.push(side_prism(
        cx,
        [0.10, 0.90],
        &[(0.055, 0.68), (0.085, 0.68), (0.125, 0.575), (0.10, 0.56)],
        swatch::GREY,
    ));
    cx.shine(&mut pieces, &[paint, trim], swatch::GLASS);
    for x in [[0.24, 0.34], [0.66, 0.76]] {
        pieces.push(night_box_piece(
            cx,
            x,
            [0.30, 0.37],
            [0.955, 0.992],
            swatch::WHITE,
        ));
    }
    for x in [[0.09, 0.21], [0.79, 0.91]] {
        pieces.push(box_piece(cx, x, [0.20, 0.265], [0.0, 0.07], swatch::RED));
    }
    pieces.push(box_piece(
        cx,
        [0.24, 0.76],
        [0.13, 0.16],
        [0.0, 0.12],
        swatch::NAVY_GREY,
    ));
    pieces.push(tapered_piece(
        cx,
        [0.40, 0.60],
        [0.76, 0.83],
        [0.76, 0.81],
        [0.15, 0.15, 0.2, 0.2],
        swatch::YELLOW,
    ));
    for x in [0.02, 0.98] {
        pieces.push(rod_piece(
            cx,
            [x, 0.86, 0.17],
            [x, 0.44, 0.155],
            0.014 * cx.b.height(),
            4,
            swatch::CHROME,
        ));
    }
    pieces
}

/// The semi's box trailer with a darker band painted along the foot of each side.
fn semi_trailer(cx: &Cx) -> Model {
    let mut trailer = box_piece(cx, [0.07, 0.93], [0.30, 0.90], [0.05, 0.73], cx.trim);
    painted_sides(
        &mut trailer,
        cx,
        [0.07, 0.93],
        [0.08, 0.70],
        [0.30, 0.33],
        cx.trim.darker(0.10),
    );
    trailer
}

/// A tractor cab with a visibly separate box trailer and its own rear axles.
pub(super) fn semi(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.12, 0.88], [0.12, 0.22], [0.06, 0.98], swatch::BLACK),
        box_piece(cx, [0.12, 0.88], [0.22, 0.30], [0.05, 0.73], swatch::BLACK),
        semi_trailer(cx),
        cab(
            cx.at([0.08, 0.92], [0.24, 0.76], [0.76, 0.98]),
            0.20,
            cx.paint,
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            [0.08, 0.92],
            [0.22, 0.46],
            [0.90, 1.0],
            [0.0, 0.0, 0.0, 0.14],
            cx.paint,
        ),
        box_piece(cx, [0.20, 0.80], [0.24, 0.30], [0.70, 0.77], swatch::GREY),
    ];
    for z in [0.16, 0.28, 0.69, 0.83] {
        pieces.push(axle(
            cx.b,
            z,
            cx.wheel(0.17, 0.15, 0.42),
            swatch::TYRE,
            swatch::CHROME,
        ));
    }
    cx.shine(&mut pieces, &[cx.paint, cx.trim], swatch::GLASS);
    pieces.push(lamps_at(cx, [0.24, 0.35], 0.05));
    pieces
}

/// The monster truck's pieces in budget order: wheels first, light bar last.
pub(super) fn monster_truck(cx: &Cx) -> Vec<Model> {
    let paint = cx.paint;
    let trim = cx.trim;
    let width = cx.b.width();
    let mut pieces = Vec::new();

    let mut wheel = cx.wheel(0.27, 0.22, 0.45);
    if cx.detail.tier == DetailTier::High {
        wheel.sides = 10;
    }
    for z in [0.22, 0.78] {
        pieces.push(axle(cx.b, z, wheel, swatch::TYRE, swatch::CHROME));
    }

    pieces.push(box_piece(
        cx,
        [0.25, 0.75],
        [0.40, 0.50],
        [0.08, 0.92],
        swatch::BLACK,
    ));
    let mut shell = body(
        cx.at([0.0, 1.0], [0.0, 1.0], [0.05, 0.98]),
        &[
            Section {
                at: 0.0,
                y0: 0.50,
                belt: 0.66,
                y1: 0.72,
                bottom: 0.80,
                shoulder: 0.84,
                top: 0.82,
            },
            Section {
                at: 1.0,
                y0: 0.50,
                belt: 0.62,
                y1: 0.66,
                bottom: 0.80,
                shoulder: 0.82,
                top: 0.78,
            },
        ],
        paint,
    );
    // Three broken, stepped flashes on each side avoid a continuous copy stripe.
    // A row with no trim takes a darker shade, or the flat flashes would not show.
    let flash = if cx.has_trim {
        trim
    } else {
        paint.darker(0.15)
    };
    let mut rng = cx.rng.clone();
    for z0 in [0.12, 0.44, 0.76] {
        let up_first = rng.chance(0.5);
        let low = [0.58, 0.62];
        // Under the body's top edge, which falls toward the nose.
        let high = [0.62, 0.655];
        let (first, second) = if up_first { (low, high) } else { (high, low) };
        for (y, z) in [(first, [z0, z0 + 0.05]), (second, [z0 + 0.05, z0 + 0.10])] {
            painted_sides(&mut shell, cx, [0.085, 0.915], z, y, flash);
        }
    }
    pieces.push(shell);
    pieces.push(cab(
        cx.at([0.12, 0.88], [0.70, 0.94], [0.44, 0.74]),
        0.30,
        paint,
        swatch::GLASS,
    ));

    // Shocks from the frame to each hub.
    let mut shocks = Model::new();
    for z in [0.22, 0.78] {
        for (frame_x, hub_x) in [(0.28, 0.14), (0.72, 0.86)] {
            shocks.push(rod_piece(
                cx,
                [frame_x, 0.45, z],
                [hub_x, 0.26, z],
                0.015 * width,
                6,
                swatch::CHROME,
            ));
        }
    }
    pieces.push(shocks);

    // Not the wheels: the axle between them shares the hubs' chrome, stands clear of the body and
    // would flash white.
    if let Some(body) = pieces.get_mut(2..) {
        cx.shine(body, &[paint, trim], swatch::GLASS);
    }
    if cx.light_bar {
        pieces.push(box_piece(
            cx,
            [0.25, 0.75],
            [0.94, 0.98],
            [0.55, 0.62],
            Paint::Ochre.colour(),
        ));
    }
    pieces
}
