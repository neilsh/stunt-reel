//! Vans, utility vehicles and farm equipment in the vehicle recipe.

use super::{Cx, Feature, Kind, box_piece, lamps_at, night_box_piece, rod_piece, tapered_piece};
use crate::parts::body::{self, Section};
use crate::parts::paint::Paint;
use crate::parts::wheel::{axle, track_run};
use crate::prelude::*;
use crate::solid::Solid;
use crate::space::Side;

/// Builds a kind assigned to this module.
pub(super) fn build(kind: Kind, cx: &Cx) -> Vec<Model> {
    match kind {
        Kind::Van => van(cx),
        Kind::StepVan => step_van(cx),
        Kind::Motorhome => motorhome(cx),
        Kind::Jeep => jeep(cx),
        Kind::FoodTruck => food_truck(cx),
        Kind::Pickup => pickup(cx),
        Kind::Bus => bus(cx),
        Kind::Combine => combine(cx),
        Kind::Backhoe => backhoe(cx),
        Kind::Tractor => tractor(cx),
        Kind::Dozer => dozer(cx),
        _ => Vec::new(),
    }
}

/// Two axles with tyre radius and width as shares of the box height and width.
fn wheels(cx: &Cx, z: &[f32], radius: f32, width: f32) -> Vec<Model> {
    let wheel = cx.wheel(radius, width, 0.42);
    z.iter()
        .map(|at| axle(cx.b, *at, wheel, swatch::TYRE, swatch::CHROME))
        .collect()
}

/// Side window panes along the body, inset from both ends of the supplied span.
fn side_windows(cx: &Cx, z: [f32; 2], y: [f32; 2], count: u8) -> Model {
    side_windows_at(cx, [[0.065, 0.075], [0.925, 0.935]], z, y, count)
}

/// Side window panes placed against the supplied body sides.
fn side_windows_at(cx: &Cx, x: [[f32; 2]; 2], z: [f32; 2], y: [f32; 2], count: u8) -> Model {
    let mut out = Model::new();
    let pitch = (z[1] - z[0]) / f32::from(count.max(1));
    for i in 0..count {
        let a = z[0] + pitch * (f32::from(i) + 0.12);
        let b = z[0] + pitch * (f32::from(i) + 0.82);
        for side in x {
            out.push(box_piece(cx, side, y, [a, b], swatch::GLASS));
        }
    }
    out
}

/// A thin painted band along both sides of a vehicle.
fn side_band(cx: &Cx, y: [f32; 2], z: [f32; 2], ink: Colour) -> Model {
    side_band_at(cx, [[0.065, 0.075], [0.925, 0.935]], y, z, ink)
}

/// A thin painted band along supplied body sides.
fn side_band_at(cx: &Cx, x: [[f32; 2]; 2], y: [f32; 2], z: [f32; 2], ink: Colour) -> Model {
    let mut out = Model::new();
    for side in x {
        out.push(box_piece(cx, side, y, z, ink));
    }
    out
}

/// Three shallow roof vents on a service van.
fn roof_vents(cx: &Cx, x: [f32; 2]) -> Model {
    let mut out = Model::new();
    for z in [[0.24, 0.32], [0.42, 0.50], [0.60, 0.68]] {
        out.push(box_piece(cx, x, [0.85, 0.89], z, swatch::GREY));
    }
    out
}

/// Front and rear lamps in two supplied side ranges.
fn lamps_at_x(cx: &Cx, x: [[f32; 2]; 2], y: [f32; 2], tail: f32) -> Model {
    let mut out = Model::new();
    for side in x {
        out.push(night_box_piece(cx, side, y, [0.96, 1.0], swatch::WHITE));
        out.push(box_piece(
            cx,
            side,
            y,
            [tail - 0.018, tail + 0.002],
            swatch::RED,
        ));
    }
    out
}

/// A short-nose van with cargo panels or a passenger-window row.
fn van(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.07, 0.93], [0.26, 0.86], [0.08, 0.71], cx.paint),
        body::cab(
            cx.at([0.07, 0.93], [0.24, 0.86], [0.71, 0.99]),
            0.30,
            cx.paint,
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            [0.09, 0.91],
            [0.22, 0.48],
            [0.84, 1.0],
            [0.0, 0.0, 0.0, 0.18],
            cx.paint,
        ),
    ];
    pieces.extend(wheels(cx, &[0.19, 0.79], 0.18, 0.16));
    if cx.has(Feature::Windows) {
        pieces.push(side_windows(cx, [0.13, 0.70], [0.53, 0.72], 4));
    }
    if cx.has(Feature::Stripes) {
        // Same-kind stripe vans use their row seed to separate their side profiles.
        let y = if cx.has(Feature::PostalEmblem) {
            [0.45, 0.48]
        } else if cx.seed & 1 == 0 {
            [0.39, 0.45]
        } else {
            [0.48, 0.54]
        };
        pieces.push(side_band(cx, y, [0.12, 0.75], cx.trim));
    }
    cx.shine(&mut pieces, &[cx.paint, cx.trim], swatch::GLASS);
    if cx.has(Feature::PostalEmblem) {
        // The envelope mark is generic; the narrow stripe leaves space around it.
        for (side, x) in [([0.065, 0.075], 0.065), ([0.925, 0.935], 0.935)] {
            pieces.push(box_piece(
                cx,
                side,
                [0.54, 0.69],
                [0.36, 0.52],
                Paint::Navy.colour(),
            ));
            pieces.push(rod_piece(
                cx,
                [x, 0.65, 0.38],
                [x, 0.59, 0.44],
                0.008,
                5,
                swatch::WHITE,
            ));
            pieces.push(rod_piece(
                cx,
                [x, 0.59, 0.44],
                [x, 0.65, 0.50],
                0.008,
                5,
                swatch::WHITE,
            ));
            pieces.push(rod_piece(
                cx,
                [x, 0.65, 0.38],
                [x, 0.65, 0.50],
                0.006,
                5,
                swatch::WHITE,
            ));
            // Cab-door break and hood edge make the cab distinct from the cargo body.
            pieces.push(rod_piece(
                cx,
                [x, 0.30, 0.73],
                [x, 0.61, 0.73],
                0.005,
                5,
                swatch::NAVY_GREY,
            ));
        }
        pieces.push(rod_piece(
            cx,
            [0.12, 0.29, 0.84],
            [0.88, 0.29, 0.84],
            0.005,
            6,
            swatch::NAVY_GREY,
        ));
    }
    if cx.light_bar {
        if cx.has_trim {
            let bands = pieces.len();
            pieces.push(side_band(cx, [0.20, 0.54], [0.068, 0.97], cx.trim));
            // A white cab door breaks the wide black band, like a police van's.
            pieces.push(side_band_at(
                cx,
                [[0.055, 0.075], [0.925, 0.945]],
                [0.24, 0.62],
                [0.74, 0.90],
                Paint::White.colour(),
            ));
            let slate = Paint::Slate.colour();
            // Wider than the body sides (x 0.07 and 0.93), so the band stands proud.
            pieces.push(box_piece(
                cx,
                [0.058, 0.942],
                [0.845, 0.875],
                [0.068, 0.92],
                slate,
            ));
            pieces.push(box_piece(
                cx,
                [0.09, 0.91],
                [0.54, 0.58],
                [0.84, 1.0],
                slate,
            ));
            pieces.push(box_piece(
                cx,
                [0.08, 0.92],
                [0.36, 0.54],
                [0.97, 1.0],
                cx.trim,
            ));
            // The band, doors and roof plates are paint too; the beacon after them is not.
            if let Some(added) = pieces.get_mut(bands..) {
                cx.shine(added, &[cx.paint, cx.trim, slate], swatch::GLASS);
            }
        }
        pieces.push(box_piece(
            cx,
            [0.37, 0.63],
            [0.88, 0.95],
            [0.78, 0.86],
            swatch::RED,
        ));
        pieces.push(box_piece(
            cx,
            [0.25, 0.37],
            [0.86, 0.92],
            [0.78, 0.86],
            Paint::Ochre.colour(),
        ));
        pieces.push(box_piece(
            cx,
            [0.63, 0.75],
            [0.86, 0.92],
            [0.78, 0.86],
            Paint::Ochre.colour(),
        ));
    }
    let lamp_height = if cx.light_bar {
        [0.24, 0.34]
    } else {
        [0.28, 0.39]
    };
    pieces.push(lamps_at(cx, lamp_height, 0.08));
    pieces
}

/// A high delivery body with a short sloped cab and broken roof marks.
fn step_van(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        body::body(
            cx.at([0.0, 1.0], [0.22, 0.96], [0.14, 0.805]),
            &[
                Section {
                    at: 0.0,
                    y0: 0.04,
                    belt: 0.42,
                    y1: 0.91,
                    bottom: 0.86,
                    shoulder: 0.90,
                    top: 0.84,
                },
                Section {
                    at: 1.0,
                    y0: 0.04,
                    belt: 0.42,
                    y1: 0.91,
                    bottom: 0.86,
                    shoulder: 0.90,
                    top: 0.84,
                },
            ],
            cx.paint,
        ),
        body::cab(
            cx.at([0.08, 0.92], [0.20, 0.72], [0.76, 1.0]),
            0.22,
            cx.paint,
            swatch::GLASS,
        ),
    ];
    if cx.has(Feature::RoofMark) {
        for z in [[0.22, 0.29], [0.41, 0.48], [0.60, 0.67]] {
            pieces.push(box_piece(cx, [0.40, 0.60], [0.89, 0.91], z, cx.trim));
        }
    }
    pieces.push(box_piece(
        cx,
        [0.12, 0.88],
        [0.14, 0.23],
        [0.15, 0.84],
        swatch::BLACK,
    ));
    pieces.push(box_piece(
        cx,
        [0.22, 0.78],
        [0.22, 0.41],
        [0.15, 0.84],
        swatch::BLACK,
    ));
    pieces.extend(wheels(cx, &[0.30, 0.80], 0.16, 0.15));
    cx.shine(&mut pieces, &[cx.paint, cx.trim], swatch::GLASS);
    pieces.push(lamps_at(cx, [0.25, 0.36], 0.14));
    pieces
}

/// A coach-bodied motorhome with side windows, a door and a painted belt stripe.
fn motorhome(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.06, 0.94], [0.22, 0.89], [0.05, 0.84], cx.paint),
        body::cab(
            cx.at([0.08, 0.92], [0.22, 0.84], [0.78, 1.0]),
            0.36,
            cx.paint,
            swatch::GLASS,
        ),
    ];
    pieces.extend(wheels(cx, &[0.16, 0.82], 0.17, 0.15));
    let sides = [[0.055, 0.08], [0.92, 0.945]];
    pieces.push(side_windows_at(cx, sides, [0.12, 0.32], [0.52, 0.73], 1));
    pieces.push(side_windows_at(cx, sides, [0.52, 0.72], [0.52, 0.73], 1));
    if cx.has(Feature::Stripes) {
        pieces.push(side_band_at(cx, sides, [0.42, 0.47], [0.08, 0.32], cx.trim));
        pieces.push(side_band_at(cx, sides, [0.42, 0.47], [0.50, 0.73], cx.trim));
    }
    for (frame, panel, handle) in [
        ([0.055, 0.08], [0.052, 0.077], [0.047, 0.072]),
        ([0.92, 0.945], [0.923, 0.948], [0.928, 0.953]),
    ] {
        pieces.push(box_piece(
            cx,
            frame,
            [0.23, 0.75],
            [0.34, 0.49],
            swatch::GREY,
        ));
        pieces.push(box_piece(cx, panel, [0.26, 0.55], [0.36, 0.47], cx.paint));
        pieces.push(box_piece(
            cx,
            panel,
            [0.56, 0.72],
            [0.36, 0.47],
            swatch::GLASS,
        ));
        pieces.push(box_piece(
            cx,
            handle,
            [0.38, 0.43],
            [0.445, 0.46],
            swatch::BLACK,
        ));
    }
    cx.shine(&mut pieces, &[cx.paint, cx.trim], swatch::GLASS);
    pieces.push(lamps_at(cx, [0.25, 0.36], 0.05));
    pieces
}

/// An open jeep with separate bonnet, upright screen frame and a rear spare.
fn jeep(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.10, 0.90], [0.22, 0.44], [0.08, 0.98], cx.paint),
        tapered_piece(
            cx,
            [0.10, 0.90],
            [0.35, 0.55],
            [0.72, 1.0],
            [0.0, 0.0, 0.0, 0.18],
            cx.paint,
        ),
        box_piece(
            cx,
            [0.12, 0.88],
            [0.32, 0.66],
            [0.16, 0.52],
            cx.paint.darker(0.12),
        ),
    ];
    pieces.extend(wheels(cx, &[0.20, 0.80], 0.18, 0.16));
    pieces.push(box_piece(
        cx,
        [0.14, 0.86],
        [0.48, 0.82],
        [0.70, 0.72],
        swatch::GLASS,
    ));
    for x in [0.14, 0.86] {
        pieces.push(rod_piece(
            cx,
            [x, 0.46, 0.70],
            [x, 0.86, 0.72],
            0.018,
            6,
            swatch::BLACK,
        ));
    }
    pieces.push(rod_piece(
        cx,
        [0.14, 0.86, 0.72],
        [0.86, 0.86, 0.72],
        0.018,
        6,
        swatch::BLACK,
    ));
    pieces.push(rod_piece(
        cx,
        [0.50, 0.43, 0.0],
        [0.50, 0.43, 0.10],
        0.08,
        8,
        swatch::TYRE,
    ));
    pieces.push(rod_piece(
        cx,
        [0.50, 0.43, 0.10],
        [0.50, 0.43, 0.18],
        0.014,
        6,
        swatch::GREY,
    ));
    pieces.push(lamps_at(cx, [0.28, 0.39], 0.08));
    pieces
}

/// A short-nosed service truck with a flush hatch, or a raised awning over a dark opening.
fn food_truck(cx: &Cx) -> Vec<Model> {
    let open = cx.has(Feature::Open);
    let body_x = if open { [0.33, 1.0] } else { [0.12, 0.88] };
    let body_width = body_x[1] - body_x[0];
    let cab_x = [body_x[0] + 0.01, body_x[1] - 0.01];
    let wheel_x = body_x;
    let wheel_width = if open { 0.10 } else { 0.15 };
    let lamp_x = [
        [body_x[0] + 0.07, body_x[0] + 0.17],
        [body_x[1] - 0.17, body_x[1] - 0.07],
    ];
    let vent_x = [body_x[0] + body_width * 0.40, body_x[0] + body_width * 0.60];
    let mut pieces = vec![
        box_piece(cx, body_x, [0.27, 0.86], [0.12, 0.73], cx.paint),
        body::cab(
            cx.at(cab_x, [0.23, 0.68], [0.73, 0.90]),
            0.22,
            cx.paint,
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            body_x,
            [0.27, 0.48],
            [0.84, 1.0],
            [0.0, 0.0, 0.0, 0.16],
            cx.paint,
        ),
    ];
    if open {
        let wall_x = body_x[0];
        pieces.push(box_piece(
            cx,
            [wall_x - 0.006, wall_x + 0.014],
            [0.46, 0.70],
            [0.30, 0.70],
            swatch::BLACK,
        ));
        pieces.push(box_piece(
            cx,
            [0.0, wall_x],
            [0.44, 0.47],
            [0.28, 0.72],
            swatch::CHROME,
        ));
        let pitch = 10.0f32.to_radians().tan();
        let bounds = cx.at([0.0, wall_x], [0.70, 0.72], [0.28, 0.72]);
        let hinge_x = bounds.max()[0];
        let drop = (hinge_x - bounds.min()[0]) * pitch / cx.b.height();
        let mut awning = Model::new();
        awning.add(
            Solid::box_(bounds).map(|mut point| {
                point[1] -= (hinge_x - point[0]) * pitch;
                point
            }),
            cx.paint,
            Look::Flat,
        );
        pieces.push(awning);
        for z in [0.31, 0.67] {
            pieces.push(rod_piece(
                cx,
                [wall_x + 0.005, 0.54, z],
                [0.018, 0.71 - drop, z],
                0.012,
                6,
                swatch::GREY,
            ));
        }
        pieces.push(box_piece(
            cx,
            [wall_x - 0.006, wall_x + 0.014],
            [0.52, 0.64],
            [0.15, 0.26],
            cx.trim,
        ));
    } else {
        pieces.push(box_piece(
            cx,
            [body_x[0] - 0.015, body_x[0] + 0.006],
            [0.48, 0.68],
            [0.30, 0.70],
            cx.paint.darker(0.15),
        ));
        let hatch_frame_x = [body_x[0] - 0.018, body_x[0] + 0.009];
        for (y, z) in [
            ([0.47, 0.49], [0.28, 0.72]),
            ([0.68, 0.70], [0.28, 0.72]),
            ([0.49, 0.68], [0.28, 0.30]),
            ([0.49, 0.68], [0.70, 0.72]),
        ] {
            pieces.push(box_piece(cx, hatch_frame_x, y, z, swatch::GREY));
        }
        pieces.push(box_piece(
            cx,
            [body_x[0] - 0.020, body_x[0] + 0.009],
            [0.49, 0.53],
            [0.46, 0.54],
            swatch::GREY,
        ));
        pieces.push(box_piece(
            cx,
            [body_x[0] - 0.03, body_x[0] + 0.005],
            [0.44, 0.47],
            [0.28, 0.72],
            swatch::BLACK,
        ));
    }
    pieces.push(roof_vents(cx, vent_x));
    let wheel = cx.wheel(0.17, wheel_width, 0.42);
    let axle_box = cx.at(wheel_x, [0.0, 1.0], [0.0, 1.0]);
    for z in [0.22, 0.80] {
        pieces.push(axle(axle_box, z, wheel, swatch::TYRE, swatch::CHROME));
    }
    // The trim is only the black of the service openings.
    cx.shine(&mut pieces, &[cx.paint], swatch::GLASS);
    pieces.push(lamps_at_x(cx, lamp_x, [0.28, 0.39], 0.12));
    pieces
}

/// A pickup with a short cab and open bed, optionally carrying plants or a flat deck.
fn pickup(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        // Inset from the cab sides (x 0.08 and 0.92), so no face shares their plane.
        box_piece(
            cx,
            [0.095, 0.905],
            [0.19, 0.30],
            [0.05, 0.98],
            swatch::BLACK,
        ),
        body::cab(
            cx.at([0.08, 0.92], [0.28, 0.78], [0.48, 0.80]),
            0.30,
            cx.paint,
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            [0.09, 0.91],
            [0.24, 0.52],
            [0.72, 1.0],
            [0.0, 0.0, 0.0, 0.18],
            cx.paint,
        ),
    ];
    pieces.extend(wheels(cx, &[0.19, 0.80], 0.18, 0.16));
    if cx.has(Feature::Flatbed) {
        pieces.push(box_piece(
            cx,
            [0.04, 0.96],
            [0.30, 0.36],
            [0.12, 0.48],
            cx.paint.darker(0.10),
        ));
    } else {
        pieces.push(box_piece(
            cx,
            [0.17, 0.83],
            [0.30, 0.48],
            [0.15, 0.48],
            cx.paint.darker(0.10),
        ));
        pieces.push(box_piece(
            cx,
            [0.06, 0.17],
            [0.34, 0.52],
            [0.15, 0.48],
            cx.paint,
        ));
        pieces.push(box_piece(
            cx,
            [0.83, 0.94],
            [0.34, 0.52],
            [0.15, 0.48],
            cx.paint,
        ));
        pieces.push(box_piece(
            cx,
            [0.06, 0.94],
            [0.30, 0.52],
            [0.08, 0.15],
            cx.paint,
        ));
        if cx.has(Feature::Plants) {
            for (z, h) in [(0.18, 0.64), (0.28, 0.70), (0.38, 0.62)] {
                let mut plant = Model::new();
                plant.add(
                    crate::solid::ball(BallTier::Ico).fit_box(cx.at(
                        [0.28, 0.72],
                        [0.42, h],
                        [z, z + 0.08],
                    )),
                    swatch::FOLIAGE,
                    Look::Flat,
                );
                pieces.push(plant);
            }
        }
    }
    if cx.has(Feature::Jib) {
        pieces.push(rod_piece(
            cx,
            [0.50, 0.36, 0.44],
            [0.50, 0.74, 0.44],
            0.025,
            8,
            swatch::GREY,
        ));
        pieces.push(rod_piece(
            cx,
            [0.50, 0.74, 0.44],
            [0.50, 0.48, 0.16],
            0.03,
            8,
            swatch::GREY,
        ));
    }
    cx.shine(&mut pieces, &[cx.paint], swatch::GLASS);
    if cx.light_bar {
        pieces.push(box_piece(
            cx,
            [0.40, 0.60],
            [0.80, 0.88],
            [0.60, 0.66],
            swatch::RED,
        ));
        pieces.push(box_piece(
            cx,
            [0.32, 0.40],
            [0.78, 0.82],
            [0.60, 0.66],
            Paint::Ochre.colour(),
        ));
        pieces.push(box_piece(
            cx,
            [0.60, 0.68],
            [0.78, 0.82],
            [0.60, 0.66],
            Paint::Ochre.colour(),
        ));
    }
    let (tail_y, tail_z) = if cx.has(Feature::Jib) {
        ([0.22, 0.28], [0.04, 0.08])
    } else if cx.has(Feature::Flatbed) {
        ([0.28, 0.32], [0.08, 0.12])
    } else {
        ([0.28, 0.32], [0.04, 0.08])
    };
    let mut lamps = Model::new();
    for x in [[0.16, 0.30], [0.70, 0.84]] {
        lamps.push(night_box_piece(
            cx,
            x,
            [0.25, 0.36],
            [0.96, 1.0],
            swatch::WHITE,
        ));
        lamps.push(box_piece(cx, x, tail_y, tail_z, swatch::RED));
    }
    pieces.push(lamps);
    pieces
}

/// A long school bus with a projecting hood, repeated windows and black rub rails.
fn bus(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.07, 0.93], [0.18, 0.88], [0.10, 0.785], cx.paint),
        body::cab(
            cx.at([0.08, 0.92], [0.22, 0.76], [0.778, 0.90]),
            0.26,
            cx.paint,
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            [0.07, 0.93],
            [0.18, 0.43],
            [0.88, 1.0],
            [0.0, 0.0, 0.0, 0.17],
            cx.paint,
        ),
    ];
    pieces.extend(wheels(cx, &[0.17, 0.82], 0.18, 0.16));
    pieces.push(side_windows(cx, [0.12, 0.725], [0.52, 0.75], 6));
    for y in [[0.42, 0.46], [0.30, 0.33]] {
        // The right-side passenger door interrupts both rub rails.
        pieces.push(box_piece(cx, [0.065, 0.075], y, [0.10, 0.72], cx.trim));
        pieces.push(box_piece(cx, [0.065, 0.075], y, [0.78, 0.785], cx.trim));
        pieces.push(box_piece(cx, [0.925, 0.935], y, [0.10, 0.785], cx.trim));
    }
    // Keep a single inset passenger door on the right (-x) side.
    pieces.push(box_piece(
        cx,
        [0.062, 0.078],
        [0.27, 0.75],
        [0.72, 0.78],
        cx.trim,
    ));
    pieces.push(box_piece(
        cx,
        [0.058, 0.062],
        [0.29, 0.72],
        [0.728, 0.772],
        cx.paint,
    ));
    pieces.push(box_piece(
        cx,
        [0.056, 0.058],
        [0.52, 0.70],
        [0.728, 0.772],
        swatch::GLASS,
    ));
    pieces.push(box_piece(
        cx,
        [0.054, 0.058],
        [0.40, 0.43],
        [0.748, 0.765],
        cx.trim,
    ));
    // The trim is the rubber rub rails.
    cx.shine(&mut pieces, &[cx.paint], swatch::GLASS);
    pieces.push(lamps_at(cx, [0.25, 0.36], 0.10));
    pieces
}

/// A farm tractor with a narrow hood, large rear wheels and an exhaust stack.
pub(super) fn tractor(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.10, 0.90], [0.20, 0.30], [0.06, 0.98], swatch::BLACK),
        tapered_piece(
            cx,
            [0.20, 0.80],
            [0.28, 0.62],
            [0.52, 0.99],
            [0.02, 0.02, 0.0, 0.14],
            cx.paint,
        ),
        box_piece(
            cx,
            [0.36, 0.64],
            [0.60, 0.66],
            [0.34, 0.48],
            cx.paint.darker(0.10),
        ),
        box_piece(
            cx,
            [0.38, 0.62],
            [0.64, 0.78],
            [0.30, 0.35],
            cx.paint.darker(0.10),
        ),
        box_piece(cx, [0.46, 0.54], [0.30, 0.62], [0.38, 0.43], swatch::BLACK),
        rod_piece(
            cx,
            [0.78, 0.59, 0.62],
            [0.78, 0.90, 0.62],
            0.018,
            6,
            swatch::GREY,
        ),
    ];
    pieces.push(axle(
        cx.b,
        0.25,
        cx.wheel(0.38, 0.22, 0.42),
        swatch::TYRE,
        swatch::CHROME,
    ));
    pieces.push(axle(
        cx.b,
        0.80,
        cx.wheel(0.17, 0.14, 0.40),
        swatch::TYRE,
        swatch::CHROME,
    ));
    pieces.push(box_piece(
        cx,
        [0.22, 0.78],
        [0.63, 0.68],
        [0.18, 0.32],
        cx.paint.darker(0.14),
    ));
    pieces.push(lamps_at(cx, [0.23, 0.32], 0.06));
    pieces
}

/// A tracked dozer with twin track runs, push arms and a broad front blade.
pub(super) fn dozer(cx: &Cx) -> Vec<Model> {
    let mut pieces = Vec::new();
    for outer in [Side::W, Side::E] {
        let x = if outer == Side::W {
            [0.02, 0.24]
        } else {
            [0.76, 0.98]
        };
        pieces.push(track_run(
            cx.at(x, [0.10, 0.48], [0.06, 0.84]),
            4,
            outer,
            swatch::OLIVE_DRAB,
            swatch::GREY,
        ));
    }
    pieces.push(box_piece(
        cx,
        [0.22, 0.78],
        [0.32, 0.69],
        [0.10, 0.82],
        cx.paint,
    ));
    // Wider than the body sides (x 0.22 and 0.78), so the cab band stands proud of them.
    pieces.push(body::cab(
        cx.at([0.208, 0.792], [0.54, 0.98], [0.18, 0.52]),
        0.0,
        cx.trim,
        swatch::GLASS,
    ));
    for x in [0.015, 0.985] {
        pieces.push(rod_piece(
            cx,
            [x, 0.45, 0.28],
            [x, 0.30, 0.88],
            0.035,
            6,
            swatch::GREY,
        ));
    }
    pieces.push(rod_piece(
        cx,
        [0.50, 0.34, 0.12],
        [0.50, 0.20, 0.06],
        0.018,
        6,
        swatch::GREY,
    ));
    pieces.push(box_piece(
        cx,
        [0.02, 0.36],
        [0.10, 0.48],
        [0.88, 0.97],
        cx.trim,
    ));
    pieces.push(box_piece(
        cx,
        [0.33, 0.67],
        [0.10, 0.48],
        [0.93, 1.0],
        cx.trim,
    ));
    pieces.push(box_piece(
        cx,
        [0.64, 0.98],
        [0.10, 0.48],
        [0.88, 0.97],
        cx.trim,
    ));
    pieces
}

/// A combine with a wide header reel, glazed cab, grain tank and side auger.
fn combine(cx: &Cx) -> Vec<Model> {
    let [_, height, length] = cx.b.size();
    let centre_y = 0.34;
    let centre_z = 0.94;
    let radius_y = 0.25 / height;
    let radius_z = 0.20 / length;
    let ends = [0.02, 0.98];
    let combine_paint = cx.paint;
    let mut pieces = vec![
        box_piece(cx, [0.10, 0.90], [0.27, 0.56], [0.10, 0.92], combine_paint),
        body::cab(
            cx.at([0.48, 0.76], [0.54, 0.84], [0.69, 0.88]),
            0.20,
            combine_paint,
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            [0.12, 0.88],
            [0.54, 0.74],
            [0.16, 0.42],
            [0.06, 0.06, 0.08, 0.08],
            combine_paint,
        ),
        box_piece(cx, [0.02, 0.98], [0.20, 0.24], [0.90, 0.985], cx.trim),
        tapered_piece(
            cx,
            [0.26, 0.74],
            [0.24, 0.58],
            [0.82, centre_z - radius_z],
            [0.02, 0.02, 0.0, 0.0],
            combine_paint,
        ),
    ];
    pieces.push(axle(
        cx.b,
        0.76,
        cx.wheel(0.30, 0.19, 0.40),
        swatch::TYRE,
        swatch::CHROME,
    ));
    pieces.push(axle(
        cx.b,
        0.18,
        cx.wheel(0.16, 0.13, 0.40),
        swatch::TYRE,
        swatch::CHROME,
    ));
    let mut header = Model::new();
    for x in ends {
        let points: Vec<[f32; 3]> = (0..8)
            .map(|i| {
                let angle = std::f32::consts::TAU * i as f32 / 8.0;
                [
                    x,
                    centre_y + radius_y * angle.sin(),
                    centre_z + radius_z * angle.cos(),
                ]
            })
            .collect();
        for (point, next) in points.iter().zip(points.iter().cycle().skip(1)) {
            header.push(rod_piece(cx, *point, *next, 0.032, 6, cx.trim));
        }
        for point in &points {
            header.push(rod_piece(
                cx,
                [x, centre_y, centre_z],
                *point,
                0.032,
                6,
                cx.trim,
            ));
        }
    }
    for i in 0..4 {
        let angle = std::f32::consts::TAU * (i as f32 + 0.5) / 4.0;
        let y = centre_y + radius_y * angle.sin();
        let z = centre_z + radius_z * angle.cos();
        header.push(rod_piece(
            cx,
            [ends[0], y, z],
            [ends[1], y, z],
            0.032,
            6,
            cx.trim,
        ));
    }
    header.push(rod_piece(
        cx,
        [ends[0], centre_y, centre_z],
        [ends[1], centre_y, centre_z],
        0.032,
        6,
        cx.trim,
    ));
    for x in ends {
        header.push(rod_piece(
            cx,
            [x, 0.24, 0.90],
            [x, centre_y, centre_z],
            0.032,
            6,
            cx.trim,
        ));
    }
    pieces.push(header);
    pieces.push(tapered_piece(
        cx,
        [0.82, 0.955],
        [0.54, 0.82],
        [0.58, 0.64],
        [0.56, 0.0, 0.0, 0.0],
        combine_paint,
    ));
    let auger_elbow_y = 0.92f32.min(1.0 - 0.045 / height);
    pieces.push(rod_piece(
        cx,
        [0.90, 0.62, 0.63],
        [0.95, 0.62, 0.63],
        0.055,
        8,
        cx.trim,
    ));
    pieces.push(rod_piece(
        cx,
        [0.95, 0.62, 0.63],
        [0.95, auger_elbow_y, 0.20],
        0.055,
        8,
        cx.trim,
    ));
    pieces.push(rod_piece(
        cx,
        [0.95, auger_elbow_y, 0.20],
        [0.95, auger_elbow_y - 0.06, 0.20],
        0.032,
        8,
        cx.trim,
    ));
    pieces.push(box_piece(
        cx,
        [0.20, 0.80],
        [0.22, 0.30],
        [0.12, 0.42],
        combine_paint.darker(0.12),
    ));
    let mut lights = Model::new();
    for x in [[0.23, 0.34], [0.66, 0.77]] {
        lights.push(night_box_piece(
            cx,
            x,
            [0.46, 0.52],
            [0.92, 0.94],
            swatch::WHITE,
        ));
        lights.push(box_piece(cx, x, [0.46, 0.53], [0.08, 0.10], swatch::RED));
    }
    pieces.push(lights);
    pieces
}

/// A wheeled backhoe with a rear digging arm and stabilisers, without a front bucket.
fn backhoe(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.10, 0.90], [0.20, 0.30], [0.06, 0.98], swatch::BLACK),
        tapered_piece(
            cx,
            [0.20, 0.80],
            [0.30, 0.61],
            [0.50, 0.98],
            [0.02, 0.02, 0.0, 0.12],
            cx.paint,
        ),
    ];
    pieces.push(box_piece(
        cx,
        [0.22, 0.78],
        [0.82, 0.88],
        [0.42, 0.68],
        cx.paint,
    ));
    for x in [0.24, 0.76] {
        for (z, base_y) in [(0.44, 0.27), (0.66, 0.58)] {
            pieces.push(rod_piece(
                cx,
                [x, base_y, z],
                [x, 0.82, z],
                0.02,
                6,
                cx.paint.darker(0.15),
            ));
        }
    }
    pieces.push(box_piece(
        cx,
        [0.40, 0.60],
        [0.27, 0.57],
        [0.23, 0.30],
        cx.paint.darker(0.15),
    ));
    pieces.push(box_piece(
        cx,
        [0.39, 0.61],
        [0.32, 0.40],
        [0.445, 0.495],
        swatch::BLACK,
    ));
    pieces.push(box_piece(
        cx,
        [0.44, 0.56],
        [0.28, 0.34],
        [0.46, 0.49],
        swatch::BLACK,
    ));
    pieces.push(axle(
        cx.b,
        0.26,
        cx.wheel(0.33, 0.20, 0.42),
        swatch::TYRE,
        swatch::CHROME,
    ));
    pieces.push(axle(
        cx.b,
        0.81,
        cx.wheel(0.16, 0.13, 0.40),
        swatch::TYRE,
        swatch::CHROME,
    ));
    pieces.push(rod_piece(
        cx,
        [0.50, 0.54, 0.26],
        [0.50, 0.82, 0.06],
        0.04,
        8,
        cx.paint.darker(0.15),
    ));
    pieces.push(rod_piece(
        cx,
        [0.50, 0.82, 0.06],
        [0.50, 0.62, 0.0],
        0.03,
        8,
        cx.paint.darker(0.15),
    ));
    pieces.push(tapered_piece(
        cx,
        [0.36, 0.64],
        [0.57, 0.66],
        [0.0, 0.08],
        [0.15, 0.15, 0.0, 0.0],
        swatch::GREY,
    ));
    for x in [0.11, 0.89] {
        pieces.push(rod_piece(
            cx,
            [x, 0.38, 0.09],
            [x, 0.08, 0.09],
            0.018,
            6,
            swatch::GREY,
        ));
        let frame_x = if x < 0.5 { 0.11 } else { 0.89 };
        let pad_x = [frame_x - 0.035, frame_x + 0.035];
        pieces.push(box_piece(
            cx,
            pad_x,
            [0.045, 0.085],
            [0.07, 0.11],
            swatch::GREY,
        ));
    }
    pieces.push(rod_piece(
        cx,
        [0.11, 0.24, 0.09],
        [0.89, 0.24, 0.09],
        0.018,
        6,
        swatch::GREY,
    ));
    pieces.push(lamps_at(cx, [0.22, 0.32], 0.06));
    pieces
}
