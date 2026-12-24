//! Pins the modern look's light on level ground, a wall turned from the sun and a culled slab,
//! and its sun-cast shadows (`--sun-shadows`): a slab 3 m up casts onto the
//! ground where the film's sun puts its shadow, darkening it to 0.6 of its colour and leaving
//! the sunlit ground as it is, a pre-shaded ground as well as a lit one; a near-zenith sun casts nothing beside the slab; a lone ground
//! shadows nothing (no acne); an actor's flat PLAYONE shadow, kept in the planes, darkens
//! nothing; and under a sun too low to cast the page is the one without the flag.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

#![expect(
    clippy::indexing_slicing,
    reason = "test helpers outside #[test]: an out-of-range index is the assertion failure"
)]

use crate::common;
use crate::draw_order::{film_looking_at, push_mesh, vertex};
use crate::scene_renderer::world_of;

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, SodModelIr, SodVertex, VERTEX_FLAG_PRESHADED};
use stunt_core::scene::FilmScene;
use stunt_core::sod::ShadeLight;
use stunt_render::{CameraController, Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

/// The slab's palette index.
const SLAB_INDEX: u8 = 45;
/// The ground's palette index.
pub(crate) const GROUND_INDEX: u8 = 40;
/// The slab's shape id.
const SLAB: u16 = 1;
/// The ground's shape id.
const GROUND: u16 = 2;
/// The slab's height above the ground in metres.
const HEIGHT: f32 = 3.0;
/// Where the camera stands, looking at the origin.
const EYE: [f32; 3] = [0.0, 12.0, 14.0];
/// Variable 13 for a sun 45 degrees up.
pub(crate) const SUN_45: u16 = 0x2000;
/// Variable 13 for `CTRY.FLM`'s sun, 89.8 degrees up.
const SUN_ZENITH: u16 = 0x002D;
/// The share of its colour the ground keeps in a full sun shadow (`SunShadows::KEEP`).
pub(crate) const KEEP: f64 = 0.6;

/// A vertex on a horizontal face at `(x, y, z)` in `index`, facing up, pre-shaded when
/// `preshaded`.
fn flat(x: f32, y: f32, z: f32, index: u8, preshaded: bool) -> SodVertex {
    let mut v = vertex([x, y, z], [0.0, 1.0, 0.0], index, 0);
    if preshaded {
        v.flags = VERTEX_FLAG_PRESHADED;
    }
    v
}

/// A horizontal square `half` metres either side of its origin in `index`, wound clockwise from
/// above, pre-shaded when `preshaded`.
fn square(name: &str, half: f32, index: u8, preshaded: bool) -> SodModelIr {
    let mut ir = SodModelIr::new(name);
    ir.vertices = vec![
        flat(-half, 0.0, half, index, preshaded),
        flat(-half, 0.0, -half, index, preshaded),
        flat(half, 0.0, -half, index, preshaded),
        flat(half, 0.0, half, index, preshaded),
    ];
    push_mesh(&mut ir, name, 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

/// A pre-shaded ground `half` metres either side of its origin in `index`, two polygons meeting along `x = seam`, so the seam's outline lies across the ground.
fn seamed_ground(half: f32, index: u8, seam: f32) -> SodModelIr {
    let mut ir = SodModelIr::new("GROUND");
    for [left, right] in [[-half, seam], [seam, half]] {
        ir.vertices.extend([
            flat(left, 0.0, half, index, true),
            flat(left, 0.0, -half, index, true),
            flat(right, 0.0, -half, index, true),
            flat(right, 0.0, half, index, true),
        ]);
        let first = u32::try_from(ir.vertices.len() - 4).unwrap_or(0);
        let quad = [0, 1, 2, 0, 2, 3].map(|i| first + i);
        push_mesh(&mut ir, "GROUND", 4, &quad, false);
    }
    ir
}

/// An actor drawing `shape_id` at `position`.
fn actor(id: u32, shape_id: u16, position: [f32; 3], casts_shadow: bool) -> ActorTransform {
    ActorTransform {
        actor_id: id,
        model_name: String::new(),
        shape_id,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: position,
        state_mask: 0,
        casts_shadow,
        view: false,
        joint_angles_bam: Vec::new(),
    }
}

/// A 3 m slab [`HEIGHT`] up over the origin, when `slab`, over a 40 m ground, under the sun of
/// variable 13 `sun`; the slab casts PLAYONE's flat shadow when `flat_shadow`.
pub(crate) fn scene(slab: bool, flat_shadow: bool, sun: u16) -> FilmScene {
    scene_on(slab, flat_shadow, sun, false)
}

/// [`scene`], its ground pre-shaded when `preshaded`.
fn scene_on(slab: bool, flat_shadow: bool, sun: u16, preshaded: bool) -> FilmScene {
    scene_over(
        slab,
        flat_shadow,
        sun,
        square("GROUND", 20.0, GROUND_INDEX, preshaded),
    )
}

/// [`scene`] over `ground`.
pub(crate) fn scene_over(slab: bool, flat_shadow: bool, sun: u16, ground: SodModelIr) -> FilmScene {
    let mut actors = vec![actor(0, GROUND, [0.0; 3], false)];
    if slab {
        actors.push(actor(1, SLAB, [0.0, HEIGHT, 0.0], flat_shadow));
    }
    let film = film_looking_at(EYE, [0.0; 3], actors, sun);
    FilmScene::new(
        film,
        HashMap::from([
            (SLAB, square("SLAB", 1.5, SLAB_INDEX, false)),
            (GROUND, ground),
        ]),
        None,
    )
}

/// `scene` drawn in `look` on a 320x240 page, with sun shadows when `sun_shadows`.
pub(crate) fn shoot(scene: &FilmScene, look: Look, sun_shadows: bool) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::new(320, 240),
        RenderOptions {
            look,
            effects: ModernEffects {
                sun_shadows,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The pixel index where the world point `point` projects on `page`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a point on a 320x240 page"
)]
pub(crate) fn pixel(scene: &FilmScene, page: &RenderedPage, point: [f32; 3]) -> usize {
    let mut controller = CameraController::default();
    controller.set_authored_transform(scene.frame(0.0).view);
    let ndc = controller
        .world_view_proj()
        .project_point3(glam::Vec3::from_array(point));
    let (width, height) = (page.width() as f32, page.height() as f32);
    let col = (f32::midpoint(ndc.x, 1.0) * width) as usize;
    let row = ((1.0 - ndc.y) * 0.5 * height) as usize;
    row * page.width() as usize + col
}

/// The ground point at the middle of the slab's shadow under the sun of variable 13 `sun`.
pub(crate) fn shadow_centre(sun: u16) -> [f32; 3] {
    let [x, y, z] = ShadeLight::world(sun).sun_direction();
    let along = HEIGHT / y;
    [-x * along, 0.0, -z * along]
}

/// The RGB of pixel `n` of `page`.
pub(crate) fn rgb(page: &RenderedPage, n: usize) -> [f64; 3] {
    let [r, g, b, _] = page.rgba()[n * 4..n * 4 + 4] else {
        unreachable!("four bytes")
    };
    [f64::from(r), f64::from(g), f64::from(b)]
}

/// Asserts pixel `n` of `page` is `share` of its colour in `plain`, within 3% and a level.
pub(crate) fn assert_share(
    page: &RenderedPage,
    plain: &RenderedPage,
    n: usize,
    share: f64,
    what: &str,
) {
    let (got, full) = (rgb(page, n), rgb(plain, n));
    assert!(
        full.iter().sum::<f64>() > 60.0,
        "{what}: the ground at {n} is too dark to test: {full:?}"
    );
    for (g, f) in got.iter().zip(full) {
        assert!(
            (g - share * f).abs() <= 0.03 * f + 1.0,
            "{what}: pixel {n} is {got:?} over {full:?}, not {share} of it"
        );
    }
}

#[test]
fn a_slab_shadows_the_ground_where_the_sun_puts_it() {
    common::gpu_test(|| {
        let scene = scene(true, false, SUN_45);
        let (Some(on), Some(off)) = (
            shoot(&scene, Look::Modern, true),
            shoot(&scene, Look::Modern, false),
        ) else {
            return;
        };
        let [x, _, z] = shadow_centre(SUN_45);
        assert!(
            x.hypot(z) > 2.5,
            "the shadow lies beside the slab: {x}, {z}"
        );
        let shadowed = pixel(&scene, &on, [x, 0.0, z]);
        assert_share(&on, &off, shadowed, KEEP, "under the slab's sun shadow");
        let sunlit = pixel(&scene, &on, [-x, 0.0, -z]);
        assert_share(&on, &off, sunlit, 1.0, "on the sunlit side");
    });
}

#[test]
fn a_slab_shadows_a_preshaded_ground_too() {
    common::gpu_test(|| {
        let mut relit = square("GROUND", 20.0, GROUND_INDEX, true);
        for v in &mut relit.vertices {
            v.set_ramp([GROUND_INDEX, GROUND_INDEX + 15]);
        }
        for scene in [
            scene_on(true, false, SUN_45, true),
            scene_over(true, false, SUN_45, relit),
        ] {
            let (Some(on), Some(off)) = (
                shoot(&scene, Look::Modern, true),
                shoot(&scene, Look::Modern, false),
            ) else {
                return;
            };
            let [x, _, z] = shadow_centre(SUN_45);
            let shadowed = pixel(&scene, &on, [x, 0.0, z]);
            assert_share(&on, &off, shadowed, KEEP, "under the slab's sun shadow");
            let sunlit = pixel(&scene, &on, [-x, 0.0, -z]);
            assert_share(&on, &off, sunlit, 1.0, "on the sunlit side");
        }
    });
}

#[test]
fn a_preshaded_seam_in_the_shadow_is_shadowed_too() {
    common::gpu_test(|| {
        let [x, _, z] = shadow_centre(SUN_45);
        let seamed = scene_over(true, false, SUN_45, seamed_ground(20.0, GROUND_INDEX, x));
        let (Some(on), Some(off)) = (
            shoot(&seamed, Look::Modern, true),
            shoot(&seamed, Look::Modern, false),
        ) else {
            return;
        };
        let centre = pixel(&seamed, &on, [x, 0.0, z]);
        let width = on.width() as usize;
        let (row, col) = (centre / width, centre % width);
        let mut checked = 0;
        for r in row - 6..=row + 6 {
            for c in col - 6..=col + 6 {
                let n = r * width + c;
                if on.indices()[n] == GROUND_INDEX {
                    assert_share(&on, &off, n, KEEP, "on the seam under the slab's shadow");
                    checked += 1;
                }
            }
        }
        assert!(
            checked > 100,
            "{checked} ground pixels round the shadow's centre"
        );
    });
}

#[test]
fn a_slab_shadows_a_preshaded_world_ground() {
    common::gpu_test(|| {
        let film = film_looking_at(
            EYE,
            [0.0; 3],
            vec![actor(1, SLAB, [0.0, HEIGHT, 0.0], false)],
            SUN_45,
        );
        let scene = FilmScene::new(
            film,
            HashMap::from([(SLAB, square("SLAB", 1.5, SLAB_INDEX, false))]),
            Some(world_of(square("GROUND", 20.0, GROUND_INDEX, true))),
        );
        let (Some(on), Some(off)) = (
            shoot(&scene, Look::Modern, true),
            shoot(&scene, Look::Modern, false),
        ) else {
            return;
        };
        let [x, _, z] = shadow_centre(SUN_45);
        let shadowed = pixel(&scene, &on, [x, 0.0, z]);
        assert_share(&on, &off, shadowed, KEEP, "under the slab's sun shadow");
        let sunlit = pixel(&scene, &on, [-x, 0.0, -z]);
        assert_share(&on, &off, sunlit, 1.0, "on the sunlit side");
    });
}

#[test]
fn a_zenith_sun_shadows_nothing_beside_the_slab() {
    common::gpu_test(|| {
        let scene = scene(true, false, SUN_ZENITH);
        let (Some(on), Some(off)) = (
            shoot(&scene, Look::Modern, true),
            shoot(&scene, Look::Modern, false),
        ) else {
            return;
        };
        let [x, _, z] = shadow_centre(SUN_45);
        let beside = pixel(&scene, &on, [x, 0.0, z]);
        assert_share(&on, &off, beside, 1.0, "where a 45 degree sun would shadow");
    });
}

/// An actor left out for the eye in its `hide_inside` box casts no sun shadow either.
#[test]
fn an_actor_left_out_for_the_eye_inside_casts_no_sun_shadow() {
    common::gpu_test(|| {
        let mut slab = square("SLAB", 1.5, SLAB_INDEX, false);
        slab.hide_inside = Some([[-20.0; 3], [20.0; 3]]);
        let film = film_looking_at(
            EYE,
            [0.0; 3],
            vec![
                actor(0, GROUND, [0.0; 3], false),
                actor(1, SLAB, [0.0, HEIGHT, 0.0], false),
            ],
            SUN_45,
        );
        let ground = square("GROUND", 20.0, GROUND_INDEX, false);
        let hidden = FilmScene::new(film, HashMap::from([(SLAB, slab), (GROUND, ground)]), None);
        let (Some(on), Some(without)) = (
            shoot(&hidden, Look::Modern, true),
            shoot(&scene(false, false, SUN_45), Look::Modern, true),
        ) else {
            return;
        };
        let [x, _, z] = shadow_centre(SUN_45);
        let shadowed = pixel(&hidden, &on, [x, 0.0, z]);
        assert_share(&on, &without, shadowed, 1.0, "where the slab would shadow");
    });
}

#[test]
fn a_lone_ground_shadows_nothing() {
    common::gpu_test(|| {
        for preshaded in [false, true] {
            lone_ground(preshaded);
        }
    });
}

/// Asserts a lone ground, pre-shaded when `preshaded`, is the same with sun shadows on.
fn lone_ground(preshaded: bool) {
    let scene = scene_on(false, false, SUN_45, preshaded);
    let (Some(on), Some(off)) = (
        shoot(&scene, Look::Modern, true),
        shoot(&scene, Look::Modern, false),
    ) else {
        return;
    };
    let ground: Vec<usize> = (0..on.indices().len())
        .filter(|&n| on.indices()[n] == GROUND_INDEX)
        .collect();
    assert!(
        ground.len() > 1000,
        "the ground covers {} pixels",
        ground.len()
    );
    for n in ground {
        assert_share(&on, &off, n, 1.0, "a lone ground");
    }
}

#[test]
fn the_flat_shadow_stays_in_the_planes_and_darkens_nothing() {
    common::gpu_test(|| {
        let flat = scene(true, true, SUN_45);
        let none = scene(true, false, SUN_45);
        let (Some(on), Some(plain), Some(parity)) = (
            shoot(&flat, Look::Modern, true),
            shoot(&none, Look::Modern, true),
            shoot(&flat, Look::Mode13h, false),
        ) else {
            return;
        };
        common::assert_planes_match_off_edges(&parity, &on);
        // On PLAYONE's shadow straight under the slab, clear of the sun shadow.
        let under = pixel(&flat, &on, [0.8, 0.0, 0.8]);
        assert_eq!(
            on.indices()[under],
            0,
            "PLAYONE's shadow is in the index plane"
        );
        assert_share(&on, &plain, under, 1.0, "on PLAYONE's flat shadow");
    });
}

#[test]
fn a_sun_too_low_to_cast_leaves_the_flat_shadow() {
    common::gpu_test(|| {
        // About 1.4 degrees up, below the lowest sun the maps cast from.
        let scene = scene(true, true, 0x3F00);
        let (Some(on), Some(off)) = (
            shoot(&scene, Look::Modern, true),
            shoot(&scene, Look::Modern, false),
        ) else {
            return;
        };
        assert!(
            on.rgba() == off.rgba(),
            "the page with --sun-shadows differs under a sun too low to cast"
        );
    });
}

/// Variable 13 for the afternoon's sun, 40 degrees up (`SunPreset::Afternoon`).
const SUN_40: u16 = 0xDC72;

#[test]
fn level_ground_under_the_films_sun_draws_its_palette_colour() {
    common::gpu_test(|| {
        for sun in [SUN_ZENITH, 0xF02D] {
            // A pre-shaded ground takes no light: it shows the palette colour itself.
            let (lit, palette) = (
                scene_on(false, false, sun, false),
                scene_on(false, false, sun, true),
            );
            let (Some(page), Some(flat)) = (
                shoot(&lit, Look::Modern, false),
                shoot(&palette, Look::Modern, false),
            ) else {
                return;
            };
            let n = pixel(&lit, &page, [0.0; 3]);
            let (got, want) = (rgb(&page, n), rgb(&flat, n));
            for (g, w) in got.iter().zip(want) {
                assert!((g - w).abs() <= 1.0, "{sun:#06x}: {got:?} for {want:?}");
            }
        }
    });
}

#[test]
fn a_wall_turned_from_the_sun_is_no_darker_under_the_sun_maps() {
    common::gpu_test(|| {
        // An upright square facing away from the sun's bearing, and the camera on that side.
        let [x, _, z] = ShadeLight::world(SUN_45).sun_direction();
        let [nx, nz] = [-x / x.hypot(z), -z / x.hypot(z)];
        let [ax, az] = [nz, -nx];
        let at = |along: f32, up: f32| {
            vertex([ax * along, up, az * along], [nx, 0.0, nz], GROUND_INDEX, 0)
        };
        let mut wall = SodModelIr::new("WALL");
        wall.vertices = vec![at(-3.0, -3.0), at(-3.0, 3.0), at(3.0, 3.0), at(3.0, -3.0)];
        push_mesh(&mut wall, "WALL", 4, &[0, 1, 2, 0, 2, 3], true);
        let film = film_looking_at(
            [10.0 * nx, 0.0, 10.0 * nz],
            [0.0; 3],
            vec![actor(0, GROUND, [0.0; 3], false)],
            SUN_45,
        );
        let scene = FilmScene::new(film, HashMap::from([(GROUND, wall)]), None);
        let (Some(on), Some(off)) = (
            shoot(&scene, Look::Modern, true),
            shoot(&scene, Look::Modern, false),
        ) else {
            return;
        };
        let n = pixel(&scene, &on, [0.0; 3]);
        assert_share(&on, &off, n, 1.0, "a wall turned from the sun");
    });
}

#[test]
fn a_culled_face_close_above_does_not_shadow_the_face_below_it() {
    common::gpu_test(|| {
        // A wing: the face drawn at the ground, and 8 cm above it one that faces down, which the
        // view culls and the sun maps still hold.
        let mut wing = square("GROUND", 20.0, GROUND_INDEX, false);
        let first = u32::try_from(wing.vertices.len()).unwrap_or(0);
        for [x, z] in [[-20.0, 20.0], [-20.0, -20.0], [20.0, -20.0], [20.0, 20.0]] {
            wing.vertices
                .push(vertex([x, 0.08, z], [0.0, -1.0, 0.0], SLAB_INDEX, 0));
        }
        let upper = [0, 2, 1, 0, 3, 2].map(|i| first + i);
        push_mesh(&mut wing, "UPPER", 4, &upper, false);
        let scene = scene_over(false, false, SUN_40, wing);
        let (Some(on), Some(off)) = (
            shoot(&scene, Look::Modern, true),
            shoot(&scene, Look::Modern, false),
        ) else {
            return;
        };
        for point in [[0.0; 3], [1.0, 0.0, 1.0], [-2.0, 0.0, -1.0]] {
            let n = pixel(&scene, &on, point);
            assert_share(&on, &off, n, 1.0, "under the culled face");
        }
    });
}
