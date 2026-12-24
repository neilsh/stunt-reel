//! Pins the shape override (#2280): on the GPU, one occurrence of a shape draws from another
//! version of it and every other occurrence keeps its pixels, reverting gives the first page back
//! byte for byte, a flat replacement paints in its original's place in the ground, over the
//! terrain near and far in every look, the pick still finds the same object, and an inset shows
//! the swap. The replacements' vertices name no scenery class, as a decoded shape's and an open
//! model's do not.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common::{self, RecordingSink, TestRenderer};
use crate::diagnostic::with_font;
use crate::draw_order::{
    RANGES, TERRAIN, TILE, assert_winners, film, film_looking_at, push_mesh, shoot_in,
    terrain_world, tile, tile_on_terrain, vertex,
};
use crate::scene_renderer::world_of;

use stunt_core::contracts::{ActorTransform, PaletteControls, SodModelIr};
use stunt_core::flm::FilmTimeline;
use stunt_core::scene::{DrawSource, FilmScene, OverrideTarget, SceneFrame, ShapeOverride};
use stunt_core::sod::ShadeLight;
use stunt_core::world::{FacingProp, GateNode, LodSpan, WorldInputs, build_world};
use stunt_render::pick::{Pick, PickedObject};
use stunt_render::{CameraController, Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

/// The shape both occurrences draw, and the palette index of its faces.
const SHAPE: u16 = 0x3E02;
const OLD: u8 = 40;
/// The palette index of the replacement's faces.
const NEW: u8 = 15;

const LOOKS: [Look; 3] = [Look::Mode13h, Look::Modern, Look::Diagnostic];

/// Where the two occurrences stand: metres either side of the axis.
const APART: f32 = 8.0;

/// An upright square of half-width `half` in colour `index`, its bottom a metre up, facing +Z;
/// `turned` winds it for a view-facing prop, which the camera's heading turns half round.
fn square(half: f32, index: u8, turned: bool) -> SodModelIr {
    let at = |x: f32, y: f32| vertex([x, y, 0.0], [0.0, 0.0, 1.0], index, 0);
    let mut ir = SodModelIr::new("SQUARE");
    ir.vertices = vec![
        at(-half, 1.0),
        at(-half, 1.0 + 2.0 * half),
        at(half, 1.0 + 2.0 * half),
        at(half, 1.0),
    ];
    let indices: &[u32] = if turned {
        &[0, 2, 1, 0, 3, 2]
    } else {
        &[0, 1, 2, 0, 2, 3]
    };
    push_mesh(&mut ir, "SQUARE", 4, indices, false);
    ir
}

/// [`tile`] in colour `index`, its vertices naming no scenery class.
fn flat_shape(half: f32, lift: f32, index: u8) -> SodModelIr {
    let mut ir = tile(half, lift);
    for v in &mut ir.vertices {
        v.palette_index = index;
        v.scenery_class = 0;
    }
    ir
}

fn camera(actors: Vec<ActorTransform>) -> FilmTimeline {
    film_looking_at(
        [0.0, 6.0, 40.0],
        [0.0, 4.0, 0.0],
        actors,
        PaletteControls::default().sky,
    )
}

/// The replacement: a smaller square of the new colour.
fn replacement(target: OverrideTarget) -> Option<ShapeOverride> {
    Some(ShapeOverride {
        target,
        shape: SHAPE,
        ir: square(2.0, NEW, false),
        stream: None,
    })
}

/// A world built from a scenery tree that places [`SHAPE`] twice, [`APART`] either side.
fn two_placements() -> FilmScene {
    let at = |x: f32| i32::try_from(x as i64).expect("a small offset");
    // SP_POS(0) -> SP_LIST of two SP_POS -> SP_LEAF branches. A pointer is twice the word.
    let words = [
        0,
        0,
        0,
        0,
        0,
        12,
        20,
        20,
        34,
        0,
        0,
        -at(APART),
        0,
        0,
        30,
        10,
        i32::from(SHAPE),
        0,
        at(APART),
        0,
        0,
        44,
        10,
        i32::from(SHAPE),
    ];
    let scenery: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let inputs = WorldInputs {
        anchors: &[],
        map: None,
        scenery: Some(scenery.as_slice().into()),
        view_eyes: &[],
        max_zoom: 1.0,
        lod_spans: &LodSpan::path(&[], 1, 0.804),
        scenery_detail: 1,
        anchored_shapes: &HashMap::new(),
        open_hills: &[],
        light: ShadeLight::default(),
    };
    let shapes = HashMap::from([(SHAPE, square(3.0, OLD, false))]);
    let world = build_world(&inputs, &shapes).expect("the synthetic world builds");
    assert_eq!(world.props_placed, 2, "both placements");
    FilmScene::new(camera(Vec::new()), shapes, Some(world)).drawn_only()
}

/// Two film slots drawing [`SHAPE`], [`APART`] either side.
fn two_actors() -> FilmScene {
    let actor = |actor_id, x| ActorTransform {
        actor_id,
        model_name: String::new(),
        shape_id: SHAPE,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [x, 0.0, 0.0],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    FilmScene::new(
        camera(vec![actor(1, -APART), actor(2, APART)]),
        HashMap::from([(SHAPE, square(3.0, OLD, false))]),
        None,
    )
}

/// Two view-facing props drawing [`SHAPE`], [`APART`] either side.
fn two_view_facing() -> FilmScene {
    let mut world = world_of(SodModelIr::new("EMPTY"));
    world.view_facing = [-APART, APART]
        .map(|x| FacingProp {
            shape: SHAPE,
            position: [x, 0.0, 0.0],
            node: GateNode::ROOT,
            reach: None,
        })
        .to_vec();
    FilmScene::new(
        camera(Vec::new()),
        HashMap::from([(SHAPE, square(3.0, OLD, true))]),
        Some(world),
    )
}

fn open(scene: &FilmScene) -> Option<TestRenderer> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::default(),
        RenderOptions {
            look: Look::Mode13h,
            ..RenderOptions::default()
        },
    )?;
    test.renderer.set_picking(scene, true);
    Some(test)
}

/// Where the world point `p` lands on `page`, seen by `frame`'s camera.
#[expect(clippy::cast_precision_loss, reason = "a test page's size")]
fn screen(frame: &SceneFrame, page: &RenderedPage, p: [f32; 3]) -> (f32, f32) {
    let mut controller = CameraController::default();
    controller.set_authored_transform(frame.view);
    let clip = controller.world_view_proj() * glam::Vec4::new(p[0], p[1], p[2], 1.0);
    let (x, y) = (clip.x / clip.w, clip.y / clip.w);
    (
        f32::midpoint(x, 1.0) * page.width() as f32,
        f32::midpoint(1.0, -y) * page.height() as f32,
    )
}

/// The pixel at the centre of the original square at `x`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the square projects onto the page"
)]
fn centre(frame: &SceneFrame, page: &RenderedPage, x: f32) -> usize {
    let (col, row) = screen(frame, page, [x, 4.0, 0.0]);
    row as usize * page.width() as usize + col as usize
}

/// The pick at the centre of the original square at `x`, after a draw of `frame`.
#[expect(clippy::cast_precision_loss, reason = "a test page's size")]
fn pick_at(test: &TestRenderer, frame: &SceneFrame, page: &RenderedPage, x: f32) -> Pick {
    let (col, row) = screen(frame, page, [x, 4.0, 0.0]);
    test.renderer
        .pick(col, row, page.width() as f32, page.height() as f32)
        .expect("a square is there")
}

/// Asserts that every pixel `before` and `after` differ at lies within a pixel of the original
/// square at `x`, and that some do.
#[expect(clippy::cast_precision_loss, reason = "a test page's pixel numbers")]
fn assert_changes_within(frame: &SceneFrame, before: &RenderedPage, after: &RenderedPage, x: f32) {
    let (left, top) = screen(frame, before, [x - 3.0, 7.0, 0.0]);
    let (right, bottom) = screen(frame, before, [x + 3.0, 1.0, 0.0]);
    let width = before.width() as usize;
    let changed: Vec<usize> = (0..before.indices().len())
        .filter(|&n| before.indices()[n] != after.indices()[n])
        .collect();
    assert!(!changed.is_empty(), "the swap drew nothing");
    for n in changed {
        let (col, row) = ((n % width) as f32 + 0.5, (n / width) as f32 + 0.5);
        assert!(
            (left - 1.0..=right + 1.0).contains(&col) && (top - 1.0..=bottom + 1.0).contains(&row),
            "pixel ({col}, {row}) changed outside the picked box {left}..{right} x {top}..{bottom}"
        );
    }
}

/// Swaps the occurrence on the right of `scene` through the renderer, as the player does, and
/// checks what changed, the pick and the revert.
fn assert_one_occurrence_swaps(
    mut scene: FilmScene,
    target_of: impl Fn(&TestRenderer, PickedObject) -> OverrideTarget,
) {
    let Some(mut test) = open(&scene) else {
        return;
    };
    let frame = scene.frame(0.0);
    let before = test.draw(&frame);
    for x in [-APART, APART] {
        assert_eq!(before.indices()[centre(&frame, &before, x)], OLD, "x {x}");
    }
    let picked = pick_at(&test, &frame, &before, APART);
    assert_eq!(picked.shape, SHAPE);

    scene.set_override(replacement(target_of(&test, picked.object)));
    assert!(scene.active_override().is_some(), "the override is set");
    test.renderer.set_override(&scene);
    let swapped = scene.frame(0.0);
    let after = test.draw(&swapped);
    assert_eq!(after.indices()[centre(&frame, &after, APART)], NEW);
    assert_eq!(after.indices()[centre(&frame, &after, -APART)], OLD);
    assert_changes_within(&frame, &before, &after, APART);
    // Inside the original square and outside the smaller replacement: the original is gone.
    let ring = centre(&frame, &after, APART + 2.6);
    assert_eq!(before.indices()[ring], OLD);
    assert_ne!(after.indices()[ring], OLD, "the original still draws");
    let again = pick_at(&test, &swapped, &after, APART);
    assert_eq!((again.object, again.shape), (picked.object, SHAPE));
    assert_eq!(again.rect, picked.rect, "the highlight stays");

    scene.set_override(None);
    test.renderer.set_override(&scene);
    let reverted = test.draw(&scene.frame(0.0));
    assert_eq!(reverted, before, "revert gives the first page");
}

#[test]
fn one_of_two_placements_swaps_and_reverts() {
    common::gpu_test(|| {
        let scene = two_placements();
        assert_one_occurrence_swaps(scene, |test, object| {
            let PickedObject::Placement(index) = object else {
                panic!("a placement, got {object:?}");
            };
            let record = test.renderer.placement_record(index).expect("a record");
            OverrideTarget::Placement(record)
        });
    });
}

#[test]
fn one_of_two_actors_swaps_and_reverts() {
    common::gpu_test(|| {
        assert_one_occurrence_swaps(two_actors(), |_, object| {
            assert_eq!(object, PickedObject::Actor(DrawSource::Actor(2)));
            OverrideTarget::Actor(2)
        });
    });
}

#[test]
fn one_of_two_view_facing_props_swaps_and_reverts() {
    common::gpu_test(|| {
        assert_one_occurrence_swaps(two_view_facing(), |_, object| {
            assert_eq!(object, PickedObject::ViewFacing(DrawSource::ViewFacing(1)));
            OverrideTarget::ViewFacing(1)
        });
    });
}

/// A renderer opened over a scene that already holds an override draws it, as after the player
/// reopens the previous film.
#[test]
fn a_renderer_opened_on_a_swapped_scene_draws_the_swap() {
    common::gpu_test(|| {
        let mut scene = two_actors();
        scene.set_override(replacement(OverrideTarget::Actor(2)));
        let Some(mut test) = open(&scene) else {
            return;
        };
        let frame = scene.frame(0.0);
        let page = test.draw(&frame);
        assert_eq!(page.indices()[centre(&frame, &page, APART)], NEW);
        assert_eq!(page.indices()[centre(&frame, &page, -APART)], OLD);
    });
}

/// A flat tile's replacement paints with the ground, over the terrain: the original's triangles
/// are gone, and the replacement wins near and at 2 km in every look.
#[test]
fn a_flat_tiles_replacement_wins_over_the_terrain_near_and_far() {
    common::gpu_test(|| {
        for ((label, d), look) in RANGES.into_iter().flat_map(|r| LOOKS.map(|l| (r, l))) {
            let a = 0.05 * d;
            let mut scene = tile_on_terrain(d, 0.0);
            // A smaller tile of another colour in the tile's place.
            scene.set_override(Some(ShapeOverride {
                target: OverrideTarget::Placement(0),
                shape: 0x0105,
                ir: flat_shape(0.6 * a, 0.0, NEW),
                stream: None,
            }));
            assert!(scene.active_override().is_some(), "the override is set");
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_winners(
                &format!("{label}, {look:?}"),
                &shot,
                &[
                    ([0.0, 0.0, 0.0], NEW),
                    ([0.4 * a, 0.0, 0.4 * a], NEW),
                    ([-0.4 * a, 0.0, -0.4 * a], NEW),
                    // Inside the original tile, outside the replacement.
                    ([0.85 * a, 0.0, 0.0], TERRAIN),
                    ([0.0, 0.0, -0.85 * a], TERRAIN),
                    ([3.0 * a, 0.0, 0.0], TERRAIN),
                ],
            );
            assert!(shot.covering(TILE).is_empty(), "{label}: the tile is gone");
        }
    });
}

#[test]
fn an_inset_shows_the_swap() {
    common::gpu_test(|| {
        let mut scene = two_placements();
        let Some(mut test) = open(&scene) else {
            return;
        };
        let sink = RecordingSink::default();
        let inset = test
            .renderer
            .open_inset_offscreen(Offscreen::default(), Box::new(sink.clone()));
        let frame = scene.frame(0.0);
        drop(test.draw(&frame));
        let record = scene
            .world()
            .and_then(|w| {
                w.placements
                    .records
                    .iter()
                    .position(|r| r.position[0] > 0.0)
            })
            .expect("the right placement");
        scene.set_override(replacement(OverrideTarget::Placement(record)));
        test.renderer.set_override(&scene);
        test.renderer.draw_inset(inset, &scene.frame(0.0));
        test.renderer.finish().expect("the inset page reads back");
        let page = sink.take();
        assert_eq!(page.indices()[centre(&frame, &page, APART)], NEW);
        assert_eq!(page.indices()[centre(&frame, &page, -APART)], OLD);
    });
}

/// A field of half-width 12 with a strip of half-width 3 laid on it, both flat on the ground
/// and placed one after the other at the origin, seen from above.
fn a_strip_on_a_field() -> FilmScene {
    const STRIP: u16 = 0x3E03;
    // SP_POS(0) -> SP_LIST of two SP_POS -> SP_LEAF branches, field then strip.
    let words = [
        0,
        0,
        0,
        0,
        0,
        12,
        20,
        20,
        34,
        0,
        0,
        0,
        0,
        0,
        30,
        10,
        i32::from(SHAPE),
        0,
        0,
        0,
        0,
        44,
        10,
        i32::from(STRIP),
    ];
    let scenery: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let inputs = WorldInputs {
        anchors: &[],
        map: None,
        scenery: Some(scenery.as_slice().into()),
        view_eyes: &[],
        max_zoom: 1.0,
        lod_spans: &LodSpan::path(&[], 1, 0.804),
        scenery_detail: 1,
        anchored_shapes: &HashMap::new(),
        open_hills: &[],
        light: ShadeLight::default(),
    };
    let shapes = HashMap::from([
        (SHAPE, flat_shape(12.0, 0.0, OLD)),
        (STRIP, flat_shape(3.0, 0.0, TILE)),
    ]);
    let world = build_world(&inputs, &shapes).expect("the synthetic world builds");
    assert_eq!(world.props_placed, 2, "both placements");
    let timeline = film_looking_at(
        [0.0, 30.0, 30.0],
        [0.0, 0.0, 0.0],
        Vec::new(),
        PaletteControls::default().sky,
    );
    FilmScene::new(timeline, shapes, Some(world)).drawn_only()
}

/// The replacement paints where the walk painted the original: a swapped field stays under
/// the strip laid on it, and a swapped strip stays over the field.
#[test]
fn a_flat_replacement_paints_in_its_originals_place() {
    common::gpu_test(|| {
        // The record swapped, its shape and half-width, then the centre and the field's side.
        let cases = [(0, SHAPE, 12.0, TILE, NEW), (1, 0x3E03, 3.0, NEW, OLD)];
        for ((record, shape, half, centre, side), look) in
            cases.into_iter().flat_map(|c| LOOKS.map(|l| (c, l)))
        {
            let mut scene = a_strip_on_a_field();
            let points = [([0.0, 0.0, 0.0], TILE), ([8.0, 0.0, 0.0], OLD)];
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_winners(&format!("before, {look:?}"), &shot, &points);
            scene.set_override(Some(ShapeOverride {
                target: OverrideTarget::Placement(record),
                shape,
                ir: flat_shape(half, 0.0, NEW),
                stream: None,
            }));
            assert!(scene.active_override().is_some(), "the override is set");
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_winners(
                &format!("record {record} swapped, {look:?}"),
                &shot,
                &[([0.0, 0.0, 0.0], centre), ([8.0, 0.0, 0.0], side)],
            );
        }
    });
}

/// The page of `scene` in `look` with the modern look's surface detail on, as the player has it.
fn page_in(scene: &FilmScene, look: Look) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::default(),
        RenderOptions {
            look,
            effects: ModernEffects {
                detail: true,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// A tile swapped for the same tile is drawn as the world drew it: in the modern look every
/// pixel keeps its colour, layer and shape, so its ground material; in the diagnostic look its
/// inside keeps a flat world prop's tint. Its outline is a shape's, not the world's.
#[test]
fn a_tile_swapped_for_the_same_tile_is_drawn_as_the_world_drew_it() {
    common::gpu_test(|| {
        let looks = [Look::Modern, Look::Diagnostic];
        for ((label, d), look) in RANGES.into_iter().flat_map(|r| looks.map(|l| (r, l))) {
            let mut scene = tile_on_terrain(d, 0.0);
            let Some(before) = page_in(&scene, look) else {
                return;
            };
            scene.set_override(Some(ShapeOverride {
                target: OverrideTarget::Placement(0),
                shape: 0x0105,
                ir: flat_shape(0.05 * d, 0.0, TILE),
                stream: None,
            }));
            assert!(scene.active_override().is_some(), "the override is set");
            let Some(after) = page_in(&scene, look) else {
                return;
            };
            assert_eq!(after.layers(), before.layers(), "{label}, {look:?}: layers");
            assert_eq!(after.shapes(), before.shapes(), "{label}, {look:?}: shapes");
            if look == Look::Modern {
                assert!(after.rgba() == before.rgba(), "{label}: colours changed");
                continue;
            }
            // The camera looks at the tile's centre, which the tile covers well past 5 pixels.
            let (width, height) = (before.width() as usize, before.height() as usize);
            for (row, col) in (0..11).flat_map(|r| (0..11).map(move |c| (r, c))) {
                let at = 4 * ((height / 2 + row - 5) * width + width / 2 + col - 5);
                assert_eq!(
                    after.rgba()[at..at + 4],
                    before.rgba()[at..at + 4],
                    "{label}, {look:?}: {col}, {row} from the centre"
                );
            }
        }
    });
}

/// A replacement's face a few centimetres up paints from the plane, so what stood over the
/// original still shows.
#[test]
fn a_face_off_the_plane_does_not_hide_what_stood_on_the_original() {
    common::gpu_test(|| {
        const D: f32 = 20.0;
        const ON_TOP: u8 = 90;
        const ACTOR_SHAPE: u16 = 0x3E04;
        let a = 0.05 * D;
        let actor = ActorTransform {
            actor_id: 1,
            model_name: String::new(),
            shape_id: ACTOR_SHAPE,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0; 3],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        for look in LOOKS {
            let eye = D * std::f32::consts::FRAC_1_SQRT_2;
            let mut scene = FilmScene::new(
                film([0.0, eye, eye], vec![actor.clone()]),
                HashMap::from([(ACTOR_SHAPE, flat_shape(0.3 * a, 0.02, ON_TOP))]),
                Some(terrain_world(tile(a, 0.0))),
            );
            let points = [([0.0, 0.02, 0.0], ON_TOP)];
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_winners(&format!("before, {look:?}"), &shot, &points);
            scene.set_override(Some(ShapeOverride {
                target: OverrideTarget::Placement(0),
                shape: 0x0105,
                ir: flat_shape(a, 0.08, NEW),
                stream: None,
            }));
            assert!(scene.active_override().is_some(), "the override is set");
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_winners(&format!("swapped, {look:?}"), &shot, &points);
            assert_winners(
                &format!("swapped, {look:?}"),
                &shot,
                &[([0.7 * a, 0.0, 0.0], NEW)],
            );
        }
    });
}

/// A view-facing prop's replacement paints its flat faces over the ground, near and at 2 km
/// in every look.
#[test]
fn a_view_facing_props_flat_replacement_wins_over_the_terrain_near_and_far() {
    common::gpu_test(|| {
        for ((label, d), look) in RANGES.into_iter().flat_map(|r| LOOKS.map(|l| (r, l))) {
            let a = 0.05 * d;
            let mut world = terrain_world(tile(a, 0.0));
            world.view_facing = vec![FacingProp {
                shape: SHAPE,
                position: [3.0 * a, 0.0, 0.0],
                node: GateNode::ROOT,
                reach: None,
            }];
            let eye = d * std::f32::consts::FRAC_1_SQRT_2;
            let mut scene = FilmScene::new(
                film([0.0, eye, eye], Vec::new()),
                HashMap::from([(SHAPE, square(3.0, OLD, true))]),
                Some(world),
            );
            // In front of where the upright original stands, so it hides neither probe.
            let probes = [[3.0 * a, 0.0, 0.25 * a], [3.3 * a, 0.0, 0.25 * a]];
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_winners(
                &format!("before, {label}, {look:?}"),
                &shot,
                &probes.map(|p| (p, TERRAIN)),
            );
            scene.set_override(Some(ShapeOverride {
                target: OverrideTarget::ViewFacing(0),
                shape: SHAPE,
                ir: flat_shape(0.5 * a, 0.0, NEW),
                stream: None,
            }));
            assert!(scene.active_override().is_some(), "the override is set");
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_winners(
                &format!("swapped, {label}, {look:?}"),
                &shot,
                &probes.map(|p| (p, NEW)),
            );
            assert_winners(
                &format!("swapped, {label}, {look:?}"),
                &shot,
                &[([0.0, 0.0, 0.0], TILE), ([5.0 * a, 0.0, 0.0], TERRAIN)],
            );
        }
    });
}

/// The palette index of the stand-in's faces.
const FAR: u8 = 90;
/// The shape drawn instead of [`SHAPE`] from further off.
const STAND_IN: u16 = 0x3E05;
/// Eye distances either side of the switch from [`SHAPE`] to [`STAND_IN`].
const NEAR_Z: f32 = 48.0;
const FAR_Z: f32 = 56.0;

/// A world placing [`SHAPE`] and [`STAND_IN`] at the origin, behind opposite level-of-detail
/// gates, both squares of one size.
fn near_and_stand_in() -> FilmScene {
    // SP_1NODE at the origin over its leaf. A pointer is twice the word.
    let words = [0, 2, i32::from(STAND_IN), 60, 25, 12, 10, i32::from(SHAPE)];
    let scenery: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let inputs = WorldInputs {
        anchors: &[],
        map: None,
        scenery: Some(scenery.as_slice().into()),
        view_eyes: &[],
        max_zoom: 1.0,
        lod_spans: &LodSpan::path(&[[0.0, 6.0, 48.0]], 1, 0.804),
        scenery_detail: 1,
        anchored_shapes: &HashMap::new(),
        open_hills: &[],
        light: ShadeLight::default(),
    };
    let shapes = HashMap::from([
        (SHAPE, square(3.0, OLD, false)),
        (STAND_IN, square(3.0, FAR, false)),
    ]);
    let world = build_world(&inputs, &shapes).expect("the synthetic world builds");
    assert_eq!(world.props_placed, 2, "the shape and its stand-in");
    FilmScene::new(camera(Vec::new()), shapes, Some(world)).drawn_only()
}

/// The frame of `scene` seen from `z` metres off the placements.
fn seen_from(scene: &FilmScene, z: f32) -> SceneFrame {
    let mut frame = scene.frame(0.0);
    frame.view.eye[2] = z;
    frame
}

/// Swaps the placement `object` names, of `shape`, for the smaller square.
fn swap(scene: &mut FilmScene, test: &mut TestRenderer, object: PickedObject, shape: u16) {
    let PickedObject::Placement(index) = object else {
        panic!("a placement, got {object:?}");
    };
    let record = test.renderer.placement_record(index).expect("a record");
    scene.set_override(Some(ShapeOverride {
        target: OverrideTarget::Placement(record),
        shape,
        ir: square(2.0, NEW, false),
        stream: None,
    }));
    assert!(scene.active_override().is_some(), "the override is set");
    test.renderer.set_override(scene);
}

fn unswap(scene: &mut FilmScene, test: &mut TestRenderer) {
    scene.set_override(None);
    test.renderer.set_override(scene);
}

#[expect(clippy::cast_precision_loss, reason = "a test page's size")]
fn rect_of(test: &TestRenderer, page: &RenderedPage, object: PickedObject) -> Option<[f32; 4]> {
    test.renderer
        .pick_rect(object, page.width() as f32, page.height() as f32)
}

#[test]
fn a_pick_finds_the_level_of_detail_drawn() {
    common::gpu_test(|| {
        let mut scene = near_and_stand_in();
        let Some(mut test) = open(&scene) else {
            return;
        };
        for (z, shape, colour) in [(NEAR_Z, SHAPE, OLD), (FAR_Z, STAND_IN, FAR)] {
            let frame = seen_from(&scene, z);
            let before = test.draw(&frame);
            let middle = centre(&frame, &before, 0.0);
            assert_eq!(before.indices()[middle], colour, "eye at {z}");
            let picked = pick_at(&test, &frame, &before, 0.0);
            assert_eq!(picked.shape, shape, "eye at {z}");

            swap(&mut scene, &mut test, picked.object, shape);
            let swapped = seen_from(&scene, z);
            let after = test.draw(&swapped);
            assert_eq!(after.indices()[middle], NEW, "eye at {z}: the page differs");
            let again = pick_at(&test, &swapped, &after, 0.0);
            assert_eq!(
                (again.object, again.shape, again.rect),
                (picked.object, shape, picked.rect),
                "eye at {z}"
            );

            unswap(&mut scene, &mut test);
            let reverted = test.draw(&seen_from(&scene, z));
            assert_eq!(reverted, before, "eye at {z}: revert gives the first page");
        }
    });
}

#[test]
fn a_swap_waits_while_the_other_level_draws() {
    common::gpu_test(|| {
        let mut scene = near_and_stand_in();
        let Some(mut test) = open(&scene) else {
            return;
        };
        let far = seen_from(&scene, FAR_Z);
        let far_before = test.draw(&far);
        let middle_far = centre(&far, &far_before, 0.0);
        assert_eq!(far_before.indices()[middle_far], FAR);
        let near = seen_from(&scene, NEAR_Z);
        let before = test.draw(&near);
        let middle = centre(&near, &before, 0.0);
        assert_eq!(before.indices()[middle], OLD);
        let picked = pick_at(&test, &near, &before, 0.0);
        assert_eq!(picked.shape, SHAPE);
        swap(&mut scene, &mut test, picked.object, SHAPE);

        // The replacement is part of the frame, so take both frames again.
        let (near, far) = (seen_from(&scene, NEAR_Z), seen_from(&scene, FAR_Z));
        let page = test.draw(&far);
        assert_eq!(page, far_before, "the stand-in draws as before");
        assert_eq!(rect_of(&test, &page, picked.object), None);
        assert_eq!(pick_at(&test, &far, &page, 0.0).shape, STAND_IN);

        let page = test.draw(&near);
        assert_eq!(page.indices()[middle], NEW);
        assert!(rect_of(&test, &page, picked.object).is_some());
        let again = pick_at(&test, &near, &page, 0.0);
        assert_eq!((again.object, again.shape), (picked.object, SHAPE));

        unswap(&mut scene, &mut test);
        let reverted = test.draw(&seen_from(&scene, NEAR_Z));
        assert_eq!(reverted, before, "revert gives the first page");
    });
}

#[test]
fn labels_list_only_the_level_drawn() {
    common::gpu_test(|| {
        let scene = with_font(near_and_stand_in(), true);
        let Some(mut test) = common::gpu_or_skip_offscreen(
            &scene,
            Offscreen::default(),
            RenderOptions {
                look: Look::Diagnostic,
                labels: true,
                ..RenderOptions::default()
            },
        ) else {
            return;
        };
        for (z, shape) in [(NEAR_Z, SHAPE), (FAR_Z, STAND_IN)] {
            let frame = seen_from(&scene, z);
            let page = test.draw(&frame);
            assert_eq!(
                pick_at(&test, &frame, &page, 0.0).shape,
                shape,
                "eye at {z}"
            );
        }
    });
}
