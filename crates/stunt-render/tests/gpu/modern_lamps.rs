//! Pins the modern look's `OP_DOT` lamps (`lamp_clip` in `mode13h.wgsl`): the parity look keeps
//! `PLAYONE`'s one pixel and the diagnostic look one Mode 13h pixel, while the modern look draws a
//! disc, in a shape and in the world (whose draw has its own vertex stage, `vs_terrain`), that
//! shrinks with distance, whose centre is bright enough for the bloom's bright pass, that the
//! bloom haloes, and whose flicker follows the film tick alone.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_with_sky, push_mesh};
use crate::modern::pixel;
use crate::scene_renderer::world_of;

use std::collections::HashMap;

use stunt_core::contracts::{DecodeMode, PaletteControls, SCENERY_PROP, SodModelIr, SodVertex};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{OP_DOT, OP_ID, OP_LINECOL, OP_RETURN, OP_VECTORS, decode_sod};
use stunt_render::{
    BLOOM_THRESHOLD_HIGH, LAYER_NONE, Look, ModernEffects, Offscreen, RenderOptions, RenderedPage,
};

/// The runway and bridge lamps' palette index.
const LAMP_INDEX: u8 = 218;

/// Every modern effect off.
const PLAIN: ModernEffects = ModernEffects {
    grade: false,
    vignette: false,
    detail: false,
    antialias: false,
    bloom: false,
    sun_shadows: false,
    explosions: stunt_render::Explosions::Cels,
};

/// A shape of one `OP_DOT` at its origin, in [`LAMP_INDEX`].
fn dot_shape() -> SodModelIr {
    let words: Vec<u16> = vec![
        OP_ID,
        100,
        0,
        0,
        0,
        OP_VECTORS,
        1,
        0,
        0,
        0,
        0,
        OP_LINECOL,
        u16::from(LAMP_INDEX),
        OP_DOT,
        0,
        OP_RETURN,
    ];
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "DOT", None, DecodeMode::Strict).expect("the dot shape decodes")
}

/// [`dot_shape`]'s quad as the world's one prop.
fn world_dot() -> SodModelIr {
    let dot = dot_shape();
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    ir.vertices = dot
        .vertices
        .iter()
        .map(|v| SodVertex {
            scenery_class: SCENERY_PROP,
            ..*v
        })
        .collect();
    let count = ir.vertices.len();
    push_mesh(&mut ir, "WORLD_PROP", count, &dot.indices, false);
    ir
}

/// Where the dot is drawn: a shape placed in the scene, or the world.
#[derive(Clone, Copy, Debug)]
enum Holder {
    Shape,
    World,
}

/// The dot in `holder` seen from `distance` metres down +Z in `look` with `effects` onto `page`, at
/// each of `ticks`; `None` without a GPU adapter.
fn shoot_in(
    holder: Holder,
    distance: f32,
    look: Look,
    effects: ModernEffects,
    page: Offscreen,
    ticks: &[f32],
) -> Option<Vec<RenderedPage>> {
    let film = film_with_sky(
        [0.0, 0.0, distance],
        Vec::new(),
        PaletteControls::default().sky,
    );
    let scene = match holder {
        Holder::Shape => FilmScene::with_single_model(film, dot_shape()),
        Holder::World => FilmScene::new(film, HashMap::new(), Some(world_of(world_dot()))),
    };
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        page,
        RenderOptions {
            look,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some(ticks.iter().map(|&t| test.draw(&scene.frame(t))).collect())
}

/// [`shoot_in`] for the dot in a shape.
fn shoot(
    distance: f32,
    look: Look,
    effects: ModernEffects,
    page: Offscreen,
    ticks: &[f32],
) -> Option<Vec<RenderedPage>> {
    shoot_in(Holder::Shape, distance, look, effects, page, ticks)
}

/// [`shoot_in`] at tick 0 on a 1280x960 page.
fn shoot_large_in(
    holder: Holder,
    distance: f32,
    look: Look,
    effects: ModernEffects,
) -> Option<RenderedPage> {
    let pages = shoot_in(
        holder,
        distance,
        look,
        effects,
        Offscreen::new(1280, 960),
        &[0.0],
    )?;
    pages.into_iter().next()
}

/// [`shoot_large_in`] for the dot in a shape.
fn shoot_large(distance: f32, look: Look, effects: ModernEffects) -> Option<RenderedPage> {
    shoot_large_in(Holder::Shape, distance, look, effects)
}

/// The pixels the lamp covers in the index plane, as (column, row).
fn footprint(page: &RenderedPage) -> Vec<(usize, usize)> {
    let width = page.width() as usize;
    page.layers()
        .iter()
        .zip(page.indices())
        .enumerate()
        .filter(|&(_, (&layer, &index))| layer != LAYER_NONE && index == LAMP_INDEX)
        .map(|(at, _)| (at % width, at / width))
        .collect()
}

/// The Rec. 709 luma of an 8-bit colour, `0..=1`.
fn luma([r, g, b]: [u8; 3]) -> f32 {
    (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / 255.0
}

/// The highest luma among the lamp's pixels.
fn core_luma(page: &RenderedPage) -> f32 {
    footprint(page)
        .into_iter()
        .map(|(x, y)| luma(pixel(page, x, y)))
        .fold(0.0, f32::max)
}

/// The colours of `page` at `pixels`.
fn colours(page: &RenderedPage, pixels: &[(usize, usize)]) -> Vec<[u8; 3]> {
    pixels.iter().map(|&(x, y)| pixel(page, x, y)).collect()
}

#[test]
fn the_parity_look_keeps_one_pixel() {
    common::gpu_test(|| {
        for holder in [Holder::Shape, Holder::World] {
            let Some(pages) = shoot_in(
                holder,
                40.0,
                Look::Mode13h,
                PLAIN,
                Offscreen::new(320, 200).with_viewport_rows(185),
                &[0.0],
            ) else {
                return;
            };
            assert_eq!(
                footprint(&pages[0]).len(),
                1,
                "the dot in the {holder:?} is one pixel"
            );
        }
    });
}

#[test]
fn the_diagnostic_look_keeps_one_mode13h_pixel() {
    common::gpu_test(|| {
        for holder in [Holder::Shape, Holder::World] {
            let Some(page) = shoot_large_in(holder, 40.0, Look::Diagnostic, PLAIN) else {
                return;
            };
            let covered = footprint(&page).len();
            // A Mode 13h pixel is 4 page pixels wide and 4.8 tall at 1280x960.
            assert!(
                (1..=25).contains(&covered),
                "the dot in the {holder:?} covers {covered} pixels"
            );
        }
    });
}

#[test]
fn a_modern_lamp_is_a_disc_that_shrinks_with_distance() {
    common::gpu_test(|| {
        for holder in [Holder::Shape, Holder::World] {
            let (Some(near), Some(far)) = (
                shoot_large_in(holder, 40.0, Look::Modern, PLAIN),
                shoot_large_in(holder, 400.0, Look::Modern, PLAIN),
            ) else {
                return;
            };
            // 1.5 Mode 13h columns of radius near, 0.75 far: discs 12 and 6 page pixels across.
            let (n, f) = (footprint(&near).len(), footprint(&far).len());
            assert!(
                (90..=130).contains(&n),
                "the near lamp in the {holder:?} covers {n} pixels"
            );
            assert!(
                (20..=36).contains(&f),
                "the far lamp in the {holder:?} covers {f} pixels"
            );
        }
    });
}

#[test]
fn a_modern_lamps_centre_clears_the_bloom_threshold() {
    common::gpu_test(|| {
        for distance in [40.0, 400.0] {
            let Some(page) = shoot_large(distance, Look::Modern, PLAIN) else {
                return;
            };
            let l = core_luma(&page);
            assert!(
                l >= BLOOM_THRESHOLD_HIGH,
                "the lamp's centre at {distance} m has luma {l}"
            );
        }
    });
}

#[test]
fn the_bloom_haloes_a_modern_lamp() {
    common::gpu_test(|| {
        let (Some(plain), Some(bloomed)) = (
            shoot_large(40.0, Look::Modern, PLAIN),
            shoot_large(
                40.0,
                Look::Modern,
                ModernEffects {
                    bloom: true,
                    ..PLAIN
                },
            ),
        ) else {
            return;
        };
        let lamp = footprint(&plain);
        let right = lamp.iter().map(|&(x, _)| x).max().expect("the lamp draws");
        let row = lamp.iter().map(|&(_, y)| y).sum::<usize>() / lamp.len();
        let beside = (right + 2, row);
        let (before, after) = (
            pixel(&plain, beside.0, beside.1),
            pixel(&bloomed, beside.0, beside.1),
        );
        assert!(
            luma(after) > luma(before),
            "beside the lamp, {before:?} without bloom and {after:?} with it"
        );
    });
}

#[test]
fn a_modern_lamp_flickers_with_the_film_tick_alone() {
    common::gpu_test(|| {
        let ticks = [0.0, 0.0, 8.0, 17.0, 25.0];
        let Some(pages) = shoot(40.0, Look::Modern, PLAIN, Offscreen::new(1280, 960), &ticks)
        else {
            return;
        };
        let lamp = footprint(&pages[0]);
        let first = colours(&pages[0], &lamp);
        assert_eq!(
            first,
            colours(&pages[1], &lamp),
            "a tick renders the same twice"
        );
        assert!(
            pages[2..].iter().any(|p| colours(p, &lamp) != first),
            "the lamp's colour changes across ticks"
        );
    });
}
