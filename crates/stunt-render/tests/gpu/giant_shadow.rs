//! Pins where a giant ground shadow is drawn (ADR 0081): under the film's own camera, over what
//! the scenery walk draws before it and under what it draws after, whatever their depths, with
//! every actor over it; from a free camera, by depth.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common;
use crate::draw_order::{
    actor_at, assert_winners, both_ways, film_the_game_orders, painted_square, push_mesh,
    shoot_frame, vertex,
};
use crate::modern_sprite::block;
use crate::scene_renderer::world_of;

use stunt_core::contracts::{
    ActorTransform, SCENERY_PROP, SCENERY_TERRAIN, ShapeSprite, SodModelIr, VisibilityCondition,
};
use stunt_core::scene::{FilmScene, GiantShadow, SceneFrame, SpriteDraw};
use stunt_core::sod::{DecodeMode, OP_COLOR, OP_ID, OP_POLYZ, OP_RETURN, OP_VECTORS, decode_sod};
use stunt_core::world::{
    ArenaSpan, FacingProp, GateNode, MeshSpans, PlacementRecord, ScnNode, TerrainRun, World,
};
use stunt_render::{Explosions, Look, ModernEffects, Offscreen, RenderOptions};

/// The looks that draw actors in the game's order.
const GAME_LOOKS: [Look; 2] = [Look::Mode13h, Look::Modern];

/// Shape ids: the giant casters', the actor's, the view-facing props' and an explosion's.
const GIANT: u16 = 21;
const ACTOR: u16 = 22;
const FACING: u16 = 23;
const BLAST: u16 = 0x0107;
/// A sprite's image.
const IMAGE: u16 = 7;

/// Palette indices: a shadow's, and one for each thing it is drawn against.
const SHADOW: u8 = 0;
const BEFORE: u8 = 40;
const AFTER: u8 = 90;
const FACING_BEFORE: u8 = 25;
const FACING_AFTER: u8 = 196;
const PLANE: u8 = 45;
const SPRITE: u8 = 60;
const PATCH: u8 = 75;

/// The casters' distance ahead of the eye: a placement whose own distance is less is walked
/// after their shadows.
const SHADOW_AT: f32 = 150.0;

/// Probe points at the middle of what [`yard`] stands. The things walked before the shadow
/// stand on it, nearer the eye; those walked after it lie under it.
const WALL_BEFORE: [f32; 3] = [-30.0, 5.0, 100.0];
const WALL_AFTER: [f32; 3] = [-36.0, -10.0, 200.0];
const PROP_BEFORE: [f32; 3] = [-10.0, 5.0, 100.0];
const PROP_AFTER: [f32; 3] = [15.0, -10.0, 200.0];
const PLANE_AT: [f32; 3] = [30.0, -5.0, 100.0];
/// Ground with nothing on it, and two free places for a sprite, on the shadow and under it.
const BARE: [f32; 3] = [5.0, 0.0, 100.0];
const ON_SHADOW: [f32; 3] = [15.0, 5.0, 100.0];
const UNDER_SHADOW: [f32; 3] = [5.0, -10.0, 200.0];

/// An upright square of half-width 4 m round `at`, wound both ways, added to `ir`'s arrays in `index`.
fn push_wall(ir: &mut SodModelIr, at: [f32; 3], index: u8) {
    let b = u32::try_from(ir.vertices.len()).unwrap();
    let corners = [(-4.0, -4.0), (-4.0, 4.0), (4.0, 4.0), (4.0, -4.0)];
    ir.vertices.extend(corners.map(|(x, y)| {
        let position = [at[0] + x, at[1] + y, at[2]];
        vertex(position, [0.0, 0.0, -1.0], index, SCENERY_PROP)
    }));
    ir.indices.extend(both_ways(b));
}

/// An upright terrain patch of half-width 4 m round `at`, facing the eye, added to `ir`'s arrays.
fn push_patch(ir: &mut SodModelIr, at: [f32; 3]) {
    let b = u32::try_from(ir.vertices.len()).unwrap();
    let corners = [(-4.0, -4.0), (-4.0, 4.0), (4.0, 4.0), (4.0, -4.0)];
    ir.vertices.extend(corners.map(|(x, y)| {
        let position = [at[0] + x, at[1] + y, at[2]];
        vertex(position, [0.0, 0.0, -1.0], PATCH, SCENERY_TERRAIN)
    }));
    ir.indices.extend([0, 2, 1, 0, 3, 2].map(|i| b + i));
}

/// The placement of a wall at `position` whose indices begin at `start`.
fn wall_record(position: [f32; 3], start: u32) -> PlacementRecord {
    PlacementRecord {
        shape: 1,
        position,
        raw: [0; 3],
        node: ScnNode(1),
        stand_in: false,
        path: None,
        collision: None,
        drawn: true,
        mesh: Some(MeshSpans {
            base: ArenaSpan {
                start,
                end: start + 12,
            },
            decal: ArenaSpan::default(),
            nodes: ArenaSpan::default(),
        }),
    }
}

/// The four props, in the records' order: a wall and a view-facing prop walked before the
/// shadow, then one of each walked after it.
fn yard_world() -> World {
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    push_wall(&mut ir, WALL_BEFORE, BEFORE);
    push_wall(&mut ir, WALL_AFTER, AFTER);
    let all = std::mem::take(&mut ir.indices);
    push_mesh(&mut ir, "WORLD_BASE", 8, &all, false);
    let mut world = world_of(ir);
    let record = |shape, position, ahead: i32, mesh: Option<u32>| {
        let wall = wall_record(position, mesh.unwrap_or_default());
        PlacementRecord {
            shape,
            raw: [0, 0, ahead],
            mesh: wall.mesh.filter(|_| mesh.is_some()),
            ..wall
        }
    };
    world.placements.records = vec![
        record(1, WALL_BEFORE, 170, Some(0)),
        record(FACING, PROP_BEFORE, 160, None),
        record(1, WALL_AFTER, 140, Some(12)),
        record(FACING + 1, PROP_AFTER, 130, None),
    ];
    world.view_facing = [(FACING, PROP_BEFORE), (FACING + 1, PROP_AFTER)]
        .map(|(shape, position)| FacingProp {
            shape,
            position,
            node: GateNode::ROOT,
            reach: None,
        })
        .to_vec();
    world
}

/// A level square 2,000 m across whose header says so.
fn giant() -> SodModelIr {
    let mut words: Vec<u16> = vec![OP_ID, 1_000, 0, 0, 0, OP_VECTORS, 4, 0];
    for (x, z) in [
        (-1_000i16, -1_000i16),
        (-1_000, 1_000),
        (1_000, 1_000),
        (1_000, -1_000),
    ] {
        words.extend([x.cast_unsigned(), 0, z.cast_unsigned()]);
    }
    words.extend([OP_COLOR, 31, OP_POLYZ, 4, 0, 12, 24, 36, OP_RETURN]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "GIANT", None, DecodeMode::Strict).expect("the giant decodes")
}

/// `casters` giants 500 m up over [`yard_world`], and a small actor nearer the eye, under the
/// shadow, seen from 20 m up; then `more` actors.
fn yard(casters: u32, more: Vec<ActorTransform>) -> FilmScene {
    yard_in(yard_world(), casters, more)
}

/// [`yard`] over `world`.
fn yard_in(world: World, casters: u32, more: Vec<ActorTransform>) -> FilmScene {
    let mut actors: Vec<ActorTransform> = (0..casters)
        .map(|id| ActorTransform {
            casts_shadow: true,
            ..actor_at(id, GIANT, [0.0, 500.0, SHADOW_AT])
        })
        .collect();
    actors.push(actor_at(casters, ACTOR, PLANE_AT));
    actors.extend(more);
    let facing = |index| {
        let mut ir = SodModelIr::new("FACING");
        push_wall(&mut ir, [0.0; 3], index);
        let all = std::mem::take(&mut ir.indices);
        push_mesh(&mut ir, "FACING", 4, &all, false);
        ir
    };
    let mut blast = SodModelIr::new("BLAST");
    blast.sprites.push(ShapeSprite {
        anchor: [0.0; 3],
        size: 8.0,
        selector: 0x16,
        frames: vec![0x1F10, 0x1F11],
        visibility: VisibilityCondition::Always,
    });
    let shapes = HashMap::from([
        (GIANT, giant()),
        (ACTOR, painted_square(4.0, 0.0, PLANE)),
        (FACING, facing(FACING_BEFORE)),
        (FACING + 1, facing(FACING_AFTER)),
        (BLAST, blast),
    ]);
    FilmScene::new(film_the_game_orders(20.0, actors), shapes, Some(world))
        .with_images(HashMap::from([(IMAGE, block(SPRITE))]))
        .with_blasts()
}

/// Asserts the winners of `frame` in both of [`GAME_LOOKS`].
fn assert_shows(label: &str, scene: &FilmScene, frame: &SceneFrame, want: &[([f32; 3], u8)]) {
    for look in GAME_LOOKS {
        let Some(shot) = shoot_frame(scene, look, Offscreen::default(), frame, false) else {
            return;
        };
        assert_winners(&format!("{label}, {look:?}"), &shot, want);
    }
}

#[test]
fn a_giant_shadow_covers_what_the_walk_draws_before_it_alone() {
    common::gpu_test(|| {
        let scene = yard(1, Vec::new());
        let frame = scene.frame(0.0);
        let placed = GiantShadow {
            actor: 0,
            after: vec![2, 3],
            facing_after: vec![1],
            terrain_after: Vec::new(),
        };
        assert_eq!(frame.giant_shadows, [placed]);
        let want = [
            (BARE, SHADOW),
            (WALL_BEFORE, SHADOW),
            (PROP_BEFORE, SHADOW),
            (WALL_AFTER, AFTER),
            (PROP_AFTER, FACING_AFTER),
            (PLANE_AT, PLANE),
        ];
        assert_shows("film camera", &scene, &frame, &want);
    });
}

/// A raised patch goes before or after the shadow with its area, whatever its depth.
#[test]
fn a_giant_shadow_covers_the_terrain_the_walk_draws_before_it_alone() {
    common::gpu_test(|| {
        // Two patches where the walls stand, then the walls' props moved behind them.
        let mut ir = SodModelIr::new("WORLD_SCENERY");
        for at in [WALL_BEFORE, WALL_AFTER] {
            push_patch(&mut ir, at);
        }
        push_wall(&mut ir, PROP_BEFORE, BEFORE);
        let all = std::mem::take(&mut ir.indices);
        push_mesh(&mut ir, "WORLD_BASE", 12, &all, false);
        let mut world = world_of(ir);
        world.terrain_runs = [(0, 4), (4, 9)]
            .map(|(first_vertex, area)| TerrainRun {
                first_vertex,
                area,
                across: vec![None; 4],
            })
            .to_vec();
        world.placements.records = vec![wall_record(PROP_BEFORE, 12)];
        let scene = yard_in(world, 1, Vec::new());
        let mut frame = scene.frame(0.0);
        for (terrain_after, near, far) in [
            (vec![], SHADOW, SHADOW),
            (vec![9], SHADOW, PATCH),
            (vec![4, 9], PATCH, PATCH),
        ] {
            let label = format!("after the shadow: {terrain_after:?}");
            frame.giant_shadows = vec![GiantShadow {
                actor: 0,
                after: Vec::new(),
                facing_after: Vec::new(),
                terrain_after,
            }];
            let want = [
                (WALL_BEFORE, near),
                (WALL_AFTER, far),
                (PROP_BEFORE, SHADOW),
            ];
            assert_shows(&label, &scene, &frame, &want);
        }
    });
}

/// A free camera has no walk, so the shadow hides what is under it and nothing standing on it.
#[test]
fn a_free_camera_draws_a_giant_shadow_by_depth() {
    common::gpu_test(|| {
        let scene = yard(1, Vec::new());
        let frame = scene.frame(0.0);
        for look in GAME_LOOKS {
            let Some(shot) = shoot_frame(&scene, look, Offscreen::default(), &frame, true) else {
                return;
            };
            let want = [
                (BARE, SHADOW),
                (WALL_BEFORE, BEFORE),
                (PROP_BEFORE, FACING_BEFORE),
                (WALL_AFTER, SHADOW),
                (PROP_AFTER, SHADOW),
            ];
            assert_winners(&format!("{look:?}"), &shot, &want);
        }
    });
}

/// Two giant shadows go one after the other, in the walk's order and not the actors'.
#[test]
fn a_second_giant_shadow_covers_what_follows_the_first() {
    common::gpu_test(|| {
        let scene = yard(2, Vec::new());
        let mut frame = scene.frame(0.0);
        let [later, earlier] = frame.giant_shadows.as_mut_slice() else {
            panic!("two giant shadows, got {:?}", frame.giant_shadows);
        };
        // The walls follow the second actor's shadow, and the far wall alone the first's.
        (earlier.after, earlier.facing_after) = (vec![0, 1, 2, 3], vec![0, 1]);
        (later.after, later.facing_after) = (vec![2, 3], vec![1]);
        let want = [
            (WALL_BEFORE, SHADOW),
            (PROP_BEFORE, SHADOW),
            (WALL_AFTER, AFTER),
            (PROP_AFTER, FACING_AFTER),
        ];
        assert_shows("two shadows", &scene, &frame, &want);
        // With both ahead of everything, every prop shows.
        for shadow in &mut frame.giant_shadows {
            (shadow.after, shadow.facing_after) = (vec![0, 1, 2, 3], vec![0, 1]);
        }
        let want = [
            (WALL_BEFORE, BEFORE),
            (PROP_BEFORE, FACING_BEFORE),
            (WALL_AFTER, AFTER),
            (PROP_AFTER, FACING_AFTER),
        ];
        assert_shows("both first", &scene, &frame, &want);
    });
}

/// A sprite shows over the shadow wherever the walk places it, under the props walked after the
/// shadow.
#[test]
fn a_giant_shadow_covers_no_sprite() {
    common::gpu_test(|| {
        let scene = yard(1, Vec::new());
        let with_sprite = |centre: [f32; 3], after: Option<Vec<u32>>| {
            let mut frame = scene.frame(0.0);
            frame.sprites.push(SpriteDraw {
                image_id: IMAGE,
                centre,
                size: 8.0,
                actor: 1,
                after,
                blend: None,
            });
            frame
        };
        let before = with_sprite(ON_SHADOW, Some(vec![1, 2, 3]));
        assert_shows("placed before", &scene, &before, &[(ON_SHADOW, SPRITE)]);
        let behind_wall = [-41.4, -14.5, 230.0];
        let hidden = with_sprite(behind_wall, Some(vec![1, 2, 3]));
        assert_shows("behind a wall", &scene, &hidden, &[(WALL_AFTER, AFTER)]);
        let after = with_sprite(UNDER_SHADOW, Some(vec![3]));
        assert_shows("placed after", &scene, &after, &[(UNDER_SHADOW, SPRITE)]);
        let unplaced = with_sprite(ON_SHADOW, None);
        assert_shows("unplaced", &scene, &unplaced, &[(ON_SHADOW, SPRITE)]);
    });
}

#[test]
fn an_explosion_shows_over_a_giant_shadow() {
    common::gpu_test(|| {
        let blast = ActorTransform {
            joint_angles_bam: vec![(0, 0x8000)],
            ..actor_at(2, BLAST, ON_SHADOW)
        };
        let scene = yard(1, vec![blast]);
        let with = scene.frame(0.0);
        assert_eq!((with.blasts.len(), with.giant_shadows.len()), (1, 1));
        let mut without = with.clone();
        without.blasts.clear();
        for explosions in [Explosions::Spheres, Explosions::TexturedFacets] {
            let options = RenderOptions {
                look: Look::Modern,
                effects: ModernEffects {
                    explosions,
                    ..ModernEffects::default()
                },
                ..RenderOptions::default()
            };
            let page = Offscreen::new(320, 240);
            let Some(mut test) = common::gpu_or_skip_offscreen(&scene, page, options) else {
                return;
            };
            let (fire, bare) = (test.draw(&with), test.draw(&without));
            let changed = fire
                .rgba()
                .chunks_exact(4)
                .zip(bare.rgba().chunks_exact(4))
                .filter(|(a, b)| a != b)
                .count();
            assert!(changed > 100, "{explosions:?}: {changed} pixels of fire");
        }
    });
}
