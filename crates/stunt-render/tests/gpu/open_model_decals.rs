//! Pins an open model's mesh decals (#3520): each draws over the face it lies on, in every look,
//! as an actor and as a placed prop, on a vertical wall the classic look would otherwise part it
//! from.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common;
use crate::draw_order::{LOOKS, RANGES, assert_winners, film_looking_at, shoot_in};
use crate::scene_renderer::world_of;

use stunt_core::contracts::{
    NodeKind, PaletteControls, SCENERY_PROP, SodModelIr, VisibilityCondition,
};
use stunt_core::scene::FilmScene;
use stunt_core::world::{
    OpenModelMesh, PropClass, PropOpenModel, SharedMesh, UnbakedNode, UnbakedProps,
    open_model_shape,
};
use stunt_render::Look;

const BASE: u8 = 40;
const DECAL: u8 = 15;
/// `SodVertex::flags` of a flat-coloured face, so no shade changes its index.
const UNSHADED: u8 = 4;

/// A square wall of half-width `s` about the origin facing `+z`, with a diamond decal reaching
/// `0.6 s` on it, triangulated differently from the wall.
fn decalled_wall(s: f32) -> PropOpenModel {
    let at = |x: f32, y: f32| [x, y + s, 0.0];
    let quad = |[a, b, c, d]: [[f32; 3]; 4], colour: u8| [([a, b, c], colour), ([a, c, d], colour)];
    let r = 0.6 * s;
    PropOpenModel {
        id: 0x0100,
        min: [-s, -s, 0.0],
        max: [s, s, 0.0],
        class: PropClass::Other,
        solid: false,
        pass_through: false,
        hide_inside: None,
        flat: false,
        sprite: false,
        plane: None,
        mesh: Some(OpenModelMesh {
            triangles: [
                quad([at(-s, -s), at(s, -s), at(s, s), at(-s, s)], BASE),
                quad([at(0.0, -r), at(r, 0.0), at(0.0, r), at(-r, 0.0)], DECAL),
            ]
            .concat(),
            decals: 2,
            under_decals: vec![0, 1],
            exact_bounds: true,
            ..OpenModelMesh::default()
        }),
        colour: None,
        dressing: None,
        scatter: None,
    }
}

/// [`decalled_wall`]'s shape in flat colours, its vertices in scenery class `class`.
fn shape(s: f32, class: u8) -> SodModelIr {
    let mut ir = open_model_shape(&decalled_wall(s));
    for v in &mut ir.vertices {
        v.flags = UNSHADED;
        v.scenery_class = class;
    }
    ir
}

/// The decal wins inside its diamond and the wall between it and the square, near and far and
/// in every look, drawn as an actor (`placed` false) or as a prop of the world mesh.
fn assert_decal_draws_on_its_face(placed: bool) {
    common::gpu_test(|| {
        for ((range, d), look) in RANGES.into_iter().flat_map(|r| LOOKS.map(|l| (r, l))) {
            let s = 0.2 * d;
            // Seen from just below, a world vertex that slides horizontally moves far enough in
            // depth to hide most of the decal, unless the decal is in a decal tie.
            let film = film_looking_at(
                [0.0, -1.2 * s, d],
                [0.0, 0.5 * s, 0.0],
                Vec::new(),
                PaletteControls::default().sky,
            );
            let scene = if placed {
                let world = world_of(shape(s, SCENERY_PROP));
                FilmScene::new(film, HashMap::new(), Some(world))
            } else {
                FilmScene::with_single_model(film, shape(s, 0))
            };
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            let on_wall = |(x, y): (f32, f32), colour| ([x * s, y * s, 0.0], colour);
            let diamond = [(0.0, 0.0), (0.3, 0.0), (-0.3, 0.0), (0.0, 0.3), (0.0, -0.3)];
            let around = [
                (0.8, 0.8),
                (-0.8, 0.8),
                (0.8, -0.8),
                (-0.8, -0.8),
                (0.85, 0.0),
            ];
            let expected: Vec<_> = diamond
                .map(|p| on_wall(p, DECAL))
                .into_iter()
                .chain(around.map(|p| on_wall(p, BASE)))
                .collect();
            assert_winners(&format!("{range}, {look:?}"), &shot, &expected);
        }
    });
}

#[test]
fn an_actors_mesh_decal_draws_on_its_face_near_and_far() {
    assert_decal_draws_on_its_face(false);
}

#[test]
fn a_placed_props_mesh_decal_draws_on_a_vertical_wall_near_and_far() {
    assert_decal_draws_on_its_face(true);
}

/// [`shape`]'s mesh as one shared by the placed props of a world, which draws it instanced.
fn shared_world(ir: SodModelIr) -> stunt_core::world::World {
    let mut nodes = SodModelIr::new("WORLD");
    let node = nodes.allocate_node(
        "WORLD_PROP",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 0,
            index_offset: 0,
            index_count: 0,
            is_decal: false,
        },
    );
    nodes.root_nodes.push(node);
    let mut world = world_of(nodes);
    world.unbaked = UnbakedProps {
        meshes: vec![SharedMesh {
            shape: 0x0100,
            authored: true,
            vertices: ir.vertices,
            indices: ir.indices,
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
    world
}

/// The classic look outlines every polygon of a model of ours, not the diagonals of its walls:
/// no line in the wall's colour crosses a mark lying over one, for an actor, a baked prop and a
/// shared one.
#[test]
fn outline_diagonals_stay_out_of_marks() {
    common::gpu_test(|| {
        let s = 1.0;
        // A mark that is a face of its own, 0.5 mm off the wall whatever lift `stunt-gen` gives
        // its decals, so only the wall's lines can show through it.
        let marked = |class| {
            let mut prop = decalled_wall(s);
            let mesh = prop.mesh.as_mut().expect("the wall has a mesh");
            mesh.decals = 0;
            mesh.under_decals.clear();
            let mut ir = open_model_shape(&prop);
            for v in &mut ir.vertices {
                v.flags = UNSHADED;
                v.scenery_class = class;
                if v.palette_index == DECAL {
                    v.position[2] += 5e-4;
                }
            }
            ir
        };
        // Each seen from an angle where its wall's diagonal would show: the line quad holds its
        // ends' depth a pixel to each side, so on a slanted wall one side stands out of it.
        for (held, yaw) in [("actor", 65.0_f32), ("baked", 70.0), ("shared", 70.0)] {
            let (sin, cos) = yaw.to_radians().sin_cos();
            let film = film_looking_at(
                [3.0 * sin, 0.0, 3.0 * cos],
                [0.0; 3],
                Vec::new(),
                PaletteControls::default().sky,
            );
            let props = |world| FilmScene::new(film.clone(), HashMap::new(), Some(world));
            let scene = match held {
                "actor" => FilmScene::with_single_model(film.clone(), marked(0)),
                "baked" => props(world_of(marked(SCENERY_PROP))),
                _ => props(shared_world(marked(SCENERY_PROP))),
            };
            let Some(shot) = shoot_in(&scene, Look::Mode13h) else {
                return;
            };
            // The pixels wholly inside a square in the mark, which reaches `0.6 s` from the
            // wall's centre, the origin.
            let r = 0.25 * s;
            let corners =
                [[-r, r], [r, r], [r, -r], [-r, -r]].map(|[x, y]| shot.screen([x, y, 0.0]));
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "pixels inside the page"
            )]
            let [left, top, right, bottom] = [
                corners[0].0.max(corners[3].0).ceil() + 1.0,
                corners[0].1.max(corners[1].1).ceil() + 1.0,
                corners[1].0.min(corners[2].0).floor() - 1.0,
                corners[2].1.min(corners[3].1).floor() - 1.0,
            ]
            .map(|c| c as usize);
            let pixels: Vec<_> = (top..bottom)
                .flat_map(|row| (left..right).map(move |col| (col, row)))
                .collect();
            assert!(pixels.len() > 200, "{held}: {} pixels", pixels.len());
            let wrong: Vec<_> = pixels
                .into_iter()
                .filter(|&pixel| shot.at(pixel) != Some(DECAL))
                .collect();
            assert!(
                wrong.is_empty(),
                "{held}: {} pixels of the mark show another colour, first {:?}",
                wrong.len(),
                wrong.first()
            );
        }
    });
}
