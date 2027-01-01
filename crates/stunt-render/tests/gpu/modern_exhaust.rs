//! Pins the modern look's unlit actor lights (#3702, #3920): an actor face or disc in palette
//! index 216, 217 or 218 is drawn in its unlit palette colour, the Mode 13h page's; the indexes
//! next to that range, the same indexes outside the actor layer, and an open model's own colour,
//! stay sun-lit.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_looking_at, push_mesh, vertex};
use crate::scene_renderer::world_of;

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, DecodeMode, SodModelIr};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{OP_COLOR, OP_ID, OP_PERFDISK, OP_RETURN, OP_VECTORS, decode_sod};
use stunt_render::{Look, Offscreen, RenderOptions};

/// The palette indexes an actor draws unlit.
const LIGHTS: [u8; 3] = [216, 217, 218];
/// Variable 14 at full brightness and at a night film's fifth of it.
const FULL: u16 = 0x8000;
const NIGHT: u16 = 0x199A;

/// A square of half-width 2 m in `index` facing `+z`, turned from the film's high sun, with an
/// open model's own colour `own` when given.
fn square(index: u8, own: Option<[u8; 3]>) -> SodModelIr {
    let mut ir = SodModelIr::new("EXHAUST");
    // Clockwise from the eye, like the SOD models.
    ir.vertices = [[-2.0, -2.0], [-2.0, 2.0], [2.0, 2.0], [2.0, -2.0]]
        .map(|[x, y]| {
            let mut v = vertex([x, y, 0.0], [0.0, 0.0, 1.0], index, 0);
            if let Some([r, g, b]) = own {
                v.true_colour = [r, g, b, 255];
            }
            v
        })
        .to_vec();
    push_mesh(&mut ir, "EXHAUST", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

/// An `OP_PERFDISK` of radius 2 m in `index` facing `+z` and down, as the lamp strips under a
/// saucer do.
fn under_disc(index: u8) -> SodModelIr {
    // Register 1 is the centre; register 2 lies opposite the facing, `y` running down.
    let words: [u16; 18] = [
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
        (-7_i16).cast_unsigned(),
        (-7_i16).cast_unsigned(),
        OP_COLOR,
        u16::from(index),
        OP_PERFDISK,
        12,
    ];
    let bytes: Vec<u8> = words
        .into_iter()
        .chain([2, 24, OP_RETURN])
        .flat_map(u16::to_le_bytes)
        .collect();
    decode_sod(&bytes, "EXHAUST", None, DecodeMode::Strict).expect("the disc decodes")
}

/// The centre pixel of `ir` seen from 10 m on `+z` in `look` at the film brightness `brightness`,
/// as an actor or else as the world's scenery; `None` without a GPU adapter.
fn centre(ir: SodModelIr, actor: bool, look: Look, brightness: u16) -> Option<[u8; 3]> {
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
    let mut frame = scene.frame(0.0);
    frame.palette.brightness = brightness;
    let page = test.draw(&frame);
    let at = (page.height() / 2 * page.width() + page.width() / 2) as usize * 4;
    let rgb = page
        .rgba()
        .get(at..at + 3)
        .expect("the centre is on the page");
    Some(rgb.try_into().expect("three channels"))
}

#[test]
fn only_an_actors_palette_lights_are_unlit_in_the_modern_look() {
    common::gpu_test(|| {
        for brightness in [FULL, NIGHT] {
            for index in [215, 216, 217, 218, 219] {
                let light = LIGHTS.contains(&index);
                for ir in [square(index, None), under_disc(index)] {
                    let kind = if ir.vertices.len() == 4 {
                        "square"
                    } else {
                        "disc"
                    };
                    let at = format!("{kind} in {index} at {brightness:#06x}");
                    let shot = |ir: SodModelIr, actor, look| centre(ir, actor, look, brightness);
                    let Some(unlit) = shot(ir.clone(), true, Look::Mode13h) else {
                        return;
                    };
                    let modern = |ir, actor| {
                        shot(ir, actor, Look::Modern).expect("a GPU drew the first page")
                    };
                    let scenery = shot(ir.clone(), false, Look::Mode13h);
                    assert_eq!(scenery, Some(unlit), "the scenery {at} is drawn");
                    assert_ne!(modern(ir.clone(), false), unlit, "scenery {at}");
                    if light {
                        assert_eq!(modern(ir, true), unlit, "actor {at}");
                        // An own colour equal to the palette's, so only the light differs.
                        let own = square(index, Some(unlit));
                        assert_ne!(modern(own, true), unlit, "own colour, {at}");
                    } else {
                        assert_ne!(modern(ir, true), unlit, "actor {at}");
                    }
                }
            }
        }
    });
}
