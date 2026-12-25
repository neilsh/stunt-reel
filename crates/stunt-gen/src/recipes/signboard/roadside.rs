//! The roadside board (#3449): a peak-topped board on two posts with our own marks.

use crate::prelude::*;
use crate::solid::{SideShading, taper_box};

use super::at;

/// The board faces' dark green.
const FACE_GREEN: Colour = Colour::rgb(0x2c, 0x5c, 0x46);

/// The board rim's outline in `(x, y)` shares: chamfered corners and a shallow peak between the
/// shoulders.
const RIM: [[f32; 2]; 11] = [
    [0.00, 0.50],
    [0.05, 0.42],
    [0.95, 0.42],
    [1.00, 0.50],
    [1.00, 0.83],
    [0.93, 0.90],
    [0.68, 0.90],
    [0.50, 1.00],
    [0.32, 0.90],
    [0.07, 0.90],
    [0.00, 0.83],
];

/// The coffee cup: a deep body, narrower at its foot.
const CUP: [[f32; 2]; 6] = [
    [0.145, 0.58],
    [0.225, 0.58],
    [0.250, 0.64],
    [0.255, 0.735],
    [0.115, 0.735],
    [0.120, 0.64],
];
/// The cup's cream lip.
const LIP: [[f32; 2]; 4] = [
    [0.105, 0.735],
    [0.265, 0.735],
    [0.265, 0.765],
    [0.105, 0.765],
];
/// The saucer under the cup, a shallow trapezoid.
const SAUCER: [[f32; 2]; 4] = [[0.11, 0.535], [0.26, 0.535], [0.31, 0.58], [0.06, 0.58]];
/// The cup handle: a C on the cup's right with the face showing through it.
const HANDLE: [[f32; 2]; 10] = [
    [0.250, 0.625],
    [0.295, 0.635],
    [0.320, 0.675],
    [0.305, 0.720],
    [0.253, 0.725],
    [0.253, 0.702],
    [0.287, 0.698],
    [0.295, 0.675],
    [0.284, 0.655],
    [0.250, 0.648],
];
/// The gold diamond in the peak.
const DIAMOND: [[f32; 2]; 4] = [[0.50, 0.86], [0.535, 0.905], [0.50, 0.95], [0.465, 0.905]];

/// Builds the roadside board into `m`.
pub(super) fn build(bounds: Box3, budget: &mut Budget, m: &mut Model, _style: super::Style) {
    // The posts first, so they stand even on a small budget.
    for x in [[0.12f32, 0.17], [0.83, 0.88]] {
        add_taper(
            bounds,
            budget,
            m,
            [x[0], 0.0, 0.28],
            [x[1], 0.50, 0.72],
            [0.15; 4],
            swatch::DARK_WOOD,
        );
    }
    add_board(bounds, budget, m);
    // The footings reach the front and back of the box.
    for x in [[0.08f32, 0.21], [0.79, 0.92]] {
        add_taper(
            bounds,
            budget,
            m,
            [x[0], 0.0, 0.0],
            [x[1], 0.07, 1.0],
            [0.2; 4],
            swatch::CONCRETE,
        );
    }
    // The marks on both faces; the back reads the same from behind, so it mirrors in `x`.
    add_face(bounds, budget, m, [0.80, 0.90], false);
    add_face(bounds, budget, m, [0.10, 0.20], true);
}

/// Adds a tapered box from `lo` to `hi` in box shares, in `colour`.
fn add_taper(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    lo: [f32; 3],
    hi: [f32; 3],
    insets: [f32; 4],
    colour: Colour,
) {
    if let Ok(b) = Box3::try_new(at(bounds, lo), at(bounds, hi)) {
        m.try_add_solid(
            budget,
            taper_box(insets, true).fit_box(b),
            colour,
            Look::Flat,
        );
    }
}

/// Adds the board: the cream rim with a green face stepped out of it on each side, as one loft
/// through the back face, the rim and the front face, painted cream on its sides and green on
/// its two caps.
fn add_board(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let face: Vec<[f32; 2]> = RIM
        .iter()
        .map(|&[x, y]| [0.5 + (x - 0.5) * 0.93, 0.66 + (y - 0.66) * 0.88])
        .collect();
    let ring = |outline: &[[f32; 2]], z: f32| -> Vec<[f32; 3]> {
        outline
            .iter()
            .map(|&[x, y]| bounds.point_at([x, y, z]))
            .collect()
    };
    let rings = [
        ring(&face, 0.18),
        ring(&RIM, 0.26),
        ring(&RIM, 0.74),
        ring(&face, 0.82),
    ];
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        // Three bands of eleven sides, two triangles a side, take the cream; the caps are green.
        let side_tris = 3 * RIM.len() * 2;
        let mut colours = vec![swatch::WALL.0; solid.faces.len()];
        for slot in colours.iter_mut().skip(side_tris) {
            *slot = FACE_GREEN.0;
        }
        let mut child = Model::new();
        child.add_painted(solid, colours, Look::Flat);
        m.try_add(budget, child);
    }
}

/// Adds the marks of one face at `z` shares, mirrored in `x` when `mirror`.
fn add_face(bounds: Box3, budget: &mut Budget, m: &mut Model, z: [f32; 2], mirror: bool) {
    for (outline, colour) in [
        (&CUP[..], swatch::GOLD),
        (&LIP[..], swatch::WALL),
        (&SAUCER[..], swatch::GOLD),
        (&HANDLE[..], swatch::GOLD),
    ] {
        add_plate(bounds, budget, m, &placed(outline, mirror), z, colour);
    }
    for cx in [0.155f32, 0.215] {
        // A curl of steam: up, over to the right and back again, about 0.018 wide.
        let wisp = [
            [cx - 0.009, 0.780],
            [cx + 0.009, 0.780],
            [cx + 0.027, 0.815],
            [cx + 0.011, 0.862],
            [cx - 0.007, 0.862],
            [cx + 0.009, 0.815],
        ];
        add_plate(bounds, budget, m, &placed(&wisp, mirror), z, swatch::WALL);
    }
    add_word_bar(
        bounds,
        budget,
        m,
        [0.40, 0.69, z[0]],
        [0.92, 0.79, z[1]],
        mirror,
        swatch::GOLD,
    );
    add_word_bar(
        bounds,
        budget,
        m,
        [0.44, 0.54, z[0]],
        [0.86, 0.62, z[1]],
        mirror,
        swatch::WALL,
    );
    add_plate(
        bounds,
        budget,
        m,
        &placed(&DIAMOND, mirror),
        z,
        swatch::GOLD,
    );
}

/// Adds a closed plate of `outline` from `z[0]` to `z[1]` in box shares, in `colour`.
fn add_plate(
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

/// Adds a word bar from `lo` to `hi` in box shares, pointed at both ends (a hexagonal
/// silhouette), mirrored in `x` when `mirror`.
fn add_word_bar(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    lo: [f32; 3],
    hi: [f32; 3],
    mirror: bool,
    colour: Colour,
) {
    let (x, y, z) = ([lo[0], hi[0]], [lo[1], hi[1]], [lo[2], hi[2]]);
    let (x0, x1) = if mirror {
        (1.0 - x[1], 1.0 - x[0])
    } else {
        (x[0], x[1])
    };
    let cut = 0.04f32;
    let pt = |sx: f32, sy: f32, sz: f32| bounds.point_at([sx, sy, sz]);
    let pole = |sx: f32| vec![pt(sx, f32::midpoint(y[0], y[1]), f32::midpoint(z[0], z[1])); 4];
    let rect = |sx: f32| {
        vec![
            pt(sx, y[0], z[0]),
            pt(sx, y[0], z[1]),
            pt(sx, y[1], z[1]),
            pt(sx, y[1], z[0]),
        ]
    };
    let rings = [pole(x0), rect(x0 + cut), rect(x1 - cut), pole(x1)];
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// `outline` mirrored in `x` when `mirror`, as it reads on the back face.
fn placed(outline: &[[f32; 2]], mirror: bool) -> Vec<[f32; 2]> {
    outline
        .iter()
        .map(|&[x, y]| [if mirror { 1.0 - x } else { x }, y])
        .collect()
}
