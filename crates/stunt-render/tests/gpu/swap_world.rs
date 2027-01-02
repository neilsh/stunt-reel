//! Pins `Renderer::swap_world`: the main view and an open inset draw the installed world as a
//! renderer opened on it does, both ways, a shape the next world brings is uploaded, a pick
//! names the installed world's placement, lamp light comes from its lamps alone, and an
//! override of the old world's placement goes with it.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common::{self, RecordingSink, TestRenderer};
use crate::draw_order::film_looking_at;
use crate::inset::assert_same_page;
use crate::modern::{OCEAN, UNSHADED, facet, flat_world, green_index};
use crate::modern_lamp_lights::push_dots;
use crate::modern_lamps::PLAIN;
use crate::scene_renderer::world_of;

use stunt_core::contracts::{
    CameraTransform, NodeKind, PaletteControls, SCENERY_OCEAN, SCENERY_TERRAIN, SodModelIr,
    VisibilityCondition,
};
use stunt_core::scene::{FilmScene, OverrideTarget, SceneFrame, ShapeOverride};
use stunt_core::world::{
    ArenaSpan, FacingProp, GateNode, MeshSpans, PlacementRecord, PlacementRecords, ScnNode, World,
};
use stunt_render::pick::PickedObject;
use stunt_render::{
    Look, ModernEffects, Offscreen, PlannedWorld, RenderOptions, RenderedPage, SunPreset,
};

/// The shape the first world places, the one the second places, and the second's view-facing
/// prop's shape, which no scene holds until adopted.
const PLACED_A: u16 = 0x0101;
const PLACED_B: u16 = 0x0102;
const FACING: u16 = 0x0103;
/// The palette index each world's placed square is drawn in, and the view-facing prop's.
const INDEX_A: u8 = 40;
const INDEX_B: u8 = 90;
const INDEX_FACING: u8 = 196;

/// A world holding one upright square of half-width 1.5 m centred at `(x, 1.5, 0)`, drawn in
/// palette `index` and recorded as a placement of `shape`.
fn placed_world(shape: u16, x: f32, index: u8) -> World {
    let mut square = facet(1.5, index, UNSHADED);
    for vertex in &mut square.vertices {
        vertex.position[0] += x;
        vertex.position[1] += 1.5;
    }
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    ir.vertices = square.vertices;
    ir.indices = square.indices;
    let root = ir.allocate_node(
        "WORLD_BASE",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 4,
            index_offset: 0,
            index_count: 6,
            is_decal: false,
        },
    );
    ir.root_nodes = vec![root];
    let mut world = world_of(ir);
    world.placements = PlacementRecords {
        records: vec![PlacementRecord {
            shape,
            position: [x, 1.5, 0.0],
            raw: [0; 3],
            node: ScnNode(1),
            stand_in: false,
            path: None,
            collision: None,
            drawn: true,
            mesh: Some(MeshSpans {
                base: ArenaSpan { start: 0, end: 6 },
                decal: ArenaSpan::default(),
                nodes: ArenaSpan::default(),
            }),
        }],
        ..PlacementRecords::default()
    };
    world
}

/// The square a view-facing prop draws, wound to face the camera after its half turn.
fn facing_shape() -> SodModelIr {
    let mut shape = facet(0.8, INDEX_FACING, UNSHADED);
    shape.indices.reverse();
    shape
}

/// The second world, which also stands a view-facing prop up and to the left.
fn second_world() -> World {
    let mut world = placed_world(PLACED_B, 2.5, INDEX_B);
    world.view_facing = vec![FacingProp {
        shape: FACING,
        position: [-2.5, 4.0, 0.0],
        node: GateNode::ROOT,
        reach: None,
    }];
    world
}

fn film() -> stunt_core::flm::FilmTimeline {
    film_looking_at(
        [0.0, 4.0, 12.0],
        [0.0, 1.5, 0.0],
        Vec::new(),
        PaletteControls::default().sky,
    )
}

/// A scene holding only the first world's shape.
fn first_scene() -> FilmScene {
    let shapes = HashMap::from([(PLACED_A, facet(1.5, INDEX_A, UNSHADED))]);
    FilmScene::new(film(), shapes, Some(placed_world(PLACED_A, -2.5, INDEX_A)))
}

/// What the second world needs of its scene.
fn second_shapes() -> Vec<(u16, SodModelIr)> {
    vec![
        (PLACED_B, facet(1.5, INDEX_B, UNSHADED)),
        (FACING, facing_shape()),
    ]
}

/// A scene loaded on the second world.
fn second_scene() -> FilmScene {
    FilmScene::new(
        film(),
        second_shapes().into_iter().collect(),
        Some(second_world()),
    )
}

/// The main view's page at tick 0 and the inset's, seen from the side.
fn pages(
    test: &mut TestRenderer,
    scene: &FilmScene,
    inset: stunt_render::InsetId,
    inset_sink: &RecordingSink,
) -> (RenderedPage, RenderedPage) {
    let side = CameraTransform {
        eye: [-9.0, 6.0, 8.0],
        target: [0.0, 1.5, 0.0],
        fov_degrees: 45.0,
        ..CameraTransform::default()
    };
    let main = test.draw(&scene.frame(0.0));
    let inset_frame: SceneFrame = scene.frame_from(0.0, &side);
    test.renderer.draw_inset(inset, &inset_frame);
    test.renderer.finish().expect("the inset page reads back");
    (main, inset_sink.take())
}

/// A renderer opened on `scene` with one inset and picking on.
fn open(
    scene: &FilmScene,
    options: RenderOptions,
) -> Option<(TestRenderer, stunt_render::InsetId, RecordingSink)> {
    let mut test = common::gpu_or_skip_offscreen(scene, Offscreen::new(320, 240), options)?;
    test.renderer.set_picking(scene, true);
    let sink = RecordingSink::default();
    let inset = test
        .renderer
        .open_inset_offscreen(Offscreen::new(160, 120), Box::new(sink.clone()));
    Some((test, inset, sink))
}

/// `look` with nothing else asked for.
fn in_look(look: Look) -> RenderOptions {
    RenderOptions {
        look,
        ..RenderOptions::default()
    }
}

/// The pixels of `page` drawn in `index`.
fn pixels(page: &RenderedPage, index: u8) -> Vec<usize> {
    (0..page.indices().len())
        .filter(|&n| page.indices().get(n) == Some(&index))
        .collect()
}

/// The centre of `pixels` on a page `width` wide.
fn centre(pixels: &[usize], width: usize) -> (f32, f32) {
    let count = pixels.len() as f32;
    let x: usize = pixels.iter().map(|n| n % width).sum();
    let y: usize = pixels.iter().map(|n| n / width).sum();
    (x as f32 / count + 0.5, y as f32 / count + 0.5)
}

fn check_look(look: Look) -> Option<()> {
    let fresh = |scene: &FilmScene| {
        let (mut test, inset, sink) = open(scene, in_look(look))?;
        Some(pages(&mut test, scene, inset, &sink))
    };
    let (main_a, inset_a) = fresh(&first_scene())?;
    let (main_b, inset_b) = fresh(&second_scene())?;
    assert!(
        main_a.indices() != main_b.indices(),
        "{look:?}: the worlds differ"
    );
    assert!(
        inset_a.indices() != inset_b.indices(),
        "{look:?}: in the inset too"
    );
    assert!(
        pixels(&main_b, INDEX_FACING).len() > 100,
        "{look:?}: the view-facing prop draws"
    );

    let mut scene = first_scene();
    let (mut test, inset, sink) = open(&scene, in_look(look))?;
    let (main, small) = pages(&mut test, &scene, inset, &sink);
    assert_same_page(&main, &main_a);
    assert_same_page(&small, &inset_a);

    let mut next = second_world();
    let planned = PlannedWorld::take_from(&mut next, look);
    assert!(planned.source_bytes() > 0);
    // As the web player's worker hands it over.
    let bytes = planned.into_window(&next).expect("encodes");
    let (next, planned) = PlannedWorld::from_window(bytes).expect("decodes");
    scene.adopt_detail_shapes(second_shapes(), HashMap::new());
    let first = scene.swap_world(next).expect("the first world");
    let previous = test
        .renderer
        .swap_world(&scene, planned)
        .expect("the first plan");
    assert_eq!(
        test.renderer.pick(160.0, 120.0, 320.0, 240.0),
        None,
        "{look:?}: a swap forgets the last frame's objects"
    );
    let (main, small) = pages(&mut test, &scene, inset, &sink);
    assert_same_page(&main, &main_b);
    assert_same_page(&small, &inset_b);
    let drawn = pixels(&main, INDEX_B);
    assert!(drawn.len() > 100, "{look:?}: {} pixels", drawn.len());
    let (x, y) = centre(&drawn, main.width() as usize);
    let picked = test
        .renderer
        .pick(x, y, 320.0, 240.0)
        .expect("the second world's placement is picked");
    assert_eq!(picked.shape, PLACED_B, "{look:?}");
    assert_eq!(picked.object, PickedObject::Placement(0), "{look:?}");

    scene.swap_world(first).expect("the second world");
    test.renderer
        .swap_world(&scene, previous)
        .expect("the second plan");
    let (main, small) = pages(&mut test, &scene, inset, &sink);
    assert_same_page(&main, &main_a);
    assert_same_page(&small, &inset_a);
    Some(())
}

#[test]
fn a_swapped_in_world_draws_as_on_a_renderer_opened_on_it() {
    common::gpu_test(|| {
        for look in [Look::Mode13h, Look::Modern] {
            if check_look(look).is_none() {
                return;
            }
        }
    });
}

/// A placement's override names a record of the world it was set on: after a swap the next
/// world's record of that index draws as loaded, in the main view and the inset.
#[test]
fn a_swap_drops_an_override_of_the_old_world_s_placement() {
    common::gpu_test(|| {
        for look in [Look::Mode13h, Look::Modern] {
            let fresh = second_scene();
            let Some((mut test, inset, sink)) = open(&fresh, in_look(look)) else {
                return;
            };
            let (main_b, inset_b) = pages(&mut test, &fresh, inset, &sink);

            let mut scene = first_scene();
            let Some((mut test, inset, sink)) = open(&scene, in_look(look)) else {
                return;
            };
            let (main_a, _) = pages(&mut test, &scene, inset, &sink);
            scene.set_override(Some(ShapeOverride {
                target: OverrideTarget::Placement(0),
                shape: PLACED_A,
                ir: facet(0.8, INDEX_FACING, UNSHADED),
                stream: None,
            }));
            test.renderer.set_override(&scene);
            let (main, _) = pages(&mut test, &scene, inset, &sink);
            assert!(
                main.indices() != main_a.indices(),
                "{look:?}: the override draws"
            );

            let mut next = second_world();
            let planned = PlannedWorld::take_from(&mut next, look);
            scene.adopt_detail_shapes(second_shapes(), HashMap::new());
            scene.swap_world(next).expect("the first world");
            test.renderer.swap_world(&scene, planned).expect("its plan");
            assert_eq!(scene.active_override(), None, "{look:?}");
            let (main, small) = pages(&mut test, &scene, inset, &sink);
            assert_same_page(&main, &main_b);
            assert_same_page(&small, &inset_b);
        }
    });
}

#[test]
fn a_renderer_with_no_world_takes_the_first_one_swapped_in() {
    common::gpu_test(|| {
        let options = in_look(Look::Mode13h);
        let Some((mut test, inset, sink)) = open(&second_scene(), options) else {
            return;
        };
        let (main_b, inset_b) = pages(&mut test, &second_scene(), inset, &sink);

        let mut scene = FilmScene::new(film(), HashMap::new(), None);
        let Some((mut test, inset, sink)) = open(&scene, options) else {
            return;
        };
        let mut next = second_world();
        let planned = PlannedWorld::take_from(&mut next, stunt_render::Look::Mode13h);
        scene.adopt_detail_shapes(second_shapes(), HashMap::new());
        assert!(scene.swap_world(next).is_none());
        assert!(test.renderer.swap_world(&scene, planned).is_none());
        let (main, small) = pages(&mut test, &scene, inset, &sink);
        assert_same_page(&main, &main_b);
        assert_same_page(&small, &inset_b);
    });
}

/// Both shapes placed by the world holding the first, with a lamp in front of the squares when
/// `lamp`: a scene that already has all either world needs.
fn lamp_world(lamp: bool) -> World {
    let mut world = placed_world(PLACED_A, -2.5, INDEX_A);
    if lamp {
        push_dots(&mut world.ir, &[[-2.5, 0.3, 1.0]]);
    }
    world
}

fn lamp_scene(lamp: bool) -> FilmScene {
    let shapes = HashMap::from([(PLACED_A, facet(1.5, INDEX_A, UNSHADED))]);
    FilmScene::new(film(), shapes, Some(lamp_world(lamp)))
}

/// At dusk, a swap to or from a world with lamps lights as a renderer opened on the installed
/// world does, in the main view and the inset.
#[test]
fn a_swap_leaves_only_the_installed_world_s_lamp_lights() {
    common::gpu_test(|| {
        let options = RenderOptions {
            look: Look::Modern,
            effects: ModernEffects {
                sun: SunPreset::Dusk,
                lamp_lights: true,
                atmosphere: stunt_render::Atmosphere::Fade,
                ..PLAIN
            },
            ..RenderOptions::default()
        };
        let fresh = |lamp| {
            let scene = lamp_scene(lamp);
            let (mut test, inset, sink) = open(&scene, options.clone())?;
            Some(pages(&mut test, &scene, inset, &sink))
        };
        let (Some(lit), Some(dark)) = (fresh(true), fresh(false)) else {
            return;
        };
        assert!(lit.0.rgba() != dark.0.rgba(), "the lamp lights the view");
        assert!(lit.1.rgba() != dark.1.rgba(), "and the inset");

        for (from, to) in [(true, false), (false, true)] {
            let mut scene = lamp_scene(from);
            let Some((mut test, inset, sink)) = open(&scene, options.clone()) else {
                return;
            };
            pages(&mut test, &scene, inset, &sink);
            let mut next = lamp_world(to);
            let planned = PlannedWorld::take_from(&mut next, Look::Modern);
            scene.swap_world(next).expect("the world swapped out");
            test.renderer.swap_world(&scene, planned).expect("its plan");
            let (main, small) = pages(&mut test, &scene, inset, &sink);
            let want = if to { &lit } else { &dark };
            assert_same_page(&main, &want.0);
            assert_same_page(&small, &want.1);
        }
    });
}

/// A flat world 300 m either way: the sea, or green land.
fn level_world(sea: bool) -> World {
    let corners = [
        [-300.0, -300.0],
        [300.0, -300.0],
        [300.0, 300.0],
        [-300.0, 300.0],
    ];
    let (index, class) = if sea {
        (OCEAN, SCENERY_OCEAN)
    } else {
        (green_index(), SCENERY_TERRAIN)
    };
    world_of(flat_world(corners, index, class))
}

fn level_scene(sea: bool) -> FilmScene {
    let film = film_looking_at(
        [0.0, 22.0, 0.0],
        [0.0, 22.0, -1000.0],
        Vec::new(),
        PaletteControls::default().sky,
    );
    FilmScene::new(film, HashMap::new(), Some(level_world(sea)))
}

/// The modern sky paints far sea only over the installed world's ocean (#3862).
#[test]
fn a_swap_paints_far_sea_by_the_installed_world_s_ocean() {
    common::gpu_test(|| {
        let fresh = |sea| {
            let scene = level_scene(sea);
            let (mut test, inset, sink) = open(&scene, in_look(Look::Modern))?;
            Some(pages(&mut test, &scene, inset, &sink))
        };
        let (Some(land), Some(sea)) = (fresh(false), fresh(true)) else {
            return;
        };
        assert!(land.0.rgba() != sea.0.rgba(), "the sea shows");
        for (from, to, want) in [(false, true, &sea), (true, false, &land)] {
            let mut scene = level_scene(from);
            let Some((mut test, inset, sink)) = open(&scene, in_look(Look::Modern)) else {
                return;
            };
            let mut next = level_world(to);
            let planned = PlannedWorld::take_from(&mut next, Look::Modern);
            scene.swap_world(next).expect("the first world");
            test.renderer.swap_world(&scene, planned).expect("its plan");
            let (main, small) = pages(&mut test, &scene, inset, &sink);
            assert_same_page(&main, &want.0);
            assert_same_page(&small, &want.1);
        }
    });
}
