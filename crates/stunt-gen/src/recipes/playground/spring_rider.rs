//! A playground spring rider: a faceted pony facing `+z`, seated on a real coil spring over a
//! low base plate, with a chrome hand bar through its head and foot pegs at its sides.

use crate::prelude::*;
use crate::solid::{SideShading, ball, circle, rod, taper_box};

/// Builds it into `m`, spending from `budget` in piece order, so the base plate, hand bar, ears,
/// tail and head alone already fill the box on every axis at the floor budget.
pub(super) fn spring_rider(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let at = |fx: f32, fy: f32, fz: f32| {
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(depth, bounds.min()[2]),
        ]
    };
    // One elliptical ring in a constant-`z` plane, centred at `(fxc, fyc)` with radii shares.
    let ring = |fz: f32, fxc: f32, fyc: f32, rxf: f32, ryf: f32, sides: usize, phase: f32| {
        (0..sides)
            .map(|k| {
                let angle = phase + std::f32::consts::TAU * k as f32 / sides as f32;
                let (sin, cos) = angle.sin_cos();
                at(fxc + rxf * cos, fyc + ryf * sin, fz)
            })
            .collect::<Vec<_>>()
    };
    let flat_top = std::f32::consts::FRAC_PI_8;
    // Radii and centres in metres scale with the narrower of width and depth, so a round part
    // stays inside the box at any aspect.
    let round_r = width.min(depth);

    // The low grey-green base plate, chamfered at the top, standing on the floor.
    m.try_add_solid(
        budget,
        taper_box([0.15, 0.15, 0.12, 0.12], true).fit(at(0.18, 0.0, 0.12), at(0.82, 0.0625, 0.88)),
        swatch::OLIVE_DRAB,
        Look::Flat,
    );

    // The chrome hand bar through the head, giving the full width: its ends are the box sides.
    let bar_r = 0.035 * round_r;
    m.try_add_solid(
        budget,
        rod(at(0.0, 0.815, 0.85), at(1.0, 0.815, 0.85), bar_r, 8),
        swatch::CHROME,
        Look::Flat,
    );

    // Two pointed ears: pyramids whose bases are buried in the poll and whose tips are the box top.
    for fxc in [0.39f32, 0.61] {
        m.try_add_solid(
            budget,
            taper_box([0.5; 4], true).fit(at(fxc - 0.05, 0.84, 0.72), at(fxc + 0.05, 1.0, 0.815)),
            swatch::WALL,
            Look::Flat,
        );
    }

    // The tail: a flattened diamond-section plume sweeping down and back from inside the body to
    // the back face of the box, its tip a pole at the rear end.
    let tail_tip = at(0.5, 0.48, 0.0);
    let tail_rings = vec![
        ring(0.20, 0.5, 0.68, 0.045, 0.055, 4, 0.0),
        ring(0.10, 0.5, 0.60, 0.040, 0.090, 4, 0.0),
        vec![tail_tip; 4],
    ];
    if let Ok(tail) = Solid::loft(&tail_rings, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, tail, swatch::ROOF_BROWN, Look::Flat);
    }

    // The head: a smooth seven-sided loft from the poll down the face to a small nose ring on the
    // front face of the box. Its back ring is buried in the neck.
    let head_rings: Vec<_> = [
        [0.70f32, 0.820, 0.100, 0.105],
        [0.82, 0.835, 0.105, 0.110],
        [0.92, 0.815, 0.085, 0.088],
        [1.00, 0.790, 0.050, 0.055],
    ]
    .iter()
    .map(|&[fz, cy, ry, rx]| ring(fz, 0.5, cy, rx, ry, 7, std::f32::consts::FRAC_PI_2))
    .collect();
    if let Ok(head) = Solid::loft(&head_rings, Caps::Both, SideShading::Smooth) {
        m.try_add_solid(budget, head, swatch::WALL, Look::Smooth);
    }

    // The body: a smooth eight-sided loft, small at the rump and widest under the saddle. The
    // tail root and the neck root are buried in it.
    let body_rings: Vec<_> = [
        [0.15f32, 0.620, 0.045, 0.055],
        [0.21, 0.620, 0.125, 0.145],
        [0.31, 0.620, 0.165, 0.185],
        [0.44, 0.625, 0.175, 0.200],
        [0.56, 0.640, 0.165, 0.185],
        [0.65, 0.660, 0.125, 0.145],
    ]
    .iter()
    .map(|&[fz, cy, ry, rx]| ring(fz, 0.5, cy, rx, ry, 8, flat_top))
    .collect();
    if let Ok(body) = Solid::loft(&body_rings, Caps::Both, SideShading::Smooth) {
        m.try_add_solid(budget, body, swatch::WALL, Look::Smooth);
    }

    // The neck: a smooth loft climbing from inside the chest to inside the head, throat below.
    let neck_rings: Vec<_> = [
        [0.56f32, 0.660, 0.135, 0.135],
        [0.66, 0.725, 0.120, 0.115],
        [0.74, 0.790, 0.105, 0.100],
        [0.81, 0.820, 0.095, 0.095],
    ]
    .iter()
    .map(|&[fz, cy, ry, rx]| ring(fz, 0.5, cy, rx, ry, 8, flat_top))
    .collect();
    if let Ok(neck) = Solid::loft(&neck_rings, Caps::Both, SideShading::Smooth) {
        m.try_add_solid(budget, neck, swatch::WALL, Look::Smooth);
    }

    // The mane: a dark crest extruded across the centreline, its inner edge buried in the neck
    // and withers so a band of it stands proud behind the neck, between poll and withers.
    let mane_profile: Vec<[f32; 2]> = [
        [0.950f32, 0.720f32],
        [0.905, 0.650],
        [0.850, 0.570],
        [0.805, 0.490],
        [0.790, 0.440],
        [0.735, 0.490],
        [0.800, 0.580],
        [0.855, 0.670],
        [0.905, 0.740],
    ]
    .iter()
    .map(|&[fy, fz]| {
        let p = at(0.5, fy, fz);
        [p[1], p[2]]
    })
    .collect();
    if let Ok(profile) = Profile::poly(&mane_profile) {
        let x_lo = at(0.465, 0.0, 0.0)[0];
        let x_hi = at(0.535, 0.0, 0.0)[0];
        if let Ok(mane) = Solid::extrude(&profile, Axis::X, x_lo..x_hi, Caps::Both) {
            m.try_add_solid(budget, mane, swatch::ROOF_BROWN, Look::Flat);
        }
    }

    // The saddle: a chamfered seat wedge buried in the back, with a raised pommel knob at its
    // front, itself buried in the seat's sloping face.
    m.try_add_solid(
        budget,
        taper_box([0.18, 0.18, 0.15, 0.15], true).fit(at(0.36, 0.72, 0.34), at(0.64, 0.845, 0.60)),
        swatch::RED,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        taper_box([0.25; 4], true).fit(at(0.455, 0.80, 0.545), at(0.545, 0.895, 0.625)),
        swatch::DARK_RED,
        Look::Flat,
    );

    // The belly mount plate under the body, its top buried in the belly.
    m.try_add_solid(
        budget,
        taper_box([0.12, 0.12, 0.12, 0.12], true).fit(at(0.34, 0.42, 0.32), at(0.66, 0.50, 0.56)),
        swatch::GREY,
        Look::Flat,
    );

    // The coil spring: a dark helix tube swept from inside the base plate to inside the belly
    // mount, four and a quarter turns.
    let coil_r = 0.20 * round_r;
    let tube_r = 0.038 * round_r;
    let steps = 40u32;
    let path: Vec<_> = (0..=steps)
        .map(|k| {
            let t = k as f32 / steps as f32;
            let angle = std::f32::consts::TAU * 4.25 * t;
            let (sin, cos) = angle.sin_cos();
            let centre = at(0.5, 0.035 + 0.43 * t, 0.44);
            (
                [
                    centre[0] + coil_r * cos,
                    centre[1],
                    centre[2] + coil_r * sin,
                ],
                1.0,
            )
        })
        .collect();
    if let Ok(spring) = Solid::sweep(
        &circle(tube_r, 6, 0.0),
        &path,
        [0.0, 1.0, 0.0],
        Ends::Open,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, spring, swatch::TYRE, Look::Smooth);
    }

    // Dark eyes: small balls half-buried in the head, each standing proud of its surface.
    for fxc in [0.405f32, 0.595] {
        m.try_add_solid(
            budget,
            ball(BallTier::Ico).fit(at(fxc - 0.028, 0.823, 0.825), at(fxc + 0.028, 0.887, 0.895)),
            swatch::BLACK,
            Look::Smooth,
        );
    }

    // Chrome foot pegs sticking out of the body's lower sides, their inner ends buried inside.
    let peg_r = 0.032 * round_r;
    for (fx_from, fx_to) in [(0.50f32, 0.805f32), (0.50, 0.195)] {
        m.try_add_solid(
            budget,
            rod(at(fx_from, 0.50, 0.30), at(fx_to, 0.50, 0.30), peg_r, 6),
            swatch::CHROME,
            Look::Flat,
        );
    }

    // Hex bolts through the base plate's top face, their feet buried in the plate.
    let bolt_r = 0.022 * round_r;
    for fx in [0.30f32, 0.70] {
        for fz in [0.27f32, 0.61] {
            m.try_add_solid(
                budget,
                rod(at(fx, 0.02, fz), at(fx, 0.088, fz), bolt_r, 6),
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

    const ROW: &str = r#"{ kind = "spring_rider" }"#;
    const SIZE: [f32; 3] = [0.28, 0.48, 0.61];

    fn mesh_at(budget: u32) -> OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 0,
            budget,
        };
        build_row(Playground::NAME, toml_row(ROW), &site).expect("spring rider builds")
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
    fn no_flickering_faces_and_every_piece_drawn_at_1270() {
        let mesh = mesh_at(1270);
        assert_eq!(
            coplanar_colour_overlaps(&mesh, 1e-4),
            Vec::<String>::new(),
            "no coplanar colour overlaps"
        );
        let generous = mesh_at(10000);
        assert_eq!(
            mesh.triangles.len(),
            generous.triangles.len(),
            "every piece is drawn at budget 1270"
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
    fn ears_nose_tail_and_bar_mark_the_extremes() {
        let mesh = mesh_at(1270);
        let (lo, hi) = bounds_of(&mesh);
        let cream = corners_in(&mesh, swatch::WALL);
        assert!(
            cream.iter().any(|p| (p[1] - hi[1]).abs() < 1e-3),
            "the ears reach the top"
        );
        assert!(
            cream.iter().any(|p| (p[2] - hi[2]).abs() < 1e-3),
            "the nose reaches the front"
        );
        let mane = corners_in(&mesh, swatch::ROOF_BROWN);
        assert!(
            mane.iter().any(|p| (p[2] - lo[2]).abs() < 1e-3),
            "the tail reaches the back"
        );
        let chrome = corners_in(&mesh, swatch::CHROME);
        assert!(
            chrome.iter().any(|p| (p[0] - lo[0]).abs() < 1e-3)
                && chrome.iter().any(|p| (p[0] - hi[0]).abs() < 1e-3),
            "the hand bar gives the full width"
        );
    }

    #[test]
    fn dark_coil_runs_from_plate_to_belly_mount() {
        let mesh = mesh_at(1270);
        let spring = corners_in(&mesh, swatch::TYRE);
        assert!(!spring.is_empty(), "the coil spring");
        let low = spring.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let high = spring
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(low < 0.10 * SIZE[1], "the coil starts at the plate: {low}");
        assert!(
            high > 0.85 * SIZE[1] * 0.5 && high < SIZE[1],
            "the coil rises to the belly: {high}"
        );
        let spread_x = {
            let lo = spring.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
            let hi = spring
                .iter()
                .map(|p| p[0])
                .fold(f32::NEG_INFINITY, f32::max);
            hi - lo
        };
        assert!(
            spread_x > 0.35 * SIZE[0],
            "the coil is wide in x: {spread_x}"
        );
    }
}
