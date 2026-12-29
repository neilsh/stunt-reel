//! Pins the modern look's `OP_DOT` lamps (`lamp_clip` in `mode13h.wgsl`): the parity look keeps
//! `PLAYONE`'s one pixel and the diagnostic look one Mode 13h pixel, while the modern look draws a
//! disc, in a shape and in the world (whose draw has its own vertex stage, `vs_terrain`), that
//! shrinks with distance: an opaque core whose centre is bright enough for the bloom's bright
//! pass, that the bloom haloes, and whose flicker follows the film tick alone, and round it a
//! glow blended over whatever lies behind the lamp (`renderer/lamps.rs`), no bigger than the disc.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_with_sky, push_mesh};
use crate::modern::{UNSHADED, facet, pixel};
use crate::scene_renderer::world_of;

use stunt_core::contracts::{
    ActorTransform, DecodeMode, NodeKind, PaletteControls, SCENERY_PROP, SodModelIr, SodVertex,
};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{OP_DOT, OP_ID, OP_LINECOL, OP_RETURN, OP_VECTORS, decode_sod};
use stunt_render::{
    BLOOM_THRESHOLD_HIGH, LAYER_NONE, Look, ModernEffects, Offscreen, RenderOptions, RenderedPage,
};

/// The runway and bridge lamps' palette index.
pub(crate) const LAMP_INDEX: u8 = 218;

/// Every modern effect off.
pub(crate) const PLAIN: ModernEffects = ModernEffects {
    grade: false,
    vignette: false,
    detail: false,
    antialias: false,
    cel: false,
    bloom: false,
    sun_shadows: false,
    ambient_occlusion: false,
    lamp_lights: false,
    atmosphere: stunt_render::Atmosphere::Fade,
    clouds: false,
    smoke: stunt_render::Smoke::Cels,
    explosions: stunt_render::Explosions::Cels,
    sparks: stunt_render::Sparks::ADDED,
    dust: false,
    sun: stunt_render::SunPreset::Film,
};

/// A shape of one `OP_DOT` at its origin, in [`LAMP_INDEX`].
pub(crate) fn dot_shape() -> SodModelIr {
    dot_shape_in(LAMP_INDEX)
}

/// A shape of one `OP_DOT` at its origin, in palette `index`.
fn dot_shape_in(index: u8) -> SodModelIr {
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
        u16::from(index),
        OP_DOT,
        0,
        OP_RETURN,
    ];
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "DOT", None, DecodeMode::Strict).expect("the dot shape decodes")
}

/// [`dot_shape`]'s quad as the world's one prop.
pub(crate) fn world_dot() -> SodModelIr {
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

/// What a page shows besides the sky: the dot in `holder`, or with `lamp` false the same scene
/// without it, and with `wall` a square 4 m across of a palette index, an actor drawn after the
/// world, at a height on the axis toward the eye (negative behind the dot).
#[derive(Clone, Copy, Debug)]
struct Setup {
    holder: Holder,
    lamp: bool,
    wall: Option<(u8, f32)>,
}

impl Setup {
    /// The dot in `holder`, nothing else.
    fn lamp(holder: Holder) -> Self {
        Self {
            holder,
            lamp: true,
            wall: None,
        }
    }

    /// The same page without the dot.
    fn without_lamp(self) -> Self {
        Self {
            lamp: false,
            ..self
        }
    }
}

/// The shape id of the wall behind the dot.
const WALL_SHAPE: u16 = 7;

/// `setup` seen from `distance` metres down +Z in `look` with `effects` onto `page`, at each of
/// `ticks`; `None` without a GPU adapter.
fn shoot_setup(
    setup: Setup,
    distance: f32,
    look: Look,
    effects: ModernEffects,
    page: Offscreen,
    ticks: &[f32],
) -> Option<Vec<RenderedPage>> {
    let actors = setup
        .wall
        .map(|(_, z)| ActorTransform {
            actor_id: 0,
            model_name: "WALL".to_string(),
            shape_id: WALL_SHAPE,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0, 0.0, z],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        })
        .into_iter()
        .collect();
    let film = film_with_sky([0.0, 0.0, distance], actors, PaletteControls::default().sky);
    let scene = match (setup.holder, setup.wall) {
        (Holder::Shape, None) => FilmScene::with_single_model(
            film,
            if setup.lamp {
                dot_shape()
            } else {
                SodModelIr::new("EMPTY")
            },
        ),
        (Holder::Shape, Some(_)) => unreachable!("a wall stands by a world lamp only"),
        (Holder::World, wall) => FilmScene::new(
            film,
            wall.map(|(index, _)| (WALL_SHAPE, facet(2.0, index, UNSHADED)))
                .into_iter()
                .collect(),
            Some(world_of(if setup.lamp {
                world_dot()
            } else {
                SodModelIr::new("EMPTY")
            })),
        ),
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

/// [`shoot_setup`] for the dot alone in `holder`.
fn shoot_in(
    holder: Holder,
    distance: f32,
    look: Look,
    effects: ModernEffects,
    page: Offscreen,
    ticks: &[f32],
) -> Option<Vec<RenderedPage>> {
    shoot_setup(Setup::lamp(holder), distance, look, effects, page, ticks)
}

/// [`shoot_setup`] in the modern look with no effects, at tick 0 on a 1280x960 page.
fn shoot_modern(setup: Setup, distance: f32) -> Option<RenderedPage> {
    let pages = shoot_setup(
        setup,
        distance,
        Look::Modern,
        PLAIN,
        Offscreen::new(1280, 960),
        &[0.0],
    )?;
    pages.into_iter().next()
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

/// The pixels the lamp's opaque core covers in the index plane, as (column, row).
pub(crate) fn footprint(page: &RenderedPage) -> Vec<(usize, usize)> {
    footprint_of(page, LAMP_INDEX)
}

/// [`footprint`] of a dot in palette `index`.
fn footprint_of(page: &RenderedPage, index: u8) -> Vec<(usize, usize)> {
    let width = page.width() as usize;
    page.layers()
        .iter()
        .zip(page.indices())
        .enumerate()
        .filter(|&(_, (&layer, &i))| layer != LAYER_NONE && i == index)
        .map(|(at, _)| (at % width, at / width))
        .collect()
}

/// The Rec. 709 luma of an 8-bit colour, `0..=1`.
fn luma([r, g, b]: [u8; 3]) -> f32 {
    (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / 255.0
}

/// The highest luma among the lamp's pixels.
pub(crate) fn core_luma(page: &RenderedPage) -> f32 {
    footprint(page)
        .into_iter()
        .map(|(x, y)| luma(pixel(page, x, y)))
        .fold(0.0, f32::max)
}

/// The colours of `page` at `pixels`.
fn colours(page: &RenderedPage, pixels: &[(usize, usize)]) -> Vec<[u8; 3]> {
    pixels.iter().map(|&(x, y)| pixel(page, x, y)).collect()
}

/// The centre of the lamp's core, as (column, row).
pub(crate) fn centre(page: &RenderedPage) -> (f32, f32) {
    let core = footprint(page);
    assert!(!core.is_empty(), "the lamp's core draws");
    let n = core.len() as f32;
    let (x, y) = core
        .iter()
        .fold((0.0, 0.0), |(x, y), &(c, r)| (x + c as f32, y + r as f32));
    (x / n + 0.5, y / n + 0.5)
}

/// The pixels where `lit` differs from `unlit`, as (column, row).
pub(crate) fn changed(lit: &RenderedPage, unlit: &RenderedPage) -> Vec<(usize, usize)> {
    let width = lit.width() as usize;
    (0..lit.rgba().len() / 4)
        .map(|at| (at % width, at / width))
        .filter(|&(x, y)| pixel(lit, x, y) != pixel(unlit, x, y))
        .collect()
}

/// The page pixel holding the non-negative page coordinate `at`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "page coordinates are small and non-negative"
)]
fn page_pixel(at: f32) -> usize {
    at as usize
}

/// The pixels whose centres lie within `radius` page pixels of `centre`, as (column, row).
fn within(centre: (f32, f32), radius: f32) -> Vec<(usize, usize)> {
    let reach = page_pixel(radius.ceil()) + 1;
    let (cx, cy) = (page_pixel(centre.0), page_pixel(centre.1));
    (cx.saturating_sub(reach)..=cx + reach)
        .flat_map(|x| (cy.saturating_sub(reach)..=cy + reach).map(move |y| (x, y)))
        .filter(|&(x, y)| {
            let (dx, dy) = (x as f32 + 0.5 - centre.0, y as f32 + 0.5 - centre.1);
            dx * dx + dy * dy <= radius * radius
        })
        .collect()
}

/// The lamp's radius in page pixels on a 1280x960 page at `distance` metres: `LAMP_RADIUS` (1.5)
/// Mode 13h columns of 4 page pixels within 50 m, falling as one over the distance to
/// `LAMP_RADIUS_FAR` (0.75) from 100 m (`lamp_radius` in `mode13h.wgsl`).
pub(crate) fn page_radius(distance: f32) -> f32 {
    4.0 * (1.5 * 50.0 / distance).clamp(0.75, 1.5)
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
            for (distance, counts) in [(40.0, 90..=130), (400.0, 20..=36)] {
                let lamp = Setup::lamp(holder);
                let (Some(lit), Some(unlit)) = (
                    shoot_modern(lamp, distance),
                    shoot_modern(lamp.without_lamp(), distance),
                ) else {
                    return;
                };
                // 1.5 Mode 13h columns of radius near, 0.75 far: discs 12 and 6 page pixels
                // across, the core and the glow round it together.
                let lit_pixels = changed(&lit, &unlit);
                let n = lit_pixels.len();
                assert!(
                    counts.contains(&n),
                    "the lamp in the {holder:?} at {distance} m lights {n} pixels"
                );
                // No bigger than the disc: nothing past its rim and one page pixel changes.
                let disc = within(centre(&lit), page_radius(distance) + 1.0);
                let outside: Vec<_> = lit_pixels.iter().filter(|p| !disc.contains(p)).collect();
                assert!(
                    outside.is_empty(),
                    "the lamp in the {holder:?} at {distance} m lights {outside:?} past its rim"
                );
                // No brighter than its centre.
                let core = core_luma(&lit);
                for &(x, y) in &lit_pixels {
                    let l = luma(pixel(&lit, x, y));
                    assert!(
                        l <= core + 1.0 / 255.0,
                        "the lamp in the {holder:?} at {distance} m has luma {l} at ({x}, {y}) \
                         over its centre's {core}"
                    );
                }
            }
        }
    });
}

/// The palette index under 224 whose colour has the least luma.
fn darkest_index() -> u8 {
    let palette = PaletteControls::default().film_palette();
    (0..224u8)
        .zip(palette)
        .min_by_key(|&(_, (r, g, b))| {
            2126 * u32::from(r) + 7152 * u32::from(g) + 722 * u32::from(b)
        })
        .map(|(i, _)| i)
        .expect("a palette entry")
}

/// The world lamp 40 m away with a dark wall `z` metres toward the eye from it, with and without
/// the lamp.
fn lamp_by_wall(z: f32) -> Option<(RenderedPage, RenderedPage)> {
    let lamp = Setup {
        wall: Some((darkest_index(), z)),
        ..Setup::lamp(Holder::World)
    };
    Some((
        shoot_modern(lamp, 40.0)?,
        shoot_modern(lamp.without_lamp(), 40.0)?,
    ))
}

/// The pixels of a lamp `distance` metres away centred on `centre` lying between its core, with
/// a page pixel to spare, and its rim, less half a page pixel.
pub(crate) fn glow_ring(centre: (f32, f32), distance: f32) -> Vec<(usize, usize)> {
    let r = page_radius(distance);
    let core = within(centre, 0.35 * r + 1.0);
    within(centre, r - 0.5)
        .into_iter()
        .filter(|p| !core.contains(p))
        .collect()
}

#[test]
fn a_modern_lamps_glow_fades_from_its_core_into_what_lies_behind() {
    common::gpu_test(|| {
        let Some((lit, unlit)) = lamp_by_wall(-5.0) else {
            return;
        };
        let (cx, cy) = centre(&lit);
        let core = core_luma(&lit);
        // Out to the right at 0.6 of the radius, past the core's 0.35.
        let at = (page_pixel(cx + 0.6 * page_radius(40.0)), page_pixel(cy));
        let (glow, behind) = (
            luma(pixel(&lit, at.0, at.1)),
            luma(pixel(&unlit, at.0, at.1)),
        );
        assert!(
            behind < glow && glow < core,
            "the glow's luma {glow} at {at:?} lies between the wall's {behind} and the core's \
             {core}"
        );
    });
}

#[test]
fn a_modern_lamp_in_a_decal_takes_no_glow() {
    common::gpu_test(|| {
        // A decal's depth draw leaves a lamp out, so the glow pass finds no core at its centre.
        let mut ir = dot_shape();
        for node in &mut ir.nodes {
            if let NodeKind::Mesh { is_decal, .. } = &mut node.kind {
                *is_decal = true;
            }
        }
        let film = film_with_sky([0.0, 0.0, 40.0], Vec::new(), PaletteControls::default().sky);
        let lit = FilmScene::with_single_model(film.clone(), ir);
        let unlit = FilmScene::with_single_model(film, SodModelIr::new("EMPTY"));
        let shoot = |scene: &FilmScene| {
            let mut test = common::gpu_or_skip_offscreen(
                scene,
                Offscreen::new(1280, 960),
                RenderOptions {
                    look: Look::Modern,
                    effects: PLAIN,
                    ..RenderOptions::default()
                },
            )?;
            Some(test.draw(&scene.frame(0.0)))
        };
        let (Some(lit), Some(unlit)) = (shoot(&lit), shoot(&unlit)) else {
            return;
        };
        let core = centre(&lit);
        for (x, y) in glow_ring(core, 40.0) {
            assert_eq!(
                pixel(&lit, x, y),
                pixel(&unlit, x, y),
                "a glow at ({x}, {y})"
            );
        }
    });
}

#[test]
fn a_modern_lamps_glow_shows_what_draws_behind_it_later() {
    common::gpu_test(|| {
        // The wall draws after the world's lamp; a glow that wrote depth would hide it, so the
        // ring round the core would show the sky, not the wall, as dark rings round LOCATION's
        // bridge lamps once showed the clear colour over the ocean. Nor is the ring ever darker,
        // in any channel, than the wall without the lamp.
        let (Some((over_wall, wall_only)), Some(over_sky)) = (
            lamp_by_wall(-5.0),
            shoot_modern(Setup::lamp(Holder::World), 40.0),
        ) else {
            return;
        };
        for (x, y) in glow_ring(centre(&over_wall), 40.0) {
            let (wall, sky) = (pixel(&over_wall, x, y), pixel(&over_sky, x, y));
            assert_ne!(
                wall, sky,
                "at ({x}, {y}) the glow shows the same over the wall as over the sky"
            );
            let bare = pixel(&wall_only, x, y);
            assert!(
                wall.iter().zip(bare).all(|(&lit, unlit)| lit >= unlit),
                "at ({x}, {y}) the glow {wall:?} is darker than the bare wall {bare:?}"
            );
        }
    });
}

#[test]
fn a_modern_lamp_hidden_by_something_just_in_front_leaves_no_ring() {
    common::gpu_test(|| {
        // 2 m in front of a lamp 40 m away: nearer than the glow stands (`LAMP_GLOW_REACH`, 4 m
        // here), so only the hidden centre keeps the glow off the wall.
        let Some((lit, unlit)) = lamp_by_wall(2.0) else {
            return;
        };
        let lit_pixels = changed(&lit, &unlit);
        assert!(
            lit_pixels.is_empty(),
            "the hidden lamp changes {lit_pixels:?}"
        );
    });
}

#[test]
fn a_world_lamps_glow_matches_a_shape_lamps() {
    common::gpu_test(|| {
        let (Some(shape), Some(world)) = (
            shoot_modern(Setup::lamp(Holder::Shape), 40.0),
            shoot_modern(Setup::lamp(Holder::World), 40.0),
        ) else {
            return;
        };
        for (x, y) in within(centre(&shape), page_radius(40.0) + 1.0) {
            let (s, w) = (pixel(&shape, x, y), pixel(&world, x, y));
            assert!(
                s.iter().zip(w).all(|(&a, b)| a.abs_diff(b) <= 1),
                "at ({x}, {y}) the shape's lamp shows {s:?} and the world's {w:?}"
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

/// Past 100 m a lamp's solid centre is smaller than a pixel of a small page, and the glow draws
/// only round a drawn centre: the lamp keeps the pixel its centre lies in wherever it falls
/// (#3776).
#[test]
fn a_far_modern_lamp_on_a_small_page_never_vanishes() {
    common::gpu_test(|| {
        const DISTANCE: f32 = 500.0;
        let film = film_with_sky(
            [0.0, 0.0, DISTANCE],
            Vec::new(),
            PaletteControls::default().sky,
        );
        // Page pixels per metre at the dot, so it can be moved by quarters of a pixel.
        let probe = FilmScene::with_single_model(film.clone(), SodModelIr::new("NONE"));
        let mut controller = stunt_render::CameraController::default();
        controller.set_authored_transform(probe.frame(0.0).view);
        let view_proj = controller.world_view_proj();
        let ndc_y = |p: glam::Vec3| {
            let clip = view_proj * p.extend(1.0);
            clip.y / clip.w
        };
        let per_metre = (ndc_y(glam::Vec3::Y) - ndc_y(glam::Vec3::ZERO)).abs() * 100.0;
        for quarter_x in 0..4u8 {
            for quarter_y in 0..4u8 {
                let mut ir = dot_shape();
                for vertex in &mut ir.vertices {
                    vertex.position[0] += f32::from(quarter_x) / 4.0 / per_metre;
                    vertex.position[1] += f32::from(quarter_y) / 4.0 / per_metre;
                }
                let scene = FilmScene::with_single_model(film.clone(), ir);
                let Some(mut test) = common::gpu_or_skip_offscreen(
                    &scene,
                    Offscreen::new(320, 200),
                    RenderOptions {
                        look: Look::Modern,
                        effects: PLAIN,
                        ..RenderOptions::default()
                    },
                ) else {
                    return;
                };
                let page = test.draw(&scene.frame(0.0));
                assert!(
                    !footprint(&page).is_empty(),
                    "the lamp vanishes {quarter_x}/4 across and {quarter_y}/4 up a pixel"
                );
            }
        }
    });
}

/// A black dot is paint, an eye's pupil, not a light: its centre takes no white core (#3776).
#[test]
fn a_black_modern_dot_stays_black() {
    common::gpu_test(|| {
        let index = darkest_index();
        let film = film_with_sky([0.0, 0.0, 40.0], Vec::new(), PaletteControls::default().sky);
        let scene = FilmScene::with_single_model(film, dot_shape_in(index));
        let Some(mut test) = common::gpu_or_skip_offscreen(
            &scene,
            Offscreen::new(1280, 960),
            RenderOptions {
                look: Look::Modern,
                effects: PLAIN,
                ..RenderOptions::default()
            },
        ) else {
            return;
        };
        let page = test.draw(&scene.frame(0.0));
        let core = footprint_of(&page, index);
        assert!(!core.is_empty(), "the dot draws");
        for (x, y) in core {
            let l = luma(pixel(&page, x, y));
            assert!(l < 0.05, "the black dot has luma {l} at ({x}, {y})");
        }
    });
}
