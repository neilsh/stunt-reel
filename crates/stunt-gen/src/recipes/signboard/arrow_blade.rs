//! Tall American roadside blade signs (#3449): a motel bed, a diner plate, a filling
//! station's tiles and a hotel wedge, each read from both faces.

use crate::prelude::*;
use crate::solid::{SideShading, taper_box};

use super::{Style, add_box, at};

/// The motel board's purple.
const MOTEL_PURPLE: Colour = Colour::rgb(120, 90, 160);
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

/// The motel blade: the footing, a boomerang behind a shield-shaped board and a starburst
/// on top, then the pole, and a bed over a room key on both faces.
fn bed(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    footing(bounds, budget, m, 0.50, 0.10);
    let behind = [0.42, 0.58];
    let boomerang = [
        [0.0, 0.34],
        [0.24, 0.47],
        [0.50, 0.52],
        [0.77, 0.47],
        [1.0, 0.36],
        [0.82, 0.58],
        [0.52, 0.66],
        [0.19, 0.60],
    ];
    plate(bounds, budget, m, &boomerang, behind, swatch::SIGNAL_ORANGE);
    plate(
        bounds,
        budget,
        m,
        &star(0.50, 0.915, 0.22, 0.085),
        behind,
        swatch::YELLOW,
    );
    plate(
        bounds,
        budget,
        m,
        &[
            [0.50, 0.19],
            [0.68, 0.29],
            [0.72, 0.83],
            [0.50, 0.87],
            [0.28, 0.83],
            [0.32, 0.29],
        ],
        [0.30, 0.70],
        MOTEL_PURPLE,
    );
    add_box(
        m,
        budget,
        at(bounds, [0.46, 0.02, 0.44]),
        at(bounds, [0.54, 0.25, 0.56]),
        swatch::CHROME,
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
    // The room key: its bow, the shaft and two teeth.
    let bow = disc(0.50, 0.545, 0.10, 0.042);
    mark_pair(bounds, budget, m, &bow, front, back, 0.5, swatch::GOLD);
    for (x, y) in [
        ([0.478, 0.522], [0.315, 0.510]),
        ([0.522, 0.600], [0.380, 0.405]),
        ([0.522, 0.575], [0.325, 0.350]),
    ] {
        mark_pair(
            bounds,
            budget,
            m,
            &rect(x, y),
            front,
            back,
            0.5,
            swatch::GOLD,
        );
    }
    let eye = disc(0.50, 0.545, 0.045, 0.019);
    mark_pair(
        bounds,
        budget,
        m,
        &eye,
        [0.72, 0.75],
        [0.25, 0.28],
        0.5,
        MOTEL_PURPLE,
    );
    m.ground(GroundKind::Plain, |c| c == MOTEL_PURPLE.0);
}

/// The diner blade: the footing, a round plate-shaped board with a chef's hat on top, the
/// pole, a fork and knife on both faces and three chevrons hung from an arm.
fn fork(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    footing(bounds, budget, m, 0.40, 0.09);
    plate(
        bounds,
        budget,
        m,
        &disc(0.40, 0.67, 0.40, 0.18),
        [0.30, 0.70],
        swatch::DARK_RED,
    );
    let hat = [
        [0.28, 0.835],
        [0.52, 0.835],
        [0.52, 0.91],
        [0.61, 0.945],
        [0.56, 0.99],
        [0.47, 0.975],
        [0.40, 1.0],
        [0.33, 0.975],
        [0.24, 0.99],
        [0.19, 0.945],
        [0.28, 0.91],
    ];
    plate(bounds, budget, m, &hat, [0.36, 0.64], swatch::WHITE);
    add_box(
        m,
        budget,
        at(bounds, [0.36, 0.02, 0.44]),
        at(bounds, [0.44, 0.50, 0.56]),
        swatch::CHROME,
    );
    // The arm and the hanger the chevrons sit on.
    for (x, y) in [([0.44, 0.87], [0.43, 0.455]), ([0.83, 0.87], [0.17, 0.43])] {
        plate(bounds, budget, m, &rect(x, y), [0.46, 0.54], swatch::CHROME);
    }
    for y in [0.34f32, 0.25, 0.16] {
        let chevron = [
            [0.70, y + 0.055],
            [0.85, y],
            [1.0, y + 0.055],
            [1.0, y + 0.085],
            [0.85, y + 0.03],
            [0.70, y + 0.085],
        ];
        plate(bounds, budget, m, &chevron, [0.40, 0.60], swatch::YELLOW);
    }
    let face = disc(0.40, 0.67, 0.33, 0.148);
    mark_pair(
        bounds,
        budget,
        m,
        &face,
        [0.69, 0.74],
        [0.26, 0.31],
        0.40,
        swatch::WHITE,
    );
    let front = [0.73, 0.77];
    let back = [0.23, 0.27];
    for (x, y) in [
        ([0.265, 0.305], [0.555, 0.680]),
        ([0.230, 0.340], [0.680, 0.700]),
        ([0.230, 0.252], [0.700, 0.775]),
        ([0.274, 0.296], [0.700, 0.775]),
        ([0.319, 0.340], [0.700, 0.775]),
    ] {
        mark_pair(
            bounds,
            budget,
            m,
            &rect(x, y),
            front,
            back,
            0.40,
            swatch::BLACK,
        );
    }
    let knife = [
        [0.47, 0.555],
        [0.51, 0.555],
        [0.51, 0.665],
        [0.565, 0.705],
        [0.555, 0.755],
        [0.505, 0.785],
        [0.47, 0.765],
    ];
    mark_pair(bounds, budget, m, &knife, front, back, 0.40, swatch::BLACK);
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
