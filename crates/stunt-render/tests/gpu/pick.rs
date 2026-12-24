//! Pins picking: with labels off, in the parity look, `Renderer::pick` finds the actor under a
//! point only while picking is on, and `pick_rect` follows it.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::diagnostic::triangle_scene;

use stunt_core::scene::DrawSource;
use stunt_render::pick::PickedObject;
use stunt_render::{LAYER_FIRST_ACTOR, Look, Offscreen, RenderOptions};

#[test]
fn picking_finds_the_actor_with_labels_off() {
    common::gpu_test(|| {
        let scene = triangle_scene(0x3E02);
        let Some(mut test) = common::gpu_or_skip_offscreen(
            &scene,
            Offscreen::default(),
            RenderOptions {
                look: Look::Mode13h,
                labels: false,
                ..RenderOptions::default()
            },
        ) else {
            return;
        };
        let mut frame = scene.frame(0.0);
        // A slot id that is not the actor's index in the frame, so the pick names the slot.
        frame.actors[0].source = DrawSource::Actor(7);
        let page = test.draw(&frame);
        let (width, height) = (page.width() as usize, page.height() as usize);
        let object: Vec<usize> = (0..page.layers().len())
            .filter(|&n| page.layers().get(n) == Some(&LAYER_FIRST_ACTOR))
            .collect();
        assert!(object.len() > 50, "{} object pixels", object.len());
        #[expect(clippy::cast_precision_loss, reason = "a test page's pixel counts")]
        let (x, y) = {
            let count = object.len() as f32;
            let sx: usize = object.iter().map(|n| n % width).sum();
            let sy: usize = object.iter().map(|n| n / width).sum();
            (sx as f32 / count + 0.5, sy as f32 / count + 0.5)
        };
        #[expect(clippy::cast_precision_loss, reason = "a test page's size")]
        let (w, h) = (width as f32, height as f32);
        assert_eq!(
            test.renderer.pick(x, y, w, h),
            None,
            "picked before picking"
        );

        test.renderer.set_picking(&scene, true);
        test.draw(&frame);
        let picked = test.renderer.pick(x, y, w, h).expect("the actor is picked");
        assert_eq!(picked.shape, 0x3E02);
        assert_eq!(picked.object, PickedObject::Actor(DrawSource::Actor(7)));
        let [left, top, across, down] = picked.rect;
        assert!(left <= x && x <= left + across && top <= y && y <= top + down);
        assert_eq!(
            test.renderer.pick_rect(picked.object, w, h),
            Some(picked.rect)
        );
        // Twice the canvas size, half the coordinates' scale: the same object.
        let doubled = test.renderer.pick(x * 2.0, y * 2.0, w * 2.0, h * 2.0);
        assert_eq!(
            doubled.map(|p| p.object),
            Some(PickedObject::Actor(DrawSource::Actor(7)))
        );
        assert_eq!(test.renderer.pick(0.5, 0.5, w, h), None, "a corner is sky");

        test.renderer.set_picking(&scene, false);
        test.draw(&frame);
        assert_eq!(
            test.renderer.pick(x, y, w, h),
            None,
            "picked after stopping"
        );
    });
}

/// The frame's view-facing list is rebuilt each tick, so a prop's place in it changes when an
/// earlier one drops out (a gate closes); the highlight still finds it by its source.
#[test]
fn a_picked_prop_is_found_after_an_earlier_one_drops_out() {
    common::gpu_test(|| {
        let scene = triangle_scene(0x3E02);
        let Some(mut test) = common::gpu_or_skip_offscreen(
            &scene,
            Offscreen::default(),
            RenderOptions {
                look: Look::Mode13h,
                ..RenderOptions::default()
            },
        ) else {
            return;
        };
        test.renderer.set_picking(&scene, true);
        let mut frame = scene.frame(0.0);
        let actor = frame.actors.remove(0);
        let prop = |index: usize, x: f32| {
            let mut draw = actor;
            draw.source = DrawSource::ViewFacing(index);
            draw.world_matrix[12] += x;
            draw.position[0] += x;
            draw.shadow_matrix = None;
            draw
        };
        frame.view_facing = vec![prop(2, -2.5), prop(5, 2.5)];
        test.draw(&frame);
        let (w, h) = (320.0, 240.0);
        let five = PickedObject::ViewFacing(DrawSource::ViewFacing(5));
        let [left, top, across, down] = test.renderer.pick_rect(five, w, h).expect("prop 5 drawn");
        let (x, y) = (left + across / 2.0, top + down / 2.0);
        let picked = test.renderer.pick(x, y, w, h).expect("prop 5 is picked");
        assert_eq!(picked.object, five);

        frame.view_facing.remove(0);
        test.draw(&frame);
        let rect = test
            .renderer
            .pick_rect(five, w, h)
            .expect("prop 5 still found");
        assert_eq!(rect, picked.rect, "prop 5 did not move");
        assert_eq!(
            test.renderer
                .pick_rect(PickedObject::ViewFacing(DrawSource::ViewFacing(2)), w, h),
            None
        );
    });
}
