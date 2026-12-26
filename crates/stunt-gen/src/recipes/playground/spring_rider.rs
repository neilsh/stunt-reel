//! A playground spring rider: a friendly bull calf facing `+z`, curved dark-red horns sweeping
//! out and up from its head, seated on a real coil spring over a low base plate, with a chrome
//! hand bar through its head and foot pegs at its sides.

use crate::parts::mark::{On, mark, roundel};
use crate::prelude::*;
use crate::solid::{SideShading, ball, circle, rod, taper_box};

/// Builds it into `m`, spending from `budget` in piece order, so the base plate, hand bar, horns,
/// tail, head and muzzle alone already fill the box on every axis at the floor budget.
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
        rod(at(0.0, 0.815, 0.85), at(1.0, 0.815, 0.85), bar_r, 6),
        swatch::CHROME,
        Look::Flat,
    );

    // Two curved horns: diamond-section lofts from a pole buried in the poll, sweeping out
    // sideways then up to pole tips at the top corners, near the full width. Thick at the base
    // so they read at a small size, tapering to the tips.
    let horn_r = 0.105 * round_r;
    let horn_stations: [(f32, f32, f32, f32); 4] = [
        // Sideways share, height share, in-plane radius share, front-back radius share.
        (0.04, 0.820, 0.0, 0.0),
        (0.13, 0.855, 0.85, 0.70),
        (0.30, 0.920, 0.62, 0.52),
        (0.455, 1.0, 0.0, 0.0),
    ];
    for sign in [1.0f32, -1.0] {
        let centres: Vec<[f32; 3]> = horn_stations
            .iter()
            .map(|&(side, fy, _, _)| at(0.5 + sign * side, fy, 0.79))
            .collect();
        let horn_rings: Vec<_> = centres
            .iter()
            .zip(&horn_stations)
            .enumerate()
            .map(|(i, (&c, &(_, _, r_in_share, r_z_share)))| {
                let lo = centres.get(i.saturating_sub(1)).copied().unwrap_or(c);
                let hi = centres.get(i + 1).copied().unwrap_or(c);
                let (dx, dy) = (hi[0] - lo[0], hi[1] - lo[1]);
                let len = dx.hypot(dy).max(f32::EPSILON);
                let perp = [-dy / len, dx / len, 0.0];
                let (r_in, r_z) = (horn_r * r_in_share, horn_r * r_z_share);
                vec![
                    [c[0] + perp[0] * r_in, c[1] + perp[1] * r_in, c[2]],
                    [c[0], c[1], c[2] + r_z],
                    [c[0] - perp[0] * r_in, c[1] - perp[1] * r_in, c[2]],
                    [c[0], c[1], c[2] - r_z],
                ]
            })
            .collect();
        if let Ok(horn) = Solid::loft(&horn_rings, Caps::Both, SideShading::Faceted) {
            m.try_add_solid(budget, horn, swatch::DARK_RED, Look::Flat);
        }
    }

    // The short tail: a stubby three-sided loft from inside the rump down to a pole on the back
    // face of the box. Its dark tuft is added later, once the floor pieces are in.
    let tail_rings = vec![
        ring(
            0.16,
            0.5,
            0.64,
            0.030,
            0.040,
            3,
            std::f32::consts::FRAC_PI_2,
        ),
        ring(
            0.06,
            0.5,
            0.60,
            0.022,
            0.032,
            3,
            std::f32::consts::FRAC_PI_2,
        ),
        vec![at(0.5, 0.545, 0.0); 3],
    ];
    if let Ok(tail) = Solid::loft(&tail_rings, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, tail, swatch::WALL, Look::Flat);
    }

    // The head: a smooth six-sided loft from the poll down the face to a blunt ring buried in
    // the muzzle. Its back ring is buried in the neck.
    let head_rings: Vec<_> = [
        [0.68f32, 0.825, 0.100, 0.105],
        [0.83, 0.830, 0.105, 0.110],
        [0.95, 0.790, 0.062, 0.080],
    ]
    .iter()
    .map(|&[fz, cy, ry, rx]| ring(fz, 0.5, cy, rx, ry, 6, std::f32::consts::FRAC_PI_2))
    .collect();
    if let Ok(head) = Solid::loft(&head_rings, Caps::Both, SideShading::Smooth) {
        m.try_add_solid(budget, head, swatch::WALL, Look::Smooth);
    }

    // The muzzle: a blunt tan block standing proud of the face to the front face of the box, its
    // back buried in the head so the head's front cap stays inside it.
    m.try_add_solid(
        budget,
        taper_box([0.18, 0.18, 0.18, 0.18], true).fit(at(0.41, 0.715, 0.925), at(0.59, 0.855, 1.0)),
        swatch::DESERT,
        Look::Flat,
    );

    // Two small side ears below the horns: diamond-section lofts out of the head's sides to
    // pole tips, roots buried in the head.
    for sign in [1.0f32, -1.0] {
        let ear_stations: [(f32, f32, f32, f32); 3] = [
            // Sideways share, height share, vertical radius share, depth radius share.
            (0.06, 0.795, 0.072, 0.086),
            (0.17, 0.785, 0.058, 0.072),
            (0.245, 0.775, 0.0, 0.0),
        ];
        let ear_rings: Vec<_> = ear_stations
            .iter()
            .map(|&(side, fy, ry_share, rz_share)| {
                let c = at(0.5 + sign * side, fy, 0.775);
                let (ry_m, rz_m) = (ry_share * round_r, rz_share * round_r);
                [
                    [c[0], c[1] + ry_m, c[2]],
                    [c[0], c[1], c[2] + rz_m],
                    [c[0], c[1] - ry_m, c[2]],
                    [c[0], c[1], c[2] - rz_m],
                ]
                .to_vec()
            })
            .collect();
        if let Ok(ear) = Solid::loft(&ear_rings, Caps::Both, SideShading::Faceted) {
            m.try_add_solid(budget, ear, swatch::DESERT, Look::Flat);
        }
    }

    // The body: a smooth eight-sided loft, small at the rump and widest under the saddle. The
    // tail root and the neck root are buried in it. The two brown hide patches are painted on
    // its flanks, each a roundel the size of the flattened ball it replaces (centred at
    // z 0.44, y 0.63, half sizes 0.075 in z and 0.065 in y); the flank planes sit near x 0.68
    // and 0.32 over that span, within the marks' reach of the ball centres' planes.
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
        let mut local = Model::new();
        local.add(body, swatch::WALL, Look::Smooth);
        let patch = roundel([0.44, 0.63], [0.075, 0.065]);
        mark(bounds, On::Right(0.69), 0.02, &patch, swatch::ROOF_BROWN)
            .lay(&mut local, &mut Budget(u32::MAX));
        mark(bounds, On::Left(0.31), 0.02, &patch, swatch::ROOF_BROWN)
            .lay(&mut local, &mut Budget(u32::MAX));
        m.try_add(budget, local);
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

    // No mane: the calf's poll and neck stay plain cream-grey.

    // The saddle: a brown chamfered seat wedge buried in the back, with a raised pommel knob at
    // its front, itself buried in the seat's sloping face.
    m.try_add_solid(
        budget,
        taper_box([0.18, 0.18, 0.15, 0.15], true).fit(at(0.36, 0.72, 0.34), at(0.64, 0.845, 0.60)),
        swatch::DARK_WOOD,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        taper_box([0.25; 4], true).fit(at(0.455, 0.80, 0.545), at(0.545, 0.895, 0.625)),
        swatch::ROOF_BROWN,
        Look::Flat,
    );

    // The tail tuft: a dark diamond-section loft around the tail stub's end, from a pole above
    // the stub through a ring straddling it to a pole on the back face of the box.
    let tuft_rings = vec![
        vec![at(0.5, 0.58, 0.055); 4],
        ring(0.025, 0.5, 0.552, 0.068, 0.052, 4, 0.0),
        vec![at(0.5, 0.525, 0.0); 4],
    ];
    if let Ok(tuft) = Solid::loft(&tuft_rings, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, tuft, swatch::BLACK, Look::Flat);
    }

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
    fn horns_muzzle_tail_and_bar_mark_the_extremes() {
        let mesh = mesh_at(1270);
        let (lo, hi) = bounds_of(&mesh);
        let horns = corners_in(&mesh, swatch::DARK_RED);
        assert!(
            horns.iter().any(|p| (p[1] - hi[1]).abs() < 1e-3),
            "the horn tips reach the top"
        );
        assert!(
            horns.iter().any(|p| p[0] < lo[0] + 0.06 * SIZE[0])
                && horns.iter().any(|p| p[0] > hi[0] - 0.06 * SIZE[0]),
            "the horn tips reach near the full width on both sides"
        );
        let muzzle = corners_in(&mesh, swatch::DESERT);
        assert!(
            muzzle.iter().any(|p| (p[2] - hi[2]).abs() < 1e-3),
            "the muzzle reaches the front"
        );
        assert!(
            muzzle.iter().any(|p| p[0] > hi[0] - 0.35 * SIZE[0]),
            "the side ears stick out below the horns"
        );
        let tuft = corners_in(&mesh, swatch::BLACK);
        assert!(
            tuft.iter().any(|p| (p[2] - lo[2]).abs() < 1e-3),
            "the tail tuft reaches the back"
        );
        let chrome = corners_in(&mesh, swatch::CHROME);
        assert!(
            chrome.iter().any(|p| (p[0] - lo[0]).abs() < 1e-3)
                && chrome.iter().any(|p| (p[0] - hi[0]).abs() < 1e-3),
            "the hand bar gives the full width"
        );
        let saddle = corners_in(&mesh, swatch::DARK_WOOD);
        assert!(
            saddle.iter().any(|p| p[1] > 0.75 * SIZE[1]),
            "the brown saddle sits on the back"
        );
        // The hide patches painted on the flanks, beside the saddle knob (which sits higher):
        // present on both sides, and no farther out than the flank they lie on.
        let patches: Vec<[f32; 3]> = corners_in(&mesh, swatch::ROOF_BROWN)
            .into_iter()
            .filter(|p| p[1] > 0.50 * SIZE[1] && p[1] < 0.75 * SIZE[1])
            .collect();
        assert!(
            patches.iter().any(|p| p[0] > 0.10 * SIZE[0])
                && patches.iter().any(|p| p[0] < -0.10 * SIZE[0]),
            "the brown hide patches are on both flanks"
        );
        assert!(
            patches.iter().all(|p| p[0].abs() < 0.20 * SIZE[0] + 0.0035),
            "the hide patches lie on the flanks, not proud of them"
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
