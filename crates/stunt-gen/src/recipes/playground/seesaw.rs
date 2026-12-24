//! A seesaw on a concrete plinth: two triangular fulcrum plates and a chrome axle carry a
//! tilted wooden plank, its low end resting on a half-buried tyre, with a coloured seat pad
//! and a chrome T hand grip at each end.

use crate::prelude::*;
use crate::solid::{SideShading, circle, rod, taper_box};

/// Builds the seesaw into `m`, spending from `budget` in piece order, so the plinth, plates,
/// axle, plank and high hand grip alone already fill the box on every axis at the floor budget.
pub(super) fn seesaw(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let at = |fx: f32, fy: f32, fz: f32| {
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(depth, bounds.min()[2]),
        ]
    };
    let centre_x = at(0.5, 0.0, 0.0)[0];
    let centre_z = at(0.0, 0.0, 0.5)[2];
    let plinth_top = at(0.0, 0.337, 0.0)[1];

    // The plank's top line, from high at `-x` to low at `+x`, in absolute metres.
    let plank_x0 = at(0.02, 0.0, 0.0)[0];
    let plank_x1 = at(0.98, 0.0, 0.0)[0];
    let top_y0 = at(0.0, 0.92, 0.0)[1];
    let top_y1 = at(0.0, 0.48, 0.0)[1];
    let top_line = |x: f32| {
        let t = ((x - plank_x0) / (plank_x1 - plank_x0)).clamp(0.0, 1.0);
        top_y0.mul_add(1.0 - t, t * top_y1)
    };
    let plank_half_t = 0.025 * height;
    let plank_half_w = 0.16 * depth;

    // One bevelled hexagon ring (in the `z`-`y` plane) at `x`, centred on `cy`, at `scale`.
    let hex_ring = |x: f32, cy: f32, w: f32, t: f32, scale: f32| {
        [
            (-1.0, -0.25),
            (-0.45, 1.0),
            (0.45, 1.0),
            (1.0, -0.25),
            (0.45, -1.0),
            (-0.45, -1.0),
        ]
        .iter()
        .map(|&(dz, dy)| [x, cy + dy * t * scale, centre_z + dz * w * scale])
        .collect::<Vec<_>>()
    };

    // The bevelled concrete plinth first: its foot fills `x` and `z` and stands on the floor.
    m.try_add_solid(
        budget,
        taper_box([0.07, 0.07, 0.09, 0.09], true).fit(at(0.0, 0.0, 0.0), at(1.0, 0.337, 1.0)),
        swatch::CONCRETE,
        Look::Flat,
    );

    // Two triangular fulcrum plates on the plinth, their bases buried in it, apexes buried in
    // the plank. The axle centre sits just under the plank's underside at the middle.
    let axle_y = top_line(centre_x) - 2.0 * plank_half_t + 0.005 * height;
    let apex_y = top_line(centre_x) - 0.018;
    let base_y = plinth_top - 0.035;
    let base_x0 = at(0.37, 0.0, 0.0)[0];
    let base_x1 = at(0.63, 0.0, 0.0)[0];
    for fz_c in [0.405f32, 0.595] {
        let ring = |fz: f32| {
            vec![
                [base_x0, base_y, fz],
                [base_x1, base_y, fz],
                [centre_x, apex_y, fz],
            ]
        };
        if let Ok(plate) = Solid::loft(
            &[
                ring(at(0.0, 0.0, fz_c - 0.04)[2]),
                ring(at(0.0, 0.0, fz_c + 0.04)[2]),
            ],
            Caps::Both,
            SideShading::Faceted,
        ) {
            m.try_add_solid(budget, plate, swatch::GREEN, Look::Flat);
        }
    }

    // The smooth chrome axle along `z` through both plates, its ends proud of the plank sides.
    let axle_r = 0.023 * height;
    let axle_len = 0.46 * depth;
    let axle_centre = [centre_x, axle_y, centre_z];
    if let Ok(axle) = Solid::revolve(
        Round {
            axis: Axis::Z,
            centre: axle_centre,
            radii: [axle_r, axle_r],
            sides: 8,
            turn: 0.0,
        },
        &[[-axle_len / 2.0, 1.0], [axle_len / 2.0, 1.0]],
        Caps::Both,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, axle, swatch::CHROME, Look::Smooth);
    }

    // The wooden plank: a bevelled hexagon-section loft along its tilted top line.
    let plank_centre = |x: f32| top_line(x) - plank_half_t;
    if let Ok(plank) = Solid::loft(
        &[
            hex_ring(
                plank_x0,
                plank_centre(plank_x0),
                plank_half_w,
                plank_half_t,
                1.0,
            ),
            hex_ring(
                plank_x1,
                plank_centre(plank_x1),
                plank_half_w,
                plank_half_t,
                1.0,
            ),
        ],
        Caps::Both,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, plank, swatch::WOOD, Look::Flat);
    }

    // Chrome T hand grips before each seat: a square stem buried in the plank and a square
    // bar across `z` through its top. The high grip's bar is the top of the box.
    let grip_half = 0.015 * height;
    let grip_bar_half = 0.17 * depth;
    let grip = |fx: f32, bar_y: f32, m: &mut Model, budget: &mut Budget| {
        let stem_x = at(fx, 0.0, 0.0)[0];
        m.try_add_solid(
            budget,
            Solid::beam(
                [stem_x, top_line(stem_x) - 0.030, centre_z],
                [stem_x, bar_y, centre_z],
                [0.0, 0.0, 1.0],
                grip_half,
            ),
            swatch::CHROME,
            Look::Flat,
        );
        m.try_add_solid(
            budget,
            Solid::beam(
                [stem_x, bar_y, centre_z - grip_bar_half],
                [stem_x, bar_y, centre_z + grip_bar_half],
                [1.0, 0.0, 0.0],
                grip_half,
            ),
            swatch::CHROME,
            Look::Flat,
        );
    };
    grip(0.25, bounds.max()[1] - grip_half, m, budget);

    // A coloured seat pad at each end of the plank: a bevelled hexagon loft following the
    // plank's slope, its underside buried in the plank and its top standing proud of it.
    let pad_half_w = 0.105 * depth;
    let pad_half_t = 0.023 * height;
    let pad_half_len = 0.075f32;
    for (centre_fx, colour) in [(0.135f32, swatch::RED), (0.865, swatch::BLUE)] {
        let rings: Vec<_> = [(-1.0f32, 0.62f32), (-0.72, 1.0), (0.72, 1.0), (1.0, 0.62)]
            .iter()
            .map(|&(share, scale)| {
                let x = at(centre_fx + share * pad_half_len, 0.0, 0.0)[0];
                hex_ring(x, top_line(x) + 0.004, pad_half_w, pad_half_t, scale)
            })
            .collect();
        if let Ok(pad) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
            m.try_add_solid(budget, pad, colour, Look::Flat);
        }
    }

    // The low grip, before the low seat.
    grip(0.75, at(0.0, 0.80, 0.0)[1], m, budget);

    // The black tyre under the low end: a smooth torus standing upright (axis along `z`),
    // half-buried in the plinth, its top embedded in the plank's underside.
    let outer_r = 0.16 * height;
    let tube_r = 0.33 * outer_r;
    let path_r = outer_r - tube_r;
    let tyre_cx = at(0.80, 0.0, 0.0)[0];
    let tyre_cy = top_line(tyre_cx) - 2.0 * plank_half_t - outer_r + 0.012;
    let tyre_path: Vec<_> = (0..12u32)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 12.0;
            let (sin, cos) = angle.sin_cos();
            (
                [tyre_cx + path_r * cos, tyre_cy + path_r * sin, centre_z],
                1.0,
            )
        })
        .collect();
    if let Ok(tyre) = Solid::sweep(
        &circle(tube_r, 6, 0.0),
        &tyre_path,
        [0.0, 0.0, 1.0],
        Ends::Closed,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, tyre, swatch::TYRE, Look::Gouraud);
    }

    // Grey steel straps round the plank either side of the fulcrum, standing proud of its
    // bevelled faces all round.
    for centre_fx in [0.34f32, 0.66] {
        let ring = |fx: f32| {
            let x = at(fx, 0.0, 0.0)[0];
            hex_ring(
                x,
                plank_centre(x),
                plank_half_w + 0.0075,
                plank_half_t + 0.0075,
                1.0,
            )
        };
        if let Ok(strap) = Solid::loft(
            &[ring(centre_fx - 0.012), ring(centre_fx + 0.012)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            m.try_add_solid(budget, strap, swatch::GREY, Look::Flat);
        }
    }

    // Hex nuts on the axle ends, their inner ends buried in the axle.
    let nut_r = 1.45 * axle_r;
    for sign in [-1.0f32, 1.0] {
        let z_end = centre_z + sign * axle_len / 2.0;
        m.try_add_solid(
            budget,
            rod(
                [centre_x, axle_y, z_end - sign * 0.012],
                [centre_x, axle_y, z_end + sign * 0.028],
                nut_r,
                6,
            ),
            swatch::GREY,
            Look::Flat,
        );
    }

    // Hex bolts anchoring the plinth top at its corners, their feet buried in the plinth.
    let bolt_r = 0.023 * depth;
    for fx in [0.14f32, 0.86] {
        for fz in [0.20f32, 0.80] {
            let [bx, _, bz] = at(fx, 0.0, fz);
            m.try_add_solid(
                budget,
                rod(
                    [bx, plinth_top - 0.020, bz],
                    [bx, plinth_top + 0.016, bz],
                    bolt_r,
                    6,
                ),
                swatch::CHROME,
                Look::Flat,
            );
        }
    }

    // Paint all over, so no level face draws as water or lawn in the modern look.
    m.ground(GroundKind::Plain, |_| true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipes::playground::Playground;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::{corners_in, toml_row};
    use stunt_core::world::OpenModelMesh;

    const ROW: &str = r#"{ kind = "seesaw" }"#;
    const SIZE: [f32; 3] = [1.55, 1.04, 0.87];

    fn mesh_at(budget: u32) -> OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 0,
            budget,
        };
        build_row(Playground::NAME, toml_row(ROW), &site).expect("seesaw builds")
    }

    /// The least and greatest corner of `mesh`.
    fn bounds_of(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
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
        (lo, hi)
    }

    #[test]
    fn no_flickering_faces_and_every_piece_drawn_at_600() {
        let mesh = mesh_at(600);
        assert_eq!(
            coplanar_colour_overlaps(&mesh, 1e-4),
            Vec::<String>::new(),
            "no coplanar colour overlaps"
        );
        let generous = mesh_at(10000);
        assert_eq!(
            mesh.triangles.len(),
            generous.triangles.len(),
            "every piece is drawn at budget 600"
        );
    }

    #[test]
    fn floor_pieces_already_reach_all_six_faces() {
        let mesh = mesh_at(120);
        let (lo, hi) = bounds_of(&mesh);
        let want_lo = [-SIZE[0] / 2.0, 0.0, -SIZE[2] / 2.0];
        let want_hi = [SIZE[0] / 2.0, SIZE[1], SIZE[2] / 2.0];
        for axis in 0..3 {
            assert!(
                (lo[axis] - want_lo[axis]).abs() < 1e-3,
                "axis {axis} low {} want {}",
                lo[axis],
                want_lo[axis]
            );
            assert!(
                (hi[axis] - want_hi[axis]).abs() < 1e-3,
                "axis {axis} high {} want {}",
                hi[axis],
                want_hi[axis]
            );
        }
    }

    #[test]
    fn plank_tilts_high_at_minus_x_low_at_plus_x_and_grip_reaches_top() {
        let mesh = mesh_at(600);
        let (lo, hi) = bounds_of(&mesh);
        let wood = corners_in(&mesh, swatch::WOOD);
        assert!(!wood.is_empty(), "the plank");
        let high_end = wood
            .iter()
            .filter(|p| p[0] < lo[0] + 0.25 * SIZE[0])
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        let low_end = wood
            .iter()
            .filter(|p| p[0] > lo[0] + 0.75 * SIZE[0])
            .map(|p| p[1])
            .fold(f32::INFINITY, f32::min);
        assert!(high_end > 0.75 * SIZE[1], "the -x end is high: {high_end}");
        assert!(low_end < 0.55 * SIZE[1], "the +x end is low: {low_end}");
        let chrome = corners_in(&mesh, swatch::CHROME);
        assert!(
            chrome.iter().any(|p| (p[1] - hi[1]).abs() < 1e-3),
            "the high grip reaches the box top"
        );
    }

    #[test]
    fn tyre_is_half_buried_under_the_low_end() {
        let mesh = mesh_at(600);
        let plinth_top = 0.337 * SIZE[1];
        let tyre = corners_in(&mesh, swatch::TYRE);
        assert!(!tyre.is_empty(), "the tyre");
        let low = tyre.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let high = tyre.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        assert!(low < plinth_top, "the tyre is buried in the plinth: {low}");
        assert!(
            high > plinth_top && high < 0.55 * SIZE[1],
            "the tyre stands out of the plinth under the low end: {high}"
        );
        for name in [swatch::RED, swatch::BLUE] {
            assert!(!corners_in(&mesh, name).is_empty(), "a coloured seat pad");
        }
    }
}
