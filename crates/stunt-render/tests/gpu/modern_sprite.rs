//! Pins the modern look's `OP_ANIMATE` sprites (#1697, `sprite_colour` in `mode13h.wgsl`): each
//! one textured quad laid over the scene, its art at a texel's centre in that texel's colour with
//! a little white on fire, its silhouette feathered, its art upscaled smoothly, no sun shadow on
//! it where a slab's shadow darkens a wall in its place, its white cores (not its orange) caught by the bloom, and the same every time.
//!
//! The texels are found from the index plane, which takes the nearest texel's index.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{push_mesh, vertex};
use crate::modern::pixel;
use crate::sprite::{sprite_scene_among, sprite_scene_of};

use stunt_core::contracts::{MODE_13H_PALETTE, SodModelIr};
use stunt_core::sod::ShadeLight;
use stunt_core::sprite::SpriteImage;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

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

/// The cel's columns: [`ORANGE_COLUMNS`] of fire, [`GREY_COLUMNS`] of smoke, then transparent ones.
const COLUMNS: u16 = 16;
const ROWS: u16 = 6;
const ORANGE_COLUMNS: usize = 5;
const GREY_COLUMNS: usize = 5;

/// The sprite's side in metres, seen from 8 m: each texel some tens of page pixels across.
const SIZE: f32 = 6.0;

/// The side of [`block`]'s sprite in metres, a sixth of the page high, so the bloom's halo
/// reaches past its feather.
const BLOCK_SIZE: f32 = 1.5;

/// The share of white an emissive texel takes (`SPRITE_WHITE` in `mode13h.wgsl`).
const SPRITE_WHITE: f32 = 0.12;

/// A palette colour, `0..=1`.
#[expect(
    clippy::indexing_slicing,
    reason = "a u8 indexes the 256-entry palette"
)]
fn rgb(index: u8) -> [f32; 3] {
    let (r, g, b) = MODE_13H_PALETTE[usize::from(index)];
    [r, g, b].map(|c| f32::from(c) / 255.0)
}

fn luma([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn chroma(c: [f32; 3]) -> f32 {
    c.iter().copied().fold(0.0, f32::max) - c.iter().copied().fold(1.0, f32::min)
}

/// The palette index, outside the sky's (224 to 239), that best fits `score`.
fn pick(score: impl Fn([f32; 3]) -> f32) -> u8 {
    (1..=223u8)
        .max_by(|&a, &b| score(rgb(a)).total_cmp(&score(rgb(b))))
        .expect("a palette entry")
}

/// A fire orange: strongly chromatic, luma well under the bloom's threshold.
pub(crate) fn orange() -> u8 {
    pick(|c| chroma(c) - 4.0 * (luma(c) - 0.6).abs() - f32::from(u8::from(c[0] < c[2])))
}

/// A smoke grey: no chroma, mid luma.
pub(crate) fn grey() -> u8 {
    pick(|c| -chroma(c) * 4.0 - (luma(c) - 0.5).abs())
}

/// The whitest entry.
fn white() -> u8 {
    pick(luma)
}

/// `smoothstep` as WGSL defines it.
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The colour the modern look gives a texel of `index` deep inside the art: its palette colour
/// with the white mix of `sprite_emissive`.
fn laid_over(index: u8) -> [f32; 3] {
    let c = rgb(index);
    let e = smoothstep(0.15, 0.45, chroma(c)).max(smoothstep(0.75, 0.90, luma(c)));
    c.map(|v| v + (1.0 - v) * SPRITE_WHITE * e)
}

/// The fixture cel: [`ORANGE_COLUMNS`] of [`orange`], [`GREY_COLUMNS`] of [`grey`], the rest 0.
fn fire_and_smoke() -> SpriteImage {
    let row: Vec<u8> = (0..usize::from(COLUMNS))
        .map(|x| match x {
            x if x < ORANGE_COLUMNS => orange(),
            x if x < ORANGE_COLUMNS + GREY_COLUMNS => grey(),
            _ => 0,
        })
        .collect();
    SpriteImage {
        width: COLUMNS,
        height: ROWS,
        pixels: row.repeat(usize::from(ROWS)),
    }
}

/// A 3 by 3 cel all of `index`.
pub(crate) fn block(index: u8) -> SpriteImage {
    SpriteImage {
        width: 3,
        height: 3,
        pixels: vec![index; 9],
    }
}

/// The scene with `image` (or with no sprite) at the origin in `look` with `effects`, on a
/// 1280x960 page; `None` without a GPU adapter.
fn shoot(image: Option<SpriteImage>, look: Look, effects: ModernEffects) -> Option<RenderedPage> {
    shoot_sized(image, SIZE, look, effects)
}

/// [`shoot`] with the sprite `size` metres across.
fn shoot_sized(
    image: Option<SpriteImage>,
    size: f32,
    look: Look,
    effects: ModernEffects,
) -> Option<RenderedPage> {
    let scene = sprite_scene_of([0.0, 0.0, 0.0], size, image);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(1280, 960),
        RenderOptions {
            look,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The columns along `row` whose index plane holds `index`, first and one past the last.
#[expect(clippy::indexing_slicing, reason = "test helper: a row on the page")]
fn span(page: &RenderedPage, row: usize, index: u8) -> (usize, usize) {
    let width = page.width() as usize;
    let at: Vec<usize> = (0..width)
        .filter(|&x| page.indices()[row * width + x] == index)
        .collect();
    let first = *at
        .first()
        .unwrap_or_else(|| panic!("index {index} on row {row}"));
    (first, at.last().expect("a last") + 1)
}

fn to_unit(c: [u8; 3]) -> [f32; 3] {
    c.map(|v| f32::from(v) / 255.0)
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f32::max)
}

/// The page's middle row, through the sprite's centre.
fn middle(page: &RenderedPage) -> usize {
    page.height() as usize / 2
}

/// Where [`fire_and_smoke`] lies along the middle row: one texel's width in pixels, and the first
/// pixel column of the grey and of the transparent texels.
fn texels(page: &RenderedPage) -> (f32, usize, usize) {
    let (grey_start, grey_end) = span(page, middle(page), grey());
    let texel = (grey_end - grey_start) as f32 / GREY_COLUMNS as f32;
    (texel, grey_start, grey_end)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a pixel column on a 1280-pixel page"
)]
fn column(x: f32) -> usize {
    x.round() as usize
}

#[test]
fn a_texels_centre_shows_its_colour_laid_over() {
    common::gpu_test(|| {
        let Some(page) = shoot(Some(fire_and_smoke()), Look::Modern, PLAIN) else {
            return;
        };
        let (texel, grey_start, _) = texels(&page);
        assert!(texel > 20.0, "a texel is {texel} pixels wide");
        let y = middle(&page);
        for (x, index) in [
            (grey_start as f32 - 2.5 * texel, orange()),
            (grey_start as f32 + 2.5 * texel, grey()),
        ] {
            let got = to_unit(pixel(&page, column(x), y));
            let want = laid_over(index);
            assert!(
                distance(got, want) <= 3.0 / 255.0,
                "index {index}'s centre is {got:?}, not {want:?}"
            );
        }
    });
}

#[test]
fn the_silhouette_is_feathered_and_the_art_smooth() {
    common::gpu_test(|| {
        let (Some(page), Some(bare), Some(parity), Some(parity_bare)) = (
            shoot(Some(fire_and_smoke()), Look::Modern, PLAIN),
            shoot(None, Look::Modern, PLAIN),
            shoot(Some(fire_and_smoke()), Look::Mode13h, PLAIN),
            shoot(None, Look::Mode13h, PLAIN),
        ) else {
            return;
        };
        let (texel, grey_start, grey_end) = texels(&page);
        let y = middle(&page);

        // At the edge of the art the pixel lies between the scene and the grey.
        let (sprite, scene) = (
            to_unit(pixel(&page, grey_end, y)),
            to_unit(pixel(&bare, grey_end, y)),
        );
        let art = laid_over(grey());
        for channel in 0..3 {
            let gap = art[channel] - scene[channel];
            if gap.abs() < 0.1 {
                continue;
            }
            let share = (sprite[channel] - scene[channel]) / gap;
            assert!(
                (0.1..=0.9).contains(&share),
                "the edge pixel {sprite:?} is {share} of the way from {scene:?} to {art:?}"
            );
        }
        // The Mode 13h look has no fringe: each pixel there is the scene's or the art's.
        let (parity_start, parity_end) = span(&parity, y, grey());
        let parity_art = pixel(&parity, parity_start + 1, y);
        for x in parity_end - 3..parity_end + 3 {
            let got = pixel(&parity, x, y);
            assert!(
                got == parity_art || got == pixel(&parity_bare, x, y),
                "the Mode 13h edge pixel at column {x} is {got:?}"
            );
        }

        // Across the fire|smoke boundary no two neighbouring pixels jump by more than half the gap.
        let gap = distance(laid_over(orange()), laid_over(grey()));
        let reach = column(texel * 1.5);
        for x in grey_start - reach..grey_start + reach {
            let step = distance(to_unit(pixel(&page, x, y)), to_unit(pixel(&page, x + 1, y)));
            assert!(
                step <= gap / 2.0,
                "columns {x} and {} differ by {step}, the gap {gap}",
                x + 1
            );
        }

        // Well inside the transparent texels the scene shows as it is.
        let x = column(grey_end as f32 + 3.5 * texel);
        assert_eq!(pixel(&page, x, y), pixel(&bare, x, y));
    });
}

/// Variable 13 for a sun 45 degrees up, toward `+x` and a little `+z`.
const SUN_45: u16 = 0x2000;

/// A square `half` metres either side of its origin in `index`, lit, wound clockwise seen from
/// `+y` when `horizontal` (facing up), else from `+z` (facing the eye).
fn square(half: f32, index: u8, horizontal: bool) -> SodModelIr {
    let corners = [[-half, -half], [-half, half], [half, half], [half, -half]];
    let normal = if horizontal {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let at = |a: f32, b: f32| {
        if horizontal {
            [a, 0.0, -b]
        } else {
            [a, b, 0.0]
        }
    };
    let mut ir = SodModelIr::new("SQUARE");
    ir.vertices = corners
        .iter()
        .map(|&[a, b]| vertex(at(a, b), normal, index, 0))
        .collect();
    push_mesh(&mut ir, "SQUARE", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

/// The fire-and-smoke sprite at the origin, or, when `wall`, a lit wall facing the eye in its
/// place, under [`SUN_45`], with sun shadows when `sun_shadows`; when `slab`, an 8 m slab 3 m
/// toward the sun from the origin, whose shadow falls across the sprite's middle, the eye seeing
/// only its underside, which it culls.
fn under_slab(wall: bool, slab: bool, sun_shadows: bool) -> Option<RenderedPage> {
    const SLAB: u16 = 10;
    const WALL: u16 = 11;
    let sun = ShadeLight::world(SUN_45).sun_direction().map(|c| 3.0 * c);
    let mut others = Vec::new();
    if slab {
        others.push((SLAB, square(4.0, grey(), true), sun));
    }
    if wall {
        others.push((WALL, square(3.0, grey(), false), [0.0; 3]));
    }
    let image = (!wall).then(fire_and_smoke);
    let scene = sprite_scene_among([0.0; 3], SIZE, image, others, SUN_45);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(1280, 960),
        RenderOptions {
            look: Look::Modern,
            effects: ModernEffects {
                sun_shadows,
                ..PLAIN
            },
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

#[test]
fn a_sprite_takes_no_sun_shadow() {
    common::gpu_test(|| {
        let (Some(wall_open), Some(wall_shadowed), Some(lit), Some(shadowed)) = (
            under_slab(true, false, true),
            under_slab(true, true, true),
            under_slab(false, true, false),
            under_slab(false, true, true),
        ) else {
            return;
        };
        let y = middle(&lit);
        let (texel, grey_start, _) = texels(&lit);
        for x in [
            grey_start as f32 - 2.5 * texel,
            grey_start as f32 + 2.5 * texel,
        ] {
            let x = column(x);
            // The slab's shadow does fall there: a wall in the sprite's place darkens under it.
            let (open, under) = (
                to_unit(pixel(&wall_open, x, y)),
                to_unit(pixel(&wall_shadowed, x, y)),
            );
            assert!(
                luma(under) < luma(open) - 0.05,
                "the wall at column {x} is {under:?} under the slab, {open:?} without it"
            );
            assert_eq!(
                pixel(&lit, x, y),
                pixel(&shadowed, x, y),
                "the sprite at column {x}"
            );
        }
    });
}

#[test]
fn the_bloom_haloes_white_art_and_not_orange() {
    common::gpu_test(|| {
        let bloom = ModernEffects {
            bloom: true,
            ..PLAIN
        };
        for (index, glows) in [(white(), true), (orange(), false)] {
            let (Some(plain), Some(bloomed)) = (
                shoot_sized(Some(block(index)), BLOCK_SIZE, Look::Modern, PLAIN),
                shoot_sized(Some(block(index)), BLOCK_SIZE, Look::Modern, bloom),
            ) else {
                return;
            };
            let y = middle(&plain);
            let (start, end) = span(&plain, y, index);
            let texel = (end - start) as f32 / 3.0;
            // Just past the feather, which fades out under half a texel out.
            let x = column(end as f32 + 0.6 * texel);
            let (before, after) = (to_unit(pixel(&plain, x, y)), to_unit(pixel(&bloomed, x, y)));
            if glows {
                assert!(
                    luma(after) > luma(before),
                    "beside white {index}: {before:?} without bloom, {after:?} with it"
                );
            } else {
                assert!(
                    luma(after) <= luma(before),
                    "beside orange {index}: {before:?} without bloom, {after:?} with it"
                );
            }
        }
    });
}

#[test]
fn a_tick_renders_the_same_twice() {
    common::gpu_test(|| {
        let (Some(first), Some(second)) = (
            shoot(Some(fire_and_smoke()), Look::Modern, PLAIN),
            shoot(Some(fire_and_smoke()), Look::Modern, PLAIN),
        ) else {
            return;
        };
        assert_eq!(first.rgba(), second.rgba());
    });
}
