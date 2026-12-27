//! Pins the modern look's dust at ground impacts (`particles/dust.rs`): a block dropped onto the
//! ground raises dust once it lands and none before, and Mode 13h is untouched.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common;
use crate::modern::{FACET_INDEX, UNSHADED, facet, pixel};
use crate::scene_renderer::world_of;

use stunt_core::contracts::{
    ActorTransform, BankVariables, CameraTransform, PaletteControls, SodModelIr, TrajectoryRecord,
};
use stunt_core::flm::{FilmTimeline, SliceKeyframe};
use stunt_core::scene::FilmScene;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

/// The block's shape id.
const BLOCK: u16 = 11;

/// The block's half side in metres.
const HALF: f32 = 1.5;

/// The tick the block lands.
pub(crate) const LANDS: u32 = 50;

/// A film one slice a tick from 0 to 150, seen from in front, slot 1 a 3 m block falling at
/// 10 m/s that lands on level ground at [`LANDS`] and stays.
fn drop_film() -> FilmTimeline {
    let slices = (0..=150u32)
        .map(|tick| {
            #[expect(clippy::cast_precision_loss, reason = "small ticks")]
            let y = HALF + 0.2 * LANDS.saturating_sub(tick) as f32;
            SliceKeyframe {
                record: TrajectoryRecord {
                    tick,
                    camera: CameraTransform {
                        eye: [0.0, 3.0, 14.0],
                        target: [0.0, 0.5, 0.0],
                        fov_degrees: 45.0,
                        ..Default::default()
                    },
                    actors: vec![ActorTransform {
                        actor_id: 1,
                        model_name: String::new(),
                        shape_id: BLOCK,
                        rotation_quat: [0.0, 0.0, 0.0, 1.0],
                        position_meters: [0.0, y, 0.0],
                        state_mask: 0,
                        casts_shadow: false,
                        view: false,
                        joint_angles_bam: Vec::new(),
                    }],
                    audio_cues: Vec::new(),
                    palette: PaletteControls::default(),
                    bank: BankVariables::default(),
                },
                tick,
                tick_duration: 1,
            }
        })
        .collect();
    FilmTimeline::new(slices, Vec::new())
}

fn scene() -> FilmScene {
    landing_on(None)
}

/// [`scene`] over `ground`, a world's geometry.
pub(crate) fn landing_on(ground: Option<SodModelIr>) -> FilmScene {
    let shapes = HashMap::from([(BLOCK, facet(HALF, FACET_INDEX, UNSHADED))]);
    FilmScene::new(drop_film(), shapes, ground.map(world_of)).with_impacts()
}

/// `scene`'s `tick` in `look` with dust on or off, every other effect off; `None` without a GPU.
fn shoot(scene: &FilmScene, tick: f32, look: Look, dust: bool) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::new(320, 240),
        RenderOptions {
            look,
            effects: ModernEffects {
                dust,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(tick)))
}

/// How many pixels differ between `a` and `b`.
fn differing(a: &RenderedPage, b: &RenderedPage) -> usize {
    let (w, h) = (a.width() as usize, a.height() as usize);
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| pixel(a, x, y) != pixel(b, x, y))
        .count()
}

#[test]
fn a_landing_raises_dust_and_nothing_before_it() {
    common::gpu_test(|| {
        let scene = scene();
        assert_eq!(scene.impacts().all().len(), 1, "one impact");
        #[expect(clippy::cast_precision_loss, reason = "a small tick")]
        let landed = LANDS as f32 + 15.0;
        let Some(with) = shoot(&scene, landed, Look::Modern, true) else {
            return;
        };
        let without = shoot(&scene, landed, Look::Modern, false).expect("a GPU drew one page");
        assert!(
            differing(&with, &without) > 300,
            "the dust shows after the landing: {} pixels, {} impacts in the frame",
            differing(&with, &without),
            scene.frame(landed).impacts.len()
        );
        let before = LANDS as f32 - 10.0;
        let with = shoot(&scene, before, Look::Modern, true).expect("a GPU");
        let without = shoot(&scene, before, Look::Modern, false).expect("a GPU");
        assert_eq!(differing(&with, &without), 0, "no dust before the landing");
    });
}

#[test]
fn mode13h_is_untouched_by_the_dust() {
    common::gpu_test(|| {
        let scene = scene();
        #[expect(clippy::cast_precision_loss, reason = "a small tick")]
        let landed = LANDS as f32 + 15.0;
        let Some(with) = shoot(&scene, landed, Look::Mode13h, true) else {
            return;
        };
        let without = shoot(&scene, landed, Look::Mode13h, false).expect("a GPU drew one page");
        assert_eq!(with.rgba(), without.rgba());
    });
}
