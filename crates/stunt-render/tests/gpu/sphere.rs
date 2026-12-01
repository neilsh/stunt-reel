//! Verifies that an `OP_SPHERE` covers the pixels `0x9DB5` draws: `0xCF39`'s disc of radius
//! `trunc(focal · R / z)` about the centre's truncated pixel, rows `cy - r` to `cy + r - 1` and
//! row `i` from the centre spanning `round(sqrt(r² - i²))` either side, or the centre pixel alone
//! at a radius of 0; nothing when the centre is 256 or more pixels off the projection centre; and
//! in a shadow, the disc in index 0 for a radius of 1 or more and nothing at 0
//! (`research/playone-exe/sod-vm-generators.md` section 8.8). The viewer-only modern look
//! draws it instead as a round disc at the page's resolution, lit as a sphere.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_looking_at, film_with_sky};

use std::collections::HashMap;

use stunt_core::contracts::{
    ActorTransform, CameraTransform, DecodeMode, PaletteControls, SodModelIr,
};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{OP_COLOR, OP_ID, OP_RETURN, OP_SPHERE, OP_VECTORS, decode_sod};
use stunt_render::{LAYER_FIRST_ACTOR, LAYER_NONE, Look, Offscreen, RenderOptions, RenderedPage};

const SPHERE_INDEX: u8 = 45;

/// The sphere's radius in metres (raw units at scale 1.0).
const RADIUS: u16 = 10;

/// The focal length in pixels of the tests' 45° lens on PLAYONE's square-pixel raster:
/// `100 / tan(22.5°)`.
fn focal() -> f32 {
    100.0 / 22.5f32.to_radians().tan()
}

/// The distance at which the sphere's radius is `r + 0.5` pixels, half a pixel from either
/// truncation boundary.
fn distance_for(r: u16) -> f32 {
    focal() * f32::from(RADIUS) / (f32::from(r) + 0.5)
}

/// A shape of one sphere of [`RADIUS`] about the point `(x, 0, 0)`, at scale 1.0.
fn sphere_shape(x: i16) -> SodModelIr {
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 1, 12];
    // Register 1, the centre; the VM stores `(−x, −y, z)`, so the stream's x is negated.
    words.extend([(-x).cast_unsigned(), 0, 0]);
    words.extend([
        OP_COLOR,
        u16::from(SPHERE_INDEX),
        OP_SPHERE,
        12,
        RADIUS,
        OP_RETURN,
    ]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "SPHERE", None, DecodeMode::Strict).expect("the sphere shape decodes")
}

/// The pixels, as (column, row), of `page` in the sphere's colour on a drawn layer.
fn sphere_pixels(page: &RenderedPage, index: u8) -> Vec<(i32, i32)> {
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

/// The sphere about `(x, 0, 0)` seen from `distance` metres down +z on PLAYONE's 320x200
/// page with its 185-row view.
fn draw(x: i16, distance: f32) -> Option<RenderedPage> {
    draw_from(x, [0.0, 0.0, distance])
}

/// The sphere about `(x, 0, 0)` seen from `eye`, looking at the origin.
fn draw_from(x: i16, eye: [f32; 3]) -> Option<RenderedPage> {
    let camera = CameraTransform {
        eye,
        target: [0.0, 0.0, 0.0],
        fov_degrees: 45.0,
        roll_radians: 0.0,
        cut_from_previous: false,
        ..Default::default()
    };
    let scene = FilmScene::with_single_model(common::still_timeline(camera), sphere_shape(x));
    let target = Offscreen::new(320, 200).with_viewport_rows(185);
    let mut test = common::gpu_or_skip_offscreen(&scene, target, RenderOptions::default())?;
    Some(test.draw(&scene.frame(0.0)))
}

/// `0xCF39`'s disc of radius `r` about pixel `(cx, cy)`, computed on the CPU; the centre
/// pixel alone for `r` of 0 (`0x7FFB`).
pub(crate) fn reference(cx: i32, cy: i32, r: i32) -> Vec<(i32, i32)> {
    if r == 0 {
        return vec![(cx, cy)];
    }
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
fn a_sphere_covers_0xcf39s_disc_at_every_radius() {
    common::gpu_test(|| {
        for r in [0u16, 1, 7, 23, 60] {
            let Some(page) = draw(0, distance_for(r)) else {
                return;
            };
            let mut pixels = sphere_pixels(&page, SPHERE_INDEX);
            pixels.sort_unstable();
            // On the view's axis the centre pixel is (160, 92), the 185-row view's middle.
            assert_eq!(
                pixels,
                reference(160, 92, i32::from(r)),
                "radius {r}: the drawn pixels are not 0xCF39's"
            );
        }
    });
}

/// The disc's radius does not depend on the view's heading: seen along +x, -x or at a slant,
/// the sphere covers the same pixels as seen along -z.
#[test]
fn a_sphere_covers_the_same_disc_from_any_heading() {
    common::gpu_test(|| {
        let d = distance_for(23);
        let slant = d / 2.0f32.sqrt();
        for eye in [[d, 0.0, 0.0], [-d, 0.0, 0.0], [slant, 0.0, slant]] {
            let Some(page) = draw_from(0, eye) else {
                return;
            };
            let mut pixels = sphere_pixels(&page, SPHERE_INDEX);
            pixels.sort_unstable();
            assert_eq!(pixels, reference(160, 92, 23), "seen from {eye:?}");
        }
    });
}

#[test]
fn a_sphere_256_pixels_off_centre_draws_nothing() {
    common::gpu_test(|| {
        // At 24 m the 10 m sphere is 100 px in radius; its centre 25 m to the side lies 251 px
        // right of the projection centre and 26 m 261 px: both discs reach the view's right
        // edge at column 319.
        let distance = 24.0;
        let near = (25.0 * focal() / distance).trunc();
        let far = (26.0 * focal() / distance).trunc();
        assert!(near < 256.0 && far >= 256.0, "{near} {far}");
        let Some(inside) = draw(25, distance) else {
            return;
        };
        assert!(
            !sphere_pixels(&inside, SPHERE_INDEX).is_empty(),
            "a sphere {near} px off centre draws"
        );
        let Some(outside) = draw(26, distance) else {
            return;
        };
        assert!(
            sphere_pixels(&outside, SPHERE_INDEX).is_empty(),
            "a sphere {far} px off centre draws nothing"
        );
    });
}

/// A sphere actor 20 m up casting a shadow on the ground below it, seen from `scale` times
/// `(0, 25, 60)`, so the shadow lies below the sphere on screen.
fn shadow_page(scale: f32) -> Option<RenderedPage> {
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "SPHERE".to_string(),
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
    let scene = FilmScene::new(film, HashMap::from([(1, sphere_shape(0))]), None);
    let mut test =
        common::gpu_or_skip_offscreen(&scene, Offscreen::default(), RenderOptions::default())?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The pixels of `page` an actor drew in palette index 0, its shadow.
fn shadow_pixels(page: &RenderedPage) -> usize {
    page.layers()
        .iter()
        .zip(page.indices())
        .filter(|&(&layer, &index)| layer == LAYER_FIRST_ACTOR && index == 0)
        .count()
}

#[test]
fn a_sphere_casts_a_shadow_disc_unless_its_radius_is_0() {
    common::gpu_test(|| {
        // From about 60 m the sphere and its shadow are tens of pixels across.
        let Some(near) = shadow_page(1.0) else {
            return;
        };
        assert!(
            !sphere_pixels(&near, SPHERE_INDEX).is_empty(),
            "the sphere draws"
        );
        assert!(shadow_pixels(&near) > 100, "the shadow disc draws");
        // From about 13 km the 10 m sphere and its shadow are under a pixel: the sphere plots
        // its centre pixel and the shadow draws nothing.
        let Some(far) = shadow_page(200.0) else {
            return;
        };
        assert_eq!(
            sphere_pixels(&far, SPHERE_INDEX).len(),
            1,
            "the sphere plots one pixel"
        );
        assert_eq!(shadow_pixels(&far), 0, "the shadow of a dot draws nothing");
    });
}

/// A sphere baked into the world as a prop draws through the world's pipeline as an actor's
/// does: `0xCF39`'s disc at radius 23.
#[test]
fn a_world_prop_sphere_covers_0xcf39s_disc() {
    common::gpu_test(|| {
        let mut ir = sphere_shape(0);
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
        let mut pixels = sphere_pixels(&page, SPHERE_INDEX);
        pixels.sort_unstable();
        assert_eq!(pixels, reference(160, 92, 23));
    });
}

/// The sphere about the origin seen from `distance` metres down +z in `look`, on a page
/// `scale` times PLAYONE's 320x200 with its 185-row view, under the default sky (the sun high):
/// an actor's, or with `prop` a world prop's, drawn through the world's pipeline.
fn draw_in(look: Look, scale: u32, distance: f32, prop: bool) -> Option<RenderedPage> {
    let film = film_with_sky(
        [0.0, 0.0, distance],
        Vec::new(),
        PaletteControls::default().sky,
    );
    let scene = if prop {
        let mut ir = sphere_shape(0);
        for v in &mut ir.vertices {
            v.scenery_class = stunt_core::contracts::SCENERY_PROP;
        }
        let world = crate::scene_renderer::world_of(ir);
        FilmScene::new(film, HashMap::new(), Some(world))
    } else {
        FilmScene::with_single_model(film, sphere_shape(0))
    };
    let target = Offscreen::new(320 * scale, 200 * scale).with_viewport_rows(185 * scale);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        target,
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The page's colour at pixel `(x, y)`.
fn colour(page: &RenderedPage, (x, y): (i32, i32)) -> [u8; 3] {
    let at =
        (usize::try_from(y).unwrap() * page.width() as usize + usize::try_from(x).unwrap()) * 4;
    page.rgba().get(at..at + 3).unwrap().try_into().unwrap()
}

/// The modern look draws a sphere as a round disc at the page's own resolution, of the radius
/// unfloored, about the middle of the parity disc's box; not `0xCF39`'s Mode 13h pixels. At a
/// radius under a pixel it is the centre pixel's inscribed disc. A world prop's sphere, drawn
/// through the world's pipeline, is the same disc.
#[test]
fn a_modern_sphere_is_a_round_disc_at_the_pages_resolution() {
    common::gpu_test(|| {
        const SCALE: i32 = 4;
        for (r, prop) in [(0u16, false), (7, false), (23, false), (23, true)] {
            let distance = distance_for(r);
            let (Some(parity), Some(modern)) = (
                draw_in(Look::Mode13h, SCALE.cast_unsigned(), distance, prop),
                draw_in(Look::Modern, SCALE.cast_unsigned(), distance, prop),
            ) else {
                return;
            };
            let drawn = sphere_pixels(&modern, SPHERE_INDEX);
            assert!(!drawn.is_empty(), "radius {r}: the sphere draws");
            assert_ne!(
                drawn,
                sphere_pixels(&parity, SPHERE_INDEX),
                "radius {r}: the modern disc is not the parity look's"
            );
            // In page pixels: the centre pixel (160, 92)'s column middle and top edge, at the
            // radius `focal · R / z`; at a radius of 0, that pixel's middle and half a pixel.
            let s = SCALE as f32;
            let (centre, radius) = if r == 0 {
                ((160.5 * s, 92.5 * s), 0.5 * s)
            } else {
                (
                    (160.5 * s, 92.0 * s),
                    focal() * f32::from(RADIUS) / distance * s,
                )
            };
            let reach = |(x, y): (i32, i32)| {
                let dx = x as f32 + 0.5 - centre.0;
                let dy = y as f32 + 0.5 - centre.1;
                (dx * dx + dy * dy).sqrt() / radius
            };
            let drawn_set: std::collections::HashSet<_> = drawn.iter().copied().collect();
            for &p in &drawn {
                assert!(
                    reach(p) <= 1.0 + 0.6 / radius,
                    "radius {r}: {p:?} outside the disc"
                );
            }
            // The disc lies within `r + 2` Mode 13h pixels of the centre pixel's corner.
            let span = (i32::from(r) + 2) * SCALE;
            let (cx, cy) = (160 * SCALE, 92 * SCALE);
            for y in cy - span..=cy + span {
                for x in cx - span..=cx + span {
                    if reach((x, y)) < 1.0 - 0.6 / radius {
                        assert!(
                            drawn_set.contains(&(x, y)),
                            "radius {r}: ({x}, {y}) not drawn"
                        );
                    }
                }
            }
        }
    });
}

/// The modern look lights a sphere's disc as a sphere, an actor's or a world prop's: under a
/// high sun its top is brighter than its bottom, where the parity look draws one flat colour.
#[test]
fn a_modern_sphere_is_lit_as_a_sphere() {
    common::gpu_test(|| {
        for prop in [false, true] {
            let distance = distance_for(23);
            let (Some(parity), Some(modern)) = (
                draw_in(Look::Mode13h, 1, distance, prop),
                draw_in(Look::Modern, 1, distance, prop),
            ) else {
                return;
            };
            // Rows 18 above and below the disc's centre, on its middle column.
            let (top, bottom) = ((160, 92 - 18), (160, 92 + 17));
            assert_eq!(
                colour(&parity, top),
                colour(&parity, bottom),
                "the parity disc is flat"
            );
            let sum = |c: [u8; 3]| c.iter().map(|&v| u32::from(v)).sum::<u32>();
            assert!(
                sum(colour(&modern, top)) > sum(colour(&modern, bottom)),
                "top {:?} not brighter than bottom {:?}",
                colour(&modern, top),
                colour(&modern, bottom)
            );
        }
    });
}

/// A sphere of a pre-shaded colour keeps it flat in the modern look, so its light is not
/// applied twice: its top and bottom are one colour.
#[test]
fn a_modern_preshaded_sphere_is_not_lit_again() {
    common::gpu_test(|| {
        let mut ir = sphere_shape(0);
        for v in &mut ir.vertices {
            v.flags |= stunt_core::contracts::VERTEX_FLAG_PRESHADED;
        }
        let film = film_with_sky(
            [0.0, 0.0, distance_for(23)],
            Vec::new(),
            PaletteControls::default().sky,
        );
        let scene = FilmScene::with_single_model(film, ir);
        let target = Offscreen::new(320, 200).with_viewport_rows(185);
        let options = RenderOptions {
            look: Look::Modern,
            ..RenderOptions::default()
        };
        let Some(mut test) = common::gpu_or_skip_offscreen(&scene, target, options) else {
            return;
        };
        let page = test.draw(&scene.frame(0.0));
        assert!(
            !sphere_pixels(&page, SPHERE_INDEX).is_empty(),
            "the sphere draws"
        );
        assert_eq!(colour(&page, (160, 92 - 18)), colour(&page, (160, 92 + 17)));
    });
}
