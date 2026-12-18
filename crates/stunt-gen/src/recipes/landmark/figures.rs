//! The models of the landmark kinds.

use crate::prelude::*;
use core::f32::consts::TAU;

use crate::parts::cable::strut;
use crate::solid::{Caps, taper_box};

use super::{add, add_box, part};

/// The bulldog's dark brown eye rings.
const MASK: Colour = swatch::ROOF_WOOD;

/// The bulldog's cream coat, as the replica's paint: a likeness colour no role names.
const CREAM: Colour = Colour::hex(0xea_e0_bc);

/// Adds a flat-topped taper box over the shares `lo`..`hi` of `b`, its top edges pulled in by
/// `insets` (`-x`, `+x`, `-z`, `+z`), when `budget` can pay.
fn add_taper(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    insets: [f32; 4],
    colour: Colour,
) {
    if let Some(piece) = part(b, lo, hi) {
        add(m, budget, taper_box(insets, true).fit_box(piece), colour);
    }
}

/// Adds the silhouette `outline` (`[y, z]` shares of `b`, in order) extruded across the shares
/// `x` of the box width, when it is a simple polygon and `budget` can pay.
fn add_side(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    outline: &[[f32; 2]],
    x: [f32; 2],
    colour: Colour,
) {
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[y, z]| {
            let p = b.point_at([0.0, y, z]);
            [p[1], p[2]]
        })
        .collect();
    let span = b.point_at([x[0], 0.0, 0.0])[0]..b.point_at([x[1], 0.0, 0.0])[0];
    if let Ok(profile) = Profile::poly(&points)
        && let Ok(solid) = Solid::extrude(&profile, Axis::X, span, Caps::Both)
    {
        add(m, budget, solid, colour);
    }
}

/// Adds the front-facing polygon `outline` (`[x, y]` shares of `b`, in order) as a slab from
/// the `z` share `z[0]` to `z[1]`, when it is a simple polygon and `budget` can pay.
fn add_front(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    outline: &[[f32; 2]],
    z: [f32; 2],
    colour: Colour,
) {
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[x, y]| {
            let p = b.point_at([x, y, 0.0]);
            [p[0], p[1]]
        })
        .collect();
    let span = b.point_at([0.0, 0.0, z[0]])[2]..b.point_at([0.0, 0.0, z[1]])[2];
    if let Ok(profile) = Profile::poly(&points)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Z, span, Caps::Both)
    {
        add(m, budget, solid, colour);
    }
}

/// Adds an arched slab `w` by `h` shares of the box width and height, standing at the share
/// `at` (`x`, `y`) of `b`, from the `z` share `z[0]` to `z[1]`, when `budget` can pay.
fn add_arch(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    at: [f32; 2],
    size: [f32; 2],
    z: [f32; 2],
    colour: Colour,
) {
    let (w, h) = (size[0] * b.width(), size[1] * b.height());
    let foot = b.point_at([at[0], at[1], 0.0]);
    let span = b.point_at([0.0, 0.0, z[0]])[2]..b.point_at([0.0, 0.0, z[1]])[2];
    if let Ok(profile) = Profile::arch(w, h, 0.55 * h, 2)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Z, span, Caps::Both)
    {
        add(m, budget, solid.translate([foot[0], foot[1], 0.0]), colour);
    }
}

/// The corners of a `sides`-gon with half extents `r` about `c`, as `[x, y]` shares, turned half
/// a step so its top and bottom edges are flat.
fn polygon(c: [f32; 2], r: [f32; 2], sides: u8) -> Vec<[f32; 2]> {
    (0..sides)
        .map(|k| {
            let angle = TAU * (f32::from(k) + 0.5) / f32::from(sides);
            [c[0] + r[0] * angle.cos(), c[1] + r[1] * angle.sin()]
        })
        .collect()
}

/// The Bulldog Cafe in `b`, facing `+z`, after the replica at the Idle Hour café: a round cream
/// bulldog with a big ten-sided head, ringed round eyes, a dark frowning jowl line and black
/// nose over a cream muzzle, small ears, a pipe held at the left of the mouth, thick front legs
/// either side of an arched green glazed doorway, and splayed paws with toes.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn bulldog_cafe(b: Box3, budget: &mut Budget, m: &mut Model) {
    let coat = CREAM;
    add_side(
        m,
        budget,
        b,
        &[
            [0.03, 0.0],
            [0.03, 0.84],
            [0.56, 0.84],
            [0.56, 0.62],
            [0.42, 0.36],
            [0.38, 0.18],
            [0.22, 0.0],
        ],
        [0.20, 0.80],
        coat,
    );
    add_front(
        m,
        budget,
        b,
        &[
            [0.10, 0.03],
            [0.10, 0.30],
            [0.16, 0.50],
            [0.28, 0.62],
            [0.72, 0.62],
            [0.84, 0.50],
            [0.90, 0.30],
            [0.90, 0.03],
        ],
        [0.52, 0.84],
        coat,
    );
    add_front(
        m,
        budget,
        b,
        &[
            [0.30, 0.95],
            [0.70, 0.95],
            [0.86, 0.84],
            [0.92, 0.66],
            [0.84, 0.46],
            [0.66, 0.34],
            [0.34, 0.34],
            [0.16, 0.46],
            [0.08, 0.66],
            [0.14, 0.84],
        ],
        [0.54, 0.90],
        coat,
    );
    add_box(
        m,
        budget,
        b,
        [0.34, 0.38, 0.90],
        [0.66, 0.58, 0.96],
        coat.lighter(0.15),
    );
    add_front(
        m,
        budget,
        b,
        &[
            [0.25, 0.36],
            [0.24, 0.52],
            [0.36, 0.60],
            [0.64, 0.60],
            [0.76, 0.52],
            [0.75, 0.36],
            [0.66, 0.38],
            [0.66, 0.48],
            [0.50, 0.52],
            [0.34, 0.48],
            [0.34, 0.38],
        ],
        [0.96, 0.972],
        swatch::GLASS,
    );
    add_front(
        m,
        budget,
        b,
        &[[0.41, 0.61], [0.59, 0.61], [0.55, 0.52], [0.45, 0.52]],
        [0.972, 0.985],
        swatch::BLACK,
    );
    for cx in [0.31f32, 0.69] {
        add_front(
            m,
            budget,
            b,
            &polygon([cx, 0.71], [0.12, 0.10], 8),
            [0.90, 0.912],
            MASK,
        );
        add_front(
            m,
            budget,
            b,
            &polygon([cx, 0.71], [0.085, 0.07], 8),
            [0.912, 0.924],
            swatch::WHITE,
        );
        add_front(
            m,
            budget,
            b,
            &polygon([cx + 0.015 * (0.5 - cx).signum(), 0.71], [0.04, 0.035], 6),
            [0.924, 0.936],
            swatch::BLACK,
        );
    }
    for flip in [-1.0f32, 1.0] {
        let x = |dx: f32| 0.5 + flip * dx;
        add_front(
            m,
            budget,
            b,
            &[
                [x(0.34), 0.92],
                [x(0.40), 0.99],
                [x(0.28), 0.99],
                [x(0.22), 0.88],
            ],
            [0.62, 0.74],
            coat.darker(0.12),
        );
    }
    add_arch(
        m,
        budget,
        b,
        [0.5, 0.03],
        [0.32, 0.31],
        [0.84, 0.855],
        swatch::GREEN,
    );
    add_arch(
        m,
        budget,
        b,
        [0.5, 0.05],
        [0.22, 0.24],
        [0.855, 0.866],
        swatch::GLASS,
    );
    for (lo, hi) in [(0.14, 0.30), (0.70, 0.86)] {
        add_box(m, budget, b, [lo, 0.03, 0.76], [hi, 0.34, 0.86], coat);
        add_taper(
            m,
            budget,
            b,
            [lo - 0.02, 0.03, 0.86],
            [hi + 0.02, 0.13, 1.0],
            [0.12, 0.12, 0.0, 0.40],
            coat,
        );
    }
    add_taper(
        m,
        budget,
        b,
        [0.05, 0.62, 0.88],
        [0.19, 0.86, 1.0],
        [0.10, 0.10, 0.0, 0.0],
        swatch::WOOD,
    );
    let (from, to) = (
        b.point_at([0.12, 0.64, 0.95]),
        b.point_at([0.30, 0.50, 0.95]),
    );
    m.try_add(budget, strut(from, to, 0.04 * b.width(), swatch::WOOD));
    for x in [0.21f32, 0.30, 0.67, 0.76] {
        add_box(
            m,
            budget,
            b,
            [x, 0.125, 0.90],
            [x + 0.012, 0.135, 1.0],
            coat.darker(0.25),
        );
    }
    for cx in [0.29f32, 0.67] {
        add_box(
            m,
            budget,
            b,
            [cx, 0.76, 0.925],
            [cx + 0.045, 0.80, 0.94],
            swatch::WHITE,
        );
    }
}
