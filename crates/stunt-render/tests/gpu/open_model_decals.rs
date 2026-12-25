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

use stunt_core::contracts::{PaletteControls, SCENERY_PROP, SodModelIr};
use stunt_core::scene::FilmScene;
use stunt_core::world::{OpenModelMesh, PropClass, PropOpenModel, open_model_shape};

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
