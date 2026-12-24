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
    SunPreset,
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

pub(crate) fn assert_same_page(actual: &RenderedPage, expected: &RenderedPage) {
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

    // Closed ids are ignored, closing releases the targets without touching A, and a reopened
    // inset takes a fresh id so the pre-close id still addresses no inset.
    test.renderer.close_insets();
    test.renderer.draw_inset(inset_id, &frame_b);
    test.renderer
        .finish()
        .expect("no page is queued for a closed id");
    let main_after_close = test.draw(&frame_a);
    assert_same_page(&main_after_close, &main_before);

    let reopen_sink = RecordingSink::default();
    let reopened_id = test
        .renderer
        .open_inset_offscreen(Offscreen::new(160, 120), Box::new(reopen_sink.clone()));
    assert_ne!(
        reopened_id, inset_id,
        "{look:?}: a reopened inset must not reuse a closed id"
    );
    test.renderer.draw_inset(inset_id, &frame_a);
    test.renderer.finish().expect("stale id queues no page");
    assert_eq!(
        reopen_sink.accepted(),
        0,
        "{look:?}: a pre-close id must draw nothing into the reopened inset"
    );
    test.renderer.draw_inset(reopened_id, &frame_b);
    test.renderer
        .finish()
        .expect("reopened inset page reads back");
    let reopened = reopen_sink.take();
    assert_same_page(&reopened, &expected_inset);
    Some(())
}

/// An inset under `sun_shadows` matches ordinary offscreen rendering at its own page size, with
/// sun maps sized for the inset rather than the main page; the slab's 45-degree sun shadow is
/// visible in both.
#[test]
fn inset_matches_offscreen_at_its_size_under_sun_shadows() {
    common::gpu_test(|| {
        let scene = crate::modern_sun_shadow::scene(true, false, crate::modern_sun_shadow::SUN_45);
        let options = |sun_shadows: bool| RenderOptions {
            look: Look::Modern,
            effects: ModernEffects {
                sun_shadows,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        };
        let frame = scene.frame(0.0);
        // A main page over 256 rows takes 2048-texel sun maps; a 160x120 inset takes 1024.
        let Some(mut main) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::new(320, 300), options(true))
        else {
            return;
        };
        drop(main.draw(&frame));
        let sink = RecordingSink::default();
        let inset_id = main
            .renderer
            .open_inset_offscreen(Offscreen::new(160, 120), Box::new(sink.clone()));
        main.renderer.draw_inset(inset_id, &frame);
        main.renderer.finish().expect("inset page reads back");
        let inset = sink.take();

        let Some(mut ordinary) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::new(160, 120), options(true))
        else {
            return;
        };
        let expected = ordinary.draw(&frame);
        assert_same_page(&inset, &expected);

        let Some(mut plain) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::new(160, 120), options(false))
        else {
            return;
        };
        let unshadowed = plain.draw(&frame);
        assert_ne!(
            inset.rgba(),
            unshadowed.rgba(),
            "the sun shadow changes the inset page"
        );
    });
}

/// An inset with `Offscreen::viewport_rows` applies the same squeezed camera as ordinary
/// offscreen rendering, matching it at the inset size.
#[test]
fn inset_with_viewport_rows_matches_ordinary_offscreen() {
    common::gpu_test(|| {
        let scene = scene();
        let frame = scene.frame(0.0);
        let target = Offscreen::new(160, 120).with_viewport_rows(90);
        let Some(mut main) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::new(320, 240), options(Look::Modern))
        else {
            return;
        };
        let sink = RecordingSink::default();
        let inset_id = main
            .renderer
            .open_inset_offscreen(target, Box::new(sink.clone()));
        main.renderer.draw_inset(inset_id, &frame);
        main.renderer.finish().expect("inset page reads back");
        let inset = sink.take();

        let Some(mut ordinary) =
            common::gpu_or_skip_offscreen(&scene, target, options(Look::Modern))
        else {
            return;
        };
        let expected = ordinary.draw(&frame);
        assert_same_page(&inset, &expected);
    });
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

/// The main page, an inset open before `change` and one opened after it, of `scene` drawn by a
/// renderer opened with `opened`.
fn sun_pages(
    scene: &FilmScene,
    opened: RenderOptions,
    change: Option<SunPreset>,
) -> Option<[RenderedPage; 3]> {
    let frame = scene.frame(0.0);
    let mut test = common::gpu_or_skip_offscreen(scene, Offscreen::new(320, 240), opened)?;
    let sinks = [RecordingSink::default(), RecordingSink::default()];
    let before = test
        .renderer
        .open_inset_offscreen(Offscreen::new(160, 120), Box::new(sinks[0].clone()));
    drop(test.draw(&frame));
    if let Some(sun) = change {
        test.renderer.set_sun(sun);
    }
    let after = test
        .renderer
        .open_inset_offscreen(Offscreen::new(160, 120), Box::new(sinks[1].clone()));
    let main = test.draw(&frame);
    test.renderer.draw_inset(before, &frame);
    test.renderer.draw_inset(after, &frame);
    test.renderer.finish().expect("inset pages read back");
    Some([main, sinks[0].take(), sinks[1].take()])
}

/// A renderer given a preset with `set_sun` draws as one opened with it, on the main view and
/// every inset, without and with sun shadows.
#[test]
fn set_sun_draws_as_a_renderer_opened_with_the_preset() {
    common::gpu_test(|| {
        let scene = crate::modern_sun_shadow::scene(true, false, crate::modern_sun_shadow::SUN_45);
        for sun_shadows in [false, true] {
            let options = |sun| RenderOptions {
                look: Look::Modern,
                effects: ModernEffects {
                    sun_shadows,
                    sun,
                    ..ModernEffects::default()
                },
                ..RenderOptions::default()
            };
            let Some(film) = sun_pages(&scene, options(SunPreset::Film), None) else {
                return;
            };
            for sun in SunPreset::ALL {
                let Some(opened) = sun_pages(&scene, options(sun), None) else {
                    return;
                };
                // From a different preset each time, so the call always has something to change.
                let from = if sun == SunPreset::Film {
                    SunPreset::Dusk
                } else {
                    SunPreset::Film
                };
                let Some(changed) = sun_pages(&scene, options(from), Some(sun)) else {
                    return;
                };
                for (actual, expected) in changed.iter().zip(&opened) {
                    assert_same_page(actual, expected);
                }
                if sun == SunPreset::Dusk {
                    for (dusk, film) in opened.iter().zip(&film) {
                        assert_ne!(dusk.rgba(), film.rgba(), "dusk changes the page");
                    }
                }
            }
        }
    });
}

#[test]
fn set_sun_leaves_the_parity_look_alone() {
    common::gpu_test(|| {
        let scene = scene();
        let Some(plain) = sun_pages(&scene, options(Look::Mode13h), None) else {
            return;
        };
        let Some(changed) = sun_pages(&scene, options(Look::Mode13h), Some(SunPreset::Dusk)) else {
            return;
        };
        for (actual, expected) in changed.iter().zip(&plain) {
            assert_same_page(actual, expected);
        }
    });
}
