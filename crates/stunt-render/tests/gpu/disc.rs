//! Verifies that an `OP_PERFDISK` disc covers the pixels `0xD11D` fills: rows `y - H` to
//! `y + H - 1` and, at its centre rows, `x - A` to `x + A`, about the pixel `(160, 92)` for a
//! disc on the view's axis (`research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc`).
//! The viewer looks draw the true disc instead, at the page's resolution (#1488).
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;

use stunt_core::contracts::{CameraTransform, DecodeMode, SodModelIr};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{OP_COLOR, OP_ID, OP_PERFDISK, OP_RETURN, OP_VECTORS, decode_sod};
use stunt_render::{CameraController, LAYER_NONE, Look, Offscreen, RenderOptions};

const DISC_INDEX: u8 = 45;

/// A shape of one disc of `radius` about the origin, facing +z, at scale 1.0.
fn disc_shape(radius: u16) -> SodModelIr {
    disc_facing(radius, [0, 0, -10])
}

/// [`disc_shape`] with its axis point at `axis`, so the disc faces `-axis`.
fn disc_facing(radius: u16, axis: [i16; 3]) -> SodModelIr {
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 2, 12];
    // Register 1, the centre, at the origin; register 2, the axis.
    words.extend([0, 0, 0]);
    words.extend(axis.map(i16::cast_unsigned));
    words.extend([
        OP_COLOR,
        u16::from(DISC_INDEX),
        OP_PERFDISK,
        12,
        radius,
        24,
        OP_RETURN,
    ]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "DISC", None, DecodeMode::Strict).expect("the disc shape decodes")
}

/// The pixels, as (column, row), the disc covers seen from `distance` metres down +z on
/// PLAYONE's 320x200 page with its 185-row view.
fn covered(radius: u16, distance: f32) -> Option<Vec<(usize, usize)>> {
    covered_in(Look::Mode13h, 1, radius, distance)
}

/// [`covered`] in `look`, on a page `scale` times PLAYONE's on each side.
fn covered_in(look: Look, scale: u32, radius: u16, distance: f32) -> Option<Vec<(usize, usize)>> {
    let camera_at = ([0.0, 0.0, distance], [0.0, 0.0, 0.0]);
    covered_from(look, scale, disc_shape(radius), camera_at)
}

/// The pixels `shape`'s disc covers in `look` from the camera `(eye, target)`.
fn covered_from(
    look: Look,
    scale: u32,
    shape: SodModelIr,
    (eye, target): ([f32; 3], [f32; 3]),
) -> Option<Vec<(usize, usize)>> {
    covered_by(look, scale, shape, (eye, target), false)
}

/// [`covered_from`], through the free camera seeded from that view when `detached`.
fn covered_by(
    look: Look,
    scale: u32,
    shape: SodModelIr,
    (eye, target): ([f32; 3], [f32; 3]),
    detached: bool,
) -> Option<Vec<(usize, usize)>> {
    let camera = CameraTransform {
        eye,
        target,
        fov_degrees: 45.0,
        roll_radians: 0.0,
        cut_from_previous: false,
        ..Default::default()
    };
    let scene = FilmScene::with_single_model(common::still_timeline(camera), shape);
    let target = Offscreen::new(320 * scale, 200 * scale).with_viewport_rows(185 * scale);
    let options = RenderOptions {
        look,
        ..RenderOptions::default()
    };
    let mut test = common::gpu_or_skip_offscreen(&scene, target, options)?;
    let frame = scene.frame(0.0);
    let page = if detached {
        let mut controller = CameraController::default();
        controller.set_authored_transform(frame.view);
        controller.use_free_cam(1.0, 0.01);
        test.draw_with(&frame, Some(&controller))
    } else {
        test.draw(&frame)
    };
    let width = page.width() as usize;
    Some(
        page.layers()
            .iter()
            .zip(page.indices())
            .enumerate()
            .filter(|&(_, (&layer, &index))| layer != LAYER_NONE && index == DISC_INDEX)
            .map(|(at, _)| (at % width, at / width))
            .collect(),
    )
}

#[test]
fn a_disc_on_the_axis_covers_an_even_run_of_rows_and_an_odd_run_of_columns() {
    common::gpu_test(|| {
        // Several pixel radii, from about 60 px down.
        for distance in [40.0, 57.0, 90.0, 150.0] {
            let Some(pixels) = covered(10, distance) else {
                return;
            };
            assert!(!pixels.is_empty(), "{distance} m: no disc drawn");
            let top = pixels.iter().map(|p| p.1).min().unwrap();
            let bottom = pixels.iter().map(|p| p.1).max().unwrap();
            // Rows y - H to y + H - 1 about the boundary above row 92.
            assert_eq!(
                top + bottom,
                2 * 92 - 1,
                "{distance} m: rows {top}..={bottom}"
            );
            // At the centre rows, x - A to x + A about column 160.
            for row in [91, 92] {
                let columns: Vec<usize> =
                    pixels.iter().filter(|p| p.1 == row).map(|p| p.0).collect();
                let left = columns.iter().copied().min().unwrap();
                let right = columns.iter().copied().max().unwrap();
                assert_eq!(
                    left + right,
                    2 * 160,
                    "{distance} m row {row}: {left}..={right}"
                );
                assert_eq!(
                    columns.len(),
                    right - left + 1,
                    "{distance} m row {row}: a gap"
                );
            }
        }
    });
}

/// The viewer looks draw a disc where it projects, at the page's resolution: on a page four
/// times PLAYONE's, every pixel within its true rim about the view's middle (160, 92.5) less a
/// page pixel is drawn, and none beyond it plus a page pixel.
#[test]
fn a_viewer_look_draws_the_true_disc() {
    common::gpu_test(|| {
        const SCALE: f32 = 4.0;
        // The tests' 45 degree lens on PLAYONE's square-pixel raster: `100 / tan(22.5)`.
        let focal = 100.0 / 22.5f32.to_radians().tan();
        for look in [Look::Modern, Look::Diagnostic] {
            for distance in [57.0, 150.0] {
                let Some(pixels) = covered_in(look, 4, 10, distance) else {
                    return;
                };
                let rim = focal * 10.0 / distance * SCALE;
                let reach = |(x, y): (usize, usize)| {
                    let dx = x as f32 + 0.5 - 160.0 * SCALE;
                    let dy = y as f32 + 0.5 - 92.5 * SCALE;
                    (dx * dx + dy * dy).sqrt()
                };
                for &p in &pixels {
                    assert!(
                        reach(p) <= rim + 1.0,
                        "{look:?} {distance} m: {p:?} past the rim"
                    );
                }
                let drawn: std::collections::HashSet<_> = pixels.iter().copied().collect();
                // Past either rim (about 169 and 64 page pixels).
                let span = 180;
                let (cx, cy) = (160 * 4, 92 * 4);
                for y in cy - span..=cy + span {
                    for x in cx - span..=cx + span {
                        if reach((x, y)) < rim - 1.0 {
                            assert!(
                                drawn.contains(&(x, y)),
                                "{look:?} {distance} m: ({x}, {y}) not drawn"
                            );
                        }
                    }
                }
            }
        }
    });
}

/// `OP_PERFDISK` drops a disc whole when any of its rim reaches the plane through the eye,
/// where a clipper would draw the part in front (`0xA156`,
/// `research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc`): a level disc of
/// radius 20 about the origin, seen level from 5 m above it.
#[test]
fn a_disc_reaching_the_eye_plane_is_not_drawn() {
    common::gpu_test(|| {
        for look in [Look::Mode13h, Look::Modern] {
            let seen = |distance: f32| {
                let level = disc_facing(20, [0, -10, 0]);
                let camera_at = ([0.0, 5.0, distance], [0.0, 5.0, 0.0]);
                covered_from(look, 1, level, camera_at)
            };
            let (Some(ahead), Some(around)) = (seen(30.0), seen(10.0)) else {
                return;
            };
            assert!(!ahead.is_empty(), "{look:?}: a disc wholly ahead draws");
            assert_eq!(around.len(), 0, "{look:?}: a disc reaching the eye plane");
        }
    });
}

#[test]
fn the_free_camera_keeps_a_disc_reaching_its_eye_plane() {
    common::gpu_test(|| {
        for look in [Look::Mode13h, Look::Modern] {
            let level = disc_facing(20, [0, -10, 0]);
            let camera_at = ([0.0, 5.0, 10.0], [0.0, 5.0, 0.0]);
            let Some(seen) = covered_by(look, 1, level, camera_at, true) else {
                return;
            };
            assert!(!seen.is_empty(), "{look:?}: the part ahead draws");
        }
    });
}
