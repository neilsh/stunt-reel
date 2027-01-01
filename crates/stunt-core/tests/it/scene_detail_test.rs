//! Detail windows' worlds through the public [`stunt_core::scene`] interface, on a synthetic
//! island of two level-of-detail nodes 20 km apart, one shot at each.

use std::collections::{BTreeSet, HashMap};
use std::iter::successors;

use crate::common::res_file;
use stunt_core::contracts::palette::PaletteControls;
use stunt_core::contracts::{
    ActorTransform, BankVariables, CameraTransform, NodeKind, SodNode, TrajectoryRecord,
};
use stunt_core::flm::{FilmTimeline, SliceKeyframe};
use stunt_core::scene::{
    DetailSource, DetailWindow, DetailWorld, FilmScene, GateView, PlacedIsland, SceneInputs,
    SceneReport, ShapeSource, WorldFrom, WorldSource, detail_windows,
};
use stunt_core::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, OP_VECTORS};
use stunt_core::vfs::{ResRegions, res_regions, write_all};
use stunt_core::world::SceneryTree;

/// Each node's fine shapes, one view-facing and one baked, and its baked stand-in.
pub(crate) const TREE: u16 = 0x0101;
pub(crate) const HOUSE: u16 = 0x0102;
pub(crate) const STAND_IN: u16 = 0x0103;
/// Metres between the two nodes, along `+X`.
pub(crate) const APART: i32 = 20_000;

/// A triangle 100 m long (`scale_index` 0), which reaches a pixel from the other node, with
/// header `flags`.
fn triangle(flags: u16) -> Vec<u8> {
    [
        OP_ID, 100, 0, flags, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN,
    ]
    .iter()
    .flat_map(|w| w.to_le_bytes())
    .collect()
}

pub(crate) fn shapes() -> [Vec<u8>; 3] {
    [triangle(0x0100), triangle(0), triangle(0)]
}

pub(crate) fn archive() -> Vec<u8> {
    let [tree, house, stand_in] = shapes();
    write_all(&[(TREE, &tree), (HOUSE, &house), (STAND_IN, &stand_in)]).expect("archive")
}

/// The `SCENERY.scn` words of a node `x` metres along `+X`, starting at word `at`: an `SP_POS`
/// over an `SP_1NODE` standing in for an `SP_LIST` of the tree and the house.
pub(crate) fn node(at: i32, x: i32) -> [i32; 18] {
    let ptr = |word: i32| (at + word) * 2;
    [
        0,
        -x,
        0,
        0,
        ptr(5),
        2,
        i32::from(STAND_IN),
        10,
        105,
        ptr(10),
        20,
        ptr(14),
        ptr(16),
        0,
        10,
        i32::from(TREE),
        10,
        i32::from(HOUSE),
    ]
}

/// An `SP_LIST` of the two nodes.
pub(crate) fn scenery() -> Vec<u8> {
    let mut words = vec![0, 20, 5 * 2, 23 * 2, 0];
    words.extend(node(5, 0));
    words.extend(node(23, APART));
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// Two shots of three slices, ten ticks apart, each camera looking `+X` from just short of its
/// node: the second node lies ahead of the first shot and the first behind the second.
/// `actors` stand in every slice.
pub(crate) fn film_with(actors: &[ActorTransform]) -> FilmTimeline {
    let slices = (0u32..6)
        .map(|index| {
            let x = if index < 3 { 0.0 } else { APART as f32 };
            let step = (index % 3) as f32;
            SliceKeyframe {
                record: TrajectoryRecord {
                    tick: index * 10,
                    camera: CameraTransform {
                        eye: [x - 60.0 + 10.0 * step, 20.0, 5.0 * step],
                        target: [x, 0.0, 0.0],
                        cut_from_previous: index == 3,
                        ..CameraTransform::default()
                    },
                    actors: actors.to_vec(),
                    audio_cues: Vec::new(),
                    palette: PaletteControls::default(),
                    bank: BankVariables::default(),
                },
                tick: index * 10,
                tick_duration: 10,
            }
        })
        .collect();
    FilmTimeline::new(slices, Vec::new())
}

pub(crate) fn film() -> FilmTimeline {
    film_with(&[])
}

pub(crate) fn inputs<'a>(
    shapes: ShapeSource<'a>,
    scenery: &'a [u8],
    detail: u8,
) -> SceneInputs<'a> {
    SceneInputs {
        film: &[],
        shapes: Some(shapes),
        anchors: None,
        world: WorldSource::Placed(PlacedIsland {
            scenery: Some(scenery.into()),
            scenery_detail: detail,
            ..PlacedIsland::default()
        }),
        paint_actors: false,
        close_seams: false,
        stand_ins: None,
    }
}

pub(crate) fn load(
    timeline: FilmTimeline,
    inputs: &SceneInputs<'_>,
    source_detail: u8,
) -> (FilmScene, SceneReport, DetailSource) {
    FilmScene::load_with_detail_source(timeline, inputs, source_detail, WorldFrom::Build)
        .expect("load")
}

fn build(source: &DetailSource, scenery: &[u8], window: &DetailWindow, detail: u8) -> DetailWorld {
    source
        .build(SceneryTree::Scn(scenery), None, window, detail)
        .expect("a window world")
}

/// Installs `built` and returns the world it replaced.
pub(crate) fn install(scene: &mut FilmScene, built: DetailWorld) -> stunt_core::world::World {
    scene.adopt_detail_shapes(built.facing_shapes, built.placed_extents);
    scene.swap_world(built.world).expect("a resident world")
}

/// The ticks sampled across `window`, both ends included.
fn ticks(scene: &FilmScene, window: &DetailWindow) -> Vec<f32> {
    let end = window.ticks.end.min(scene.timeline().total_ticks() + 5);
    (window.ticks.start * 4..end * 4)
        .map(|k| k as f32 / 4.0)
        .chain([end as f32 - 0.001])
        .collect()
}

/// A prop's shape and a point it is drawn at, as bits.
pub(crate) type Drawn = BTreeSet<(u16, [u32; 3])>;

/// What the world draws of its props at `tick` through its open gates: each view-facing prop's
/// position and each baked prop's vertices; with `ahead_only`, those ahead of the camera.
pub(crate) fn drawn(scene: &FilmScene, tick: f32, ahead_only: bool) -> Drawn {
    let camera = scene.timeline().sample(tick).expect("a record").camera;
    let view = GateView::new(&camera);
    let seen = |p: [f32; 3]| {
        let ahead: f32 = (p.iter().zip(&camera.eye).zip(&camera.target))
            .map(|((p, eye), target)| (p - eye) * (target - eye))
            .sum();
        !ahead_only || ahead > 0.0
    };
    let key = |shape, p: [f32; 3]| (shape, p.map(f32::to_bits));
    let mut out: Drawn = scene
        .frame(tick)
        .view_facing
        .iter()
        .filter(|d| seen(d.position))
        .map(|d| key(d.shape_id, d.position))
        .collect();
    let (ir, runs) = scene.world().expect("a world").baked();
    let open = |node: &SodNode| {
        successors(Some(node), |node| ir.nodes.get(node.parent?.0 as usize))
            .all(|node| view.holds(&node.visibility))
    };
    for node in &ir.nodes {
        let NodeKind::Mesh {
            vertex_offset,
            vertex_count,
            ..
        } = node.kind
        else {
            continue;
        };
        if !open(node) {
            continue;
        }
        for vertex in vertex_offset..vertex_offset + vertex_count {
            let position = ir.vertices.get(vertex as usize).expect("a vertex").position;
            if let Some(run) = runs.iter().find(|r| (r.first..r.end).contains(&vertex))
                && seen(position)
            {
                out.insert(key(run.shape, position));
            }
        }
    }
    out
}

pub(crate) fn shapes_of(drawn: &Drawn) -> BTreeSet<u16> {
    drawn.iter().map(|(shape, _)| *shape).collect()
}

/// At every sampled tick of a window, its world draws ahead of the camera what the film-wide
/// world at the same detail draws.
#[test]
fn a_window_world_draws_ahead_of_the_camera_what_the_film_wide_world_draws() {
    let (all, scenery) = (archive(), scenery());
    let windows = detail_windows(&film(), 1);
    assert_eq!(windows.len(), 2);
    for detail in [1, 32] {
        let whole = inputs(ShapeSource::Archive(&all), &scenery, detail);
        let (reference, report, source) = load(film(), &whole, detail);
        let (mut scene, ..) = load(film(), &whole, detail);
        let mut seen = BTreeSet::new();
        for window in &windows {
            let built = build(&source, &scenery, window, detail);
            assert!(
                built.world.props_placed < report.world.expect("a world").props_placed,
                "the other node's subtree is left out"
            );
            let resident = install(&mut scene, built);
            for tick in ticks(&scene, window) {
                let expected = drawn(&reference, tick, true);
                assert_eq!(drawn(&scene, tick, true), expected, "{detail} {tick}");
                seen.extend(shapes_of(&expected));
            }
            scene.swap_world(resident);
        }
        assert_eq!(
            seen,
            BTreeSet::from([TREE, HOUSE, STAND_IN]),
            "detail {detail}"
        );
    }
}

/// A node past the modern fog's end from one window's cameras, which another window's come
/// near, keeps its finer models in both worlds: the fog's reach is the film's, not the window's.
#[test]
fn a_window_world_keeps_the_finer_models_the_film_wide_world_draws_past_the_fog() {
    // One node whose 32-fold split distance opens its gate from 9 km, in an `SP_LIST`.
    let mut words = vec![0, 20, 4 * 2, 0];
    words.extend(node(4, 0));
    words[4 + 8] = 200;
    let scenery: Vec<u8> = words.iter().flat_map(|w: &i32| w.to_le_bytes()).collect();
    let all = archive();
    let shot = |x: f32, tick: u32, cut| SliceKeyframe {
        record: TrajectoryRecord {
            tick,
            camera: CameraTransform {
                eye: [x, 20.0, 0.0],
                target: [0.0, 0.0, 0.0],
                cut_from_previous: cut,
                ..CameraTransform::default()
            },
            actors: Vec::new(),
            audio_cues: Vec::new(),
            palette: PaletteControls::default(),
            bank: BankVariables::default(),
        },
        tick,
        tick_duration: 10,
    };
    let film = || {
        FilmTimeline::new(
            vec![shot(-9_000.0, 0, false), shot(-60.0, 10, true)],
            Vec::new(),
        )
    };
    let whole = inputs(ShapeSource::Archive(&all), &scenery, 32);
    let (reference, ..) = load(film(), &whole, 32);
    let (mut scene, _, source) = load(film(), &whole, 32);
    let far = detail_windows(&film(), 1).remove(0);
    install(&mut scene, build(&source, &scenery, &far, 32));
    let expected = drawn(&reference, 0.0, true);
    assert_eq!(shapes_of(&expected), BTreeSet::from([TREE, HOUSE]));
    assert_eq!(drawn(&scene, 0.0, true), expected);
}

/// A node past the fog's end from every camera, which another window's zoomed lens reaches by
/// its own split distance, keeps its finer models in an unzoomed window's world too.
#[test]
fn a_window_world_keeps_the_finer_models_another_windows_zoom_reaches() {
    let mut words = vec![0, 20, 4 * 2, 0];
    words.extend(node(4, 0));
    words[4 + 8] = 1_000;
    let scenery: Vec<u8> = words.iter().flat_map(|w: &i32| w.to_le_bytes()).collect();
    let all = archive();
    let shot = |x: f32, lens: u16, tick: u32, cut| SliceKeyframe {
        record: TrajectoryRecord {
            tick,
            camera: CameraTransform {
                eye: [x, 20.0, 0.0],
                target: [0.0, 0.0, 0.0],
                cut_from_previous: cut,
                lens,
                ..CameraTransform::default()
            },
            actors: Vec::new(),
            audio_cues: Vec::new(),
            palette: PaletteControls::default(),
            bank: BankVariables::default(),
        },
        tick,
        tick_duration: 10,
    };
    let default_lens = CameraTransform::default().lens;
    let film = || {
        FilmTimeline::new(
            vec![
                shot(-9_000.0, default_lens, 0, false),
                shot(-9_000.0, u16::MAX, 10, true),
            ],
            Vec::new(),
        )
    };
    let whole = inputs(ShapeSource::Archive(&all), &scenery, 32);
    let (reference, ..) = load(film(), &whole, 32);
    let (mut scene, _, source) = load(film(), &whole, 32);
    let unzoomed = detail_windows(&film(), 1).remove(0);
    install(&mut scene, build(&source, &scenery, &unzoomed, 32));
    let expected = drawn(&reference, 0.0, true);
    assert_eq!(shapes_of(&expected), BTreeSet::from([TREE, HOUSE]));
    assert_eq!(drawn(&scene, 0.0, true), expected);
}

/// A prop under a pixel from one window's cameras, which another window's see, is in both
/// worlds: the sub-pixel cull is the film's, so a far forest does not vanish with its window.
#[test]
fn a_window_world_keeps_the_props_another_windows_cameras_see() {
    let mut words = vec![0, 20, 4 * 2, 0];
    words.extend(node(4, 0));
    let scenery: Vec<u8> = words.iter().flat_map(|w: &i32| w.to_le_bytes()).collect();
    let all = archive();
    let shot = |x: f32, tick: u32, cut| SliceKeyframe {
        record: TrajectoryRecord {
            tick,
            camera: CameraTransform {
                eye: [x, 20.0, 0.0],
                target: [0.0, 0.0, 0.0],
                cut_from_previous: cut,
                ..CameraTransform::default()
            },
            actors: Vec::new(),
            audio_cues: Vec::new(),
            palette: PaletteControls::default(),
            bank: BankVariables::default(),
        },
        tick,
        tick_duration: 10,
    };
    let film = || {
        FilmTimeline::new(
            vec![shot(-900_000.0, 0, false), shot(-60.0, 10, true)],
            Vec::new(),
        )
    };
    let whole = inputs(ShapeSource::Archive(&all), &scenery, 32);
    let (reference, ..) = load(film(), &whole, 32);
    let (mut scene, _, source) = load(film(), &whole, 32);
    let far = detail_windows(&film(), 1).remove(0);
    install(&mut scene, build(&source, &scenery, &far, 32));
    let expected = drawn(&reference, 0.0, true);
    assert_eq!(shapes_of(&expected), BTreeSet::from([STAND_IN]));
    assert_eq!(drawn(&scene, 0.0, true), expected);
}

/// Behind the camera a window world may draw a far node's stand-in where the film-wide world
/// draws its fine shapes: the gate tests depth along the view, placement distance to the path.
#[test]
fn a_window_world_may_stand_in_for_a_far_node_behind_the_camera() {
    let (all, scenery) = (archive(), scenery());
    let whole = inputs(ShapeSource::Archive(&all), &scenery, 1);
    let (reference, ..) = load(film(), &whole, 1);
    let (mut scene, _, source) = load(film(), &whole, 1);
    let window = detail_windows(&film(), 1).remove(1);
    install(&mut scene, build(&source, &scenery, &window, 1));
    // The second shot starts at tick 30 with the first node behind it.
    let (whole, window) = (drawn(&reference, 30.0, false), drawn(&scene, 30.0, false));
    let only = |a: &Drawn, b: &Drawn| shapes_of(&a.difference(b).copied().collect());
    assert_eq!(only(&whole, &window), BTreeSet::from([TREE, HOUSE]));
    assert_eq!(only(&window, &whole), BTreeSet::from([STAND_IN]));
}

#[test]
fn swapping_a_window_world_there_and_back_restores_the_frames() {
    let (all, scenery) = (archive(), scenery());
    let whole = inputs(ShapeSource::Archive(&all), &scenery, 1);
    let (mut scene, _, source) = load(film(), &whole, 32);
    let window = detail_windows(&film(), 1).remove(1);
    let sampled = ticks(&scene, &window);
    let frames = |scene: &FilmScene| sampled.iter().map(|&t| scene.frame(t)).collect::<Vec<_>>();
    let before = frames(&scene);
    let resident = install(&mut scene, build(&source, &scenery, &window, 32));
    assert!(
        frames(&scene) != before,
        "the window world draws its own props"
    );
    assert!(scene.swap_world(resident).is_some());
    assert_eq!(frames(&scene), before);
}

#[test]
fn swapping_a_world_into_a_scene_without_one_gives_none_back() {
    let (all, scenery) = (archive(), scenery());
    let whole = inputs(ShapeSource::Archive(&all), &scenery, 1);
    let (scene, ..) = load(film(), &whole, 1);
    let world = scene.world().expect("a world").clone();
    let mut empty = FilmScene::new(film(), HashMap::new(), None);
    assert!(empty.swap_world(world).is_none());
    assert!(empty.world().is_some());
}

/// A load that takes a resident world matches one that builds it, and takes it as it is.
#[test]
fn a_load_reusing_a_resident_world_equals_a_fresh_load() {
    let (all, scenery) = (archive(), scenery());
    let whole = inputs(ShapeSource::Archive(&all), &scenery, 1);
    let (fresh, fresh_report, source) = load(film(), &whole, 32);
    let resident = fresh.world().expect("a world").clone();
    let (reused, report, _) = FilmScene::load_with_detail_source(
        film(),
        &whole,
        32,
        WorldFrom::Resident(Box::new(resident)),
    )
    .expect("load");
    assert_eq!(report, fresh_report);
    assert_eq!(reused.world_build(), std::time::Duration::ZERO);
    for window in &detail_windows(&film(), 1) {
        for tick in ticks(&fresh, window) {
            assert_eq!(reused.frame(tick), fresh.frame(tick), "tick {tick}");
        }
    }
    assert_eq!(reused.world().map(|w| &w.ir), fresh.world().map(|w| &w.ir));

    // Given another world, the load keeps it rather than building.
    let other = build(&source, &scenery, &detail_windows(&film(), 1)[0], 1).world;
    let props = other.props_placed;
    let (_, report, _) = FilmScene::load_with_detail_source(
        film(),
        &whole,
        32,
        WorldFrom::Resident(Box::new(other)),
    )
    .expect("load");
    assert_eq!(report.world.map(|w| w.props_placed), Some(props));
    assert_ne!(Some(props), fresh_report.world.map(|w| w.props_placed));
}

/// From `RES` files the source holds the shapes the source detail places, the scene's own world
/// still built at the inputs' detail, and a window world brings the shapes it faces the view
/// with to a scene already cut to what it draws.
#[test]
fn a_res_load_decodes_the_shapes_the_source_detail_places() {
    let [tree, house, stand_in] = shapes();
    let res = res_file(0x01, &[&tree, &house, &stand_in]);
    let files: [ResRegions<'_>; 1] = [res_regions(&res).expect("split")];
    let scenery = scenery();
    // 3 km short of the first node: past `PLAYONE`'s level of detail, within 32 times it.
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
    let coarse = inputs(ShapeSource::Res(&files), &scenery, 1);
    let (plain, plain_report) = FilmScene::load_with_timeline(far(), &coarse).expect("load");
    assert!(plain.shape(TREE).is_none(), "detail 1 places no tree");

    let (scene, report, source) = load(far(), &coarse, 32);
    assert!(scene.shape(TREE).is_some());
    assert_eq!(report.world, plain_report.world);
    assert_eq!(scene.frame(0.0), plain.frame(0.0));

    let mut scene = scene.drawn_only();
    assert!(scene.shape(TREE).is_none(), "the base world faces no tree");
    let window = detail_windows(&far(), 1).remove(0);
    let built = build(&source, &scenery, &window, 32);
    let facing: Vec<u16> = built.facing_shapes.iter().map(|(id, _)| *id).collect();
    assert_eq!(facing, [TREE]);
    assert!(built.placed_extents.contains_key(&HOUSE));
    install(&mut scene, built);
    assert!(scene.shape_extent(HOUSE).is_some());
    assert_eq!(
        shapes_of(&drawn(&scene, 0.0, false)),
        BTreeSet::from([TREE, HOUSE, STAND_IN])
    );
    assert!(source.retained_bytes() > 0);
}

/// A house of two triangles either side of an edge and a later one whose side ends part-way
/// along it, so [`SceneInputs::close_seams`] adds a corner to it.
fn seamed_house() -> Vec<u8> {
    let mut words = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 6, 0];
    words.extend([
        0, 0, 0, 100, 100, 0, 0, 100, 0, 100, 0, 0, 60, 60, 0, 60, 20, 0,
    ]);
    for corners in [[0, 12, 24], [12, 0, 36], [0, 48, 60]] {
        words.extend([OP_POLYZ, 3]);
        words.extend(corners);
    }
    words.push(OP_RETURN);
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// Painting the actors and closing their seams leave the world as it is, an actor's shape
/// placed as a prop included, so a look switch may reuse it.
#[test]
fn painting_the_actors_leaves_the_world_unchanged() {
    let [tree, _, stand_in] = shapes();
    let house = seamed_house();
    let all = write_all(&[(TREE, &tree), (HOUSE, &house), (STAND_IN, &stand_in)]).expect("archive");
    let scenery = scenery();
    let actor = ActorTransform {
        actor_id: 1,
        model_name: String::new(),
        shape_id: HOUSE,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 0.0, 30.0],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let world = |paint_actors, close_seams| {
        let inputs = SceneInputs {
            paint_actors,
            close_seams,
            ..inputs(ShapeSource::Archive(&all), &scenery, 1)
        };
        let (scene, ..) = load(film_with(std::slice::from_ref(&actor)), &inputs, 32);
        let house = scene.shape(HOUSE).expect("the house");
        assert_eq!(house.paint.is_some(), paint_actors);
        let triangles = house.indices.len() / 3;
        assert_eq!(triangles, if close_seams { 5 } else { 3 });
        scene.world().expect("a world").clone()
    };
    let plain = world(false, false);
    for other in [world(true, false), world(true, true)] {
        assert_eq!(other.ir, plain.ir);
        assert_eq!(other.baked(), plain.baked());
        assert_eq!(other.view_facing, plain.view_facing);
        assert_eq!(other.placements, plain.placements);
    }
}

/// A load that makes no world keeps a source that builds the windows a load with one does.
#[test]
fn a_load_without_a_world_builds_the_same_windows() {
    let (all, scenery) = (archive(), scenery());
    for detail in [1, 32] {
        let whole = inputs(ShapeSource::Archive(&all), &scenery, 1);
        let (.., built_world) = load(film(), &whole, detail);
        let (scene, report, source) =
            FilmScene::load_with_detail_source(film(), &whole, detail, WorldFrom::Nothing)
                .expect("load");
        assert!(scene.world().is_none());
        assert_eq!(report.world, None);
        assert_eq!(scene.world_build(), std::time::Duration::ZERO);
        for window in &detail_windows(&film(), 1) {
            let [a, b] = [&built_world, &source].map(|s| build(s, &scenery, window, detail));
            assert_eq!(a.world.ir, b.world.ir, "detail {detail}");
            assert_eq!(a.world.baked(), b.world.baked());
            assert_eq!(a.world.view_facing, b.world.view_facing);
            assert_eq!(a.world.placements, b.world.placements);
            assert_eq!(a.facing_shapes, b.facing_shapes);
            assert_eq!(a.placed_extents, b.placed_extents);
        }
    }
}

/// An external world is not built from the scenery, so it has no window worlds.
#[test]
fn an_external_world_has_no_window_worlds() {
    use stunt_core::world::{Coast, IslandFeatures, build_open_model_world};
    let scenery = scenery();
    let all = archive();
    let inputs = SceneInputs {
        world: WorldSource::External,
        ..inputs(ShapeSource::Archive(&all), &scenery, 1)
    };
    let features = IslandFeatures {
        coast: Coast {
            centre: [0.0, 0.0],
            radius: 100.0,
        },
        grids: Vec::new(),
        runways: Vec::new(),
        lots: Vec::new(),
        water: Vec::new(),
        rails: Vec::new(),
        roads: Vec::new(),
        boxes: Vec::new(),
        districts: Vec::new(),
        road_kit: None,
    };
    let built = build_open_model_world(&features, &[]);
    let (scene, _, source) = FilmScene::load_with_detail_source(
        film(),
        &inputs,
        32,
        WorldFrom::Resident(Box::new(built)),
    )
    .expect("load");
    assert!(scene.world().is_some(), "resident external world is kept");
    let window = detail_windows(&film(), 1).remove(0);
    assert!(
        source
            .build(SceneryTree::Scn(&scenery), None, &window, 32)
            .is_none()
    );
}

#[test]
fn a_window_built_at_a_lower_detail_places_fewer_props() {
    let mut words = vec![0, 20, 4 * 2, 0];
    words.extend(node(4, 0));
    let scenery: Vec<u8> = words.iter().flat_map(|w: &i32| w.to_le_bytes()).collect();
    let all = archive();
    // One still camera 3 km out: inside the node's split distance only at 8 times detail or more.
    let shot = |tick: u32| SliceKeyframe {
        record: TrajectoryRecord {
            tick,
            camera: CameraTransform {
                eye: [-3000.0, 20.0, 0.0],
                target: [0.0, 0.0, 0.0],
                ..CameraTransform::default()
            },
            actors: Vec::new(),
            audio_cues: Vec::new(),
            palette: PaletteControls::default(),
            bank: BankVariables::default(),
        },
        tick,
        tick_duration: 10,
    };
    let film = FilmTimeline::new(vec![shot(0), shot(10)], Vec::new());
    let window = detail_windows(&film, 1).remove(0);
    let (_, _, source) = load(film, &inputs(ShapeSource::Archive(&all), &scenery, 1), 32);
    let placed = [2, 4, 8, 16, 32]
        .map(|detail| build(&source, &scenery, &window, detail).world.props_placed);
    assert_eq!(placed, [1, 1, 3, 3, 3]);
}
