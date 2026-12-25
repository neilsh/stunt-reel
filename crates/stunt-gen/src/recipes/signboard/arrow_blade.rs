//! Tall American roadside blade signs (#3449): a motel bed, a diner fork, a filling
//! station's tiles and a hotel wedge, each read from both faces.

use crate::prelude::*;
use crate::solid::{SideShading, taper_box};

use super::{Style, add_box, at};

/// The filling-station tiles' teal-green.
const TEAL: Colour = Colour::rgb(72, 150, 70);
/// The hotel blade's warm grey.
const BLADE_GREY: Colour = Colour::rgb(119, 100, 92);

/// Builds the `style` of this kind into `m`.
pub(super) fn build(bounds: Box3, budget: &mut Budget, m: &mut Model, style: Style) {
    match style {
        Style::Bed => bed(bounds, budget, m),
        Style::Fork => fork(bounds, budget, m),
        Style::Pump => pump(bounds, budget, m),
        Style::Wedge => wedge(bounds, budget, m),
        _ => {}
    }
}

/// A small tapered concrete footing under a pole at `cx`, spanning the full depth.
fn footing(bounds: Box3, budget: &mut Budget, m: &mut Model, cx: f32, half: f32) {
    let lo = at(bounds, [cx - half, 0.0, 0.0]);
    let hi = at(bounds, [cx + half, 0.04, 1.0]);
    if let Ok(b) = Box3::try_new(lo, hi) {
        m.try_add_solid(
            budget,
            taper_box([0.2, 0.2, 0.15, 0.15], true).fit_box(b),
            swatch::CONCRETE,
            Look::Flat,
        );
    }
}

/// The rectangle outline from its `x` and `y` ranges.
fn rect([x0, x1]: [f32; 2], [y0, y1]: [f32; 2]) -> [[f32; 2]; 4] {
    [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

/// `outline` mirrored about the `x` share `cx`, as it reads on the back face.
fn mirrored(outline: &[[f32; 2]], cx: f32) -> Vec<[f32; 2]> {
    outline.iter().map(|&[x, y]| [2.0 * cx - x, y]).collect()
}

/// Adds a closed plate of `outline` extruded over `z` shares, in `colour`.
fn plate(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    outline: &[[f32; 2]],
    z: [f32; 2],
    colour: Colour,
) {
    if let Some(solid) = Solid::plate(bounds, Axis::Z, outline, z) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// Adds the same mark on both faces of a board centred at the `x` share `cx`: `outline` at
/// `front`, mirrored about `cx` at `back`.
#[expect(
    clippy::too_many_arguments,
    reason = "one mark's outline, two depths, centre and colour"
)]
fn mark_pair(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    outline: &[[f32; 2]],
    front: [f32; 2],
    back: [f32; 2],
    cx: f32,
    colour: Colour,
) {
    plate(bounds, budget, m, outline, front, colour);
    plate(bounds, budget, m, &mirrored(outline, cx), back, colour);
}

/// A five-pointed star outline centred at (`cx`, `cy`) with the given radii, in shares.
fn star(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<[f32; 2]> {
    (0..10)
        .map(|i| {
            let a = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let (sin, cos) = a.sin_cos();
            let r = if i % 2 == 0 { 1.0 } else { 0.45 };
            [cx + rx * r * cos, cy + ry * r * sin]
        })
        .collect()
}

/// A twelve-sided disc outline centred at (`cx`, `cy`) with the given radii, in shares.
fn disc(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<[f32; 2]> {
    (0..12)
        .map(|i| {
            let a = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::FRAC_PI_6;
            let (sin, cos) = a.sin_cos();
            [cx + rx * cos, cy + ry * sin]
        })
        .collect()
}

/// The motel blade: the footing, swept blue fins and the green board come first, so they
/// span the box even on a small budget, then the pole and the bed, chevrons and star on
/// both faces.
fn bed(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    footing(bounds, budget, m, 0.50, 0.10);
    let fins = [0.42, 0.58];
    plate(
        bounds,
        budget,
        m,
        &[[0.30, 0.80], [0.36, 0.70], [0.0, 1.0]],
        fins,
        swatch::BLUE,
    );
    plate(
        bounds,
        budget,
        m,
        &[[0.70, 0.62], [0.66, 0.44], [1.0, 0.52]],
        fins,
        swatch::BLUE,
    );
    plate(
        bounds,
        budget,
        m,
        &[[0.32, 0.32], [0.38, 0.40], [0.08, 0.22]],
        fins,
        swatch::BLUE,
    );
    plate(
        bounds,
        budget,
        m,
        &[
            [0.37, 0.22],
            [0.63, 0.22],
            [0.70, 0.29],
            [0.70, 0.79],
            [0.63, 0.86],
            [0.37, 0.86],
            [0.30, 0.79],
            [0.30, 0.29],
        ],
        [0.30, 0.70],
        swatch::GREEN,
    );
    add_box(
        m,
        budget,
        at(bounds, [0.46, 0.02, 0.44]),
        at(bounds, [0.54, 0.35, 0.56]),
        swatch::DARK_BLUE,
    );
    let front = [0.69, 0.73];
    let back = [0.27, 0.31];
    for (x, y) in [
        ([0.335, 0.370], [0.655, 0.790]),
        ([0.370, 0.640], [0.690, 0.722]),
        ([0.385, 0.455], [0.728, 0.760]),
        ([0.480, 0.630], [0.722, 0.752]),
        ([0.630, 0.665], [0.655, 0.755]),
    ] {
        mark_pair(
            bounds,
            budget,
            m,
            &rect(x, y),
            front,
            back,
            0.5,
            swatch::WHITE,
        );
    }
    for (i, y0) in [0.32f32, 0.40, 0.48].into_iter().enumerate() {
        let chevron = [
            [0.36, y0],
            [0.50, y0 + 0.055],
            [0.64, y0],
            [0.64, y0 + 0.04],
            [0.50, y0 + 0.095],
            [0.36, y0 + 0.04],
        ];
        let colour = if i % 2 == 0 {
            swatch::WHITE
        } else {
            swatch::GOLD
        };
        mark_pair(bounds, budget, m, &chevron, front, back, 0.5, colour);
    }
    mark_pair(
        bounds,
        budget,
        m,
        &star(0.50, 0.825, 0.05, 0.025),
        front,
        back,
        0.5,
        swatch::GOLD,
    );
    m.ground(GroundKind::Plain, |c| {
        c == swatch::BLUE.0 || c == swatch::DARK_BLUE.0
    });
}

/// The diner blade: the footing and the orange swooping arrow come first, then the pole
/// and the black board, with a fork, a knife and a gold ring on both faces.
fn fork(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    footing(bounds, budget, m, 0.375, 0.09);
    let arrow = [0.42, 0.58];
    plate(
        bounds,
        budget,
        m,
        &[[1.0, 1.0], [0.55, 0.82], [0.0, 0.52], [0.55, 0.66]],
        arrow,
        swatch::SIGNAL_ORANGE,
    );
    plate(
        bounds,
        budget,
        m,
        &[[0.02, 0.50], [0.40, 0.40], [0.74, 0.24], [0.40, 0.30]],
        arrow,
        swatch::SIGNAL_ORANGE,
    );
    plate(
        bounds,
        budget,
        m,
        &[
            [0.66, 0.32],
            [0.82, 0.44],
            [1.0, 0.12],
            [0.86, 0.06],
            [0.74, 0.18],
        ],
        arrow,
        swatch::SIGNAL_ORANGE,
    );
    add_box(
        m,
        budget,
        at(bounds, [0.335, 0.02, 0.44]),
        at(bounds, [0.415, 0.40, 0.56]),
        swatch::BLACK,
    );
    plate(
        bounds,
        budget,
        m,
        &[
            [0.22, 0.30],
            [0.52, 0.30],
            [0.58, 0.36],
            [0.58, 0.70],
            [0.52, 0.76],
            [0.22, 0.76],
            [0.16, 0.70],
            [0.16, 0.36],
        ],
        [0.30, 0.70],
        swatch::BLACK,
    );
    let front = [0.69, 0.73];
    let back = [0.27, 0.31];
    for (x, y) in [
        ([0.250, 0.288], [0.34, 0.54]),
        ([0.200, 0.338], [0.54, 0.58]),
        ([0.200, 0.226], [0.58, 0.68]),
        ([0.256, 0.282], [0.58, 0.68]),
        ([0.312, 0.338], [0.58, 0.68]),
        ([0.440, 0.480], [0.34, 0.48]),
    ] {
        mark_pair(
            bounds,
            budget,
            m,
            &rect(x, y),
            front,
            back,
            0.37,
            swatch::WHITE,
        );
    }
    let knife = [
        [0.44, 0.48],
        [0.44, 0.68],
        [0.50, 0.68],
        [0.545, 0.61],
        [0.53, 0.52],
        [0.49, 0.48],
    ];
    mark_pair(bounds, budget, m, &knife, front, back, 0.37, swatch::WHITE);
    mark_pair(
        bounds,
        budget,
        m,
        &disc(0.37, 0.715, 0.045, 0.028),
        front,
        back,
        0.37,
        swatch::GOLD,
    );
    mark_pair(
        bounds,
        budget,
        m,
        &disc(0.37, 0.715, 0.024, 0.015),
        [0.72, 0.75],
        [0.25, 0.28],
        0.37,
        swatch::BLACK,
    );
}

/// The filling station's blade: the footing, the slanted dark-red blade and the first
/// gold-bordered tile span the box, then the other tiles with their pictograms and the
/// stripe down the blade's left, on both reading faces.
fn pump(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    footing(bounds, budget, m, 0.62, 0.09);
    plate(
        bounds,
        budget,
        m,
        &[
            [0.0, 0.40],
            [0.64, 0.40],
            [0.72, 0.48],
            [0.72, 0.88],
            [0.0, 1.0],
        ],
        [0.38, 0.62],
        swatch::DARK_RED,
    );
    add_box(
        m,
        budget,
        at(bounds, [0.57, 0.02, 0.42]),
        at(bounds, [0.67, 0.42, 0.58]),
        swatch::CHROME,
    );
    for y in [[0.78f32, 0.96], [0.60, 0.77], [0.42, 0.59]] {
        let [y0, y1] = y;
        add_box(
            m,
            budget,
            at(bounds, [0.55, y0, 0.32]),
            at(bounds, [1.0, y1, 0.68]),
            swatch::GOLD,
        );
        let inner = [0.575, 0.975];
        let frame = [y0 + 0.025, y1 - 0.025];
        mark_pair(
            bounds,
            budget,
            m,
            &rect(inner, frame),
            [0.67, 0.70],
            [0.30, 0.33],
            0.775,
            TEAL,
        );
    }
    // The white stripe down the blade's left, inside the tiles' reach.
    mark_pair(
        bounds,
        budget,
        m,
        &rect([0.04, 0.08], [0.46, 0.92]),
        [0.61, 0.65],
        [0.35, 0.39],
        0.06,
        swatch::WHITE,
    );
    let front = [0.69, 0.73];
    let back = [0.27, 0.31];
    // The top tile's fuel pump: body, top, hose down its right side and a base, with a
    // teal screen sitting proud of the white.
    for (x, y) in [
        ([0.667, 0.811], [0.815, 0.905]),
        ([0.649, 0.829], [0.895, 0.915]),
        ([0.847, 0.883], [0.83, 0.90]),
        ([0.811, 0.883], [0.815, 0.835]),
        ([0.640, 0.892], [0.805, 0.82]),
    ] {
        mark_pair(
            bounds,
            budget,
            m,
            &rect(x, y),
            front,
            back,
            0.775,
            swatch::WHITE,
        );
    }
    mark_pair(
        bounds,
        budget,
        m,
        &rect([0.629, 0.791], [0.87, 0.895]),
        [0.676, 0.75],
        [0.25, 0.28],
        0.775,
        TEAL,
    );
    // The middle tile's drop.
    let drop = [
        [0.775, 0.75],
        [0.820, 0.71],
        [0.847, 0.675],
        [0.820, 0.645],
        [0.775, 0.635],
        [0.730, 0.645],
        [0.703, 0.675],
        [0.730, 0.71],
    ];
    mark_pair(bounds, budget, m, &drop, front, back, 0.775, swatch::WHITE);
    // The bottom tile's five-pointed star.
    mark_pair(
        bounds,
        budget,
        m,
        &star(0.775, 0.505, 0.11, 0.06),
        front,
        back,
        0.775,
        swatch::WHITE,
    );
}

/// The hotel blade: the grass pad and the tapering blade come first, then the footing,
/// the gold side fins, the dark-red ribs and the moon, bed and stars on both faces.
fn wedge(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        at(bounds, [0.0, 0.0, 0.0]),
        at(bounds, [1.0, 0.03, 1.0]),
        swatch::GRASS,
    );
    let ring = |x: [f32; 2], y: f32| -> Vec<[f32; 3]> {
        let [x0, x1] = x;
        [
            bounds.point_at([x0, y, 0.25]),
            bounds.point_at([x1, y, 0.25]),
            bounds.point_at([x1, y, 0.75]),
            bounds.point_at([x0, y, 0.75]),
        ]
        .to_vec()
    };
    if let Ok(solid) = Solid::loft(
        &[ring([0.38, 0.62], 0.02), ring([0.24, 0.76], 1.0)],
        Caps::Both,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, solid, BLADE_GREY, Look::Flat);
    }
    footing(bounds, budget, m, 0.50, 0.17);
    let fins = [0.42, 0.58];
    plate(
        bounds,
        budget,
        m,
        &[[0.40, 0.16], [0.42, 0.28], [0.0, 0.86]],
        fins,
        swatch::GOLD,
    );
    plate(
        bounds,
        budget,
        m,
        &[[0.60, 0.16], [0.58, 0.28], [1.0, 0.86]],
        fins,
        swatch::GOLD,
    );
    let front = [0.73, 0.77];
    let back = [0.23, 0.27];
    for rib in [
        [[0.375, 0.05], [0.245, 0.96], [0.275, 0.96], [0.405, 0.05]],
        [[0.595, 0.05], [0.725, 0.96], [0.755, 0.96], [0.625, 0.05]],
    ] {
        mark_pair(bounds, budget, m, &rib, front, back, 0.5, swatch::DARK_RED);
    }
    let crescent = [
        [0.53, 0.95],
        [0.47, 0.93],
        [0.44, 0.89],
        [0.44, 0.85],
        [0.47, 0.81],
        [0.53, 0.79],
        [0.51, 0.83],
        [0.50, 0.87],
        [0.51, 0.91],
    ];
    mark_pair(
        bounds,
        budget,
        m,
        &crescent,
        front,
        back,
        0.5,
        swatch::WHITE,
    );
    for (x, y) in [
        ([0.335, 0.370], [0.655, 0.790]),
        ([0.370, 0.640], [0.690, 0.722]),
        ([0.385, 0.455], [0.728, 0.760]),
        ([0.480, 0.630], [0.722, 0.752]),
        ([0.630, 0.665], [0.655, 0.755]),
    ] {
        mark_pair(
            bounds,
            budget,
            m,
            &rect(x, y),
            front,
            back,
            0.5,
            swatch::WHITE,
        );
    }
    for cy in [0.48f32, 0.34, 0.20] {
        mark_pair(
            bounds,
            budget,
            m,
            &star(0.50, cy, 0.05, 0.035),
            front,
            back,
            0.5,
            swatch::GOLD,
        );
    }
    m.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
}
