//! Pins the modern look's lamp pools (#2503, `fs_modern_lamp_pool` in `mode13h.wgsl`): at night
//! a world lamp lights the surface below it, found from the main pass's depth, screened over the
//! scene so no pixel darkens; a surface farther below than the pool reaches, or any surface by
//! day, takes no pool, and only the lamp's own disc changes the page.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{
    NIGHT_SKY, assert_fades, assert_grey, film_looking_at, shoot_fades, shoot_grey,
};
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

/// The deck's shape id and palette index, distinct from the floor's.
const DECK_SHAPE: u16 = 8;
const DECK_INDEX: u8 = 56;

/// A level slab: its shape id, metres below the lamp, half-width and palette index.
type Slab = (u16, f32, f32, u8);

/// A world lamp at the origin over level `slabs`; with `lamp` false the same scene without it.
fn scene_over(lamp: bool, slabs: &[Slab]) -> FilmScene {
    let actors = slabs
        .iter()
        .enumerate()
        .map(|(i, &(shape_id, drop, _, _))| ActorTransform {
            actor_id: u32::try_from(i).expect("few slabs"),
            model_name: "SLAB".to_string(),
            shape_id,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0, -drop, 0.0],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        })
        .collect();
    let film = film_looking_at(EYE, TARGET, actors, PaletteControls::default().sky);
    // Two-sided, so each shows from above whatever its winding.
    let shapes = slabs
        .iter()
        .map(|&(shape_id, _, half, index)| {
            (
                shape_id,
                tilted_facet(half, index, UNSHADED | 0x02, [0.0, 0.0, -1.0]),
            )
        })
        .collect();
    let world = if lamp {
        world_dot()
    } else {
        SodModelIr::new("EMPTY")
    };
    FilmScene::new(film, shapes, Some(world_of(world)))
}

/// The page of [`scene_over`] under `sun`, or `None` without a GPU adapter.
fn shoot_over(lamp: bool, slabs: &[Slab], sun: SunPreset) -> Option<RenderedPage> {
    let scene = scene_over(lamp, slabs);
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

/// [`shoot_over`] a floor `drop` metres below the lamp, 30 m across each way.
fn shoot(lamp: bool, drop: f32, sun: SunPreset) -> Option<RenderedPage> {
    shoot_over(lamp, &[(FLOOR_SHAPE, drop, 30.0, FLOOR_INDEX)], sun)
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

#[test]
fn a_raised_deck_takes_the_pool_and_the_ground_far_below_it_none() {
    common::gpu_test(|| {
        let slabs = [
            (DECK_SHAPE, 2.0, 4.0, DECK_INDEX),
            (FLOOR_SHAPE, 20.0, 30.0, FLOOR_INDEX),
        ];
        let (Some(lit), Some(unlit)) = (
            shoot_over(true, &slabs, SunPreset::Dusk),
            shoot_over(false, &slabs, SunPreset::Dusk),
        ) else {
            return;
        };
        let pool = beyond_the_disc(&lit, &unlit);
        let width = unlit.width() as usize;
        let on = |index: u8| {
            pool.iter()
                .filter(|&&(x, y)| unlit.indices().get(y * width + x) == Some(&index))
                .count()
        };
        assert!(
            on(DECK_INDEX) > 200,
            "the deck brightens: {} pixels",
            on(DECK_INDEX)
        );
        assert_eq!(on(FLOOR_INDEX), 0, "the ground 20 m below takes no pool");
    });
}

#[test]
fn a_films_brightness_fades_a_pool() {
    common::gpu_test(|| {
        let slabs = [(FLOOR_SHAPE, 2.0, 30.0, FLOOR_INDEX)];
        // The film's own night lays the pools, so a grey film's page has no preset's colour.
        let shot = |lamp| {
            let scene = scene_over(lamp, &slabs);
            shoot_fades(&scene, Offscreen::new(1280, 960), PLAIN, Some(NIGHT_SKY))
        };
        let (Some(lit), Some(unlit)) = (shot(true), shot(false)) else {
            return;
        };
        let gain = |i: usize, (x, y): (usize, usize)| {
            let (a, b) = (pixel(&lit[i], x, y), pixel(&unlit[i], x, y));
            a.iter()
                .zip(b)
                .map(|(&a, b)| i32::from(a) - i32::from(b))
                .sum::<i32>()
        };
        let brightest = beyond_the_disc(&lit[0], &unlit[0])
            .into_iter()
            .max_by_key(|&at| gain(0, at))
            .expect("a pool");
        assert_fades("pool", [0, 1, 2].map(|i| gain(i, brightest)));
        // Full light at night: the night darkening must not reach it.
        assert!(gain(0, brightest) > 120, "{}", gain(0, brightest));
        assert!(lit[2].rgba() == unlit[2].rgba(), "a pool on a black screen");
        let scene = scene_over(true, &slabs);
        let grey = shoot_grey(&scene, Offscreen::new(1280, 960), PLAIN, Some(NIGHT_SKY))
            .expect("a GPU drew the first pages");
        assert_grey("pool", &grey);
    });
}
