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
        let frame = scene.frame(0.0);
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
        assert_eq!(picked.object, PickedObject::Actor(DrawSource::Actor(0)));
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
            Some(PickedObject::Actor(DrawSource::Actor(0)))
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
