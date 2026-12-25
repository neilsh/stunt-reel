//! Pins the modern look's outlines of our own world props (#3518): a part wider than about a
//! pixel loses them, a thinner one keeps them, however the world draws it, and the other looks
//! are untouched.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common;
use crate::draw_order::film_looking_at;
use crate::scene_renderer::world_of;

use stunt_core::contracts::{
    CameraTransform, NodeKind, PaletteControls, SCENERY_PROP, SodModelIr, SodVertex,
    VisibilityCondition,
};
use stunt_core::scene::FilmScene;
use stunt_core::world::{SharedMesh, UnbakedNode, UnbakedProps, World};
use stunt_render::{Look, Offscreen, PlannedWorld, RenderOptions, RenderedPage};

/// How a test world holds its two props.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    Baked,
    Shared,
}

/// A world of two upright props `width` m wide and 2 m tall, either side of the eye, the
/// left one `ours` and the right one the game's.
fn props(width: f32, ours: bool, held: Held) -> World {
    let vertex = |x: f32, y: f32| SodVertex {
        position: [x, y, 0.0],
        normal: [0.0, 0.0, 1.0],
        palette_index: 40,
        flags: 4,
        scenery_class: SCENERY_PROP,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let half = 0.5 * width;
    let mesh = |authored| SharedMesh {
        shape: 0x31,
        authored,
        vertices: vec![
            vertex(-half, -1.0),
            vertex(-half, 1.0),
            vertex(half, 1.0),
            vertex(half, -1.0),
        ],
        // Clockwise, as the pipeline culls back faces.
        indices: vec![0, 1, 2, 0, 2, 3],
        rank_sphere: None,
    };
    let mut ir = SodModelIr::new("WORLD");
    let empty = NodeKind::Mesh {
        vertex_offset: 0,
        vertex_count: 0,
        index_offset: 0,
        index_count: 0,
        is_decal: false,
    };
    let identity = glam::Mat4::IDENTITY.to_cols_array();
    let nodes = [-1.5, 1.5].map(|x| {
        let node = ir.allocate_node(
            "WORLD_PROP",
            None,
            identity,
            VisibilityCondition::Always,
            empty.clone(),
        );
        ir.root_nodes.push(node);
        (node, x)
    });
    let unbaked = UnbakedProps {
        meshes: vec![mesh(ours), mesh(false)],
        nodes: (0..)
            .zip(nodes)
            .map(|(mesh, (node, x))| UnbakedNode {
                node,
                mesh,
                pos: [x, 0.0, 0.0],
                base_y: 0.0,
                rank_sphere_at: 0,
            })
            .collect(),
    };
    let mut world = world_of(ir);
    world.bounds = unbaked.baked_extent(&world.ir).expect("two props");
    world.unbaked = unbaked;
    if held == Held::Baked {
        let (ir, prop_runs) = world.baked();
        world.ir = ir;
        world.prop_runs = prop_runs;
        world.unbaked = UnbakedProps::default();
    }
    world
}

fn scene(world: World) -> FilmScene {
    let film = film_looking_at(
        [0.0, 0.0, 8.0],
        [0.0; 3],
        Vec::new(),
        PaletteControls::default().sky,
    );
    FilmScene::new(film, HashMap::new(), Some(world))
}

fn options(look: Look) -> RenderOptions {
    RenderOptions {
        look,
        ..RenderOptions::default()
    }
}

/// `world`'s page in `look`; `None` without a GPU.
fn shoot(world: World, look: Look) -> Option<RenderedPage> {
    let scene = scene(world);
    let mut test = common::gpu_or_skip_offscreen(&scene, Offscreen::default(), options(look))?;
    Some(test.draw(&scene.frame(0.0)))
}

/// `world`'s page in `look` once swapped in for another.
fn swapped(mut world: World, look: Look) -> Option<RenderedPage> {
    let mut scene = scene(props(0.5, false, Held::Baked));
    let mut test = common::gpu_or_skip_offscreen(&scene, Offscreen::default(), options(look))?;
    let planned = PlannedWorld::take_from(&mut world, look);
    scene.swap_world(world).expect("the first world");
    test.renderer.swap_world(&scene, planned).expect("its plan");
    Some(test.draw(&scene.frame(0.0)))
}

/// The pixels of props drawn left and right of the page's middle.
fn halves(page: &RenderedPage) -> [usize; 2] {
    let w = page.width() as usize;
    let mut drawn = [0; 2];
    for (n, &word) in page.shapes().iter().enumerate() {
        if word != 0 {
            drawn[usize::from(n % w >= w / 2)] += 1;
        }
    }
    drawn
}

#[test]
fn a_wide_part_of_ours_loses_its_outline_in_the_modern_look() {
    common::gpu_test(|| {
        for held in [Held::Baked, Held::Shared] {
            for draw in [shoot, swapped] {
                let Some(page) = draw(props(1.0, true, held), Look::Modern) else {
                    return;
                };
                let [ours, game] = halves(&page);
                assert!(ours > 100, "{ours} {game}");
                // The game's keeps a line down each side of its 2 m.
                assert!(game > ours + 50, "ours {ours}, game {game}");
            }
        }
    });
}

#[test]
fn a_part_of_ours_under_a_pixel_wide_keeps_its_outline() {
    common::gpu_test(|| {
        for held in [Held::Baked, Held::Shared] {
            let Some(page) = shoot(props(0.003, true, held), Look::Modern) else {
                return;
            };
            let [ours, game] = halves(&page);
            // Both slivers, a tenth of a pixel wide, draw their 2 m of rows.
            assert!(
                ours > 50 && ours.abs_diff(game) * 10 < game,
                "{ours} {game}"
            );
        }
    });
}

#[test]
fn the_other_looks_draw_our_props_as_the_games() {
    common::gpu_test(|| {
        for look in [Look::Mode13h, Look::Diagnostic] {
            for held in [Held::Baked, Held::Shared] {
                let Some(ours) = shoot(props(1.0, true, held), look) else {
                    return;
                };
                let game = shoot(props(1.0, false, held), look).expect("adapter");
                assert!(ours.rgba() == game.rgba(), "{look:?}");
            }
        }
    });
}
