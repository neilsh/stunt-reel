//! The models of the landmark kinds.

use crate::prelude::*;
use crate::solid::{Caps, taper_box};

use super::{add, add_box, part};

/// The bulldog's dark brown mask: brow patches, ears and jowls.
const MASK: Colour = swatch::ROOF_WOOD;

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

/// The Bulldog Cafe in `b`, facing `+z`, spending `budget` in the order below (the last pieces
/// drop first): a body whose back slopes down to the haunches, chest with sloped shoulders and
/// an arched green doorway, a head with a sloping brow, dark brow patches, jowls and rose ears,
/// splayed paws and a pipe at the jaw.
pub(super) fn bulldog_cafe(b: Box3, budget: &mut Budget, m: &mut Model) {
    let coat = swatch::WALL;
    add_side(
        m,
        budget,
        b,
        &[
            [0.03, 0.0],
            [0.03, 0.82],
            [0.72, 0.82],
            [0.74, 0.64],
            [0.56, 0.36],
            [0.50, 0.16],
            [0.30, 0.0],
        ],
        [0.18, 0.82],
        coat,
    );
    add_taper(
        m,
        budget,
        b,
        [0.12, 0.03, 0.52],
        [0.88, 0.74, 0.84],
        [0.16, 0.16, 0.0, 0.0],
        coat,
    );
    add_taper(
        m,
        budget,
        b,
        [0.16, 0.50, 0.60],
        [0.84, 0.92, 0.92],
        [0.10, 0.10, 0.10, 0.24],
        coat,
    );
    add_arch(
        m,
        budget,
        b,
        [0.5, 0.03],
        [0.26, 0.36],
        [0.84, 0.855],
        swatch::GREEN,
    );
    add_arch(
        m,
        budget,
        b,
        [0.5, 0.05],
        [0.16, 0.22],
        [0.855, 0.866],
        swatch::GLASS,
    );
    add_taper(
        m,
        budget,
        b,
        [0.26, 0.46, 0.84],
        [0.74, 0.70, 0.97],
        [0.20, 0.20, 0.0, 0.30],
        MASK,
    );
    for (cx, flip) in [(0.34f32, 1.0f32), (0.66, -1.0)] {
        add_front(
            m,
            budget,
            b,
            &[
                [cx - 0.10, 0.80],
                [cx - 0.01 * flip, 0.88],
                [cx + 0.10, 0.80],
                [cx + 0.02 * flip, 0.71],
            ],
            [0.9, 0.915],
            MASK,
        );
    }
    for cx in [0.34f32, 0.66] {
        add_front(
            m,
            budget,
            b,
            &[[cx - 0.05, 0.80], [cx, 0.84], [cx + 0.05, 0.80], [cx, 0.76]],
            [0.915, 0.93],
            swatch::WHITE,
        );
    }
    add_taper(
        m,
        budget,
        b,
        [0.14, 0.84, 0.62],
        [0.28, 0.98, 0.78],
        [0.0, 0.6, 0.2, 0.2],
        MASK,
    );
    add_taper(
        m,
        budget,
        b,
        [0.72, 0.84, 0.62],
        [0.86, 0.98, 0.78],
        [0.6, 0.0, 0.2, 0.2],
        MASK,
    );
    add_taper(
        m,
        budget,
        b,
        [0.18, 0.03, 0.80],
        [0.40, 0.12, 0.98],
        [0.15, 0.15, 0.0, 0.45],
        coat,
    );
    add_taper(
        m,
        budget,
        b,
        [0.60, 0.03, 0.80],
        [0.82, 0.12, 0.98],
        [0.15, 0.15, 0.0, 0.45],
        coat,
    );
    add_box(
        m,
        budget,
        b,
        [0.60, 0.58, 0.90],
        [0.68, 0.63, 1.0],
        swatch::WOOD,
    );
    add_taper(
        m,
        budget,
        b,
        [0.58, 0.63, 0.93],
        [0.70, 0.78, 1.0],
        [0.12, 0.12, 0.12, 0.12],
        swatch::WOOD,
    );
    add_box(
        m,
        budget,
        b,
        [0.44, 0.66, 0.96],
        [0.56, 0.72, 0.972],
        swatch::BLACK,
    );
}
