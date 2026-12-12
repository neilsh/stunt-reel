//! Pins the modern look's lamp pools (#2503, `fs_modern_lamp_pool` in `mode13h.wgsl`): at night
//! a world lamp lights the surface below it, found from the main pass's depth, screened over the
//! scene so no pixel darkens; a surface farther below than the pool reaches, or any surface by
//! day, takes no pool, and only the lamp's own disc changes the page.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::film_looking_at;
use crate::modern::{UNSHADED, pixel, tilted_facet};
use crate::modern_lamps::{PLAIN, centre, changed, page_radius, world_dot};
use crate::scene_renderer::world_of;

use stunt_core::contracts::{ActorTransform, PaletteControls, SodModelIr};
use stunt_core::scene::FilmScene;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage, SunPreset};

/// The floor's shape id and palette index (a mid grey).
const FLOOR_SHAPE: u16 = 7;
const FLOOR_INDEX: u8 = 40;
/// Where the eye stands and looks, metres.
const EYE: [f32; 3] = [0.0, 6.0, 25.0];
const TARGET: [f32; 3] = [0.0, -4.0, 0.0];

/// The page of a world lamp at the origin over a level floor `drop` metres below it, 30 m
/// across each way, under `sun`; with `lamp` false the same page without the lamp. `None`
/// without a GPU adapter.
fn shoot(lamp: bool, drop: f32, sun: SunPreset) -> Option<RenderedPage> {
    let floor = ActorTransform {
        actor_id: 0,
        model_name: "FLOOR".to_string(),
        shape_id: FLOOR_SHAPE,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, -drop, 0.0],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let film = film_looking_at(EYE, TARGET, vec![floor], PaletteControls::default().sky);
    // Two-sided, so it shows from above whatever its winding.
    let floor_shape = tilted_facet(30.0, FLOOR_INDEX, UNSHADED | 0x02, [0.0, 0.0, -1.0]);
    let world = if lamp {
        world_dot()
    } else {
        SodModelIr::new("EMPTY")
    };
    let scene = FilmScene::new(
        film,
        [(FLOOR_SHAPE, floor_shape)].into_iter().collect(),
        Some(world_of(world)),
    );
    let effects = ModernEffects { sun, ..PLAIN };
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(1280, 960),
        RenderOptions {
            look: Look::Modern,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The changed pixels of the lamp page over the one without it, farther from the lamp's centre
/// than its disc at night (twice its day radius, `LAMP_NIGHT_GROW`) reaches.
fn beyond_the_disc(lit: &RenderedPage, unlit: &RenderedPage) -> Vec<(usize, usize)> {
    let (cx, cy) = centre(lit);
    let distance = (EYE[0].powi(2) + EYE[1].powi(2) + EYE[2].powi(2)).sqrt();
    let reach = 2.0 * page_radius(distance) + 2.0;
    changed(lit, unlit)
        .into_iter()
        .filter(|&(x, y)| {
            ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt() > reach
        })
        .collect()
}

#[test]
fn a_lamp_lights_a_pool_on_the_floor_below_it_at_dusk() {
    common::gpu_test(|| {
        let (Some(lit), Some(unlit)) = (
            shoot(true, 2.0, SunPreset::Dusk),
            shoot(false, 2.0, SunPreset::Dusk),
        ) else {
            return;
        };
        let pool = beyond_the_disc(&lit, &unlit);
        assert!(
            pool.len() > 500,
            "the floor round the point below the lamp brightens: {} pixels",
            pool.len()
        );
        for &(x, y) in &pool {
            let (a, b) = (pixel(&lit, x, y), pixel(&unlit, x, y));
            assert!(
                a.iter().zip(&b).all(|(a, b)| a >= b),
                "a pool never darkens the scene: {a:?} over {b:?} at ({x}, {y})"
            );
        }
    });
}

#[test]
fn a_floor_farther_below_than_the_pool_reaches_takes_none() {
    common::gpu_test(|| {
        let (Some(lit), Some(unlit)) = (
            shoot(true, 20.0, SunPreset::Dusk),
            shoot(false, 20.0, SunPreset::Dusk),
        ) else {
            return;
        };
        assert_eq!(beyond_the_disc(&lit, &unlit), Vec::new());
    });
}

#[test]
fn a_lamp_lays_no_pool_by_day() {
    common::gpu_test(|| {
        let (Some(lit), Some(unlit)) = (
            shoot(true, 2.0, SunPreset::Film),
            shoot(false, 2.0, SunPreset::Film),
        ) else {
            return;
        };
        assert_eq!(beyond_the_disc(&lit, &unlit), Vec::new());
    });
}
