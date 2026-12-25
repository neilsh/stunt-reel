//! The mark boards (#3449).

use super::Style;
use crate::prelude::*;
use crate::solid::{SideShading, ball};

/// The tall mark board's navy.
const NAVY: Colour = Colour::rgb(46, 56, 110);
/// The plain panel's grey.
const PANEL_GREY: Colour = Colour::rgb(150, 140, 140);
/// The panel frame and slats, a shade darker than the panel.
const PANEL_DARK: Colour = Colour::rgb(116, 108, 108);

/// Builds the `style` of this kind into `m`.
pub(super) fn build(bounds: Box3, budget: &mut Budget, m: &mut Model, style: Style) {
    match style {
        Style::Mark => mark(bounds, budget, m),
        Style::Pharmacy => pharmacy(bounds, budget, m),
        Style::Panel => panel(bounds, budget, m),
        _ => {}
    }
}

/// The point at the fractional position `shares` of `b`.
fn at(b: Box3, shares: [f32; 3]) -> [f32; 3] {
    b.point_at(shares)
}

/// Adds a closed plate of `outline` (box shares) from `z[0]` to `z[1]`.
fn add_plate(
    m: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    outline: &[[f32; 2]],
    z: [f32; 2],
    colour: Colour,
) {
    if let Some(solid) = Solid::plate(bounds, Axis::Z, outline, z) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// Adds a closed rectangular plate from `x` by `y` shares at `z` shares.
fn add_rect(
    m: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    x: [f32; 2],
    y: [f32; 2],
    z: [f32; 2],
    colour: Colour,
) {
    let outline = [[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]];
    add_plate(m, budget, bounds, &outline, z, colour);
}

/// `outline` mirrored in `x`, for the back face.
fn mirrored(outline: &[[f32; 2]]) -> Vec<[f32; 2]> {
    outline.iter().map(|&[x, y]| [1.0 - x, y]).collect()
}

/// The chamfered tall board's outline.
const BOARD: [[f32; 2]; 8] = [
    [0.10, 0.0],
    [0.90, 0.0],
    [1.0, 0.08],
    [1.0, 0.92],
    [0.90, 1.0],
    [0.10, 1.0],
    [0.0, 0.92],
    [0.0, 0.08],
];

/// The company mark's rising triangle.
const TRIANGLE: [[f32; 2]; 3] = [[0.28, 0.80], [0.72, 0.80], [0.50, 0.95]];
/// The company mark's chevron band below the triangle.
const CHEVRON: [[f32; 2]; 6] = [
    [0.18, 0.40],
    [0.50, 0.62],
    [0.82, 0.40],
    [0.82, 0.52],
    [0.50, 0.74],
    [0.18, 0.52],
];

/// Builds the tall navy board: the board first, then the orange mark on
/// each face, front and back alternating so a small budget still spans the box.
fn mark(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    add_plate(m, budget, bounds, &BOARD, [0.2, 0.8], NAVY);
    let orange = swatch::SIGNAL_ORANGE;
    let faces: [[f32; 2]; 2] = [[0.76, 1.0], [0.0, 0.24]];
    let placed = |outline: &[[f32; 2]], back: bool| -> Vec<[f32; 2]> {
        if back {
            mirrored(outline)
        } else {
            outline.to_vec()
        }
    };
    for (i, z) in faces.iter().enumerate() {
        let outline = placed(&TRIANGLE, i == 1);
        add_plate(m, budget, bounds, &outline, *z, orange);
    }
    for (i, z) in faces.iter().enumerate() {
        let outline = placed(&CHEVRON, i == 1);
        add_plate(m, budget, bounds, &outline, *z, orange);
    }
    for (x, y) in [([0.22, 0.58], [0.12, 0.20]), ([0.22, 0.78], [0.24, 0.32])] {
        for z in faces {
            add_rect(m, budget, bounds, x, y, z, orange);
        }
    }
    m.ground(GroundKind::Plain, |c| c == NAVY.0);
}

/// Builds the plain grey panel: the panel first, then its darker frame
/// and slats on each face, front and back alternating.
fn panel(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    add_rect(
        m,
        budget,
        bounds,
        [0.0, 1.0],
        [0.0, 1.0],
        [0.3, 0.7],
        PANEL_GREY,
    );
    let frame_z: [[f32; 2]; 2] = [[0.66, 1.0], [0.0, 0.34]];
    let bars: [([f32; 2], [f32; 2]); 4] = [
        ([0.06, 0.94], [0.89, 0.95]),
        ([0.06, 0.94], [0.05, 0.11]),
        ([0.06, 0.11], [0.11, 0.89]),
        ([0.89, 0.94], [0.11, 0.89]),
    ];
    for (x, y) in bars {
        for z in frame_z {
            add_rect(m, budget, bounds, x, y, z, PANEL_DARK);
        }
    }
    let slat_z: [[f32; 2]; 2] = [[0.66, 0.96], [0.04, 0.34]];
    for y in [[0.38, 0.425], [0.575, 0.62]] {
        for z in slat_z {
            add_rect(m, budget, bounds, [0.20, 0.80], y, z, PANEL_DARK);
        }
    }
}

/// The mortar bowl's faceted outline: a wide rim, a curved narrowing
/// bowl and a flared foot.
const BOWL: [[f32; 2]; 20] = [
    [0.0, 0.64],
    [1.0, 0.64],
    [1.0, 0.56],
    [0.96, 0.51],
    [0.92, 0.43],
    [0.86, 0.34],
    [0.78, 0.25],
    [0.69, 0.18],
    [0.58, 0.10],
    [0.62, 0.04],
    [0.62, 0.0],
    [0.38, 0.0],
    [0.38, 0.04],
    [0.42, 0.10],
    [0.31, 0.18],
    [0.22, 0.25],
    [0.14, 0.34],
    [0.08, 0.43],
    [0.04, 0.51],
    [0.0, 0.56],
];

/// The dark band under the rim, tapered to the bowl's curve.
const RIM_BAND: [[f32; 2]; 4] = [[0.07, 0.49], [0.93, 0.49], [0.96, 0.55], [0.04, 0.55]];
/// The dark band above the foot, tapered to the bowl's curve.
const FOOT_BAND: [[f32; 2]; 4] = [[0.40, 0.12], [0.60, 0.12], [0.67, 0.18], [0.33, 0.18]];
/// The green cross in the disc's middle.
const CROSS: [[f32; 2]; 12] = [
    [0.475, 0.42],
    [0.525, 0.42],
    [0.525, 0.345],
    [0.60, 0.345],
    [0.60, 0.295],
    [0.525, 0.295],
    [0.525, 0.22],
    [0.475, 0.22],
    [0.475, 0.295],
    [0.40, 0.295],
    [0.40, 0.345],
    [0.475, 0.345],
];

/// A 12-gon disc outline about `centre` with half sizes `radii`, in shares.
fn disc(centre: [f32; 2], radii: [f32; 2]) -> Vec<[f32; 2]> {
    (0..12u8)
        .map(|k| {
            let angle = std::f32::consts::FRAC_PI_2 + f32::from(k) * std::f32::consts::FRAC_PI_6;
            let (sin, cos) = angle.sin_cos();
            [centre[0] + radii[0] * cos, centre[1] + radii[1] * sin]
        })
        .collect()
}

/// Builds the mortar cut-out: bowl first, then the pestle reaching the
/// top and a disc on each face reaching each `z` side, then bands and crosses.
fn pharmacy(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    add_plate(m, budget, bounds, &BOWL, [0.3, 0.7], swatch::GOLD);
    let faces: [[f32; 2]; 2] = [[0.66, 0.97], [0.03, 0.34]];
    let disc_outline = disc([0.5, 0.32], [0.16, 0.15]);
    for (i, z) in faces.iter().enumerate() {
        let outline = if i == 1 {
            mirrored(&disc_outline)
        } else {
            disc_outline.clone()
        };
        add_plate(m, budget, bounds, &outline, *z, swatch::WHITE);
    }
    pestle(bounds, budget, m);
    let band_z: [[f32; 2]; 2] = [[0.66, 0.80], [0.20, 0.34]];
    for band in [&RIM_BAND, &FOOT_BAND] {
        for (i, z) in band_z.iter().enumerate() {
            let outline: Vec<[f32; 2]> = if i == 1 {
                mirrored(band)
            } else {
                band.to_vec()
            };
            add_plate(m, budget, bounds, &outline, *z, swatch::DARK_BLUE);
        }
    }
    let cross_z: [[f32; 2]; 2] = [[0.93, 1.0], [0.0, 0.07]];
    for (i, z) in cross_z.iter().enumerate() {
        let outline: Vec<[f32; 2]> = if i == 1 {
            mirrored(&CROSS)
        } else {
            CROSS.to_vec()
        };
        add_plate(m, budget, bounds, &outline, *z, swatch::GREEN);
    }
    // The dark blue's level faces are paint, not water.
    m.ground(GroundKind::Plain, |c| {
        c == swatch::BLUE.0 || c == swatch::DARK_BLUE.0
    });
}

/// The dark blue pestle: a tapered rod rising diagonally out of the bowl
/// to a rounded knob at the top right.
fn pestle(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let size = bounds.size();
    let dark = swatch::DARK_BLUE;
    let knob = ball(BallTier::Ring).fit(
        at(bounds, [0.86, 0.88, 0.26]),
        at(bounds, [0.98, 1.0, 0.74]),
    );
    m.try_add_solid(budget, knob, dark, Look::Flat);
    let a = at(bounds, [0.47, 0.50, 0.5]);
    let mid = at(bounds, [0.69, 0.71, 0.5]);
    let b = at(bounds, [0.90, 0.92, 0.5]);
    let [ax, ay, _] = a;
    let [bx, by, _] = b;
    let (dx, dy) = (bx - ax, by - ay);
    let len = (dx * dx + dy * dy).sqrt().max(f32::EPSILON);
    let (ux, uy) = (-dy / len, dx / len);
    let radius = |share: f32| (share * size[0]).min(0.20 * size[2]);
    let ring = |centre: [f32; 3], r: f32| -> Vec<[f32; 3]> {
        (0..10u8)
            .map(|k| {
                let angle = f32::from(k) * std::f32::consts::TAU / 10.0;
                let (sin, cos) = angle.sin_cos();
                [
                    centre[0] + r * cos * ux,
                    centre[1] + r * cos * uy,
                    centre[2] + r * sin,
                ]
            })
            .collect()
    };
    let rings = vec![
        ring(a, radius(0.032)),
        ring(mid, radius(0.025)),
        ring(b, radius(0.019)),
    ];
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Smooth) {
        m.try_add_solid(budget, solid, dark, Look::Flat);
    }
}
