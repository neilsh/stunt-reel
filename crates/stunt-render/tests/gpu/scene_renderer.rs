//! Verifies the scene renderer through the Renderer entry point: per-draw matrices,
//! state-mask visibility, and the world draw, all read from `RenderedPage`.
//!
//! Skips when no GPU adapter is available, like the other render tests (see common); fails
//! instead of skipping under `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;

use std::collections::HashMap;
use std::time::Duration;

use stunt_core::contracts::palette::PaletteControls;
use stunt_core::contracts::{
    ActorTransform, CameraTransform, NodeKind, SCENERY_PROP, SCENERY_TERRAIN, ShapeExtent,
    SodModelIr, SodVertex, TrajectoryRecord, VERTEX_FLAG_LINE, VERTEX_FLAG_LINE_END,
    VERTEX_FLAG_LINE_SIDE, VisibilityCondition,
};
use stunt_core::flm::{FilmTimeline, SliceKeyframe};
use stunt_core::scene::{FilmScene, ViewCamera};
use stunt_core::world::{
    FacingProp, GROUND_NODE, GateNode, PlacementRecords, PropRun, TerrainSurface, World,
};
use stunt_render::{
    CameraController, LAYER_FIRST_ACTOR, LAYER_NONE, Look, ModernEffects, Offscreen, RenderOptions,
};

const SHAPE_ID: u16 = 7;
const CLEAR_INDEX: u8 = 180;

/// A 2 m wide triangle in the XY plane, visible only where visibility allows.
#[expect(
    clippy::indexing_slicing,
    reason = "test helper outside #[test]: an out-of-range index is the assertion failure"
)]
fn triangle(name: &str, visibility: VisibilityCondition) -> SodModelIr {
    let vertex = |x: f32, y: f32| SodVertex {
        position: [x, y, 0.0],
        normal: [0.0, 0.0, 1.0],
        palette_index: 40,
        flags: 4,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let mut ir = SodModelIr::new(name);
    ir.vertices = vec![vertex(-1.0, -1.0), vertex(1.0, -1.0), vertex(0.0, 1.0)];
    // Clockwise, like the SOD models: the pipeline culls back faces with FrontFace::Cw.
    ir.indices = vec![0, 2, 1];
    ir.allocate_node(
        "TRI",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        visibility,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 3,
            index_offset: 0,
            index_count: 3,
            is_decal: false,
        },
    );
    ir.root_nodes = vec![ir.nodes[0].id];
    ir
}

/// An unrotated actor of the test shape at `x` on the X axis, casting no shadow.
fn actor_at(x: f32, state_mask: u16) -> ActorTransform {
    ActorTransform {
        actor_id: 0,
        model_name: "TRI".to_string(),
        shape_id: SHAPE_ID,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [x, 0.0, 0.0],
        state_mask,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    }
}

fn timeline(actors: Vec<ActorTransform>) -> FilmTimeline {
    timeline_with_palette(actors, PaletteControls::default())
}

fn timeline_with_palette(actors: Vec<ActorTransform>, palette: PaletteControls) -> FilmTimeline {
    let record = TrajectoryRecord {
        tick: 0,
        camera: CameraTransform {
            eye: [0.0, 0.0, 8.0],
            target: [0.0, 0.0, 0.0],
            fov_degrees: 45.0,
            roll_radians: 0.0,
            cut_from_previous: false,
            ..Default::default()
        },
        actors,
        audio_cues: Vec::new(),
        palette,
        bank: Default::default(),
    };
    FilmTimeline::new(
        vec![SliceKeyframe {
            record,
            tick: 0,
            tick_duration: 1,
        }],
        Vec::new(),
    )
}

fn scene(actors: Vec<ActorTransform>, visibility: VisibilityCondition) -> FilmScene {
    let shapes = HashMap::from([(SHAPE_ID, triangle("TRI", visibility))]);
    FilmScene::new(timeline(actors), shapes, None)
}

/// Renders tick 0 and returns (width, height, per-pixel "covered by geometry" flags).
fn render(scene: &FilmScene) -> Option<(usize, usize, Vec<bool>)> {
    let mut test = common::gpu_or_skip(scene)?;
    let page = test.draw(&scene.frame(0.0));
    let (w, h) = (page.width() as usize, page.height() as usize);
    // The sky paints every uncovered pixel, so geometry is told apart by its layer.
    let drawn = page
        .layers()
        .iter()
        .map(|&layer| layer != LAYER_NONE)
        .collect();
    Some((w, h, drawn))
}

#[expect(
    clippy::indexing_slicing,
    reason = "test helper outside #[test]: an out-of-range index is the assertion failure"
)]
fn drawn_in_columns(drawn: &[bool], w: usize, h: usize, cols: std::ops::Range<usize>) -> usize {
    (0..h)
        .flat_map(|y| cols.clone().map(move |x| (x, y)))
        .filter(|&(x, y)| drawn[y * w + x])
        .count()
}

#[test]
fn two_actors_sharing_a_shape_both_render_at_their_own_matrix() {
    common::gpu_test(|| {
        let scene = scene(
            vec![actor_at(-2.5, 0), actor_at(2.5, 0)],
            VisibilityCondition::Always,
        );
        let Some((w, h, drawn)) = render(&scene) else {
            return;
        };
        let left = drawn_in_columns(&drawn, w, h, 0..w * 2 / 5);
        let middle = drawn_in_columns(&drawn, w, h, w * 2 / 5..w * 3 / 5);
        let right = drawn_in_columns(&drawn, w, h, w * 3 / 5..w);
        assert!(left > 100, "left actor missing: {left}");
        assert!(right > 100, "right actor missing: {right}");
        assert_eq!(middle, 0, "nothing should be drawn between the actors");
        // Same shape, mirrored placement: equal coverage.
        assert!(left.abs_diff(right) <= left / 20 + 4, "{left} vs {right}");
    });
}

/// A `FacesEye` gate draws its mesh with the normal toward the eye and hides it when reversed.
#[test]
fn facing_gate_draws_only_while_its_face_points_at_the_eye() {
    common::gpu_test(|| {
        // The eye is at +Z 8 m and the actor at the origin, so a +Z normal faces it.
        let gate = |z: f32| VisibilityCondition::FacesEye {
            point: [0.0, 0.0, 0.0],
            normal: [0.0, 0.0, z],
            replay: None,
        };
        let Some((w, h, toward)) = render(&scene(vec![actor_at(0.0, 0)], gate(1.0))) else {
            return;
        };
        assert!(drawn_in_columns(&toward, w, h, 0..w) > 100);
        let Some((w, h, away)) = render(&scene(vec![actor_at(0.0, 0)], gate(-1.0))) else {
            return;
        };
        assert_eq!(drawn_in_columns(&away, w, h, 0..w), 0);
    });
}

/// A camera override tests facing gates against its own eye, not the film's.
#[test]
fn facing_gate_follows_the_override_cameras_eye() {
    common::gpu_test(|| {
        // The gate's plane is at z = 4: the film eye (z = 8) is in front of it, an override eye
        // at z = 2 behind it, while both still see the triangle's front face.
        let gate = VisibilityCondition::FacesEye {
            point: [0.0, 0.0, 4.0],
            normal: [0.0, 0.0, 1.0],
            replay: None,
        };
        let scene = scene(vec![actor_at(0.0, 0)], gate);
        let Some(mut test) = common::gpu_or_skip(&scene) else {
            return;
        };
        let frame = scene.frame(0.0);
        let drawn = |page: &stunt_render::RenderedPage| {
            page.layers()
                .iter()
                .filter(|&&layer| layer != LAYER_NONE)
                .count()
        };
        assert!(
            drawn(&test.draw(&frame)) > 100,
            "the film eye opens the gate"
        );
        let mut camera = CameraController::default();
        camera.set_authored_transform(ViewCamera {
            eye: [0.0, 0.0, 2.0],
            target: [0.0, 0.0, 0.0],
            fov_degrees: 45.0,
            roll_radians: 0.0,
            view_matrix: None,
        });
        assert_eq!(
            drawn(&test.draw_with(&frame, Some(&camera))),
            0,
            "the override eye closes it"
        );
    });
}

#[test]
fn state_mask_that_hides_geometry_draws_nothing() {
    common::gpu_test(|| {
        let gated = VisibilityCondition::ActorState {
            mask: 1,
            expected: 1,
        };
        let hidden = scene(vec![actor_at(0.0, 0)], gated);
        let Some((w, h, drawn)) = render(&hidden) else {
            return;
        };
        assert_eq!(drawn_in_columns(&drawn, w, h, 0..w), 0);

        let shown = scene(vec![actor_at(0.0, 1)], gated);
        let (w, h, drawn) = render(&shown).expect("adapter was available");
        assert!(drawn_in_columns(&drawn, w, h, 0..w) > 100);
    });
}

/// A `SIF_SHADOW` actor 3 m up draws its shape again on `y = 0` in palette index 0, with its
/// own layer, outline included, whichever way its face is wound; an actor without the flag
/// draws no shadow, and the view slot draws the same shadow without its shape.
#[test]
fn a_shadow_casting_actor_draws_its_flattened_shape_in_index_0() {
    common::gpu_test(|| {
        // A 2 m floor triangle in the XZ plane, in both windings: one faces up, one down.
        let floor = |indices: Vec<u32>| {
            let mut ir = triangle("FLOOR", VisibilityCondition::Always);
            for (vertex, [x, z]) in
                ir.vertices
                    .iter_mut()
                    .zip([[-1.0, 1.0], [1.0, 1.0], [0.0, -1.0]])
            {
                vertex.position = [x, 0.0, z];
                vertex.normal = [0.0, 1.0, 0.0];
            }
            ir.indices = indices;
            ir
        };
        // The actor's layer's pixels in index 0 (its shadow) and in any other index.
        let pixels_from =
            |eye: [f32; 3], target: [f32; 3], indices: Vec<u32>, casts_shadow: bool, view: bool| {
                let actor = ActorTransform {
                    position_meters: [0.0, 3.0, 0.0],
                    casts_shadow,
                    view,
                    ..actor_at(0.0, 0)
                };
                // Looking down at 45 degrees, so the actor and its shadow land on different rows.
                let record = TrajectoryRecord {
                    tick: 0,
                    camera: CameraTransform {
                        eye,
                        target,
                        fov_degrees: 45.0,
                        ..Default::default()
                    },
                    actors: vec![actor],
                    audio_cues: Vec::new(),
                    palette: PaletteControls::default(),
                    bank: Default::default(),
                };
                let timeline = FilmTimeline::new(
                    vec![SliceKeyframe {
                        record,
                        tick: 0,
                        tick_duration: 1,
                    }],
                    Vec::new(),
                );
                let shapes = HashMap::from([(SHAPE_ID, floor(indices))]);
                let scene = FilmScene::new(timeline, shapes, None);
                let mut test = common::gpu_or_skip(&scene)?;
                let page = test.draw(&scene.frame(0.0));
                let mut counts = (0, 0);
                for (&index, &layer) in page.indices().iter().zip(page.layers()) {
                    if layer != LAYER_FIRST_ACTOR {
                        continue;
                    }
                    if index == 0 {
                        counts.0 += 1;
                    } else {
                        counts.1 += 1;
                    }
                }
                Some(counts)
            };
        let pixels = |indices: Vec<u32>, casts_shadow: bool, view: bool| {
            pixels_from(
                [0.0, 10.0, 10.0],
                [0.0, 0.0, 0.0],
                indices,
                casts_shadow,
                view,
            )
        };
        // The view slot is the camera: the eye sits at the actor, inside its model, looking
        // steeply down so that the ground point straight below stays in view. Its distance is
        // about 0, so the shape's LOD and view gates run there; the shadow still shows.
        let eye = [0.0, 3.0, 0.0];
        for indices in [vec![0, 1, 2], vec![0, 2, 1]] {
            let Some((shadow, body)) =
                pixels_from(eye, [0.0, 0.0, -0.5], indices.clone(), true, true)
            else {
                return;
            };
            assert!(
                shadow > 100 && body == 0,
                "eye at slot {indices:?}: {shadow} {body}"
            );
        }
        let mut shadows = Vec::new();
        for indices in [vec![0, 1, 2], vec![0, 2, 1]] {
            let Some((shadow, _)) = pixels(indices.clone(), true, false) else {
                return;
            };
            assert!(shadow > 100, "winding {indices:?}: shadow {shadow}");
            shadows.push(shadow);
            assert_eq!(pixels(indices.clone(), false, false).map(|p| p.0), Some(0));
            // With no body over it, the view slot's shadow shows at least as many pixels.
            let (view_shadow, view_body) = pixels(indices, true, true).expect("adapter");
            assert!(
                view_shadow >= shadow && view_body == 0,
                "{view_shadow} {view_body}"
            );
        }
        // The shadow pipeline culls no face, so neither winding's outline is culled (#717).
        assert_eq!(
            shadows[0], shadows[1],
            "both windings' shadows, outlines included"
        );
    });
}

/// An `OP_PERFDISK` disc draws on the actor's body and is skipped in its ground shadow,
/// while non-disc triangles on the same shape still cast their shadow
/// (`0xA045`, `research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc`).
#[test]
fn a_shadow_casting_actor_skips_its_perfdisk_discs_in_the_shadow() {
    use stunt_core::sod::{
        DecodeMode, OP_COLOR, OP_ID, OP_PERFDISK, OP_RETURN, OP_VECTORS, decode_sod,
    };

    common::gpu_test(|| {
        // Horizontal 2 m disc at y = 0 in palette index 45, scale 1.0 (centre reg 1, axis reg 2).
        let words = [
            OP_ID,
            100,
            0,
            0,
            0,
            OP_VECTORS,
            2,
            12,
            0,
            0,
            0,
            0,
            10,
            0,
            OP_COLOR,
            45,
            OP_PERFDISK,
            12,
            2,
            24,
            OP_RETURN,
        ];
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let disc = decode_sod(&bytes, "DISC", None, DecodeMode::Strict).expect("decode disc");
        let mut floor = triangle("FLOOR", VisibilityCondition::Always);
        for (vertex, [x, z]) in
            floor
                .vertices
                .iter_mut()
                .zip([[-1.0, 1.0], [1.0, 1.0], [0.0, -1.0]])
        {
            vertex.position = [x, 0.0, z];
            vertex.normal = [0.0, 1.0, 0.0];
        }
        // Combined shape: the floor triangle at y = 0 plus the disc lifted slightly above y = 0
        // so both draw on the body while only the floor casts a shadow.
        let mut combined = floor.clone();
        let base_verts = u32::try_from(combined.vertices.len()).expect("small vertex count");
        let base_indices = u32::try_from(combined.indices.len()).expect("small index count");
        combined
            .vertices
            .extend(disc.vertices.iter().map(|v| SodVertex {
                position: [v.position[0], v.position[1] + 0.2, v.position[2]],
                ..*v
            }));
        combined
            .indices
            .extend(disc.indices.iter().map(|&i| i + base_verts));
        combined.allocate_node(
            "DISC",
            None,
            glam::Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: base_verts,
                vertex_count: u32::try_from(disc.vertices.len()).expect("small vertex count"),
                index_offset: base_indices,
                index_count: u32::try_from(disc.indices.len()).expect("small index count"),
                is_decal: false,
            },
        );
        let disc_node = combined.nodes.last().expect("disc node").id;
        combined.root_nodes.push(disc_node);

        let counts_for = |shape: SodModelIr| {
            let actor = ActorTransform {
                position_meters: [0.0, 3.0, 0.0],
                casts_shadow: true,
                ..actor_at(0.0, 0)
            };
            let record = TrajectoryRecord {
                tick: 0,
                camera: CameraTransform {
                    eye: [0.0, 10.0, 10.0],
                    target: [0.0, 0.0, 0.0],
                    fov_degrees: 45.0,
                    ..Default::default()
                },
                actors: vec![actor],
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: Default::default(),
            };
            let timeline = FilmTimeline::new(
                vec![SliceKeyframe {
                    record,
                    tick: 0,
                    tick_duration: 1,
                }],
                Vec::new(),
            );
            let shapes = HashMap::from([(SHAPE_ID, shape)]);
            let scene = FilmScene::new(timeline, shapes, None);
            let mut test = common::gpu_or_skip(&scene)?;
            let page = test.draw(&scene.frame(0.0));
            let (mut shadow, mut body, mut disc_body) = (0usize, 0usize, 0usize);
            for (&index, &layer) in page.indices().iter().zip(page.layers()) {
                if layer != LAYER_FIRST_ACTOR {
                    continue;
                }
                if index == 0 {
                    shadow += 1;
                } else {
                    body += 1;
                    if index == 45 {
                        disc_body += 1;
                    }
                }
            }
            Some((shadow, body, disc_body))
        };

        let Some((disc_shadow, disc_only_body, _)) = counts_for(disc) else {
            return;
        };
        assert!(disc_only_body > 100, "disc draws on body: {disc_only_body}");
        assert_eq!(disc_shadow, 0, "disc alone casts no shadow: {disc_shadow}");

        let (floor_shadow, floor_body, _) = counts_for(floor).expect("adapter");
        let (combined_shadow, combined_body, combined_disc_body) =
            counts_for(combined).expect("adapter");
        assert!(floor_shadow > 100);
        assert!(combined_disc_body > 100 && combined_body > floor_body);
        assert_eq!(
            combined_shadow, floor_shadow,
            "adding a disc leaves the triangle's shadow pixel count unchanged"
        );
    });
}

/// An actor's body is left out while the eye that draws is in its shape's `hide_inside` box,
/// whatever eye the frame was sampled from; its flat shadow stays.
#[test]
fn an_actor_is_left_out_only_while_the_drawing_eye_is_in_its_box() {
    common::gpu_test(|| {
        let near = [[-1.0, -1.0, 5.0], [1.0, 1.0, 10.0]];
        let far = [[-1.0, -1.0, 15.0], [1.0, 1.0, 25.0]];
        // The film's eye is at z = 8, the free camera's at z = 20.
        let mut free = CameraController::default();
        free.set_authored_transform(ViewCamera {
            eye: [0.0, 0.0, 20.0],
            target: [0.0, 0.0, 0.0],
            ..ViewCamera::default()
        });
        let body = |hide_inside, camera: Option<&CameraController>| {
            let mut shape = triangle("TRI", VisibilityCondition::Always);
            shape.hide_inside = hide_inside;
            let shapes = HashMap::from([(SHAPE_ID, shape)]);
            let scene = FilmScene::new(timeline(vec![actor_at(0.0, 0)]), shapes, None);
            let mut test = common::gpu_or_skip(&scene)?;
            let page = test.draw_with(&scene.frame(0.0), camera);
            let drawn = page.layers().iter().filter(|&&l| l != LAYER_NONE);
            Some(drawn.count())
        };
        let Some(unlisted) = body(None, None) else {
            return;
        };
        assert!(unlisted > 100, "no box: {unlisted}");
        assert_eq!(body(Some(near), None), Some(0), "the film's eye is inside");
        assert_eq!(body(Some(far), None), Some(unlisted), "and here outside");
        let outside = body(Some(near), Some(&free)).expect("adapter");
        assert!(outside > 10, "the free camera is outside: {outside}");
        assert_eq!(body(Some(far), Some(&free)), Some(0), "and here inside");
    });
}

/// An actor left out for the eye in its box keeps its flat shadow.
#[test]
fn an_actor_left_out_for_the_eye_inside_keeps_its_flat_shadow() {
    common::gpu_test(|| {
        let counts = |hide_inside| {
            let mut floor = triangle("FLOOR", VisibilityCondition::Always);
            for (v, [x, z]) in floor
                .vertices
                .iter_mut()
                .zip([[-3.0, 0.0], [3.0, 0.0], [0.0, -6.0]])
            {
                v.position = [x, 0.0, z];
                v.normal = [0.0, 1.0, 0.0];
            }
            floor.indices = vec![0, 1, 2, 0, 2, 1];
            if let Some(NodeKind::Mesh { index_count, .. }) =
                floor.nodes.first_mut().map(|n| &mut n.kind)
            {
                *index_count = 6;
            }
            floor.hide_inside = hide_inside;
            let mut actor = actor_at(0.0, 0);
            actor.casts_shadow = true;
            actor.position_meters = [0.0, 3.0, 0.0];
            let above = common::still_timeline(CameraTransform {
                eye: [0.0, 10.0, 10.0],
                target: [0.0, 0.0, 0.0],
                fov_degrees: 45.0,
                ..Default::default()
            });
            let mut slice = above.slices().first().cloned()?;
            slice.record.actors = vec![actor];
            let film = FilmTimeline::new(vec![slice], Vec::new());
            let shapes = HashMap::from([(SHAPE_ID, floor)]);
            let scene = FilmScene::new(film, shapes, None);
            let mut test = common::gpu_or_skip(&scene)?;
            let page = test.draw(&scene.frame(0.0));
            let of = |shadow: bool| {
                page.indices()
                    .iter()
                    .zip(page.layers())
                    .filter(|&(&index, &layer)| {
                        layer == LAYER_FIRST_ACTOR && (index == 0) == shadow
                    })
                    .count()
            };
            Some((of(true), of(false)))
        };
        let Some((_, drawn)) = counts(None) else {
            return;
        };
        assert!(drawn > 100, "the body draws: {drawn}");
        let (shadow, body) = counts(Some([[-20.0; 3], [20.0; 3]])).expect("adapter");
        assert_eq!(body, 0, "the body is left out");
        assert!(shadow > 100, "its shadow stays: {shadow}");
    });
}

/// A scene with a world draws it even with no actors.
#[test]
fn world_is_drawn_when_present() {
    common::gpu_test(|| {
        let mut ir = triangle("WORLD_BASE", VisibilityCondition::Always);
        // World vertices carry their scenery class; the layer plane reads it.
        for vertex in &mut ir.vertices {
            vertex.scenery_class = SCENERY_TERRAIN;
        }
        let world = World {
            face_replays: stunt_core::world::WorldFaceReplays::default(),
            terrain_runs: Vec::new(),
            ground_order: stunt_core::world::GroundOrder::default(),
            unbaked: stunt_core::world::UnbakedProps::default(),
            ir,
            terrain_patches: 0,
            props_placed: 0,
            bounds: ShapeExtent {
                min: [-1.0, -1.0, 0.0],
                max: [1.0, 1.0, 0.0],
                radius: 1.0,
            },
            scenery_stop: None,
            terrain: TerrainSurface::default(),
            tap_failures: Vec::new(),
            view_facing: Vec::new(),
            gate_nodes: Vec::new(),
            prop_runs: Vec::new(),
            placements: PlacementRecords::default(),
        };
        let scene = FilmScene::new(timeline(Vec::new()), HashMap::new(), Some(world));
        let Some((w, h, drawn)) = render(&scene) else {
            return;
        };
        assert!(drawn_in_columns(&drawn, w, h, w / 3..w * 2 / 3) > 100);
    });
}

/// The open's world planning time is zero without a world and positive with one.
#[test]
fn upload_times_charge_the_world_only_when_there_is_one() {
    common::gpu_test(|| {
        let no_world = scene(Vec::new(), VisibilityCondition::Always);
        let Some(test) = common::gpu_or_skip(&no_world) else {
            return;
        };
        assert_eq!(test.renderer.upload_times().world, Duration::ZERO);

        let world = FilmScene::new(
            timeline(Vec::new()),
            HashMap::new(),
            Some(world_of(triangle(
                "WORLD_BASE",
                VisibilityCondition::Always,
            ))),
        );
        let Some(test) = common::gpu_or_skip(&world) else {
            return;
        };
        assert!(test.renderer.upload_times().world > Duration::ZERO);
    });
}

/// A world holding `ir` alone.
pub(crate) fn world_of(ir: SodModelIr) -> World {
    World {
        face_replays: stunt_core::world::WorldFaceReplays::default(),
        terrain_runs: Vec::new(),
        ground_order: stunt_core::world::GroundOrder::default(),
        unbaked: stunt_core::world::UnbakedProps::default(),
        ir,
        terrain_patches: 0,
        props_placed: 0,
        bounds: ShapeExtent {
            min: [-1.0, -1.0, 0.0],
            max: [1.0, 1.0, 0.0],
            radius: 1.0,
        },
        scenery_stop: None,
        terrain: TerrainSurface::default(),
        tap_failures: Vec::new(),
        view_facing: Vec::new(),
        gate_nodes: Vec::new(),
        prop_runs: Vec::new(),
        placements: PlacementRecords::default(),
    }
}

/// A view-facing prop whose box crosses the top of the view still draws the part inside it,
/// so the frustum cull keeps it, and one wholly above the view draws nothing.
#[test]
fn a_view_facing_prop_crossing_the_view_edge_still_draws() {
    common::gpu_test(|| {
        // The 45-degree lens at 8 m sees 3.31 m either side of the axis vertically; the
        // triangle spans 2 m about its origin.
        let drawn_rows = |y: f32| {
            let mut world = world_of(SodModelIr::new("EMPTY"));
            world.view_facing = vec![FacingProp {
                shape: SHAPE_ID,
                position: [0.0, y, 0.0],
                node: GateNode::ROOT,
                reach: None,
            }];
            // The camera looks along -Z, so the prop turns a half turn to face it: wound the
            // other way, the triangle faces the eye.
            let mut tri = triangle("TRI", VisibilityCondition::Always);
            tri.indices.reverse();
            let shapes = HashMap::from([(SHAPE_ID, tri)]);
            let scene = FilmScene::new(timeline(Vec::new()), shapes, Some(world));
            let (w, h, drawn) = render(&scene)?;
            let rows: Vec<usize> = (0..w * h).filter(|&n| drawn[n]).map(|n| n / w).collect();
            Some((h, rows))
        };
        let Some((h, crossing)) = drawn_rows(4.0) else {
            return;
        };
        assert!(!crossing.is_empty(), "the crossing prop drew nothing");
        // Its base, inside the view, lands at the top.
        assert!(crossing.iter().all(|&row| row < h / 4), "{crossing:?}");
        let (_, above) = drawn_rows(6.0).expect("adapter");
        assert!(above.is_empty(), "{above:?}");
    });
}

/// A world prop's pixels carry the shape word of the prop run holding its vertices, and
/// nothing else carries one: a prop whose vertices no run holds, a terrain triangle and the
/// sky have no shape word.
#[test]
fn a_world_props_run_reaches_the_shape_plane() {
    common::gpu_test(|| {
        // Two triangles of scenery class `class` side by side; a run of shape 40 holds the
        // left one's vertices.
        let shapes_of = |class: u8| {
            let mut ir = triangle("WORLD_BASE", VisibilityCondition::Always);
            let one = ir.vertices.clone();
            let shifted = |dx: f32| {
                one.iter().map(move |v| SodVertex {
                    position: [v.position[0] + dx, v.position[1], v.position[2]],
                    scenery_class: class,
                    ..*v
                })
            };
            ir.vertices = shifted(-1.1).chain(shifted(1.1)).collect();
            ir.indices = vec![0, 2, 1, 3, 5, 4];
            ir.nodes[0].kind = NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 6,
                index_offset: 0,
                index_count: 6,
                is_decal: false,
            };
            let mut world = world_of(ir);
            world.prop_runs = vec![PropRun {
                first: 0,
                end: 3,
                shape: 40,
                authored: false,
            }];
            let scene = FilmScene::new(timeline(Vec::new()), HashMap::new(), Some(world));
            let mut test = common::gpu_or_skip(&scene)?;
            let page = test.draw(&scene.frame(0.0));
            let w = page.width() as usize;
            // The shape words of the drawn pixels left and right of the middle, and all words.
            let (mut left, mut right) = (Vec::new(), Vec::new());
            for (n, (&layer, &word)) in page.layers().iter().zip(page.shapes()).enumerate() {
                if layer != LAYER_NONE {
                    if n % w < w / 2 { &mut left } else { &mut right }.push(word);
                }
            }
            Some((left, right, page.shapes().to_vec()))
        };
        let Some((left, right, all)) = shapes_of(SCENERY_PROP) else {
            return;
        };
        assert!(
            left.len() > 50 && right.len() > 50,
            "{} {}",
            left.len(),
            right.len()
        );
        assert!(left.iter().all(|&word| word == 41), "{left:?}");
        assert!(right.iter().all(|&word| word == 0), "{right:?}");
        // Every pixel the left triangle leaves uncovered has no shape word.
        assert_eq!(all.iter().filter(|&&word| word != 0).count(), left.len());
        let (left, right, _) = shapes_of(SCENERY_TERRAIN).expect("adapter");
        assert!(left.iter().chain(&right).all(|&word| word == 0));
    });
}

/// Rows a world sliver of scenery class `class` draws, and the view's rows: a 2 m tall
/// triangle 3 mm wide, about a tenth of a pixel at the test camera's 8 m.
#[expect(
    clippy::indexing_slicing,
    reason = "test helper outside #[test]: an out-of-range index is the assertion failure"
)]
fn sliver_rows(class: u8) -> Option<(usize, usize)> {
    let mut ir = triangle("SLIVER", VisibilityCondition::Always);
    for (vertex, [x, y]) in ir
        .vertices
        .iter_mut()
        .zip([[0.0, -1.0], [0.003, -1.0], [0.0015, 1.0]])
    {
        vertex.position = [x, y, 0.0];
        vertex.scenery_class = class;
    }
    let scene = FilmScene::new(timeline(Vec::new()), HashMap::new(), Some(world_of(ir)));
    let (w, h, drawn) = render(&scene)?;
    let rows = (0..h)
        .filter(|&y| drawn[y * w..(y + 1) * w].iter().any(|&d| d))
        .count();
    Some((rows, h))
}

/// A prop or terrain polygon of the world under a pixel wide still draws a pixel on every row
/// it spans, as `PLAYONE`'s inclusive spans do.
#[test]
fn a_world_sliver_draws_on_every_row() {
    common::gpu_test(|| {
        for class in [SCENERY_PROP, SCENERY_TERRAIN] {
            let Some((rows, h)) = sliver_rows(class) else {
                return;
            };
            // The sliver spans about 30% of the view's rows.
            assert!(rows > h / 4, "class {class} sliver drew {rows} of {h} rows");
        }
    });
}

#[test]
fn zero_brightness_frame_renders_black_including_the_clear_colour() {
    common::gpu_test(|| {
        let faded = PaletteControls {
            brightness: 0,
            ..PaletteControls::default()
        };
        let shapes = HashMap::from([(SHAPE_ID, triangle("TRI", VisibilityCondition::Always))]);
        let scene = FilmScene::new(
            timeline_with_palette(vec![actor_at(0.0, 0)], faded),
            shapes,
            None,
        );
        let frame = scene.frame(0.0);
        assert_eq!(frame.palette, faded);
        let Some(mut test) = common::gpu_or_skip_offscreen(
            &scene,
            Offscreen::default(),
            RenderOptions {
                clear_palette_index: CLEAR_INDEX,
                ..RenderOptions::default()
            },
        ) else {
            return;
        };
        let page = test.draw(&frame);
        assert!(
            page.rgba()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[..3] == [0, 0, 0])
        );
    });
}

/// A 1 km square on the ground plane at palette index `index`, wound both ways so no
/// face is culled.
fn ground_square(index: u8) -> SodModelIr {
    ground_gradient(500.0, index, index)
}

/// A square of half-side `half` on the ground plane, wound both ways so no face is culled,
/// whose palette index runs from `west` at its -X edge to `east` at its +X edge (a Gouraud
/// polygon when they differ).
#[expect(
    clippy::indexing_slicing,
    reason = "test helper outside #[test]: an out-of-range index is the assertion failure"
)]
fn ground_gradient(half: f32, west: u8, east: u8) -> SodModelIr {
    let vertex = |x: f32, z: f32, index: u8| SodVertex {
        position: [x, 0.0, z],
        normal: [0.0, 1.0, 0.0],
        palette_index: index,
        flags: 4,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let mut ir = SodModelIr::new("GROUND");
    ir.vertices = vec![
        vertex(-half, -half, west),
        vertex(half, -half, east),
        vertex(half, half, east),
        vertex(-half, half, west),
    ];
    ir.indices = vec![0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2];
    ir.allocate_node(
        "GROUND",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 4,
            index_offset: 0,
            index_count: 12,
            is_decal: false,
        },
    );
    ir.root_nodes = vec![ir.nodes[0].id];
    ir
}

/// A still film whose eye stands 3 m over `ground`, looking down 20 m ahead along -Z.
fn low_eye_scene(ground: SodModelIr) -> FilmScene {
    let record = TrajectoryRecord {
        tick: 0,
        camera: CameraTransform {
            eye: [0.0, 3.0, 0.0],
            target: [0.0, 0.0, -20.0],
            fov_degrees: 45.0,
            roll_radians: 0.0,
            cut_from_previous: false,
            ..Default::default()
        },
        actors: vec![actor_at(0.0, 0)],
        audio_cues: Vec::new(),
        palette: PaletteControls::default(),
        bank: Default::default(),
    };
    let timeline = FilmTimeline::new(
        vec![SliceKeyframe {
            record,
            tick: 0,
            tick_duration: 1,
        }],
        Vec::new(),
    );
    FilmScene::new(
        timeline,
        HashMap::from([(SHAPE_ID, common::as_decoded(ground))]),
        None,
    )
}

/// A page's width and height in pixels.
type PagePixels = (u32, u32);

/// A pixel's column, row, and the palette index drawn at it.
type IndexedPixel = (u32, u32, u8);

/// The page size and the pixel position and palette index of every pixel `scene`'s ground
/// covers on the software adapter, or `None` when there is none.
fn ground_pixels_on_software(scene: &FilmScene) -> Option<(PagePixels, Vec<IndexedPixel>)> {
    let mut test = common::gpu_or_skip_software(scene)?;
    let page = test.draw(&scene.frame(0.0));
    let width = page.width();
    let ground: Vec<IndexedPixel> = page
        .layers()
        .iter()
        .zip(page.indices())
        .enumerate()
        .filter(|&(_, (&layer, _))| layer == LAYER_FIRST_ACTOR)
        .map(|(at, (_, &index))| {
            let at = u32::try_from(at).unwrap();
            (at % width, at / width, index)
        })
        .collect();
    assert!(
        ground.len() > 10_000,
        "ground covers {} pixels",
        ground.len()
    );
    Some(((width, page.height()), ground))
}

/// A ground polygon that reaches behind a low eye and past the side planes keeps its own
/// index on every pixel. Mesa's software clipper (lavapipe, CI's adapter) can interpolate
/// the `linear` shade varying of such a polygon to NaN, which used to draw index 0
/// (`research/parity/lavapipe/lavapipe.md` section 1).
#[test]
fn a_ground_polygon_under_a_low_eye_keeps_its_index() {
    common::gpu_test(|| {
        const GROUND_INDEX: u8 = 40;
        let scene = low_eye_scene(ground_square(GROUND_INDEX));
        let Some((_, ground)) = ground_pixels_on_software(&scene) else {
            return;
        };
        let wrong = ground
            .iter()
            .filter(|(_, _, index)| *index != GROUND_INDEX)
            .count();
        assert_eq!(
            wrong,
            0,
            "{wrong} of {} ground pixels lost their index",
            ground.len()
        );
    });
}

/// Where `playone_vertex` (`mode13h.wgsl`) draws a vertex that projects to NDC `ndc` in front of
/// the eye: the centre of the Mode 13h pixel its offset from the projection centre truncates
/// to, as `PLAYONE`'s projectors do
/// (`research/playone-exe/sod-vm-spans.md#projected-points-are-truncated-toward-the-centre`), as an
/// NDC point. `half_pixel` is the camera uniform's `line_half_ndc`, so the Mode 13h grid is
/// `0.5 / half_pixel` pixels from the centre to each edge, whatever the page's size.
fn playone_pixel_ndc(ndc: [f32; 2], half_pixel: [f32; 2]) -> [f32; 2] {
    let half = [0.5 / half_pixel[0], 0.5 / half_pixel[1]];
    // Pixels from the view's top left: x grows with NDC x, y against NDC y.
    let offset = [ndc[0] * half[0], -ndc[1] * half[1]];
    let pixel = [
        half[0].floor() + offset[0].trunc() + 0.5,
        half[1].floor() + offset[1].trunc() + 0.5,
    ];
    [
        (pixel[0] - half[0]) / half[0],
        -(pixel[1] - half[1]) / half[1],
    ]
}

/// The four corners of `ground_gradient(half, west, east)`'s quad in page pixels, with the
/// palette index each carries, projected through the camera the renderer draws `scene` with.
/// A corner in front of the eye is drawn on its truncated Mode 13h pixel (`playone_pixel_ndc`);
/// the slide along its ray to the ground plane that keeps it coplanar moves nothing on screen.
/// A corner behind the eye keeps its own projection.
fn projected_ground_corners(
    scene: &FilmScene,
    page: (u32, u32),
    half: f32,
    west: u8,
    east: u8,
) -> [[f32; 3]; 4] {
    let mut controller = CameraController::default();
    controller.set_authored_transform(scene.frame(0.0).view);
    let uniform = controller.build_uniform();
    let rotation_proj = glam::Mat4::from_cols_array(&uniform.rotation_proj);
    let eye = controller.eye_position();
    [
        (-half, -half, west),
        (half, -half, east),
        (half, half, east),
        (-half, half, west),
    ]
    .map(|(x, z, index)| {
        // The vertex stage's transform: the eye's translation comes off the model matrix.
        let clip = rotation_proj * (glam::Vec3::new(x, 0.0, z) - eye).extend(1.0);
        let mut ndc = [clip.x / clip.w, clip.y / clip.w];
        if clip.w > 0.0 {
            ndc = playone_pixel_ndc(ndc, uniform.line_half_ndc);
        }
        let [u, v] = ndc;
        let [half_width, half_height] = [page.0 as f32 / 2.0, page.1 as f32 / 2.0];
        [
            (u + 1.0) * half_width,
            (1.0 - v) * half_height,
            f32::from(index),
        ]
    })
}

/// The palette index `shade`'s screen-linear interpolation gives at pixel centre `(x, y)`: the
/// affine function of pixel position through the three projected corners of the triangle that
/// covers it. The quad's two triangles, `(0, 1, 2)` and `(0, 2, 3)`, meet on the diagonal from
/// corner 0 to corner 2, so which side of that line the pixel falls on picks the triangle; that
/// assumes corner 1 is in front of the eye, as it is here, since a corner behind it would flip
/// its side.
/// `None` within one pixel of the diagonal, where either triangle's rounding may land.
fn screen_linear_index(corners: &[[f32; 3]; 4], x: f32, y: f32) -> Option<f32> {
    let (corner_0, corner_1, corner_2, corner_3) = (corners[0], corners[1], corners[2], corners[3]);
    let diagonal = [corner_2[0] - corner_0[0], corner_2[1] - corner_0[1]];
    let side =
        |p: [f32; 3]| diagonal[0] * (p[1] - corner_0[1]) - diagonal[1] * (p[0] - corner_0[0]);
    let at = side([x, y, 0.0]);
    if at.abs() < diagonal[0].hypot(diagonal[1]) {
        return None;
    }
    let triangle = if at * side(corner_1) > 0.0 {
        [corner_0, corner_1, corner_2]
    } else {
        [corner_0, corner_2, corner_3]
    };
    let [start, row, last] = triangle;
    let det =
        (row[0] - start[0]) * (last[1] - start[1]) - (row[1] - start[1]) * (last[0] - start[0]);
    let along =
        ((x - start[0]) * (last[1] - start[1]) - (y - start[1]) * (last[0] - start[0])) / det;
    let up = ((row[0] - start[0]) * (y - start[1]) - (row[1] - start[1]) * (x - start[0])) / det;
    Some(start[2] + along * (row[2] - start[2]) + up * (last[2] - start[2]))
}

/// The palette index a perspective-correct render of `ground_gradient(half, west, east)` would
/// give at pixel centre `(x, y)`: the index is linear in world X, so it is read off the ground
/// point the pixel's ray meets. The rival `PLAYONE`'s filler does not draw
/// (`research/playone-exe/terrain-shade.md` section 6), kept to show the test can tell it apart.
fn perspective_ground_index(
    scene: &FilmScene,
    page: PagePixels,
    half: f32,
    west: u8,
    east: u8,
) -> impl Fn(f32, f32) -> f32 {
    let mut controller = CameraController::default();
    controller.set_authored_transform(scene.frame(0.0).view);
    let inverse = glam::Mat4::from_cols_array(&controller.build_uniform().rotation_proj).inverse();
    let eye = controller.eye_position();
    move |x, y| {
        let ndc = glam::Vec4::new(
            x / (page.0 as f32 / 2.0) - 1.0,
            1.0 - y / (page.1 as f32 / 2.0),
            0.5,
            1.0,
        );
        let ray = inverse * ndc;
        let ray = ray.truncate() / ray.w;
        let ground_x = eye.x - eye.y * ray.x / ray.y;
        f32::from(west) + (ground_x + half) / (2.0 * half) * (f32::from(east) - f32::from(west))
    }
}

/// A Gouraud ground polygon under a low eye keeps the gradient `PLAYONE`'s filler draws: linear
/// in screen space, not perspective-correct (`research/playone-exe/terrain-shade.md` section 6).
/// The polygon reaches behind the eye and past the side planes, which is what makes Mesa's
/// clipper interpolate the `@interpolate(linear)` varying to NaN (`research/parity/lavapipe/lavapipe.md`
/// section 2), so on lavapipe the index comes from the ratio of the perspective copies of
/// `shade * w` and `w`. Every pixel more than one pixel from the quad's diagonal is compared
/// against the affine function of pixel position through the quad's projected corners, which
/// is the screen-linear value wherever the clipper cut it.
///
/// The comparison allows one index, not zero: with the slide `playone_vertex` gives the two front
/// corners, lavapipe draws some pixels one index off, which a render with the slide disabled
/// does not show; the clipper's fallback bending the gradient is a hypothesis, see the journal.
/// `ONE_OFF_GUARD` bounds how many pixels may be one index off, and
/// `MIN_APART_PIXELS` how many a perspective-correct gradient must part from the model by 3
/// indices or more, so the looser bound still rejects it. The counts and how they were made are in
/// `work/2026-11/1103_gouraud-test-allowance/journal.md`, entry 2026-11-26.
#[test]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to 0..=255 just before the cast"
)]
fn a_gouraud_ground_polygon_under_a_low_eye_keeps_its_gradient() {
    common::gpu_test(|| {
        const WEST: u8 = 40;
        const EAST: u8 = 100;
        const HALF: f32 = 60.0;
        const ONE_OFF_GUARD: usize = 4_500;
        const MIN_APART_PIXELS: usize = 40_000;
        let scene = low_eye_scene(ground_gradient(HALF, WEST, EAST));
        let Some((page, ground)) = ground_pixels_on_software(&scene) else {
            return;
        };
        let corners = projected_ground_corners(&scene, page, HALF, WEST, EAST);
        let perspective = perspective_ground_index(&scene, page, HALF, WEST, EAST);
        let mut beyond_one = Vec::new();
        let mut one_off = 0usize;
        let mut checked = 0usize;
        let mut apart = 0usize;
        for &(x, y, index) in &ground {
            let centre = (x as f32 + 0.5, y as f32 + 0.5);
            let Some(shade) = screen_linear_index(&corners, centre.0, centre.1) else {
                continue;
            };
            let expected = (shade + 0.5).floor().clamp(0.0, 255.0) as u8;
            checked += 1;
            let gap = (perspective(centre.0, centre.1) - shade.clamp(0.0, 255.0)).abs();
            apart += usize::from(gap >= 3.0);
            match index.abs_diff(expected) {
                0 => {}
                1 => one_off += 1,
                _ => beyond_one.push((x, y, expected, index, shade)),
            }
        }
        assert!(
            checked > 10_000,
            "only {checked} ground pixels were checked"
        );
        assert!(
            beyond_one.is_empty(),
            "{} of {checked} ground pixels are more than one index from screen-linear; first: {:?}",
            beyond_one.len(),
            beyond_one.get(..8).unwrap_or(&beyond_one)
        );
        assert!(
            one_off <= ONE_OFF_GUARD,
            "{one_off} of {checked} ground pixels are one index off screen-linear"
        );
        assert!(
            apart >= MIN_APART_PIXELS,
            "a perspective-correct gradient would part from the model by 3 indices at only {apart} of {checked} pixels"
        );
    });
}

// The world's flat ground: `GROUND_NODE` slices drawn first, in walk order, each over what is
// there, as `PLAYONE` paints them with no depth buffer (research/playone-exe/world-scene-ground-pass.md
// section 6.6).

const FIRST: u8 = 40;
const SECOND: u8 = 220;
const RAIL: u8 = 33;
/// `SodVertex::flags` of a flat-coloured face.
const UNSHADED: u8 = 4;

/// A still timeline whose camera stands 12 m over the ground looking 80 m ahead along -Z.
fn timeline_over_ground() -> FilmTimeline {
    let record = TrajectoryRecord {
        tick: 0,
        camera: CameraTransform {
            eye: [0.0, 12.0, 0.0],
            target: [0.0, 0.0, -80.0],
            fov_degrees: 45.0,
            roll_radians: 0.0,
            cut_from_previous: false,
            ..Default::default()
        },
        actors: Vec::new(),
        audio_cues: Vec::new(),
        palette: PaletteControls::default(),
        bank: Default::default(),
    };
    FilmTimeline::new(
        vec![SliceKeyframe {
            record,
            tick: 0,
            tick_duration: 1,
        }],
        Vec::new(),
    )
}

fn ground_vertex(x: f32, z: f32, palette_index: u8, flags: u8, class: u8) -> SodVertex {
    SodVertex {
        position: [x, 0.0, z],
        normal: [0.0, 1.0, 0.0],
        palette_index,
        flags,
        scenery_class: class,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    }
}

/// A world of an empty root and one `GROUND_NODE` child per `(vertices, indices)` part, in
/// order; each part's indices count from its own first vertex.
fn ground_world(parts: Vec<(Vec<SodVertex>, Vec<u32>)>) -> FilmScene {
    world_of_parts(GROUND_NODE, false, parts)
}

/// [`ground_world`] with each part a child named `node`: `GROUND_NODE` draws it in the ground
/// slices, any other mesh name in the world's base slice, or its decals when `decal`.
fn world_of_parts(node: &str, decal: bool, parts: Vec<(Vec<SodVertex>, Vec<u32>)>) -> FilmScene {
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    let root = ir.allocate_node(
        "WORLD_BASE",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    for (vertices, indices) in parts {
        let vertex_offset = u32::try_from(ir.vertices.len()).unwrap();
        let index_offset = u32::try_from(ir.indices.len()).unwrap();
        ir.indices
            .extend(indices.iter().map(|&i| i + vertex_offset));
        ir.allocate_node(
            node,
            Some(root),
            glam::Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset,
                vertex_count: u32::try_from(vertices.len()).unwrap(),
                index_offset,
                index_count: u32::try_from(indices.len()).unwrap(),
                is_decal: decal,
            },
        );
        ir.vertices.extend(vertices);
    }
    ir.root_nodes = vec![root];
    FilmScene::new(timeline_over_ground(), HashMap::new(), Some(world_of(ir)))
}

/// Pixels drawn with each of `indices` on any layer but the sky's.
fn counts<const N: usize>(scene: &FilmScene, indices: [u8; N]) -> Option<[usize; N]> {
    let mut test = common::gpu_or_skip(scene)?;
    let page = test.draw(&scene.frame(0.0));
    Some(indices.map(|wanted| {
        page.layers()
            .iter()
            .zip(page.indices())
            .filter(|&(&layer, &index)| layer != LAYER_NONE && index == wanted)
            .count()
    }))
}

/// A flat ground slice drawn after another in the same plane covers it on every pixel,
/// although the two are triangulated along different diagonals and round their depths apart.
#[test]
fn a_later_ground_slice_wins_every_pixel_of_the_plane() {
    common::gpu_test(|| {
        let quad = |index: u8| -> Vec<SodVertex> {
            [
                [-300.0, -2000.0],
                [300.0, -2000.0],
                [300.0, -1.0],
                [-300.0, -1.0],
            ]
            .map(|[x, z]| ground_vertex(x, z, index, UNSHADED, SCENERY_TERRAIN))
            .to_vec()
        };
        // Clockwise from above: far-left, far-right, near-right, and the other diagonal.
        let scene = ground_world(vec![
            (quad(FIRST), vec![0, 1, 2, 0, 2, 3]),
            (quad(SECOND), vec![1, 2, 3, 1, 3, 0]),
        ]);
        let Some([first, second]) = counts(&scene, [FIRST, SECOND]) else {
            return;
        };
        assert!(second > 10_000, "the later slice covers {second} pixels");
        assert_eq!(first, 0, "the earlier slice shows on {first} pixels");
    });
}

/// A ground triangle reaching from about 1.5 km ahead to 300 m behind the eye keeps its true
/// near edge in the lowest rows, although its far corner's truncated pixel lies most of a
/// Mode 13h pixel off its own: the ground is cut at the eye plane before its vertices are
/// snapped, as `PLAYONE` clips before it projects (`research/parity/drawing/truncated-vertices.md`
/// section 2). Snapped first, the GPU would clip a segment turned about the corner behind the
/// eye, and the edge would land rows off near the bottom of the view.
#[test]
fn a_ground_edge_reaching_behind_the_eye_keeps_its_true_line() {
    common::gpu_test(|| edge_reaching_behind_the_eye_keeps_its_true_line(GROUND_NODE, false));
}

/// The same triangle as terrain in the world's base slice, which `vs_terrain` snaps as the
/// ground's shader does, is cut the same way.
#[test]
fn a_base_terrain_edge_reaching_behind_the_eye_keeps_its_true_line() {
    common::gpu_test(|| edge_reaching_behind_the_eye_keeps_its_true_line("WORLD_TERRAIN", false));
}

/// The same triangle as a world decal is cut the same way.
#[test]
fn a_world_decal_edge_reaching_behind_the_eye_keeps_its_true_line() {
    common::gpu_test(|| edge_reaching_behind_the_eye_keeps_its_true_line("WORLD_TERRAIN", true));
}

/// The body of the three tests above, with the triangle a child named `node` of the world, a
/// decal when `decal`.
fn edge_reaching_behind_the_eye_keeps_its_true_line(node: &str, decal: bool) {
    let probe = ground_world(Vec::new());
    let mut controller = CameraController::default();
    controller.set_authored_transform(probe.frame(0.0).view);
    let uniform = controller.build_uniform();
    let rotation_proj = glam::Mat4::from_cols_array(&uniform.rotation_proj);
    let eye = controller.eye_position();
    let clip = |p: glam::Vec3| rotation_proj * (p - eye).extend(1.0);
    // The far-left corner: 10.9 Mode 13h pixels left of the projection centre, which
    // truncates to 10, a 0.9-pixel move.
    let far_z = -1500.0;
    let half_columns = 0.5 / uniform.line_half_ndc[0];
    let ndc_x = |x: f32| {
        let c = clip(glam::Vec3::new(x, 0.0, far_z));
        c.x / c.w
    };
    let far_x = (-10.9 / half_columns - ndc_x(0.0)) / (ndc_x(1.0) - ndc_x(0.0));
    let far = glam::Vec3::new(far_x, 0.0, far_z);
    // Behind the eye, placed so the edge meets the bottom rows near the middle.
    let behind = glam::Vec3::new(far.x + 76.0, 0.0, 300.0);
    assert!(clip(behind).w < 0.0, "the near corner lies behind the eye");
    // Clockwise from above: far-left, far-right, behind.
    let scene = world_of_parts(
        node,
        decal,
        vec![(
            vec![
                ground_vertex(far.x, far.z, FIRST, UNSHADED, SCENERY_TERRAIN),
                ground_vertex(500.0, far_z, FIRST, UNSHADED, SCENERY_TERRAIN),
                ground_vertex(behind.x, behind.z, FIRST, UNSHADED, SCENERY_TERRAIN),
            ],
            vec![0, 1, 2],
        )],
    );
    let Some(mut test) = common::gpu_or_skip(&scene) else {
        return;
    };
    let page = test.draw(&scene.frame(0.0));
    let (width, height) = (page.width(), page.height());
    let (a, b) = (clip(far), clip(behind));
    let scale = width as f32 / 320.0;
    let mut rows = 0;
    for row in (height * 3 / 4)..height {
        // Where the true segment from `far` to `behind` crosses this row's pixel centres.
        let v = 1.0 - 2.0 * (row as f32 + 0.5) / height as f32;
        let (fa, fb) = (a.y - v * a.w, b.y - v * b.w);
        let s = fa / (fa - fb);
        let p = a + s * (b - a);
        if !(s > 0.0 && s < 1.0 && p.w > 0.0) {
            continue;
        }
        let x_true = (p.x / p.w + 1.0) * width as f32 / 2.0;
        if !(2.0..width as f32 - 2.0).contains(&x_true) {
            continue;
        }
        let at = (row * width) as usize..((row + 1) * width) as usize;
        let (Some(indices), Some(layers)) = (page.indices().get(at.clone()), page.layers().get(at))
        else {
            continue;
        };
        let Some(left) = indices
            .iter()
            .zip(layers)
            .position(|(&index, &layer)| layer != LAYER_NONE && index == FIRST)
        else {
            continue;
        };
        // The far corner's own snap, 1.4 Mode 13h pixels, shifts the edge by up to that.
        let off = (left as f32 + 0.5 - x_true).abs();
        assert!(
            off <= 2.0 * scale + 1.0,
            "row {row}: the edge starts at column {left}, its true line at {x_true:.1}"
        );
        rows += 1;
    }
    assert!(rows > 10, "the edge crosses only {rows} of the lowest rows");
}

/// A prop's line drawn after its fill keeps every pixel it draws alone, although the
/// fill's outline crosses it: the outline is drawn with its own slice, before the line's.
#[test]
fn a_ground_outline_does_not_cover_the_line_after_it() {
    common::gpu_test(|| {
        // A tie 6 m wide across the view, whose outline is drawn.
        let tie: Vec<SodVertex> = [[-3.0, -40.0], [3.0, -40.0], [3.0, -38.0], [-3.0, -38.0]]
            .map(|[x, z]| ground_vertex(x, z, FIRST, UNSHADED, SCENERY_PROP))
            .to_vec();
        // A rail along the view crossing the tie, laid out as the decoder lays out a line.
        let (a, b) = ([0.0, 0.0, -50.0], [0.0, 0.0, -30.0]);
        let ab = [0.0, 0.0, 20.0];
        let ba = [0.0, 0.0, -20.0];
        let rail: Vec<SodVertex> = [
            (a, ab, VERTEX_FLAG_LINE),
            (a, ab, VERTEX_FLAG_LINE | VERTEX_FLAG_LINE_SIDE),
            (
                b,
                ba,
                VERTEX_FLAG_LINE | VERTEX_FLAG_LINE_END | VERTEX_FLAG_LINE_SIDE,
            ),
            (b, ba, VERTEX_FLAG_LINE | VERTEX_FLAG_LINE_END),
        ]
        .map(|(position, normal, flags)| SodVertex {
            position,
            normal,
            palette_index: RAIL,
            flags: flags | UNSHADED,
            scenery_class: SCENERY_PROP,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        })
        .to_vec();
        let rail_indices = vec![0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2];
        let with_tie = ground_world(vec![
            (tie, vec![0, 1, 2, 0, 2, 3]),
            (rail.clone(), rail_indices.clone()),
        ]);
        let alone = ground_world(vec![(rail, rail_indices)]);
        let (Some([over, tie]), Some([alone])) =
            (counts(&with_tie, [RAIL, FIRST]), counts(&alone, [RAIL]))
        else {
            return;
        };
        assert!(tie > 100, "the tie covers {tie} pixels");
        assert!(alone > 20, "the rail alone covers {alone} pixels");
        assert_eq!(over, alone, "the rail keeps {over} of its {alone} pixels");
    });
}

/// A one-triangle shape stream whose colour `OP_SHADES` and `OP_SHADE1` take from the light:
/// its one normal points down, so a light from above shades it brightest.
/// Its corners run clockwise toward the test camera, so it faces it: a back-facing one draws
/// nothing, outline included.
fn shaded_triangle_stream() -> Vec<u8> {
    use stunt_core::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, OP_SHADE1, OP_SHADES};
    let down = 0x8001; // -32767
    let words = [
        OP_ID, 100, 0, 0, 0, OP_IPG, 8, 100, 50, 0, OP_SHADES, 0, 1, 0, down, 0, OP_SHADE1, 0,
        0x40, OP_POLYZ, 3, 0, 24, 12, OP_RETURN,
    ];
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// An actor draws its shape decoded under its own light, `R · L`, frame by frame: at rest
/// in the first frame, then turned, and each turn recolours the shape.
#[test]
fn a_rotated_actor_draws_in_the_colours_of_its_own_light() {
    use stunt_core::scene::RelitShapes;
    use stunt_core::sod::{DecodeMode, ShadeLight, decode_sod_lit};

    common::gpu_test(|| {
        let stream = shaded_triangle_stream();
        let decode = |light: ShadeLight| {
            decode_sod_lit(&stream, "SHADED", None, DecodeMode::Lenient, light)
                .expect("decode the shaded triangle")
        };
        let world = ShadeLight::WORLD_0X2D;
        // Roll about the view axis, so the triangle keeps facing the camera.
        let roll = |degrees: f32| {
            let half = degrees.to_radians() / 2.0;
            [0.0, 0.0, half.sin(), half.cos()]
        };
        let turns = [roll(0.0), roll(90.0), roll(45.0)];
        let keyframes = turns
            .iter()
            .zip(0u32..)
            .map(|(&rotation_quat, n)| {
                let mut actor = actor_at(0.0, 0);
                actor.rotation_quat = rotation_quat;
                let mut slice = timeline_with_palette(
                    vec![actor],
                    PaletteControls {
                        sky: 0x002D,
                        ..PaletteControls::default()
                    },
                )
                .slices()[0]
                    .clone();
                slice.tick = n * 10;
                slice.record.tick = n * 10;
                slice.tick_duration = 10;
                slice
            })
            .collect();
        let shapes = HashMap::from([(SHAPE_ID, decode(world))]);
        let streams = HashMap::from([(SHAPE_ID, ("SHADED".to_string(), stream.clone()))]);
        let scene = FilmScene::new(FilmTimeline::new(keyframes, Vec::new()), shapes, None)
            .with_relit_shapes(RelitShapes::new(streams, world));
        let Some(mut test) = common::gpu_or_skip(&scene) else {
            return;
        };
        let mut seen = Vec::new();
        for (n, &rotation) in (0u8..).zip(&turns) {
            let frame = scene.frame(f32::from(n) * 10.0);
            let [actor] = frame.actors.as_slice() else {
                panic!("one actor draw at turn {n}");
            };
            assert_eq!(actor.light, world.for_actor(rotation));
            let expected = decode(actor.light).vertices[0].palette_index;
            let page = test.draw(&frame);
            let drawn: Vec<u8> = page
                .indices()
                .iter()
                .zip(page.layers())
                .filter(|&(_, &layer)| layer == LAYER_FIRST_ACTOR)
                .map(|(&index, _)| index)
                .collect();
            assert!(
                drawn.len() > 50,
                "turn {n}: the actor covers {} pixels",
                drawn.len()
            );
            assert!(
                drawn.iter().all(|&index| index == expected),
                "turn {n}: expected index {expected} everywhere, drew {:?}",
                drawn
                    .iter()
                    .copied()
                    .collect::<std::collections::BTreeSet<_>>()
            );
            seen.push(expected);
        }
        seen.dedup();
        assert_eq!(seen.len(), 3, "each turn shades differently: {seen:?}");
    });
}

/// An unmoving, unrotated actor re-decodes and redraws in the colours of the current tick's
/// variable 13 (`palette.sky`), and returns to its original palette index when variable 13 does.
#[test]
fn an_actor_relights_when_variable_13_changes() {
    use stunt_core::scene::RelitShapes;
    use stunt_core::sod::{DecodeMode, ShadeLight, decode_sod_lit};

    common::gpu_test(|| {
        let stream = shaded_triangle_stream();
        let decode = |light: ShadeLight| {
            decode_sod_lit(&stream, "SHADED", None, DecodeMode::Lenient, light)
                .expect("decode the shaded triangle")
        };
        let world = ShadeLight::WORLD_0X2D;
        let skies = [0x002Du16, 13835, 0x002D];
        let keyframes = skies
            .iter()
            .zip(0u32..)
            .map(|(&sky, n)| {
                let actor = actor_at(0.0, 0);
                let mut slice = timeline_with_palette(
                    vec![actor],
                    PaletteControls {
                        sky,
                        ..PaletteControls::default()
                    },
                )
                .slices()[0]
                    .clone();
                slice.tick = n * 10;
                slice.record.tick = n * 10;
                slice.tick_duration = 10;
                slice
            })
            .collect();
        let shapes = HashMap::from([(SHAPE_ID, decode(world))]);
        let streams = HashMap::from([(SHAPE_ID, ("SHADED".to_string(), stream.clone()))]);
        let scene = FilmScene::new(FilmTimeline::new(keyframes, Vec::new()), shapes, None)
            .with_relit_shapes(RelitShapes::new(streams, world));
        let Some(mut test) = common::gpu_or_skip(&scene) else {
            return;
        };
        let mut seen = Vec::new();
        for (n, &sky) in (0u8..).zip(&skies) {
            let frame = scene.frame(f32::from(n) * 10.0);
            let [actor] = frame.actors.as_slice() else {
                panic!("one actor draw at keyframe {n}");
            };
            assert_eq!(
                actor.light,
                ShadeLight::world(sky).for_actor([0.0, 0.0, 0.0, 1.0])
            );
            let expected = decode(actor.light).vertices[0].palette_index;
            let page = test.draw(&frame);
            let drawn: Vec<u8> = page
                .indices()
                .iter()
                .zip(page.layers())
                .filter(|&(_, &layer)| layer == LAYER_FIRST_ACTOR)
                .map(|(&index, _)| index)
                .collect();
            assert!(
                drawn.len() > 50,
                "keyframe {n}: the actor covers {} pixels",
                drawn.len()
            );
            assert!(
                drawn.iter().all(|&index| index == expected),
                "keyframe {n}: expected index {expected} everywhere, drew {:?}",
                drawn
                    .iter()
                    .copied()
                    .collect::<std::collections::BTreeSet<_>>()
            );
            seen.push(expected);
        }
        assert_ne!(
            seen[1], seen[0],
            "sky change must relight the actor: {seen:?}"
        );
        assert_eq!(
            seen[2], seen[0],
            "returning to sky 0x002D must restore the original colour: {seen:?}"
        );
    });
}

/// The page's four planes, for comparing two renders.
type Planes = (Vec<u8>, Vec<u8>, Vec<u32>, Vec<u32>);

fn planes(page: &stunt_render::RenderedPage) -> Planes {
    (
        page.rgba().to_vec(),
        page.indices().to_vec(),
        page.layers().to_vec(),
        page.shapes().to_vec(),
    )
}

/// A mesh node named `name` over the vertices and indices of `ir` that follow the node's own.
fn push_mesh(ir: &mut SodModelIr, name: &str, triangles: &[[[f32; 3]; 3]], class: u8, decal: bool) {
    let vertex_offset = u32::try_from(ir.vertices.len()).unwrap();
    let index_offset = u32::try_from(ir.indices.len()).unwrap();
    for (n, corners) in triangles.iter().enumerate() {
        let first = vertex_offset + u32::try_from(3 * n).unwrap();
        for position in corners {
            ir.vertices.push(SodVertex {
                position: *position,
                normal: [0.0, 0.0, 1.0],
                palette_index: 40 + u8::try_from(n % 8).unwrap(),
                flags: 4,
                scenery_class: class,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            });
        }
        // Clockwise, as the pipeline culls back faces.
        ir.indices.extend([first, first + 2, first + 1]);
    }
    let id = ir.allocate_node(
        name,
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset,
            vertex_count: u32::try_from(3 * triangles.len()).unwrap(),
            index_offset,
            index_count: u32::try_from(3 * triangles.len()).unwrap(),
            is_decal: decal,
        },
    );
    ir.root_nodes.push(id);
}

/// A sprite that moves from behind a prop to in front of it in the walk, under one camera, draws
/// as a fresh renderer draws it: the cached stream follows the sprite's `after` list.
#[test]
fn world_stream_cache_follows_a_changed_after_list() {
    use stunt_core::scene::SpriteDraw;
    use stunt_core::sprite::SpriteImage;
    common::gpu_test(|| {
        const IMG: u16 = 7;
        let scene = one_prop_scene().with_images(HashMap::from([(
            IMG,
            SpriteImage {
                width: 1,
                height: 1,
                pixels: vec![SECOND],
            },
        )]));
        let Some(mut test) = common::gpu_or_skip(&scene) else {
            return;
        };
        let with_after = |after: Vec<u32>| {
            let mut frame = scene.frame(0.0);
            frame.actors.push(undrawn_actor());
            frame.sprites.push(SpriteDraw {
                image_id: IMG,
                centre: [0.0, 3.0, -20.0],
                size: 2.0,
                actor: 0,
                after: Some(after),
                blend: None,
            });
            frame
        };
        let (under, over) = (with_after(vec![0]), with_after(Vec::new()));
        let page_under = test.draw(&under);
        let page_over = test.draw(&over);
        assert!(page_under != page_over, "the order shows");
        let mut fresh = common::gpu_or_skip(&scene).expect("a second renderer");
        assert!(fresh.draw(&over) == page_over);
        assert!(test.draw(&under) == page_under);
    });
}

/// A frame with no world draws none of the instanced props the frame before it drew.
#[test]
fn a_frame_without_the_world_clears_the_instanced_props() {
    common::gpu_test(|| {
        let options = RenderOptions {
            look: Look::Modern,
            ..RenderOptions::default()
        };
        let scene = FilmScene::new(
            timeline(Vec::new()),
            HashMap::new(),
            Some(instanced_world(true, 0)),
        );
        let offscreen = Offscreen::default();
        let (Some(mut test), Some(mut fresh)) = (
            common::gpu_or_skip_offscreen(&scene, offscreen, options),
            common::gpu_or_skip_offscreen(&scene, offscreen, options),
        ) else {
            return;
        };
        let mut frame = scene.frame(0.0);
        frame.view.eye[1] = INSTANCED_POS_Y + 3.0;
        frame.view.target[1] = INSTANCED_POS_Y + 3.0;
        let page = test.draw(&frame);
        assert!(page.shapes().contains(&(0x31 + 1)), "the props draw");
        frame.world = false;
        let empty = test.draw(&frame);
        assert!(!empty.shapes().contains(&(0x31 + 1)), "the props stay");
        assert!(fresh.draw(&frame) == empty);
    });
}

/// A triangle of `size` m at `(x, y, z)`.
fn tri_at(x: f32, y: f32, z: f32, size: f32) -> [[f32; 3]; 3] {
    [
        [x - size, y - size, z],
        [x + size, y - size, z],
        [x, y + size, z],
    ]
}

/// A world with ground, prop base triangles (the left one in a prop run) and a decal over them.
fn streamed_world() -> World {
    let mut ir = SodModelIr::new("WORLD");
    push_mesh(
        &mut ir,
        GROUND_NODE,
        &[
            [[-4.0, -1.5, 3.0], [4.0, -1.5, 3.0], [4.0, -1.5, -6.0]],
            [[-4.0, -1.5, 3.0], [4.0, -1.5, -6.0], [-4.0, -1.5, -6.0]],
        ],
        SCENERY_TERRAIN,
        false,
    );
    push_mesh(
        &mut ir,
        "WORLD_BASE",
        &[tri_at(-1.1, 0.0, 0.0, 1.0), tri_at(1.1, 0.0, 0.0, 1.0)],
        SCENERY_PROP,
        false,
    );
    push_mesh(
        &mut ir,
        "WORLD_DECAL",
        &[tri_at(0.0, 0.5, 0.2, 0.8)],
        SCENERY_PROP,
        true,
    );
    let mut world = world_of(ir);
    world.prop_runs = vec![PropRun {
        first: 6,
        end: 9,
        shape: 40,
        authored: false,
    }];
    world
}

/// The streamed world draws ground, base, decal and outline, and its prop's shape word reaches
/// the plane; a frame from another camera restages and rewrites the stream, and the first
/// camera again draws exactly what it drew first.
#[test]
fn the_streamed_world_restages_each_frame() {
    common::gpu_test(|| {
        let scene = FilmScene::new(timeline(Vec::new()), HashMap::new(), Some(streamed_world()));
        let Some(mut test) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::default(), RenderOptions::default())
        else {
            return;
        };
        let mut drawn = Vec::new();
        for eye_x in [0.0, 1.5, -0.7, 0.0] {
            let mut frame = scene.frame(0.0);
            frame.view.eye[0] = eye_x;
            let got = planes(&test.draw(&frame));
            let covered = got.2.iter().filter(|&&layer| layer != LAYER_NONE).count();
            assert!(covered > 500, "eye x {eye_x}: {covered} pixels drawn");
            // The left prop's shape word reaches the plane.
            assert!(got.3.contains(&41), "eye x {eye_x}: no prop shape word");
            drawn.push(got);
        }
        assert!(
            drawn[0] == drawn[3],
            "the first camera draws differently the second time"
        );
        assert!(drawn[0] != drawn[1], "another camera draws the same planes");
    });
}

/// A frame whose stream outgrows the 8 MiB floor creates the buffer at its grown size, a frame
/// that culls the world writes nothing and draws none of it, and the next one draws again what
/// the first drew.
#[test]
fn the_stream_buffer_grows_and_the_world_can_leave_the_view() {
    common::gpu_test(|| {
        // 300,000 small triangles in a grid across the view: 900,000 vertices of 52 B in the
        // stream, past the buffer's 8 MiB floor.
        let side = 550u16;
        let triangles: Vec<_> = (0..300_000u32)
            .map(|n| {
                let (col, row) = (n % u32::from(side), n / u32::from(side));
                let x = -3.0 + 6.0 * f32::from(u16::try_from(col).unwrap()) / f32::from(side);
                let y = -3.0 + 6.0 * f32::from(u16::try_from(row).unwrap()) / f32::from(side);
                tri_at(x, y, 0.0, 0.004)
            })
            .collect();
        let mut ir = SodModelIr::new("BIG");
        push_mesh(&mut ir, "WORLD_BASE", &triangles, SCENERY_PROP, false);
        let scene = FilmScene::new(timeline(Vec::new()), HashMap::new(), Some(world_of(ir)));
        let Some(mut test) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::default(), RenderOptions::default())
        else {
            return;
        };
        let mut drawn = Vec::new();
        for looking_away in [false, true, false] {
            let mut frame = scene.frame(0.0);
            if looking_away {
                // Behind the eye: the world's box is outside the frustum.
                frame.view.target = [0.0, 0.0, 16.0];
            }
            let got = planes(&test.draw(&frame));
            let covered = got.2.iter().filter(|&&layer| layer != LAYER_NONE).count();
            assert_eq!(covered > 0, !looking_away, "{covered} pixels drawn");
            drawn.push(got);
        }
        assert!(
            drawn[0] == drawn[2],
            "the world draws differently after leaving the view"
        );
    });
}

/// A steep hill whose foot stands on the ground 5 km off and 6 m below the eye is drawn in front
/// of the face 300 m behind it, as `CTRY`'s capture keeps the hill of #1197 (ADR 0059), in every
/// look: the parity look by its per-fragment plane depth, the viewer looks by drawing the
/// terrain where it projects, unsnapped, with the rasteriser's depth (#1247, #1488).
#[test]
fn a_far_hill_stays_in_front_of_the_face_behind_it() {
    use crate::draw_order::{film_looking_at, vertex};
    const HILL: u8 = 192;
    const FACE: u8 = 164;
    common::gpu_test(|| {
        let hill_pixels = |look: Look, eye_y: f32, with_face: bool| {
            let mut ir = SodModelIr::new("WORLD_SCENERY");
            let face_normal = [0.0, 0.0, 1.0];
            let hill_normal = [0.0, 0.707, 0.707];
            ir.vertices = vec![
                vertex([-900.0, 0.0, -5300.0], face_normal, FACE, SCENERY_TERRAIN),
                vertex([900.0, 0.0, -5300.0], face_normal, FACE, SCENERY_TERRAIN),
                vertex([900.0, 700.0, -5300.0], face_normal, FACE, SCENERY_TERRAIN),
                vertex([-900.0, 700.0, -5300.0], face_normal, FACE, SCENERY_TERRAIN),
                vertex([-200.0, 0.0, -5000.0], hill_normal, HILL, SCENERY_TERRAIN),
                vertex([200.0, 0.0, -5000.0], hill_normal, HILL, SCENERY_TERRAIN),
                vertex([0.0, 150.0, -5150.0], hill_normal, HILL, SCENERY_TERRAIN),
            ];
            // Both windings of each polygon, so neither is culled whichever way it projects.
            let face = [0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0];
            let hill = [4, 5, 6, 6, 5, 4];
            ir.indices = if with_face {
                [&face[..], &hill[..]].concat()
            } else {
                hill.to_vec()
            };
            ir.allocate_node(
                "WORLD_BASE",
                None,
                glam::Mat4::IDENTITY.to_cols_array(),
                VisibilityCondition::Always,
                NodeKind::Mesh {
                    vertex_offset: 0,
                    vertex_count: 7,
                    index_offset: 0,
                    index_count: u32::try_from(ir.indices.len()).unwrap(),
                    is_decal: false,
                },
            );
            ir.root_nodes = vec![ir.nodes[0].id];
            let film =
                film_looking_at([0.0, eye_y, 0.0], [0.0, eye_y, -1000.0], Vec::new(), 0x002D);
            let scene = FilmScene::new(film, HashMap::new(), Some(world_of(ir)));
            let mut test = common::gpu_or_skip_offscreen(
                &scene,
                Offscreen::default(),
                RenderOptions {
                    software_only: true,
                    look,
                    ..RenderOptions::default()
                },
            )?;
            let page = test.draw(&scene.frame(0.0));
            Some(
                page.indices()
                    .iter()
                    .map(|&index| usize::from(index == HILL))
                    .sum::<usize>(),
            )
        };
        for look in [Look::Mode13h, Look::Modern, Look::Diagnostic] {
            let Some(alone) = hill_pixels(look, 6.0, false) else {
                return;
            };
            assert!(alone > 20, "{look:?}: the hill alone covers {alone} pixels");
            for eye_y in [5.95, 6.0, 6.05] {
                let drawn = hill_pixels(look, eye_y, true).expect("adapter");
                assert!(
                    drawn * 2 >= alone,
                    "{look:?}: the hill covers {drawn} pixels at eye height {eye_y} in front of the face, {alone} alone"
                );
            }
        }
    });
}

/// A world whose two gated props stand behind an `SP_1NODE` gate, kept out of its mesh and
/// drawn from one shared, list-ranked quad, between a terrain triangle and a baked prop.
fn unbaked_props_world() -> World {
    use stunt_core::world::{SharedMesh, UnbakedNode, UnbakedProps};

    let mut ir = SodModelIr::new("WORLD");
    push_mesh(
        &mut ir,
        GROUND_NODE,
        &[[[-6.0, -4.0, -2.0], [6.0, -4.0, -2.0], [0.0, 4.0, -2.0]]],
        SCENERY_TERRAIN,
        false,
    );
    // Open while the gate's point lies within a metre or so of the eye along the view axis.
    let gate = ir.allocate_node(
        "WORLD_LOD",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::LodBranch {
            point: [0.0, 0.0, 7.5],
            ext: 0,
            splitdist: 0,
            near: true,
        },
        NodeKind::TransformGroup,
    );
    let empty = NodeKind::Mesh {
        vertex_offset: u32::try_from(ir.vertices.len()).unwrap(),
        vertex_count: 0,
        index_offset: u32::try_from(ir.indices.len()).unwrap(),
        index_count: 0,
        is_decal: false,
    };
    let always = VisibilityCondition::Always;
    let identity = glam::Mat4::IDENTITY.to_cols_array();
    let nodes = [-1.3, 1.3].map(|x| {
        let node = ir.allocate_node("WORLD_GATED", Some(gate), identity, always, empty.clone());
        (node, x)
    });
    push_mesh(
        &mut ir,
        "WORLD_BASE",
        &[tri_at(0.0, 1.8, 0.0, 0.5)],
        SCENERY_PROP,
        false,
    );
    let vertex = |position: [f32; 3], palette_index: u8, list_rank: u32| SodVertex {
        position,
        normal: [0.0, 0.0, 1.0],
        palette_index,
        flags: 4,
        scenery_class: SCENERY_PROP,
        decal_tie: 0,
        list_rank,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let quad = SharedMesh {
        shape: 0x31,
        authored: false,
        vertices: vec![
            vertex([-1.0, -1.0, 0.0], 60, 1),
            vertex([1.0, -1.0, 0.0], 61, 2),
            vertex([1.0, 1.0, 0.0], 62, 3),
            vertex([-1.0, 1.0, 0.0], 63, 0),
        ],
        // Clockwise, as the pipeline culls back faces.
        indices: vec![0, 2, 1, 0, 3, 2],
        rank_sphere: Some(([0.0, 0.0, 0.0], 1.5)),
    };
    let props = UnbakedProps {
        meshes: vec![quad],
        nodes: nodes
            .into_iter()
            .map(|(node, x)| UnbakedNode {
                node,
                mesh: 0,
                pos: [x, -0.3, 0.0],
                base_y: 0.1,
                rank_sphere_at: 0,
            })
            .collect(),
    };
    let mut world = world_of(ir);
    world.bounds = props.baked_extent(&world.ir).unwrap();
    world.unbaked = props;
    world
}

/// The renderer draws a world's un-baked props from their shared mesh exactly as it draws
/// the same world baked: identical planes with their gate open, and again once it closes.
#[test]
fn unbaked_props_draw_as_their_baked_world() {
    common::gpu_test(|| {
        let unbaked = unbaked_props_world();
        let (ir, prop_runs) = unbaked.baked();
        assert!(ir.vertices.len() > unbaked.ir.vertices.len());
        let baked = World {
            face_replays: stunt_core::world::WorldFaceReplays::default(),
            ir,
            prop_runs,
            unbaked: stunt_core::world::UnbakedProps::default(),
            ..unbaked.clone()
        };
        let draws = |world: World| {
            let scene = FilmScene::new(timeline(Vec::new()), HashMap::new(), Some(world));
            let mut test = common::gpu_or_skip_offscreen(
                &scene,
                Offscreen::default(),
                RenderOptions::default(),
            )?;
            // The gate open at 8 m, then closed at 40 m.
            let drawn = [8.0, 40.0].map(|eye_z| {
                let mut frame = scene.frame(0.0);
                frame.view.eye[2] = eye_z;
                planes(&test.draw(&frame))
            });
            Some(drawn)
        };
        let Some(from_unbaked) = draws(unbaked) else {
            return;
        };
        let from_baked = draws(baked).expect("adapter");
        let prop_word = 0x31 + 1;
        assert!(from_unbaked[0].3.contains(&prop_word), "the gate is open");
        assert!(
            !from_unbaked[1].3.contains(&prop_word),
            "the gate is closed"
        );
        for (frame, (got, want)) in from_unbaked.iter().zip(&from_baked).enumerate() {
            assert!(got == want, "frame {frame} draws differently");
        }
    });
}

/// A world stream cut into several buffers draws the page it draws from one, in every look:
/// seven ground strips, one reaching behind the eye so the cut includes its crossings, under a
/// buffer cap that cuts it into two buffers (three in Mode 13h, which cuts the near strip at
/// the eye).
#[test]
fn a_stream_cut_into_several_buffers_draws_the_same_page() {
    common::gpu_test(|| {
        let strip = |near: f32, far: f32, index: u8| -> (Vec<SodVertex>, Vec<u32>) {
            let corners = [[-30.0, far], [30.0, far], [30.0, near], [-30.0, near]]
                .map(|[x, z]| ground_vertex(x, z, index, UNSHADED, SCENERY_TERRAIN));
            (corners.to_vec(), vec![0, 1, 2, 0, 2, 3])
        };
        let mut parts: Vec<_> = (0u8..6)
            .map(|k| {
                let near = -20.0 - 25.0 * f32::from(k);
                strip(near, near - 20.0, FIRST + 10 * k)
            })
            .collect();
        parts.push(strip(20.0, -15.0, SECOND));
        let scene = ground_world(parts);
        for look in [Look::Mode13h, Look::Modern, Look::Diagnostic] {
            let page = |cap: Option<u64>| {
                let options = RenderOptions {
                    look,
                    stream_buffer_cap: cap,
                    ..RenderOptions::default()
                };
                let mut test =
                    common::gpu_or_skip_offscreen(&scene, Offscreen::default(), options)?;
                Some(test.draw(&scene.frame(0.0)))
            };
            let (Some(whole), Some(cut)) = (page(None), page(Some(1_200))) else {
                return;
            };
            assert!(
                whole.layers().iter().filter(|&&l| l != LAYER_NONE).count() > 1_000,
                "{look:?}: the strips draw"
            );
            assert!(whole == cut, "{look:?}: the cut stream draws another page");
        }
    });
}

/// A stream past the cap is written whole every frame, keeping no CPU copy for the 4 KiB skip,
/// even when the cut leaves one buffer because a slice alone passes the cap and is left out.
#[test]
fn a_cut_stream_is_written_whole_each_frame() {
    common::gpu_test(|| {
        let strip = |near: f32, quads: u16, index: u8| -> (Vec<SodVertex>, Vec<u32>) {
            let mut vertices = Vec::new();
            let mut indices = Vec::new();
            for q in 0..quads {
                let x = -30.0 + f32::from(q);
                let first = u32::try_from(vertices.len()).unwrap();
                vertices.extend(
                    [
                        [x, near - 10.0],
                        [x + 1.0, near - 10.0],
                        [x + 1.0, near],
                        [x, near],
                    ]
                    .map(|[x, z]| ground_vertex(x, z, index, UNSHADED, SCENERY_TERRAIN)),
                );
                indices.extend([0, 1, 2, 0, 2, 3].map(|at| first + at));
            }
            (vertices, indices)
        };
        // Three one-quad strips fit one buffer; the 60-quad strip alone passes the cap.
        let scene = ground_world(vec![
            strip(-20.0, 1, FIRST),
            strip(-35.0, 1, FIRST + 10),
            strip(-50.0, 1, FIRST + 20),
            strip(-65.0, 60, SECOND),
        ]);
        let options = RenderOptions {
            stream_buffer_cap: Some(3_000),
            ..RenderOptions::default()
        };
        let Some(mut test) = common::gpu_or_skip_offscreen(&scene, Offscreen::default(), options)
        else {
            return;
        };
        test.draw(&scene.frame(0.0));
        let first = test.renderer.stream_bytes().expect("a world streams");
        assert!(first.streamed > 0, "the small strips stream");
        let mut moved = scene.frame(0.0);
        moved.view.eye[0] += 0.5;
        test.draw(&moved);
        let second = test.renderer.stream_bytes().expect("a world streams");
        assert!(
            second.streamed > first.streamed,
            "a moved frame streams again"
        );
        assert_eq!(
            second.written, second.streamed,
            "a moved cut frame is still written whole"
        );
        test.draw(&moved);
        let third = test.renderer.stream_bytes().expect("a world streams");
        assert_eq!(third, second, "an unchanged third frame reuses the cache");
    });
}

/// Where the instanced fixtures' props stand: a local height of 4 m lands one ulp apart here
/// under `(4 + 5.1) + 0.1`, the bake's order, and `4 + (5.1 + 0.1)`.
const INSTANCED_POS_Y: f32 = 5.1;

/// [`unbaked_props_world`] with no rank sphere, so its quad is instanced, raised to
/// [`INSTANCED_POS_Y`] and coloured `tint` above its own indices. With `baked` false it has no
/// baked slice beside the props.
#[expect(
    clippy::indexing_slicing,
    reason = "test helper outside #[test]: an out-of-range index is the assertion failure"
)]
fn instanced_world(baked: bool, tint: u8) -> World {
    let mut world = unbaked_props_world();
    if !baked {
        // Only the ground stays in the mesh, so no baked node gives the base list a slice.
        let base = world
            .ir
            .nodes
            .iter_mut()
            .find(|n| n.name == "WORLD_BASE")
            .expect("the baked prop");
        base.kind = NodeKind::TransformGroup;
        world.ir.vertices.truncate(3);
        world.ir.indices.truncate(3);
    }
    let quad = &mut world.unbaked.meshes[0];
    quad.rank_sphere = None;
    for v in &mut quad.vertices {
        v.position[1] += 3.0;
        v.palette_index += tint;
    }
    for node in &mut world.unbaked.nodes {
        node.pos[1] = INSTANCED_POS_Y;
    }
    world.bounds = world.unbaked.baked_extent(&world.ir).unwrap();
    world
}

/// `world` with its un-baked props baked into the mesh, which the renderer only streams.
pub(crate) fn baked_world(world: &World) -> World {
    let (ir, prop_runs) = world.baked();
    World {
        face_replays: stunt_core::world::WorldFaceReplays::default(),
        ir,
        prop_runs,
        unbaked: stunt_core::world::UnbakedProps::default(),
        ..world.clone()
    }
}

/// A flat shared quad 3 m up over the origin of a 200 m ground, and with `far` a second 60 m
/// beyond it, past the near sun map.
fn casting_world(far: bool) -> World {
    use stunt_core::world::{SharedMesh, UnbakedNode, UnbakedProps};

    let mut ir = SodModelIr::new("WORLD");
    let square = |half: f32, index: u8| {
        [[-half, half], [-half, -half], [half, -half], [half, half]]
            .map(|[x, z]| crate::draw_order::vertex([x, 0.0, z], [0.0, 1.0, 0.0], index, 0))
            .to_vec()
    };
    ir.vertices = square(100.0, 40);
    for v in &mut ir.vertices {
        v.scenery_class = SCENERY_TERRAIN;
    }
    crate::draw_order::push_mesh(&mut ir, GROUND_NODE, 4, &[0, 1, 2, 0, 2, 3], false);
    let empty = NodeKind::Mesh {
        vertex_offset: u32::try_from(ir.vertices.len()).unwrap(),
        vertex_count: 0,
        index_offset: u32::try_from(ir.indices.len()).unwrap(),
        index_count: 0,
        is_decal: false,
    };
    let places: &[f32] = if far { &[0.0, -60.0] } else { &[0.0] };
    let nodes: Vec<UnbakedNode> = places
        .iter()
        .map(|&z| UnbakedNode {
            node: ir.allocate_node(
                "WORLD_CASTER",
                None,
                glam::Mat4::IDENTITY.to_cols_array(),
                VisibilityCondition::Always,
                empty.clone(),
            ),
            mesh: 0,
            pos: [0.0, 3.0, z],
            base_y: 0.0,
            rank_sphere_at: 0,
        })
        .collect();
    let mut vertices = square(1.5, 45);
    for v in &mut vertices {
        v.scenery_class = SCENERY_PROP;
    }
    let props = UnbakedProps {
        meshes: vec![SharedMesh {
            shape: 0x31,
            authored: false,
            vertices,
            indices: vec![0, 1, 2, 0, 2, 3],
            rank_sphere: None,
        }],
        nodes,
    };
    let mut world = world_of(ir);
    world.bounds = props.baked_extent(&world.ir).unwrap();
    world.unbaked = props;
    world
}

/// Asserts that `got`, with instanced outlines drawn as quads, is `want`, streamed with outlines
/// drawn as stamps of lines, but for the odd edge pixel, which the two rasterise apart: at most
/// `share` pixels in 10,000 differ in their shape, or by more than 16 in a colour channel, and
/// each differing shape lies within a pixel of where the other page has it.
pub(crate) fn assert_as_streamed(
    got: &stunt_render::RenderedPage,
    want: &stunt_render::RenderedPage,
    share: usize,
    case: &str,
) {
    let width = want.width() as usize;
    let near = |page: &stunt_render::RenderedPage, at: usize, shape: u32| {
        let (x, y) = (at % width, at / width);
        (y.saturating_sub(1)..=y + 1).any(|y| {
            (x.saturating_sub(1)..=(x + 1).min(width - 1))
                .any(|x| page.shapes().get(y * width + x) == Some(&shape))
        })
    };
    let mut differ = 0;
    let colours = got.rgba().chunks(4).zip(want.rgba().chunks(4));
    for (at, ((a, b), (&s, &t))) in colours
        .zip(got.shapes().iter().zip(want.shapes()))
        .enumerate()
    {
        if s != t {
            assert!(
                near(want, at, s) && near(got, at, t),
                "{case}: pixel {at} has shape {s}, streamed {t}, further than a pixel off"
            );
        }
        if s != t || a.iter().zip(b).any(|(x, y)| x.abs_diff(*y) > 16) {
            differ += 1;
        }
    }
    let pixels = want.shapes().len();
    assert!(
        differ * 10_000 <= pixels * share,
        "{case}: {differ} of {pixels} pixels differ"
    );
}

/// With sun shadows the instanced props cast what the same world baked casts, at 320 and 1280
/// wide, in the near map and beyond it; under a sun too low to cast they still instance.
#[test]
fn instanced_props_cast_as_streamed_ones() {
    common::gpu_test(|| {
        // Variable 13 for suns 45 and about 1.4 degrees up.
        const SUN_45: u16 = 0x2000;
        const SUN_LOW: u16 = 0x3F00;
        let drawn = |world: World, sun: u16, sun_shadows: bool, width: u32, height: u32| {
            let film = crate::draw_order::film_looking_at(
                [0.0, 12.0, 14.0],
                [0.0, 0.0, -10.0],
                Vec::new(),
                sun,
            );
            let scene = FilmScene::new(film, HashMap::new(), Some(world));
            let options = RenderOptions {
                look: Look::Modern,
                effects: ModernEffects {
                    sun_shadows,
                    ..ModernEffects::default()
                },
                ..RenderOptions::default()
            };
            let offscreen = Offscreen::new(width, height);
            let mut test = common::gpu_or_skip_offscreen(&scene, offscreen, options)?;
            let page = test.draw(&scene.frame(0.0));
            let bytes = test.renderer.stream_bytes().expect("a world streams");
            Some((page, bytes.streamed))
        };
        for far in [false, true] {
            for (sun, casts) in [(SUN_45, true), (SUN_LOW, false)] {
                for (width, height) in [(320, 200), (1280, 720)] {
                    let world = casting_world(far);
                    let baked = baked_world(&world);
                    let (Some((want, all)), Some((got, rest)), Some((unshadowed, _))) = (
                        drawn(baked, sun, true, width, height),
                        drawn(world.clone(), sun, true, width, height),
                        drawn(world, sun, false, width, height),
                    ) else {
                        return;
                    };
                    let case = format!("far copy {far}, sun {sun:#x}, {width} wide");
                    assert!(rest < all, "{case}: the props stay off the stream");
                    assert_as_streamed(&got, &want, 1, &case);
                    assert_eq!(got != unshadowed, casts, "{case}: the shadows");
                }
            }
        }
    })
}

/// An instanced outline of one palette index, running from in front of the eye to behind it,
/// draws nearly as streamed. One whose ends differ in index shades differently.
#[test]
fn an_instanced_outline_reaching_behind_the_eye_draws_as_streamed() {
    common::gpu_test(|| outline_past_the_eye([1.55, 0.85], 0.0));
}

/// As above with the far end 5 cm ahead, nearer than the modern look's near plane was before
/// [`stunt_render::camera::MODERN_NEAR_CLIP`].
#[test]
fn an_instanced_outline_ending_five_centimetres_ahead_does_not_fan() {
    common::gpu_test(|| outline_past_the_eye([1.52, 0.81], 1.45));
}

/// Asserts that a 3 m quad 0.8 m up, `z` along the view, draws instanced as streamed seen from
/// an eye at `[x, y]` looking level along `-z`, beside and above the quad's right edge.
fn outline_past_the_eye([x, y]: [f32; 2], z: f32) {
    let drawn = |world: World| {
        let film =
            crate::draw_order::film_looking_at([x, y, 0.0], [x, y, -6.0], Vec::new(), 0x2000);
        let scene = FilmScene::new(film, HashMap::new(), Some(world));
        let options = RenderOptions {
            look: Look::Modern,
            ..RenderOptions::default()
        };
        let offscreen = Offscreen::new(1280, 720);
        let mut test = common::gpu_or_skip_offscreen(&scene, offscreen, options)?;
        Some(test.draw(&scene.frame(0.0)))
    };
    // The quad under the eye, its side edges passing it.
    let mut world = casting_world(false);
    for node in &mut world.unbaked.nodes {
        node.pos[1] = 0.8;
        node.pos[2] = z;
    }
    world.bounds = world.unbaked.baked_extent(&world.ir).unwrap();
    let (Some(want), Some(got)) = (drawn(baked_world(&world)), drawn(world)) else {
        return;
    };
    assert_as_streamed(&got, &want, 5, "behind the eye");
}

/// With ambient occlusion the instanced props occlude as the same world baked does.
#[test]
fn instanced_props_occlude_as_streamed_ones() {
    common::gpu_test(|| {
        let drawn = |world: World, ambient_occlusion: bool| {
            let film =
                crate::draw_order::film_looking_at([0.0, 6.0, 8.0], [0.0; 3], Vec::new(), 0x2000);
            let scene = FilmScene::new(film, HashMap::new(), Some(world));
            let options = RenderOptions {
                look: Look::Modern,
                effects: ModernEffects {
                    ambient_occlusion,
                    ..ModernEffects::default()
                },
                ..RenderOptions::default()
            };
            let mut test = common::gpu_or_skip_offscreen(&scene, Offscreen::default(), options)?;
            let page = test.draw(&scene.frame(0.0));
            let bytes = test.renderer.stream_bytes().expect("a world streams");
            Some((page, bytes.streamed))
        };
        // The quad low enough to shade the ground under it.
        let mut world = casting_world(false);
        for node in &mut world.unbaked.nodes {
            node.pos[1] = 0.8;
        }
        world.bounds = world.unbaked.baked_extent(&world.ir).unwrap();
        let baked = baked_world(&world);
        let (Some((want, all)), Some((got, rest)), Some((plain, _))) = (
            drawn(baked, true),
            drawn(world.clone(), true),
            drawn(world, false),
        ) else {
            return;
        };
        assert!(rest < all, "the props stay off the stream");
        assert_as_streamed(&got, &want, 1, "occluding");
        assert!(got != plain, "the quad occludes the ground");
    });
}

/// The modern look draws shared props instanced, giving nearly the page and shapes of the same world
/// baked, at 320 wide and at 1280 wide, where the streamed outlines take brush stamps; a swapped world
/// draws its own meshes.
#[test]
fn instanced_props_draw_as_streamed_ones() {
    common::gpu_test(|| {
        let options = RenderOptions {
            look: Look::Modern,
            ..RenderOptions::default()
        };
        let film = |world: World| FilmScene::new(timeline(Vec::new()), HashMap::new(), Some(world));
        // Level with the props, the gate open.
        let level = |scene: &FilmScene| {
            let mut frame = scene.frame(0.0);
            frame.view.eye[1] = INSTANCED_POS_Y + 3.0;
            frame.view.target[1] = INSTANCED_POS_Y + 3.0;
            frame
        };
        let drawn = |scene: &FilmScene, width: u32, height: u32| {
            let offscreen = Offscreen::new(width, height);
            let mut test = common::gpu_or_skip_offscreen(scene, offscreen, options)?;
            let page = test.draw(&level(scene));
            let bytes = test.renderer.stream_bytes().expect("a world streams");
            Some((page, bytes.streamed))
        };
        for baked in [true, false] {
            let world = instanced_world(baked, 0);
            let (streamed, instanced) = (film(baked_world(&world)), film(world));
            for (width, height) in [(320, 200), (1280, 720)] {
                let (Some((want, all)), Some((got, rest))) = (
                    drawn(&streamed, width, height),
                    drawn(&instanced, width, height),
                ) else {
                    return;
                };
                let case = format!("baked slice {baked}, {width} wide");
                assert!(
                    want.shapes().contains(&(0x31 + 1)),
                    "{case}: the props draw"
                );
                assert!(rest < all, "{case}: the props stay off the stream");
                assert_as_streamed(&got, &want, 1, &case);
            }
        }

        // One renderer swapped from an instanced world to another, streamed or instanced.
        let swapped = |next: World| {
            let mut scene = film(instanced_world(true, 0));
            let offscreen = Offscreen::default();
            let mut test = common::gpu_or_skip_offscreen(&scene, offscreen, options)?;
            let _ = test.draw(&level(&scene));
            let planned = stunt_render::PlannedWorld::take_from(
                &mut next.clone(),
                stunt_render::Look::Modern,
            );
            scene.swap_world(next).expect("the first world");
            test.renderer.swap_world(&scene, planned).expect("its plan");
            Some(test.draw(&level(&scene)))
        };
        let next = instanced_world(true, 40);
        let (Some(want), Some(got)) = (swapped(baked_world(&next)), swapped(next)) else {
            return;
        };
        assert_as_streamed(&got, &want, 1, "the swapped world");
    });
}

/// The shape words of [`tied_world`]'s two props.
const SEEN_SHAPE: u16 = 0x31;
const HIDDEN_SHAPE: u16 = 0x32;

/// Two un-baked props of one shared wall, 40 m by 20 m at `z = 0` facing +z: [`SEEN_SHAPE`]'s
/// box reaches to +z, the visible side, and [`HIDDEN_SHAPE`]'s behind the wall. `seen_first`
/// orders their nodes.
fn tied_world(seen_first: bool) -> World {
    use stunt_core::world::{SharedMesh, UnbakedNode, UnbakedProps};

    let mut ir = SodModelIr::new("WORLD");
    ir.vertices = [[-99.0, 99.0], [-99.0, -99.0], [99.0, -99.0], [99.0, 99.0]]
        .map(|[x, z]| crate::draw_order::vertex([x, -1.0, z], [0.0, 1.0, 0.0], 40, 0))
        .to_vec();
    for v in &mut ir.vertices {
        v.scenery_class = SCENERY_TERRAIN;
    }
    crate::draw_order::push_mesh(&mut ir, GROUND_NODE, 4, &[0, 1, 2, 0, 2, 3], false);
    let empty = NodeKind::Mesh {
        vertex_offset: u32::try_from(ir.vertices.len()).unwrap(),
        vertex_count: 0,
        index_offset: u32::try_from(ir.indices.len()).unwrap(),
        index_count: 0,
        is_decal: false,
    };
    // The wall, then a face turned away from every eye below, which only sizes the box.
    let mesh = |shape: u16, colour: u8, back: f32| {
        let vertices = [
            [-20.0, 0.0, 0.0],
            [20.0, 0.0, 0.0],
            [20.0, 20.0, 0.0],
            [-20.0, 20.0, 0.0],
            [-1.0, 1.0, back],
            [1.0, 1.0, back],
            [0.0, 2.0, back],
        ]
        .map(|position| {
            let mut v = crate::draw_order::vertex(position, [0.0, 0.0, 1.0], colour, 0);
            v.scenery_class = SCENERY_PROP;
            v
        })
        .to_vec();
        SharedMesh {
            authored: false,
            shape,
            vertices,
            indices: vec![0, 2, 1, 0, 3, 2, 4, 5, 6],
            rank_sphere: None,
        }
    };
    let mut meshes = vec![mesh(SEEN_SHAPE, 45, 8.0), mesh(HIDDEN_SHAPE, 60, -8.0)];
    if !seen_first {
        meshes.reverse();
    }
    let nodes = [0, 1]
        .map(|mesh| UnbakedNode {
            node: ir.allocate_node(
                "WORLD_GATED",
                None,
                glam::Mat4::IDENTITY.to_cols_array(),
                VisibilityCondition::Always,
                empty.clone(),
            ),
            mesh,
            pos: [0.0; 3],
            base_y: 0.0,
            rank_sphere_at: 0,
        })
        .to_vec();
    let props = UnbakedProps { meshes, nodes };
    let mut world = world_of(ir);
    world.bounds = props.baked_extent(&world.ir).unwrap();
    world.unbaked = props;
    world
}

/// Two props that share a wall show the one on the visible side, whatever their node order: from
/// every eye in the modern look, and from one in the classic and diagnostic looks.
#[test]
fn tied_props_show_the_visible_one_from_every_eye() {
    common::gpu_test(|| {
        let renderer = |world: World, look: Look| {
            let scene = FilmScene::new(timeline(Vec::new()), HashMap::new(), Some(world));
            let options = RenderOptions {
                look,
                ..RenderOptions::default()
            };
            let test = common::gpu_or_skip_offscreen(&scene, Offscreen::new(960, 720), options)?;
            Some((scene, test))
        };
        // Metres out, and radians off the wall's normal across and upwards.
        let eyes = [12.0_f32, 31.0, 77.0, 190.0, 440.0]
            .into_iter()
            .flat_map(|far| {
                [
                    (0.0, 0.05),
                    (0.4, 0.3),
                    (-0.9, 0.15),
                    (1.2, 0.6),
                    (-0.2, 1.1),
                ]
                .map(|(across, up): (f32, f32)| (far, across, up))
            });
        let eye_at = |scene: &FilmScene, (far, across, up): (f32, f32, f32)| {
            let mut frame = scene.frame(0.0);
            frame.view.target = [0.0, 10.0, 0.0];
            frame.view.eye = [
                far * across.sin() * up.cos(),
                10.0 + far * up.sin(),
                far * across.cos() * up.cos(),
            ];
            frame
        };
        for seen_first in [true, false] {
            let Some((scene, mut test)) = renderer(tied_world(seen_first), Look::Modern) else {
                return;
            };
            for eye in eyes.clone() {
                let page = test.draw(&eye_at(&scene, eye));
                let count = |shape: u16| {
                    let word = u32::from(shape) + 1;
                    page.shapes().iter().filter(|&&s| s == word).count()
                };
                let case = format!("seen first {seen_first}, eye {eye:?}");
                assert_eq!(count(HIDDEN_SHAPE), 0, "{case}: the hidden prop shows");
                assert!(count(SEEN_SHAPE) > 100, "{case}: the wall draws");
            }

            for look in [Look::Mode13h, Look::Diagnostic] {
                let Some((scene, mut test)) = renderer(tied_world(seen_first), look) else {
                    return;
                };
                let page = test.draw(&eye_at(&scene, (31.0, 0.4, 0.3)));
                let count = |shape: u16| {
                    let word = u32::from(shape) + 1;
                    page.shapes().iter().filter(|&&s| s == word).count()
                };
                let case = format!("seen first {seen_first}, {look:?}");
                assert_eq!(count(HIDDEN_SHAPE), 0, "{case}: the hidden prop shows");
                assert!(count(SEEN_SHAPE) > 100, "{case}: the wall draws");
            }
        }
    })
}

/// A close actor of a coarse shape is floored in the shape's own register unit, `2^(1 - scale)`
/// m, not the finer unit of its distance: a sheet of scale 4 just below the eye ends on another
/// row than the same sheet of scale 11, and from 1024 m the two draw alike.
#[test]
fn a_close_coarse_actor_is_floored_in_its_own_unit() {
    use crate::draw_order::film_looking_at;
    common::gpu_test(|| {
        // The top row of a sheet `depth` m long, `near` m ahead of an eye `up` m above it.
        let far_row = |scale_index: u8, up: f32, near: f32, depth: f32| {
            let mut ir = triangle("TRI", VisibilityCondition::Always);
            let corner = |x: f32, z: f32| SodVertex {
                position: [x, 0.0, z],
                normal: [0.0, 1.0, 0.0],
                floor_bias: 0.5,
                ..ir.vertices[0]
            };
            let half = near;
            ir.vertices = vec![
                corner(-half, 0.0),
                corner(half, 0.0),
                corner(half, -depth),
                corner(-half, -depth),
            ];
            // Both windings, so the sheet draws whichever way it projects.
            ir.indices = vec![0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0];
            ir.nodes[0].kind = NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 4,
                index_offset: 0,
                index_count: 12,
                is_decal: false,
            };
            ir.register_tape.scale_index = scale_index;
            let mut actor = actor_at(0.0, 0);
            actor.position_meters = [0.0, 0.0, -near];
            let film = film_looking_at([0.0, up, 0.0], [0.0, up, -1000.0], vec![actor], 0x002D);
            let shapes = HashMap::from([(SHAPE_ID, common::as_decoded(ir))]);
            let scene = FilmScene::new(film, shapes, None);
            let mut test = common::gpu_or_skip_offscreen(
                &scene,
                Offscreen::default(),
                RenderOptions::default(),
            )?;
            let page = test.draw(&scene.frame(0.0));
            let width = page.width() as usize;
            let first = page
                .layers()
                .iter()
                .position(|&layer| layer != LAYER_NONE)
                .expect("the sheet is on the page");
            Some(first / width)
        };
        let (Some(coarse), Some(fine)) = (far_row(4, 0.2, 1.0, 4.0), far_row(11, 0.2, 1.0, 4.0))
        else {
            return;
        };
        assert_ne!(coarse, fine, "the close sheet");
        assert_eq!(
            far_row(4, 200.0, 1100.0, 900.0),
            far_row(11, 200.0, 1100.0, 900.0),
            "the far sheet"
        );
    });
}

#[test]
fn an_unchanged_second_frame_reuses_the_world_stream() {
    common::gpu_test(|| {
        let quad = |z: f32, index: u8| {
            let vertices = [[-10.0, z - 10.0], [10.0, z - 10.0], [10.0, z], [-10.0, z]]
                .map(|[x, z]| ground_vertex(x, z, index, UNSHADED, SCENERY_TERRAIN))
                .to_vec();
            (vertices, vec![0, 1, 2, 0, 2, 3])
        };
        let scene = ground_world(vec![quad(-20.0, FIRST), quad(-35.0, SECOND)]);
        let Some(mut test) = common::gpu_or_skip(&scene) else {
            return;
        };
        let frame = scene.frame(0.0);
        let page1 = test.draw(&frame);
        let first = test.renderer.stream_bytes().expect("a world streams");
        assert!(first.streamed > 0);
        let page2 = test.draw(&frame);
        let second = test.renderer.stream_bytes().expect("a world streams");
        assert_eq!(
            second, first,
            "unchanged second frame must skip restage/write"
        );
        assert!(page1 == page2, "cached frame renders identical pixels");
    });
}

#[test]
fn world_stream_cache_invalidates_on_camera_world_override_and_labels() {
    common::gpu_test(|| {
        let quad = |z: f32, index: u8| {
            let vertices = [[-10.0, z - 10.0], [10.0, z - 10.0], [10.0, z], [-10.0, z]]
                .map(|[x, z]| ground_vertex(x, z, index, UNSHADED, SCENERY_TERRAIN))
                .to_vec();
            (vertices, vec![0, 1, 2, 0, 2, 3])
        };
        let mut scene = ground_world(vec![quad(-20.0, FIRST)]);
        let Some(mut test) = common::gpu_or_skip(&scene) else {
            return;
        };
        let frame = scene.frame(0.0);
        let page_world = test.draw(&frame);
        let b1 = test.renderer.stream_bytes().expect("a world streams");
        assert!(b1.streamed > 0);

        // Moving camera invalidates cache.
        let mut moved = frame.clone();
        moved.view.eye[0] += 1.0;
        let page_moved = test.draw(&moved);
        let b2 = test.renderer.stream_bytes().expect("a world streams");
        assert!(b2.streamed > b1.streamed, "moved camera must miss cache");
        let mut fresh = common::gpu_or_skip(&scene).expect("a second renderer");
        assert!(
            fresh.draw(&moved) == page_moved,
            "a moved camera draws what a fresh renderer draws"
        );

        // Toggling frame.world true -> false -> true clears and restores world.
        let mut no_world = frame.clone();
        no_world.world = false;
        let page_empty = test.draw(&no_world);
        assert!(page_empty != page_world, "world=false must draw no world");
        let page_restored = test.draw(&frame);
        assert!(
            page_restored == page_world,
            "world=true after false must restore world"
        );
        let b3 = test.renderer.stream_bytes().expect("a world streams");
        assert!(b3.streamed > b2.streamed, "world toggle must miss cache");

        // swap_world invalidates cache.
        let (v, i) = quad(-20.0, SECOND);
        let mut other_ir = SodModelIr::new("WORLD_SCENERY");
        let root = other_ir.allocate_node(
            "WORLD_BASE",
            None,
            glam::Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::TransformGroup,
        );
        other_ir.allocate_node(
            GROUND_NODE,
            Some(root),
            glam::Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: u32::try_from(v.len()).unwrap(),
                index_offset: 0,
                index_count: u32::try_from(i.len()).unwrap(),
                is_decal: false,
            },
        );
        other_ir.vertices = v;
        other_ir.indices = i;
        other_ir.root_nodes = vec![root];
        let mut other_world = world_of(other_ir);
        let other_planned = stunt_render::PlannedWorld::take_from(&mut other_world, Look::Mode13h);
        scene.swap_world(other_world).expect("swaps world");
        drop(test.renderer.swap_world(&scene, other_planned));
        let page_swapped = test.draw(&frame);
        assert!(
            page_swapped != page_world,
            "swap_world must invalidate cached world stream"
        );
    });
}

/// The shape of [`one_prop_scene`]'s prop.
const ONE_PROP_SHAPE: u16 = 0x101;

/// A 6 m square of `index` standing on the origin, facing +z, drawn from both sides.
fn square_prop(index: u8) -> SodModelIr {
    let mut ir = SodModelIr::new("PROP");
    ir.vertices = [[-3.0, 0.0], [3.0, 0.0], [3.0, 6.0], [-3.0, 6.0]]
        .map(|[x, y]| SodVertex {
            position: [x, y, 0.0],
            normal: [0.0, 0.0, 1.0],
            palette_index: index,
            flags: 0,
            scenery_class: stunt_core::contracts::SCENERY_PROP,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        })
        .to_vec();
    ir.indices = vec![0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0];
    let root = ir.allocate_node(
        "ROOT",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 4,
            index_offset: 0,
            index_count: 12,
            is_decal: false,
        },
    );
    ir.root_nodes = vec![root];
    ir
}

/// A built world holding one placement, [`square_prop`] of [`FIRST`] 20 m ahead, over ground.
fn one_prop_scene() -> FilmScene {
    use stunt_core::sod::ShadeLight;
    use stunt_core::world::{LodSpan, WorldInputs, build_world};

    // Minimal SP_POS(0, 0, -20) -> SP_LEAF(ONE_PROP_SHAPE).
    let words: [i32; 8] = [0, 0, 0, 0, -20, 12, 10, i32::from(ONE_PROP_SHAPE)];
    let scenery: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let shapes = HashMap::from([(ONE_PROP_SHAPE, common::as_decoded(square_prop(FIRST)))]);
    let world = build_world(
        &WorldInputs {
            anchors: &[],
            map: None,
            scenery: Some(scenery.as_slice().into()),
            view_eyes: &[],
            max_zoom: 1.0,
            lod_spans: &LodSpan::path(&[], 1, 0.804),
            scenery_detail: 1,
            anchored_shapes: &HashMap::new(),
            stand_ins: None,
            light: ShadeLight::default(),
        },
        &shapes,
    )
    .expect("synthetic world builds");
    FilmScene::new(timeline_over_ground(), shapes, Some(world))
}

#[test]
fn world_stream_cache_keeps_placement_override_and_misses_on_labels() {
    use stunt_core::scene::{OverrideTarget, ShapeOverride};
    common::gpu_test(|| {
        let mut scene = one_prop_scene();
        let Some(mut test) = common::gpu_or_skip(&scene) else {
            return;
        };
        let frame = scene.frame(0.0);
        // Prime cache without picking/labels.
        let page_orig = test.draw(&frame);
        let b0 = test.renderer.stream_bytes().expect("a world streams");
        // Enable picking after an unlabelled cached frame -> must populate candidates.
        test.renderer.set_picking(&scene, true);
        drop(test.draw(&frame));
        assert!(
            test.renderer.pick(160.0, 100.0, 320.0, 200.0).is_some(),
            "enabling picking after cached frame must still populate placement candidates"
        );
        // Override the placement and verify both first and second unchanged frames draw stand-in.
        scene.set_override(Some(ShapeOverride {
            target: OverrideTarget::Placement(0),
            shape: ONE_PROP_SHAPE,
            ir: square_prop(SECOND),
            stream: None,
        }));
        test.renderer.set_override(&scene);
        let page_ovr1 = test.draw(&scene.frame(0.0));
        let b1 = test.renderer.stream_bytes().expect("a world streams");
        let page_ovr2 = test.draw(&scene.frame(0.0));
        let b2 = test.renderer.stream_bytes().expect("a world streams");
        assert!(page_ovr1 != page_orig, "override must change rendered page");
        let mut fresh = common::gpu_or_skip(&scene).expect("a second renderer");
        fresh.renderer.set_picking(&scene, true);
        fresh.renderer.set_override(&scene);
        assert!(
            fresh.draw(&scene.frame(0.0)) == page_ovr1,
            "an overridden frame draws what a fresh renderer draws"
        );
        assert!(
            page_ovr2 == page_ovr1,
            "second unchanged frame under override must keep drawing stand-in"
        );
        assert_eq!(b2, b1, "second unchanged frame under override hits cache");
        assert!(b1.streamed > b0.streamed, "override must miss cache");
    });
}

/// An actor of no shape, which only gives a sprite the depth the walk places it by.
fn undrawn_actor() -> stunt_core::scene::ActorDraw {
    stunt_core::scene::ActorDraw {
        source: stunt_core::scene::DrawSource::Actor(0),
        shape_id: 0,
        world_matrix: glam::Mat4::IDENTITY.to_cols_array(),
        rotation: None,
        position: [0.0, 0.0, -10.0],
        state_mask: 0,
        distance: 10.0,
        shadow_matrix: None,
        still_shadow_matrix: None,
        shadow_only: false,
        culled: false,
        light: stunt_core::sod::ShadeLight::default(),
        bank: stunt_core::sod::AngleBank::REST,
    }
}

#[test]
fn world_stream_cache_misses_when_placed_sprite_after_list_changes() {
    use stunt_core::scene::SpriteDraw;
    use stunt_core::sprite::SpriteImage;
    common::gpu_test(|| {
        const IMG: u16 = 7;
        let quad = |z: f32, index: u8| {
            let vertices = [[-10.0, z - 10.0], [10.0, z - 10.0], [10.0, z], [-10.0, z]]
                .map(|[x, z]| ground_vertex(x, z, index, UNSHADED, SCENERY_TERRAIN))
                .to_vec();
            (vertices, vec![0, 1, 2, 0, 2, 3])
        };
        let mut ir = SodModelIr::new("WORLD_SCENERY");
        let root = ir.allocate_node(
            "WORLD_BASE",
            None,
            glam::Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::TransformGroup,
        );
        let (v, i) = quad(-20.0, FIRST);
        ir.allocate_node(
            GROUND_NODE,
            Some(root),
            glam::Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: u32::try_from(v.len()).unwrap(),
                index_offset: 0,
                index_count: u32::try_from(i.len()).unwrap(),
                is_decal: false,
            },
        );
        ir.vertices = v;
        ir.indices = i;
        ir.root_nodes = vec![root];
        let image = SpriteImage {
            width: 1,
            height: 1,
            pixels: vec![SECOND],
        };
        let scene = FilmScene::new(timeline_over_ground(), HashMap::new(), Some(world_of(ir)))
            .with_images(HashMap::from([(IMG, image)]));
        let Some(mut test) = common::gpu_or_skip(&scene) else {
            return;
        };
        let dummy_actor = undrawn_actor();
        let sprite = SpriteDraw {
            image_id: IMG,
            centre: [0.0, 1.0, -10.0],
            size: 2.0,
            actor: 0,
            after: Some(vec![0]),
            blend: None,
        };
        let mut with_a = scene.frame(0.0);
        with_a.actors.push(dummy_actor.clone());
        with_a.sprites.push(sprite.clone());
        drop(test.draw(&with_a));
        let b1 = test.renderer.stream_bytes().expect("a world streams");

        let mut with_b = scene.frame(0.0);
        with_b.actors.push(dummy_actor);
        let mut sprite_b = sprite;
        sprite_b.after = Some(vec![0, 1]);
        with_b.sprites.push(sprite_b);
        drop(test.draw(&with_b));
        let b2 = test.renderer.stream_bytes().expect("a world streams");
        assert!(
            b2.streamed > b1.streamed,
            "changed after list must miss cache"
        );

        // Identical placed frame hits Stage 2 cache.
        drop(test.draw(&with_b));
        let b2_again = test.renderer.stream_bytes().expect("a world streams");
        assert_eq!(
            b2_again, b2,
            "unchanged placed frame must hit Stage 2 cache"
        );

        // Non-empty placed back to empty placed with identical camera must still draw the world.
        let empty_placed = scene.frame(0.0);
        let page_empty_placed = test.draw(&empty_placed);
        let b3 = test.renderer.stream_bytes().expect("a world streams");
        assert!(
            b3.streamed > b2.streamed,
            "transitioning placed non-empty -> empty must miss cache"
        );
        assert!(
            page_empty_placed.indices().iter().any(|&idx| idx == FIRST),
            "world geometry must remain drawn when placed becomes empty"
        );
    });
}
