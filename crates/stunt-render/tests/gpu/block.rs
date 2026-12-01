//! Verifies that an `OP_BLOCK` covers the pixels `0xA405` draws: the square of half-side `h`
//! about the centre's truncated pixel, columns `cx - h` to `cx + h` and rows `cy - h` to
//! `cy + h`, `h` the sphere's screen radius `trunc(focal · size / z)`, or the centre pixel alone
//! at `h` of 0; nothing when the centre is 256 or more pixels off the projection centre; and in
//! a shadow, the square in index 0 for `h` of 1 or more and nothing at 0
//! (`research/playone-exe/sod-vm-generators.md` section 8.8).
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::film_looking_at;

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, CameraTransform, DecodeMode, SodModelIr};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{OP_BLOCK, OP_COLOR, OP_ID, OP_RETURN, OP_SPHERE, OP_VECTORS, decode_sod};
use stunt_render::{LAYER_FIRST_ACTOR, LAYER_NONE, Offscreen, RenderOptions, RenderedPage};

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
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 1, 12];
    // Register 1, the centre; the VM stores `(−x, −y, z)`, so the stream's x is negated.
    words.extend([(-x).cast_unsigned(), 0, 0]);
    words.extend([
        OP_COLOR,
        u16::from(BLOCK_INDEX),
        OP_BLOCK,
        12,
        SIZE,
        OP_RETURN,
    ]);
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
    let mut test = common::gpu_or_skip_offscreen(&scene, target, RenderOptions::default())?;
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

/// `0xCF39`'s disc of radius `r` about pixel `(cx, cy)`, as `sphere.rs` computes it: rows `-r`
/// to `r - 1`, row `i` spanning `round(sqrt(r² - i²))` either side.
fn disc_reference(cx: i32, cy: i32, r: i32) -> Vec<(i32, i32)> {
    let mut pixels = Vec::new();
    for y in cy - r..cy + r {
        let dy = y - cy;
        let i = if dy >= 0 { dy } else { -1 - dy };
        // round(sqrt(n)) in integers: the largest h with (h - 1/2)^2 <= n, so 4h^2 - 4h < 4n.
        let n = r * r - i * i;
        let half = (0..=r).rfind(|&h| 4 * h * h - 4 * h < 4 * n).unwrap_or(0);
        pixels.extend((cx - half..=cx + half).map(|x| (x, y)));
    }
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

#[test]
fn a_block_256_pixels_off_centre_draws_nothing() {
    common::gpu_test(|| {
        // At 24 m the 10 m block's half-side is 100 px; its centre 25 m to the side lies 251 px
        // right of the projection centre and 26 m 261 px: the first draws, the second does not.
        let distance = 24.0;
        let near = (25.0 * focal() / distance).trunc();
        let far = (26.0 * focal() / distance).trunc();
        assert!(near < 256.0 && far >= 256.0, "{near} {far}");
        let Some(inside) = draw(25, distance) else {
            return;
        };
        assert!(
            !pixels_of(&inside, BLOCK_INDEX).is_empty(),
            "a block {near} px off centre draws"
        );
        let Some(outside) = draw(26, distance) else {
            return;
        };
        assert!(
            pixels_of(&outside, BLOCK_INDEX).is_empty(),
            "a block {far} px off centre draws nothing"
        );
    });
}

/// A block actor 20 m up casting a shadow on the ground below it, seen from `scale` times
/// `(0, 25, 60)`, so the shadow lies below the block on screen.
fn shadow_page(scale: f32) -> Option<RenderedPage> {
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "BLOCK".to_string(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 20.0, 0.0],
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
        let shadow = shadow_pixels(&near);
        assert!(shadow.len() > 100, "the shadow square draws");
        // The shadow's square is `h` of the shadow's own depth, and the block, drawn after it,
        // covers the square's top rows: the visible part is a filled rectangle the square's
        // width, and every pixel of the square it lacks is the block's.
        let (xs, ys): (Vec<i32>, Vec<i32>) = shadow.iter().copied().unzip();
        let (left, right) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
        let (top, bottom) = (*ys.iter().min().unwrap(), *ys.iter().max().unwrap());
        let side = right - left + 1;
        assert_eq!(side % 2, 1, "a square's width is 2h + 1");
        assert_eq!(
            usize::try_from(side * (bottom - top + 1)).unwrap(),
            shadow.len(),
            "filled"
        );
        assert!(bottom - top < side, "no taller than a square");
        let block: std::collections::HashSet<_> =
            pixels_of(&near, BLOCK_INDEX).into_iter().collect();
        let shadow: std::collections::HashSet<_> = shadow.into_iter().collect();
        for y in bottom - side + 1..=bottom {
            for x in left..=right {
                assert!(
                    shadow.contains(&(x, y)) || block.contains(&(x, y)),
                    "({x}, {y}) of the {side}-px square is neither shadow nor block"
                );
            }
        }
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
