//! The draw of an actor of our own shape. In the parity look (#3619) its corners stay where
//! they project and its Gouraud faces are not walked, so its marks draw whole on a larger page.
//! In every look (#3633) it shades a Gouraud face in perspective.

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, GouraudPolygon, SodModelIr};
use stunt_core::scene::FilmScene;
use stunt_render::{Look, Offscreen};

use crate::common;
use crate::draw_order::{Shot, film_looking_at, push_mesh, shoot_at, vertex};

/// The eye's distance from the `z = 0` plane.
fn distance() -> f32 {
    100.0 / 22.5f32.to_radians().tan() / 10.0
}

/// Appends the polygon of `corners`, each a position and its 8.8 shade, as a fan from its
/// first corner, with a Gouraud record when `smooth`.
fn polygon(ir: &mut SodModelIr, corners: &[([f32; 3], u16)], smooth: bool) {
    let base = u32::try_from(ir.vertices.len()).unwrap();
    let count = u32::try_from(corners.len()).unwrap();
    for &(position, shade) in corners {
        ir.vertices
            .push(vertex(position, [0.0, 0.0, 1.0], shade.to_be_bytes()[0], 0));
    }
    let indices: Vec<u32> = (1..count - 1)
        .flat_map(|k| [base, base + k, base + k + 1])
        .collect();
    let start = u32::try_from(ir.indices.len()).unwrap();
    push_mesh(ir, "FACE", corners.len(), &indices, false);
    if smooth {
        ir.gouraud.push(GouraudPolygon {
            corners: (base..base + count).collect(),
            values: corners.iter().map(|&(_, shade)| shade).collect(),
            normals: Vec::new(),
            flat: None,
            indices: start..u32::try_from(ir.indices.len()).unwrap(),
        });
    }
}

/// The one actor of these tests, of shape 1 at the origin.
fn actor() -> ActorTransform {
    ActorTransform {
        actor_id: 0,
        model_name: "OURS".to_string(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 0.0, 0.0],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    }
}

/// A 640x480 parity-look page of `ir`, a shape of ours, as an actor seen head on.
fn shoot_ours(ir: SodModelIr) -> Option<Shot> {
    shoot_ours_in(ir, Look::Mode13h)
}

/// [`shoot_ours`] in `look`.
fn shoot_ours_in(ir: SodModelIr, look: Look) -> Option<Shot> {
    let timeline = film_looking_at([0.0, 0.0, distance()], [0.0; 3], vec![actor()], 0x2D);
    let scene = FilmScene::new(timeline, HashMap::from([(1, ir)]), None);
    shoot_at(&scene, look, Offscreen::new(640, 480))
}

/// The page columns of `row` drawn with an index `wanted` accepts.
fn columns(shot: &Shot, row: usize, wanted: impl Fn(u8) -> bool) -> Vec<usize> {
    (0..shot.width)
        .filter(|&col| shot.at((col, row)).is_some_and(&wanted))
        .collect()
}

/// The page row `point` projects to.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a probe point projects to a row inside the page"
)]
fn row_of(shot: &Shot, point: [f32; 3]) -> usize {
    shot.screen(point).1 as usize
}

/// The walk would trim a smooth face to `PLAYONE`'s spans, stepping its edges.
#[test]
fn a_smooth_face_covers_the_pixels_the_same_face_covers_flat() {
    common::gpu_test(|| {
        let drawn = |smooth| {
            let mut ir = SodModelIr::new("PENTA");
            polygon(
                &mut ir,
                &[
                    ([0.05, 3.05, 0.0], 0x2000),
                    ([3.05, 1.05, 0.0], 0x3400),
                    ([2.05, -3.05, 0.0], 0x2A00),
                    ([-2.05, -3.05, 0.0], 0x4000),
                    ([-3.05, 1.05, 0.0], 0x2C00),
                ],
                smooth,
            );
            let shot = shoot_ours(ir)?;
            Some(
                (0..shot.height)
                    .map(|row| columns(&shot, row, |_| true))
                    .collect::<Vec<_>>(),
            )
        };
        let (Some(flat), Some(smooth)) = (drawn(false), drawn(true)) else {
            return;
        };
        assert!(flat.iter().map(Vec::len).sum::<usize>() > 1000);
        for (row, (flat, smooth)) in flat.iter().zip(&smooth).enumerate() {
            assert_eq!(smooth, flat, "row {row}");
        }
    });
}

#[test]
fn a_smooth_face_shows_every_thin_stroke_of_its_mark() {
    const MARK: u8 = 200;
    common::gpu_test(|| {
        let mut ir = SodModelIr::new("MARK");
        polygon(
            &mut ir,
            &[
                ([-4.0, 3.0, 0.0], 0x2000),
                ([4.0, 3.0, 0.0], 0x2800),
                ([4.0, -3.0, 0.0], 0x3000),
                ([-4.0, -3.0, 0.0], 0x2800),
            ],
            true,
        );
        const STROKES: u8 = 12;
        for k in 0..STROKES {
            let x = -2.0 + 0.33 * f32::from(k);
            let shade = u16::from(MARK) << 8;
            let at = |dx: f32, y: f32| ([x + dx, y, 0.01], shade);
            polygon(
                &mut ir,
                &[at(0.0, 1.0), at(0.09, 1.0), at(0.09, -1.0), at(0.0, -1.0)],
                false,
            );
        }
        let Some(shot) = shoot_ours(ir) else { return };
        let marked = columns(&shot, row_of(&shot, [0.0, 0.0, 0.0]), |i| i == MARK);
        let runs: Vec<usize> = marked
            .chunk_by(|a, b| a + 1 == *b)
            .map(<[usize]>::len)
            .collect();
        assert_eq!(runs.len(), usize::from(STROKES), "stroke widths {runs:?}");
        let (least, most) = (runs.iter().min(), runs.iter().max());
        assert!(
            most.zip(least).is_some_and(|(m, l)| m - l <= 1),
            "stroke widths {runs:?}"
        );
    });
}

#[test]
fn a_smooth_face_reaching_behind_the_eye_keeps_to_its_corners_shades() {
    common::gpu_test(|| {
        let mut ir = SodModelIr::new("BEHIND");
        polygon(
            &mut ir,
            &[
                ([0.0, 3.0, 0.0], 0x2000),
                ([3.0, 1.0, 0.0], 0x3400),
                ([2.0, -3.0, 0.0], 0x2A00),
                ([-2.0, -3.0, 0.0], 0x4000),
                ([-3.0, 1.0, 100.0], 0x2C00),
            ],
            true,
        );
        let mut bad = Vec::new();
        for look in [Look::Mode13h, Look::Modern, Look::Diagnostic] {
            let Some(shot) = shoot_ours_in(ir.clone(), look) else {
                return;
            };
            let drawn: Vec<u8> = (0..shot.height)
                .flat_map(|row| (0..shot.width).map(move |col| (col, row)))
                .filter_map(|at| shot.at(at))
                .collect();
            assert!(drawn.len() > 1000, "{look:?}: {} pixels", drawn.len());
            let outside = drawn.iter().filter(|i| !(0x20..=0x40).contains(*i)).count();
            if outside > 0 {
                bad.push((look, outside));
            }
        }
        assert!(
            bad.is_empty(),
            "pixels outside the corners' shades: {bad:?}"
        );
    });
}

#[test]
fn a_smooth_face_of_one_whole_shade_draws_that_index() {
    common::gpu_test(|| {
        let mut ir = SodModelIr::new("EVEN");
        let at = |x: f32, y: f32, z: f32| ([x, y, z], 0x3700);
        polygon(
            &mut ir,
            &[
                at(-3.0, 3.0, 0.0),
                at(3.0, 2.5, -8.0),
                at(2.5, -3.0, 4.0),
                at(-3.0, -2.5, 0.0),
            ],
            true,
        );
        let Some(shot) = shoot_ours(ir) else { return };
        let drawn = shot.covering(0x37).len();
        let all = (0..shot.height)
            .map(|row| columns(&shot, row, |_| true).len())
            .sum::<usize>();
        assert!(drawn > 1000, "{drawn} pixels");
        assert_eq!(drawn, all, "pixels of another index");
    });
}

#[test]
fn two_faces_meeting_in_an_edge_show_no_pixel_of_one_inside_the_other() {
    const LEFT: u8 = 40;
    const RIGHT: u8 = 90;
    common::gpu_test(|| {
        let mut ir = SodModelIr::new("RIDGE");
        let left = |x: f32, y: f32, z: f32| ([x, y, z], u16::from(LEFT) << 8);
        let right = |x: f32, y: f32, z: f32| ([x, y, z], u16::from(RIGHT) << 8);
        // A ridge toward the eye, slanting across the page.
        let (low, high) = ([-0.87, -3.0, 0.0], [0.93, 3.0, -1.0]);
        polygon(
            &mut ir,
            &[
                left(-3.0, 3.0, -1.0),
                left(high[0], high[1], high[2]),
                left(low[0], low[1], low[2]),
                left(-3.0, -3.0, -1.0),
            ],
            true,
        );
        polygon(
            &mut ir,
            &[
                right(high[0], high[1], high[2]),
                right(3.0, 3.0, -1.0),
                right(3.0, -3.0, -1.0),
                right(low[0], low[1], low[2]),
            ],
            true,
        );
        // Poses that show both faces, the edge receding in most of them (#3573).
        let mut faults = Vec::new();
        for (yaw, rise) in (-5..=5).flat_map(|y| [-10.0, -4.0, 3.0, 9.0].map(|r| (y, r))) {
            let (sin, cos) = (yaw as f32 * 6.0).to_radians().sin_cos();
            let eye = [distance() * sin, rise, distance() * cos];
            let timeline = film_looking_at(eye, [0.0; 3], vec![actor()], 0x2D);
            let scene = FilmScene::new(timeline, HashMap::from([(1, ir.clone())]), None);
            let Some(shot) = shoot_at(&scene, Look::Mode13h, Offscreen::new(640, 480)) else {
                return;
            };
            // Rows well inside the edge's two ends.
            let (top, bottom) = (shot.screen(high).1, shot.screen(low).1);
            let inset = (bottom - top) * 0.1;
            for row in (top + inset) as usize..(bottom - inset) as usize {
                let last_left = columns(&shot, row, |i| i == LEFT).last().copied();
                let first_right = columns(&shot, row, |i| i == RIGHT).first().copied();
                if !last_left.zip(first_right).is_some_and(|(l, r)| l < r) {
                    faults.push((yaw, rise, row, last_left, first_right));
                }
            }
        }
        assert!(
            faults.is_empty(),
            "{} rows: {:?}",
            faults.len(),
            &faults[..faults.len().min(8)]
        );
    });
}
