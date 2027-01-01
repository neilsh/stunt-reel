//! Pins the modern look's outlines of our own world props (#3518): a part wider than about a
//! pixel loses them, a thinner one keeps them, however the world draws it, and the other looks
//! are untouched.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common;
use crate::draw_order::{film_looking_at, shoot_at};
use crate::scene_renderer::world_of;

use stunt_core::contracts::{
    Activation, CameraTransform, EmissiveMaterial, NodeKind, PaletteControls, SCENERY_PROP,
    SodModelIr, SodVertex, VERTEX_FLAG_NO_OUTLINE, VERTEX_FLAG_PRESHADED, VisibilityCondition,
};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{DecodeMode, OP_COLOR, OP_ID, OP_POLYZ, OP_RETURN, OP_VECTORS, decode_sod};
use stunt_core::world::{SharedMesh, UnbakedNode, UnbakedProps, World};
use stunt_render::{
    LAYER_NONE, Look, ModernEffects, Offscreen, PlannedWorld, RenderOptions, RenderedPage,
};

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

/// A flat quad from `x0` to `x1` and `far` to `near` along `z` at `y = 0`, facing up.
fn slab(x0: f32, x1: f32, far: f32, near: f32) -> Vec<[f32; 3]> {
    vec![
        [x0, 0.0, near],
        [x0, 0.0, far],
        [x1, 0.0, far],
        [x1, 0.0, near],
    ]
}

/// A film looking level down `-z` from 2 m up.
fn level_film() -> stunt_core::flm::FilmTimeline {
    film_looking_at(
        [0.0, 2.0, 0.0],
        [0.0, 2.0, -10.0],
        Vec::new(),
        PaletteControls::default().sky,
    )
}

fn flat_vertex(position: [f32; 3], scenery_class: u8) -> SodVertex {
    SodVertex {
        position,
        normal: [0.0, 1.0, 0.0],
        palette_index: 40,
        flags: 4,
        scenery_class,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    }
}

/// The 1280x960 page of `level_film` with one flat placed prop, ours or the game's. `None`
/// without a GPU.
fn placed_slab(corners: Vec<[f32; 3]>, ours: bool) -> Option<RenderedPage> {
    placed_page(corners, vec![0, 1, 2, 0, 2, 3], ours)
}

/// [`placed_slab`] with its triangles given.
fn placed_page(corners: Vec<[f32; 3]>, indices: Vec<u32>, ours: bool) -> Option<RenderedPage> {
    let vertices = corners
        .into_iter()
        .map(|p| flat_vertex(p, SCENERY_PROP))
        .collect();
    node_page(vertices, indices, ours, false)
}

/// The page of [`placed_slab`] with one placed prop of `vertices` under one node.
fn node_page(
    vertices: Vec<SodVertex>,
    indices: Vec<u32>,
    ours: bool,
    is_decal: bool,
) -> Option<RenderedPage> {
    let mesh = SharedMesh {
        shape: 0x31,
        authored: ours,
        vertices,
        indices,
        rank_sphere: None,
    };
    let mut ir = SodModelIr::new("WORLD");
    let identity = glam::Mat4::IDENTITY.to_cols_array();
    let node = ir.allocate_node(
        "WORLD_PROP",
        None,
        identity,
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 0,
            index_offset: 0,
            index_count: 0,
            is_decal,
        },
    );
    ir.root_nodes.push(node);
    let mut world = world_of(ir);
    world.unbaked = UnbakedProps {
        meshes: vec![mesh],
        nodes: vec![UnbakedNode {
            node,
            mesh: 0,
            pos: [0.0; 3],
            base_y: 0.0,
            rank_sphere_at: 0,
        }],
    };
    world.bounds = world.unbaked.baked_extent(&world.ir).expect("a prop");
    let scene = FilmScene::new(level_film(), HashMap::new(), Some(world));
    let mut test =
        common::gpu_or_skip_offscreen(&scene, Offscreen::new(1280, 960), options(Look::Modern))?;
    Some(test.draw(&scene.frame(0.0)))
}

/// A strip 0.6 m wide running away from the eye is foreshortened along its length, not across
/// it: where it is 8 page pixels wide it has no outline of ours, as a placed prop.
#[test]
fn a_receding_part_of_ours_loses_its_outline_while_still_wide() {
    common::gpu_test(|| {
        let strip = || slab(-0.3, 0.3, -200.0, -4.0);
        let Some(ours) = placed_slab(strip(), true) else {
            return;
        };
        let game = placed_slab(strip(), false).expect("adapter");
        // 33 rows below the horizon the strip is about 70 m off.
        let width = |page: &RenderedPage| {
            let w = page.width() as usize;
            page.shapes()[513 * w..514 * w]
                .iter()
                .filter(|&&word| word != 0)
                .count()
        };
        let (ours, game) = (width(&ours), width(&game));
        assert!(ours > 4 && game >= ours + 2, "ours {ours}, game {game}");
    });
}

/// A strip 0.6 m wide across the view, 40 m off and 2 m below the eye, is seen nearly edge-on,
/// under a page pixel tall: it keeps its outline, as the game's does.
#[test]
fn a_part_of_ours_seen_edge_on_keeps_its_outline() {
    common::gpu_test(|| {
        let strip = || slab(-5.0, 5.0, -40.3, -39.7);
        let Some(ours) = placed_slab(strip(), true) else {
            return;
        };
        let game = placed_slab(strip(), false).expect("adapter");
        assert!(ours.shapes().iter().any(|&word| word != 0), "nothing drawn");
        assert!(ours.rgba() == game.rgba(), "the outline");
    });
}

/// A wide actor part of ours that reaches behind the eye has no outline along its far edge: it
/// draws from the same row as the part that stops short of the eye.
#[test]
fn a_wide_actor_part_reaching_behind_the_eye_loses_its_outline() {
    common::gpu_test(|| {
        let top_row = |near: f32| {
            // One winding, facing up at the eye above it.
            let page = actor_page(slab(-3.0, 3.0, -20.0, near), vec![0, 1, 2, 0, 2, 3])?;
            let w = page.width() as usize;
            let first = page.layers().iter().position(|&l| l != LAYER_NONE)?;
            Some(first / w)
        };
        let Some(front) = top_row(-4.0) else {
            return;
        };
        let behind = top_row(10.0).expect("adapter");
        assert_eq!(behind, front, "the far edge");
    });
}

/// A polygon with a corner far behind the eye is one piece on every row: its outline lies on
/// it, not beside it with a gap between (#3936).
#[test]
fn an_outline_crossing_the_eyes_plane_leaves_no_gap_beside_its_face() {
    common::gpu_test(|| {
        // A game's shape, so every polygon is outlined, with its last corner 200 m behind.
        let corners: [[i16; 3]; 4] = [[-1, 0, -6], [-4, 0, -30], [-3, 0, -30], [12, 0, 200]];
        let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 4, 0];
        words.extend(corners.iter().flatten().map(|&c| c.cast_unsigned()));
        words.extend([
            OP_COLOR,
            u16::from(LEFT),
            OP_POLYZ,
            4,
            0,
            12,
            24,
            36,
            OP_RETURN,
        ]);
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let ir = decode_sod(&bytes, "BEHIND", None, DecodeMode::Strict).expect("decodes");
        let scene = FilmScene::with_single_model(level_film(), ir);
        let Some(mut test) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::new(1280, 960), options(Look::Modern))
        else {
            return;
        };
        let page = test.draw(&scene.frame(0.0));
        let w = page.width() as usize;
        let mut rows = 0;
        for (y, row) in page.layers().chunks_exact(w).enumerate() {
            let drawn: Vec<usize> = (0..w).filter(|&x| row[x] != LAYER_NONE).collect();
            let (Some(&first), Some(&last)) = (drawn.first(), drawn.last()) else {
                continue;
            };
            rows += 1;
            assert_eq!(last - first + 1, drawn.len(), "a gap in row {y}");
        }
        assert!(rows > 100, "{rows} rows drawn");
    });
}

/// The sides of a box of no height, or of little height, are no thin part, so they leave no
/// outline round its wide top, as a placed prop and as an actor.
#[test]
fn the_sides_of_a_thin_slab_of_ours_leave_no_outline() {
    common::gpu_test(|| {
        // A square slab, and a long one with its short end to the eye, the end its top's
        // triangles meet by under half their longest edge.
        let slabs = [(1.0, -8.0), (0.5, -10.0)];
        for ((half, far), height, actor) in slabs.into_iter().flat_map(|shape| {
            [(0.0, false), (0.0, true), (0.005, false), (0.005, true)]
                .map(|(height, actor)| (shape, height, actor))
        }) {
            // The top, then the near side below its near edge.
            let mut corners = slab(-half, half, far, -6.0);
            corners.extend([
                [-half, -height, -6.0],
                [half, -height, -6.0],
                [half, 0.0, -6.0],
                [-half, 0.0, -6.0],
            ]);
            let indices = vec![0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6];
            let top: Vec<u32> = indices[..6].to_vec();
            let draw = |indices: Vec<u32>| {
                if actor {
                    actor_page(corners.clone(), indices)
                } else {
                    placed_page(corners.clone(), indices, true)
                }
            };
            let Some(boxed) = draw(indices) else {
                return;
            };
            let bare = draw(top).expect("adapter");
            // The side's fill is under a row of the page; an outline of it is a column wide,
            // over the top too.
            let changed = boxed
                .rgba()
                .chunks_exact(4)
                .zip(bare.rgba().chunks_exact(4))
                .filter(|(a, b)| a != b)
                .count();
            assert!(
                changed < 400,
                "{half} {height} {actor}: {changed} pixels differ"
            );
        }
    });
}

/// The 1280x960 page of `level_film` with one actor of ours. `None` without a GPU.
fn actor_page(corners: Vec<[f32; 3]>, indices: Vec<u32>) -> Option<RenderedPage> {
    let mut ir = SodModelIr::new("DECK");
    ir.vertices = corners.into_iter().map(|p| flat_vertex(p, 0)).collect();
    let (vertex_count, index_count) = (ir.vertices.len() as u32, indices.len() as u32);
    ir.indices = indices;
    let node = ir.allocate_node(
        "DECK",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count,
            index_offset: 0,
            index_count,
            is_decal: false,
        },
    );
    ir.root_nodes.push(node);
    let scene = FilmScene::with_single_model(level_film(), ir);
    let mut test =
        common::gpu_or_skip_offscreen(&scene, Offscreen::new(1280, 960), options(Look::Modern))?;
    Some(test.draw(&scene.frame(0.0)))
}

const LEFT: u8 = 40;
const RIGHT: u8 = 15;

/// A shape of two facets of different colours that share the slanted edge from vertex 0 to
/// vertex 1, the left one folded well back from the right.
fn two_facets() -> SodModelIr {
    let vertices: [[i16; 3]; 6] = [
        [-60, -300, 70],
        [60, 300, -70],
        [-210, -300, -190],
        [-90, 300, -330],
        [240, -300, 20],
        [360, 300, -120],
    ];
    let mut words: Vec<u16> = vec![OP_ID, 0, 0, 0, 0, OP_VECTORS, 6, 0];
    words.extend(vertices.iter().flatten().map(|&c| c.cast_unsigned()));
    // A register is 12 bytes: vertex `n` sits at `12 n`. Both wound clockwise from +z, so the
    // two cross the shared edge in opposite directions.
    for (colour, polygon) in [(LEFT, [2, 3, 1, 0]), (RIGHT, [0, 1, 5, 4])] {
        words.extend([OP_COLOR, u16::from(colour), OP_POLYZ, 4]);
        words.extend(polygon.map(|n: u16| n * 12));
    }
    words.push(OP_RETURN);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "TWOFACET", None, DecodeMode::Strict).expect("the facets decode")
}

/// The outlines of two faces along the edge they share show one colour along it, away from its
/// ends, in poses that show both faces, near edge-on and face-on ones included (#3573).
#[test]
fn a_shared_edges_outline_has_one_colour_in_the_modern_look() {
    common::gpu_test(|| {
        let ir = two_facets();
        let at = |n: usize| glam::Vec3::from_array(ir.vertices[n].position);
        // The shared edge's ends: the left facet's third and fourth corners.
        let (e0, e1) = (at(3), at(2));
        let size = e0.distance(e1);
        let (mut drawn, mut faults) = (0, Vec::new());
        let around = (-15..=15).flat_map(|yaw| {
            let (sin, cos) = (yaw as f32 * 6.0).to_radians().sin_cos();
            [(-0.45, 2.0), (-0.1, 3.0), (0.25, 4.5), (0.6, 2.5)]
                .map(|(rise, reach)| glam::Vec3::new(sin, rise, cos) * size * reach)
        });
        // Straight down the right facet's normal, where its fill lies as deep as its outline.
        let face_on = [2.0, 2.5, 3.0, 3.5, 4.5]
            .map(|reach| -glam::Vec3::from_array(ir.vertices[4].normal) * size * reach);
        for eye in around.chain(face_on) {
            // Both facets must face the eye, so that both outline the shared edge.
            let facing = |v: &SodVertex| {
                -glam::Vec3::from_array(v.normal)
                    .dot((eye - glam::Vec3::from_array(v.position)).normalize())
            };
            if facing(&ir.vertices[0]).min(facing(&ir.vertices[4])) < 0.03 {
                continue;
            }
            drawn += 1;
            let film = film_looking_at(
                eye.to_array(),
                [0.0; 3],
                Vec::new(),
                PaletteControls::default().sky,
            );
            let scene = FilmScene::with_single_model(film, ir.clone());
            let Some(shot) = shoot_at(&scene, Look::Modern, Offscreen::new(960, 720)) else {
                return;
            };
            let [a, b] = [e0, e1].map(|e| {
                let (x, y) = shot.screen(e.to_array());
                glam::Vec2::new(x, y)
            });
            let along = b - a;
            // Across the edge: along its minor screen axis.
            let across = if along.x.abs() >= along.y.abs() {
                glam::Vec2::Y
            } else {
                glam::Vec2::X
            };
            let steps = along.length() as usize;
            // Each side of the edge on its own, a pixel off it: a face that comes toward the
            // eye covers its side of the strip, all the way along.
            for side in [-0.7, 0.7] {
                let seen: Vec<Option<u8>> = (16..steps.saturating_sub(16))
                    .map(|k| {
                        let p = a + along * (k as f32 / steps as f32) + across * side;
                        shot.at((p.x as usize, p.y as usize))
                    })
                    .collect();
                assert!(seen.len() > 100, "the edge is {steps} pixels from {eye}");
                let count = |i: u8| seen.iter().filter(|&&s| s == Some(i)).count();
                let most = count(LEFT).max(count(RIGHT));
                // One pixel may sample across the colour boundary where the edge steps.
                if seen.len() - most > 1 {
                    faults.push((eye, side, seen.len() - most, seen.len()));
                }
            }
        }
        assert!(drawn >= 20, "{drawn} poses show both facets");
        assert!(faults.is_empty(), "(eye, side, other, of): {faults:?}");
    });
}

/// A strip 0.6 m wide across the view 40 m off, under a page pixel tall, over `under`: a
/// prop of ours whose one node is a decal, each corner changed by `paint`.
fn decal_strip(under: Vec<[f32; 3]>, paint: impl Fn(&mut SodVertex)) -> Option<RenderedPage> {
    let mut vertices: Vec<SodVertex> = under
        .into_iter()
        .map(|p| SodVertex {
            palette_index: 15,
            ..flat_vertex(p, SCENERY_PROP)
        })
        .collect();
    let first = vertices.len();
    vertices.extend(slab(-5.0, 5.0, -40.3, -39.7).into_iter().map(|p| {
        let mut v = flat_vertex(p, SCENERY_PROP);
        paint(&mut v);
        v
    }));
    let indices = (0..vertices.len() as u32)
        .step_by(4)
        .flat_map(|i| [i, i + 1, i + 2, i, i + 2, i + 3])
        .collect();
    assert_eq!(vertices.len(), first + 4);
    node_page(vertices, indices, true, true)
}

/// A mark under a pixel wide keeps its outline, alone and on another mark.
#[test]
fn a_thin_decal_of_ours_is_outlined_alone_and_on_a_decal() {
    common::gpu_test(|| {
        let crisp = |v: &mut SodVertex| v.flags |= VERTEX_FLAG_NO_OUTLINE;
        let Some(bare) = decal_strip(Vec::new(), |_| {}) else {
            return;
        };
        let bare_crisp = decal_strip(Vec::new(), crisp).expect("adapter");
        assert!(bare.rgba() != bare_crisp.rgba(), "no outline");
        let face = || slab(-8.0, 8.0, -60.0, -25.0);
        let marked = decal_strip(face(), |_| {}).expect("adapter");
        let marked_crisp = decal_strip(face(), crisp).expect("adapter");
        assert!(
            marked.rgba() != marked_crisp.rgba(),
            "no outline on a decal"
        );
    });
}

/// A decal's outline takes its mark's own colour, not its palette entry's.
#[test]
fn a_decal_outline_of_ours_takes_the_marks_own_colour() {
    common::gpu_test(|| {
        let red = |index| {
            move |v: &mut SodVertex| {
                v.true_colour = [200, 30, 30, 255];
                v.palette_index = index;
            }
        };
        let Some(first) = decal_strip(Vec::new(), red(40)) else {
            return;
        };
        let second = decal_strip(Vec::new(), red(15)).expect("adapter");
        assert!(first.rgba() == second.rgba(), "the palette shows");
    });
}

#[test]
fn an_outline_lit_at_its_corners_takes_its_faces_colour() {
    common::gpu_test(|| {
        for held in [Held::Baked, Held::Shared] {
            let Some(page) = shoot(props(2.0, false, held), Look::Modern) else {
                return;
            };
            let w = page.width() as usize;
            let row = page.height() as usize / 2;
            let covered: Vec<usize> = (row * w + w / 2..(row + 1) * w)
                .filter(|&n| page.shapes()[n] != 0)
                .collect();
            let (&first, &last) = (covered.first().unwrap(), covered.last().unwrap());
            let rgb = |n: usize| &page.rgba()[4 * n..4 * n + 3];
            let face = rgb((first + last) / 2);
            // The outermost pixels are the outline's: it reaches past the face's edge. The finish's
            // vignette may shade them apart from the middle by a level or two.
            for edge in [first, last] {
                let off = rgb(edge)
                    .iter()
                    .zip(face)
                    .map(|(a, b)| a.abs_diff(*b))
                    .max();
                assert!(off <= Some(4), "edge {:?} beside face {face:?}", rgb(edge));
            }
        }
    });
}

/// The page of one outlined flat quad of the game's, `vertex` applied to its corners, under
/// variable 13 `sky` with `effects`: upright and 2 m wide, `distance` widths of 8 m away, or with
/// `level` a strip of ground seen from 2 m up.
fn outlined_quad(
    vertex: impl Fn(&mut SodVertex),
    level: bool,
    distance: f32,
    sky: u16,
    effects: ModernEffects,
) -> Option<RenderedPage> {
    let corners = if level {
        slab(-1.0, 1.0, -30.0, -6.0)
    } else {
        let h = distance;
        vec![[-h, -h, 0.0], [-h, h, 0.0], [h, h, 0.0], [h, -h, 0.0]]
    };
    let vertices: Vec<SodVertex> = corners
        .into_iter()
        .map(|p| {
            let mut v = flat_vertex(p, SCENERY_PROP);
            if !level {
                v.normal = [0.0, 0.0, 1.0];
            }
            vertex(&mut v);
            v
        })
        .collect();
    let mut ir = SodModelIr::new("WORLD");
    ir.materials.intern(glow()).expect("room in the table");
    let identity = glam::Mat4::IDENTITY.to_cols_array();
    let empty = NodeKind::Mesh {
        vertex_offset: 0,
        vertex_count: 0,
        index_offset: 0,
        index_count: 0,
        is_decal: false,
    };
    let node = ir.allocate_node(
        "WORLD_PROP",
        None,
        identity,
        VisibilityCondition::Always,
        empty,
    );
    ir.root_nodes.push(node);
    let mut world = world_of(ir);
    world.unbaked = UnbakedProps {
        meshes: vec![SharedMesh {
            shape: 0x31,
            authored: false,
            vertices,
            indices: vec![0, 1, 2, 0, 2, 3],
            rank_sphere: None,
        }],
        nodes: vec![UnbakedNode {
            node,
            mesh: 0,
            pos: [0.0; 3],
            base_y: 0.0,
            rank_sphere_at: 0,
        }],
    };
    world.bounds = world.unbaked.baked_extent(&world.ir).expect("a prop");
    let film = if level {
        film_looking_at([0.0, 2.0, 0.0], [0.0, 2.0, -10.0], Vec::new(), sky)
    } else {
        film_looking_at([0.0, 0.0, 8.0 * distance], [0.0; 3], Vec::new(), sky)
    };
    let scene = FilmScene::new(film, HashMap::new(), Some(world));
    let options = RenderOptions {
        effects,
        ..options(Look::Modern)
    };
    let mut test = common::gpu_or_skip_offscreen(&scene, Offscreen::new(640, 480), options)?;
    Some(test.draw(&scene.frame(0.0)))
}

/// A material that always glows red.
fn glow() -> EmissiveMaterial {
    EmissiveMaterial {
        activation: Activation::Always,
        ..EmissiveMaterial::night([120, 0, 0])
    }
}

/// How far the outermost pixels of the quad on a row five eighths down, which are its outline's,
/// lie from the face just inside them, in the worst channel.
fn outline_difference(page: &RenderedPage) -> u8 {
    let w = page.width() as usize;
    let row = page.height() as usize * 5 / 8;
    let covered: Vec<usize> = (row * w..(row + 1) * w)
        .filter(|&n| page.shapes()[n] != 0)
        .collect();
    let (&first, &last) = (
        covered.first().expect("the quad"),
        covered.last().expect("the quad"),
    );
    let rgb = |n: usize| &page.rgba()[4 * n..4 * n + 3];
    [(first, first + 6), (last, last - 6)]
        .iter()
        .flat_map(|&(edge, face)| rgb(edge).iter().zip(rgb(face)))
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap_or(u8::MAX)
}

/// The corners' lighting matches the face's wherever an outline takes what its face does: by
/// night, on a glowing face, in the fog, under sun shadows with nothing casting one, and on water.
#[test]
fn an_outline_follows_its_face_by_night_in_fog_and_on_water() {
    common::gpu_test(|| {
        let day = PaletteControls::default().sky;
        let plain = ModernEffects::default();
        let shadows = ModernEffects {
            sun_shadows: true,
            ..ModernEffects::default()
        };
        let water = ModernEffects {
            detail: true,
            ..ModernEffects::default()
        };
        let pages = [
            (
                "night",
                outlined_quad(|v| v.palette_index = 213, false, 1.0, 0x4000, plain),
                4,
            ),
            (
                "glow",
                outlined_quad(|v| v.set_surface(glow_slot()), false, 1.0, day, plain),
                4,
            ),
            ("fog", outlined_quad(|_| {}, false, 600.0, day, plain), 4),
            (
                "sun shadows",
                outlined_quad(|_| {}, false, 1.0, day, shadows),
                4,
            ),
            // The face's ripples shade it apart from the smooth outline; without the sky the
            // outline is nearly twice as far off.
            (
                "water",
                outlined_quad(|v| v.palette_index = WATER_INDEX, true, 1.0, day, water),
                48,
            ),
        ];
        for (name, page, bound) in pages {
            let Some(page) = page else {
                return;
            };
            let off = outline_difference(&page);
            assert!(off <= bound, "{name}: the outline is {off} from its face");
        }
    });
}

/// The outline of a lamp under a pixel wide still writes the bloom mask.
#[test]
fn a_lamps_outline_blooms() {
    common::gpu_test(|| {
        let lamp = |v: &mut SodVertex| {
            v.palette_index = 214;
            v.position[0] *= 0.002;
        };
        let bloom = ModernEffects {
            bloom: true,
            ..ModernEffects::default()
        };
        let (Some(off), Some(on)) = (
            outlined_quad(lamp, false, 1.0, 0x4000, ModernEffects::default()),
            outlined_quad(lamp, false, 1.0, 0x4000, bloom),
        ) else {
            return;
        };
        let w = off.width() as usize;
        let row = off.height() as usize * 5 / 8;
        let first = (row * w..(row + 1) * w)
            .find(|&n| off.shapes()[n] != 0)
            .expect("the outline");
        let beside = 4 * (first - 3);
        let (dark, lit) = (off.rgba()[beside], on.rgba()[beside]);
        assert!(
            lit > dark,
            "red beside the outline: {lit} with bloom, {dark} without"
        );
    });
}

/// [`glow`]'s slot in a table that holds it alone.
fn glow_slot() -> u8 {
    stunt_core::contracts::MaterialTable::default()
        .intern(glow())
        .expect("room in the table")
}

/// An entry of the deep-blue water ramp.
const WATER_INDEX: u8 = 140;

/// A sagging triangular-section wire (`0x058D`) about 1,789 m away, with its underside emitted
/// before its front face, draws uniformly across both halves when instanced in the modern look's
/// 32-bit depth (#3686).
///
/// Without back-face outline culling and facing-order tie-breaking in `instanced_edge`,
/// the grazing underside wins the shared front-bottom edge; `modern_light_normal` flips one sagging
/// half straight up and leaves the other pointing down, splitting the wire into bright and dark
/// patches.
#[test]
fn a_distant_sagging_wire_outline_is_uniform_in_the_modern_look() {
    common::gpu_test(|| {
        let r = 0.07f32;
        // Two segments along x: left slopes down, right slopes up.
        let centres = [[-42.0f32, 1.5, 0.0], [0.0, 0.0, 0.0], [42.0, 1.5, 0.0]];
        let ring = |[x, y, z]: [f32; 3]| [[x, y + r, z], [x, y - r, z - r], [x, y - r, z + r]];
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut push_quad = |corners: [[f32; 3]; 4]| {
            let e1 = glam::Vec3::from_array(corners[1]) - glam::Vec3::from_array(corners[0]);
            let e2 = glam::Vec3::from_array(corners[2]) - glam::Vec3::from_array(corners[0]);
            // Clockwise outward normal for left-handed/PlayOne winding.
            let n = e2.cross(e1).normalize().to_array();
            let base = vertices.len() as u32;
            for p in corners {
                vertices.push(SodVertex {
                    position: p,
                    normal: n,
                    palette_index: 16,
                    flags: 4,
                    scenery_class: SCENERY_PROP,
                    decal_tie: 0,
                    list_rank: 0,
                    floor_bias: 0.0,
                    true_colour: [92, 98, 112, 255],
                    smooth_normal: [0; 4],
                });
            }
            indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        };
        for seg in centres.windows(2) {
            let (a, b) = (ring(seg[0]), ring(seg[1]));
            // Emit bottom (1->2) first, then front-up (2->0) and back-up (0->1).
            // Verify CW winding gives outward normals: bottom points -y, front-up points +z.
            push_quad([a[1], a[2], b[2], b[1]]);
            push_quad([a[2], a[0], b[0], b[2]]);
            push_quad([a[0], a[1], b[1], b[0]]);
        }
        // Double-check the underside normal points down and front-up points toward +z (the eye).
        assert!(
            vertices[0].normal[1] < -0.9,
            "bottom {:?}",
            vertices[0].normal
        );
        assert!(
            vertices[4].normal[2] > 0.8,
            "front-up {:?}",
            vertices[4].normal
        );
        assert!(
            vertices[8].normal[2] < -0.8,
            "back-up {:?}",
            vertices[8].normal
        );

        let mut ir = SodModelIr::new("WORLD");
        let empty = NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 0,
            index_offset: 0,
            index_count: 0,
            is_decal: false,
        };
        let node = ir.allocate_node(
            "WIRE",
            None,
            glam::Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            empty,
        );
        ir.root_nodes.push(node);
        let unbaked = UnbakedProps {
            meshes: vec![SharedMesh {
                shape: 0x058D,
                authored: true,
                vertices,
                indices,
                rank_sphere: None,
            }],
            nodes: vec![UnbakedNode {
                node,
                mesh: 0,
                pos: [800.0, 0.0, -1600.0],
                base_y: 0.0,
                rank_sphere_at: 0,
            }],
        };
        let mut world = world_of(ir);
        world.bounds = unbaked.baked_extent(&world.ir).expect("wire bounds");
        world.unbaked = unbaked;
        let film = film_looking_at(
            [0.0, 0.0, 0.0],
            [800.0, 0.0, -1600.0],
            Vec::new(),
            PaletteControls::default().sky,
        );
        let scene = FilmScene::new(film, HashMap::new(), Some(world));
        let Some(mut test) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::new(1280, 960), options(Look::Modern))
        else {
            return;
        };
        let page = test.draw(&scene.frame(0.0));
        let (mut left, mut right) = (Vec::new(), Vec::new());
        let w = page.width() as usize;
        for (i, (&shape, px)) in page
            .shapes()
            .iter()
            .zip(page.rgba().chunks_exact(4))
            .enumerate()
        {
            if shape != 0x058D + 1 {
                continue;
            }
            let x = i % w;
            let luma = (u32::from(px[0]) + u32::from(px[1]) + u32::from(px[2])) as f32 / 3.0;
            if x < w / 2 - 4 {
                left.push(luma);
            } else if x > w / 2 + 4 {
                right.push(luma);
            }
        }
        assert!(
            left.len() >= 10 && right.len() >= 10,
            "shared: too few wire pixels ({}, {})",
            left.len(),
            right.len()
        );
        let mean = |xs: &[f32]| xs.iter().sum::<f32>() / xs.len() as f32;
        let (ml, mr) = (mean(&left), mean(&right));
        assert!(
            (ml - mr).abs() < 4.0,
            "shared: wire halves differ in brightness (left {ml:.1}, right {mr:.1})"
        );
    });
}

/// A world with one shared prop mesh at the origin, which the modern look draws instanced.
fn shared_prop_world(vertices: Vec<SodVertex>, indices: Vec<u32>) -> World {
    shared_props_world(vec![(0x31, VisibilityCondition::Always, vertices, indices)])
}

/// A shared mesh's shape, the condition its node draws under, vertices and indices.
type SharedProp = (u16, VisibilityCondition, Vec<SodVertex>, Vec<u32>);

/// [`shared_prop_world`] with a mesh of the game's under its own node for each of `props`.
fn shared_props_world(props: Vec<SharedProp>) -> World {
    let mut ir = SodModelIr::new("WORLD");
    let identity = glam::Mat4::IDENTITY.to_cols_array();
    let mut unbaked = UnbakedProps {
        meshes: Vec::new(),
        nodes: Vec::new(),
    };
    for (mesh, (shape, condition, vertices, indices)) in (0..).zip(props) {
        let node = ir.allocate_node(
            "WORLD_PROP",
            None,
            identity,
            condition,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 0,
                index_offset: 0,
                index_count: 0,
                is_decal: false,
            },
        );
        ir.root_nodes.push(node);
        unbaked.meshes.push(SharedMesh {
            shape,
            authored: false,
            vertices,
            indices,
            rank_sphere: None,
        });
        unbaked.nodes.push(UnbakedNode {
            node,
            mesh,
            pos: [0.0; 3],
            base_y: 0.0,
            rank_sphere_at: 0,
        });
    }
    let mut world = world_of(ir);
    world.unbaked = unbaked;
    world.bounds = world.unbaked.baked_extent(&world.ir).expect("a prop");
    world
}

/// The modern look's `size` page of `world` seen from `eye` looking at `target`; `None` without
/// a GPU.
fn modern_prop_page(
    world: World,
    eye: [f32; 3],
    target: [f32; 3],
    size: (u32, u32),
) -> Option<RenderedPage> {
    let film = film_looking_at(eye, target, Vec::new(), PaletteControls::default().sky);
    let scene = FilmScene::new(film, HashMap::new(), Some(world));
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(size.0, size.1),
        options(Look::Modern),
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// Pixels of the shared prop's shape in `page`.
fn prop_pixels(page: &RenderedPage) -> usize {
    page.shapes()
        .iter()
        .filter(|&&word| word == 0x31 + 1)
        .count()
}

/// An upright 2 m square prop in the plane z = 0 with `normal` and `flags`.
fn upright_prop(normal: [f32; 3], flags: u8) -> World {
    let at = |x: f32, y: f32| SodVertex {
        position: [x, y, 0.0],
        normal,
        palette_index: 40,
        flags,
        scenery_class: SCENERY_PROP,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    shared_prop_world(
        vec![at(-1.0, -1.0), at(-1.0, 1.0), at(1.0, 1.0), at(1.0, -1.0)],
        vec![0, 1, 2, 0, 2, 3],
    )
}

/// A back-facing instanced outline draws no rim, while a two-sided and a pre-shaded one still
/// draw theirs.
#[test]
fn an_instanced_outline_facing_away_draws_nothing_but_two_sided_and_preshaded_ones_draw() {
    common::gpu_test(|| {
        let eye = [0.0, 0.0, 8.0];
        let target = [0.0, 0.0, 0.0];
        let page =
            |normal, flags| modern_prop_page(upright_prop(normal, flags), eye, target, (1280, 960));
        let Some(away) = page([0.0, 0.0, -1.0], 4) else {
            return;
        };
        let front = page([0.0, 0.0, 1.0], 4).expect("adapter");
        let two_sided = page([0.0, 0.0, -1.0], 4 | 0x02).expect("adapter");
        let preshaded = page([0.0, 0.0, -1.0], 4 | VERTEX_FLAG_PRESHADED).expect("adapter");
        let (away, front) = (prop_pixels(&away), prop_pixels(&front));
        assert!(away > 100, "the fill still draws: {away}");
        assert!(
            front > away + 50,
            "the front-facing outline: {front} against {away}"
        );
        assert!(
            prop_pixels(&two_sided) > away + 50,
            "the two-sided outline: {} against {away}",
            prop_pixels(&two_sided)
        );
        assert!(
            prop_pixels(&preshaded) > away + 50,
            "the pre-shaded outline: {} against {away}",
            prop_pixels(&preshaded)
        );
    });
}

/// A post of the game's 12.5 cm wide over ground, a face for each side as a goalpost's bar is,
/// draws its outline though the face on the eye's side has its normal pointing away; one such
/// face alone is culled by its normal as any other. At 300 m its fill covers no pixel (#3923).
#[test]
fn a_games_two_sided_bar_draws_though_the_normal_on_the_eyes_side_points_away() {
    common::gpu_test(|| {
        let vertex = |position: [f32; 3], normal: [f32; 3]| SodVertex {
            position,
            normal,
            palette_index: 40,
            flags: 0,
            scenery_class: SCENERY_PROP,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        let quad =
            |corners: [[f32; 3]; 4], normal: [f32; 3]| corners.map(|p| vertex(p, normal)).to_vec();
        let post = [
            [-0.0625, 0.0, 0.0],
            [-0.0625, 10.0, 0.0],
            [0.0625, 10.0, 0.0],
            [0.0625, 0.0, 0.0],
        ];
        let ground = [
            [-20.0, 0.0, -20.0],
            [20.0, 0.0, -20.0],
            [20.0, 0.0, 20.0],
            [-20.0, 0.0, 20.0],
        ];
        // The face drawn has the normal `z`; with `twinned`, the shape holds the other side too,
        // which its node's facing test keeps from drawing, as the game's does.
        let page = |z: f32, twinned: bool| {
            let face = vec![0, 1, 2, 0, 2, 3];
            let always = VisibilityCondition::Always;
            let mut props = vec![
                (0x32, always, quad(ground, [0.0, 1.0, 0.0]), face.clone()),
                (0x31, always, quad(post, [0.0, 0.0, z]), face.clone()),
            ];
            if twinned {
                let never = VisibilityCondition::FacesEye {
                    point: [0.0; 3],
                    normal: [0.0, 0.0, -1.0],
                    replay: None,
                };
                props.push((0x31, never, quad(post, [0.0, 0.0, -z]), face.clone()));
            }
            let world = shared_props_world(props);
            modern_prop_page(world, [0.0, 20.0, 300.0], [0.0, 5.0, 0.0], (1280, 960))
        };
        let Some(alone) = page(-1.0, false) else {
            return;
        };
        let front = prop_pixels(&page(1.0, false).expect("adapter"));
        let pair = prop_pixels(&page(-1.0, true).expect("adapter"));
        let alone = prop_pixels(&alone);
        assert!(front > 20, "the front-facing post: {front}");
        assert!(
            alone < front / 2,
            "one face facing away: {alone} against {front}"
        );
        assert!(pair >= front, "the two-faced post: {pair} against {front}");
    });
}

/// An instanced quad crossing the near plane draws as the streamed one does, so the early exit
/// does not cut a segment that still needs both ends.
#[test]
fn an_instanced_outline_crossing_the_near_plane_draws_as_before() {
    common::gpu_test(|| {
        let half = 1.5;
        let vertices = [[-half, half], [-half, -half], [half, -half], [half, half]]
            .into_iter()
            .map(|[x, z]| flat_vertex([x, 0.8, z], SCENERY_PROP))
            .collect();
        let world = shared_prop_world(vertices, vec![0, 1, 2, 0, 2, 3]);
        let baked = crate::scene_renderer::baked_world(&world);
        let eye = [1.55, 0.85, 0.0];
        let target = [1.55, 0.85, -6.0];
        let size = (1280, 720);
        let Some(want) = modern_prop_page(baked, eye, target, size) else {
            return;
        };
        let got = modern_prop_page(world, eye, target, size).expect("adapter");
        assert!(prop_pixels(&got) > 0, "the near-plane outline draws");
        crate::scene_renderer::assert_as_streamed(
            &got,
            &want,
            5,
            "instanced across the near plane",
        );
    });
}

/// A nearly edge-on prop, a plane about 0.0005 from edge-on, leaves no stray pixels when it
/// faces away and draws as streamed when it faces the eye.
#[test]
fn an_instanced_outline_on_a_face_almost_edge_on_leaves_no_stray_pixels() {
    common::gpu_test(|| {
        let at = |nz: f32| {
            let n = glam::Vec3::new(1.0, 0.0, nz).normalize();
            let centre = glam::Vec3::new(0.0, 0.0, -10.0);
            let up = glam::Vec3::Y;
            let right = -(glam::Vec3::Z - n * n.z).normalize();
            let corners = [
                centre - right * 4.0 - up * 6.0,
                centre - right * 4.0 + up * 6.0,
                centre + right * 4.0 + up * 6.0,
                centre + right * 4.0 - up * 6.0,
            ];
            let vertices = corners
                .into_iter()
                .map(|point| SodVertex {
                    position: point.to_array(),
                    normal: n.to_array(),
                    palette_index: 40,
                    flags: 4,
                    scenery_class: SCENERY_PROP,
                    decal_tie: 0,
                    list_rank: 0,
                    floor_bias: 0.0,
                    true_colour: [0; 4],
                    smooth_normal: [0; 4],
                })
                .collect();
            shared_prop_world(vertices, vec![0, 1, 2, 0, 2, 3])
        };
        let eye = [0.0, 0.0, 8.0];
        let target = [0.0, 0.0, -10.0];
        let size = (1280, 960);
        let Some(away) = modern_prop_page(at(-0.0005), eye, target, size) else {
            return;
        };
        assert_eq!(
            prop_pixels(&away),
            0,
            "no stray pixels from a face facing away"
        );
        let front = at(0.0005);
        let baked = crate::scene_renderer::baked_world(&front);
        let Some(want) = modern_prop_page(baked, eye, target, size) else {
            return;
        };
        let got = modern_prop_page(front, eye, target, size).expect("adapter");
        assert!(
            prop_pixels(&got) > 0,
            "the front-facing edge-on outline draws"
        );
        crate::scene_renderer::assert_as_streamed(&got, &want, 5, "almost edge-on");
    });
}
