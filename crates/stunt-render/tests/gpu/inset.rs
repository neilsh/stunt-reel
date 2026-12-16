//! Pins film-camera insets: drawing an inset leaves the main view's pixels, picking and pick
//! rectangle unchanged, and a same-camera inset matches ordinary offscreen rendering at its size.
//! The synthetic fixture carries an active world, an explosion particle scene, and a pickable
//! actor; both the parity and modern looks are checked.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common::{self, RecordingSink};
use crate::draw_order::film_looking_at;
use crate::modern::{FACET_INDEX, UNSHADED, facet};
use crate::modern_sprite::block;
use crate::scene_renderer::world_of;

use stunt_core::contracts::{
    ActorTransform, CameraTransform, NodeKind, PaletteControls, SCENERY_TERRAIN, ShapeSprite,
    SodModelIr, SodVertex, VisibilityCondition,
};
use stunt_core::scene::FilmScene;
use stunt_core::world::GROUND_NODE;
use stunt_render::{
    Explosions, LAYER_FIRST_ACTOR, Look, ModernEffects, Offscreen, RenderOptions, RenderedPage,
};

const BLAST: u16 = 0x0107;
const WALL: u16 = 11;
const HALF: u16 = 0x8000;

fn actor(actor_id: u32, shape_id: u16, position_meters: [f32; 3], word: u16) -> ActorTransform {
    ActorTransform {
        actor_id,
        model_name: String::new(),
        shape_id,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters,
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: vec![(0, word)],
    }
}

fn blast_shape() -> SodModelIr {
    let mut shape = SodModelIr::new("BLAST");
    shape.sprites.push(ShapeSprite {
        anchor: [0.0; 3],
        size: 6.0,
        selector: 0x16,
        frames: vec![0x1F10, 0x1F11],
        visibility: VisibilityCondition::Always,
    });
    shape
}

/// A world of one upward-facing terrain quad drawn through the ground node.
fn ground_world() -> stunt_core::world::World {
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    let root = ir.allocate_node(
        "WORLD_BASE",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    let e = 60.0;
    let ground = |x: f32, z: f32| SodVertex {
        position: [x, 0.0, z],
        normal: [0.0, 1.0, 0.0],
        palette_index: 194,
        flags: UNSHADED,
        scenery_class: SCENERY_TERRAIN,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    ir.vertices = vec![ground(-e, -e), ground(e, -e), ground(e, e), ground(-e, e)];
    ir.indices = vec![0, 1, 2, 0, 2, 3];
    ir.allocate_node(
        GROUND_NODE,
        Some(root),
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
    world_of(ir)
}

/// A sandy scene with an active ground world, an explosion particle actor and a pickable wall.
fn scene() -> FilmScene {
    let actors = vec![
        actor(0, BLAST, [0.0, 2.0, 0.0], HALF),
        actor(1, WALL, [0.0, 2.0, 0.0], 0),
    ];
    let shapes = HashMap::from([
        (BLAST, blast_shape()),
        (WALL, facet(1.5, FACET_INDEX, UNSHADED)),
    ]);
    let film = film_looking_at(
        [0.0, 4.0, 12.0],
        [0.0, 1.5, 0.0],
        actors,
        PaletteControls::default().sky,
    );
    FilmScene::new(film, shapes, Some(ground_world()))
        .with_images(HashMap::from([
            (0x1F10, block(FACET_INDEX)),
            (0x1F11, block(FACET_INDEX)),
        ]))
        .with_blasts()
}

fn inset_camera() -> CameraTransform {
    CameraTransform {
        eye: [-9.0, 6.0, 5.0],
        target: [0.0, 1.5, 0.0],
        fov_degrees: 45.0,
        roll_radians: 0.0,
        cut_from_previous: false,
        ..Default::default()
    }
}

fn options(look: Look) -> RenderOptions {
    RenderOptions {
        look,
        effects: ModernEffects {
            explosions: Explosions::TexturedFacets,
            ..ModernEffects::default()
        },
        ..RenderOptions::default()
    }
}

fn assert_same_page(actual: &RenderedPage, expected: &RenderedPage) {
    assert_eq!(actual.size(), expected.size());
    assert_eq!(actual.rgba(), expected.rgba());
    assert_eq!(actual.indices(), expected.indices());
    assert_eq!(actual.layers(), expected.layers());
    assert_eq!(actual.shapes(), expected.shapes());
}

fn check_look(scene: &FilmScene, look: Look) -> Option<()> {
    let frame_a = scene.frame(0.0);
    let frame_b = scene.frame_from(0.0, &inset_camera());
    assert!(
        frame_a.view.eye != frame_b.view.eye,
        "inset B must be deliberately different from main view A"
    );
    let mut test = common::gpu_or_skip_offscreen(scene, Offscreen::new(320, 240), options(look))?;
    test.renderer.set_picking(scene, true);
    let main_before = test.draw(&frame_a);
    let width = main_before.width() as usize;
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for &layer in main_before.layers() {
        *counts.entry(layer).or_insert(0) += 1;
    }
    let actor_layer = counts
        .iter()
        .filter(|&(&layer, &count)| layer >= LAYER_FIRST_ACTOR && count > 20)
        .max_by_key(|&(_, &count)| count)
        .map(|(&layer, _)| layer)
        .expect("an actor drew in the main view");
    let layers: Vec<usize> = main_before
        .layers()
        .iter()
        .enumerate()
        .filter(|&(_, &layer)| layer == actor_layer)
        .map(|(n, _)| n)
        .collect();
    let mean_x = layers.iter().map(|n| n % width).sum::<usize>() as f32 / layers.len() as f32 + 0.5;
    let mean_y = layers.iter().map(|n| n / width).sum::<usize>() as f32 / layers.len() as f32 + 0.5;
    let picked = test
        .renderer
        .pick(mean_x, mean_y, 320.0, 240.0)
        .expect("the main view picks its actor");

    let inset_sink = RecordingSink::default();
    let inset_id = test
        .renderer
        .open_inset_offscreen(Offscreen::new(160, 120), Box::new(inset_sink.clone()));
    test.renderer.draw_inset(inset_id, &frame_b);
    test.renderer.finish().expect("inset page reads back");
    let inset = inset_sink.take();

    assert_eq!(
        test.renderer.pick(mean_x, mean_y, 320.0, 240.0),
        Some(picked),
        "{look:?}: the main view's pick survived drawing B"
    );
    assert_eq!(
        test.renderer.pick_rect(picked.object, 320.0, 240.0),
        Some(picked.rect),
        "{look:?}: the pick rectangle survived drawing B"
    );

    let main_after = test.draw(&frame_a);
    assert_same_page(&main_after, &main_before);

    let mut ordinary =
        common::gpu_or_skip_offscreen(scene, Offscreen::new(160, 120), options(look))?;
    let expected_inset = ordinary.draw(&frame_b);
    assert_same_page(&inset, &expected_inset);
    let view_a_at_inset_size = ordinary.draw(&frame_a);
    assert_ne!(
        inset.rgba(),
        view_a_at_inset_size.rgba(),
        "{look:?}: inset view B differs from main view A"
    );

    // Invalid and closed ids are ignored, and closing releases the targets without touching A.
    test.renderer.close_insets();
    test.renderer.draw_inset(inset_id, &frame_b);
    let main_after_close = test.draw(&frame_a);
    assert_same_page(&main_after_close, &main_before);
    Some(())
}

#[test]
fn insets_leave_the_main_view_alone_in_both_looks() {
    common::gpu_test(|| {
        let scene = scene();
        for look in [Look::Mode13h, Look::Modern] {
            if check_look(&scene, look).is_none() {
                return;
            }
        }
    });
}
