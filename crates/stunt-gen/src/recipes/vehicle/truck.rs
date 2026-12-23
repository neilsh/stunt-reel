//! Utility, tow, semi, and monster-truck kinds of the vehicle recipe.

use super::{
    Cx, Feature, box_piece, lamps_at, night_box_piece, rod_piece, round_piece, tapered_piece,
};
use crate::parts::bands::{self, Patch};
use crate::parts::body::{Section, body, cab};
use crate::parts::paint::Paint;
use crate::parts::wheel::axle;
use crate::prelude::*;
use crate::solid::{Solid, facing};
use crate::space::BoxFace;

/// A red cross on a white ambulance panel: two equal arms about 0.8 of the panel's height.
fn red_cross(panel: &Box3) -> Vec<Patch> {
    let (across, up) = (panel.length().max(1e-6), panel.height().max(1e-6));
    let (arm, thick) = (0.8 * up, 0.27 * up);
    let (half_s, half_t) = (arm / across / 2.0, arm / up / 2.0);
    let (bar_s, bar_t) = (thick / across / 2.0, thick / up / 2.0);
    vec![
        Patch::new(
            [0.5 - bar_s, 0.5 - half_t, 0.5 + bar_s, 0.5 + half_t],
            swatch::RED,
        ),
        Patch::new(
            [0.5 - half_s, 0.5 - bar_t, 0.5 + half_s, 0.5 + bar_t],
            swatch::RED,
        ),
    ]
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
    let mut pieces = vec![
        tapered_piece(
            cx,
            [0.16, 0.84],
            [0.20, 0.34],
            [0.01, 0.97],
            [0.0; 4],
            swatch::BLACK,
        ),
        tank(
            &[[0.0, 0.65], [0.035, 1.0], [0.565, 1.0], [0.60, 0.65]],
            1.0,
            cx.trim,
        ),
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
    for z in [0.13, 0.25, 0.85] {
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
    if cx.has(Feature::Hazard) {
        pieces.push(hazard_marks(cx));
    }
    pieces.push(lamps_at(cx, [0.27, 0.34], 0.02));
    pieces
}

/// The orange line and the fire diamond (white rim, red field, three-tongue flame) on each side
/// of the tank, each layer a hair proud of the one under it.
fn hazard_marks(cx: &Cx) -> Model {
    let [width, height, length] = cx.b.size();
    let mut model = Model::new();
    for (side, out) in [(0.962, 1.0f32), (0.038, -1.0)] {
        // `s` metres along the length and `t` metres up from the diamond's centre.
        let at = |s: f32, t: f32, layer: f32| {
            cx.pt(
                side + out * layer * 0.006 / width,
                0.60 + t / height,
                0.30 + s / length,
            )
        };
        let mut plate = |points: &[[f32; 2]], layer: f32, colour: Colour| {
            let ring: Vec<[f32; 3]> = points.iter().map(|&[s, t]| at(s, t, layer)).collect();
            model.add(facing(&ring, [out, 0.0, 0.0]), colour, Look::Flat);
        };
        let line = |from: f32, to: f32| {
            let (s0, s1) = ((from - 0.30) * length, (to - 0.30) * length);
            let (t0, t1) = (-0.028 * height, 0.028 * height);
            [[s0, t0], [s1, t0], [s1, t1], [s0, t1]]
        };
        plate(&line(0.04, 0.56), 0.0, swatch::SIGNAL_ORANGE);
        let d = 0.20 * height;
        let diamond = |r: f32| [[0.0, -r], [r, 0.0], [0.0, r], [-r, 0.0]];
        plate(&diamond(d), 1.0, swatch::WHITE);
        plate(&diamond(0.82 * d), 2.0, cx.paint);
        let u = d / 0.20;
        let tongue = |points: [[f32; 2]; 3]| points.map(|[s, t]| [s * u, t * u]);
        plate(
            &[
                [-0.050 * u, -0.090 * u],
                [0.050 * u, -0.090 * u],
                [0.075 * u, -0.030 * u],
                [-0.075 * u, -0.030 * u],
            ],
            3.0,
            swatch::YELLOW,
        );
        for points in [
            [[-0.075, -0.030], [-0.020, -0.030], [-0.065, 0.050]],
            [[-0.042, -0.030], [0.042, -0.030], [0.004, 0.105]],
            [[0.020, -0.030], [0.075, -0.030], [0.062, 0.062]],
        ] {
            plate(&tongue(points), 3.0, swatch::YELLOW);
        }
    }
    model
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
            pieces.push(box_piece(
                cx,
                x,
                [0.42, 0.84],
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
    for x in [0.30, 0.70] {
        pieces.push(night_box_piece(
            cx,
            [x - 0.04, x + 0.04],
            [0.355, 0.425],
            [0.975, 1.0],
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
    let chassis_z = if lowboy { [0.68, 0.98] } else { [0.02, 0.98] };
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
        vec![0.11, 0.24, 0.78]
    } else if cx.has(Feature::Mixer) {
        vec![0.18, 0.32, 0.78]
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
            [0.04, 0.66],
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
        for x in [[0.06, 0.12], [0.88, 0.94]] {
            pieces.push(box_piece(
                cx,
                x,
                [0.28, 0.40],
                [0.06, 0.66],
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
                for (y0, z0, y1, z1) in [
                    (0.18, z - 0.07, 0.32, z - 0.05),
                    (0.32, z - 0.05, 0.42, z),
                    (0.42, z, 0.32, z + 0.05),
                    (0.32, z + 0.05, 0.18, z + 0.07),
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
            [0.10, 0.90],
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
        if cx.has(Feature::SlopedRoof) {
            pieces.push(body(
                cx.at([0.07, 0.93], [0.23, 0.87], [0.06, 0.68]),
                &[
                    Section {
                        at: 0.0,
                        y0: 0.0,
                        belt: 0.48,
                        y1: 0.58,
                        bottom: 0.92,
                        shoulder: 0.92,
                        top: 0.80,
                    },
                    Section {
                        at: 0.18,
                        y0: 0.0,
                        belt: 0.48,
                        y1: 0.82,
                        bottom: 0.92,
                        shoulder: 0.92,
                        top: 0.80,
                    },
                    Section {
                        at: 1.0,
                        y0: 0.0,
                        belt: 0.48,
                        y1: 0.82,
                        bottom: 0.92,
                        shoulder: 0.92,
                        top: 0.80,
                    },
                ],
                cx.paint,
            ));
            pieces.push(box_piece(
                cx,
                [0.28, 0.72],
                [0.42, 0.60],
                [0.05, 0.067],
                cx.paint.darker(0.45),
            ));
            pieces.push(rod_piece(
                cx,
                [0.07, 0.45, 0.67],
                [0.07, 0.84, 0.67],
                0.014,
                6,
                swatch::GREY,
            ));
        } else {
            pieces.push(box_piece(
                cx,
                [0.07, 0.93],
                [0.23, 0.87],
                [0.06, 0.68],
                cx.paint,
            ));
        }
        if !cx.has(Feature::SlopedRoof) {
            pieces.push(box_piece(
                cx,
                [0.44, 0.56],
                [0.30, 0.80],
                [0.02, 0.06],
                cx.paint.darker(0.15),
            ));
        }
        if cx.has(Feature::Mark) {
            let panel_box = cx.at([0.06, 0.94], [0.34, 0.73], [0.20, 0.53]);
            for face in [BoxFace::E, BoxFace::W] {
                let frame = panel_box.face_frame(face);
                pieces.push(bands::paint(&frame, swatch::WHITE, &red_cross(&panel_box)));
            }
        }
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
    let tail_lamp_height = if cx.has(Feature::Lowboy) {
        [0.18, 0.26]
    } else {
        [0.24, 0.35]
    };
    pieces.push(lamps_at(cx, tail_lamp_height, tail_edge));
    pieces
}

/// A tractor cab with a visibly separate box trailer and its own rear axles.
pub(super) fn semi(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.12, 0.88], [0.12, 0.22], [0.06, 0.98], swatch::BLACK),
        box_piece(cx, [0.12, 0.88], [0.22, 0.30], [0.05, 0.73], swatch::BLACK),
        box_piece(cx, [0.07, 0.93], [0.30, 0.90], [0.05, 0.73], cx.trim),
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
    pieces.push(box_piece(
        cx,
        [0.04, 0.96],
        [0.30, 0.33],
        [0.08, 0.70],
        cx.trim.darker(0.10),
    ));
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
    pieces.push(body(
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
    ));
    pieces.push(cab(
        cx.at([0.12, 0.88], [0.70, 0.94], [0.44, 0.74]),
        0.30,
        paint,
        swatch::GLASS,
    ));

    // Three broken, stepped flashes on each side avoid a continuous copy stripe.
    let mut rng = cx.rng.clone();
    let mut flashes = Model::new();
    for z0 in [0.12, 0.44, 0.76] {
        let up_first = rng.chance(0.5);
        let low = [0.58, 0.62];
        let high = [0.64, 0.68];
        for x in [[0.06, 0.09], [0.91, 0.94]] {
            let (first, second) = if up_first { (low, high) } else { (high, low) };
            flashes.add(
                Solid::box_(cx.at(x, first, [z0, z0 + 0.05])),
                trim,
                Look::Flat,
            );
            flashes.add(
                Solid::box_(cx.at(x, second, [z0 + 0.05, z0 + 0.10])),
                trim,
                Look::Flat,
            );
        }
    }
    pieces.push(flashes);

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
