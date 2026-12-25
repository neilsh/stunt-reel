//! Three benches, chosen by `style`: a bus-stop advert bench, a rustic beam on a lawn strip,
//! and a green-slatted park bench on dark cast-iron ends. Sitter faces `+z` on the advert and
//! slatted benches; the beam runs along `z`.

use super::Style;
use crate::parts::mark::{On, mark, rect};
use crate::prelude::*;
use crate::solid::taper_box;

/// Builds it into `m`, spending from `budget` in piece order.
pub(super) fn bench(bounds: Box3, style: Style, budget: &mut Budget, m: &mut Model) {
    match style {
        Style::Advert => advert(bounds, budget, m),
        Style::Beam => beam_bench(bounds, budget, m),
        Style::Slatted => slatted(bounds, budget, m),
    }
}

/// Adds a box from `lo` to `hi` when `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    m.try_add_box(budget, lo, hi, colour);
}

/// Adds a chamfer-topped box from `lo` to `hi`.
fn add_taper(
    m: &mut Model,
    budget: &mut Budget,
    lo: [f32; 3],
    hi: [f32; 3],
    insets: [f32; 4],
    colour: Colour,
) {
    m.try_add_solid(
        budget,
        taper_box(insets, true).fit(lo, hi),
        colour,
        Look::Flat,
    );
}

/// Adds a square beam from `a` to `b`, its sides square to `across`.
fn add_beam(
    m: &mut Model,
    budget: &mut Budget,
    a: [f32; 3],
    b: [f32; 3],
    across: [f32; 3],
    half: f32,
    colour: Colour,
) {
    m.try_add_solid(budget, Solid::beam(a, b, across, half), colour, Look::Flat);
}

/// Adds an eight-sided prism along `z`, centred on `x` at half-width `rx` (a share of the
/// width) and on `cy` at half-height `ry` (a share of the height), between fractional depths.
fn add_octagon(m: &mut Model, budget: &mut Budget, bounds: Box3, shape: [f32; 5], colour: Colour) {
    let [z0, z1, cy, rx, ry] = shape;
    let [width, height, depth] = bounds.size();
    let min = bounds.min();
    let ring = |fz: f32| -> Vec<[f32; 3]> {
        (0..8u32)
            .map(|k| {
                let angle = std::f32::consts::FRAC_PI_8 + std::f32::consts::TAU * k as f32 / 8.0;
                let (sin, cos) = angle.sin_cos();
                [
                    (0.5 + rx * cos).mul_add(width, min[0]),
                    (cy + ry * sin).mul_add(height, min[1]),
                    fz.mul_add(depth, min[2]),
                ]
            })
            .collect()
    };
    if let Ok(solid) = Solid::loft(
        &[ring(z0), ring(z1)],
        Caps::Both,
        crate::solid::SideShading::Faceted,
    ) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// Extrudes a `[y, z]` profile along `x` from `x0` to `x1` as one closed solid.
fn add_frame_x(
    m: &mut Model,
    budget: &mut Budget,
    x0: f32,
    x1: f32,
    profile_yz: &[[f32; 2]],
    colour: Colour,
) {
    let Ok(profile) = Profile::poly(profile_yz) else {
        return;
    };
    if let Ok(solid) = Solid::extrude(&profile, Axis::X, x0..x1, Caps::Both) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// The bus-stop bench: a framed advert board behind a two-plank seat on staple end frames.
fn advert(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let at = |fx: f32, fy: f32, fz: f32| {
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(depth, bounds.min()[2]),
        ]
    };
    let frame = swatch::OCHRE;

    // The advert board first: a green back reaching the top and both sides, then a pale face
    // plate embedded in it and standing proud of its front, carrying the cup pictogram painted
    // on its front face.
    add_box(m, budget, at(0.0, 0.40, 0.0), at(1.0, 1.0, 0.12), frame);
    let mut board = Model::new();
    add_box(
        &mut board,
        &mut Budget(u32::MAX),
        at(0.07, 0.47, 0.09),
        at(0.93, 0.95, 0.17),
        swatch::WALL,
    );
    pictogram(bounds, &mut board);
    m.try_add(budget, board);

    // Two wide seat planks between the end frames: the rear one's back third is buried in the
    // board, the front one reaches the box front, and each end is buried in a frame leg.
    for (fz0, fz1) in [(0.10f32, 0.47f32), (0.53, 1.0)] {
        add_taper(
            m,
            budget,
            at(0.03, 0.43, fz0),
            at(0.97, 0.51, fz1),
            [0.05, 0.05, 0.08, 0.08],
            swatch::WOOD,
        );
    }

    // Staple end frames (legs and armrest in one chamfered plate), their backs buried in the
    // board and their inner legs under the seat planks.
    let profile: Vec<[f32; 2]> = [
        (0.09f32, 0.0f32),
        (0.09, 0.74),
        (0.97, 0.74),
        (0.97, 0.0),
        (0.85, 0.0),
        (0.85, 0.66),
        (0.25, 0.66),
        (0.25, 0.0),
    ]
    .iter()
    .map(|&(fz, fy)| {
        let p = at(0.0, fy, fz);
        [p[1], p[2]]
    })
    .collect();
    for (fx0, fx1) in [(0.0f32, 0.07f32), (0.93, 1.0)] {
        add_frame_x(
            m,
            budget,
            at(fx0, 0.0, 0.0)[0],
            at(fx1, 0.0, 0.0)[0],
            &profile,
            frame,
        );
    }

    // Paint all over, so no level face draws as water or lawn in the modern look.
    m.ground(GroundKind::Plain, |_| true);
}

/// Paints the cup pictogram on the face plate's front face in `board`: a tapered cup with a rim
/// band and saucer, a C handle and two steam strokes, none overlapping another mark.
fn pictogram(bounds: Box3, board: &mut Model) {
    let [width, height, depth] = bounds.size();
    let mut lay = |ring: &[[f32; 2]], colour: Colour| {
        mark(bounds, On::Front(0.17), 0.002, ring, colour).lay(board, &mut Budget(u32::MAX));
    };
    // Cup: narrow at the foot, flaring to the rim.
    lay(
        &[[0.41, 0.52], [0.59, 0.52], [0.63, 0.72], [0.37, 0.72]],
        swatch::RED,
    );
    lay(&rect([0.35, 0.65], [0.72, 0.78]), swatch::DARK_RED);
    // Saucer: the strip beside the cup's foot stays level with the cup, the rest sits below it.
    lay(&rect([0.33, 0.67], [0.49, 0.52]), swatch::DARK_RED);
    lay(&rect([0.33, 0.408], [0.52, 0.53]), swatch::DARK_RED);
    lay(&rect([0.592, 0.67], [0.52, 0.53]), swatch::DARK_RED);
    // Handle: three convex pieces of the C, their inner edges on the cup's flank (the cup's
    // right edge runs from (0.59, 0.52) to (0.63, 0.72)), so none overlaps the cup.
    lay(
        &[[0.616, 0.65], [0.71, 0.65], [0.71, 0.70], [0.626, 0.70]],
        swatch::RED,
    );
    lay(&rect([0.66, 0.71], [0.61, 0.65]), swatch::RED);
    lay(
        &[[0.598, 0.56], [0.71, 0.56], [0.71, 0.61], [0.608, 0.61]],
        swatch::RED,
    );
    // Two steam strokes rising from the rim band's top edge, each a leaning parallelogram.
    let steam_half = 0.008f32.min(width / 40.0).min(depth / 20.0);
    for (x_bottom, x_top) in [(0.435f32, 0.41f32), (0.555, 0.58)] {
        let (dx, dy) = ((x_top - x_bottom) * width, 0.15 * height);
        let len = dx.hypot(dy).max(f32::EPSILON);
        let (px, py) = (
            -dy / len * steam_half / width,
            dx / len * steam_half / height,
        );
        lay(
            &[
                [x_bottom + px, 0.78 + py],
                [x_top + px, 0.93 + py],
                [x_top - px, 0.93 - py],
                [x_bottom - px, 0.78 - py],
            ],
            swatch::GREY,
        );
    }
}

/// The rustic bench: one raised eight-sided beam, its top the box top, on two braced posts over
/// a grass strip covering the whole footprint.
fn beam_bench(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let at = |fx: f32, fy: f32, fz: f32| {
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(depth, bounds.min()[2]),
        ]
    };
    let cy = 0.83f32;
    let top_sin = std::f32::consts::FRAC_PI_8.sin(); // sin of 67.5 degrees is cos of 22.5.
    let beam_ry = (1.0 - cy) / top_sin.cos();
    let beam_rx = 0.15f32;

    // The lawn strip first, bevelled at its top edge, covering the whole footprint.
    add_taper(
        m,
        budget,
        at(0.0, 0.0, 0.0),
        at(1.0, 0.14, 1.0),
        [0.08, 0.08, 0.08, 0.08],
        swatch::GRASS,
    );

    // The beam along `z`, its broad top facet the top of the box.
    add_octagon(
        m,
        budget,
        bounds,
        [0.015, 0.985, cy, beam_rx, beam_ry],
        swatch::WOOD,
    );

    // Darker stepped end grain at each beam end: a wide dark ring recessed from the box face
    // round a smaller pale heart that reaches it.
    for (z_outer0, z_outer1, z_heart0, z_heart1) in [
        (0.008f32, 0.05f32, 0.0f32, 0.025f32),
        (0.95, 0.992, 0.975, 1.0),
    ] {
        add_octagon(
            m,
            budget,
            bounds,
            [z_outer0, z_outer1, cy, beam_rx * 0.92, beam_ry * 0.92],
            swatch::TRUNK,
        );
        add_octagon(
            m,
            budget,
            bounds,
            [z_heart0, z_heart1, cy, beam_rx * 0.61, beam_ry * 0.61],
            swatch::WOOD.lighter(0.30),
        );
    }

    // Iron straps round the beam over each post and near each end: wider than the beam on the
    // flanks, flattened just under its top facet so no faces share a plane.
    let strap_ry = (0.985 - cy) / top_sin.cos();
    for (fz0, fz1) in [
        (0.115f32, 0.145f32),
        (0.27, 0.33),
        (0.67, 0.73),
        (0.855, 0.885),
    ] {
        add_octagon(
            m,
            budget,
            bounds,
            [fz0, fz1, cy, beam_rx * 1.07, strap_ry],
            swatch::BLACK,
        );
    }

    // Two posts buried in the lawn and in the beam, with diagonal braces from each post into
    // the beam's underside and a rail joining the posts.
    for fz in [0.30f32, 0.70] {
        add_box(
            m,
            budget,
            at(0.41, 0.06, fz - 0.035),
            at(0.59, 0.80, fz + 0.035),
            swatch::DARK_WOOD,
        );
        let brace_half = 0.016f32.min(width / 12.0).min(height / 8.0);
        for side in [-1.0f32, 1.0] {
            add_beam(
                m,
                budget,
                at(0.5, 0.52, fz),
                at(0.5, 0.76, fz + side * 0.14),
                [1.0, 0.0, 0.0],
                brace_half,
                swatch::DARK_WOOD,
            );
        }
    }
    add_box(
        m,
        budget,
        at(0.43, 0.24, 0.24),
        at(0.57, 0.32, 0.76),
        swatch::DARK_WOOD,
    );

    m.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
    m.ground(GroundKind::Plain, |c| c != swatch::GRASS.0);
}

/// The park bench: green seat and reclined back slats on two dark end frames whose armrests
/// curve in a few segments over splayed feet.
fn slatted(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let at = |fx: f32, fy: f32, fz: f32| {
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(depth, bounds.min()[2]),
        ]
    };
    let iron = swatch::BLACK;

    // The end frames first: one extruded plate per end tracing a reclined back upright, a
    // segmented curved armrest, and splayed feet. Each reaches the top, front and back faces.
    let profile: Vec<[f32; 2]> = [
        (0.00f32, 0.00f32),
        (0.00, 0.96),
        (0.07, 1.00),
        (0.28, 0.97),
        (0.52, 0.94),
        (0.76, 0.90),
        (0.96, 0.85),
        (1.00, 0.00),
        (0.76, 0.00),
        (0.82, 0.72),
        (0.58, 0.80),
        (0.34, 0.84),
        (0.20, 0.86),
        (0.26, 0.40),
        (0.24, 0.00),
    ]
    .iter()
    .map(|&(fz, fy)| {
        let p = at(0.0, fy, fz);
        [p[1], p[2]]
    })
    .collect();
    for (fx0, fx1) in [(0.0f32, 0.045f32), (0.955, 1.0)] {
        add_frame_x(
            m,
            budget,
            at(fx0, 0.0, 0.0)[0],
            at(fx1, 0.0, 0.0)[0],
            &profile,
            iron,
        );
    }

    // Seat bearers along `z` at each end, their ends buried in the frame legs, standing a
    // little proud of the frames' inner faces for the slats to rest on.
    for (fx0, fx1) in [(0.0f32, 0.11f32), (0.89, 1.0)] {
        add_box(m, budget, at(fx0, 0.38, 0.08), at(fx1, 0.45, 0.92), iron);
    }

    // Four green seat slats along `x`, chamfered at the ends, buried in the bearers below.
    for (fz0, fz1) in [(0.12f32, 0.29f32), (0.33, 0.50), (0.54, 0.71), (0.75, 0.92)] {
        add_taper(
            m,
            budget,
            at(0.03, 0.42, fz0),
            at(0.97, 0.51, fz1),
            [0.04, 0.04, 0.06, 0.06],
            swatch::GREEN,
        );
    }

    // Three green back slats reclined against the frames' back uprights, their backs buried
    // in the uprights at the ends.
    let dir_raw = [0.0, 0.16 * height, -0.04 * depth];
    let norm = (dir_raw[1] * dir_raw[1] + dir_raw[2] * dir_raw[2])
        .sqrt()
        .max(1e-6);
    let up = [0.0, dir_raw[1] / norm, dir_raw[2] / norm];
    let fwd = [0.0, -up[2], up[1]];
    let half_w = 0.04 * height;
    let half_t = 0.014 * height;
    for (fy, fz) in [(0.60f32, 0.245f32), (0.76, 0.225), (0.92, 0.185)] {
        let centre = at(0.5, fy, fz);
        let corner = |x: f32, along: f32, across: f32| {
            [
                x,
                centre[1] + along * up[1] + across * fwd[1],
                centre[2] + along * up[2] + across * fwd[2],
            ]
        };
        let ring = |x: f32| {
            vec![
                corner(x, half_w, half_t),
                corner(x, -half_w, half_t),
                corner(x, -half_w, -half_t),
                corner(x, half_w, -half_t),
            ]
        };
        let x_lo = at(0.03, 0.0, 0.0)[0];
        let x_hi = at(0.97, 0.0, 0.0)[0];
        if let Ok(solid) = Solid::loft(
            &[ring(x_lo), ring(x_hi)],
            Caps::Both,
            crate::solid::SideShading::Faceted,
        ) {
            m.try_add_solid(budget, solid, swatch::GREEN, Look::Flat);
        }
    }

    // Paint all over, so no level face draws as water or lawn in the modern look.
    m.ground(GroundKind::Plain, |_| true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::corners_in;
    use stunt_core::world::OpenModelMesh;

    fn build(style: Style, size: [f32; 3], budget: u32) -> OpenModelMesh {
        let bounds = Box3::try_new([0.0; 3], size).expect("a box");
        let mut m = Model::new();
        let mut budget = Budget(budget);
        bench(bounds, style, &mut budget, &mut m);
        m.finish(size)
    }

    const STYLES: [(Style, [f32; 3], u32); 3] = [
        (Style::Advert, [1.28, 0.60, 0.43], 200),
        (Style::Beam, [0.50, 0.40, 1.20], 460),
        (Style::Slatted, [1.84, 0.85, 0.61], 240),
    ];

    #[test]
    fn no_style_flickers() {
        for (style, size, budget) in STYLES {
            let mesh = build(style, size, budget);
            assert_eq!(
                coplanar_colour_overlaps(&mesh, 1e-4),
                Vec::<String>::new(),
                "{style:?}"
            );
        }
    }

    #[test]
    fn every_piece_is_drawn_at_the_style_budget() {
        for (style, size, budget) in STYLES {
            let mesh = build(style, size, budget);
            let generous = build(style, size, 10_000);
            assert!(!mesh.triangles.is_empty(), "{style:?}");
            assert_eq!(
                mesh.triangles.len(),
                generous.triangles.len(),
                "{style:?} at budget {budget}"
            );
        }
    }

    #[test]
    fn the_advert_cup_is_painted_on_the_boards_front_face() {
        let (style, size, budget) = STYLES[0];
        let mesh = build(style, size, budget);
        let cup = corners_in(&mesh, swatch::RED);
        assert!(!cup.is_empty(), "the cup pictogram");
        let depth = size[2];
        // The face plate's front sits at 0.17 of the depth; the pictogram lies on it (plus a
        // decal's lift), not proud of it.
        let face_z = -depth / 2.0 + 0.17 * depth;
        for p in &cup {
            assert!(
                (p[2] - face_z).abs() < 0.0035,
                "cup corner off the board face: {p:?}"
            );
        }
        let steam = corners_in(&mesh, swatch::GREY);
        assert!(
            steam.iter().any(|p| p[1] > 0.78 * size[1]),
            "the steam strokes above the rim"
        );
        assert!(
            steam.iter().all(|p| (p[2] - face_z).abs() < 0.0035),
            "the steam lies on the board face"
        );
        let board = corners_in(&mesh, swatch::WALL);
        assert!(!board.is_empty(), "the pale face plate");
        assert!(
            (board.iter().map(|p| p[1]).fold(0.0f32, f32::max) - size[1]).abs() < 0.2 * size[1],
            "the board rises near the top"
        );
    }

    #[test]
    fn the_beam_runs_over_the_whole_lawn_strip_to_the_box_top() {
        let (style, size, budget) = STYLES[1];
        let mesh = build(style, size, budget);
        let grass = corners_in(&mesh, swatch::GRASS);
        assert!(!grass.is_empty(), "the lawn strip");
        for axis in [0, 2] {
            let lo = if axis == 0 {
                -size[0] / 2.0
            } else {
                -size[2] / 2.0
            };
            let hi = -lo;
            assert!(
                grass.iter().any(|p| (p[axis] - lo).abs() < 1e-4),
                "grass reaches the low side on axis {axis}"
            );
            assert!(
                grass.iter().any(|p| (p[axis] - hi).abs() < 1e-4),
                "grass reaches the high side on axis {axis}"
            );
        }
        let beam = corners_in(&mesh, swatch::WOOD);
        assert!(!beam.is_empty(), "the timber beam");
        assert!(
            (beam.iter().map(|p| p[1]).fold(0.0f32, f32::max) - size[1]).abs() < 1e-4,
            "the beam's top is the box top"
        );
        assert!(
            beam.iter().any(|p| p[1] > 0.9 * size[1]),
            "the beam sits high over its posts"
        );
    }

    #[test]
    fn the_slatted_back_slats_recline_and_the_seat_sits_low() {
        let (style, size, budget) = STYLES[2];
        let mesh = build(style, size, budget);
        let green = corners_in(&mesh, swatch::GREEN);
        assert!(!green.is_empty(), "the green slats");
        let seat = green.iter().filter(|p| p[1] < 0.55 * size[1]).count();
        let back = green.iter().filter(|p| p[1] >= 0.55 * size[1]).count();
        assert!(seat > 0 && back > 0, "seat and back slats: {seat} {back}");
        let seat_front = green
            .iter()
            .filter(|p| p[1] < 0.55 * size[1])
            .map(|p| p[2])
            .fold(f32::NEG_INFINITY, f32::max);
        let back_top = green
            .iter()
            .filter(|p| p[1] > 0.85 * size[1])
            .map(|p| p[2])
            .fold(f32::INFINITY, f32::min);
        assert!(
            back_top < seat_front,
            "the back reclines away from the seat front"
        );
        let frames = corners_in(&mesh, swatch::BLACK);
        assert!(!frames.is_empty(), "the cast-iron ends");
        assert!(
            (frames.iter().map(|p| p[1]).fold(0.0f32, f32::max) - size[1]).abs() < 1e-4,
            "an end frame reaches the top"
        );
    }
}
