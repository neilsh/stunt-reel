//! The modern look's ground cache: a page drawn from it is the page the stream draws, whatever
//! the cache held before the frame, through a reset, a frame past the budget and a world swap.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common::{self, TestRenderer};
use crate::draw_order::{NIGHT_SKY, film_looking_at, push_mesh};
use crate::inset::assert_same_page;
use crate::modern::{UNSHADED, facet};
use crate::modern_lamps::world_dot;
use crate::scene_renderer::world_of;

use stunt_core::contracts::{
    CameraTransform, NodeKind, SCENERY_TERRAIN, SodModelIr, SodVertex, VisibilityCondition,
};
use stunt_core::scene::FilmScene;
use stunt_core::world::{GROUND_NODE, World};
use stunt_render::{
    GroundCacheStats, Look, ModernEffects, Offscreen, PlannedWorld, RenderOptions, RenderedPage,
};

/// The ground tiles, each a ground node of its own.
const TILES: u8 = 8;
/// The distance between tile centres along `x`, past what a view of one tile sees.
const APART: f32 = 600.0;
/// A palette index of each tile's own colour.
const FIRST_INDEX: u8 = 40;

/// A world of [`TILES`] level squares of 80 m in a row, tile `i` drawn in palette
/// `first + 16 * i`. With `lamps`, each square's ground slice holds a lamp just above it, and a
/// wall stands on it.
fn tiled_world(first: u8, lamps: bool) -> World {
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    let root = ir.allocate_node(
        "WORLD_BASE",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    for tile in 0..TILES {
        let centre = f32::from(tile) * APART;
        let first_vertex = u32::try_from(ir.vertices.len()).expect("few vertices");
        let first_index = u32::try_from(ir.indices.len()).expect("few indices");
        for (x, z) in [(-40.0, -40.0), (40.0, -40.0), (40.0, 40.0), (-40.0, 40.0)] {
            ir.vertices.push(SodVertex {
                position: [centre + x, 0.0, z],
                normal: [0.0, 1.0, 0.0],
                palette_index: first + 16 * tile,
                flags: 0,
                scenery_class: SCENERY_TERRAIN,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            });
        }
        ir.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first_vertex + corner));
        if lamps {
            let dot = world_dot();
            let at = u32::try_from(ir.vertices.len()).expect("few vertices");
            ir.vertices.extend(dot.vertices.iter().map(|v| SodVertex {
                position: [v.position[0] + centre, v.position[1] + 3.0, v.position[2]],
                ..*v
            }));
            ir.indices
                .extend(dot.indices.iter().map(|index| index + at));
        }
        let vertex_count = ir.vertices.len() - first_vertex as usize;
        let index_count = ir.indices.len() - first_index as usize;
        ir.allocate_node(
            GROUND_NODE,
            Some(root),
            glam::Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: first_vertex,
                vertex_count: u32::try_from(vertex_count).expect("few vertices"),
                index_offset: first_index,
                index_count: u32::try_from(index_count).expect("few indices"),
                is_decal: false,
            },
        );
    }
    ir.root_nodes = vec![root];
    if lamps {
        for tile in 0..TILES {
            let mut wall = facet(8.0, 200, UNSHADED);
            for v in &mut wall.vertices {
                v.position[0] += f32::from(tile) * APART + 6.0;
                v.position[1] += 8.0;
                v.position[2] -= 10.0;
            }
            let at = u32::try_from(ir.vertices.len()).expect("few vertices");
            ir.vertices.append(&mut wall.vertices);
            let indices: Vec<u32> = wall.indices.iter().map(|index| index + at).collect();
            push_mesh(&mut ir, "WORLD_PROP", 4, &indices, false);
        }
    }
    world_of(ir)
}

fn scene() -> FilmScene {
    scene_of(tiled_world(FIRST_INDEX, false), 0x002D)
}

fn scene_of(world: World, sky: u16) -> FilmScene {
    let film = film_looking_at([0.0, 60.0, 90.0], [0.0, 0.0, 0.0], Vec::new(), sky);
    FilmScene::new(film, HashMap::new(), Some(world))
}

/// A view of tile `tile` alone.
fn over(tile: u8) -> CameraTransform {
    let x = f32::from(tile) * APART;
    CameraTransform {
        eye: [x, 60.0, 90.0],
        target: [x, 0.0, 0.0],
        ..CameraTransform::default()
    }
}

/// A view of every tile.
fn over_all() -> CameraTransform {
    let x = f32::from(TILES - 1) * APART / 2.0;
    CameraTransform {
        eye: [x, 4000.0, 100.0],
        target: [x, 0.0, 0.0],
        ..CameraTransform::default()
    }
}

fn open(scene: &FilmScene, budget: Option<u64>, effects: ModernEffects) -> Option<TestRenderer> {
    common::gpu_or_skip_offscreen(
        scene,
        Offscreen::default(),
        RenderOptions {
            look: Look::Modern,
            effects,
            ground_cache_budget: budget,
            ..RenderOptions::default()
        },
    )
}

fn draw(test: &mut TestRenderer, scene: &FilmScene, view: CameraTransform) -> RenderedPage {
    test.draw(&scene.frame_from(0.0, &view))
}

fn stats(test: &TestRenderer) -> GroundCacheStats {
    test.renderer
        .ground_cache_stats()
        .expect("a modern renderer with a world")
}

/// The views a camera takes down the row and back, with a repeated one.
fn tour() -> Vec<CameraTransform> {
    let mut views: Vec<_> = (0..TILES).map(over).collect();
    views.extend([over(0), over(0), over(5), over(5)]);
    views
}

/// The pages of `views` as the stream draws them: a budget of nothing caches nothing.
fn streamed_pages(
    scene: &FilmScene,
    effects: ModernEffects,
    views: &[CameraTransform],
) -> Option<Vec<RenderedPage>> {
    let mut test = open(scene, Some(0), effects)?;
    let pages = views
        .iter()
        .map(|&view| draw(&mut test, scene, view))
        .collect();
    let held = stats(&test);
    assert_eq!(held.peak, 0, "nothing was cached");
    assert!(held.streamed > 0, "the ground went on the stream");
    Some(pages)
}

#[test]
fn a_cached_page_is_the_streamed_page_and_later_frames_add_nothing_seen_before() {
    common::gpu_test(|| {
        let scene = scene();
        let views = tour();
        let Some(expected) = streamed_pages(&scene, ModernEffects::default(), &views) else {
            return;
        };
        assert_ne!(
            expected[0].indices(),
            expected[1].indices(),
            "each tile shows its own colour"
        );
        let Some(mut test) = open(&scene, None, ModernEffects::default()) else {
            return;
        };
        for (&view, page) in views.iter().zip(&expected) {
            assert_same_page(&draw(&mut test, &scene, view), page);
        }
        let held = stats(&test);
        assert_eq!((held.resets, held.streamed), (0, 0));
        assert!(held.peak > 0 && held.peak <= held.allocated, "{held:?}");
    });
}

#[test]
fn a_full_cache_empties_and_a_frame_past_it_streams_with_the_same_pages() {
    common::gpu_test(|| {
        let scene = scene();
        let mut views = tour();
        // A frame past the budget, then cached tiles again, and the whole view twice.
        views.extend([over_all(), over(2), over(3), over_all(), over_all()]);
        let Some(expected) = streamed_pages(&scene, ModernEffects::default(), &views) else {
            return;
        };
        let Some(mut whole) = open(&scene, None, ModernEffects::default()) else {
            return;
        };
        draw(&mut whole, &scene, over(0));
        // Room for three tiles and a half.
        let budget = stats(&whole).allocated * 7 / (2 * u64::from(TILES));
        let Some(mut test) = open(&scene, Some(budget), ModernEffects::default()) else {
            return;
        };
        for (&view, page) in views.iter().zip(&expected) {
            assert_same_page(&draw(&mut test, &scene, view), page);
        }
        let held = stats(&test);
        assert!(held.resets >= 2, "the tour passes the budget: {held:?}");
        assert!(held.streamed > 0, "the whole view passes it: {held:?}");
        assert!(held.allocated <= budget, "{held:?} within {budget}");
    });
}

#[test]
fn the_passes_that_read_the_ground_again_read_it_from_the_cache() {
    common::gpu_test(|| {
        // At night, so the lamps in the ground slices light and glow.
        let scene = scene_of(tiled_world(FIRST_INDEX, true), NIGHT_SKY);
        let effects = ModernEffects {
            ambient_occlusion: true,
            sun_shadows: true,
            lamp_lights: true,
            bloom: true,
            ..ModernEffects::default()
        };
        let views = [over(1), over(0), over_all(), over(1)];
        let Some(expected) = streamed_pages(&scene, effects, &views) else {
            return;
        };
        let Some(mut test) = open(&scene, None, effects) else {
            return;
        };
        for (&view, page) in views.iter().zip(&expected) {
            assert_same_page(&draw(&mut test, &scene, view), page);
        }
    });
}

#[test]
fn a_swapped_in_world_draws_its_own_ground() {
    common::gpu_test(|| {
        const NEXT: u8 = FIRST_INDEX + 8;
        let mut scene = scene();
        let fresh = scene_of(tiled_world(NEXT, false), 0x002D);
        let Some(mut test) = open(&fresh, None, ModernEffects::default()) else {
            return;
        };
        let expected = draw(&mut test, &fresh, over(0));
        let Some(mut test) = open(&scene, None, ModernEffects::default()) else {
            return;
        };
        let before = draw(&mut test, &scene, over(0));
        assert_ne!(before.indices(), expected.indices());

        let mut next = tiled_world(NEXT, false);
        let planned = PlannedWorld::take_from(&mut next, Look::Modern);
        scene.swap_world(next).expect("the first world");
        test.renderer.swap_world(&scene, planned).expect("its plan");
        assert_same_page(&draw(&mut test, &scene, over(0)), &expected);
    });
}
