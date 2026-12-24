//! A ferris wheel on A-frames with hanging gondolas: two twelve-sided red rims on a chunky
//! chrome hub, thin spokes, cross bars at eight pivot points, eight upright tub gondolas with
//! pyramid canopies in alternating red, yellow, blue and green, A-frames on foot pads at the
//! `x` ends, and a low stepped boarding platform under the bottom gondola.

use crate::prelude::*;
use crate::solid::{Round, SideShading, taper_box};

/// Nominal metres the fractions are measured in: the box itself, so every named size below
/// (`pt` offsets) is a real length on the real box and a share of it on any other.
const NOMINAL: [f32; 3] = [1.88, 7.50, 7.50];
/// The hub height and the rim centreline radius, in nominal metres. Centreline plus the rim
/// section's radial half (0.15) puts the top of the rim at the box top, and a side gondola's
/// tub (half-depth 0.40) reaches the box ends in `z`.
const HUB_Y: f32 = 4.0;
const RIM_R: f32 = 3.35;
/// The `x` offset of each rim's centreline from the middle.
const RIM_X: f32 = 0.36;

/// Builds the ferris wheel into `m`, spending from `budget` in piece order, so one rim and
/// two diagonal foot pads alone (120 triangles) already touch every face of the box.
pub(super) fn ferris_wheel(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let scale = [width / NOMINAL[0], height / NOMINAL[1], depth / NOMINAL[2]];
    let [sx, sy, sz] = scale;
    let centre = [
        f32::midpoint(bounds.min()[0], bounds.max()[0]),
        bounds.min()[1],
        f32::midpoint(bounds.min()[2], bounds.max()[2]),
    ];
    // A point by nominal metres from the box's floor centre.
    let pt = |dx: f32, dy: f32, dz: f32| {
        [
            centre[0] + dx * sx,
            centre[1] + dy * sy,
            centre[2] + dz * sz,
        ]
    };
    let hub = pt(0.0, HUB_Y, 0.0);
    // A point on the rim centreline at `angle` (0 along `+z`, a quarter turn up) and rim `x`.
    let on_rim = |x: f32, angle: f32| {
        let (sin, cos) = angle.sin_cos();
        pt(x, HUB_Y + RIM_R * sin, RIM_R * cos)
    };
    let rim = |x: f32| {
        let section = [
            [0.15 * sy, 0.0],
            [0.0, 0.09 * sx],
            [-0.15 * sy, 0.0],
            [0.0, -0.09 * sx],
        ];
        let path: Vec<_> = (0..12u32)
            .map(|k| (on_rim(x, std::f32::consts::TAU * k as f32 / 12.0), 1.0))
            .collect();
        Solid::sweep(
            &section,
            &path,
            [1.0, 0.0, 0.0],
            Ends::Closed,
            SideShading::Faceted,
        )
    };
    let pad = |x_lo: f32, x_hi: f32, z_lo: f32, z_hi: f32| {
        taper_box([0.15; 4], true).fit(pt(x_lo, 0.0, z_lo), pt(x_hi, 0.14, z_hi))
    };

    // One rim and two diagonal foot pads first: the rim's top is the box top, the pads give
    // both `x` ends, both `z` ends and the floor, all within the 120-triangle floor budget.
    if let Ok(rim) = rim(-RIM_X) {
        m.try_add_solid(budget, rim, swatch::RED, Look::Flat);
    }
    m.try_add_solid(
        budget,
        pad(-0.94, -0.52, -3.75, -2.60),
        swatch::GREY,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        pad(0.52, 0.94, 2.60, 3.75),
        swatch::GREY,
        Look::Flat,
    );
    if let Ok(rim) = rim(RIM_X) {
        m.try_add_solid(budget, rim, swatch::RED, Look::Flat);
    }
    m.try_add_solid(
        budget,
        pad(-0.94, -0.52, 2.60, 3.75),
        swatch::GREY,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        pad(0.52, 0.94, -3.75, -2.60),
        swatch::GREY,
        Look::Flat,
    );

    // An A-frame at each `x` end: legs from the foot pads (their feet buried in the pads) to
    // the hub, tops buried in the axle there.
    for x in [-0.80f32, 0.80] {
        for foot_z in [-2.85f32, 2.85] {
            let foot = pt(x, 0.07, foot_z);
            let apex = pt(x, HUB_Y, 0.0);
            let d = [apex[0] - foot[0], apex[1] - foot[1], apex[2] - foot[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
            let top = [
                apex[0] + d[0] / len * 0.06 * sy,
                apex[1] + d[1] / len * 0.06 * sy,
                apex[2] + d[2] / len * 0.06 * sy,
            ];
            m.try_add_solid(
                budget,
                Solid::beam(foot, top, [1.0, 0.0, 0.0], 0.07 * sy),
                swatch::DARK_BLUE,
                Look::Flat,
            );
        }
    }

    // The axle along `x` through the hub, its ends buried in the A-frame apexes, and the
    // chunky hub barrel between and proud of the rims.
    m.try_add_solid(
        budget,
        Solid::beam(
            pt(-0.88, HUB_Y, 0.0),
            pt(0.88, HUB_Y, 0.0),
            [0.0, 0.0, 1.0],
            0.09 * sy,
        ),
        swatch::GREY,
        Look::Flat,
    );
    let round = Round {
        axis: Axis::X,
        centre: hub,
        radii: [0.26 * sz, 0.26 * sy],
        sides: 12,
        turn: 0.0,
    };
    if let Ok(hub_barrel) = Solid::revolve(
        round,
        &[[-0.52 * sx, 1.0], [0.52 * sx, 1.0]],
        Caps::Both,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, hub_barrel, swatch::CHROME, Look::Gouraud);
    }

    // Thin spokes from inside the hub barrel to each rim vertex, ends buried in the rim.
    for x in [-RIM_X, RIM_X] {
        for k in 0..12u32 {
            let angle = std::f32::consts::TAU * k as f32 / 12.0;
            let (sin, cos) = angle.sin_cos();
            m.try_add_solid(
                budget,
                Solid::beam(
                    pt(x, HUB_Y + 0.05 * sin, 0.05 * cos),
                    on_rim(x, angle),
                    [1.0, 0.0, 0.0],
                    0.03 * sy,
                ),
                swatch::GREY,
                Look::Flat,
            );
        }
    }

    // Eight cross bars between the rims at the gondola pivots, each carrying one gondola
    // hanging upright below it: hanger rods buried in the bar and in the tub floor, a pyramid
    // canopy on the rods, an open channel tub, a seat buried in its walls and floor, and a
    // backrest on the side away from where it faces. The drop from pivot to tub bottom is
    // 0.50 m, so the bottom gondola (pivot at `y` 0.65) clears the platform top (`y` 0.12).
    for k in 0..8u32 {
        let angle = std::f32::consts::TAU * k as f32 / 8.0;
        let (sin, cos) = angle.sin_cos();
        let pivot_y = HUB_Y + RIM_R * sin;
        let pivot_z = RIM_R * cos;
        let colour = match k % 4 {
            1 => swatch::YELLOW,
            2 => swatch::BLUE,
            3 => swatch::GREEN,
            _ => swatch::RED,
        };
        m.try_add_solid(
            budget,
            Solid::beam(
                pt(-0.41, pivot_y, pivot_z),
                pt(0.41, pivot_y, pivot_z),
                [0.0, 0.0, 1.0],
                0.035 * sy,
            ),
            swatch::NAVY_GREY,
            Look::Flat,
        );
        if let Ok(tub) = Solid::channel(0.62, 0.26, 0.07, 0.07, 0.80) {
            let tub = tub.scale(scale).translate([
                centre[0],
                centre[1] + (pivot_y - 0.50) * sy,
                centre[2] + pivot_z * sz,
            ]);
            m.try_add_solid(budget, tub, colour, Look::Flat);
        }
        m.try_add_solid(
            budget,
            taper_box([0.5; 4], true).fit(
                pt(-0.42, pivot_y - 0.20, pivot_z - 0.38),
                pt(0.42, pivot_y - 0.05, pivot_z + 0.38),
            ),
            colour,
            Look::Flat,
        );
        for x in [-0.30f32, 0.30] {
            m.try_add_solid(
                budget,
                Solid::beam(
                    pt(x, pivot_y + 0.02, pivot_z),
                    pt(x, pivot_y - 0.46, pivot_z),
                    [0.0, 0.0, 1.0],
                    0.025 * sy,
                ),
                swatch::CHROME,
                Look::Flat,
            );
        }
        m.try_add_solid(
            budget,
            taper_box([0.10; 4], true).fit(
                pt(-0.34, pivot_y - 0.48, pivot_z - 0.28),
                pt(0.34, pivot_y - 0.38, pivot_z + 0.28),
            ),
            colour.darker(0.18),
            Look::Flat,
        );
        let front = if cos >= 0.0 { 1.0f32 } else { -1.0 };
        let back_z = pivot_z - front * 0.33;
        m.try_add_solid(
            budget,
            taper_box([0.10; 4], true).fit(
                pt(-0.26, pivot_y - 0.46, back_z - 0.035),
                pt(0.26, pivot_y - 0.18, back_z + 0.035),
            ),
            colour.darker(0.18),
            Look::Flat,
        );
    }

    // The boarding platform under the bottom gondola: a low deck on the ground with two
    // steps up to it on the `+z` front, each step buried into the one behind. One colour
    // throughout, so the buried bottoms share no flickering plane with another colour.
    m.try_add_solid(
        budget,
        taper_box([0.08; 4], true).fit(pt(-0.62, 0.0, -0.55), pt(0.62, 0.12, 0.55)),
        swatch::GREY,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        taper_box([0.08; 4], true).fit(pt(-0.50, 0.0, 0.50), pt(0.50, 0.08, 0.95)),
        swatch::GREY,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        taper_box([0.08; 4], true).fit(pt(-0.50, 0.0, 0.90), pt(0.50, 0.04, 1.35)),
        swatch::GREY,
        Look::Flat,
    );

    // Paint all over, so no level face (the blue gondolas' tub floors above all) draws as
    // water or lawn in the modern look.
    m.ground(GroundKind::Plain, |_| true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::corners_in;
    use stunt_core::world::OpenModelMesh;

    const SIZE: [f32; 3] = [1.88, 7.50, 7.50];

    fn mesh_at(budget: u32) -> OpenModelMesh {
        let bounds = Box3::try_new([0.0, 0.0, 0.0], SIZE).expect("a box");
        let mut m = Model::new();
        ferris_wheel(bounds, &mut Budget(budget), &mut m);
        m.finish(SIZE)
    }

    #[test]
    fn no_flickering_faces() {
        let mesh = mesh_at(1440);
        assert_eq!(
            coplanar_colour_overlaps(&mesh, 1e-4),
            Vec::<String>::new(),
            "no two colours share a plane"
        );
    }

    #[test]
    fn every_piece_is_drawn_at_1440() {
        assert_eq!(
            mesh_at(1440).triangles.len(),
            mesh_at(10000).triangles.len(),
            "the full model fits in 1440 triangles"
        );
    }

    #[test]
    fn gondolas_alternate_reach_the_ends_and_clear_the_platform() {
        let mesh = mesh_at(1440);
        for (name, colour) in [
            ("red", swatch::RED),
            ("yellow", swatch::YELLOW),
            ("blue", swatch::BLUE),
            ("green", swatch::GREEN),
        ] {
            assert!(!corners_in(&mesh, colour).is_empty(), "a {name} gondola");
        }
        // The side gondolas' tubs reach the box ends in `z` exactly (the rim's red stops
        // short of them, so only a tub corner can be there).
        let red = corners_in(&mesh, swatch::RED);
        assert!(
            red.iter().any(|p| (p[2] - SIZE[2] / 2.0).abs() < 1e-3),
            "a side gondola tub at the +z end"
        );
        assert!(
            red.iter().any(|p| (p[2] + SIZE[2] / 2.0).abs() < 1e-3),
            "a side gondola tub at the -z end"
        );
        // Blue gondolas ride at the top and bottom; the bottom one's tub bottom (the least
        // `y` of any blue corner) clears the platform deck top at `y` 0.12.
        let blue = corners_in(&mesh, swatch::BLUE);
        let lowest = blue.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        assert!(
            lowest > 0.12,
            "the bottom gondola clears the platform: lowest blue corner at {lowest}"
        );
        // And nothing at all hangs below the ground or pokes out of the top.
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for (corners, _) in &mesh.triangles {
            for p in corners {
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(p[axis]);
                    hi[axis] = hi[axis].max(p[axis]);
                }
            }
        }
        assert!(lo[1] >= -1e-3, "above the ground: {lo:?}");
        assert!((hi[1] - SIZE[1]).abs() < 1e-3, "the rim top: {hi:?}");
    }
}
