//! Verifies that an `OP_SPHERE` covers the pixels `0x9DB5` draws: `0xCF39`'s disc of radius
//! `trunc(focal · R / z)` about the centre's truncated pixel, rows `cy - r` to `cy + r - 1` and
//! row `i` from the centre spanning `round(sqrt(r² - i²))` either side, or the centre pixel alone
//! at a radius of 0; nothing when the centre is 256 or more pixels off the projection centre; and
//! in a shadow, the disc in index 0 for a radius of 1 or more and nothing at 0
//! (`research/playone-exe/sod-vm-screen-shapes.md#op_sphere-the-screen-disc`). The viewer-only
//! modern look draws it instead as a round disc at the page's resolution, lit as a sphere and
//! darkened toward its limb, and under `--sun-shadows` shadowed point by point.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_looking_at, film_with_sky, push_mesh, vertex};
use crate::modern_sun_shadow::{pixel, rgb, shoot};

use std::collections::HashMap;

use stunt_core::contracts::{
    ActorTransform, CameraTransform, DecodeMode, PaletteControls, SodModelIr,
};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{OP_COLOR, OP_ID, OP_RETURN, OP_SPHERE, OP_VECTORS, ShadeLight, decode_sod};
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
    draw_on(x, eye, Look::Mode13h, 320)
}

/// [`draw_from`] in `look`, on a page `width` pixels wide.
fn draw_on(x: i16, eye: [f32; 3], look: Look, width: u32) -> Option<RenderedPage> {
    let camera = CameraTransform {
        eye,
        target: [0.0, 0.0, 0.0],
        fov_degrees: 45.0,
        roll_radians: 0.0,
        cut_from_previous: false,
        ..Default::default()
    };
    let scene = FilmScene::with_single_model(common::still_timeline(camera), sphere_shape(x));
    let target = Offscreen::new(width, 200).with_viewport_rows(185);
    let options = RenderOptions {
        look,
        ..RenderOptions::default()
    };
    let mut test = common::gpu_or_skip_offscreen(&scene, target, options)?;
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
        // At 20 m the 10 m sphere is 120 px in radius; its centre 21 m to the side lies 253 px
        // right of the projection centre and 22 m 265 px: both discs reach the view's right
        // edge at column 319.
        let distance = 20.0;
        let near = (21.0 * focal() / distance).trunc();
        let far = (22.0 * focal() / distance).trunc();
        assert!(near < 256.0 && far >= 256.0, "{near} {far}");
        for look in [Look::Mode13h, Look::Modern] {
            let at = |x| draw_on(x, [0.0, 0.0, distance], look, 320);
            let Some(inside) = at(21) else {
                return;
            };
            assert!(
                !sphere_pixels(&inside, SPHERE_INDEX).is_empty(),
                "{look:?}: a sphere {near} px off centre draws"
            );
            let Some(outside) = at(22) else {
                return;
            };
            assert!(
                sphere_pixels(&outside, SPHERE_INDEX).is_empty(),
                "{look:?}: a sphere {far} px off centre draws nothing"
            );
        }
    });
}

/// A wide modern page raises the limit with the view, so a sphere on screen is not dropped: on a
/// 2.4:1 page, 288 raster pixels either side of the centre, one centred 271 px right draws.
#[test]
fn a_wide_modern_view_keeps_a_sphere_on_screen_past_256_pixels() {
    common::gpu_test(|| {
        let distance = 24.0;
        let off = (27.0 * focal() / distance).trunc();
        assert!(off > 256.0 && off < 288.0, "{off}");
        let Some(page) = draw_on(27, [0.0, 0.0, distance], Look::Modern, 480) else {
            return;
        };
        assert!(
            !sphere_pixels(&page, SPHERE_INDEX).is_empty(),
            "a sphere {off} px off centre draws"
        );
    });
}

/// A sphere actor 30 m up casting a shadow on the ground below it, seen in `look` from `scale`
/// times `(0, 25, 60)`, so the shadow lies below the sphere on screen, clear of it at `scale` 1.
fn shadow_page(scale: f32, look: Look) -> Option<RenderedPage> {
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "SPHERE".to_string(),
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
    let scene = FilmScene::new(film, HashMap::from([(1, sphere_shape(0))]), None);
    let options = RenderOptions {
        look,
        ..RenderOptions::default()
    };
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(320, 200).with_viewport_rows(185),
        options,
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The pixels of `page` an actor drew in palette index 0, its shadow, sorted.
fn shadow_pixels(page: &RenderedPage) -> Vec<(i32, i32)> {
    let width = page.width() as usize;
    let mut pixels: Vec<_> = page
        .layers()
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
        .collect();
    pixels.sort_unstable();
    pixels
}

/// The parity look's shadow disc has twice the sphere's radius, `PLAYONE`'s shadow draw halving
/// the distance and not the radius; the modern look's keeps the true size.
#[test]
fn a_sphere_casts_a_shadow_disc_unless_its_radius_is_0() {
    common::gpu_test(|| {
        // The shadow's centre is the origin, the camera's target, 65 m away: the 10 m sphere's
        // disc there has radius trunc(focal · 10 / 65) = 37, doubled trunc(focal · 20 / 65).
        let Some(near) = shadow_page(1.0, Look::Mode13h) else {
            return;
        };
        assert!(
            !sphere_pixels(&near, SPHERE_INDEX).is_empty(),
            "the sphere draws"
        );
        assert_eq!(shadow_pixels(&near), reference(160, 92, 74));
        let Some(modern) = shadow_page(1.0, Look::Modern) else {
            return;
        };
        let rows: Vec<i32> = shadow_pixels(&modern).iter().map(|p| p.1).collect();
        let height = rows.iter().max().unwrap() - rows.iter().min().unwrap() + 1;
        assert!((73..=76).contains(&height), "true size: {height}");
        // From about 13 km the 10 m sphere and its shadow are under a pixel: the sphere plots
        // its centre pixel and the shadow draws nothing.
        let Some(far) = shadow_page(200.0, Look::Mode13h) else {
            return;
        };
        assert_eq!(
            sphere_pixels(&far, SPHERE_INDEX).len(),
            1,
            "the sphere plots one pixel"
        );
        assert!(
            shadow_pixels(&far).is_empty(),
            "the shadow of a dot draws nothing"
        );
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
/// unfloored, about the centre's true projection; not `0xCF39`'s Mode 13h pixels about its
/// truncated one. At a radius under a pixel it is a disc a Mode 13h pixel across. A world prop's
/// sphere, drawn through the world's pipeline, is the same disc.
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
            // In page pixels: the view's middle (160, 92.5), where the centre projects, at the
            // radius `focal · R / z`; at a radius of 0, half a Mode 13h pixel.
            let s = SCALE as f32;
            let centre = (160.0 * s, 92.5 * s);
            let radius = if r == 0 {
                0.5 * s
            } else {
                focal() * f32::from(RADIUS) / distance * s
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

/// The modern look darkens a lit sphere toward its limb: on the row through its centre, the
/// points 0.9 of its radius either side are darker than the centre, an actor's or a world prop's.
#[test]
fn a_modern_sphere_darkens_toward_its_limb() {
    common::gpu_test(|| {
        const SCALE: i32 = 4;
        for prop in [false, true] {
            let Some(modern) = draw_in(Look::Modern, SCALE.cast_unsigned(), distance_for(23), prop)
            else {
                return;
            };
            // In page pixels: the centre at (160, 92.5) Mode 13h pixels, and 0.9 of the radius
            // of 23.5, truncated.
            let (cx, cy) = (160 * SCALE, 92 * SCALE + SCALE / 2);
            let reach = 9 * 47 * SCALE / 20;
            let sum = |c: [u8; 3]| c.iter().map(|&v| u32::from(v)).sum::<u32>();
            let centre = colour(&modern, (cx, cy));
            for x in [cx - reach, cx + reach] {
                assert!(
                    sum(colour(&modern, (x, cy))) < sum(centre),
                    "prop {prop}: ({x}, {cy}) {:?} not darker than the centre {centre:?}",
                    colour(&modern, (x, cy))
                );
            }
        }
    });
}

/// Variable 13 for a sun 45 degrees up.
const SUN_45: u16 = 0x2000;
/// The shading slab's height in metres.
const SLAB_HEIGHT: f32 = 30.0;

/// The sphere at the origin under the sun of [`SUN_45`], seen level from 60 m on the sun's
/// heading, and a slab [`SLAB_HEIGHT`] up whose edge lies in the vertical plane
/// through the centre that holds the sun, reaching 20 m to the view's right: its sun shadow
/// covers the sphere's right half. Also the view's unit right axis.
fn half_shaded() -> (FilmScene, glam::Vec3) {
    let sun = glam::Vec3::from_array(ShadeLight::world(SUN_45).sun_direction());
    let heading = glam::Vec3::new(sun.x, 0.0, sun.z).normalize();
    let right = (-heading).cross(glam::Vec3::Y);
    // Where a sun ray from height `y`, `v` metres along the heading, meets the slab's height.
    let reach = glam::Vec2::new(sun.x, sun.z).length() / sun.y;
    let along = |v: f32, y: f32| v + (SLAB_HEIGHT - y) * reach;
    let r = f32::from(RADIUS);
    let (near, far) = (along(-r, r) - 2.0, along(r, -r) + 2.0);
    let at = |side: f32, v: f32| {
        let p = right * side + heading * v + glam::Vec3::Y * SLAB_HEIGHT;
        vertex(p.to_array(), [0.0, 1.0, 0.0], SPHERE_INDEX + 1, 0)
    };
    let sphere = ActorTransform {
        actor_id: 0,
        model_name: "SPHERE".to_string(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0; 3],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let mut slab_ir = SodModelIr::new("SLAB");
    slab_ir.vertices = vec![at(0.0, near), at(20.0, near), at(20.0, far), at(0.0, far)];
    // Both windings, so the sun's depth pass draws it whichever way it culls.
    push_mesh(
        &mut slab_ir,
        "SLAB",
        4,
        &[0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2],
        false,
    );
    let slab = ActorTransform {
        actor_id: 1,
        shape_id: 2,
        model_name: "SLAB".to_string(),
        ..sphere.clone()
    };
    let actors = vec![sphere, slab];
    let film = film_looking_at((heading * 60.0).to_array(), [0.0; 3], actors, SUN_45);
    let scene = FilmScene::new(
        film,
        HashMap::from([(1, sphere_shape(0)), (2, slab_ir)]),
        None,
    );
    (scene, right)
}

/// Under `--sun-shadows` each fragment of a modern sphere tests the point it shows on the
/// sphere, not the centre: a slab shading the sphere's right half darkens that half and leaves
/// the left as it is without sun shadows.
#[test]
fn a_sun_shadow_edge_crosses_a_modern_sphere() {
    common::gpu_test(|| {
        let (scene, right) = half_shaded();
        let (Some(shadowed), Some(plain)) = (
            shoot(&scene, Look::Modern, true),
            shoot(&scene, Look::Modern, false),
        ) else {
            return;
        };
        let side = right * (0.6 * f32::from(RADIUS));
        let (left, right) = (
            pixel(&scene, &plain, (-side).to_array()),
            pixel(&scene, &plain, side.to_array()),
        );
        let sum = |c: [f64; 3]| c.iter().sum::<f64>();
        let lit = sum(rgb(&plain, left));
        assert!(lit > 60.0, "the sphere's left is too dark to test: {lit}");
        assert!(
            (sum(rgb(&shadowed, left)) - lit).abs() <= 0.03 * lit + 3.0,
            "the left half darkens: {:?} over {:?}",
            rgb(&shadowed, left),
            rgb(&plain, left)
        );
        assert!(
            sum(rgb(&shadowed, right)) < 0.8 * sum(rgb(&plain, right)),
            "the right half keeps its sun: {:?} over {:?}",
            rgb(&shadowed, right),
            rgb(&plain, right)
        );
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
