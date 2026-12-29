//! Pins the modern look's particle explosions (`particles/mod.rs`, `vs_modern_particle` in
//! `mode13h.wgsl`): a nearer wall hides the fire, a wall beside it keeps it on the far side, no
//! particle sinks under the ground, the fire lights a wall with no cel drawn, a nearer sprite
//! draws over it, `Explosions::Cels` and Mode 13h are untouched, a tick draws the same twice, a
//! film's fades reach the fire in the island's palette, the spark blends stand out over
//! bright ground, and sparks under sprites are covered by one.
//!
//! Each scene has one explosion: an actor whose shape draws a selector-`0x16` sprite of two
//! frames, its animate word at half way (age 0.5), and no cel images, so only particles draw it.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common;
use crate::draw_order::{film_in_palette, film_with_sky};
use crate::modern::{FACET_INDEX, UNSHADED, facet, pixel};
use crate::modern_sprite::{block, orange};

use stunt_core::contracts::{
    ActorTransform, PaletteControls, ShapeSprite, SodModelIr, VisibilityCondition,
};
use stunt_core::island_palette::IslandPalette;
use stunt_core::scene::{BlastSolid, FilmScene};
use stunt_core::sprite::SpriteImage;
use stunt_render::{
    CameraController, Explosions, Look, ModernEffects, Offscreen, RenderOptions, RenderedPage,
    SparkBlend, Sparks,
};

/// The explosion's shape id, a wall's and a sprite's.
const BLAST: u16 = 0x0107;
const WALL: u16 = 11;
const SPRITE: u16 = 12;

/// The explosion's side in metres: its fire spreads about 3 m from the anchor.
const SIZE: f32 = 8.0;

/// Half the animate word's range: an age of 0.5.
const HALF: u16 = 0x8000;

/// The page's size.
const WIDTH: u32 = 320;
const HEIGHT: u32 = 240;

fn actor(actor_id: u32, shape_id: u16, position_meters: [f32; 3], word: u16) -> ActorTransform {
    ActorTransform {
        actor_id,
        model_name: String::new(),
        shape_id,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters,
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: vec![(0, word)],
    }
}

/// A shape drawing only a sprite `size` metres across of bank selector `selector` and `frames`.
fn sprite_shape(size: f32, selector: u16, frames: Vec<u16>) -> SodModelIr {
    let mut shape = SodModelIr::new("SPRITE");
    shape.sprites.push(ShapeSprite {
        anchor: [0.0; 3],
        size,
        selector,
        frames,
        visibility: VisibilityCondition::Always,
    });
    shape
}

/// A scene seen from `eye` towards `target` with an explosion at `at` (none when `None`) and
/// `others` (shape id, shape, position), the explosions found ([`FilmScene::with_blasts`]).
fn scene_looking_at(
    eye: [f32; 3],
    target: [f32; 3],
    at: Option<[f32; 3]>,
    others: Vec<(u16, SodModelIr, [f32; 3])>,
    images: HashMap<u16, SpriteImage>,
) -> FilmScene {
    scene_aged(eye, target, at.map(|at| (at, HALF)), others, images)
}

/// [`scene_looking_at`] with the explosion at `(anchor, animate word)`.
fn scene_aged(
    eye: [f32; 3],
    target: [f32; 3],
    at: Option<([f32; 3], u16)>,
    others: Vec<(u16, SodModelIr, [f32; 3])>,
    images: HashMap<u16, SpriteImage>,
) -> FilmScene {
    scene_in(PaletteControls::default(), eye, target, at, others, images)
}

/// [`scene_aged`] with the film's palette variables at `palette`.
fn scene_in(
    palette: PaletteControls,
    eye: [f32; 3],
    target: [f32; 3],
    at: Option<([f32; 3], u16)>,
    others: Vec<(u16, SodModelIr, [f32; 3])>,
    images: HashMap<u16, SpriteImage>,
) -> FilmScene {
    let mut actors = Vec::new();
    let mut shapes = HashMap::new();
    if let Some((at, word)) = at {
        actors.push(actor(0, BLAST, at, word));
        shapes.insert(BLAST, sprite_shape(SIZE, 0x16, vec![0x1F10, 0x1F11]));
    }
    for (id, (shape_id, ir, position)) in (1..).zip(others) {
        actors.push(actor(id, shape_id, position, 0));
        shapes.insert(shape_id, ir);
    }
    let film = film_in_palette(eye, target, actors, palette);
    FilmScene::new(film, shapes, None)
        .with_images(images)
        .with_blasts()
}

/// [`scene_looking_at`] the origin.
fn scene(
    eye: [f32; 3],
    at: Option<[f32; 3]>,
    others: Vec<(u16, SodModelIr, [f32; 3])>,
    images: HashMap<u16, SpriteImage>,
) -> FilmScene {
    scene_looking_at(eye, [0.0; 3], at, others, images)
}

/// `scene`'s tick 0 in `look` with `explosions`, every other effect off; `None` without a GPU.
fn shoot(scene: &FilmScene, look: Look, explosions: Explosions) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::new(WIDTH, HEIGHT),
        RenderOptions {
            look,
            effects: ModernEffects {
                explosions,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The pixels (column, row) whose colour differs between `a` and `b`.
fn differing(a: &RenderedPage, b: &RenderedPage) -> Vec<(usize, usize)> {
    let (w, h) = (a.width() as usize, a.height() as usize);
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| pixel(a, x, y) != pixel(b, x, y))
        .collect()
}

/// The pixels whose layer in `page` is `layer`.
fn layer_pixels(page: &RenderedPage, layer: u32) -> Vec<(usize, usize)> {
    let w = page.width() as usize;
    (page.layers().iter().enumerate())
        .filter(|&(_, &l)| l == layer)
        .map(|(i, _)| (i % w, i / w))
        .collect()
}

/// The layer id of actor `index` (`LAYER_FIRST_ACTOR` plus its index among the actor draws).
fn actor_layer(index: u32) -> u32 {
    stunt_render::LAYER_FIRST_ACTOR + index
}

#[test]
fn the_fire_draws_and_its_cels_do_not() {
    common::gpu_test(|| {
        let scene = scene([0.0, 2.0, 30.0], Some([0.0; 3]), Vec::new(), HashMap::new());
        let Some(cels) = shoot(&scene, Look::Modern, Explosions::Cels) else {
            return;
        };
        for mode in [
            Explosions::TexturedFacets,
            Explosions::Spheres,
            Explosions::Faceted,
        ] {
            let fire = shoot(&scene, Look::Modern, mode).unwrap();
            assert!(
                differing(&cels, &fire).len() > 500,
                "{mode:?}: the fire covers some hundreds of pixels"
            );
            assert!(!layer_pixels(&fire, actor_layer(0)).is_empty(), "{mode:?}");
        }
    });
}

#[test]
fn a_nearer_wall_hides_the_fire() {
    common::gpu_test(|| {
        // The wall 10 m nearer than the explosion, covering the page's left half.
        let wall = (WALL, facet(6.0, FACET_INDEX, UNSHADED), [-6.0, 0.0, 10.0]);
        let with = scene([0.0, 0.0, 30.0], Some([0.0; 3]), vec![wall], HashMap::new());
        let Some(cels) = shoot(&with, Look::Modern, Explosions::Cels) else {
            return;
        };
        let fire = shoot(&with, Look::Modern, Explosions::TexturedFacets).unwrap();
        let covered = layer_pixels(&cels, actor_layer(1));
        assert!(covered.len() > 1000, "the wall covers {}", covered.len());
        for &(x, y) in &covered {
            assert_eq!(pixel(&cels, x, y), pixel(&fire, x, y), "({x}, {y})");
        }
        // The fire still shows right of the wall.
        assert!(
            differing(&cels, &fire)
                .iter()
                .any(|&(x, _)| x > WIDTH as usize / 2)
        );
    });
}

#[test]
fn the_fire_steps_behind_a_front_actor_under_the_film_s_camera_only() {
    common::gpu_test(|| {
        // A small square among the spheres, nearer the film's eye than the anchor.
        let front = || (WALL, facet(1.0, FACET_INDEX, UNSHADED), [0.0, 1.0, 0.5]);
        let from = |z| {
            let eye = [0.0, 2.0, z];
            scene(eye, Some([0.0; 3]), vec![front()], HashMap::new())
        };
        let film = from(30.0);
        let Some(mut test) = common::gpu_or_skip_offscreen(
            &film,
            Offscreen::new(WIDTH, HEIGHT),
            RenderOptions {
                look: Look::Modern,
                effects: ModernEffects {
                    explosions: Explosions::Spheres,
                    ..ModernEffects::default()
                },
                ..RenderOptions::default()
            },
        ) else {
            return;
        };
        // A synthetic film has no paint order, so the square's box is put in by hand.
        let without = film.frame(0.0);
        let mut frame = film.frame(0.0);
        frame.blasts[0].front = vec![BlastSolid::transformed(
            [-1.0, -1.0, 0.0],
            [1.0, 1.0, 0.0],
            &frame.actors[1].world_matrix,
        )];
        let seen = differing(&test.draw(&frame), &test.draw(&without));
        assert!(!seen.is_empty(), "the square shows through the fire");
        // The same film from the far side, where the square stands behind the fire.
        let mut detached = CameraController::default();
        detached.set_authored_transform(from(-30.0).frame(0.0).view);
        let behind = differing(
            &test.draw_with(&frame, Some(&detached)),
            &test.draw_with(&without, Some(&detached)),
        );
        assert!(behind.is_empty(), "{} pixels moved", behind.len());
    });
}

#[test]
fn a_wall_beside_the_explosion_keeps_the_fire_behind_it() {
    common::gpu_test(|| {
        // A wall 2.5 m in front of the anchor, inside the fire's 3 m spread: unchecked, spheres
        // would burst through it toward the eye. It is 2.5 m off, outside the 2 m an object at rest
        // under the explosion is engulfed within.
        let wall = (WALL, facet(8.0, FACET_INDEX, UNSHADED), [0.0, 0.0, 2.5]);
        let with = scene([0.0, 0.0, 20.0], Some([0.0; 3]), vec![wall], HashMap::new());
        let Some(cels) = shoot(&with, Look::Modern, Explosions::Cels) else {
            return;
        };
        for mode in [
            Explosions::TexturedFacets,
            Explosions::Spheres,
            Explosions::Faceted,
        ] {
            let fire = shoot(&with, Look::Modern, mode).unwrap();
            // The wall fills the page: nothing of the fire may show in front of it.
            assert!(
                layer_pixels(&fire, actor_layer(0)).is_empty(),
                "{mode:?}: a sphere pokes through the wall"
            );
            for (x, y) in layer_pixels(&cels, actor_layer(1)) {
                assert_eq!(
                    pixel(&cels, x, y),
                    pixel(&fire, x, y),
                    "{mode:?} ({x}, {y})"
                );
            }
        }
    });
}

#[test]
fn nothing_of_the_explosion_sinks_under_the_ground() {
    common::gpu_test(|| {
        // A level eye on the ground plane `y = 0`, the explosion on it: the horizon is the page's
        // middle row, and no sphere or spark may draw below it.
        let with = scene([0.0, 0.0, 30.0], Some([0.0; 3]), Vec::new(), HashMap::new());
        let Some(cels) = shoot(&with, Look::Modern, Explosions::Cels) else {
            return;
        };
        let fire = shoot(&with, Look::Modern, Explosions::TexturedFacets).unwrap();
        let changed = differing(&cels, &fire);
        assert!(!changed.is_empty());
        let middle = HEIGHT as usize / 2;
        let below: Vec<_> = changed.iter().filter(|&&(_, y)| y > middle + 1).collect();
        assert!(
            below.is_empty(),
            "{} pixels below the horizon: {below:?}",
            below.len()
        );
    });
}

#[test]
fn the_fire_lights_a_wall_with_no_cel_drawn() {
    common::gpu_test(|| {
        // The explosion 6 m behind the eye, out of view; the wall at the origin faces both.
        let wall = (WALL, facet(3.0, FACET_INDEX, UNSHADED), [0.0; 3]);
        let with = scene(
            [0.0, 0.0, 8.0],
            Some([0.0, 0.0, 14.0]),
            vec![wall],
            HashMap::new(),
        );
        let Some(cels) = shoot(&with, Look::Modern, Explosions::Cels) else {
            return;
        };
        let fire = shoot(&with, Look::Modern, Explosions::TexturedFacets).unwrap();
        let centre = |page: &RenderedPage| {
            pixel(page, WIDTH as usize / 2, HEIGHT as usize / 2).map(i32::from)
        };
        let ([r0, g0, b0], [r1, g1, b1]) = (centre(&cels), centre(&fire));
        assert!(
            r1 + g1 + b1 > r0 + g0 + b0 + 15,
            "{:?} vs {:?}",
            centre(&cels),
            centre(&fire)
        );
        assert!(
            r1 - r0 > b1 - b0,
            "warmer: {:?} vs {:?}",
            centre(&cels),
            centre(&fire)
        );
    });
}

#[test]
fn a_nearer_sprite_draws_over_the_fire() {
    common::gpu_test(|| {
        // A 1.5 m film-clock sprite 6 m in front of the anchor, all orange.
        let image = block(orange());
        // Seen level at the fire's middle, 2.5 m up, through the sprite.
        let sprite = (
            SPRITE,
            sprite_shape(1.5, 0x10, vec![0x1F20]),
            [0.0, 2.5, 6.0],
        );
        let with = scene_looking_at(
            [0.0, 2.5, 30.0],
            [0.0, 2.5, 0.0],
            Some([0.0; 3]),
            vec![sprite],
            HashMap::from([(0x1F20, image)]),
        );
        let Some(cels) = shoot(&with, Look::Modern, Explosions::Cels) else {
            return;
        };
        let fire = shoot(&with, Look::Modern, Explosions::TexturedFacets).unwrap();
        // The sprite's middle, over the fire in one and the sky in the other, is the sprite's.
        let (x, y) = (WIDTH as usize / 2, HEIGHT as usize / 2);
        assert_eq!(cels.indices()[y * WIDTH as usize + x], orange());
        assert_eq!(pixel(&cels, x, y), pixel(&fire, x, y));
        // The fire shows round it.
        assert!(differing(&cels, &fire).len() > 500);
    });
}

#[test]
fn cels_and_mode_13h_are_untouched_by_the_explosions() {
    common::gpu_test(|| {
        let without = FilmScene::new(
            film_with_sky(
                [0.0, 2.0, 30.0],
                vec![actor(0, BLAST, [0.0; 3], HALF)],
                PaletteControls::default().sky,
            ),
            HashMap::from([(BLAST, sprite_shape(SIZE, 0x16, vec![0x1F10, 0x1F11]))]),
            None,
        );
        let with = without.clone().with_blasts();
        assert!(without.frame(0.0).blasts.is_empty());
        assert_eq!(with.frame(0.0).blasts.len(), 1);
        let Some(plain) = shoot(&without, Look::Modern, Explosions::Cels) else {
            return;
        };
        let cels = shoot(&with, Look::Modern, Explosions::Cels).unwrap();
        assert_eq!(plain.rgba(), cels.rgba());
        let before = shoot(&without, Look::Mode13h, Explosions::Cels).unwrap();
        let after = shoot(&with, Look::Mode13h, Explosions::TexturedFacets).unwrap();
        assert_eq!(before.rgba(), after.rgba());
        assert_eq!(before.indices(), after.indices());
        assert_eq!(before.layers(), after.layers());
        assert_eq!(before.shapes(), after.shapes());
    });
}

#[test]
fn a_tick_draws_the_same_twice() {
    common::gpu_test(|| {
        let wall = (WALL, facet(6.0, FACET_INDEX, UNSHADED), [-6.0, 0.0, -4.0]);
        let with = scene([0.0, 2.0, 30.0], Some([0.0; 3]), vec![wall], HashMap::new());
        let Some(first) = shoot(&with, Look::Modern, Explosions::TexturedFacets) else {
            return;
        };
        let second = shoot(&with, Look::Modern, Explosions::TexturedFacets).unwrap();
        assert_eq!(first.rgba(), second.rgba());
    });
}

/// The fire's pixels of an explosion of animate word `word` in the open-model island's palette,
/// with the film's palette variables at `palette`; `None` without a GPU.
fn island_fire(palette: PaletteControls, word: u16) -> Option<Vec<[u8; 3]>> {
    let island = IslandPalette::new(&[(81, 85, 102)]).expect("one anchor");
    let scene = scene_in(
        palette,
        [0.0, 2.0, 30.0],
        [0.0; 3],
        Some(([0.0; 3], word)),
        Vec::new(),
        HashMap::new(),
    )
    .with_island_palette(island);
    let page = shoot(&scene, Look::Modern, Explosions::TexturedFacets)?;
    let pixels: Vec<_> = (layer_pixels(&page, actor_layer(0)).into_iter())
        .map(|(x, y)| pixel(&page, x, y))
        .collect();
    assert!(pixels.len() > 500, "the fire covers {}", pixels.len());
    Some(pixels)
}

/// The mean of `pixels`' three channels.
fn mean_level(pixels: &[[u8; 3]]) -> f64 {
    let sum: u32 = pixels.iter().flatten().map(|&c| u32::from(c)).sum();
    f64::from(sum) / (3 * pixels.len()) as f64
}

/// An animate word before any smoke is born: an age of 0.1875, the sparks still flying.
const BURNING: u16 = 0x3000;

#[test]
fn a_night_fade_alone_leaves_the_fire_as_by_day() {
    common::gpu_test(|| {
        let Some(day) = island_fire(PaletteControls::default(), BURNING) else {
            return;
        };
        let night = PaletteControls {
            sky: 0x6000,
            ..PaletteControls::default()
        };
        let night = island_fire(night, BURNING).unwrap();
        let (day, night) = (mean_level(&day), mean_level(&night));
        assert!((night - day).abs() < day / 20.0, "night {night}, day {day}");
    });
}

#[test]
fn a_half_bright_film_halves_the_fire() {
    common::gpu_test(|| {
        let Some(day) = island_fire(PaletteControls::default(), BURNING) else {
            return;
        };
        let half = PaletteControls {
            brightness: 0x4000,
            ..PaletteControls::default()
        };
        let half = island_fire(half, BURNING).unwrap();
        let (day, half) = (mean_level(&day), mean_level(&half));
        assert!(
            (half - day / 2.0).abs() < day / 10.0,
            "half {half}, day {day}"
        );
    });
}

#[test]
fn a_film_with_no_saturation_gives_grey_fire_sparks_and_light() {
    common::gpu_test(|| {
        let grey = PaletteControls {
            saturation: 0,
            ..PaletteControls::default()
        };
        let wall = (WALL, facet(6.0, FACET_INDEX, UNSHADED), [-6.0, 0.0, -4.0]);
        let scene = scene_in(
            grey,
            [0.0, 2.0, 30.0],
            [0.0; 3],
            Some(([0.0; 3], SPARKING)),
            vec![wall],
            HashMap::new(),
        );
        for blend in [SparkBlend::Hot, SparkBlend::Added, SparkBlend::Over] {
            let sparks = Sparks {
                blend,
                ..Sparks::DEFAULT
            };
            let Some(page) = shoot_sparks(&scene, sparks) else {
                return;
            };
            let spread = (0..HEIGHT as usize)
                .flat_map(|y| (0..WIDTH as usize).map(move |x| (x, y)))
                .map(|(x, y)| pixel(&page, x, y))
                .map(|c| c.iter().max().unwrap() - c.iter().min().unwrap())
                .max()
                .unwrap();
            assert!(spread <= 1, "{blend:?}: channels {spread} apart");
        }
    });
}

#[test]
fn a_faded_out_film_leaves_a_late_explosion_s_soot_black() {
    common::gpu_test(|| {
        let black = PaletteControls {
            brightness: 0,
            ..PaletteControls::default()
        };
        // An age of 0.9: the fire has turned to soot.
        let Some(soot) = island_fire(black, 0xE666) else {
            return;
        };
        let level = mean_level(&soot);
        assert!(level < 1.0, "mean level {level}");
    });
}

/// `scene`'s tick 0 in the modern look with textured-facet explosions and `sparks`.
fn shoot_sparks(scene: &FilmScene, sparks: Sparks) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::new(WIDTH, HEIGHT),
        RenderOptions {
            look: Look::Modern,
            effects: ModernEffects {
                explosions: Explosions::TexturedFacets,
                sparks,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// An animate word at which the sparks have flown past the fire: an age of 0.375.
const SPARKING: u16 = 0x6000;

/// The day palette's index below the sky bands (224 on) nearest a bright sand, (224, 196, 128).
fn sand_index() -> u8 {
    let day = PaletteControls::default().film_palette();
    (1..224u8)
        .min_by_key(|&i| {
            let (r, g, b) = day[usize::from(i)];
            let d = |c: u8, to: i32| (i32::from(c) - to).pow(2);
            d(r, 224) + d(g, 196) + d(b, 128)
        })
        .expect("indices to pick from")
}

/// The RGB distance from `a` to `b`.
fn distance(a: [u8; 3], b: [u8; 3]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(&p, q)| (f32::from(p) - f32::from(q)).powi(2))
        .sum::<f32>()
        .sqrt()
}

/// The RGB distance from `cels` to `fire`, summed over the pixels the fire spheres leave
/// uncovered: how much the sparks stand out against what is behind them.
fn sparks_standing_out(cels: &RenderedPage, fire: &RenderedPage) -> f32 {
    let w = WIDTH as usize;
    (0..HEIGHT as usize)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| fire.layers()[y * w + x] != actor_layer(0))
        .map(|(x, y)| distance(pixel(fire, x, y), pixel(cels, x, y)))
        .sum()
}

/// The bloom mask lives in the scene's alpha; the page keeps none of it.
#[test]
fn every_page_pixel_is_opaque_under_sparks() {
    common::gpu_test(|| {
        let scene = scene_aged(
            [0.0, 4.0, 30.0],
            [0.0; 3],
            Some(([0.0; 3], SPARKING)),
            Vec::new(),
            HashMap::new(),
        );
        for sparks in [
            SparkBlend::Added,
            SparkBlend::Over,
            SparkBlend::Halo,
            SparkBlend::Hot,
        ] {
            for bloom in [false, true] {
                let Some(mut test) = common::gpu_or_skip_offscreen(
                    &scene,
                    Offscreen::new(WIDTH, HEIGHT),
                    RenderOptions {
                        look: Look::Modern,
                        effects: ModernEffects {
                            explosions: Explosions::TexturedFacets,
                            sparks: Sparks {
                                blend: sparks,
                                ..Sparks::ADDED
                            },
                            bloom,
                            ..ModernEffects::default()
                        },
                        ..RenderOptions::default()
                    },
                ) else {
                    return;
                };
                let page = test.draw(&scene.frame(0.0));
                assert!(
                    page.rgba().chunks_exact(4).all(|p| p[3] == 255),
                    "{sparks:?} with bloom {bloom}: a see-through pixel"
                );
            }
        }
    });
}

#[test]
fn the_spark_blends_stand_out_over_bright_ground() {
    common::gpu_test(|| {
        // An explosion in front of a bright unshaded wall filling the view, past the
        // fire's light (4 sides).
        let wall = (WALL, facet(80.0, sand_index(), UNSHADED), [0.0, 0.0, -40.0]);
        let scene = scene_aged(
            [0.0, 2.0, 12.0],
            [0.0, 2.0, 0.0],
            Some(([0.0; 3], SPARKING)),
            vec![wall],
            HashMap::new(),
        );
        let Some(cels) = shoot(&scene, Look::Modern, Explosions::Cels) else {
            return;
        };
        let standing = |blend| {
            let sparks = Sparks {
                blend,
                under_sprites: false,
                ..Sparks::ADDED
            };
            sparks_standing_out(&cels, &shoot_sparks(&scene, sparks).unwrap())
        };
        let added = standing(SparkBlend::Added);
        assert!(added > 0.0, "the sparks show past the fire");
        // The halo and the hot spark stand out more than the added one. The over spark, a deep
        // orange round a white core, stands out less here (0.71 of added on lavapipe), its
        // streaks a pixel or two wide, so its floor is half.
        for (blend, floor) in [
            (SparkBlend::Over, 0.5),
            (SparkBlend::Halo, 1.0),
            (SparkBlend::Hot, 1.0),
        ] {
            let n = standing(blend);
            assert!(
                n > floor * added,
                "{blend:?}: {n} stands out, added {added}"
            );
        }
        // The default, hot and wider, stands out more than the hot spark at the base width.
        let base_hot = standing(SparkBlend::Hot);
        let default = sparks_standing_out(&cels, &shoot_sparks(&scene, Sparks::default()).unwrap());
        assert!(
            default > base_hot,
            "default {default}, hot at base width {base_hot}"
        );
    });
}

#[test]
fn under_sprites_a_nearer_sprite_covers_the_sparks() {
    common::gpu_test(|| {
        // A 6 m all-orange sprite 6 m in front of the explosion, over its middle.
        let sprite = (
            SPRITE,
            sprite_shape(6.0, 0x10, vec![0x1F20]),
            [0.0, 2.0, 6.0],
        );
        let scene = scene_aged(
            [0.0, 2.0, 14.0],
            [0.0, 2.0, 0.0],
            Some(([0.0; 3], SPARKING)),
            vec![sprite],
            HashMap::from([(0x1F20, block(orange()))]),
        );
        let Some(cels) = shoot(&scene, Look::Modern, Explosions::Cels) else {
            return;
        };
        let w = WIDTH as usize;
        // Exclude the sprite's feathered fringe (`SPRITE_FEATHER`), which blends over what lies
        // behind it while the plane still writes `orange()`.
        let interior = pixel(&cels, WIDTH as usize / 2, HEIGHT as usize / 2);
        let covered: Vec<_> = (0..HEIGHT as usize)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                cels.indices()[y * w + x] == orange() && pixel(&cels, x, y) == interior
            })
            .collect();
        assert!(covered.len() > 500, "the sprite covers the middle");
        // The sprite's pixels that the sparks' blend changes: none where no spark shows.
        let shown = |under_sprites| {
            let page = |blend| {
                let sparks = Sparks {
                    blend,
                    under_sprites,
                    ..Sparks::ADDED
                };
                shoot_sparks(&scene, sparks).unwrap()
            };
            let (added, halo) = (page(SparkBlend::Added), page(SparkBlend::Halo));
            (covered.iter())
                .filter(|&&(x, y)| pixel(&added, x, y) != pixel(&halo, x, y))
                .count()
        };
        assert!(
            shown(false) > 0,
            "drawn last, a spark shows over the sprite"
        );
        assert_eq!(shown(true), 0, "drawn first, the sprite covers every spark");
    });
}
