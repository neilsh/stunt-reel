//! Pins the modern look's ambient occlusion (`--ambient-occlusion`): the foot of a wall on level
//! ground darkens while the wall's top, the open ground and the sky do not; a lone plane, a
//! pre-shaded corner (which takes no sky fill), a slab high over the ground and a thin raised
//! strip are left as they are; the other looks ignore it; and a tick draws the same page every
//! time.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common::{self, RecordingSink};
use crate::draw_order::{film_looking_at, push_mesh, vertex};
use crate::inset::assert_same_page;
use crate::modern_sun_shadow::{pixel, rgb};

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, SodModelIr, VERTEX_FLAG_PRESHADED};
use stunt_core::scene::FilmScene;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

const INDEX: u8 = 40;
const GROUND: u16 = 1;
const PROP: u16 = 2;
/// Variable 13 for a sun 45 degrees up.
const SUN: u16 = 0x2000;
/// The wall's height in metres.
const WALL: f32 = 4.0;

/// A quad of `corners`, wound clockwise seen against `normal`, pre-shaded when `preshaded`.
fn quad(corners: [[f32; 3]; 4], normal: [f32; 3], preshaded: bool) -> SodModelIr {
    let mut ir = SodModelIr::new("QUAD");
    ir.vertices = corners
        .iter()
        .map(|&at| {
            let mut v = vertex(at, normal, INDEX, 0);
            if preshaded {
                v.flags = VERTEX_FLAG_PRESHADED;
            }
            v
        })
        .collect();
    push_mesh(&mut ir, "QUAD", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

/// A level square `half` metres either side of the origin.
fn level(half: f32, preshaded: bool) -> SodModelIr {
    quad(
        [
            [-half, 0.0, half],
            [-half, 0.0, -half],
            [half, 0.0, -half],
            [half, 0.0, half],
        ],
        [0.0, 1.0, 0.0],
        preshaded,
    )
}

/// A wall 8 m wide and [`WALL`] high in the plane `z = 0`, facing `+z`.
fn wall(preshaded: bool) -> SodModelIr {
    quad(
        [
            [-4.0, 0.0, 0.0],
            [-4.0, WALL, 0.0],
            [4.0, WALL, 0.0],
            [4.0, 0.0, 0.0],
        ],
        [0.0, 0.0, 1.0],
        preshaded,
    )
}

/// A 40 m ground, with `prop` at `at` over it, seen from `eye` looking at the origin.
fn scene(prop: Option<(SodModelIr, [f32; 3])>, preshaded: bool, eye: [f32; 3]) -> FilmScene {
    scene_under(SUN, prop, preshaded, eye)
}

/// [`scene`] under the sun of variable 13 `sun`.
fn scene_under(
    sun: u16,
    prop: Option<(SodModelIr, [f32; 3])>,
    preshaded: bool,
    eye: [f32; 3],
) -> FilmScene {
    let actor = |id, shape_id, position_meters| ActorTransform {
        actor_id: id,
        model_name: String::new(),
        shape_id,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters,
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let mut actors = vec![actor(0, GROUND, [0.0; 3])];
    let mut shapes = HashMap::from([(GROUND, level(20.0, preshaded))]);
    if let Some((ir, at)) = prop {
        actors.push(actor(1, PROP, at));
        shapes.insert(PROP, ir);
    }
    FilmScene::new(film_looking_at(eye, [0.0; 3], actors, sun), shapes, None)
}

/// `scene` drawn twice in `look` on a 320x240 page, the pages asserted equal.
pub(crate) fn shoot(
    scene: &FilmScene,
    look: Look,
    ambient_occlusion: bool,
) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::new(320, 240),
        RenderOptions {
            look,
            effects: ModernEffects {
                ambient_occlusion,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        },
    )?;
    let first = test.draw(&scene.frame(0.0));
    let mut elsewhere = scene.frame(0.0);
    elsewhere.view.eye[0] += 3.0;
    let _between = test.draw(&elsewhere);
    let again = test.draw(&scene.frame(0.0));
    assert!(first.rgba() == again.rgba(), "a tick draws one page");
    Some(first)
}

/// `scene` in the modern look with occlusion and without.
fn pair(scene: &FilmScene) -> Option<(RenderedPage, RenderedPage)> {
    Some((
        shoot(scene, Look::Modern, true)?,
        shoot(scene, Look::Modern, false)?,
    ))
}

const EYE: [f32; 3] = [6.0, 8.0, 14.0];

#[test]
fn the_foot_of_a_wall_darkens_and_its_top_and_the_open_ground_do_not() {
    common::gpu_test(|| {
        let scene = scene(Some((wall(false), [0.0; 3])), false, EYE);
        let Some((on, off)) = pair(&scene) else {
            return;
        };
        let at = |page: &RenderedPage, point| rgb(page, pixel(&scene, page, point));
        for (point, what) in [
            ([0.0, 0.0, 0.3], "the ground at the wall's foot"),
            ([0.0, 0.3, 0.0], "the wall's foot"),
        ] {
            let (dark, plain) = (at(&on, point), at(&off, point));
            assert!(
                dark.iter().sum::<f64>() < 0.93 * plain.iter().sum::<f64>(),
                "{what} darkens: {dark:?} of {plain:?}"
            );
        }
        for (point, what) in [
            ([0.0, WALL - 0.3, 0.0], "the wall's top"),
            ([0.0, 0.0, 6.0], "the open ground"),
        ] {
            assert_eq!(at(&on, point), at(&off, point), "{what} is left as it is");
        }
        assert_eq!(rgb(&on, 160), rgb(&off, 160), "the sky is left as it is");
    });
}

/// The sun's own light is not occluded: the same corner keeps more of its colour under a high
/// sun than under one too low to light the level ground much.
#[test]
fn only_the_sky_fill_is_darkened() {
    common::gpu_test(|| {
        let kept = |sun: u16| {
            let scene = scene_under(sun, Some((wall(false), [0.0; 3])), false, EYE);
            let (on, off) = pair(&scene)?;
            let n = pixel(&scene, &on, [0.0, 0.0, 0.3]);
            Some(rgb(&on, n).iter().sum::<f64>() / rgb(&off, n).iter().sum::<f64>())
        };
        // About 1.4 degrees up.
        let (Some(high), Some(low)) = (kept(SUN), kept(0x3F00)) else {
            return;
        };
        assert!(high > low + 0.03, "high sun keeps {high}, low sun {low}");
    });
}

#[test]
fn a_lone_plane_and_a_preshaded_corner_are_left_as_they_are() {
    common::gpu_test(|| {
        for (scene, what) in [
            (scene(None, false, EYE), "a lone plane"),
            (
                scene(Some((wall(true), [0.0; 3])), true, EYE),
                "a pre-shaded corner, which takes no sky fill",
            ),
        ] {
            let Some((on, off)) = pair(&scene) else {
                return;
            };
            assert!(on.rgba() == off.rgba(), "{what} is left as it is");
        }
    });
}

#[test]
fn a_slab_high_over_the_ground_leaves_no_halo_on_it() {
    common::gpu_test(|| {
        let slab = scene(
            Some((level(1.5, false), [0.0, 10.0, 0.0])),
            false,
            [0.0, 30.0, 12.0],
        );
        let Some((on, off)) = pair(&slab) else {
            return;
        };
        assert!(
            on.rgba() == off.rgba(),
            "the ground far under it is left as it is"
        );
    });
}

#[test]
fn a_thin_raised_strip_keeps_its_brightness() {
    common::gpu_test(|| {
        // About 3 pixels wide from 16 m.
        let strip = quad(
            [
                [-4.0, 0.0, 0.08],
                [-4.0, 0.0, -0.08],
                [4.0, 0.0, -0.08],
                [4.0, 0.0, 0.08],
            ],
            [0.0, 1.0, 0.0],
            false,
        );
        let scene = scene(Some((strip, [0.0, 0.2, 0.0])), false, EYE);
        let Some((on, off)) = pair(&scene) else {
            return;
        };
        let n = pixel(&scene, &on, [0.0, 0.2, 0.0]);
        assert_eq!(rgb(&on, n), rgb(&off, n), "the strip keeps its brightness");
    });
}

#[test]
fn the_other_looks_ignore_it() {
    common::gpu_test(|| {
        let scene = scene(Some((wall(false), [0.0; 3])), false, EYE);
        for look in [Look::Mode13h, Look::Diagnostic] {
            let (Some(on), Some(off)) = (shoot(&scene, look, true), shoot(&scene, look, false))
            else {
                return;
            };
            assert!(on.rgba() == off.rgba(), "{look:?} draws as it did");
        }
    });
}

/// An inset takes occlusion from targets of its own size, matching a page of that size.
#[test]
fn an_inset_matches_a_page_of_its_size() {
    common::gpu_test(|| {
        let scene = scene(Some((wall(false), [0.0; 3])), false, EYE);
        let options = RenderOptions {
            look: Look::Modern,
            effects: ModernEffects {
                ambient_occlusion: true,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        };
        let frame = scene.frame(0.0);
        let Some(mut main) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::new(320, 240), options)
        else {
            return;
        };
        let before = main.draw(&frame);
        let sink = RecordingSink::default();
        let inset_id = main
            .renderer
            .open_inset_offscreen(Offscreen::new(160, 120), Box::new(sink.clone()));
        main.renderer.draw_inset(inset_id, &frame);
        main.renderer.finish().expect("inset page reads back");
        let inset = sink.take();
        let after = main.draw(&frame);
        assert!(
            before.rgba() == after.rgba(),
            "the inset leaves the main page alone"
        );

        let Some(mut ordinary) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::new(160, 120), options)
        else {
            return;
        };
        assert_same_page(&inset, &ordinary.draw(&frame));
    });
}
