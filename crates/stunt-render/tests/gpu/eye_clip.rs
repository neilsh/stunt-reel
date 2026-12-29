//! An actor that reaches behind the eye is cut there before the parity look snaps it
//! (`research/parity/drawing/truncated-vertices.md` section 2).

use crate::common;

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, CameraTransform, TrajectoryRecord};
use stunt_core::flm::{FilmTimeline, SliceKeyframe};
use stunt_core::scene::{FilmScene, RelitShapes};
use stunt_core::sod::{
    AngleBank, DecodeMode, OP_COLOR, OP_ID, OP_POLYZ, OP_POPRELMAT, OP_PUSHRELMAT, OP_REJ,
    OP_RETURN, OP_ROTY, OP_SORT, OP_VECTORS, ShadeLight, decode_sod_lit,
};
use stunt_render::{CameraController, LAYER_NONE, Look, Offscreen, RenderOptions, RenderedPage};

const WALL: u16 = 12;

/// The wall's distance to the eye's left and its foot and head, in metres.
const SIDE: i16 = 5;
const HEIGHT: i16 = 4;

/// The game shape whose corners are `points`, one two-sided quad of them in order.
fn quad_stream(points: [[i16; 3]; 4]) -> Vec<u8> {
    let mut words = vec![OP_ID, 10, 0, 0, 0];
    words.extend([OP_VECTORS, 4, 0]);
    #[expect(
        clippy::cast_sign_loss,
        reason = "a word holds the raw coordinate's bits"
    )]
    words.extend(points.iter().flatten().map(|&c| c as u16));
    words.extend([OP_COLOR, 15, OP_POLYZ, 4, 0, 12, 24, 36]);
    words.extend([OP_COLOR, 15, OP_POLYZ, 4, 0, 36, 24, 12]);
    words.push(OP_RETURN);
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// A wall on the plane x = -[`SIDE`], from 400 m behind an eye at the origin looking along -z to
/// 500 m ahead of it. A decoded shape's x and y are its stream's negated.
fn wall_stream() -> Vec<u8> {
    quad_stream([
        [SIDE, HEIGHT, 400],
        [SIDE, HEIGHT, -500],
        [SIDE, -HEIGHT, -500],
        [SIDE, -HEIGHT, 400],
    ])
}

/// A level roof 100 m up, over the eye's head and far out of its view, from 400 m behind it to
/// 500 m ahead.
fn roof_stream() -> Vec<u8> {
    quad_stream([
        [20, -100, 400],
        [20, -100, -500],
        [-20, -100, -500],
        [-20, -100, 400],
    ])
}

/// The eye at the origin at tick 0, and 10 m back at tick 1, where the whole wall is ahead.
fn scene() -> FilmScene {
    scene_of(wall_stream(), 0.0, false)
}

/// The shape `stream` as an actor at the origin, the eye `up` metres over it, at `z` = 0 at tick
/// 0 and 10 m back at tick 1; it casts a shadow when `casts_shadow`.
fn scene_of(stream: Vec<u8>, up: f32, casts_shadow: bool) -> FilmScene {
    let slices = [0.0, 10.0]
        .into_iter()
        .zip(0u16..)
        .map(|(z, tick)| SliceKeyframe {
            record: TrajectoryRecord {
                tick: u32::from(tick),
                camera: CameraTransform {
                    eye: [0.0, up, z],
                    target: [0.0, up, z - 1.0],
                    fov_degrees: 45.0,
                    cut_from_previous: true,
                    ..Default::default()
                },
                actors: vec![ActorTransform {
                    actor_id: 1,
                    model_name: "WALL".to_string(),
                    shape_id: WALL,
                    rotation_quat: [0.0, 0.0, 0.0, 1.0],
                    position_meters: [0.0; 3],
                    state_mask: 0,
                    casts_shadow,
                    view: false,
                    joint_angles_bam: Vec::new(),
                }],
                audio_cues: Vec::new(),
                palette: Default::default(),
                bank: Default::default(),
            },
            tick: u32::from(tick),
            tick_duration: 1,
        })
        .collect();
    let world = ShadeLight::WORLD_0X2D;
    let shape =
        decode_sod_lit(&stream, "WALL", None, DecodeMode::Lenient, world).expect("decode the wall");
    let streams = HashMap::from([(WALL, ("WALL".to_string(), stream))]);
    FilmScene::new(
        FilmTimeline::new(slices, Vec::new()),
        HashMap::from([(WALL, shape)]),
        None,
    )
    .with_relit_shapes(RelitShapes::new(streams, world))
}

/// The lowest drawn row of `page`'s column `col`.
fn foot(page: &RenderedPage, col: usize) -> Option<usize> {
    let (width, height) = (page.width() as usize, page.height() as usize);
    (0..height)
        .rev()
        .find(|&row| page.layers().get(row * width + col) != Some(&LAYER_NONE))
}

#[test]
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "page coordinates are small"
)]
fn a_wall_reaching_behind_the_eye_keeps_its_foot_on_the_line() {
    common::gpu_test(|| {
        let scene = scene();
        let Some(mut test) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::default(), RenderOptions::default())
        else {
            return;
        };
        let frame = scene.frame(0.0);
        let page = test.draw(&frame);
        let mut controller = CameraController::default();
        controller.set_authored_transform(frame.view);
        let (width, height) = (page.width() as f32, page.height() as f32);
        let on_page = |z: f32| {
            let clip = controller.world_view_proj()
                * glam::Vec4::new(-f32::from(SIDE), -f32::from(HEIGHT), z, 1.0);
            (
                f32::midpoint(clip.x / clip.w, 1.0) * width,
                f32::midpoint(1.0, -clip.y / clip.w) * height,
            )
        };
        // The exact line of the foot, through two points ahead of the eye.
        let ((x0, y0), (x1, y1)) = (on_page(-10.0), on_page(-40.0));
        let slope = (y1 - y0) / (x1 - x0);
        // A row of the 200 the game draws.
        let row = height / 200.0;
        let mut seen = 0;
        for share in [0.02, 0.1, 0.2, 0.3] {
            let col = (width * share) as usize;
            let y = y0 + slope * (col as f32 + 0.5 - x0);
            if y >= height - row {
                continue;
            }
            let drawn = foot(&page, col).expect("the wall covers the column");
            let off = drawn as f32 + 0.5 - y;
            assert!(
                off.abs() <= row,
                "column {col}: the foot is at row {drawn}, {off} rows from the line at {y}"
            );
            seen += 1;
        }
        assert!(seen >= 2, "the line leaves the page too soon to test");
    });
}

#[test]
fn a_cut_actor_draws_whole_once_it_is_ahead_again() {
    common::gpu_test(|| {
        let scene = scene();
        let shoot = |ticks: &[f32]| {
            let mut test = common::gpu_or_skip_offscreen(
                &scene,
                Offscreen::default(),
                RenderOptions::default(),
            )?;
            ticks
                .iter()
                .map(|&t| test.draw(&scene.frame(t)).indices().to_vec())
                .next_back()
        };
        let Some(alone) = shoot(&[1.0]) else {
            return;
        };
        let after_cut = shoot(&[0.0, 1.0]).expect("a GPU drew one page");
        assert_eq!(after_cut, alone);
    });
}

#[test]
fn a_cut_actor_keeps_its_whole_shadow() {
    common::gpu_test(|| {
        // The roof is far above the view, so the cut takes all of it that is near; only its
        // shadow, on the ground below, is on the page.
        let scene = scene_of(roof_stream(), 2.0, true);
        let Some(mut test) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::default(), RenderOptions::default())
        else {
            return;
        };
        let frame = scene.frame(0.0);
        let page = test.draw(&frame);
        let mut controller = CameraController::default();
        controller.set_authored_transform(frame.view);
        let clip = controller.world_view_proj() * glam::Vec4::new(0.0, 0.0, -10.0, 1.0);
        #[expect(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the point projects inside a small page"
        )]
        let (col, row) = (
            (f32::midpoint(clip.x / clip.w, 1.0) * page.width() as f32) as usize,
            (f32::midpoint(1.0, -clip.y / clip.w) * page.height() as f32) as usize,
        );
        assert_ne!(
            page.layers().get(row * page.width() as usize + col),
            Some(&LAYER_NONE),
            "the ground 10 m ahead is shaded at ({col}, {row})"
        );
    });
}

/// A square `half` raw units to each side of the shape's axis at raw `z`, drawn in both
/// windings, at scale index 14 (1/16384 m/unit); turned about raw y by bank word `0x14`.
fn panel_stream(half: i16, z: i16) -> Vec<u8> {
    let mut words = vec![OP_ID, 10, 0, 14, 0, OP_PUSHRELMAT, OP_ROTY, 0x14];
    words.extend([OP_VECTORS, 4, 0]);
    for [x, y] in [[-half, -half], [half, -half], [half, half], [-half, half]] {
        #[expect(
            clippy::cast_sign_loss,
            reason = "a word holds the raw coordinate's bits"
        )]
        words.extend([x as u16, y as u16, z as u16]);
    }
    words.extend([OP_COLOR, 15, OP_POLYZ, 4, 0, 12, 24, 36]);
    words.extend([OP_COLOR, 15, OP_POLYZ, 4, 0, 36, 24, 12]);
    words.extend([OP_POPRELMAT, OP_RETURN]);
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// Draws `stream` as an actor `ahead` metres in front of the eye under bank `bank`, and requires
/// it at the page's centre.
fn assert_drawn_at_centre(stream: Vec<u8>, ahead: f32, bank: AngleBank) {
    let scene = scene_of(stream, 0.0, false);
    let Some(mut test) =
        common::gpu_or_skip_offscreen(&scene, Offscreen::default(), RenderOptions::default())
    else {
        return;
    };
    let mut frame = scene.frame(0.0);
    for actor in &mut frame.actors {
        actor.bank = bank;
        if let Some(z) = actor.world_matrix.get_mut(14) {
            *z = -ahead;
        }
    }
    let page = test.draw(&frame);
    let (col, row) = (page.width() as usize / 2, page.height() as usize / 2);
    assert_ne!(
        page.layers().get(row * page.width() as usize + col),
        Some(&LAYER_NONE),
        "the panel 5 cm ahead draws at the centre ({col}, {row})"
    );
}

#[test]
fn a_close_actor_inside_the_default_near_plane_is_drawn() {
    common::gpu_test(|| {
        // A 2 cm square 5 cm ahead, wholly closer than DEFAULT_NEAR_CLIP (0.1 m).
        assert_drawn_at_centre(panel_stream(164, -820), 0.0, AngleBank::REST);
    });
}

#[test]
fn a_close_actor_covering_the_view_is_drawn() {
    common::gpu_test(|| {
        // A 40 cm square 5 cm ahead, every corner outside the view.
        assert_drawn_at_centre(panel_stream(3277, -820), 0.0, AngleBank::REST);
    });
}

#[test]
fn a_close_actor_turned_inside_the_default_near_plane_is_drawn() {
    common::gpu_test(|| {
        // The actor 50 cm ahead, its panel 95 cm ahead at rest and 5 cm once half turned.
        let half_turn = AngleBank::new([0, 0, 0x8000, 0, 0, 0]);
        assert_drawn_at_centre(panel_stream(164, -7373), 0.5, half_turn);
    });
}

/// A panel 2 m square facing the eye, at scale index `scale_index`, `metre` raw units to the
/// metre.
fn facing_panel_stream(scale_index: u16, metre: i16) -> Vec<u8> {
    let mut words = vec![OP_ID, 10, 0, scale_index, 0, OP_VECTORS, 4, 0];
    for [x, y] in [[-1, -1], [1, -1], [1, 1], [-1, 1]] {
        #[expect(
            clippy::cast_sign_loss,
            reason = "a word holds the raw coordinate's bits"
        )]
        words.extend([(x * metre) as u16, (y * metre) as u16, 0]);
    }
    words.extend([OP_COLOR, 15, OP_POLYZ, 4, 0, 12, 24, 36]);
    words.extend([OP_COLOR, 15, OP_POLYZ, 4, 0, 36, 24, 12]);
    words.push(OP_RETURN);
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// A close actor of a coarse shape is drawn on `PLAYONE`'s whole-number corners. At scale 4
/// the register unit is 1/8 m, and a level view's draw matrix, a little short of 1, floors
/// the corners of a panel 16 units from the eye to 8 units left of the axis, 7 right of it
/// and 15 deep: the panel is drawn a thirtieth of its width to the left of where a fine
/// shape keeps it. The view looks straight along an axis, where a matrix
/// rounded from floats holds an entry of 1.0, which no 16-bit word holds.
#[test]
fn a_close_coarse_actor_is_drawn_on_whole_number_corners() {
    common::gpu_test(|| {
        let columns = |scale_index: u16, metre: i16| {
            let stream = facing_panel_stream(scale_index, metre);
            let scene = scene_of(stream, 0.0, false);
            let mut test = common::gpu_or_skip_offscreen(
                &scene,
                Offscreen::default(),
                RenderOptions::default(),
            )?;
            let mut frame = scene.frame(0.0);
            frame.view.view_matrix = Some(stunt_core::sod::view_matrix([0, 0, 0x8000], 8192));
            for actor in &mut frame.actors {
                if let Some(z) = actor.world_matrix.get_mut(14) {
                    *z = -2.0;
                }
            }
            let page = test.draw(&frame);
            let (wide, row) = (page.width() as usize, page.height() as usize / 2);
            let drawn: Vec<usize> = (0..wide)
                .filter(|col| page.layers().get(row * wide + col) != Some(&LAYER_NONE))
                .collect();
            Some((*drawn.first()?, *drawn.last()?))
        };
        let (Some(coarse), Some(fine)) = (columns(4, 16), columns(14, 16384)) else {
            return;
        };
        let shift = (fine.1 - fine.0) / 30;
        assert!(
            (fine.0 - coarse.0).abs_diff(shift) <= 1 && (fine.1 - coarse.1).abs_diff(shift) <= 1,
            "coarse {coarse:?}, fine {fine:?}, shift {shift}"
        );
    });
}

/// At scale index 4, a 1 m panel 1.5 m up in a part bank word `0x14` turns, and a second one
/// 1.5 m aside in no part, both facing the eye.
fn posed_panels_stream() -> Vec<u8> {
    let mut words = vec![OP_ID, 10, 0, 4, 0];
    let panel = |words: &mut Vec<u16>, [across, up]: [i16; 2], first: u16| {
        words.extend([OP_VECTORS, 4, first]);
        for [x, y] in [[-8, -8], [8, -8], [8, 8], [-8, 8]] {
            #[expect(
                clippy::cast_sign_loss,
                reason = "a word holds the raw coordinate's bits"
            )]
            words.extend([(across + x) as u16, (up + y) as u16, 0]);
        }
        let [a, b, c, d] = [0, 1, 2, 3].map(|corner| first + 12 * corner);
        words.extend([OP_COLOR, 15, OP_POLYZ, 4, a, b, c, d]);
        words.extend([OP_COLOR, 15, OP_POLYZ, 4, d, c, b, a]);
    };
    words.extend([OP_PUSHRELMAT, OP_ROTY, 0x14]);
    panel(&mut words, [0, -24], 0);
    words.push(OP_POPRELMAT);
    panel(&mut words, [24, 0], 48);
    words.push(OP_RETURN);
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// A turned part's points are not on the register tape, so a posed shape's tape holds fewer
/// corners than the one at rest, and each vertex's corner is its place on the tape of its own
/// decode: the part that does not turn draws as at rest.
#[test]
fn a_posed_coarse_actor_takes_its_corners_from_its_own_tape() {
    common::gpu_test(|| {
        let scene = scene_of(posed_panels_stream(), 0.0, false);
        let Some(mut test) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::default(), RenderOptions::default())
        else {
            return;
        };
        let mut row = |bank: AngleBank| {
            let mut frame = scene.frame(0.0);
            frame.view.view_matrix = Some(stunt_core::sod::view_matrix([0, 0, 0x8000], 8192));
            for actor in &mut frame.actors {
                actor.bank = bank;
                if let Some(z) = actor.world_matrix.get_mut(14) {
                    *z = -4.0;
                }
            }
            let page = test.draw(&frame);
            let (wide, high) = (page.width() as usize, page.height() as usize);
            page.layers()
                .iter()
                .skip(high / 2 * wide)
                .take(wide)
                .map(|&layer| layer != LAYER_NONE)
                .collect::<Vec<bool>>()
        };
        let rest = row(AngleBank::REST);
        assert!(rest.iter().any(|&lit| lit), "the fixed panel is on the row");
        assert_eq!(row(AngleBank::new([0, 0, 0x8000, 0, 0, 0])), rest);
    });
}

/// At scale index 10: a 1 m square in a part bank word `0x14` turns, never drawn, and two
/// fixed ones 200 raw units apart in depth. A `REJ` face on the turned part's registers steers
/// only a `SORT` of the fixed squares, colour 15 in its inline branch and 14 in the other.
fn steered_sort_stream() -> Vec<u8> {
    let mut words = vec![OP_ID, 10, 0, 10, 0];
    let square = |words: &mut Vec<u16>, z: i16, first: u16| {
        words.extend([OP_VECTORS, 4, first]);
        for [x, y] in [[-1, -1], [1, -1], [1, 1], [-1, 1]] {
            #[expect(
                clippy::cast_sign_loss,
                reason = "a word holds the raw coordinate's bits"
            )]
            words.extend([(x * 512) as u16, (y * 512) as u16, z as u16]);
        }
    };
    words.extend([OP_PUSHRELMAT, OP_ROTY, 0x14]);
    square(&mut words, 0, 48);
    words.push(OP_POPRELMAT);
    square(&mut words, 0, 0);
    square(&mut words, 200, 96);
    words.extend([OP_REJ, 1, 2, 48, 60, 72, 24, 12, 0]);
    words.extend([OP_SORT, 74, 38, 2]);
    for (colour, first) in [(15, 0), (14, 96)] {
        let [a, b, c, d] = [0, 1, 2, 3].map(|corner| first + 12 * corner);
        words.extend([OP_COLOR, colour, OP_POLYZ, 4, a, b, c, d]);
        words.extend([OP_COLOR, colour, OP_POLYZ, 4, d, c, b, a]);
        words.push(OP_RETURN);
    }
    words.push(OP_RETURN);
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// A lit model kept for a new pose of the same layout takes that pose's register tape: a face
/// on a turned part leaves the tape, and with it the `SORT` it steers, though no node changes.
#[test]
fn a_new_pose_of_the_same_layout_takes_its_own_register_tape() {
    common::gpu_test(|| {
        let stream = steered_sort_stream();
        let world = ShadeLight::WORLD_0X2D;
        let shape = decode_sod_lit(&stream, "STEER", None, DecodeMode::Lenient, world)
            .expect("decode the squares");
        let streams = HashMap::from([(WALL, ("STEER".to_string(), stream))]);
        let timeline = scene().timeline().clone();
        let scene = FilmScene::new(timeline, HashMap::from([(WALL, shape)]), None)
            .with_relit_shapes(RelitShapes::new(streams, world).with_paint(true));
        // The palette index at the page's centre under each bank of `banks` in turn.
        let centre = |banks: &[AngleBank]| {
            let mut test = common::gpu_or_skip_offscreen(
                &scene,
                Offscreen::default(),
                RenderOptions::default(),
            )?;
            let mut last = None;
            for &bank in banks {
                let mut frame = scene.frame(0.0);
                frame.view.view_matrix = Some(stunt_core::sod::view_matrix([0, 0, 0x8000], 8192));
                for actor in &mut frame.actors {
                    actor.bank = bank;
                    if let Some(z) = actor.world_matrix.get_mut(14) {
                        *z = -4.0;
                    }
                }
                let page = test.draw(&frame);
                let at =
                    page.height() as usize / 2 * page.width() as usize + page.width() as usize / 2;
                last = page.indices().get(at).copied();
            }
            last
        };
        let slight = AngleBank::new([0, 0, 0, 0, 0, 0x1000]);
        let turned = AngleBank::new([0, 0, 0x8000, 0, 0, 0]);
        let (Some(alone), Some(after)) = (centre(&[turned]), centre(&[slight, turned])) else {
            return;
        };
        assert_eq!(after, alone);
    });
}

#[test]
fn the_modern_look_draws_an_actor_two_centimetres_ahead() {
    common::gpu_test(|| {
        let scene = scene_of(panel_stream(164, -328), 0.0, false);
        let options = RenderOptions {
            look: Look::Modern,
            ..RenderOptions::default()
        };
        let Some(mut test) = common::gpu_or_skip_offscreen(&scene, Offscreen::default(), options)
        else {
            return;
        };
        let page = test.draw(&scene.frame(0.0));
        let (col, row) = (page.width() as usize / 2, page.height() as usize / 2);
        assert_ne!(
            page.layers().get(row * page.width() as usize + col),
            Some(&LAYER_NONE),
            "the panel 2 cm ahead draws at the centre ({col}, {row})"
        );
    });
}

/// A level two-sided square 1 m under the eye, reaching far past it on every side. `PLAYONE`
/// fills its back face over the sky (`crates/stunt-render/src/back_face.rs`).
#[test]
fn a_two_sided_square_seen_all_but_edge_on_fills_the_page() {
    common::gpu_test(|| {
        let square = quad_stream([
            [-5000, 1, 5000],
            [5000, 1, 5000],
            [5000, 1, -5000],
            [-5000, 1, -5000],
        ]);
        let scene = scene_of(square, 0.0, false);
        let Some(mut test) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::default(), RenderOptions::default())
        else {
            return;
        };
        let page = test.draw(&scene.frame(0.0));
        let width = page.width() as usize;
        let open = page.layers().iter().position(|&layer| layer == LAYER_NONE);
        assert_eq!(
            open.map(|at| (at % width, at / width)),
            None,
            "the first pixel nothing is drawn on"
        );
    });
}
