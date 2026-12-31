#![expect(
    clippy::cast_possible_truncation,
    reason = "these tests pack synthetic values into the fixed-width fields of fixture bytes"
)]
//! Film scene assembly and frame sampling through the public [`stunt_core::scene`] interface.
//!
//! Everything is synthetic: fixture SODs and anchors from `tests/fixtures/`, plus
//! hand-built `.FLM` and `.ALL` bytes, so nothing depends on `corpus/`.

use crate::common;

use std::collections::HashMap;

use common::{ACTOR_RZ_BAM, push_interp, res_file};
use stunt_core::contracts::{BankVariables, SodModelIr, SodStop, SodStopReason};
use stunt_core::flm::{
    FilmTimeline, FlmError, SIF_DRAW, SIF_EXISTS, SIF_MOVES, SIF_ROTATES, SIF_SHADOW,
};
use stunt_core::link::LinkError;
use stunt_core::scene::{
    FilmScene, PlacedIsland, SceneError, SceneInputs, ShapeSource, SpriteDraw, WorldSource,
    angle_bank,
};
use stunt_core::sod::{DecodeMode, EPSILON_DISPLACEMENT, OP_TAP, decode_sod};
use stunt_core::vfs::{res_regions, write_all};
use stunt_core::world::ScnStopReason;

fn fixture(name: &str) -> Vec<u8> {
    let dir = crate::test_support::workspace_root()
        .join("tests")
        .join("fixtures");
    std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("read {name}: {e}"))
}

/// A one-slice film: camera at `eye` in slot 0, then one actor per `(shape_id, position)`.
fn film(eye: [f32; 3], actors: &[(u16, [f32; 3])]) -> Vec<u8> {
    film_with_actor_rotation(eye, actors, ACTOR_RZ_BAM, ACTOR_FLAGS)
}

/// The create flags of every actor slot [`film`] writes.
const ACTOR_FLAGS: u8 = SIF_EXISTS | SIF_DRAW | SIF_MOVES | SIF_ROTATES;

/// Like [`film`], with every actor turned `actor_rz_bam` and created with `actor_flags`.
fn film_with_actor_rotation(
    eye: [f32; 3],
    actors: &[(u16, [f32; 3])],
    actor_rz_bam: u16,
    actor_flags: u8,
) -> Vec<u8> {
    let mut body = vec![0x9B, (actors.len() + 1) as u8];
    body.extend_from_slice(&[0x00, SIF_EXISTS | SIF_MOVES | SIF_ROTATES, 0x90]);
    for (i, (shape_id, _)) in actors.iter().enumerate() {
        body.push(1 + i as u8);
        body.push(actor_flags);
        body.extend_from_slice(&shape_id.to_le_bytes());
    }
    push_interp(&mut body, 0x40, eye, 0);
    for (i, (_, pos)) in actors.iter().enumerate() {
        push_interp(&mut body, 0x41 + i as u8, *pos, actor_rz_bam);
    }
    body.push(0xFF);

    let mut bytes = b"FILM".to_vec();
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.push(0);
    bytes.extend_from_slice(&body);
    bytes
}

/// An `.ALL` archive of `(resource id, payload)` chunks.
fn archive(chunks: &[(u16, &[u8])]) -> Vec<u8> {
    let n = chunks.len();
    let mut out = (n as u16).to_le_bytes().to_vec();
    for (id, _) in chunks {
        out.extend_from_slice(&id.to_le_bytes());
    }
    let mut offset = 2 + n * 6;
    for (_, data) in chunks {
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += data.len();
    }
    for (_, data) in chunks {
        out.extend_from_slice(data);
    }
    out
}

fn model(bytes: &[u8]) -> SodModelIr {
    decode_sod(bytes, "MODEL", None, DecodeMode::Strict).expect("fixture model")
}

fn scene_inputs(film: &[u8]) -> SceneInputs<'_> {
    SceneInputs {
        film,
        shapes: None,
        anchors: None,
        world: WorldSource::default(),
        paint_actors: false,
        close_seams: false,
        stand_ins: None,
    }
}

/// The game's island holding `scenery` alone.
fn on_scenery(scenery: &[u8]) -> WorldSource<'_> {
    WorldSource::Placed(PlacedIsland {
        scenery: Some(scenery.into()),
        ..PlacedIsland::default()
    })
}

#[test]
fn actors_sharing_a_shape_get_separate_draws() {
    let film = film(
        [0.0, 0.0, 10.0],
        &[(7, [3.0, 0.0, 0.0]), (7, [0.0, 4.0, 10.0])],
    );
    let all = archive(&[(7, &fixture("synthetic_minimal.sod"))]);
    let (scene, report) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&film)
    })
    .expect("load");

    assert!(report.skipped.is_empty());
    assert!(
        scene
            .shape(7)
            .and_then(SodModelIr::decode)
            .expect("decoded shape")
            .stop
            .is_none()
    );
    assert!(report.film_stop.is_none());
    assert!(!report.anchors_loaded);
    assert!(report.world.is_none());
    assert!(scene.shape(7).is_some());
    assert_eq!(scene.shapes().count(), 1);

    let frame = scene.frame(0.0);
    assert!(!frame.world);
    assert_eq!(frame.view.eye, [0.0, 0.0, 10.0]);
    assert_eq!(frame.actors.len(), 2);
    assert!(frame.actors.iter().all(|a| a.shape_id == 7));
    assert_ne!(frame.actors[0].world_matrix, frame.actors[1].world_matrix);
    // Column-major translation lives in elements 12..15.
    assert_eq!(&frame.actors[0].world_matrix[12..15], &[3.0, 0.0, 0.0]);
    assert_eq!(&frame.actors[1].world_matrix[12..15], &[0.0, 4.0, 10.0]);
}

/// A slot created with `SIF_SHADOW` gets a shadow matrix: its own x and z rows, every model
/// height dropped, on `y = 0` (no world) lifted the `[I5]` 1 mm. A slot without it gets none.
#[test]
fn a_shadow_slot_gets_its_matrix_flattened_onto_the_ground() {
    let all = archive(&[(7, &fixture("synthetic_minimal.sod"))]);
    let draw = |flags: u8| {
        let film = film_with_actor_rotation(
            [0.0, 0.0, 10.0],
            &[(7, [3.0, 2.0, 0.0])],
            ACTOR_RZ_BAM,
            flags,
        );
        let (scene, _) = FilmScene::load(&SceneInputs {
            shapes: Some(ShapeSource::Archive(&all)),
            ..scene_inputs(&film)
        })
        .expect("load");
        let actor = &scene.frame(0.0).actors[0];
        (actor.world_matrix, actor.shadow_matrix)
    };
    assert_eq!(draw(ACTOR_FLAGS).1, None);

    let (world, shadow) = draw(ACTOR_FLAGS | SIF_SHADOW);
    let shadow = shadow.expect("a SIF_SHADOW slot casts a shadow");
    // Column-major: row 1 (y) is elements 1, 5, 9, 13.
    assert_eq!([shadow[1], shadow[5], shadow[9]], [0.0; 3]);
    assert!(
        (shadow[13] - EPSILON_DISPLACEMENT).abs() < 1e-7,
        "{}",
        shadow[13]
    );
    for i in [0, 2, 4, 6, 8, 10, 12, 14] {
        assert_eq!(shadow[i], world[i], "x and z rows kept, element {i}");
    }
}

/// A one-slice film whose view slot 0 is created with `view_flags` (and shape 7 when they
/// carry `SIF_DRAW`) at `eye`, beside one shadowed actor of shape 7 at `(3, 2, 0)`.
fn film_with_view_flags(eye: [f32; 3], view_flags: u8) -> Vec<u8> {
    let mut body = vec![0x9B, 2, 0x00, view_flags];
    if view_flags & SIF_DRAW != 0 {
        body.extend_from_slice(&7u16.to_le_bytes());
    }
    body.extend_from_slice(&[0x90, 0x01, ACTOR_FLAGS | SIF_SHADOW]);
    body.extend_from_slice(&7u16.to_le_bytes());
    push_interp(&mut body, 0x40, eye, 0);
    push_interp(&mut body, 0x41, [3.0, 2.0, 0.0], ACTOR_RZ_BAM);
    body.push(0xFF);
    let mut bytes = b"FILM".to_vec();
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.push(0);
    bytes.extend_from_slice(&body);
    bytes
}

/// A drawn, shadowed view slot gets a draw of its shadow alone, under the eye on `y = 0`
/// lifted the `[I5]` 1 mm (`actor-shadow.md`); without `SIF_SHADOW` or a shape
/// it gets no draw, as before.
#[test]
fn a_shadowed_view_slot_draws_its_shadow_alone() {
    let all = archive(&[(7, &fixture("synthetic_minimal.sod"))]);
    let eye = [1.0, 0.15, 10.0];
    let frame = |view_flags: u8| {
        let film = film_with_view_flags(eye, view_flags);
        let timeline = FilmTimeline::from_bytes(&film).expect("timeline");
        let views: Vec<bool> = timeline.slices()[0]
            .record
            .actors
            .iter()
            .map(|a| a.view)
            .collect();
        let (scene, _) = FilmScene::load(&SceneInputs {
            shapes: Some(ShapeSource::Archive(&all)),
            ..scene_inputs(&film)
        })
        .expect("load");
        (views, scene.frame(0.0))
    };

    let (views, shadowed) = frame(ACTOR_FLAGS | SIF_SHADOW);
    assert_eq!(views, [true, false]);
    let [view, actor] = shadowed.actors.as_slice() else {
        panic!("two draws, got {}", shadowed.actors.len());
    };
    assert!(view.shadow_only && !actor.shadow_only);
    assert!(actor.shadow_matrix.is_some());
    let shadow = view.shadow_matrix.expect("the view slot's shadow");
    let [x, _, z] = shadowed.view.eye;
    assert_eq!([shadow[12], shadow[14]], [x, z]);
    assert!(
        (shadow[13] - EPSILON_DISPLACEMENT).abs() < 1e-7,
        "{}",
        shadow[13]
    );

    for flags in [
        ACTOR_FLAGS,
        SIF_EXISTS | SIF_MOVES | SIF_ROTATES | SIF_SHADOW,
    ] {
        let (views, plain) = frame(flags);
        assert_eq!(views, [false], "view flags {flags:#04x}");
        assert!(plain.actors.iter().all(|a| !a.shadow_only));
    }
}

#[test]
fn actor_is_drawn_without_its_shapes_ground_offset() {
    // The decoder lifts every vertex by `ground_y_offset`; an actor's film position is
    // already its model origin, so the draw takes the lift back out along the actor's +Y.
    let mut sod = fixture("synthetic_minimal.sod");
    sod[4..6].copy_from_slice(&40i16.to_le_bytes());
    // A quarter turn, so the actor's +Y is not world +Y and the lift's axis is tested.
    let film = film_with_actor_rotation(
        [0.0, 0.0, 10.0],
        &[(7, [3.0, 2.0, 0.0])],
        0x4000,
        ACTOR_FLAGS,
    );
    let all = archive(&[(7, &sod)]);
    let (scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&film)
    })
    .expect("load");
    let header = scene
        .shape(7)
        .and_then(SodModelIr::decode)
        .expect("decoded shape")
        .header;
    let lift = f32::from(header.ground_y_offset) * header.scale_factor;
    assert!(lift > 0.0);

    let frame = scene.frame(0.0);
    let m = frame.actors[0].world_matrix;
    assert!(
        (m[5] - 1.0).abs() > 0.5,
        "actor basis is unrotated: {:?}",
        &m[4..7]
    );
    let expected = [3.0 - m[4] * lift, 2.0 - m[5] * lift, -m[6] * lift];
    for (got, want) in m[12..15].iter().zip(expected) {
        assert!(
            (got - want).abs() < 1e-5,
            "{:?} != {expected:?}",
            &m[12..15]
        );
    }
    // The pending-list entry stays at the slot's position, off the lifted origin.
    let position = frame.actors[0].position;
    for (got, want) in position.iter().zip([3.0, 2.0, 0.0]) {
        assert!((got - want).abs() < 1e-5, "{position:?}");
    }
}

#[test]
fn distance_is_eye_to_actor_position() {
    let film = film(
        [0.0, 0.0, 10.0],
        &[(7, [3.0, 0.0, 10.0]), (7, [0.0, 4.0, 10.0])],
    );
    let all = archive(&[(7, &fixture("synthetic_minimal.sod"))]);
    let (scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&film)
    })
    .expect("load");

    let frame = scene.frame(0.0);
    assert!((frame.actors[0].distance - 3.0).abs() < 1e-4);
    assert!((frame.actors[1].distance - 4.0).abs() < 1e-4);
}

#[test]
fn frame_from_the_film_camera_is_the_frame() {
    let film = film(
        [0.0, 0.0, 10.0],
        &[(7, [3.0, 0.0, 10.0]), (7, [0.0, 4.0, 10.0])],
    );
    let all = archive(&[(7, &fixture("synthetic_minimal.sod"))]);
    let (scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&film)
    })
    .expect("load");

    for tick in [0.0, 1.0, 7.0] {
        let camera = scene.timeline().sample(tick).expect("camera").camera;
        assert_eq!(scene.frame_from(tick, &camera), scene.frame(tick));
    }
}

#[test]
fn frame_from_another_camera_follows_that_eye() {
    let actors = [(7, [3.0, 0.0, 10.0]), (7, [0.0, 4.0, 10.0])];
    let other_eye = [0.0, 0.0, 0.0];
    let source = film([0.0, 0.0, 10.0], &actors);
    let other = film(other_eye, &actors);
    let all = archive(&[(7, &fixture("synthetic_minimal.sod"))]);
    let (scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&source)
    })
    .expect("load");
    let (other_scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&other)
    })
    .expect("load");

    let tick = 0.0;
    let camera = other_scene.timeline().sample(tick).expect("camera").camera;
    assert_eq!(camera.eye, other_eye);
    let frame = scene.frame_from(tick, &camera);
    let expected = other_scene.frame(tick);

    assert_eq!(frame.lens, expected.lens);
    assert_eq!(frame.view, expected.view);
    assert_eq!(frame.actors.len(), expected.actors.len());
    for (draw, want) in frame.actors.iter().zip(&expected.actors) {
        assert!(
            (draw.distance - want.distance).abs() < 1e-4,
            "{} != {}",
            draw.distance,
            want.distance
        );
    }
}

#[test]
fn actor_without_a_shape_is_not_drawn() {
    let film = film([0.0, 0.0, 10.0], &[(7, [0.0; 3]), (9, [1.0, 0.0, 0.0])]);
    let all = archive(&[(7, &fixture("synthetic_minimal.sod"))]);
    let (scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&film)
    })
    .expect("load");

    let frame = scene.frame(0.0);
    assert_eq!(frame.actors.len(), 1);
    assert_eq!(frame.actors[0].shape_id, 7);
    assert!(scene.shape(9).is_none());
}

#[test]
fn undecodable_chunk_is_skipped_and_reported() {
    let film = film([0.0, 0.0, 10.0], &[(7, [0.0; 3])]);
    // Header word 0x000C names the chunk MODEL_*.SOD but the body is truncated.
    let bad = [0x0C, 0x00, 0x01];
    let all = archive(&[(7, &fixture("synthetic_minimal.sod")), (8, &bad)]);
    let (scene, report) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&film)
    })
    .expect("load");

    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].name, "MODEL_0008.SOD");
    assert_eq!(scene.shapes().count(), 1);
}

#[test]
fn tap_shape_without_anchors_is_reported_partial() {
    let film = film([0.0, 0.0, 10.0], &[(5, [0.0; 3])]);
    let all = archive(&[(5, &fixture("synthetic_tap.sod"))]);

    let (scene, report) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&film)
    })
    .expect("load");
    assert!(!report.anchors_loaded);
    let record = scene
        .shape(5)
        .and_then(SodModelIr::decode)
        .expect("decoded shape");
    assert_eq!(
        record.stop,
        Some(SodStop {
            offset: 10,
            opcode: OP_TAP,
            reason: SodStopReason::MissingAnchors,
        })
    );
    assert_eq!(scene.frame(0.0).actors.len(), 1);

    let anchors = fixture("synthetic_anchors.bin");
    let (scene, report) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        anchors: Some(&anchors),
        ..scene_inputs(&film)
    })
    .expect("load");
    assert!(report.anchors_loaded);
    assert!(
        scene
            .shape(5)
            .and_then(SodModelIr::decode)
            .expect("decoded shape")
            .stop
            .is_none()
    );
}

#[test]
fn truncated_film_surfaces_stop_reason() {
    let mut bytes = film([0.0, 0.0, 10.0], &[(7, [0.0; 3])]);
    // A second slice holding an unknown opcode stops the walk.
    bytes.extend_from_slice(&[0x10, 0x00, 0x01, 0xEF, 0xFF]);
    let (scene, report) = FilmScene::load(&scene_inputs(&bytes)).expect("load");
    assert!(matches!(
        report.film_stop,
        Some(FlmError::InvalidOpcode { opcode: 0xEF, .. })
    ));
    assert_eq!(scene.timeline().slices().len(), 1);
    assert_eq!(report.film_stop.as_ref(), scene.timeline().stop_reason());
}

#[test]
fn unreadable_inputs_are_errors() {
    let err = FilmScene::load(&scene_inputs(b"NOPE")).expect_err("bad film");
    assert!(matches!(
        err,
        SceneError::Film(FlmError::InvalidSignature { .. })
    ));

    let film = film([0.0, 0.0, 10.0], &[]);
    let err = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&[0x05])),
        ..scene_inputs(&film)
    })
    .expect_err("bad archive");
    assert!(matches!(err, SceneError::Archive(_)));
}

#[test]
fn world_is_present_when_anchors_and_map_are_supplied() {
    let film = film([0.0, 0.0, 10.0], &[]);
    let anchors = fixture("synthetic_anchors.bin");
    // A MAP.BIN of one patch after the 2-byte list head: in use, color 4, anchors 0, 1, 2.
    let mut patch = vec![0u8; 2 + 30];
    patch[2..4].copy_from_slice(&0x01FFu16.to_le_bytes());
    patch[12] = 4;
    patch[14..16].copy_from_slice(&3i16.to_le_bytes());
    for (j, v) in [0u16, 1, 2].iter().enumerate() {
        patch[16 + j * 2..18 + j * 2].copy_from_slice(&v.to_le_bytes());
    }

    let (scene, report) = FilmScene::load(&SceneInputs {
        anchors: Some(&anchors),
        world: WorldSource::Placed(PlacedIsland {
            map: Some(&patch),
            ..PlacedIsland::default()
        }),
        ..scene_inputs(&film)
    })
    .expect("load");

    let stats = report.world.expect("world stats");
    assert_eq!(stats.terrain_patches, 1);
    assert!(scene.world().is_some());
    assert!(scene.frame(0.0).world);

    let (bare, report) = FilmScene::load(&scene_inputs(&film)).expect("load");
    assert!(report.world.is_none());
    assert!(bare.world().is_none());
    assert!(!bare.frame(0.0).world);
}

#[test]
fn single_model_binds_first_actor_with_a_nonzero_shape() {
    let film = film(
        [0.0, 0.0, 10.0],
        &[(0, [1.0, 0.0, 0.0]), (6, [2.0, 0.0, 0.0])],
    );
    let timeline = FilmTimeline::from_bytes(&film).expect("timeline");
    let scene = FilmScene::with_single_model(timeline, model(&fixture("synthetic_minimal.sod")));

    assert_eq!(scene.shapes().map(|(id, _)| id).collect::<Vec<_>>(), [6]);
    let frame = scene.frame(0.0);
    assert_eq!(frame.actors.len(), 1);
    assert_eq!(frame.actors[0].shape_id, 6);
    assert_eq!(&frame.actors[0].world_matrix[12..15], &[2.0, 0.0, 0.0]);
}

#[test]
fn single_model_falls_back_to_first_actor() {
    let film = film([0.0, 0.0, 10.0], &[(0, [1.0, 0.0, 0.0])]);
    let timeline = FilmTimeline::from_bytes(&film).expect("timeline");
    let scene = FilmScene::with_single_model(timeline, model(&fixture("synthetic_minimal.sod")));

    let frame = scene.frame(0.0);
    assert_eq!(frame.actors.len(), 1);
    assert_eq!(&frame.actors[0].world_matrix[12..15], &[1.0, 0.0, 0.0]);
}

#[test]
fn single_model_without_actors_draws_at_the_origin() {
    let film = film([0.0, 0.0, 10.0], &[]);
    let timeline = FilmTimeline::from_bytes(&film).expect("timeline");
    let scene = FilmScene::with_single_model(timeline, model(&fixture("synthetic_minimal.sod")));

    let frame = scene.frame(0.0);
    assert_eq!(frame.actors.len(), 1);
    let identity = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    assert_eq!(frame.actors[0].world_matrix, identity);
    assert!((frame.actors[0].distance - 10.0).abs() < 1e-4);
}

#[test]
fn empty_timeline_yields_an_empty_frame() {
    let scene = FilmScene::new(
        FilmTimeline::new(Vec::new(), Vec::new()),
        HashMap::new(),
        None,
    );
    let frame = scene.frame(5.0);
    assert_eq!(frame.tick, 5.0);
    assert!(frame.actors.is_empty());
    assert!(!frame.world);
}

#[test]
fn caller_supplied_timeline_keeps_archive_shapes() {
    let film = film([0.0, 0.0, 10.0], &[(7, [3.0, 0.0, 0.0])]);
    let all = archive(&[(7, &fixture("synthetic_minimal.sod"))]);
    let inputs = SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&[])
    };
    let timeline = FilmTimeline::from_bytes(&film).expect("film");
    let (scene, report) = FilmScene::load_with_timeline(timeline, &inputs).expect("load");

    assert!(report.skipped.is_empty());
    assert!(scene.shape(7).is_some());
    assert_eq!(scene.frame(0.0).actors.len(), 1);
}

/// `SCENERY.scn` bytes whose root `SP_2NODE` (word 1) has the leaves of `a` (word 4) and `b`
/// (word 6) for children; pointers count 16-bit units.
fn two_leaf_scenery(a: u16, b: u16) -> Vec<u8> {
    let words: [i32; 8] = [0, 4, 8, 12, 10, i32::from(a), 10, i32::from(b)];
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// An open model at `[-1, 0, -1]..[1, h, 1]` for shape `id` in palette index `colour`.
fn open_box(id: u16, h: f32, colour: u8) -> stunt_core::world::PropOpenModel {
    stunt_core::world::PropOpenModel {
        id,
        min: [-1.0, 0.0, -1.0],
        max: [1.0, h, 1.0],
        class: stunt_core::world::PropClass::Other,
        solid: true,
        pass_through: false,
        hide_inside: None,
        flat: false,
        sprite: false,
        mesh: None,
        colour: Some(colour),
        dressing: None,
        scatter: None,
    }
}

/// With no shape source the scenery places the open models it is given, by id: a placed id
/// with none is not placed, for an id both placed and an actor's the scenery's model wins,
/// and an actor-only id keeps its own (unlifted) model though the scenery list holds one.
#[test]
fn with_no_shape_source_the_scenery_places_its_open_models() {
    let film = film(
        [0.0, 0.0, 10.0],
        &[(0x0102, [3.0, 0.0, 0.0]), (0x0104, [0.0, 0.0, 3.0])],
    );
    let scenery = two_leaf_scenery(0x0102, 0x0103);
    let scenery_models = vec![open_box(0x0102, 4.0, 44), open_box(0x0104, 9.0, 44)];
    let actor_models = vec![open_box(0x0102, 1.0, 26), open_box(0x0104, 1.0, 26)];
    let (scene, report) = FilmScene::load(&SceneInputs {
        world: WorldSource::Placed(PlacedIsland {
            scenery: Some(scenery.as_slice().into()),
            ..PlacedIsland::default()
        }),
        stand_ins: Some(std::sync::Arc::new(stunt_core::world::OpenModelStandIns {
            actors: Some(actor_models),
            scenery: scenery_models,
            hills: Vec::new(),
        })),
        ..scene_inputs(&film)
    })
    .expect("load");
    assert_eq!(report.world.map(|w| w.props_placed), Some(1));
    let shape = scene.shape(0x0102).expect("the open model");
    assert_eq!(shape.name, "OPEN_MODEL_0102");
    assert_eq!(shape.extent().map(|e| e.max[1]), Some(4.0));
    assert!(scene.shape(0x0103).is_none());
    let actor = scene.shape(0x0104).expect("the actor's open model");
    assert_eq!(actor.extent().map(|e| e.max[1]), Some(1.0));
}

/// An open model takes its row's `hide_inside` box; the film's own decoded shape of the same id
/// never does, so the game's shapes always draw.
#[test]
fn only_an_open_model_takes_its_rows_hide_inside_box() {
    let film = film([0.0, 0.0, 10.0], &[(7, [3.0, 0.0, 0.0])]);
    let inside = Some([[-0.5; 3], [0.5; 3]]);
    let mut row = open_box(7, 1.0, 26);
    row.hide_inside = inside;
    let rows = vec![row];
    let all = archive(&[(7, &fixture("synthetic_minimal.sod"))]);
    let load = |shapes| {
        let (scene, _) = FilmScene::load(&SceneInputs {
            shapes,
            stand_ins: Some(std::sync::Arc::new(stunt_core::world::OpenModelStandIns {
                actors: Some(rows.clone()),
                ..stunt_core::world::OpenModelStandIns::default()
            })),
            ..scene_inputs(&film)
        })
        .expect("load");
        scene.shape(7).expect("a shape").hide_inside
    };
    assert_eq!(load(None), inside);
    assert_eq!(load(Some(ShapeSource::Archive(&all))), None);
}

/// An actor with no model draws the 1 m box whenever actor models are given, even none of
/// its own (a film whose only actors are custom shapes), and nothing when they are not.
#[test]
fn an_actor_with_no_model_draws_a_box_only_when_actor_models_are_given() {
    let film = film([0.0, 0.0, 10.0], &[(0x7E02, [3.0, 0.0, 0.0])]);
    let load = |props: Option<Vec<_>>| {
        let stand_ins = props.map(|actors| {
            let arc: std::sync::Arc<dyn stunt_core::world::ShapeStandIns> =
                std::sync::Arc::new(stunt_core::world::OpenModelStandIns {
                    actors: Some(actors),
                    ..stunt_core::world::OpenModelStandIns::default()
                });
            arc
        });
        let (scene, _) = FilmScene::load(&SceneInputs {
            stand_ins,
            ..scene_inputs(&film)
        })
        .expect("load");
        scene.shape(0x7E02).is_some()
    };
    assert!(load(Some(Vec::new())), "given, none matching: the 1 m box");
    assert!(!load(None), "not given: undrawn");
}

/// Shapes from the game's `RES` files and from a `.ALL` copying the same items are the same
/// when the scenery places the shapes no actor draws: same ids, same decode (anchors and light
/// included), same skipped items, same draws.
#[test]
fn res_files_give_the_shapes_of_an_archive_of_their_items() {
    let minimal = fixture("synthetic_minimal.sod");
    let tap = fixture("synthetic_tap.sod");
    let anchors = fixture("synthetic_anchors.bin");
    // Item 1 is a name table, not a shape; item 4 starts like a shape but does not decode.
    let broken: &[u8] = &[0x0C, 0x00, 0x01];
    let props = res_file(0x01, &[b"NAMES\0", &minimal, &tap, broken, &minimal]);
    let planes = res_file(0x7F, &[&minimal]);
    let sound = res_file(0xC0, &[&minimal]);
    let files = [&sound, &props, &planes].map(|bytes| res_regions(bytes).expect("split"));
    let all = write_all(&[
        (0x0101, b"NAMES\0"),
        (0x0102, &minimal),
        (0x0103, &tap),
        (0x0104, broken),
        (0x0105, &minimal),
        (0x7F01, &minimal),
    ])
    .expect("archive");

    let film = film(
        [0.0, 0.0, 10.0],
        &[(0x0103, [3.0, 0.0, 0.0]), (0x7F01, [0.0, 4.0, 10.0])],
    );
    // Placing the broken item makes the `RES` scene decode every item, as the archive does,
    // item 5 too, which nothing places.
    let scenery = two_leaf_scenery(0x0102, 0x0104);
    let load = |shapes| {
        FilmScene::load(&SceneInputs {
            shapes: Some(shapes),
            anchors: Some(&anchors),
            world: on_scenery(&scenery),
            ..scene_inputs(&film)
        })
        .expect("load")
    };
    let (from_res, res_report) = load(ShapeSource::Res(&files));
    let (from_all, all_report) = load(ShapeSource::Archive(&all));

    let sorted = |scene: &FilmScene| {
        let mut shapes: Vec<(u16, SodModelIr)> =
            scene.shapes().map(|(id, ir)| (id, ir.clone())).collect();
        shapes.sort_by_key(|(id, _)| *id);
        shapes
    };
    let ids: Vec<u16> = sorted(&from_res).iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, [0x0102, 0x0103, 0x0105, 0x7F01]);
    assert_eq!(sorted(&from_res), sorted(&from_all));
    assert_eq!(res_report, all_report);
    assert_eq!(res_report.skipped.len(), 1);
    assert_eq!(res_report.skipped[0].name, "MODEL_0104.SOD");
    assert_eq!(from_res.frame(0.0), from_all.frame(0.0));
    assert_eq!(from_res.frame(0.0).actors.len(), 2);
}

/// A scene from `RES` files decodes only the shapes its actors draw or its scenery places: a
/// broken shape nothing places is neither loaded nor skipped, and the frame is the one drawn
/// without it.
#[test]
fn a_res_scene_decodes_only_the_shapes_its_film_or_scenery_place() {
    let minimal = fixture("synthetic_minimal.sod");
    let broken: &[u8] = &[0x0C, 0x00, 0x01];
    let with_extra = res_file(0x01, &[&minimal, &minimal, &minimal, broken]);
    let without = res_file(0x01, &[&minimal, &minimal, &minimal]);
    let film = film([0.0, 0.0, 10.0], &[(0x0101, [3.0, 0.0, 0.0])]);
    let scenery = two_leaf_scenery(0x0102, 0x0103);
    let load = |bytes: &[u8]| {
        let files = [res_regions(bytes).expect("split")];
        FilmScene::load(&SceneInputs {
            shapes: Some(ShapeSource::Res(&files)),
            world: on_scenery(&scenery),
            ..scene_inputs(&film)
        })
        .expect("load")
    };
    let (scene, report) = load(&with_extra);
    let (reference, reference_report) = load(&without);

    let mut ids: Vec<u16> = scene.shapes().map(|(id, _)| id).collect();
    ids.sort_unstable();
    assert_eq!(ids, [0x0101, 0x0102, 0x0103]);
    assert!(report.skipped.is_empty());
    assert_eq!(report, reference_report);
    assert_eq!(report.world.map(|w| w.props_placed), Some(2));
    assert_eq!(scene.frame(0.0), reference.frame(0.0));
}

/// A scenery walk that halts may have been charged for a shape it did not place, so a scene
/// from `RES` files then decodes every shape.
#[test]
fn a_res_scene_whose_scenery_walk_halts_decodes_every_shape() {
    let minimal = fixture("synthetic_minimal.sod");
    let shapes = res_file(0x01, &[&minimal, &minimal]);
    let files = [res_regions(&shapes).expect("split")];
    let film = film([0.0, 0.0, 10.0], &[]);
    let scenery = fixture("synthetic_cyclic.scn");
    let (scene, report) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Res(&files)),
        world: on_scenery(&scenery),
        ..scene_inputs(&film)
    })
    .expect("load");
    assert!(report.world.and_then(|w| w.scenery_stop).is_some());
    assert_eq!(scene.shapes().count(), 2);
}

#[test]
fn res_files_sharing_a_shape_index_are_an_error() {
    let minimal = fixture("synthetic_minimal.sod");
    let a = res_file(0x05, &[&minimal]);
    let b = res_file(0x05, &[&minimal]);
    let files = [&a, &b].map(|bytes| res_regions(bytes).expect("split"));
    let film = film([0.0, 0.0, 10.0], &[]);
    let err = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Res(&files)),
        ..scene_inputs(&film)
    })
    .expect_err("duplicate index");
    assert_eq!(
        err,
        SceneError::Res(LinkError::DuplicateIndex { index: 0x05 })
    );
}

#[test]
fn cyclic_scenery_surfaces_its_stop_in_the_report() {
    let film = film([0.0, 0.0, 10.0], &[]);
    let scenery = fixture("synthetic_cyclic.scn");
    let (_, report) = FilmScene::load(&SceneInputs {
        world: on_scenery(&scenery),
        ..scene_inputs(&film)
    })
    .expect("load");
    let stop = report.world.expect("a world").scenery_stop;
    assert_eq!(stop.map(|s| s.reason), Some(ScnStopReason::Cycle));
}

#[test]
fn an_animated_shape_draws_its_sprite_at_the_actor() {
    let film = film(
        [0.0, 0.0, 10.0],
        &[(0, [9.0, 9.0, 9.0]), (7, [3.0, 0.0, 0.0])],
    );
    let sprite = fixture("synthetic_sprite.bin");
    let all = archive(&[
        (7, &fixture("synthetic_animate.sod")),
        (0x1F01, &sprite),
        (0x1F02, &sprite),
    ]);
    let (scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&film)
    })
    .expect("load");
    assert_eq!(scene.images().count(), 2);
    assert_eq!(
        scene.image(0x1F01).map(|i| i.pixels.clone()),
        Some(vec![5, 0, 0, 7])
    );

    // No animate word: frame 0 of the table, 2 m across at the actor's origin. Shape 0 is not
    // in the archive, so the animated actor is draw 0.
    let frame = scene.frame(0.0);
    assert_eq!(
        frame.sprites,
        vec![SpriteDraw {
            image_id: 0x1F01,
            centre: [3.0, 0.0, 0.0],
            size: 2.0,
            actor: 0,
            after: None,
            blend: None,
        }]
    );
    assert_eq!(frame.actors[0].shape_id, 7);
}

/// With a world, a sprite lists the drawn placements the scenery walk draws after its slot.
#[test]
fn a_sprite_lists_the_placements_the_walk_draws_after_it() {
    // The explosion's slot stands at DOS x = 200, wholly on the greater side of the plane
    // x = 50, extent 51 (`synthetic_animate.sod`: bounding size 100, scale index 1); the eye,
    // at x = 0, is on the lesser side, walked last.
    let film = film([0.0, 0.0, 10.0], &[(7, [-200.0, 0.0, 0.0])]);
    let sprite = fixture("synthetic_sprite.bin");
    let minimal = fixture("synthetic_minimal.sod");
    let all = archive(&[
        (7, &fixture("synthetic_animate.sod")),
        (0x1F01, &sprite),
        (0x0105, &minimal),
        (0x0106, &minimal),
    ]);
    // Word 1: SP_XPLANE with sortvalue 50, its greater child an SP_2NODE (word 5) whose first
    // child is the leaf of 0x0105 (word 8), its lesser child the leaf of 0x0106 (word 10).
    let words: [i32; 12] = [0, 6, 10, 20, 50, 4, 16, 0, 10, 0x0105, 10, 0x0106];
    let scenery: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let (scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        world: on_scenery(&scenery),
        ..scene_inputs(&film)
    })
    .expect("load");
    let records = &scene.world().expect("a world").placements.records;
    let shapes: Vec<u16> = records.iter().map(|r| r.shape).collect();
    assert_eq!(shapes, [0x0105, 0x0106], "the placements in walk order");
    let frame = scene.frame(0.0);
    let after: Vec<_> = frame.sprites.iter().map(|s| s.after.clone()).collect();
    // The first child of the pair is walked with an empty list; the lesser side follows.
    assert_eq!(after, [Some(vec![1])]);
}

/// The view slot's shadow-only draw draws no sprite of its animated shape; the other actor
/// of that shape still does.
#[test]
fn a_shadowed_view_slot_draws_no_sprite() {
    let film = film_with_view_flags([0.0, 0.15, 10.0], ACTOR_FLAGS | SIF_SHADOW);
    let sprite = fixture("synthetic_sprite.bin");
    let all = archive(&[
        (7, &fixture("synthetic_animate.sod")),
        (0x1F01, &sprite),
        (0x1F02, &sprite),
    ]);
    let (scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&film)
    })
    .expect("load");

    let frame = scene.frame(0.0);
    assert!(frame.actors[0].shadow_only);
    let actors: Vec<usize> = frame.sprites.iter().map(|s| s.actor).collect();
    assert_eq!(actors, [1]);
}

#[test]
fn a_sprite_whose_frame_is_missing_is_not_drawn() {
    let film = film([0.0, 0.0, 10.0], &[(7, [3.0, 0.0, 0.0])]);
    let all = archive(&[(7, &fixture("synthetic_animate.sod"))]);
    let (scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        ..scene_inputs(&film)
    })
    .expect("load");
    assert_eq!(scene.images().count(), 0);
    let frame = scene.frame(0.0);
    assert_eq!(frame.actors.len(), 1);
    assert!(frame.sprites.is_empty());
}

/// Near a frame switch a sprite fades with its neighbouring frame, unless the scene lacks that
/// frame's image.
#[test]
fn a_sprite_fades_with_its_neighbour_only_when_the_scene_has_its_image() {
    use stunt_core::contracts::{ShapeSprite, VisibilityCondition};
    use stunt_core::scene::CelBlend;
    use stunt_core::sprite::SpriteImage;

    let timeline = FilmTimeline::from_bytes(&film([0.0, 0.0, 10.0], &[(7, [3.0, 0.0, 0.0])]))
        .expect("film evaluates");
    let mut shape = SodModelIr::new("CLOCKED");
    shape.sprites.push(ShapeSprite {
        anchor: [0.0; 3],
        size: 2.0,
        selector: 0x10,
        frames: vec![0x1F01, 0x1F02],
        visibility: VisibilityCondition::Always,
    });
    let image = || SpriteImage {
        width: 1,
        height: 1,
        pixels: vec![5],
    };
    let scene_with = |ids: &[u16]| {
        FilmScene::new(timeline.clone(), HashMap::from([(7, shape.clone())]), None)
            .with_images(ids.iter().map(|&id| (id, image())).collect())
    };
    // Tick 7: the clock word 0x7000 is seven eighths through frame 0, so frame 1 fades in by 3/8.
    let blend = |ids: &[u16]| {
        let frame = scene_with(ids).frame(7.0);
        let sprite = frame.sprites.first().expect("frame 0 draws");
        assert_eq!(sprite.image_id, 0x1F01);
        sprite.blend
    };
    assert_eq!(
        blend(&[0x1F01, 0x1F02]),
        Some(CelBlend {
            image_id: 0x1F02,
            weight: 0.375
        })
    );
    assert_eq!(blend(&[0x1F01]), None);
}

#[test]
fn bank_words_follow_the_film_clock_and_the_animate_word() {
    let rest = BankVariables::default();
    let word = |selector, tick, animate| angle_bank(tick, animate, rest, rest, rest).word(selector);
    // `0x10`: tick << 12, one sweep per 16 ticks, from the whole tick.
    assert_eq!(word(0x10, 5.7, 999), 0x5000);
    assert_eq!(word(0x10, 16.0, 999), 0);
    assert_eq!(word(0x10, 31.0, 999), 0xF000);
    // `0x16`: the slot's animate word.
    assert_eq!(word(0x16, 3.0, 1234), 1234);
    // Words outside the bank read as 0.
    assert_eq!(word(0x1C, 3.0, 1234), 0);
    assert_eq!(word(0x0E, 3.0, 1234), 0);
}

#[test]
fn bank_words_follow_film_variables_10_and_12() {
    let previous = BankVariables {
        var10: 0x3201,
        var12: 7,
    };
    let now = BankVariables {
        var10: 0x3280,
        var12: 0x4000,
    };
    let bank = angle_bank(0.0, 0, now, previous, previous);
    // `0x12`: the change of var 10 since the previous frame, shifted left 8.
    assert_eq!(bank.word(0x12), 0x7F00);
    // `0x14`: the previous frame's var 10, low byte shifted left 8 (angle-bank.md § 3).
    assert_eq!(bank.word(0x14), 0x0100);
    // `0x18` and `0x1A`: var 12 at this frame and its negation.
    assert_eq!(bank.word(0x18), 0x4000);
    assert_eq!(bank.word(0x1A), 0xC000);
    // A change of 256 or more, or a fall, saturates `0x12` at 255.
    let jump = BankVariables {
        var10: 0x3301,
        ..now
    };
    assert_eq!(
        angle_bank(0.0, 0, jump, previous, previous).word(0x12),
        0xFF00
    );
    let fall = BankVariables {
        var10: 0x3200,
        ..now
    };
    assert_eq!(
        angle_bank(0.0, 0, fall, previous, previous).word(0x12),
        0xFF00
    );
}

#[test]
fn word_0x12_changes_from_its_own_frame_and_word_0x14_keeps_the_previous_one() {
    let previous = BankVariables {
        var10: 0x3201,
        var12: 7,
    };
    let now = BankVariables {
        var10: 0x3280,
        var12: 0x4000,
    };
    let span_back = BankVariables {
        var10: 0x3270,
        var12: 0,
    };
    let bank = angle_bank(0.0, 0, now, previous, span_back);
    // `0x12`: the change since `change_from`, 0x10 here, not since `previous`.
    assert_eq!(bank.word(0x12), 0x1000);
    // `0x14` still reads `previous`.
    assert_eq!(bank.word(0x14), 0x0100);
}

/// A `SCENERY.scn` of `words`, each a little-endian `i32`.
fn scenery(words: &[i32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// A drawn-only scene loaded with `SP_1NODE` scenery keeps the actor's shape and the
/// view-facing child of the node, and drops the baked child, whose geometry stays in the
/// world mesh, and a shape nothing places.
#[test]
fn a_drawn_only_scene_keeps_the_actor_and_the_view_facing_lod_child() {
    use stunt_core::contracts::SCENERY_PROP;
    use stunt_core::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN};

    const ACTOR: u16 = 0x0001;
    const TREE: u16 = 0x0102;
    const BAKED: u16 = 0x0105;
    const UNUSED: u16 = 0x0107;
    // A shape the archive lacks, standing in for the node's subtree.
    const STAND_IN: u16 = 0x0200;

    // A view-facing tree: header flag 0x0100 marks the shape as facing the camera.
    let tree: Vec<u8> = [
        OP_ID, 100, 0, 0x0100, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN,
    ]
    .iter()
    .flat_map(|w| w.to_le_bytes())
    .collect();
    let sod = fixture("synthetic_minimal.sod");
    let all = archive(&[(ACTOR, &sod), (TREE, &tree), (BAKED, &sod), (UNUSED, &sod)]);
    // Word 1: SP_POS at the origin, next -> word 6.
    // Word 6: SP_1NODE (stand-in, ext 10, splitdist 105), its subtree -> word 11.
    // Word 11: SP_LIST of the leaves at words 15 and 17.
    let words = [
        0,
        0,
        0,
        0,
        0,
        12,
        2,
        i32::from(STAND_IN),
        10,
        105,
        22,
        20,
        30,
        34,
        0,
        10,
        i32::from(TREE),
        10,
        i32::from(BAKED),
    ];
    let scenery = scenery(&words);
    let film = film([0.0, 0.0, 10.0], &[(ACTOR, [1.0, 0.0, 0.0])]);

    let (scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        world: on_scenery(&scenery),
        ..scene_inputs(&film)
    })
    .expect("load");
    let world = scene.world().expect("a world");
    let facing: Vec<u16> = world.view_facing.iter().map(|p| p.shape).collect();
    assert_eq!(facing, [TREE], "the tree is placed behind the node's gate");
    assert_eq!(world.gate_nodes.len(), 1);
    assert_eq!(world.view_facing[0].node, 0);
    let baked = world
        .baked()
        .0
        .vertices
        .iter()
        .filter(|v| v.scenery_class == SCENERY_PROP)
        .count();
    assert_eq!(
        baked,
        model(&sod).vertices.len(),
        "the baked child's geometry"
    );

    let scene = scene.drawn_only();
    let mut kept: Vec<u16> = scene.shapes().map(|(id, _)| id).collect();
    kept.sort_unstable();
    assert_eq!(kept, [ACTOR, TREE]);
    let still_baked = scene.world().map_or(0, |w| {
        w.baked()
            .0
            .vertices
            .iter()
            .filter(|v| v.scenery_class == SCENERY_PROP)
            .count()
    });
    assert_eq!(
        still_baked, baked,
        "the world keeps the dropped shape's geometry"
    );
}

/// A film whose camera stands at each of `eyes` in turn, one tick apart, with no actors.
fn moving_camera_film(eyes: &[[f32; 3]]) -> Vec<u8> {
    let mut bytes = b"FILM".to_vec();
    let mut prev_slice_len = 0u16;
    for (tick, &eye) in eyes.iter().enumerate() {
        let mut body = Vec::new();
        if tick == 0 {
            body.extend_from_slice(&[0x9B, 1, 0x00, SIF_EXISTS | SIF_MOVES | SIF_ROTATES, 0x90]);
        }
        push_interp(&mut body, 0x40, eye, 0);
        body.push(0xFF);
        bytes.extend_from_slice(&prev_slice_len.to_le_bytes());
        bytes.push(u8::from(tick > 0));
        bytes.extend_from_slice(&body);
        prev_slice_len = u16::try_from(3 + body.len()).expect("a short slice");
    }
    bytes
}

/// A view-facing prop of `scale_index` 14, whose cut falls at 256 m at the default lens, is
/// drawn while the camera stands inside its cut and dropped on the frame it stands past it.
#[test]
fn a_view_facing_prop_is_dropped_on_a_frame_past_its_distance_cut() {
    use stunt_core::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN};

    const TREE: u16 = 0x0102;
    // Header flag 0x0100 faces the camera; the low byte is the `scale_index`.
    let tree: Vec<u8> = [
        OP_ID, 100, 0, 0x010E, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN,
    ]
    .iter()
    .flat_map(|w| w.to_le_bytes())
    .collect();
    let all = archive(&[(TREE, &tree)]);
    // One `SP_POS` at the origin, then an `SP_LEAF` of the tree.
    let scenery = scenery(&[0, 0, 0, 0, 0, 12, 10, i32::from(TREE)]);
    // The near eye keeps the millimetre tree above the sub-pixel cull.
    let film = moving_camera_film(&[[0.0, 0.0, 2.0], [0.0, 0.0, 300.0]]);

    let (scene, _) = FilmScene::load(&SceneInputs {
        shapes: Some(ShapeSource::Archive(&all)),
        world: on_scenery(&scenery),
        ..scene_inputs(&film)
    })
    .expect("load");
    let world = scene.world().expect("a world");
    assert_eq!(world.view_facing.len(), 1, "the tree is placed");
    let drawn = |tick: f32| -> Vec<u16> {
        scene
            .frame(tick)
            .view_facing
            .iter()
            .map(|a| a.shape_id)
            .collect()
    };
    assert_eq!(drawn(0.0), [TREE], "2 m away, inside the cut");
    assert!(drawn(1.0).is_empty(), "300 m away, past the cut");
}

#[test]
fn a_drawn_only_scene_keeps_its_origin_shape() {
    let film = film([0.0, 0.0, 10.0], &[]);
    let timeline = FilmTimeline::from_bytes(&film).expect("timeline");
    let scene = FilmScene::with_single_model(timeline, model(&fixture("synthetic_minimal.sod")))
        .drawn_only();

    assert_eq!(scene.shapes().count(), 1);
    assert_eq!(scene.frame(0.0).actors.len(), 1);
}

/// With `paint_actors`, the actors' shapes are decoded painted and the others are not;
/// without it, no shape is.
#[test]
fn paint_actors_paints_only_the_actors_shapes() {
    let film = film([0.0, 0.0, 10.0], &[(7, [3.0, 0.0, 0.0])]);
    let all = archive(&[
        (7, &fixture("synthetic_minimal.sod")),
        (8, &fixture("synthetic_minimal.sod")),
    ]);
    for paint_actors in [false, true] {
        let (scene, _) = FilmScene::load(&SceneInputs {
            shapes: Some(ShapeSource::Archive(&all)),
            paint_actors,
            close_seams: false,
            ..scene_inputs(&film)
        })
        .expect("load");
        let painted = |id| scene.shape(id).expect("shape").paint.is_some();
        assert_eq!(painted(7), paint_actors);
        assert!(!painted(8));
    }
}

/// With `close_seams`, a painted actor's shape gains the corners that close its gaps; without
/// it, or unpainted, the shape is as decoded before.
#[test]
fn close_seams_closes_only_painted_actors_shapes() {
    use stunt_core::sod::{OP_ID, OP_POLYZ, OP_RETURN, OP_VECTORS};

    // Two triangles either side of an edge, and a later one whose side ends part-way along it.
    let mut words = vec![OP_ID, 10, 0, 0, 0, OP_VECTORS, 6, 0];
    words.extend([0, 0, 0, 10, 10, 0, 0, 10, 0, 10, 0, 0, 6, 6, 0, 6, 2, 0]);
    for corners in [[0, 12, 24], [12, 0, 36], [0, 48, 60]] {
        words.extend([OP_POLYZ, 3]);
        words.extend(corners);
    }
    words.push(OP_RETURN);
    let head: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();

    let film = film([0.0, 0.0, 10.0], &[(7, [3.0, 0.0, 0.0])]);
    let all = archive(&[(7, &head), (8, &head)]);
    let triangles = |paint_actors, close_seams| {
        let (scene, _) = FilmScene::load(&SceneInputs {
            shapes: Some(ShapeSource::Archive(&all)),
            paint_actors,
            close_seams,
            ..scene_inputs(&film)
        })
        .expect("load");
        [7, 8].map(|id| scene.shape(id).expect("shape").indices.len() / 3)
    };
    assert_eq!(triangles(true, false), [3, 3]);
    assert_eq!(triangles(true, true), [5, 3]);
    assert_eq!(triangles(false, true), [3, 3]);
}

/// A shape with a turning blade keeps its spinner when a corner is added elsewhere in it.
#[test]
fn a_sealed_shape_keeps_its_spinner() {
    use stunt_core::scene::find_spinners;
    use stunt_core::sod::{
        AngleBank, DecodeMode, OP_ID, OP_POLYZ, OP_POPRELMAT, OP_PUSHRELMAT, OP_RETURN, OP_ROTZ,
        OP_VECTORS, ShadeLight, decode_sod_painted, decode_sod_sealed,
    };

    // A blade on bank word 0x14, then two triangles either side of an edge and a later one
    // whose side ends part-way along it.
    let mut words = vec![OP_ID, 10, 0, 0, 0, OP_PUSHRELMAT, OP_ROTZ, 0x14];
    words.extend([OP_VECTORS, 3, 0, 1, 0, 0, 6, 1, 0, 6, u16::MAX, 0]);
    words.extend([OP_POLYZ, 3, 0, 12, 24, OP_POPRELMAT]);
    words.extend([OP_VECTORS, 6, 36]);
    words.extend([20, 0, 0, 30, 10, 0, 20, 10, 0, 30, 0, 0, 26, 6, 0, 26, 2, 0]);
    for corners in [[36, 48, 60], [48, 36, 72], [36, 84, 96]] {
        words.extend([OP_POLYZ, 3]);
        words.extend(corners);
    }
    words.push(OP_RETURN);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();

    let [plain, sealed] = [decode_sod_painted, decode_sod_sealed].map(|decode| {
        let shape = |bank: AngleBank| {
            let light = ShadeLight::WORLD_0X2D;
            decode(&bytes, "ROTOR", None, DecodeMode::Strict, light, bank).ok()
        };
        let triangles = shape(AngleBank::REST).expect("decode").indices.len() / 3;
        (triangles, find_spinners(shape, AngleBank::REST))
    });
    assert_eq!((plain.0, sealed.0), (4, 6), "the edge gains a corner");
    assert_eq!(plain.1.len(), 1);
    assert_eq!(sealed.1, plain.1);
}
