//! Verifies that an `OP_BLOCK` covers the pixels `0xA405` draws: the square of half-side `h`
//! about the centre's truncated pixel, columns `cx - h` to `cx + h` and rows `cy - h` to
//! `cy + h`, `h` the sphere's screen radius `trunc(focal · size / z)`, or the centre pixel alone
//! at `h` of 0; nothing when the centre is 256 or more pixels off the projection centre; and in
//! a shadow, the square in index 0, `h` that of the shadow's own depth, for `h` of 1 or more and
//! nothing at 0
//! (`research/playone-exe/sod-vm-screen-shapes.md#op_block-the-screen-square`).
//! The diagnostic look covers the same square in one colour; the modern look draws a vivid
//! block as a round lamp the bloom takes and any other as a rounded square with a fogged rim.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::film_looking_at;
use crate::sphere::reference as disc_reference;

use std::collections::HashMap;

use crate::modern::pixel;

use stunt_core::contracts::{
    ActorTransform, CameraTransform, DecodeMode, PaletteControls, SodModelIr, VERTEX_FLAG_PRESHADED,
};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{OP_BLOCK, OP_COLOR, OP_ID, OP_RETURN, OP_SPHERE, OP_VECTORS, decode_sod};
use stunt_render::{
    BLOOM_THRESHOLD_HIGH, LAYER_FIRST_ACTOR, LAYER_NONE, Look, ModernEffects, Offscreen,
    RenderOptions, RenderedPage,
};

const BLOCK_INDEX: u8 = 45;
/// The sphere beside a block in [`a_sphere_beside_a_block_draws_as_before`], in its own colour.
const SPHERE_INDEX: u8 = 46;

/// The block's half-side in metres (raw units at scale 1.0).
const SIZE: u16 = 10;

/// The focal length in pixels of the tests' 45° lens on PLAYONE's square-pixel raster:
/// `100 / tan(22.5°)`.
fn focal() -> f32 {
    100.0 / 22.5f32.to_radians().tan()
}

/// The distance at which the block's half-side is `h + 0.5` pixels, half a pixel from either
/// truncation boundary.
fn distance_for(h: u16) -> f32 {
    focal() * f32::from(SIZE) / (f32::from(h) + 0.5)
}

/// A shape of one block of [`SIZE`] about the point `(x, 0, 0)`, at scale 1.0.
fn block_shape(x: i16) -> SodModelIr {
    block_shape_in(x, BLOCK_INDEX)
}

/// [`block_shape`] in palette index `index`.
fn block_shape_in(x: i16, index: u8) -> SodModelIr {
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 1, 12];
    // Register 1, the centre; the VM stores `(−x, −y, z)`, so the stream's x is negated.
    words.extend([(-x).cast_unsigned(), 0, 0]);
    words.extend([OP_COLOR, u16::from(index), OP_BLOCK, 12, SIZE, OP_RETURN]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "BLOCK", None, DecodeMode::Strict).expect("the block shape decodes")
}

/// A shape of a block about `(block_x, 0, 0)` and a sphere of the same size about
/// `(sphere_x, 0, 0)`, each in its own colour.
fn block_and_sphere_shape(block_x: i16, sphere_x: i16) -> SodModelIr {
    // Two registers from register 1: the block's centre, then the sphere's.
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 2, 12];
    words.extend([(-block_x).cast_unsigned(), 0, 0]);
    words.extend([(-sphere_x).cast_unsigned(), 0, 0]);
    words.extend([OP_COLOR, u16::from(BLOCK_INDEX), OP_BLOCK, 12, SIZE]);
    words.extend([
        OP_COLOR,
        u16::from(SPHERE_INDEX),
        OP_SPHERE,
        24,
        SIZE,
        OP_RETURN,
    ]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "PAIR", None, DecodeMode::Strict).expect("the pair shape decodes")
}

/// The pixels, as (column, row), of `page` in palette index `index` on a drawn layer.
fn pixels_of(page: &RenderedPage, index: u8) -> Vec<(i32, i32)> {
    let width = page.width() as usize;
    page.layers()
        .iter()
        .zip(page.indices())
        .enumerate()
        .filter(|&(_, (&layer, &i))| layer != LAYER_NONE && i == index)
        .map(|(at, _)| {
            (
                i32::try_from(at % width).unwrap(),
                i32::try_from(at / width).unwrap(),
            )
        })
        .collect()
}

/// The block about `(x, 0, 0)` seen from `eye`, looking at the origin, on PLAYONE's 320x200
/// page with its 185-row view.
fn draw_from(shape: SodModelIr, eye: [f32; 3]) -> Option<RenderedPage> {
    draw_in(shape, eye, Look::Mode13h)
}

/// [`draw_from`] in `look`.
fn draw_in(shape: SodModelIr, eye: [f32; 3], look: Look) -> Option<RenderedPage> {
    let camera = CameraTransform {
        eye,
        target: [0.0, 0.0, 0.0],
        fov_degrees: 45.0,
        roll_radians: 0.0,
        cut_from_previous: false,
        ..Default::default()
    };
    let scene = FilmScene::with_single_model(common::still_timeline(camera), shape);
    let target = Offscreen::new(320, 200).with_viewport_rows(185);
    let options = RenderOptions {
        look,
        ..RenderOptions::default()
    };
    let mut test = common::gpu_or_skip_offscreen(&scene, target, options)?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The block about `(x, 0, 0)` seen from `distance` metres down +z.
fn draw(x: i16, distance: f32) -> Option<RenderedPage> {
    draw_from(block_shape(x), [0.0, 0.0, distance])
}

/// The square of half-side `h` about pixel `(cx, cy)`, computed on the CPU; the centre pixel
/// alone for `h` of 0 (`0x7FFB`).
fn reference(cx: i32, cy: i32, h: i32) -> Vec<(i32, i32)> {
    let mut pixels: Vec<(i32, i32)> = (cy - h..=cy + h)
        .flat_map(|y| (cx - h..=cx + h).map(move |x| (x, y)))
        .collect();
    pixels.sort_unstable();
    pixels
}

#[test]
fn a_block_covers_0xa405s_square_at_every_half_side() {
    common::gpu_test(|| {
        for h in [0u16, 1, 7, 23, 60] {
            let Some(page) = draw(0, distance_for(h)) else {
                return;
            };
            let mut pixels = pixels_of(&page, BLOCK_INDEX);
            pixels.sort_unstable();
            // On the view's axis the centre pixel is (160, 92), the 185-row view's middle.
            assert_eq!(
                pixels,
                reference(160, 92, i32::from(h)),
                "half-side {h}: the drawn pixels are not 0xA405's square"
            );
        }
    });
}

/// The square does not depend on the view's heading: seen along +x, -x or at a slant, the block
/// covers the same pixels as seen along -z.
#[test]
fn a_block_covers_the_same_square_from_any_heading() {
    common::gpu_test(|| {
        let d = distance_for(23);
        let slant = d / 2.0f32.sqrt();
        for eye in [[d, 0.0, 0.0], [-d, 0.0, 0.0], [slant, 0.0, slant]] {
            let Some(page) = draw_from(block_shape(0), eye) else {
                return;
            };
            let mut pixels = pixels_of(&page, BLOCK_INDEX);
            pixels.sort_unstable();
            assert_eq!(pixels, reference(160, 92, 23), "seen from {eye:?}");
        }
    });
}

/// The diagnostic look draws a block as the parity look's square, of the same side in Mode 13h
/// pixels, but about the centre's true projection, the view's middle (160, 92.5), as it draws
/// every vertex unsnapped; in one colour: it reaches `outside_sphere` from its own fragment path.
/// The true centre lies on a pixel boundary, so the square's side may round a pixel either way.
#[test]
fn a_block_covers_the_same_square_in_the_diagnostic_look() {
    common::gpu_test(|| {
        for look in [Look::Diagnostic] {
            let Some(page) = draw_in(block_shape(0), [0.0, 0.0, distance_for(23)], look) else {
                return;
            };
            let mut pixels = pixels_of(&page, BLOCK_INDEX);
            pixels.sort_unstable();
            let (left, right) = (pixels.first().unwrap().0, pixels.last().unwrap().0);
            let top = pixels.iter().map(|p| p.1).min().unwrap();
            let bottom = pixels.iter().map(|p| p.1).max().unwrap();
            let side = 2 * 23 + 1;
            for (low, high) in [(left, right), (top, bottom)] {
                assert!(
                    (high - low + 1 - side).abs() <= 1,
                    "{look:?}: {low}..={high}, not {side} pixels"
                );
            }
            assert!(
                (f64::from(left + right + 1) / 2.0 - 160.0).abs() <= 1.0
                    && (f64::from(top + bottom + 1) / 2.0 - 92.5).abs() <= 1.0,
                "{look:?}: columns {left}..={right}, rows {top}..={bottom}"
            );
            let width = right - left + 1;
            let height = bottom - top + 1;
            assert_eq!(
                pixels.len(),
                usize::try_from(width * height).unwrap(),
                "{look:?}: the square has a hole"
            );
            let width = page.width() as usize;
            let colours: std::collections::HashSet<&[u8]> = pixels
                .iter()
                .map(|&(x, y)| {
                    let at =
                        (usize::try_from(y).unwrap() * width + usize::try_from(x).unwrap()) * 4;
                    page.rgba().get(at..at + 3).unwrap()
                })
                .collect();
            assert_eq!(colours.len(), 1, "{look:?}: the square is one flat colour");
        }
    });
}

/// Every modern effect off.
const PLAIN: ModernEffects = ModernEffects {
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

/// The runway and bridge lamps' palette index, vivid enough to make a block a lamp.
const LAMP_INDEX: u8 = 218;

/// The colour the modern look's fog and a mass block's rim lean toward (`FOG_INDEX`).
const FOG_INDEX: u8 = 238;

/// A block of [`SIZE`] at the origin in palette index `index`, pre-shaded if `preshaded`, seen at
/// half-side 23 down +z in the modern look with `effects`, on PLAYONE's 320x200 page.
fn draw_modern(index: u8, preshaded: bool, effects: ModernEffects) -> Option<RenderedPage> {
    draw_modern_on(
        index,
        preshaded,
        effects,
        23,
        Offscreen::new(320, 200).with_viewport_rows(185),
    )
}

/// [`draw_modern`] at half-side `h` onto `target`.
fn draw_modern_on(
    index: u8,
    preshaded: bool,
    effects: ModernEffects,
    h: u16,
    target: Offscreen,
) -> Option<RenderedPage> {
    let mut shape = block_shape_in(0, index);
    if preshaded {
        for v in &mut shape.vertices {
            v.flags |= VERTEX_FLAG_PRESHADED;
        }
    }
    let camera = CameraTransform {
        eye: [0.0, 0.0, distance_for(h)],
        target: [0.0, 0.0, 0.0],
        fov_degrees: 45.0,
        roll_radians: 0.0,
        cut_from_previous: false,
        ..Default::default()
    };
    let scene = FilmScene::with_single_model(common::still_timeline(camera), shape);
    let options = RenderOptions {
        look: Look::Modern,
        effects,
        ..RenderOptions::default()
    };
    let mut test = common::gpu_or_skip_offscreen(&scene, target, options)?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The Rec. 709 luma of an 8-bit colour, `0..=1`.
fn luma([r, g, b]: [u8; 3]) -> f32 {
    (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / 255.0
}

/// The squared distance between two 8-bit colours.
fn distance2(a: [u8; 3], b: [u8; 3]) -> i32 {
    a.iter()
        .zip(b)
        .map(|(&x, y)| (i32::from(x) - i32::from(y)).pow(2))
        .sum()
}

/// The colour of `page` at `(x, y)`.
fn rgb_at(page: &RenderedPage, (x, y): (i32, i32)) -> [u8; 3] {
    pixel(
        page,
        usize::try_from(x).unwrap(),
        usize::try_from(y).unwrap(),
    )
}

/// The four corners of the parity square of half-side 23 about the modern look's centre pixel.
const CORNERS: [(i32, i32); 4] = [(137, 69), (183, 69), (137, 115), (183, 115)];

/// In the modern look a block of a vivid colour, not pre-shaded, is a lamp: a round blob of
/// radius `h + 1` without the parity square's corners, whose centre clears the bloom's bright
/// pass, and which the bloom haloes.
#[test]
fn a_vivid_block_is_a_round_lamp_in_the_modern_look() {
    common::gpu_test(|| {
        let Some(page) = draw_modern(LAMP_INDEX, false, PLAIN) else {
            return;
        };
        let pixels = pixels_of(&page, LAMP_INDEX);
        for corner in CORNERS {
            assert!(!pixels.contains(&corner), "corner {corner:?} is drawn");
        }
        // A disc of radius 24 covers about π · 24² ≈ 1810 pixels; the square, 47² = 2209.
        assert!(
            (1650..=1970).contains(&pixels.len()),
            "{} pixels, not a disc of radius 24",
            pixels.len()
        );
        let centre = rgb_at(&page, (160, 92));
        assert!(
            luma(centre) >= BLOOM_THRESHOLD_HIGH,
            "centre {centre:?} is too dim for the bloom"
        );
        let Some(bloomed) = draw_modern(
            LAMP_INDEX,
            false,
            ModernEffects {
                bloom: true,
                ..PLAIN
            },
        ) else {
            return;
        };
        let outside = (160 + 26, 92);
        assert!(!pixels.contains(&outside));
        let (plain, glow) = (rgb_at(&page, outside), rgb_at(&bloomed, outside));
        assert!(
            glow.iter().map(|&c| u32::from(c)).sum::<u32>()
                > plain.iter().map(|&c| u32::from(c)).sum::<u32>(),
            "the bloom does not halo the lamp: {plain:?} then {glow:?}"
        );
    });
}

/// On a page four times PLAYONE's, a lamp block of half-side 2 is round: about 24 page pixels
/// (radius 3 Mode 13h pixels) across and down, its top and bottom rows alike, none of it cut off
/// by the square's box.
#[test]
fn a_lamp_block_is_round_on_a_large_page() {
    common::gpu_test(|| {
        let target = Offscreen::new(1280, 800).with_viewport_rows(740);
        let Some(page) = draw_modern_on(LAMP_INDEX, false, PLAIN, 2, target) else {
            return;
        };
        let pixels = pixels_of(&page, LAMP_INDEX);
        let rows: Vec<i32> = pixels.iter().map(|p| p.1).collect();
        let (top, bottom) = (*rows.iter().min().unwrap(), *rows.iter().max().unwrap());
        let span = |y: i32| pixels.iter().filter(|p| p.1 == y).count();
        let columns: Vec<i32> = pixels.iter().map(|p| p.0).collect();
        let width = columns.iter().max().unwrap() - columns.iter().min().unwrap() + 1;
        let height = bottom - top + 1;
        assert!(
            (width - 24).abs() <= 2 && (height - width).abs() <= 2,
            "{width}x{height} pixels, not a disc 24 across"
        );
        assert!(
            span(top).abs_diff(span(bottom)) <= 2 && span(top + 1).abs_diff(span(bottom - 1)) <= 2,
            "top rows {} and {}, bottom rows {} and {}: the disc is cut",
            span(top),
            span(top + 1),
            span(bottom - 1),
            span(bottom)
        );
    });
}

/// In the modern look a block of a grey colour, or of a vivid one pre-shaded, is a mass: the
/// parity square's side, its corners rounded off, its rim nearer the fog's colour than its centre,
/// and no white core.
#[test]
fn a_grey_or_preshaded_block_is_a_rounded_square_with_a_fogged_rim_in_the_modern_look() {
    common::gpu_test(|| {
        let fog = PaletteControls::default().film_palette()[usize::from(FOG_INDEX)];
        let fog = [fog.0, fog.1, fog.2];
        for (index, preshaded) in [(BLOCK_INDEX, false), (LAMP_INDEX, true)] {
            let Some(page) = draw_modern(index, preshaded, PLAIN) else {
                return;
            };
            let pixels = pixels_of(&page, index);
            for corner in CORNERS {
                assert!(
                    !pixels.contains(&corner),
                    "{index}: corner {corner:?} is drawn"
                );
            }
            let row: Vec<i32> = pixels.iter().filter(|p| p.1 == 92).map(|p| p.0).collect();
            let (left, right) = (*row.iter().min().unwrap(), *row.iter().max().unwrap());
            assert!(
                (right - left + 1 - 47).abs() <= 1,
                "{index}: centre row {left}..={right}, not 47 pixels"
            );
            let centre = rgb_at(&page, (160, 92));
            let rim = rgb_at(&page, (right, 92));
            assert!(
                distance2(rim, fog) < distance2(centre, fog),
                "{index}: rim {rim:?} is no nearer the fog {fog:?} than centre {centre:?}"
            );
            assert!(
                luma(centre) < BLOOM_THRESHOLD_HIGH,
                "{index}: centre {centre:?} has a lamp's white core"
            );
        }
    });
}

#[test]
fn a_block_256_pixels_off_centre_draws_nothing() {
    common::gpu_test(|| {
        // At 20 m the 10 m block's half-side is 120 px; its centre 21 m to the side lies 253 px
        // right of the projection centre and 22 m 265 px: both squares reach the view's right
        // edge at column 319, and only the first draws.
        let distance = 20.0;
        let near = (21.0 * focal() / distance).trunc();
        let far = (22.0 * focal() / distance).trunc();
        assert!(near < 256.0 && far >= 256.0, "{near} {far}");
        for look in [Look::Mode13h, Look::Modern] {
            let at = |x| draw_in(block_shape(x), [0.0, 0.0, distance], look);
            let Some(inside) = at(21) else {
                return;
            };
            assert!(
                !pixels_of(&inside, BLOCK_INDEX).is_empty(),
                "{look:?}: a block {near} px off centre draws"
            );
            let Some(outside) = at(22) else {
                return;
            };
            assert!(
                pixels_of(&outside, BLOCK_INDEX).is_empty(),
                "{look:?}: a block {far} px off centre draws nothing"
            );
        }
    });
}

/// A block actor 30 m up casting a shadow on the ground below it, seen from `scale` times
/// `(0, 25, 60)`, so the shadow lies below the block on screen, clear of it at `scale` 1.
fn shadow_page(scale: f32) -> Option<RenderedPage> {
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "BLOCK".to_string(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 30.0, 0.0],
        state_mask: 0,
        casts_shadow: true,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let film = film_looking_at(
        [0.0, 25.0 * scale, 60.0 * scale],
        [0.0, 0.0, 0.0],
        vec![actor],
        0x002D,
    );
    let scene = FilmScene::new(film, HashMap::from([(1, block_shape(0))]), None);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(320, 200).with_viewport_rows(185),
        RenderOptions::default(),
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The pixels of `page` an actor drew in palette index 0, its shadow.
fn shadow_pixels(page: &RenderedPage) -> Vec<(i32, i32)> {
    let width = page.width() as usize;
    page.layers()
        .iter()
        .zip(page.indices())
        .enumerate()
        .filter(|&(_, (&layer, &index))| layer == LAYER_FIRST_ACTOR && index == 0)
        .map(|(at, _)| {
            (
                i32::try_from(at % width).unwrap(),
                i32::try_from(at / width).unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_block_casts_a_shadow_square_unless_its_half_side_is_0() {
    common::gpu_test(|| {
        // From about 60 m the block and its shadow are tens of pixels across.
        let Some(near) = shadow_page(1.0) else {
            return;
        };
        assert!(!pixels_of(&near, BLOCK_INDEX).is_empty(), "the block draws");
        // With no world the shadow flattens the centre straight down to the origin, the camera's
        // target: pixel (160, 92), the 185-row view's middle. Its depth is the eye's distance to
        // the origin, sqrt(25² + 60²) = 65 m, and `PLAYONE`'s shadow draw halves that distance
        // and not the half-side, so `h` is trunc(focal · 20 / 65) = 74; the block lies above.
        let h = (focal() * 2.0 * f32::from(SIZE) / 65.0).trunc();
        assert!((h - 74.0).abs() < f32::EPSILON, "{h}");
        let mut shadow = shadow_pixels(&near);
        shadow.sort_unstable();
        assert_eq!(
            shadow,
            reference(160, 92, 74),
            "the shadow is not 0xA405's square at its own depth"
        );
        let block = pixels_of(&near, BLOCK_INDEX);
        assert!(
            block.iter().all(|p| shadow.binary_search(p).is_err()),
            "the block clears its shadow"
        );
        // From about 13 km the 10 m block and its shadow are under a pixel: the block plots its
        // centre pixel and the shadow draws nothing.
        let Some(far) = shadow_page(200.0) else {
            return;
        };
        assert_eq!(
            pixels_of(&far, BLOCK_INDEX).len(),
            1,
            "the block plots one pixel"
        );
        assert!(
            shadow_pixels(&far).is_empty(),
            "the shadow of a dot draws nothing"
        );
    });
}

/// A block baked into the world as a prop draws through the world's pipeline as an actor's does:
/// `0xA405`'s square at half-side 23.
#[test]
fn a_world_prop_block_covers_0xa405s_square() {
    common::gpu_test(|| {
        let mut ir = block_shape(0);
        for v in &mut ir.vertices {
            v.scenery_class = stunt_core::contracts::SCENERY_PROP;
        }
        let camera = CameraTransform {
            eye: [0.0, 0.0, distance_for(23)],
            target: [0.0, 0.0, 0.0],
            fov_degrees: 45.0,
            roll_radians: 0.0,
            cut_from_previous: false,
            ..Default::default()
        };
        let world = crate::scene_renderer::world_of(ir);
        let scene = FilmScene::new(common::still_timeline(camera), HashMap::new(), Some(world));
        let target = Offscreen::new(320, 200).with_viewport_rows(185);
        let Some(mut test) =
            common::gpu_or_skip_offscreen(&scene, target, RenderOptions::default())
        else {
            return;
        };
        let page = test.draw(&scene.frame(0.0));
        let mut pixels = pixels_of(&page, BLOCK_INDEX);
        pixels.sort_unstable();
        assert_eq!(pixels, reference(160, 92, 23));
    });
}

/// A sphere beside a block, both of `SIZE` and seen at radius 5, keeps its disc: the sphere
/// covers `0xCF39`'s disc, the block `0xA405`'s square, and neither reaches the other's pixels.
#[test]
fn a_sphere_beside_a_block_draws_as_before() {
    common::gpu_test(|| {
        // At `distance_for(5)` a unit of x is 0.55 px, so the centres sit 8 px either side of
        // the projection centre, their truncated pixels (152, 92) and (168, 92).
        let eye = [0.0, 0.0, distance_for(5)];
        let Some(page) = draw_from(block_and_sphere_shape(15, -15), eye) else {
            return;
        };
        let mut sphere = pixels_of(&page, SPHERE_INDEX);
        sphere.sort_unstable();
        assert_eq!(sphere, disc_reference(152, 92, 5), "sphere disc");
        let mut block = pixels_of(&page, BLOCK_INDEX);
        block.sort_unstable();
        assert_eq!(block, reference(168, 92, 5), "block square");
    });
}
