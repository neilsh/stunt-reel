//! A county-fair horse racetrack seen from the air: an oval dirt track round a grass infield, a
//! roofed grandstand facing it, a stable barn, a gatehouse, a judges' tower and horse boxes.

use crate::prelude::*;
use crate::solid::{BallTier, Round, SideShading, ball, taper_box};

/// A closed flat-shaded box from metre corners `lo` to `hi` when the budget can pay for it.
fn bx(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    m.try_add_box(budget, lo, hi, colour);
}

/// A thin triangular pennant: the vertical segment `base_lo`..`base_hi` at the pole, its tip at
/// `tip`, `half` thick either way along `thick`.
#[expect(
    clippy::too_many_arguments,
    reason = "the pole segment, tip, thickness direction and half-thickness are all caller-chosen"
)]
fn pennant(
    m: &mut Model,
    budget: &mut Budget,
    base_lo: [f32; 3],
    base_hi: [f32; 3],
    tip: [f32; 3],
    thick: [f32; 3],
    half: f32,
    colour: Colour,
) {
    let ring = |s: f32| {
        [base_lo, base_hi, tip]
            .map(|p| {
                [
                    p[0] + s * half * thick[0],
                    p[1] + s * half * thick[1],
                    p[2] + s * half * thick[2],
                ]
            })
            .to_vec()
    };
    if let Ok(flag) = Solid::loft(&[ring(-1.0), ring(1.0)], Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, flag, colour, Look::Flat);
    }
}

/// Builds the racetrack into `m`, spending from `budget` in piece order, so the two ground slabs
/// and the judges' tower alone already reach every face of the box at the floor budget.
pub(super) fn build(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, _, depth] = bounds.size();
    let min = bounds.min();
    let x = |f: f32| f.mul_add(width, min[0]);
    let z = |f: f32| f.mul_add(depth, min[2]);
    let ym = |metres: f32| min[1] + metres;
    let p = |fx: f32, my: f32, fz: f32| [x(fx), ym(my), z(fz)];

    // The ground first: the two slabs meet at `z` 0.46 with no overlap, each about 0.1 m high.
    bx(
        m,
        budget,
        p(0.0, 0.0, 0.46),
        p(1.0, 0.1, 1.0),
        swatch::GRASS,
    );
    bx(
        m,
        budget,
        p(0.0, 0.0, 0.0),
        p(1.0, 0.1, 0.46),
        swatch::ASPHALT,
    );

    // The judges' tower in the infield by the finish, its flagpole and pennant reaching the very
    // top of the box: with the slabs, every face of the box is reached within the floor budget.
    bx(
        m,
        budget,
        p(0.55, 0.04, 0.58),
        p(0.57, 4.6, 0.60),
        swatch::WHITE,
    );
    bx(
        m,
        budget,
        p(0.545, 3.6, 0.575),
        p(0.575, 5.2, 0.605),
        swatch::WALL,
    );
    bx(
        m,
        budget,
        p(0.542, 4.15, 0.572),
        p(0.578, 4.85, 0.608),
        swatch::GLASS,
    );
    bx(
        m,
        budget,
        p(0.54, 5.2, 0.57),
        p(0.58, 5.45, 0.61),
        swatch::DARK_RED,
    );
    let pole_x = x(0.56);
    let pole_z = z(0.59);
    let top = bounds.max()[1];
    m.try_add_solid(
        budget,
        Solid::beam(
            [pole_x, ym(5.0), pole_z],
            [pole_x, top, pole_z],
            [1.0, 0.0, 0.0],
            0.07,
        ),
        swatch::CHROME,
        Look::Flat,
    );
    pennant(
        m,
        budget,
        [pole_x, top - 1.0, pole_z],
        [pole_x, top, pole_z],
        [pole_x + 2.2, top - 0.45, pole_z],
        [0.0, 0.0, 1.0],
        0.05,
        swatch::RED,
    );

    // The oval dirt track as one closed sweep: a flat 9 m wide section carried round a centreline
    // of two straights joined by semicircular ends. Its foot is buried in the grass, its top
    // stands about 0.05 m proud of the slab.
    let track_half = 4.5;
    let centre_r = (z(0.94) - z(0.55)) / 2.0 - track_half;
    let centre_z = f32::midpoint(z(0.55), z(0.94));
    let centre_l = x(0.08) + centre_r + track_half;
    let centre_rgt = x(0.92) - centre_r - track_half;
    let oval = |radius: f32| -> Vec<[f32; 3]> {
        let arc = |cx: f32, start: f32| -> Vec<[f32; 3]> {
            (1..=8u32)
                .map(|k| {
                    let a = start + std::f32::consts::PI * k as f32 / 8.0;
                    let (sin, cos) = a.sin_cos();
                    [cx + radius * cos, 0.0, centre_z + radius * sin]
                })
                .collect()
        };
        let mut pts = vec![
            [centre_l, 0.0, centre_z - radius],
            [centre_rgt, 0.0, centre_z - radius],
        ];
        pts.extend(arc(centre_rgt, -std::f32::consts::FRAC_PI_2));
        pts.push([centre_l, 0.0, centre_z + radius]);
        pts.extend(arc(centre_l, std::f32::consts::FRAC_PI_2));
        pts.truncate(pts.len().saturating_sub(1));
        pts
    };
    let track_path: Vec<([f32; 3], f32)> = oval(centre_r)
        .into_iter()
        .map(|mut q| {
            q[1] = ym(0.105);
            (q, 1.0)
        })
        .collect();
    let section = [
        [-track_half, -0.045],
        [track_half, -0.045],
        [track_half, 0.045],
        [-track_half, 0.045],
    ];
    if let Ok(track) = Solid::sweep(
        &section,
        &track_path,
        [0.0, 1.0, 0.0],
        Ends::Closed,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, track, swatch::DIRT, Look::Flat);
    }

    // The low white inner rail: a square tube swept round the oval just inside the track's inner
    // edge, on a row of short posts that stand on the track and end inside the tube.
    let rail_base = oval(centre_r - track_half + 0.35);
    let mut rail_pts: Vec<[f32; 3]> = Vec::new();
    for (k, &a) in rail_base.iter().enumerate() {
        let Some(&b) = rail_base.get((k + 1) % rail_base.len()) else {
            continue;
        };
        let len = (b[0] - a[0]).hypot(b[2] - a[2]);
        let steps = (1..=128u32).find(|&s| s as f32 * 12.0 >= len).unwrap_or(1);
        for s in 0..steps {
            let t = s as f32 / steps as f32;
            rail_pts.push([a[0] + (b[0] - a[0]) * t, 0.0, a[2] + (b[2] - a[2]) * t]);
        }
    }
    let rail_path: Vec<([f32; 3], f32)> = rail_pts
        .iter()
        .map(|q| ([q[0], ym(0.85), q[2]], 1.0))
        .collect();
    let rail_section = [[-0.07, -0.07], [0.07, -0.07], [0.07, 0.07], [-0.07, 0.07]];
    if let Ok(rail) = Solid::sweep(
        &rail_section,
        &rail_path,
        [0.0, 1.0, 0.0],
        Ends::Closed,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, rail, swatch::WHITE, Look::Smooth);
    }
    for q in &rail_pts {
        bx(
            m,
            budget,
            [q[0] - 0.09, ym(0.02), q[2] - 0.09],
            [q[0] + 0.09, ym(0.9), q[2] + 0.09],
            swatch::WHITE,
        );
    }

    // The finish post on the infield edge of the south straight, in front of the stand, and the
    // start gate across the track further west along the same straight.
    let finish = [x(0.64), z(0.68)];
    bx(
        m,
        budget,
        [finish[0] - 0.14, ym(0.04), finish[1] - 0.14],
        [finish[0] + 0.14, ym(3.0), finish[1] + 0.14],
        swatch::WHITE,
    );
    m.try_add_solid(
        budget,
        ball(BallTier::Ring).fit(
            [finish[0] - 0.3, ym(2.85), finish[1] - 0.3],
            [finish[0] + 0.3, ym(3.45), finish[1] + 0.3],
        ),
        swatch::RED,
        Look::Smooth,
    );
    let gate_x = x(0.30);
    for gz in [z(0.535), z(0.685)] {
        bx(
            m,
            budget,
            [gate_x - 0.16, ym(0.04), gz - 0.16],
            [gate_x + 0.16, ym(2.6), gz + 0.16],
            swatch::DARK_WOOD,
        );
    }
    m.try_add_solid(
        budget,
        Solid::beam(
            [gate_x, ym(2.45), z(0.53)],
            [gate_x, ym(2.45), z(0.69)],
            [1.0, 0.0, 0.0],
            0.14,
        ),
        swatch::DARK_WOOD,
        Look::Flat,
    );
    for k in 0..5u32 {
        let fz = 0.5575 + 0.02625 * k as f32;
        let gz = z(fz);
        bx(
            m,
            budget,
            [gate_x - 2.2, ym(0.02), gz - 0.05],
            [gate_x + 0.1, ym(2.0), gz + 0.05],
            swatch::GREY,
        );
    }

    // The grandstand: six stepped tiers rising toward -z, a scarlet seat strip standing proud on
    // each tread, stepped end walls, a tall back wall and a sloping dark-red roof held up by
    // posts in front and by the back wall behind.
    let tier_x0 = x(0.215);
    let tier_x1 = x(0.785);
    let tiers = 6usize;
    for i in 0..tiers {
        let fz_front = 0.52 - 0.19 * i as f32 / tiers as f32;
        let fz_back = 0.52 - 0.19 * (i as f32 + 1.0) / tiers as f32;
        let top_m = 1.2 + 0.7 * i as f32;
        bx(
            m,
            budget,
            p(0.215, 0.04, fz_back),
            [tier_x1, ym(top_m), z(fz_front)],
            swatch::WOOD,
        );
        let fz_seat_back = fz_front - 0.6 * (fz_front - fz_back);
        bx(
            m,
            budget,
            [tier_x0 + 0.6, ym(top_m - 0.03), z(fz_seat_back)],
            [tier_x1 - 0.6, ym(top_m + 0.07), z(fz_front) - 0.15],
            swatch::DARK_RED,
        );
    }
    for (ex0, ex1) in [(0.21f32, 0.215f32), (0.785, 0.79)] {
        let mut profile_pts: Vec<[f32; 2]> = vec![[ym(0.04), z(0.52)]];
        for i in 0..tiers {
            let fz_front = 0.52 - 0.19 * i as f32 / tiers as f32;
            let fz_back = 0.52 - 0.19 * (i as f32 + 1.0) / tiers as f32;
            let top_m = 1.2 + 0.7 * i as f32;
            profile_pts.push([ym(top_m), z(fz_front)]);
            profile_pts.push([ym(top_m), z(fz_back)]);
        }
        profile_pts.push([ym(0.04), z(0.33)]);
        if let Ok(profile) = Profile::poly(&profile_pts)
            && let Ok(wall) = Solid::extrude(&profile, Axis::X, x(ex0)..x(ex1), Caps::Both)
        {
            m.try_add_solid(budget, wall, swatch::WALL, Look::Flat);
        }
    }
    bx(
        m,
        budget,
        p(0.218, 0.02, 0.335),
        p(0.782, 8.62, 0.35),
        swatch::WALL,
    );
    // The sloping roof: 9 m high at its back edge, falling toward the track.
    m.try_add_solid(
        budget,
        Solid::sloped_slab(
            SlopeAxis::Z,
            [z(0.30), z(0.545)],
            [x(0.205), x(0.795)],
            [ym(9.0), ym(7.2)],
            0.35,
        ),
        swatch::DARK_RED,
        Look::Flat,
    );
    let roof_y = |fz: f32| ym(9.0) - (fz - 0.30) / 0.245 * 1.8;
    for k in 0..7u32 {
        let fx = 0.24 + 0.52 * k as f32 / 6.0;
        let under = roof_y(0.50);
        bx(
            m,
            budget,
            [x(fx) - 0.16, ym(0.7), z(0.50) - 0.16],
            [x(fx) + 0.16, under - 0.12, z(0.50) + 0.16],
            swatch::DARK_WOOD,
        );
    }
    for fx in [0.30f32, 0.50, 0.70] {
        let px = x(fx);
        let pz = z(0.47);
        let base = roof_y(0.47);
        m.try_add_solid(
            budget,
            Solid::beam(
                [px, base - 0.4, pz],
                [px, base + 1.5, pz],
                [1.0, 0.0, 0.0],
                0.05,
            ),
            swatch::CHROME,
            Look::Flat,
        );
        pennant(
            m,
            budget,
            [px, base + 0.55, pz],
            [px, base + 1.45, pz],
            [px + 1.6, base + 1.0, pz],
            [0.0, 0.0, 1.0],
            0.04,
            swatch::SIGNAL_ORANGE,
        );
    }

    // The stable barn by the -x edge: brick walls, a pitched dark-red roof with its ridge along
    // the long `z` axis, a broad door proud of its yard face and a hayloft panel above it.
    bx(
        m,
        budget,
        p(0.03, 0.04, 0.10),
        p(0.11, 3.2, 0.32),
        swatch::BRICK,
    );
    let barn_roof = |fz: f32| {
        vec![
            [x(0.03) - 0.5, ym(3.0), z(fz)],
            [x(0.11) + 0.5, ym(3.0), z(fz)],
            [f32::midpoint(x(0.03), x(0.11)), ym(5.2), z(fz)],
        ]
    };
    if let Ok(roof) = Solid::loft(
        &[barn_roof(0.095), barn_roof(0.325)],
        Caps::Both,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, roof, swatch::DARK_RED, Look::Flat);
    }
    bx(
        m,
        budget,
        p(0.11, 0.04, 0.185),
        [x(0.11) + 0.08, ym(2.5), z(0.235)],
        swatch::DARK_WOOD,
    );
    bx(
        m,
        budget,
        p(0.11, 3.3, 0.195),
        [x(0.11) + 0.08, ym(4.3), z(0.225)],
        swatch::WOOD,
    );

    // The gatehouse at the -z edge: two blocks with a passage between them under a lintel and a
    // pitched roof whose ridge runs along `x`.
    bx(
        m,
        budget,
        p(0.43, 0.04, 0.01),
        p(0.475, 3.2, 0.08),
        swatch::WALL,
    );
    bx(
        m,
        budget,
        p(0.525, 0.04, 0.01),
        p(0.57, 3.2, 0.08),
        swatch::WALL,
    );
    bx(
        m,
        budget,
        p(0.43, 2.55, 0.01),
        p(0.57, 3.25, 0.08),
        swatch::WALL,
    );
    let gate_roof = |fx: f32| {
        vec![
            [x(fx), ym(3.05), z(0.003)],
            [x(fx), ym(3.05), z(0.087)],
            [x(fx), ym(4.8), z(0.045)],
        ]
    };
    if let Ok(roof) = Solid::loft(
        &[gate_roof(0.425), gate_roof(0.575)],
        Caps::Both,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, roof, swatch::DARK_RED, Look::Flat);
    }
    bx(
        m,
        budget,
        p(0.445, 0.04, 0.08),
        [x(0.46), ym(2.2), z(0.08) + 0.06],
        swatch::DARK_RED,
    );

    // Horse boxes parked on the asphalt east of the stand: a chamfered body in its own colour, a
    // darker roof slab, round wheels on the yard side, a dark window and a tow bar to a jack.
    for (fx0, fz, colour) in [
        (0.82f32, 0.12f32, swatch::WHITE),
        (0.82, 0.22, swatch::OLIVE_DRAB),
        (0.82, 0.32, swatch::RED),
    ] {
        let bx0 = x(fx0);
        let bx1 = bx0 + 5.0;
        let bz0 = z(fz);
        let bz1 = bz0 + 2.0;
        m.try_add_solid(
            budget,
            taper_box([0.12, 0.12, 0.0, 0.0], true).fit([bx0, ym(0.45), bz0], [bx1, ym(2.35), bz1]),
            colour,
            Look::Flat,
        );
        bx(
            m,
            budget,
            [bx0 + 0.25, ym(2.3), bz0 - 0.08],
            [bx1 - 0.25, ym(2.52), bz1 + 0.08],
            swatch::GREY,
        );
        bx(
            m,
            budget,
            [bx0 + 1.2, ym(1.45), bz1 - 0.02],
            [bx0 + 2.8, ym(2.0), bz1 + 0.06],
            swatch::GLASS,
        );
        for wx in [bx0 + 1.4] {
            for wz in [bz0 + 0.02, bz1 - 0.02] {
                if let Ok(wheel) = Solid::revolve(
                    Round {
                        axis: Axis::Z,
                        centre: [wx, ym(0.45), wz],
                        radii: [0.35, 0.35],
                        sides: 8,
                        turn: 0.0,
                    },
                    &[[-0.11, 1.0], [0.11, 1.0]],
                    Caps::Both,
                    SideShading::Smooth,
                ) {
                    m.try_add_solid(budget, wheel, swatch::TYRE, Look::Smooth);
                }
            }
        }
        bx(
            m,
            budget,
            [bx1 - 0.1, ym(0.04), f32::midpoint(bz0, bz1) - 0.12],
            [bx1 + 0.1, ym(0.85), f32::midpoint(bz0, bz1) + 0.12],
            swatch::CHROME,
        );
        m.try_add_solid(
            budget,
            Solid::beam(
                [bx1 - 0.2, ym(0.9), f32::midpoint(bz0, bz1)],
                [bx1, ym(0.7), f32::midpoint(bz0, bz1)],
                [0.0, 1.0, 0.0],
                0.09,
            ),
            swatch::CHROME,
            Look::Flat,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::{corners_in, toml_row};

    const ROW: &str = r#"{ kind = "racetrack" }"#;

    fn mesh_at(budget: u32) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: [109.4, 13.7, 80.1],
            seed: 0,
            budget,
        };
        build_row("stadium", toml_row(ROW), &site).expect("racetrack builds")
    }

    #[test]
    fn racetrack_has_no_flickering_faces() {
        let mesh = mesh_at(2000);
        assert_eq!(coplanar_colour_overlaps(&mesh, 1e-4), Vec::<String>::new());
    }

    #[test]
    fn racetrack_draws_every_piece_at_budget_2000() {
        let at_2000 = mesh_at(2000);
        let at_10000 = mesh_at(10000);
        assert_eq!(
            at_2000.triangles.len(),
            at_10000.triangles.len(),
            "every piece is drawn at budget 2000"
        );
    }

    #[test]
    fn racetrack_reaches_the_box_top_only_at_the_judges_pennant() {
        let mesh = mesh_at(2000);
        let red = corners_in(&mesh, swatch::RED);
        assert!(!red.is_empty(), "a red pennant flies");
        assert!(
            red.iter().any(|q| (q[1] - 13.7).abs() < 1e-3),
            "a red corner touches the box top"
        );
        let dirt = corners_in(&mesh, swatch::DIRT);
        assert!(!dirt.is_empty(), "the dirt track");
        for q in &dirt {
            let fx = q[0] / 109.4 + 0.5;
            let fz = q[2] / 80.1 + 0.5;
            assert!(
                (0.07..=0.93).contains(&fx) && (0.54..=0.95).contains(&fz),
                "dirt corner outside the track's oval band: {q:?}"
            );
        }
    }
}
