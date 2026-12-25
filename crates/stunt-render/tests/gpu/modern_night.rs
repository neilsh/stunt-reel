//! The modern look at dusk and night: the sky, lit walls, window panes and night-lit faces.

use crate::common;
use crate::draw_order::{
    NIGHT_SKY, assert_fades, assert_grey, film_looking_at, shoot_fades, shoot_grey,
};
use crate::modern::{
    DETAIL, FACET_INDEX, Scaled, UNSHADED, brightness, centre, facet, nothing, palette_colour,
    pitched, pixel, shoot_cloud_sky, shoot_scene_at, wall_scene_under, windowed_wall,
};
use stunt_core::contracts::{PaletteControls, SCENERY_PROP, SodModelIr, WindowMode};
use stunt_core::scene::FilmScene;
use stunt_render::{Look, ModernEffects, Offscreen, RenderedPage};

/// The time of day `sun` on its own.
fn sun_at(sun: stunt_render::SunPreset) -> ModernEffects {
    ModernEffects {
        detail: false,
        sun,
        ..DETAIL
    }
}

#[test]
fn the_dusk_sky_is_warmer_toward_the_sun_and_deeper_away_from_it() {
    common::gpu_test(|| {
        // The dusk sun stands low on `-x`: look that way, just above the horizon.
        let target = [-100.0, 5.0, 0.0];
        let (Some(film), Some(dusk)) = (
            shoot_cloud_sky(target, sun_at(stunt_render::SunPreset::Film), 0.0),
            shoot_cloud_sky(target, sun_at(stunt_render::SunPreset::Dusk), 0.0),
        ) else {
            return;
        };
        let warmth = |rgb: [u8; 3]| f64::from(rgb[0]) / f64::from(rgb[2].max(1));
        let (x, y) = (film.width() as usize / 2, film.height() as usize / 3);
        let (before, after) = (pixel(&film, x, y), pixel(&dusk, x, y));
        assert!(
            warmth(after) > warmth(before) + 0.2,
            "{before:?} -> {after:?}"
        );
        // Away from the sun no glow reaches: only the time of day's tint changes the sky.
        let away = [100.0, 30.0, 0.0];
        let (Some(film_away), Some(dusk_away)) = (
            shoot_cloud_sky(away, sun_at(stunt_render::SunPreset::Film), 0.0),
            shoot_cloud_sky(away, sun_at(stunt_render::SunPreset::Dusk), 0.0),
        ) else {
            return;
        };
        let (before, after) = (pixel(&film_away, x, y), pixel(&dusk_away, x, y));
        assert!(
            brightness(after) * 10 < brightness(before) * 9,
            "the zenith side deepens: {before:?} -> {after:?}"
        );
    });
}

/// [`facet`] turned to face `-x`, toward the dusk sun.
fn facet_toward_minus_x(s: f32, index: u8) -> SodModelIr {
    let mut ir = facet(s, index, UNSHADED);
    for v in &mut ir.vertices {
        let [x, y, z] = v.position;
        v.position = [-z, y, x];
        let [nx, ny, nz] = v.normal;
        v.normal = [-nz, ny, nx];
    }
    ir
}

#[test]
fn a_wall_facing_the_dusk_sun_is_warmer_than_under_the_films() {
    common::gpu_test(|| {
        let scene = FilmScene::with_single_model(
            film_looking_at(
                [-30.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                Vec::new(),
                PaletteControls::default().sky,
            ),
            facet_toward_minus_x(2.0, FACET_INDEX).scaled(5.0),
        );
        let shot = |sun| shoot_scene_at(&scene, Look::Modern, sun_at(sun), 0.0);
        let (Some(film), Some(dusk), Some(unlit)) = (
            shot(stunt_render::SunPreset::Film),
            shot(stunt_render::SunPreset::Dusk),
            palette_colour(FACET_INDEX, PaletteControls::default().sky),
        ) else {
            return;
        };
        // The noon sun stands overhead, so the wall takes the fill alone; at dusk it takes the
        // orange sun too, warmer than its own palette colour, which a white light would keep.
        let warmth = |rgb: [u8; 3]| f64::from(rgb[0]) / f64::from(rgb[2].max(1));
        let (before, after) = (centre(&film), centre(&dusk));
        assert_ne!(before, pixel(&film, 0, 0), "the wall fills the centre");
        assert!(warmth(after) > warmth(before), "{before:?} -> {after:?}");
        assert!(
            warmth(after) > warmth(unlit) * 1.03,
            "{unlit:?} -> {after:?}"
        );
    });
}

#[test]
fn dusk_and_a_night_sun_light_window_panes_and_dawn_and_noon_do_not() {
    common::gpu_test(|| {
        let shot = |mode, sky, sun| {
            let effects = ModernEffects { sun, ..DETAIL };
            shoot_scene_at(
                &windowed_wall(45, 40.0, sky, mode),
                Look::Modern,
                effects,
                25.0,
            )
        };
        let lit = |page: &RenderedPage| {
            (0..page.height() as usize)
                .flat_map(|y| (0..page.width() as usize).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    let [r, g, b] = pixel(page, x, y);
                    r > 200 && g > 140 && u16::from(r) > u16::from(b) + 60
                })
                .count()
        };
        for mode in [WindowMode::Grid, WindowMode::Glass] {
            let (Some(noon), Some(night), Some(dawn), Some(dusk)) = (
                shot(mode, 0x002D, stunt_render::SunPreset::Film),
                shot(mode, 0x4000, stunt_render::SunPreset::Film),
                shot(mode, 0x002D, stunt_render::SunPreset::Dawn),
                shot(mode, 0x002D, stunt_render::SunPreset::Dusk),
            ) else {
                return;
            };
            assert_eq!(lit(&noon), 0, "{mode:?}: no pane is lit at noon");
            assert_eq!(lit(&dawn), 0, "{mode:?}: no pane is lit at dawn");
            assert!(
                lit(&dusk) > 100,
                "{mode:?}: {} lit pixels at dusk",
                lit(&dusk)
            );
            assert!(
                lit(&night) > 100,
                "{mode:?}: {} lit pixels at night",
                lit(&night)
            );
        }
    });
}

#[test]
fn night_light_faces_fade_in_with_the_night_and_glow_at_dusk() {
    common::gpu_test(|| {
        let shot = |index, sky, sun| {
            let page = shoot_scene_at(
                &wall_scene_under(index, 40.0, sky),
                Look::Modern,
                sun_at(sun),
                25.0,
            )?;
            Some(centre(&page))
        };
        let film = stunt_render::SunPreset::Film;
        // Variable 13 at noon, half-way into the night term's fade, and past PLAYONE's switch.
        let (Some(noon), Some(evening), Some(night), Some(dusk)) = (
            shot(213, 0x002D, film),
            shot(213, 0x3000, film),
            shot(213, 0x4000, film),
            shot(213, 0x002D, stunt_render::SunPreset::Dusk),
        ) else {
            return;
        };
        let amber = |[r, _, b]: [u8; 3]| i32::from(r) - i32::from(b);
        assert!(
            amber(noon) < amber(evening) && amber(evening) < amber(night),
            "213 fades in: {noon:?} -> {evening:?} -> {night:?}"
        );
        assert!(
            night[0] > 220 && night[2] < 120,
            "213 glows amber at night: {night:?}"
        );
        assert!(
            amber(dusk) > amber(noon) + 100,
            "213 glows at dusk: {noon:?} -> {dusk:?}"
        );
        let (Some(white_noon), Some(white_night)) =
            (shot(214, 0x002D, film), shot(214, 0x4000, film))
        else {
            return;
        };
        assert!(
            white_night.iter().all(|&c| c > 200),
            "214 glows white at night: {white_noon:?} -> {white_night:?}"
        );
        // Its neighbour 212, a magenta, takes no light: a light's share of white would lift green.
        let (Some(plain_noon), Some(plain_night)) =
            (shot(212, 0x002D, film), shot(212, 0x4000, film))
        else {
            return;
        };
        assert!(
            plain_night[1] < 40,
            "212 stays unlit: {plain_noon:?} -> {plain_night:?}"
        );
    });
}

#[test]
fn dawn_and_dusk_leave_the_mode13h_look_alone() {
    common::gpu_test(|| {
        let target = [-100.0, 5.0, 0.0];
        let scene = FilmScene::with_single_model(
            film_looking_at(
                [0.0, 0.0, 0.0],
                target,
                Vec::new(),
                PaletteControls::default().sky,
            ),
            facet(2.0, FACET_INDEX, UNSHADED).scaled(10.0),
        );
        let pages: Vec<_> = [
            stunt_render::SunPreset::Film,
            stunt_render::SunPreset::Dawn,
            stunt_render::SunPreset::Dusk,
        ]
        .into_iter()
        .map(|sun| shoot_scene_at(&scene, Look::Mode13h, sun_at(sun), 0.0))
        .collect();
        let [Some(film), Some(dawn), Some(dusk)] = pages.as_slice() else {
            return;
        };
        assert_eq!(film.rgba(), dawn.rgba());
        assert_eq!(film.rgba(), dusk.rgba());
    });
}

#[test]
fn a_films_brightness_fades_lit_panes_unlit_glass_and_clouds() {
    common::gpu_test(|| {
        let total = |page: &RenderedPage, (x, y): (usize, usize)| {
            pixel(page, x, y).iter().map(|&c| i32::from(c)).sum::<i32>()
        };
        for mode in [WindowMode::Grid, WindowMode::Glass] {
            let scene = windowed_wall(45, 40.0, NIGHT_SKY, mode);
            let Some(wall) = shoot_fades(&scene, Offscreen::default(), DETAIL, None) else {
                return;
            };
            let width = wall[0].width() as usize;
            let panes: Vec<(usize, usize)> = (0..wall[0].layers().len())
                .filter(|&n| wall[0].layers()[n] == u32::from(SCENERY_PROP))
                .map(|n| (n % width, n / width))
                .collect();
            let lit = panes
                .iter()
                .copied()
                .max_by_key(|&at| total(&wall[0], at))
                .expect("a wall");
            assert!(total(&wall[0], lit) > 400, "{mode:?}: no lit pane");
            assert_fades(
                &format!("{mode:?} pane"),
                wall.each_ref().map(|p| total(p, lit)),
            );
            let glowing = panes.iter().filter(|&&at| total(&wall[2], at) > 0).count();
            assert_eq!(glowing, 0, "{mode:?}: glass on a black screen");
            let darkest = panes.iter().map(|&at| total(&wall[0], at)).min();
            // The glass's own tint takes the night darkening, as scene colour; a light's fade would not.
            assert!(
                darkest < Some(65),
                "{mode:?}: unlit glass {darkest:?} at night"
            );
            let grey = shoot_grey(&scene, Offscreen::default(), DETAIL, None)
                .expect("a GPU drew the first pages");
            assert_grey(&format!("{mode:?} windows"), &grey);
        }
        let scene = FilmScene::with_single_model(
            film_looking_at([0.0; 3], pitched(20.0), Vec::new(), NIGHT_SKY),
            nothing(),
        );
        let clouds = ModernEffects {
            clouds: true,
            ..ModernEffects::default()
        };
        let clear = ModernEffects::default();
        let (Some(cloudy), Some(bare)) = (
            shoot_fades(&scene, Offscreen::default(), clouds, None),
            shoot_fades(&scene, Offscreen::default(), clear, None),
        ) else {
            return;
        };
        let width = cloudy[0].width() as usize;
        let gain = |i: usize, at| total(&cloudy[i], at) - total(&bare[i], at);
        let thickest = (0..cloudy[0].layers().len())
            .map(|n| (n % width, n / width))
            .max_by_key(|&at| gain(0, at))
            .expect("a page");
        assert!(gain(0, thickest) > 40, "no cloud in view");
        assert_fades("cloud", [0, 1, 2].map(|i| total(&cloudy[i], thickest)));
        let cloud = total(&cloudy[0], thickest);
        assert!(
            cloud < 300,
            "a cloud keeps its brightness at night: {cloud}"
        );
        let grey = shoot_grey(&scene, Offscreen::default(), clouds, None)
            .expect("a GPU drew the first pages");
        assert_grey("clouds", &grey);
    });
}
