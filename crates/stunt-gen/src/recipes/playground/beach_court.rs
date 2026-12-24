//! A sand volleyball court with a net on two posts and four corner flags.

use crate::prelude::*;
use crate::solid::{SideShading, ball, taper_box};

/// Builds it into `m`, spending from `budget` in piece order, so the sand slab, the corner
/// flag poles and the boundary tapes alone already fill the box on every axis at the floor
/// budget.
pub(super) fn beach_court(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let at = |fx: f32, fy: f32, fz: f32| {
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(depth, bounds.min()[2]),
        ]
    };
    let y_at = |fy: f32| fy.mul_add(height, bounds.min()[1]);

    // The sand slab first: the whole footprint, about 0.06 m high, its top edges chamfered in.
    let sand_top = 0.055f32;
    m.try_add_solid(
        budget,
        taper_box([0.02; 4], true).fit(at(0.0, 0.0, 0.0), at(1.0, sand_top, 1.0)),
        swatch::SAND,
        Look::Flat,
    );

    // The four slim corner flag poles, tapered square bars from inside the sand to the top of
    // the box, so the top face is reached early.
    let pole_half = 0.006f32;
    let corner_f = 0.035f32;
    for fx in [corner_f, 1.0 - corner_f] {
        for fz in [corner_f, 1.0 - corner_f] {
            m.try_add_solid(
                budget,
                taper_box([0.25; 4], true).fit(
                    at(fx - pole_half, 0.022, fz - pole_half),
                    at(fx + pole_half, 1.0, fz + pole_half),
                ),
                swatch::CHROME,
                Look::Flat,
            );
        }
    }

    // The white boundary tapes on the sand: their feet end inside the slab and their tops stand
    // proud of it.
    // The long tapes run to the court corners and the short ones end buried in them.
    let tape_w = 0.026f32;
    let court_lo = 0.10f32;
    let court_hi = 0.90f32;
    let tape_bottom = sand_top - 0.018;
    let tape_top = sand_top + 0.017;
    for fz in [court_lo, court_hi - tape_w] {
        m.try_add_solid(
            budget,
            taper_box([0.0; 4], true).fit(
                at(court_lo, tape_bottom, fz),
                at(court_hi, tape_top, fz + tape_w),
            ),
            swatch::WHITE,
            Look::Flat,
        );
    }
    for fx in [court_lo, court_hi - tape_w] {
        m.try_add_solid(
            budget,
            taper_box([0.0; 4], true).fit(
                at(fx, tape_bottom, court_lo + tape_w - 0.008),
                at(fx + tape_w, tape_top, court_hi - tape_w + 0.008),
            ),
            swatch::WHITE,
            Look::Flat,
        );
    }

    // The net posts near the `x` ends of the centre line, tapered square bars on foot pads, both
    // ending inside the sand.
    let post_w = 0.020f32;
    let post_top = 0.86f32;
    for fx in [0.055f32, 0.945] {
        m.try_add_solid(
            budget,
            taper_box([0.22; 4], true).fit(
                at(fx - post_w / 2.0, 0.028, 0.5 - post_w / 2.0),
                at(fx + post_w / 2.0, post_top, 0.5 + post_w / 2.0),
            ),
            swatch::CHROME,
            Look::Flat,
        );
        m.try_add_solid(
            budget,
            taper_box([0.12; 4], true).fit(
                at(fx - 0.038, sand_top - 0.015, 0.5 - 0.040),
                at(fx + 0.038, sand_top + 0.023, 0.5 + 0.040),
            ),
            swatch::GREY,
            Look::Flat,
        );
    }

    // The net along `x` at the centre line, its ends buried in the posts: a white top band, two
    // grey rails and eight vertical strips, its lower edge well above the sand.
    let net_thick = 0.004f32;
    let band_lo = 0.045f32;
    let band_hi = 0.955f32;
    m.try_add_solid(
        budget,
        taper_box([0.0; 4], true).fit(
            at(band_lo, 0.73, 0.5 - net_thick),
            at(band_hi, 0.80, 0.5 + net_thick),
        ),
        swatch::WHITE,
        Look::Flat,
    );
    for fy in [0.60f32, 0.46] {
        m.try_add_solid(
            budget,
            taper_box([0.0; 4], true).fit(
                at(band_lo, fy - 0.010, 0.5 - net_thick),
                at(band_hi, fy + 0.010, 0.5 + net_thick),
            ),
            swatch::WHITE,
            Look::Flat,
        );
    }
    for k in 0..8u32 {
        let fx = 0.135 + 0.104 * k as f32;
        // Thinner in `z` than the band and rails, so no face of a strip lies in their planes.
        m.try_add_solid(
            budget,
            taper_box([0.0; 4], true).fit(
                at(fx - 0.003, 0.44, 0.5 - 0.0022),
                at(fx + 0.003, 0.77, 0.5 + 0.0022),
            ),
            swatch::WHITE,
            Look::Flat,
        );
    }

    // A triangular pennant on each corner pole, its vertical base through the pole and its tip
    // pointing in to the middle of the court, each in its own colour.
    let step = 0.23f32.min(width * 0.12).min(depth * 0.12);
    let thick = 0.007f32;
    for (sx, sz, colour) in [
        (-1.0f32, -1.0f32, swatch::RED),
        (1.0, -1.0, swatch::YELLOW),
        (1.0, 1.0, swatch::GREEN),
        (-1.0, 1.0, swatch::BLUE),
    ] {
        let cfx = if sx < 0.0 { corner_f } else { 1.0 - corner_f };
        let cfz = if sz < 0.0 { corner_f } else { 1.0 - corner_f };
        let centre = at(cfx, 0.0, cfz);
        let tip = [centre[0] - sx * step, y_at(0.9175), centre[2] - sz * step];
        let base_top = [centre[0], y_at(0.97), centre[2]];
        let base_bottom = [centre[0], y_at(0.865), centre[2]];
        // The thickness runs square to the pennant's inward direction.
        let off = [-sz * thick, 0.0, sx * thick];
        let shifted = |points: &[[f32; 3]], sign: f32| -> Vec<[f32; 3]> {
            points
                .iter()
                .map(|p| [p[0] + sign * off[0], p[1], p[2] + sign * off[2]])
                .collect()
        };
        let base = [base_top, base_bottom, tip];
        if let Ok(pennant) = Solid::loft(
            &[shifted(&base, 1.0), shifted(&base, -1.0)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            m.try_add_solid(budget, pennant, colour, Look::Flat);
        }
    }

    // A few irregular raked patches in darker sand, their feet inside the slab and their tops a
    // little proud of it, clear of the tapes, the net and the ball.
    let dark_sand = swatch::SAND.darker(0.12);
    for (cx, cz, radius, turn) in [
        (0.30f32, 0.26f32, 0.085f32, 0.0f32),
        (0.71, 0.73, 0.090, 0.7),
        (0.70, 0.27, 0.080, 1.9),
    ] {
        let radii = [1.0f32, 0.82, 1.08, 0.90, 1.12, 0.86];
        let ring = |fy: f32, scale: f32| -> Vec<[f32; 3]> {
            radii
                .iter()
                .enumerate()
                .map(|(k, &share)| {
                    let angle = turn + std::f32::consts::TAU * k as f32 / 6.0;
                    let (sin, cos) = angle.sin_cos();
                    let reach = radius * scale * share;
                    at(cx + reach * cos, fy, cz + reach * sin)
                })
                .collect()
        };
        if let Ok(patch) = Solid::loft(
            &[ring(sand_top - 0.020, 1.0), ring(sand_top + 0.007, 0.86)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            m.try_add_solid(budget, patch, dark_sand, Look::Flat);
        }
    }

    // One faceted yellow ball lying on the sand, sunk a little into it so it touches.
    let ball_r = 0.11f32
        .min(width * 0.09)
        .min(depth * 0.09)
        .min(height * 0.14);
    let [ball_x, _, ball_z] = at(0.33, 0.0, 0.73);
    let ball_y = y_at(sand_top) + ball_r - 0.012;
    m.try_add_solid(
        budget,
        ball(BallTier::Ico).fit(
            [ball_x - ball_r, ball_y - ball_r, ball_z - ball_r],
            [ball_x + ball_r, ball_y + ball_r, ball_z + ball_r],
        ),
        swatch::YELLOW,
        Look::Flat,
    );

    // Mark the sand, and the blue pennant's level faces, so no level face draws as water.
    m.ground(GroundKind::Sand, |c| {
        c == swatch::SAND.0 || c == dark_sand.0
    });
    m.ground(GroundKind::Plain, |c| c == swatch::BLUE.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::{corners_in, toml_row};
    use stunt_core::world::OpenModelMesh;

    const ROW: &str = r#"{ kind = "beach_court" }"#;
    const SIZE: [f32; 3] = [2.70, 1.08, 2.70];

    fn mesh(tris: u32) -> OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 0,
            budget: tris,
        };
        build_row("playground", toml_row(ROW), &site).expect("beach court builds")
    }

    #[test]
    fn no_flicker() {
        let mesh = mesh(420);
        assert_eq!(coplanar_colour_overlaps(&mesh, 1e-4), Vec::<String>::new());
    }

    #[test]
    fn every_piece_is_drawn_at_420() {
        assert_eq!(mesh(420).triangles.len(), mesh(10_000).triangles.len());
    }

    #[test]
    fn the_floor_pieces_fill_the_box() {
        let mesh = mesh(120);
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
        assert!((lo[0] + SIZE[0] / 2.0).abs() < 1e-3, "x low {lo:?}");
        assert!((hi[0] - SIZE[0] / 2.0).abs() < 1e-3, "x high {hi:?}");
        assert!(lo[1].abs() < 1e-3, "floor {lo:?}");
        assert!((hi[1] - SIZE[1]).abs() < 1e-3, "top {hi:?}");
        assert!((lo[2] + SIZE[2] / 2.0).abs() < 1e-3, "z low {lo:?}");
        assert!((hi[2] - SIZE[2] / 2.0).abs() < 1e-3, "z high {hi:?}");
    }

    #[test]
    fn pennants_ball_and_net_are_where_they_belong() {
        let mesh = mesh(420);
        for (name, colour) in [
            ("red pennant", swatch::RED),
            ("green pennant", swatch::GREEN),
            ("blue pennant", swatch::BLUE),
        ] {
            let points = corners_in(&mesh, colour);
            assert!(!points.is_empty(), "the {name}");
            assert!(
                points.iter().any(|p| p[1] > 0.85 * SIZE[1]),
                "the {name} flies high"
            );
        }
        let yellow = corners_in(&mesh, swatch::YELLOW);
        assert!(
            yellow.iter().any(|p| p[1] > 0.85 * SIZE[1]),
            "the yellow pennant flies high"
        );
        assert!(
            yellow.iter().any(|p| p[1] < 0.25 * SIZE[1]),
            "the ball lies low on the sand"
        );
        let white = corners_in(&mesh, swatch::WHITE);
        assert!(
            white
                .iter()
                .any(|p| { p[2].abs() < 0.05 && p[1] > 0.70 * SIZE[1] && p[1] < 0.85 * SIZE[1] }),
            "the white top band crosses the centre line"
        );
        assert!(
            white.iter().any(|p| p[1] < 0.15 * SIZE[1]),
            "the boundary tapes lie on the sand"
        );
    }
}
