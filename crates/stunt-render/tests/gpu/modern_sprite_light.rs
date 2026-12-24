//! Pins the modern look's explosion lights (#1715, `sprite_light` in `mode13h.wgsl`): a fire
//! sprite lights a wall facing it, brighter and warmer, a pre-shaded wall too; a smoke sprite, a
//! fire past its reach, and every other look light nothing; and a tick lights the same twice.
//!
//! The sprite stands behind the eye, out of view, so any change on the wall is its light.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::modern::{FACET_INDEX, UNSHADED, facet, pixel};
use crate::modern_sprite::{block, grey, orange};
use crate::sprite::sprite_scene_among;

use stunt_core::contracts::{PaletteControls, VERTEX_FLAG_PRESHADED};
use stunt_core::sprite::SpriteImage;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

/// The wall's shape id.
const WALL: u16 = 11;

/// Where the sprite stands: 1 m behind the eye (at `z = 8`), 9 m in front of the wall.
const BEHIND_EYE: [f32; 3] = [0.0, 0.0, 9.0];

/// A sprite side whose light reaches the wall (`SPRITE_LIGHT_REACH`, 4 sides, is 24 m), and one
/// whose light stops short of it (8 m).
const NEAR: f32 = 6.0;
const SHORT: f32 = 2.0;

/// The wall at the origin, facing the eye, `flags` its vertices' (lit by the modern look's
/// normal, or pre-shaded), with `image` as a sprite `size` metres across at [`BEHIND_EYE`] (none
/// when `None`), in `look`, on a 640x480 page; `None` without a GPU adapter.
fn shoot(image: Option<SpriteImage>, size: f32, flags: u8, look: Look) -> Option<RenderedPage> {
    let others = vec![(WALL, facet(3.0, FACET_INDEX, flags), [0.0; 3])];
    let scene = sprite_scene_among(
        BEHIND_EYE,
        size,
        image,
        others,
        PaletteControls::default().sky,
    );
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(640, 480),
        RenderOptions {
            look,
            effects: ModernEffects::default(),
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The wall's colour at the page's centre.
fn wall(page: &RenderedPage) -> [i32; 3] {
    pixel(page, page.width() as usize / 2, page.height() as usize / 2).map(i32::from)
}

#[test]
fn fire_lights_a_wall_it_faces_brighter_and_warmer() {
    common::gpu_test(|| {
        for flags in [UNSHADED, VERTEX_FLAG_PRESHADED] {
            let (Some(dark), Some(lit)) = (
                shoot(None, NEAR, flags, Look::Modern),
                shoot(Some(block(orange())), NEAR, flags, Look::Modern),
            ) else {
                return;
            };
            let ([r0, g0, b0], [r1, g1, b1]) = (wall(&dark), wall(&lit));
            assert!(
                r1 + g1 + b1 > r0 + g0 + b0 + 30,
                "flags {flags}: the wall is {:?} lit, {:?} without the fire",
                [r1, g1, b1],
                [r0, g0, b0]
            );
            assert!(
                r1 - b1 > r0 - b0,
                "flags {flags}: the wall is {:?} lit, not warmer than {:?}",
                [r1, g1, b1],
                [r0, g0, b0]
            );
        }
    });
}

#[test]
fn smoke_far_fire_and_other_looks_light_nothing() {
    common::gpu_test(|| {
        for (image, size, look) in [
            (block(grey()), NEAR, Look::Modern),
            (block(orange()), SHORT, Look::Modern),
            (block(orange()), NEAR, Look::Mode13h),
            (block(orange()), NEAR, Look::Diagnostic),
        ] {
            let (Some(bare), Some(with)) = (
                shoot(None, size, UNSHADED, look),
                shoot(Some(image), size, UNSHADED, look),
            ) else {
                return;
            };
            assert!(
                bare.rgba() == with.rgba(),
                "a {size} m sprite in {look:?} changed the page"
            );
            assert_eq!(bare.indices(), with.indices(), "{look:?}'s index plane");
        }
    });
}

#[test]
fn a_tick_lights_the_same_twice() {
    common::gpu_test(|| {
        let (Some(first), Some(second)) = (
            shoot(Some(block(orange())), NEAR, UNSHADED, Look::Modern),
            shoot(Some(block(orange())), NEAR, UNSHADED, Look::Modern),
        ) else {
            return;
        };
        assert!(
            first.rgba() == second.rgba(),
            "two renders of the tick differ"
        );
    });
}
