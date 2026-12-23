//! Utility, tow, semi, and monster-truck kinds of the vehicle recipe.

use super::{Cx, Feature, box_piece, lamps_at, night_box_piece, rod_piece, tapered_piece};
use crate::parts::bands::{self, Patch};
use crate::parts::body::{Section, body, cab};
use crate::parts::paint::Paint;
use crate::parts::wheel::{Wheel, axle, wheel};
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

/// A utility truck with a cab and one of its supported cargo bodies.
pub(super) fn truck(cx: &Cx) -> Vec<Model> {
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
        pieces.push(box_piece(
            cx,
            [0.07, 0.93],
            [0.23, 0.87],
            [0.06, 0.68],
            cx.paint,
        ));
        pieces.push(box_piece(
            cx,
            [0.44, 0.56],
            [0.30, 0.80],
            [0.02, 0.06],
            cx.paint.darker(0.15),
        ));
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
    } else if cx.has(Feature::Flatbed) || cx.has(Feature::Crates) || cx.has(Feature::Canvas) {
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

/// One cross-section of the utility truck's lofted bodies.
const fn section(at: f32, y0: f32, belt: f32, y1: f32, widths: [f32; 3]) -> Section {
    Section {
        at,
        y0,
        belt,
        y1,
        bottom: widths[0],
        shoulder: widths[1],
        top: widths[2],
    }
}

/// A flat polygon on the utility truck, through share points, facing `out`.
fn decal(cx: &Cx, points: &[[f32; 3]], out: [f32; 3], colour: Colour) -> Model {
    let ring: Vec<[f32; 3]> = points.iter().map(|&[x, y, z]| cx.pt(x, y, z)).collect();
    let mut model = Model::new();
    model.add(facing(&ring, out), colour, Look::Flat);
    model
}

/// A long-bonnet truck: a cream cab, a faceted cargo body whose peak overhangs it, olive guards,
/// bumper and skirts, and big wheels.
pub(super) fn utility_truck(cx: &Cx) -> Vec<Model> {
    let paint = cx.paint;
    let trim = cx.trim;
    let cream = swatch::SAND;
    let mut pieces = vec![
        box_piece(cx, [0.14, 0.86], [0.15, 0.27], [0.02, 0.95], swatch::BLACK),
        body(
            cx.b,
            &[
                section(0.02, 0.27, 0.60, 0.84, [0.80, 0.92, 0.62]),
                section(0.46, 0.27, 0.64, 0.97, [0.80, 0.96, 0.66]),
                section(0.53, 0.74, 0.84, 1.0, [0.84, 0.94, 0.66]),
                section(0.70, 0.80, 0.85, 0.93, [0.70, 0.76, 0.56]),
            ],
            paint,
        ),
        tapered_piece(
            cx,
            [0.10, 0.90],
            [0.25, 0.73],
            [0.46, 0.76],
            [0.06, 0.06, 0.0, 0.30],
            cream,
        ),
        body(
            cx.b,
            &[
                section(0.70, 0.25, 0.42, 0.53, [0.76, 0.80, 0.60]),
                section(0.965, 0.25, 0.38, 0.44, [0.62, 0.66, 0.46]),
            ],
            cream,
        ),
    ];
    let radius = 0.18 * cx.b.height();
    let tyre = Wheel {
        radius,
        width: 0.16 * cx.b.width(),
        hub: 0.42,
        sides: 8,
    };
    for z in [0.20, 0.80] {
        for (x, outer) in [(0.10, Side::W), (0.90, Side::E)] {
            pieces.push(wheel(
                cx.pt(x, 0.18, z),
                tyre,
                outer,
                swatch::TYRE,
                swatch::CHROME,
            ));
        }
    }
    pieces.push(decal(
        cx,
        &[
            [0.18, 0.50, 0.7145],
            [0.82, 0.50, 0.7145],
            [0.80, 0.69, 0.6795],
            [0.20, 0.69, 0.6795],
        ],
        [0.0, 0.0, 1.0],
        swatch::GLASS,
    ));
    let side_x = |y: f32| 0.096 + 0.10 * (y - 0.25);
    for (mirrored, out) in [(false, [-1.0, 0.0, 0.0]), (true, [1.0, 0.0, 0.0])] {
        let pane = [[0.48, 0.54], [0.48, 0.68], [0.68, 0.655], [0.68, 0.54]]
            .map(|[y, z]| [if mirrored { 1.0 - side_x(y) } else { side_x(y) }, y, z]);
        pieces.push(decal(cx, &pane, out, swatch::GLASS));
    }
    pieces.push(decal(
        cx,
        &[
            [0.27, 0.28, 0.968],
            [0.73, 0.28, 0.968],
            [0.70, 0.41, 0.968],
            [0.30, 0.41, 0.968],
        ],
        [0.0, 0.0, 1.0],
        swatch::BLACK,
    ));
    for x in [[0.0, 0.20], [0.80, 1.0]] {
        for c in [0.20, 0.80] {
            pieces.push(guard(cx, x, c, trim));
        }
    }
    pieces.push(tapered_piece(
        cx,
        [0.04, 0.96],
        [0.17, 0.26],
        [0.93, 1.0],
        [0.05, 0.05, 0.0, 0.3],
        trim,
    ));
    pieces.push(tapered_piece(
        cx,
        [0.05, 0.95],
        [0.20, 0.31],
        [0.36, 0.64],
        [0.06, 0.06, 0.0, 0.0],
        trim,
    ));
    pieces.push(decal(
        cx,
        &[
            [0.24, 0.33, 0.0185],
            [0.76, 0.33, 0.0185],
            [0.80, 0.60, 0.0185],
            [0.70, 0.76, 0.0185],
            [0.30, 0.76, 0.0185],
            [0.20, 0.60, 0.0185],
        ],
        [0.0, 0.0, -1.0],
        paint.darker(0.30),
    ));
    for x in [[0.17, 0.27], [0.73, 0.83]] {
        pieces.push(night_box_piece(
            cx,
            x,
            [0.30, 0.38],
            [0.95, 0.985],
            swatch::WHITE,
        ));
        pieces.push(box_piece(cx, x, [0.29, 0.34], [0.0, 0.03], swatch::RED));
    }
    pieces
}

/// A faceted mudguard over the wheel at length share `c`, spanning the width shares `x`.
fn guard(cx: &Cx, x: [f32; 2], c: f32, colour: Colour) -> Model {
    let outline = [
        (c - 0.17, 0.29),
        (c - 0.10, 0.42),
        (c + 0.10, 0.42),
        (c + 0.17, 0.29),
        (c + 0.13, 0.29),
        (c + 0.08, 0.375),
        (c - 0.08, 0.375),
        (c - 0.13, 0.29),
    ];
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&(z, y)| {
            let p = cx.pt(0.0, y, z);
            [p[1], p[2]]
        })
        .collect();
    let span = cx.pt(x[0], 0.0, 0.0)[0]..cx.pt(x[1], 0.0, 0.0)[0];
    let mut model = Model::new();
    if let Ok(solid) = Profile::poly(&points)
        .map_err(|_| ())
        .and_then(|p| Solid::extrude(&p, Axis::X, span, Caps::Both).map_err(|_| ()))
    {
        model.add(solid, colour, Look::Flat);
    }
    model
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
