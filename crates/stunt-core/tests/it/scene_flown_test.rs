//! A flown aircraft in a film scene, the ground under it, and the world built round it,
//! through the public [`stunt_core::scene`] interface on synthetic films.

use std::collections::{BTreeSet, HashMap};

use crate::common::res_file;
use crate::scene_detail_test::{
    APART, HOUSE, STAND_IN, TREE, archive, drawn, film, inputs, install, load, scenery, shapes,
    shapes_of,
};
use stunt_core::contracts::palette::{PALETTE_CONTROL_FULL, PaletteControls};
use stunt_core::contracts::{
    ActorTransform, BankVariables, CameraTransform, SodModelIr, TrajectoryRecord,
};
use stunt_core::flm::{FilmTimeline, SliceKeyframe};
use stunt_core::scene::{
    DrawSource, FLOWN_BLAST_SIZE, FilmScene, FlownActor, FlownBlast, PlacedIsland, SceneFrame,
    SceneInputs, ShapeSource, WorldFrom, WorldSource,
};
use stunt_core::sod::{DecodeMode, OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, decode_sod};
use stunt_core::sprite::SpriteImage;
use stunt_core::vfs::{ResRegions, res_regions};
use stunt_core::world::EXPLOSION_CELS;

/// The two aircraft shapes the films draw.
const PLANE: u16 = 0x7F00;
const JET: u16 = 0x7F01;

/// A 2 m triangle standing on its origin.
fn model() -> SodModelIr {
    let bytes: Vec<u8> = [
        OP_ID, 2, 0, 0, 0, OP_IPG, 8, 2, 1, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN,
    ]
    .iter()
    .flat_map(|w| w.to_le_bytes())
    .collect();
    decode_sod(&bytes, "PLANE", None, DecodeMode::Strict).expect("decode")
}

fn actor(actor_id: u32, shape_id: u16, position: [f32; 3]) -> ActorTransform {
    ActorTransform {
        actor_id,
        model_name: String::new(),
        shape_id,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: position,
        state_mask: 0,
        casts_shadow: true,
        view: false,
        joint_angles_bam: Vec::new(),
    }
}

/// A film of one slice every ten ticks, each holding `at(tick)` under `palette`.
fn film_of(
    ticks: u32,
    palette: PaletteControls,
    at: impl Fn(u32) -> Vec<ActorTransform>,
) -> FilmTimeline {
    let slices = (0..=ticks / 10)
        .map(|i| i * 10)
        .map(|tick| SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform {
                    eye: [0.0, 20.0, 60.0],
                    target: [0.0, 0.0, 0.0],
                    ..CameraTransform::default()
                },
                actors: at(tick),
                audio_cues: Vec::new(),
                palette,
                bank: BankVariables::default(),
            },
            tick,
            tick_duration: 10,
        })
        .collect();
    FilmTimeline::new(slices, Vec::new())
}

/// A plane flying level and a jet beside it, 5 m up.
fn pair(tick: u32) -> Vec<ActorTransform> {
    let x = tick as f32 * 0.5;
    vec![
        actor(0, PLANE, [x, 5.0, 0.0]),
        actor(2, JET, [x, 5.0, 20.0]),
    ]
}

fn scene(timeline: FilmTimeline) -> FilmScene {
    FilmScene::new(
        timeline,
        HashMap::from([(PLANE, model()), (JET, model())]),
        None,
    )
}

fn pairs() -> FilmScene {
    scene(film_of(40, PaletteControls::default(), pair))
}

fn camera() -> CameraTransform {
    CameraTransform {
        eye: [-30.0, 40.0, 30.0],
        target: [0.0, 20.0, 0.0],
        ..CameraTransform::default()
    }
}

/// The plane flown to `position` as it was at the takeover.
fn flown(position: [f32; 3]) -> FlownActor {
    let now = actor(0, PLANE, position);
    FlownActor {
        before: now.clone(),
        now,
        blast: None,
    }
}

fn drawn_of(frame: &SceneFrame, slot: u32) -> &stunt_core::scene::ActorDraw {
    frame
        .actors
        .iter()
        .find(|d| d.source == DrawSource::Actor(slot))
        .expect("the slot is drawn")
}

#[test]
fn an_unflown_frame_is_unchanged() {
    let scene = pairs();
    let tick = 15.0;
    let at = |t: f32| {
        scene
            .timeline()
            .sample(t)
            .expect("a record")
            .actors
            .remove(0)
    };
    let own = FlownActor {
        now: at(tick),
        before: at(tick - 1.0),
        blast: None,
    };
    assert_eq!(
        scene.frame_flown(tick, &camera(), &own),
        scene.frame_from(tick, &camera())
    );
}

#[test]
fn the_flown_pose_moves_matrix_shadow_and_position() {
    let scene = pairs();
    let film = scene.frame_from(15.0, &camera());
    let frame = scene.frame_flown(15.0, &camera(), &flown([100.0, 50.0, -7.0]));
    let (was, is) = (drawn_of(&film, 0), drawn_of(&frame, 0));
    assert_eq!(is.position, [100.0, 50.0, -7.0]);
    assert_eq!(is.world_matrix[12], 100.0);
    assert_eq!(is.world_matrix[14], -7.0);
    let shadow = is.shadow_matrix.expect("a shadow");
    assert_eq!((shadow[12], shadow[14]), (100.0, -7.0));
    assert_ne!(was.distance, is.distance);
    assert_eq!(drawn_of(&film, 2), drawn_of(&frame, 2), "the jet flies on");
}

#[test]
fn a_slot_the_film_dropped_is_still_drawn() {
    let scene = scene(film_of(40, PaletteControls::default(), |tick| {
        let mut actors = pair(tick);
        if tick >= 20 {
            actors.remove(0);
        }
        actors
    }));
    let frame = scene.frame_flown(30.0, &camera(), &flown([1.0, 30.0, 2.0]));
    let slots: Vec<DrawSource> = frame.actors.iter().map(|d| d.source).collect();
    assert_eq!(slots, [DrawSource::Actor(0), DrawSource::Actor(2)]);
    assert_eq!(drawn_of(&frame, 0).position, [1.0, 30.0, 2.0]);
}

/// From midway between two slices, a slot only the later one holds comes after the others in
/// the film's sample, whatever its `actor_id`.
#[test]
fn a_slot_the_film_brings_back_is_drawn_once() {
    let scene = scene(film_of(40, PaletteControls::default(), |tick| {
        let mut actors = pair(tick);
        if tick < 20 {
            actors.remove(0);
        }
        actors
    }));
    let returned = scene.timeline().sample(17.0).expect("a record").actors;
    let order: Vec<u32> = returned.iter().map(|a| a.actor_id).collect();
    assert_eq!(order, [2, 0], "the slot is back, out of order");
    let frame = scene.frame_flown(17.0, &camera(), &flown([1.0, 30.0, 2.0]));
    let mine: Vec<[f32; 3]> = frame
        .actors
        .iter()
        .filter(|d| d.source == DrawSource::Actor(0))
        .map(|d| d.position)
        .collect();
    assert_eq!(mine, [[1.0, 30.0, 2.0]]);
}

#[test]
fn a_slot_whose_shape_changed_keeps_the_flown_shape() {
    let scene = scene(film_of(40, PaletteControls::default(), |tick| {
        let mut actors = pair(tick);
        if tick >= 20 {
            actors[0].shape_id = JET;
        }
        actors
    }));
    let frame = scene.frame_flown(30.0, &camera(), &flown([1.0, 30.0, 2.0]));
    assert_eq!(drawn_of(&frame, 0).shape_id, PLANE);
}

#[test]
fn a_view_slot_is_drawn_whole() {
    let scene = scene(film_of(40, PaletteControls::default(), |tick| {
        let mut actors = pair(tick);
        actors[0].view = true;
        actors
    }));
    assert!(drawn_of(&scene.frame(15.0), 0).shadow_only);
    let mut taken = flown([1.0, 30.0, 2.0]);
    taken.now.view = true;
    assert!(!drawn_of(&scene.frame_flown(15.0, &camera(), &taken), 0).shadow_only);
}

#[test]
fn the_films_dust_for_the_flown_slot_is_left_out() {
    // Both slots fall 20 m at 10 m/s and hit the ground at tick 100.
    let fall = |tick: u32| {
        let y = (20.0 - 0.2 * tick as f32).max(0.0);
        vec![
            actor(0, PLANE, [0.0, y, 0.0]),
            actor(2, JET, [30.0, y, 0.0]),
        ]
    };
    let scene = scene(film_of(200, PaletteControls::default(), fall)).with_impacts();
    let slots =
        |frame: &SceneFrame| -> Vec<u32> { frame.impacts.iter().map(|i| i.impact.slot).collect() };
    let tick = 110.0;
    assert_eq!(slots(&scene.frame(tick)), [0, 2]);
    let frame = scene.frame_flown(tick, &camera(), &flown([0.0, 40.0, 0.0]));
    assert_eq!(slots(&frame), [2]);
}

#[test]
fn a_faded_film_flies_at_full_brightness() {
    let faded = PaletteControls {
        sky: 1,
        brightness: 0x1000,
        saturation: 0,
    };
    let scene = scene(film_of(40, faded, pair));
    assert_eq!(scene.frame(15.0).palette, faded);
    let frame = scene.frame_flown(15.0, &camera(), &flown([0.0, 30.0, 0.0]));
    assert_eq!(
        frame.palette,
        PaletteControls {
            sky: 1,
            brightness: PALETTE_CONTROL_FULL,
            saturation: PALETTE_CONTROL_FULL,
        }
    );
}

/// The id of the explosion's cel at `index`.
fn cel(index: usize) -> u16 {
    *EXPLOSION_CELS.get(index).expect("a cel")
}

/// The frame of a crash `age` through at (3, 1, 4), on a scene with the explosion cels at
/// `held` among [`EXPLOSION_CELS`].
fn crash(held: &[usize], age: f32, blasts: bool) -> SceneFrame {
    let images = held
        .iter()
        .map(|&i| {
            let pixel = SpriteImage {
                width: 1,
                height: 1,
                pixels: vec![1],
            };
            (cel(i), pixel)
        })
        .collect();
    let scene = pairs().with_images(images);
    let scene = if blasts { scene.with_blasts() } else { scene };
    let mut wreck = flown([3.0, 1.0, 4.0]);
    wreck.blast = Some(FlownBlast {
        at: [3.0, 1.0, 4.0],
        age,
    });
    scene.frame_flown(15.0, &camera(), &wreck)
}

#[test]
fn an_explosion_draws_its_cel_by_age() {
    let all: Vec<usize> = (0..12).collect();
    for (age, cel_index) in [(0.0, 0), (0.5, 6), (1.0, 11)] {
        let frame = crash(&all, age, false);
        let [sprite] = frame.sprites.as_slice() else {
            panic!("one sprite, got {:?}", frame.sprites);
        };
        assert_eq!(sprite.image_id, cel(cel_index), "age {age}");
        assert_eq!(sprite.centre, [3.0, 1.0, 4.0]);
        assert_eq!(sprite.size.to_bits(), FLOWN_BLAST_SIZE.to_bits());
        assert_eq!(
            frame.actors[sprite.actor].source,
            DrawSource::Actor(0),
            "the plane's draw"
        );
        assert_eq!((&sprite.after, sprite.blend), (&None, None));
        assert!(frame.blasts.is_empty(), "no blasts asked for");
    }
}

#[test]
fn an_explosion_draws_the_nearest_cel_the_scene_has() {
    // The 2nd, 6th and 7th; at age 0.3 (frame 3) the 2nd and 6th are equally near.
    for (age, cel_index) in [(0.0, 1), (0.3, 1), (0.5, 6), (1.0, 6)] {
        let frame = crash(&[1, 5, 6], age, false);
        let [sprite] = frame.sprites.as_slice() else {
            panic!("one sprite, got {:?}", frame.sprites);
        };
        assert_eq!(sprite.image_id, cel(cel_index), "age {age}");
    }
    assert!(crash(&[], 0.5, false).sprites.is_empty());
}

#[test]
fn an_explosion_is_one_blast_at_its_age() {
    for held in [&[6][..], &[]] {
        let frame = crash(held, 0.5, true);
        let [blast] = frame.blasts.as_slice() else {
            panic!("one blast, got {}", frame.blasts.len());
        };
        assert_eq!(blast.source, DrawSource::Actor(0));
        assert_eq!(blast.ordinal, u16::MAX);
        assert_eq!(blast.age, 0.5);
        assert_eq!(blast.centre, [3.0, 1.0, 4.0]);
        assert_eq!(blast.size.to_bits(), FLOWN_BLAST_SIZE.to_bits());
        assert_eq!(frame.actors[blast.actor].source, DrawSource::Actor(0));
        assert_eq!(blast.image_id, held.first().map(|&i| cel(i)));
    }
}

/// One 28-byte anchor record at world `[I1]` (`x`, `y`, `z`).
fn anchor(x: i16, y: i16, z: i16) -> [u8; 28] {
    let mut record = [0u8; 28];
    for (bytes, v) in record.as_chunks_mut::<2>().0.iter_mut().zip([-x, -y, z]) {
        *bytes = v.to_le_bytes();
    }
    record
}

/// A scene over a `MAP.BIN` of one triangle of `colour` with corners (0, 0, 0),
/// (100, 0, 0) and (100, 50, 100): a slope rising 0.5 m a metre of `z`.
fn hill(colour: u8) -> FilmScene {
    let anchors: Vec<u8> = [anchor(0, 0, 0), anchor(100, 0, 0), anchor(100, 50, 100)].concat();
    let mut patch = 0x01FFu16.to_le_bytes().to_vec();
    patch.resize(10, 0);
    patch.extend([colour, 0]);
    patch.extend(3i16.to_le_bytes());
    for v in [0u16, 1, 2] {
        patch.extend(v.to_le_bytes());
    }
    patch.resize(30, 0);
    let mut map = 0i16.to_le_bytes().to_vec();
    map.extend(patch);
    let inputs = SceneInputs {
        film: &[],
        shapes: None,
        anchors: Some(&anchors),
        world: WorldSource::Placed(PlacedIsland {
            map: Some(&map),
            ..PlacedIsland::default()
        }),
        paint_actors: false,
        close_seams: false,
        stand_ins: None,
    };
    let (scene, _) = FilmScene::load_with_timeline(film(), &inputs).expect("load");
    scene
}

#[test]
fn the_ground_height_is_the_hills() {
    let scene = hill(100);
    let height = scene.ground_height([80.0, 0.0, 40.0]);
    assert!((height - 20.0).abs() < 1e-3, "{height}");
    assert_eq!(scene.ground_height([-500.0, 30.0, 0.0]), 0.0, "off the map");
    assert!(!scene.ground_is_water([80.0, 20.0, 40.0]), "green ground");
}

#[test]
fn ground_is_water_off_the_terrain_and_where_it_is_painted_blue() {
    assert!(hill(100).ground_is_water([-500.0, 0.0, 0.0]));
    assert!(hill(140).ground_is_water([80.0, 20.0, 40.0]));
    let without_world = scene(film_of(10, PaletteControls::default(), pair));
    assert_eq!(without_world.ground_height([0.0, 9.0, 0.0]), 0.0);
    assert!(!without_world.ground_is_water([0.0, 0.0, 0.0]));
}

/// A camera just short of the node at `x`, as [`film`]'s are.
fn near_node(x: f32) -> CameraTransform {
    CameraTransform {
        eye: [x - 60.0, 20.0, 0.0],
        target: [x, 0.0, 0.0],
        cut_from_previous: true,
        ..CameraTransform::default()
    }
}

/// [`film`]'s first shot alone, at the node at `x = 0`.
fn first_shot() -> FilmTimeline {
    FilmTimeline::new(
        film().slices().iter().take(3).cloned().collect(),
        Vec::new(),
    )
}

#[test]
fn a_world_built_round_more_cameras_places_what_they_see() {
    let (all, scenery) = (archive(), scenery());
    let whole = inputs(ShapeSource::Archive(&all), &scenery, 1);
    let load_from =
        |world| FilmScene::load_with_detail_source(first_shot(), &whole, 1, world).expect("load");
    let (built, built_report, _) = load_from(WorldFrom::Build);
    let (same, same_report, _) = load_from(WorldFrom::Around(Vec::new()));
    assert_eq!(same_report, built_report);
    let (a, b) = (
        built.world().expect("a world"),
        same.world().expect("a world"),
    );
    assert_eq!(a.ir, b.ir);
    assert_eq!(a.baked(), b.baked());
    assert_eq!(a.view_facing, b.view_facing);
    assert_eq!(a.placements, b.placements);

    let (round, report, source) = load_from(WorldFrom::Around(vec![near_node(APART as f32)]));
    let placed = |r: &stunt_core::scene::SceneReport| r.world.expect("a world").props_placed;
    assert!(placed(&report) > placed(&built_report));
    assert!(round.world_build() > std::time::Duration::ZERO);
    // The extra camera is not one of the film's: its windows are as before.
    let (.., plain) = load(first_shot(), &whole, 1);
    assert_eq!(source.retained_bytes(), plain.retained_bytes());
}

#[test]
fn a_res_load_decodes_a_shape_only_an_extra_camera_reaches() {
    let [tree, house, stand_in] = shapes();
    let res = res_file(0x01, &[&tree, &house, &stand_in]);
    let files: [ResRegions<'_>; 1] = [res_regions(&res).expect("split")];
    let scenery = scenery();
    let coarse = inputs(ShapeSource::Res(&files), &scenery, 1);
    // 3 km short of the first node, past `PLAYONE`'s level of detail.
    let far = || {
        let camera = CameraTransform {
            eye: [-3_000.0, 20.0, 0.0],
            target: [0.0, 0.0, 0.0],
            ..CameraTransform::default()
        };
        FilmTimeline::new(
            vec![SliceKeyframe {
                record: TrajectoryRecord {
                    tick: 0,
                    camera,
                    actors: Vec::new(),
                    audio_cues: Vec::new(),
                    palette: PaletteControls::default(),
                    bank: BankVariables::default(),
                },
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        )
    };
    let (plain, _) = FilmScene::load_with_timeline(far(), &coarse).expect("load");
    assert!(plain.shape(TREE).is_none());
    let (round, ..) = FilmScene::load_with_detail_source(
        far(),
        &coarse,
        1,
        WorldFrom::Around(vec![near_node(0.0)]),
    )
    .expect("load");
    assert!(round.shape(TREE).is_some());
}

/// A world built round a flight goes into the film's scene with what that scene lacks.
#[test]
fn a_flight_world_brings_what_the_films_scene_lacks_to_draw_it() {
    let (all, scenery) = (archive(), scenery());
    let whole = inputs(ShapeSource::Archive(&all), &scenery, 1);
    let there = near_node(APART as f32);
    let (film_scene, ..) = load(first_shot(), &whole, 1);
    let mut film_scene = film_scene.drawn_only();
    let (flight, ..) =
        FilmScene::load_with_detail_source(first_shot(), &whole, 1, WorldFrom::Around(vec![there]))
            .expect("load");
    let flight = flight.drawn_only();
    let built = flight.into_detail_world().expect("a world");
    let facing: Vec<u16> = built.facing_shapes.iter().map(|(id, _)| *id).collect();
    assert_eq!(facing, [TREE]);
    assert!(built.placed_extents.contains_key(&HOUSE));
    assert!(built.placed_extents.contains_key(&STAND_IN));
    install(&mut film_scene, built);
    let seen: BTreeSet<u16> = film_scene
        .frame_from(0.0, &there)
        .view_facing
        .iter()
        .map(|d| d.shape_id)
        .collect();
    assert_eq!(seen, BTreeSet::from([TREE]));
    assert!(shapes_of(&drawn(&film_scene, 0.0, false)).contains(&TREE));
}

#[test]
fn a_scene_without_a_world_has_no_detail_world() {
    assert!(pairs().into_detail_world().is_none());
}
