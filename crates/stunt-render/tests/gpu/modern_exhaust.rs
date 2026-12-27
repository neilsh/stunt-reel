//! Pins the modern look's jet exhaust (#3702): an actor face in palette index 218 is drawn in
//! its unlit palette colour, the Mode 13h page's; the same index outside the actor layer, and an
//! open model's own colour, stay sun-lit.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_looking_at, push_mesh, vertex};
use crate::scene_renderer::world_of;

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, SodModelIr};
use stunt_core::scene::FilmScene;
use stunt_render::{Look, Offscreen, RenderOptions};

/// The jet exhaust's palette index.
const EXHAUST: u8 = 218;

/// A square of half-width 2 m in index 218 facing `+z`, turned from the film's high sun, with an
/// open model's own colour `own` when given.
fn square(own: Option<[u8; 3]>) -> SodModelIr {
    let mut ir = SodModelIr::new("EXHAUST");
    // Clockwise from the eye, like the SOD models.
    ir.vertices = [[-2.0, -2.0], [-2.0, 2.0], [2.0, 2.0], [2.0, -2.0]]
        .map(|[x, y]| {
            let mut v = vertex([x, y, 0.0], [0.0, 0.0, 1.0], EXHAUST, 0);
            if let Some([r, g, b]) = own {
                v.true_colour = [r, g, b, 255];
            }
            v
        })
        .to_vec();
    push_mesh(&mut ir, "EXHAUST", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

/// The centre pixel of `ir` seen from 10 m on `+z` in `look`, as an actor or else as the world's
/// scenery; `None` without a GPU adapter.
fn centre(ir: SodModelIr, actor: bool, look: Look) -> Option<[u8; 3]> {
    let actors = actor
        .then(|| ActorTransform {
            actor_id: 0,
            model_name: "EXHAUST".to_string(),
            shape_id: 1,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0, 0.0, 0.0],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        })
        .into_iter()
        .collect();
    let film = film_looking_at([0.0, 0.0, 10.0], [0.0; 3], actors, 0x2D);
    let scene = if actor {
        FilmScene::new(film, HashMap::from([(1, ir)]), None)
    } else {
        FilmScene::new(film, HashMap::new(), Some(world_of(ir)))
    };
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(320, 200),
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    let page = test.draw(&scene.frame(0.0));
    let at = (page.height() / 2 * page.width() + page.width() / 2) as usize * 4;
    let rgb = page
        .rgba()
        .get(at..at + 3)
        .expect("the centre is on the page");
    Some(rgb.try_into().expect("three channels"))
}

#[test]
fn only_an_actors_palette_exhaust_is_unlit_in_the_modern_look() {
    common::gpu_test(|| {
        let Some(unlit) = centre(square(None), true, Look::Mode13h) else {
            return;
        };
        let shot = |ir, actor| centre(ir, actor, Look::Modern).expect("a GPU drew the first page");
        assert_eq!(shot(square(None), true), unlit, "an actor's exhaust");
        let scenery = |look| centre(square(None), false, look).expect("a GPU drew the first page");
        assert_eq!(scenery(Look::Mode13h), unlit, "the scenery face is drawn");
        assert_ne!(scenery(Look::Modern), unlit, "outside the actor layer");
        // An own colour equal to the palette's, so only the sun light tells the pages apart.
        assert_ne!(
            shot(square(Some(unlit)), true),
            unlit,
            "an open model's own colour"
        );
    });
}
