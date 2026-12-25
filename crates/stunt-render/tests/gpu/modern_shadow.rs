//! Pins the modern look's ground shadow: PLAYONE's shadow polygon, kept in the index, layer and
//! shape planes as the parity look draws it, darkens the colour under it by about half instead
//! of painting it black, darkens once where its polygons or two actors' shadows overlap, fades
//! to the ground over 1 to 2 Mode 13h pixels at the page sizes tested, and leaves a body over its
//! shadow, or standing on it, as it is.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

#![expect(
    clippy::indexing_slicing,
    reason = "test helpers outside #[test]: an out-of-range index is the assertion failure"
)]

use crate::common;
use crate::draw_order::{film_looking_at, push_mesh, vertex};

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, SodModelIr, SodVertex};
use stunt_core::scene::FilmScene;
use stunt_render::{LAYER_FIRST_ACTOR, Look, Offscreen, RenderOptions, RenderedPage};

/// The caster's palette index.
const CASTER_INDEX: u8 = 45;
/// The ground's palette index.
const GROUND_INDEX: u8 = 40;
/// The wheel's palette index.
const WHEEL_INDEX: u8 = 50;
/// The caster's shape id.
const CASTER: u16 = 1;
/// The ground's shape id.
const GROUND: u16 = 2;
/// The camera every test but the occlusion one looks from, at the origin.
const EYE: [f32; 3] = [0.0, 10.0, 10.0];

/// A vertex on a horizontal face at `(x, y, z)` in `index`, facing up.
fn flat(x: f32, y: f32, z: f32, index: u8) -> SodVertex {
    vertex([x, y, z], [0.0, 1.0, 0.0], index, 0)
}

/// A floor triangle per `dx` shift along `x`, each 2 m wide, wound clockwise from above.
fn caster(shifts: &[f32]) -> SodModelIr {
    let mut ir = SodModelIr::new("FLOOR");
    for &dx in shifts {
        ir.vertices.extend([
            flat(dx - 1.0, 0.0, 1.0, CASTER_INDEX),
            flat(dx + 1.0, 0.0, 1.0, CASTER_INDEX),
            flat(dx, 0.0, -1.0, CASTER_INDEX),
        ]);
        let base = u32::try_from(ir.vertices.len() - 3).unwrap();
        push_mesh(&mut ir, "FLOOR", 3, &[base, base + 2, base + 1], false);
    }
    ir
}

/// A 2 m floor triangle 0.5 m up on a wheel reaching to the ground at its front edge: a
/// vertical triangle facing `+z`, wound both ways so one face survives culling.
fn wheeled_caster() -> SodModelIr {
    let mut ir = caster(&[]);
    ir.vertices.extend([
        flat(-1.0, 0.0, 1.0, CASTER_INDEX),
        flat(1.0, 0.0, 1.0, CASTER_INDEX),
        flat(0.0, 0.0, -1.0, CASTER_INDEX),
    ]);
    push_mesh(&mut ir, "FLOOR", 3, &[0, 2, 1], false);
    ir.vertices.extend([
        vertex([-0.4, 0.0, 1.0], [0.0, 0.0, 1.0], WHEEL_INDEX, 0),
        vertex([0.4, 0.0, 1.0], [0.0, 0.0, 1.0], WHEEL_INDEX, 0),
        vertex([0.0, -0.5, 1.0], [0.0, 0.0, 1.0], WHEEL_INDEX, 0),
    ]);
    push_mesh(&mut ir, "WHEEL", 3, &[3, 4, 5, 3, 5, 4], false);
    ir
}

/// A 40 m ground square at `y = 0`, wound clockwise from above.
fn ground() -> SodModelIr {
    let s = 20.0;
    let mut ir = SodModelIr::new("GROUND");
    ir.vertices = vec![
        flat(-s, 0.0, s, GROUND_INDEX),
        flat(-s, 0.0, -s, GROUND_INDEX),
        flat(s, 0.0, -s, GROUND_INDEX),
        flat(s, 0.0, s, GROUND_INDEX),
    ];
    push_mesh(&mut ir, "GROUND", 4, &[0, 1, 2, 0, 2, 3], false);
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

/// `casters` (shape [`CASTER`] built from `shifts`), 3 m up at each `x`, over the ground, seen
/// from `eye`; the casters are actors 0 onward and the ground the last.
fn scene(shifts: &[f32], casters: &[f32], casts_shadow: bool, eye: [f32; 3]) -> FilmScene {
    let mut actors: Vec<ActorTransform> = (0u32..)
        .zip(casters)
        .map(|(id, &x)| actor(id, CASTER, [x, 3.0, 0.0], casts_shadow))
        .collect();
    let ground_id = u32::try_from(actors.len()).unwrap();
    actors.push(actor(ground_id, GROUND, [0.0, 0.0, 0.0], false));
    let film = film_looking_at(eye, [0.0, 0.0, 0.0], actors, 0x002D);
    FilmScene::new(
        film,
        HashMap::from([(CASTER, caster(shifts)), (GROUND, ground())]),
        None,
    )
}

/// `scene` drawn in `look` on a `width` x `height` page.
fn shoot(scene: &FilmScene, look: Look, width: u32, height: u32) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::new(width, height),
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// Whether pixel `n` is a caster's shadow in the plane: index 0 in one of the first `casters`
/// actor layers.
fn is_shadow(page: &RenderedPage, n: usize, casters: u32) -> bool {
    let layer = page.layers()[n];
    page.indices()[n] == 0 && (LAYER_FIRST_ACTOR..LAYER_FIRST_ACTOR + casters).contains(&layer)
}

/// The shadow pixels of `page` at least `margin` pixels from any pixel that is not shadow.
fn interior(page: &RenderedPage, casters: u32, margin: usize) -> Vec<usize> {
    let (width, height) = (page.width() as usize, page.height() as usize);
    let mut inside = Vec::new();
    for y in margin..height - margin {
        for x in margin..width - margin {
            let all = (y - margin..=y + margin).all(|v| {
                (x - margin..=x + margin).all(|u| is_shadow(page, v * width + u, casters))
            });
            if all {
                inside.push(y * width + x);
            }
        }
    }
    inside
}

fn rgb(page: &RenderedPage, n: usize) -> [f64; 3] {
    let [r, g, b, _] = page.rgba()[n * 4..n * 4 + 4] else {
        unreachable!("four bytes")
    };
    [f64::from(r), f64::from(g), f64::from(b)]
}

fn luma(page: &RenderedPage, n: usize) -> f64 {
    let [r, g, b] = rgb(page, n);
    0.299 * r + 0.587 * g + 0.114 * b
}

/// Asserts each of `pixels` in `shadowed` is half its colour in `plain`, within 3% and a level.
fn assert_half(shadowed: &RenderedPage, plain: &RenderedPage, pixels: &[usize], what: &str) {
    assert!(pixels.len() > 20, "{what}: only {} pixels", pixels.len());
    for &n in pixels {
        let (dark, light) = (rgb(shadowed, n), rgb(plain, n));
        assert!(
            light.iter().sum::<f64>() > 60.0,
            "{what}: the ground at {n} is too dark to test: {light:?}"
        );
        for (d, l) in dark.iter().zip(light) {
            assert!(
                (d - 0.5 * l).abs() <= 0.03 * l + 1.0,
                "{what}: pixel {n} is {dark:?} over {light:?}, not half"
            );
        }
    }
}

#[test]
fn a_shadow_darkens_the_ground_by_half_and_keeps_the_parity_planes() {
    common::gpu_test(|| {
        let lit = scene(&[0.0], &[0.0], true, EYE);
        let unlit = scene(&[0.0], &[0.0], false, EYE);
        let (Some(modern), Some(plain), Some(parity)) = (
            shoot(&lit, Look::Modern, 320, 240),
            shoot(&unlit, Look::Modern, 320, 240),
            shoot(&lit, Look::Mode13h, 320, 240),
        ) else {
            return;
        };
        common::assert_planes_match_off_edges(&parity, &modern);
        let inside = interior(&modern, 1, 3);
        assert_half(&modern, &plain, &inside, "one triangle");
    });
}

#[test]
fn overlapping_shadows_darken_once() {
    common::gpu_test(|| {
        // Two overlapping triangles of one caster, then two casters whose shadows overlap.
        for (shifts, casters, what) in [
            (
                &[0.0, 0.8][..],
                &[0.0][..],
                "one caster's overlapping polygons",
            ),
            (
                &[0.0][..],
                &[0.0, 1.0][..],
                "two casters' overlapping shadows",
            ),
        ] {
            let count = u32::try_from(casters.len()).unwrap();
            let (Some(modern), Some(plain)) = (
                shoot(&scene(shifts, casters, true, EYE), Look::Modern, 320, 240),
                shoot(&scene(shifts, casters, false, EYE), Look::Modern, 320, 240),
            ) else {
                return;
            };
            assert_half(&modern, &plain, &interior(&modern, count, 3), what);
        }
    });
}

#[test]
fn a_body_over_its_shadow_keeps_its_colour() {
    common::gpu_test(|| {
        // From straight above, the body 3 m nearer covers its whole shadow.
        let eye = [0.0, 12.0, 0.01];
        let (Some(lit), Some(unlit)) = (
            shoot(&scene(&[0.0], &[0.0], true, eye), Look::Modern, 320, 240),
            shoot(&scene(&[0.0], &[0.0], false, eye), Look::Modern, 320, 240),
        ) else {
            return;
        };
        assert!(
            lit.indices().contains(&CASTER_INDEX),
            "the body is on the page"
        );
        assert_eq!(
            lit.rgba(),
            unlit.rgba(),
            "the hidden shadow darkened the body"
        );
    });
}

#[test]
fn a_body_standing_on_its_shadow_keeps_its_colour() {
    common::gpu_test(|| {
        // The wheel touches the ground inside the shadow, which shows round its foot.
        let build = |casts_shadow| {
            let actors = vec![
                actor(0, CASTER, [0.0, 0.5, 0.0], casts_shadow),
                actor(1, GROUND, [0.0, 0.0, 0.0], false),
            ];
            let film = film_looking_at(EYE, [0.0, 0.0, 0.0], actors, 0x002D);
            FilmScene::new(
                film,
                HashMap::from([(CASTER, wheeled_caster()), (GROUND, ground())]),
                None,
            )
        };
        let (Some(lit), Some(unlit)) = (
            shoot(&build(true), Look::Modern, 320, 240),
            shoot(&build(false), Look::Modern, 320, 240),
        ) else {
            return;
        };
        let wheel: Vec<usize> = (0..lit.indices().len())
            .filter(|&n| lit.indices()[n] == WHEEL_INDEX)
            .collect();
        assert!(wheel.len() > 20, "only {} wheel pixels", wheel.len());
        let (w, h) = (lit.width() as usize, lit.height() as usize);
        let beside = wheel.iter().any(|&n| {
            [n - 1, n + 1, n + w, n - w]
                .iter()
                .any(|&m| m < w * h && is_shadow(&lit, m, 1))
        });
        assert!(beside, "the wheel touches no shadow");
        for n in wheel {
            assert_eq!(rgb(&lit, n), rgb(&unlit, n), "wheel pixel {n} darkened");
        }
    });
}

/// An outline of ours that the page drops, its part too wide (#3518), is no part of the body:
/// the shadow darkens every one of its own pixels beside it, on a 1280 wide page.
#[test]
fn a_dropped_outline_leaves_no_lit_fringe_in_the_shadow() {
    common::gpu_test(|| {
        let build = |casts_shadow| {
            let actors = vec![
                actor(0, CASTER, [0.0, 0.5, 0.0], casts_shadow),
                actor(1, GROUND, [0.0, 0.0, 0.0], false),
            ];
            let film = film_looking_at(EYE, [0.0, 0.0, 0.0], actors, 0x002D);
            FilmScene::new(
                film,
                HashMap::from([(CASTER, wheeled_caster()), (GROUND, ground())]),
                None,
            )
        };
        let (Some(lit), Some(unlit)) = (
            shoot(&build(true), Look::Modern, 1280, 960),
            shoot(&build(false), Look::Modern, 1280, 960),
        ) else {
            return;
        };
        let shadow: Vec<usize> = (0..lit.indices().len())
            .filter(|&n| is_shadow(&lit, n, 1))
            .collect();
        let undarkened = shadow
            .iter()
            .filter(|&&n| rgb(&lit, n) == rgb(&unlit, n))
            .count();
        assert!(shadow.len() > 1000, "only {} shadow pixels", shadow.len());
        assert!(
            undarkened < 10,
            "{undarkened} of {} shadow pixels are undarkened",
            shadow.len()
        );
        // Nor does its mask carry the soft edge past the fill: 4012 pixels darken, 4112 with
        // the dropped outline in the mask.
        let darkened = (0..lit.indices().len())
            .filter(|&n| rgb(&lit, n) != rgb(&unlit, n))
            .count();
        assert!(darkened < 4060, "{darkened} pixels darkened");
    });
}

/// The shadow's soft edge: down the centre column, across the shadow's lower edge, the colour
/// rises steadily from the shadow's to the ground's, and the rows from 10% to 90% of the change
/// span 1 to 2 Mode 13h rows, at the base page and at four times it.
#[test]
fn a_shadow_edge_is_one_to_two_mode13h_pixels_wide_at_320_and_1280_wide() {
    common::gpu_test(|| {
        let lit = scene(&[0.0], &[0.0], true, EYE);
        let unlit = scene(&[0.0], &[0.0], false, EYE);
        for (width, height) in [(320, 240), (1280, 960)] {
            let (Some(page), Some(plain)) = (
                shoot(&lit, Look::Modern, width, height),
                shoot(&unlit, Look::Modern, width, height),
            ) else {
                return;
            };
            let w = width as usize;
            let x = w / 2;
            // A Mode 13h row is 1.2 page rows at 240 rows.
            let row = f64::from(height) / 200.0;
            let edge = (0..height as usize)
                .rev()
                .find(|&y| is_shadow(&page, y * w + x, 1))
                .expect("the centre column crosses the shadow");
            let reach = 5 * height as usize / 200;
            let ratio = |y: usize| luma(&page, y * w + x) / luma(&plain, y * w + x);
            let rows: Vec<f64> = (edge - reach..=edge + reach).map(ratio).collect();
            let (dark, light) = (rows[0], rows[rows.len() - 1]);
            assert!(
                (dark - 0.5).abs() < 0.03 && (light - 1.0).abs() < 0.02,
                "{width}x{height}: {rows:?}"
            );
            let share: Vec<f64> = rows.iter().map(|r| (r - dark) / (light - dark)).collect();
            assert!(
                share.windows(2).all(|p| p[1] >= p[0] - 0.02),
                "{width}x{height}: not monotonic: {share:?}"
            );
            // The row, interpolated, where the share first reaches `level`.
            let crossing = |level: f64| {
                let i = share.iter().position(|&s| s >= level).unwrap();
                let (a, b) = (share[i - 1], share[i]);
                (i - 1) as f64 + (level - a) / (b - a)
            };
            let span = (crossing(0.9) - crossing(0.1)) / row;
            assert!(
                (1.0..=2.0).contains(&span),
                "{width}x{height}: the edge spans {span} Mode 13h rows: {share:?}"
            );
        }
    });
}
