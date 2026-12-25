//! Pins the modern look's `OP_PERFDISK` discs (#1701): an actor's disc is lit about its plane,
//! brighter turned to the sun than from it, darker over its rim band than at its centre, and
//! takes a highlight, stronger on a light hub than on a dark tyre; a disc of 8 m radius or more is
//! lit plainly, keeping its rim, and takes a cast sun shadow; a pre-shaded disc is not lit. The parity looks' discs are `disc.rs`'s.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{assert_fades, film_looking_at, push_mesh, shoot_fades, vertex};
use crate::modern_sun_shadow::{
    GROUND_INDEX, KEEP, SUN_45, assert_share, pixel, rgb, scene_over, shadow_centre, shoot,
};

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, DecodeMode, SodModelIr, VERTEX_FLAG_PRESHADED};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{OP_COLOR, OP_ID, OP_PERFDISK, OP_RETURN, OP_VECTORS, decode_sod};
use stunt_render::{Look, ModernEffects, Offscreen, RenderedPage};

/// Variable 13 for a sun nearly straight up (`CTRY.FLM`'s).
const SUN_ZENITH: u16 = 0x002D;
/// A light grey hub and a near-black tyre.
const HUB: u8 = 45;
const TYRE: u8 = 3;
/// A plane normal facing the eye on `+z` and turned toward the near-zenith sun, about the
/// half-way vector between the two, where a highlight peaks; in `.SOD` registers, whose `y`
/// runs down.
const TOWARD: [i16; 3] = [0, -7, 7];
/// [`TOWARD`] turned from the sun.
const AWAY: [i16; 3] = [0, 7, 7];
/// [`TOWARD`] in the decoded shape's axes, `y` up.
const TOWARD_UP: [f32; 3] = [
    0.0,
    std::f32::consts::FRAC_1_SQRT_2,
    std::f32::consts::FRAC_1_SQRT_2,
];

/// A shape of one disc of `radius` metres about the origin in `index`, its plane facing `axis`.
fn disc_shape(radius: u16, axis: [i16; 3], index: u8) -> SodModelIr {
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 2, 12];
    // Register 1, the centre, at the origin; register 2 opposite the facing.
    words.extend([0, 0, 0]);
    words.extend(axis.map(|a| (-a).cast_unsigned()));
    words.extend([
        OP_COLOR,
        u16::from(index),
        OP_PERFDISK,
        12,
        radius,
        24,
        OP_RETURN,
    ]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "DISC", None, DecodeMode::Strict).expect("the disc shape decodes")
}

/// A 4 m square about the origin in the `xy` plane in `index`, lit as if facing `normal`.
fn lit_square(normal: [f32; 3], index: u8) -> SodModelIr {
    let at = |x: f32, y: f32| vertex([x, y, 0.0], normal, index, 0);
    let mut ir = SodModelIr::new("SQUARE");
    ir.vertices = vec![at(-2.0, -2.0), at(-2.0, 2.0), at(2.0, 2.0), at(2.0, -2.0)];
    push_mesh(&mut ir, "SQUARE", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

/// `ir` drawn as an actor at the origin, seen from `eye` under the sun of variable 13 `sun`.
fn scene_of(ir: SodModelIr, eye: [f32; 3], sun: u16) -> FilmScene {
    let actor = ActorTransform {
        actor_id: 0,
        model_name: String::new(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0; 3],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let film = film_looking_at(eye, [0.0; 3], vec![actor], sun);
    FilmScene::new(film, HashMap::from([(1, ir)]), None)
}

/// The summed RGB where the world point `point` projects on `page`.
fn brightness(scene: &FilmScene, page: &RenderedPage, point: [f32; 3]) -> f64 {
    rgb(page, pixel(scene, page, point)).iter().sum()
}

#[test]
fn an_actor_disc_turned_to_the_sun_is_brighter() {
    common::gpu_test(|| {
        let eye = [0.0, 0.0, 10.0];
        let toward = scene_of(disc_shape(2, TOWARD, HUB), eye, SUN_ZENITH);
        let away = scene_of(disc_shape(2, AWAY, HUB), eye, SUN_ZENITH);
        let Some(lit) = shoot(&toward, Look::Modern, false) else {
            return;
        };
        let dark = shoot(&away, Look::Modern, false).expect("a GPU drew the first page");
        let (t, a) = (
            brightness(&toward, &lit, [0.0; 3]),
            brightness(&away, &dark, [0.0; 3]),
        );
        assert!(t > a + 60.0, "toward the sun {t}, away {a}");
    });
}

#[test]
fn an_actor_disc_darkens_over_its_rim_band() {
    common::gpu_test(|| {
        let scene = scene_of(disc_shape(2, [0, 0, 10], HUB), [0.0, 0.0, 10.0], SUN_ZENITH);
        let Some(page) = shoot(&scene, Look::Modern, false) else {
            return;
        };
        let centre = brightness(&scene, &page, [0.0; 3]);
        let rim = brightness(&scene, &page, [-1.95, 0.0, 0.0]);
        assert!(centre > 60.0, "the centre is too dark to test: {centre}");
        assert!(rim < 0.85 * centre, "rim {rim}, centre {centre}");
    });
}

#[test]
fn a_hub_shines_more_than_a_tyre() {
    common::gpu_test(|| {
        let eye = [0.0, 0.0, 10.0];
        let mut gains = Vec::new();
        for index in [HUB, TYRE] {
            let disc = scene_of(disc_shape(2, TOWARD, index), eye, SUN_ZENITH);
            let square = scene_of(lit_square(TOWARD_UP, index), eye, SUN_ZENITH);
            let Some(shiny) = shoot(&disc, Look::Modern, false) else {
                return;
            };
            let flat = shoot(&square, Look::Modern, false).expect("a GPU drew the first page");
            gains.push(brightness(&disc, &shiny, [0.0; 3]) - brightness(&square, &flat, [0.0; 3]));
        }
        let [hub, tyre] = gains[..] else {
            unreachable!("two gains")
        };
        assert!(tyre >= 10.0, "the tyre takes a highlight: {tyre}");
        assert!(hub > tyre + 30.0, "hub {hub}, tyre {tyre}");
    });
}

#[test]
fn a_wide_disc_keeps_its_rim_and_a_small_level_one_does_not() {
    common::gpu_test(|| {
        let eye = [0.0, 12.0, 14.0];
        for (radius, plain) in [(10u16, true), (2, false)] {
            let scene = scene_of(disc_shape(radius, [0, 10, 0], HUB), eye, SUN_45);
            let Some(page) = shoot(&scene, Look::Modern, false) else {
                return;
            };
            let centre = brightness(&scene, &page, [0.0; 3]);
            let rim = brightness(&scene, &page, [0.97 * f32::from(radius), 0.0, 0.0]);
            if plain {
                assert!(
                    rim >= 0.95 * centre,
                    "{radius} m: rim {rim}, centre {centre}"
                );
            } else {
                assert!(
                    rim < 0.85 * centre,
                    "{radius} m: rim {rim}, centre {centre}"
                );
            }
        }
    });
}

#[test]
fn a_wide_ground_disc_takes_a_cast_sun_shadow() {
    common::gpu_test(|| {
        let scene = scene_over(
            true,
            false,
            SUN_45,
            disc_shape(15, [0, 10, 0], GROUND_INDEX),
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
fn a_preshaded_disc_is_not_lit() {
    common::gpu_test(|| {
        let eye = [0.0, 0.0, 10.0];
        let preshaded = |axis| {
            let mut ir = disc_shape(2, axis, HUB);
            for v in &mut ir.vertices {
                v.flags |= VERTEX_FLAG_PRESHADED;
            }
            scene_of(ir, eye, SUN_ZENITH)
        };
        let (toward, away) = (preshaded(TOWARD), preshaded(AWAY));
        let Some(a) = shoot(&toward, Look::Modern, false) else {
            return;
        };
        let b = shoot(&away, Look::Modern, false).expect("a GPU drew the first page");
        let (t, w) = (
            brightness(&toward, &a, [0.0; 3]),
            brightness(&away, &b, [0.0; 3]),
        );
        assert!((t - w).abs() <= 3.0, "turned toward the sun {t}, away {w}");
    });
}

#[test]
fn a_films_brightness_fades_a_discs_shine() {
    common::gpu_test(|| {
        let eye = [0.0, 0.0, 10.0];
        let disc = scene_of(disc_shape(2, TOWARD, HUB), eye, SUN_ZENITH);
        let square = scene_of(lit_square(TOWARD_UP, HUB), eye, SUN_ZENITH);
        let shot = |scene| shoot_fades(scene, Offscreen::default(), ModernEffects::default(), None);
        let (Some(shiny), Some(flat)) = (shot(&disc), shot(&square)) else {
            return;
        };
        #[expect(clippy::cast_possible_truncation, reason = "a sum of three bytes")]
        let gain = |i: usize| {
            (brightness(&disc, &shiny[i], [0.0; 3]) - brightness(&square, &flat[i], [0.0; 3]))
                as i32
        };
        assert_fades("disc shine", [0, 1, 2].map(gain));
    });
}
