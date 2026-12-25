//! The targets (#3449).

use super::Style;
use super::at;
use crate::prelude::*;
use crate::solid::rod;

/// The bullseye board's navy face.
const NAVY: Colour = Colour::rgb(46, 56, 110);
/// The bullseye's cream trim, rings and corner diamonds.
const CREAM: Colour = Colour::rgb(214, 190, 170);
/// The archery boss's darker straw body.
const STRAW: Colour = Colour::rgb(170, 130, 95);

/// Builds the `style` of this kind into `m`.
pub(super) fn build(bounds: Box3, budget: &mut Budget, m: &mut Model, style: Style) {
    match style {
        Style::Bullseye => bullseye(bounds, budget, m),
        Style::Archery => archery(bounds, budget, m),
        _ => {}
    }
}

/// A closed box from `lo` to `hi` in box shares, in `colour`.
fn add_box(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    if let Ok(b) = Box3::try_new(bounds.point_at(lo), bounds.point_at(hi))
        && b.has_volume()
    {
        m.try_add_solid(budget, Solid::box_(b), colour, Look::Flat);
    }
}

/// A closed plate of `[x, y]` `outline` between `z` shares, in `colour`.
fn add_plate_z(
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

/// A closed plate of `[y, z]` `outline` between `x` shares, in `colour`.
fn add_plate_x(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    outline: &[[f32; 2]],
    x: [f32; 2],
    colour: Colour,
) {
    if let Some(solid) = Solid::plate(bounds, Axis::X, outline, x) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// A closed plate of `[x, z]` `outline` between `y` shares, in `colour`.
fn add_plate_y(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    outline: &[[f32; 2]],
    y: [f32; 2],
    colour: Colour,
) {
    if let Some(solid) = Solid::plate(bounds, Axis::Y, outline, y) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// A regular `sides`-gon outline about `centre`, `radius` wide in `x` and stretched
/// `y_stretch` in `y`, its first corner at `start` radians from `+x`.
fn disc_outline(
    centre: [f32; 2],
    radius: f32,
    sides: usize,
    y_stretch: f32,
    start: f32,
) -> Vec<[f32; 2]> {
    (0..sides)
        .map(|k| {
            let a = start + std::f32::consts::TAU * k as f32 / sides as f32;
            let (sin, cos) = a.sin_cos();
            [
                centre[0] + radius * cos,
                centre[1] + radius * y_stretch * sin,
            ]
        })
        .collect()
}

/// The flat bullseye board with its wedge behind it.
fn bullseye(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    // The board and its wedges first, so they span the box on a small budget.
    add_box(bounds, budget, m, [0.0, 0.0, 0.90], [1.0, 1.0, 0.96], NAVY);
    let wedge = [[0.0, 0.0], [0.0, 0.90], [1.0, 0.90]];
    for x in [[0.0f32, 0.06], [0.94, 1.0]] {
        add_plate_x(bounds, budget, m, &wedge, x, swatch::DARK_RED);
    }
    add_box(
        bounds,
        budget,
        m,
        [0.06, 0.0, 0.0],
        [0.94, 0.07, 0.18],
        swatch::DARK_RED,
    );
    // Concentric discs, each a step further forward, the last reaching z = 1.
    for (radius, front, colour) in [
        (0.40f32, 0.97f32, CREAM),
        (0.30, 0.98, swatch::DARK_BLUE),
        (0.20, 0.99, CREAM),
        (0.11, 1.0, swatch::DARK_RED),
    ] {
        let outline = disc_outline([0.5, 0.5], radius, 20, 1.0, std::f32::consts::FRAC_PI_2);
        add_plate_z(bounds, budget, m, &outline, [0.94, front], colour);
    }
    // The cream trim: four bars inset from the board's edges, chamfered at the corners.
    let top = [[0.03, 0.92], [0.97, 0.92], [0.92, 0.97], [0.08, 0.97]];
    let bottom = [[0.03, 0.08], [0.97, 0.08], [0.92, 0.03], [0.08, 0.03]];
    add_plate_z(bounds, budget, m, &top, [0.96, 0.98], CREAM);
    add_plate_z(bounds, budget, m, &bottom, [0.96, 0.98], CREAM);
    for x in [[0.03f32, 0.08], [0.92, 0.97]] {
        let bar = [[x[0], 0.08], [x[1], 0.08], [x[1], 0.92], [x[0], 0.92]];
        add_plate_z(bounds, budget, m, &bar, [0.96, 0.98], CREAM);
    }
    // A small cream diamond in each corner of the board.
    for centre in [[0.14f32, 0.86f32], [0.86, 0.86], [0.14, 0.14], [0.86, 0.14]] {
        let r = 0.045;
        let diamond = [
            [centre[0], centre[1] + r],
            [centre[0] + r, centre[1]],
            [centre[0], centre[1] - r],
            [centre[0] - r, centre[1]],
        ];
        add_plate_z(bounds, budget, m, &diamond, [0.95, 0.98], CREAM);
    }
    m.ground(GroundKind::Plain, |c| {
        c == NAVY.0 || c == swatch::DARK_BLUE.0
    });
}

/// The round archery boss on its legs, with arrows stuck in it.
fn archery(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let size = bounds.size();
    // A 14-gon with a corner on +x: its top edge falls short of y = 1 by sin(3*TAU/14),
    // so stretch y by that share to reach the top and bottom of the box.
    let y_stretch = 1.0 / (std::f32::consts::TAU * 3.0 / 14.0).sin();
    let boss = disc_outline([0.5, 0.5], 0.5, 14, y_stretch, 0.0);
    add_plate_z(bounds, budget, m, &boss, [0.54, 0.70], STRAW);
    // The legs and front feet next, so they span the box on a small budget.
    for x in [0.15f32, 0.85] {
        m.try_add_solid(
            budget,
            rod(
                at(bounds, [x, 0.04, 0.04]),
                at(bounds, [x, 0.75, 0.58]),
                0.022 * size[0],
                4,
            ),
            swatch::DARK_WOOD,
            Look::Flat,
        );
    }
    for x in [[0.10f32, 0.20], [0.80, 0.90]] {
        add_box(
            bounds,
            budget,
            m,
            [x[0], 0.0, 0.0],
            [x[1], 0.05, 0.40],
            swatch::DARK_WOOD,
        );
    }
    // Two arrows stuck in the boss's black ring, their fletched ends reaching z = 1.
    for centre in [[0.28f32, 0.72f32], [0.72, 0.28]] {
        add_arrow(bounds, budget, m, centre, size);
    }
    // The rings on the boss's front, each a step further forward.
    for (radius, front, colour) in [
        (0.42f32, 0.71f32, swatch::WHITE),
        (0.33, 0.72, swatch::BLACK),
        (0.25, 0.73, swatch::BLUE),
        (0.17, 0.74, swatch::RED),
        (0.08, 0.75, swatch::YELLOW),
    ] {
        let outline = disc_outline([0.5, 0.5], radius, 14, y_stretch, 0.0);
        add_plate_z(bounds, budget, m, &outline, [0.66, front], colour);
    }
    m.ground(GroundKind::Plain, |c| {
        c == swatch::BLUE.0 || c == swatch::DARK_BLUE.0
    });
}

/// One arrow at `centre` shares: a shaft rising out of the boss towards `+z`, with two red
/// fins at its end.
fn add_arrow(bounds: Box3, budget: &mut Budget, m: &mut Model, centre: [f32; 2], size: [f32; 3]) {
    let [cx, cy] = centre;
    let (tx, ty) = (cx + 0.05, cy + 0.07);
    m.try_add_solid(
        budget,
        rod(
            at(bounds, [cx, cy, 0.72]),
            at(bounds, [tx, ty, 0.97]),
            0.012 * size[0],
            4,
        ),
        swatch::WOOD,
        Look::Flat,
    );
    let vertical = [[ty - 0.02, 0.86], [ty, 1.0], [ty + 0.09, 1.0]];
    add_plate_x(
        bounds,
        budget,
        m,
        &vertical,
        [tx - 0.008, tx + 0.008],
        swatch::RED,
    );
    let horizontal = [[tx - 0.02, 0.86], [tx, 1.0], [tx + 0.09, 1.0]];
    add_plate_y(
        bounds,
        budget,
        m,
        &horizontal,
        [ty - 0.008, ty + 0.008],
        swatch::RED,
    );
}
