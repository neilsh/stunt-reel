//! The modern look's water: the ocean's fog, ripples, reflection and glint.

use crate::common;
use crate::draw_order::film_looking_at;
use crate::modern::{
    DETAIL, FOG_INDEX, OCEAN, distance, flat_world, green_index, ocean_scene, ocean_scene_from,
    palette_colour, pixel, shoot_scene, shoot_scene_at,
};
use crate::scene_renderer::world_of;
use std::collections::HashMap;
use stunt_core::contracts::{SCENERY_OCEAN, SCENERY_TERRAIN};
use stunt_core::island_palette::IslandPalette;
use stunt_core::scene::FilmScene;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

#[test]
fn the_oceans_fog_at_a_pixel_matches_a_small_quad_in_its_plane() {
    common::gpu_test(|| {
        let (Some(big), Some(small)) = (
            shoot_scene(
                &ocean_scene(32_000.0),
                Look::Modern,
                ModernEffects::default(),
            ),
            shoot_scene(&ocean_scene(300.0), Look::Modern, ModernEffects::default()),
        ) else {
            return;
        };
        let Some(fog) = palette_colour(FOG_INDEX, 0x002D) else {
            return;
        };
        let (w, h) = (big.width() as usize, big.height() as usize);
        let x = w / 2;
        let mut visible = false;
        for y in 3 * h / 4..h {
            let (b, s) = (pixel(&big, x, y), pixel(&small, x, y));
            assert!(
                b.iter().zip(s).all(|(&p, q)| p.abs_diff(q) <= 2),
                "row {y}: the 32 km ocean is {b:?}, the 300 m one {s:?}, fog {fog:?}"
            );
            visible |= distance(b, fog) > 30;
        }
        assert!(visible, "no near ocean row differs from the fog {fog:?}");
    });
}

#[test]
fn the_ocean_fades_into_the_fog_toward_the_horizon() {
    common::gpu_test(|| {
        let Some(page) = shoot_scene(
            &ocean_scene(32_000.0),
            Look::Modern,
            ModernEffects::default(),
        ) else {
            return;
        };
        let Some(fog) = palette_colour(FOG_INDEX, 0x002D) else {
            return;
        };
        let (w, h) = (page.width() as usize, page.height() as usize);
        let x = w / 2;
        let near = pixel(&page, x, 3 * h / 4);
        assert!(
            distance(near, fog) > 30,
            "the near ocean {near:?} is the fog {fog:?}"
        );
        let between = |p: [u8; 3]| {
            (0..3).all(|c| {
                let (lo, hi) = (near[c].min(fog[c]), near[c].max(fog[c]));
                p[c] + 2 >= lo && p[c] <= hi + 2
            })
        };
        let partial = (h / 2 + 1..3 * h / 4).any(|y| {
            let p = pixel(&page, x, y);
            between(p) && distance(p, near) > 6 && distance(p, fog) > 6
        });
        assert!(
            partial,
            "no row between the horizon and row {} is a partial fog between {near:?} and {fog:?}: {:?}",
            3 * h / 4,
            (h / 2..3 * h / 4)
                .map(|y| pixel(&page, x, y))
                .collect::<Vec<_>>()
        );
    });
}

/// The modern page of the ocean reaching 32 km from the origin seen from `eye` toward `target`, and the fog colour.
fn ocean_from_above(eye: [f32; 3], target: [f32; 3]) -> Option<(RenderedPage, [u8; 3])> {
    let page = shoot_scene(
        &ocean_scene_from(32_000.0, eye, target),
        Look::Modern,
        ModernEffects::default(),
    )?;
    Some((page, palette_colour(FOG_INDEX, 0x002D)?))
}

#[test]
fn the_ocean_stays_clear_of_the_fog_from_very_high_up() {
    common::gpu_test(|| {
        let Some((page, fog)) = ocean_from_above([0.0, 10_000.0, 0.0], [0.0, 0.0, -1_000.0]) else {
            return;
        };
        let (w, h) = (page.width() as usize, page.height() as usize);
        let below = pixel(&page, w / 2, h / 2);
        assert!(
            distance(below, fog) > 30,
            "the sea {below:?} from 10 km up is the fog {fog:?}"
        );
    });
}

#[test]
fn the_sea_s_edge_is_fogged_out_for_an_eye_high_up_and_off_centre() {
    common::gpu_test(|| {
        // The centre of the page is the ocean quad's +x edge.
        let Some((page, _)) = ocean_from_above([10_000.0, 10_000.0, 0.0], [32_000.0, 0.0, 0.0])
        else {
            return;
        };
        let (w, h) = (page.width() as usize, page.height() as usize);
        let column: Vec<_> = (h / 4..3 * h / 4).map(|y| pixel(&page, w / 2, y)).collect();
        let step = column.windows(2).map(|p| distance(p[0], p[1])).max();
        assert!(
            step <= Some(6),
            "a step of {step:?} where the sea ends: {column:?}"
        );
    });
}

#[test]
fn the_page_is_all_fog_from_far_above_the_fog_s_end() {
    common::gpu_test(|| {
        let Some((page, fog)) = ocean_from_above([0.0, 70_000.0, 0.0], [0.0, 0.0, -1_000.0]) else {
            return;
        };
        let (w, h) = (page.width() as usize, page.height() as usize);
        let below = pixel(&page, w / 2, h / 2);
        assert!(
            distance(below, fog) <= 2,
            "the sea {below:?} from 70 km up is not the fog {fog:?}"
        );
    });
}

/// The ocean pixels (layer 1) of `page`, as `(x, y)`.
fn ocean_pixels(page: &RenderedPage) -> Vec<(usize, usize)> {
    let width = page.width() as usize;
    page.layers()
        .iter()
        .enumerate()
        .filter(|&(_, &layer)| layer == u32::from(SCENERY_OCEAN))
        .map(|(n, _)| (n % width, n / width))
        .collect()
}

#[test]
fn the_ripples_render_the_same_every_time_at_a_tick() {
    common::gpu_test(|| {
        let scene = ocean_scene(32_000.0);
        let Some(mut test) = common::gpu_or_skip_offscreen(
            &scene,
            Offscreen::default(),
            RenderOptions {
                look: Look::Modern,
                effects: DETAIL,
                ..RenderOptions::default()
            },
        ) else {
            return;
        };
        let first = test.draw(&scene.frame(25.0));
        let again = test.draw(&scene.frame(25.0));
        let Some(fresh) = shoot_scene_at(&scene, Look::Modern, DETAIL, 25.0) else {
            return;
        };
        assert_eq!(
            first.rgba(),
            again.rgba(),
            "one renderer drew tick 25 twice differently"
        );
        assert_eq!(
            first.rgba(),
            fresh.rgba(),
            "two renderers drew tick 25 differently"
        );
    });
}

#[test]
fn the_ripples_move_with_the_tick_on_the_ocean_only_and_fade_with_distance() {
    common::gpu_test(|| {
        let scene = ocean_scene(32_000.0);
        let (Some(before), Some(after)) = (
            shoot_scene_at(&scene, Look::Modern, DETAIL, 0.0),
            shoot_scene_at(&scene, Look::Modern, DETAIL, 25.0),
        ) else {
            return;
        };
        let ocean = ocean_pixels(&before);
        let height = before.height() as usize;
        assert!(
            ocean.len() > 1000,
            "the ocean covers {} pixels",
            ocean.len()
        );
        assert_eq!(before.layers(), after.layers(), "the planes moved");
        let width = before.width() as usize;
        for (n, &layer) in before.layers().iter().enumerate() {
            if layer != u32::from(SCENERY_OCEAN) {
                let (x, y) = (n % width, n / width);
                assert_eq!(
                    pixel(&before, x, y),
                    pixel(&after, x, y),
                    "({x}, {y}) is not ocean"
                );
            }
        }
        // The share of ocean pixels that changed in the quarter of the ocean's rows nearest the
        // horizon and in the quarter nearest the camera.
        let top = ocean.iter().map(|&(_, y)| y).min().expect("ocean rows");
        let quarter = (height - top) / 4;
        let changed_share = |rows: std::ops::Range<usize>| {
            let inside: Vec<_> = ocean.iter().filter(|(_, y)| rows.contains(y)).collect();
            let changed = inside
                .iter()
                .filter(|&&&(x, y)| pixel(&before, x, y) != pixel(&after, x, y))
                .count();
            changed as f64 / inside.len() as f64
        };
        let far = changed_share(top..top + quarter);
        let near = changed_share(height - quarter..height);
        assert!(near > 0.5, "only {near:.3} of the near ocean moved");
        assert!(
            far < near,
            "the far ocean moved more ({far:.3}) than the near ({near:.3})"
        );
    });
}

/// A terrain quad in palette `index` with the ocean scene's camera, no actors.
fn terrain_scene(index: u8) -> FilmScene {
    let h = 32_000.0;
    let ir = flat_world([[-h, -h], [h, -h], [h, h], [-h, h]], index, SCENERY_TERRAIN);
    FilmScene::new(
        film_looking_at([0.0, 22.0, 0.0], [0.0, 22.0, -1000.0], Vec::new(), 0x002D),
        HashMap::new(),
        Some(world_of(ir)),
    )
}

/// How many pixels differ between ticks 0 and 25 with surface detail on.
fn moved_pixels(scene: &FilmScene) -> Option<usize> {
    let before = shoot_scene_at(scene, Look::Modern, DETAIL, 0.0)?;
    let after = shoot_scene_at(scene, Look::Modern, DETAIL, 25.0)?;
    let (width, height) = (before.width() as usize, before.height() as usize);
    Some(
        (0..width * height)
            .filter(|n| pixel(&before, n % width, n / width) != pixel(&after, n % width, n / width))
            .count(),
    )
}

#[test]
fn level_blue_terrain_ripples_as_water_and_green_terrain_does_not() {
    common::gpu_test(|| {
        let (Some(blue), Some(green)) = (
            moved_pixels(&terrain_scene(OCEAN)),
            moved_pixels(&terrain_scene(green_index())),
        ) else {
            return;
        };
        assert!(blue > 1000, "only {blue} pixels of blue terrain moved");
        assert_eq!(green, 0, "{green} pixels of green terrain moved");
    });
}

/// Under the open-model island's palette every grey takes a blue cast (#2469): level ground in
/// a neutral grey or the slate an open model's asphalt snaps to stays dry, and the deep-blue ramp
/// an open model's water snaps to still ripples.
#[test]
fn island_greys_stay_dry_and_its_blue_ramp_ripples() {
    common::gpu_test(|| {
        let island = IslandPalette::new(&[(81, 85, 102), (110, 118, 140), (60, 110, 180)])
            .expect("three anchors");
        let moved = |index| moved_pixels(&terrain_scene(index).with_island_palette(island.clone()));
        let (Some(grey), Some(slate), Some(blue)) = (moved(48), moved(153), moved(141)) else {
            return;
        };
        assert_eq!(grey, 0, "{grey} pixels of island grey ground moved");
        assert_eq!(slate, 0, "{slate} pixels of island asphalt moved");
        assert!(
            blue > 1000,
            "only {blue} pixels of island blue terrain moved"
        );
    });
}

#[test]
fn the_water_reflects_the_sky_toward_the_horizon() {
    common::gpu_test(|| {
        let scene = ocean_scene(32_000.0);
        let (Some(off), Some(on)) = (
            shoot_scene_at(&scene, Look::Modern, ModernEffects::default(), 25.0),
            shoot_scene_at(&scene, Look::Modern, DETAIL, 25.0),
        ) else {
            return;
        };
        // The mean red (the sky's strongest gain over the blue water) that surface detail adds in
        // the quarter of the ocean's rows nearest the horizon and in the quarter nearest the
        // camera.
        let ocean = ocean_pixels(&off);
        let top = ocean.iter().map(|&(_, y)| y).min().expect("ocean rows");
        let height = off.height() as usize;
        let quarter = (height - top) / 4;
        let gain = |rows: std::ops::Range<usize>| {
            let inside: Vec<_> = ocean.iter().filter(|(_, y)| rows.contains(y)).collect();
            inside
                .iter()
                .map(|&&(x, y)| f64::from(pixel(&on, x, y)[0]) - f64::from(pixel(&off, x, y)[0]))
                .sum::<f64>()
                / inside.len() as f64
        };
        // The reflection peaks at `WATER_REFLECT` of the sky at grazing angles and is weaker
        // above them, so the far quarter's mean red stays well under the horizon sky's (about
        // 0.57 of it on lavapipe; 0.97 when the mix overshot by `DETAIL_SCALE`).
        let sky_red = (0..off.width() as usize)
            .map(|x| f64::from(pixel(&on, x, top - 2)[0]))
            .fold(0.0, f64::max);
        let far_rows: Vec<_> = ocean.iter().filter(|&&(_, y)| y < top + quarter).collect();
        let far_red = far_rows
            .iter()
            .map(|&&(x, y)| f64::from(pixel(&on, x, y)[0]))
            .sum::<f64>()
            / far_rows.len() as f64;
        assert!(
            far_red < 0.75 * sky_red,
            "the far water's mean red {far_red:.1} passes the horizon sky's {sky_red:.1}"
        );
        let (far, near) = (gain(top..top + quarter), gain(height - quarter..height));
        assert!(
            far > near + 10.0,
            "the far water gains {far:.1} red, the near {near:.1}"
        );
    });
}

#[test]
fn the_glint_lies_on_the_ocean_ahead_of_the_camera() {
    common::gpu_test(|| {
        let scene = ocean_scene(32_000.0);
        let (Some(off), Some(on)) = (
            shoot_scene_at(&scene, Look::Modern, ModernEffects::default(), 25.0),
            shoot_scene_at(&scene, Look::Modern, DETAIL, 25.0),
        ) else {
            return;
        };
        let width = off.width() as usize;
        let brightness = |p: [u8; 3]| p.iter().map(|&c| f64::from(c)).sum::<f64>();
        // The mean brightening of the ocean in the middle eighth of the columns and in the
        // eighth at each side.
        let gain = |inside: &dyn Fn(usize) -> bool| {
            let pixels: Vec<_> = ocean_pixels(&off)
                .into_iter()
                .filter(|&(x, _)| inside(x))
                .collect();
            pixels
                .iter()
                .map(|&(x, y)| brightness(pixel(&on, x, y)) - brightness(pixel(&off, x, y)))
                .sum::<f64>()
                / pixels.len() as f64
        };
        let middle = gain(&|x| x.abs_diff(width / 2) < width / 16);
        let sides = gain(&|x| x < width / 8 || x >= width - width / 8);
        assert!(
            middle > sides + 10.0,
            "the middle brightened by {middle:.1}, the sides by {sides:.1}"
        );
    });
}
