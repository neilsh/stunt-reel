//! Pins the modern look's opt-in lamp lights (`--lamp-lights`, #2489): at night the world's
//! open-model lamps light the floors and walls within their reach, only ever brightening them,
//! and nothing else changes: not a day frame, the other looks, a lamp out of reach, or a scene
//! whose world lists no lamp.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::film_looking_at;
use crate::modern::{FACET_INDEX, UNSHADED, facet, pixel, tilted_facet};
use crate::modern_lamps::{LAMP_INDEX, PLAIN, changed, world_dot};
use crate::scene_renderer::world_of;

use stunt_core::contracts::{ActorTransform, PaletteControls, SodModelIr};
use stunt_core::scene::{FilmScene, SceneFrame};
use stunt_core::world::{GateNode, WorldLamp, WorldLamps};
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage, SunPreset};

/// The camera's eye and target: above and in front, looking down on the floors and the wall.
const EYE: [f32; 3] = [0.0, 9.0, 14.0];
const TARGET: [f32; 3] = [0.0, 1.0, -1.0];

/// Two anchors, one over each floor.
const ANCHORS: [[f32; 3]; 2] = [[-4.0, 0.3, 0.0], [4.0, 1.8, 0.0]];
/// Anchors farther than the reach from every surface.
const FAR_ANCHORS: [[f32; 3]; 2] = [[-4.0, 40.0, 0.0], [4.0, 40.0, 0.0]];

/// The surfaces, each an actor: its shape and where it stands.
fn surfaces() -> Vec<(SodModelIr, [f32; 3])> {
    // A floor's normal is up: `x` crossed with `-z`.
    let floor = || tilted_facet(2.0, FACET_INDEX, UNSHADED, [0.0, 0.0, -1.0]);
    vec![
        (floor(), [-4.0, 0.0, 0.0]),
        (floor(), [4.0, 1.5, 0.0]),
        (facet(2.0, FACET_INDEX, UNSHADED), [0.0, 2.5, -4.0]),
    ]
}

/// What a page is drawn from: the world's lamps and dot, and which surfaces stand.
#[derive(Clone, Copy)]
struct Setup {
    anchors: Option<[[f32; 3]; 2]>,
    dot: bool,
    /// The surface left out, for finding its pixels.
    without: Option<usize>,
}

impl Setup {
    const LAMPS: Self = Self {
        anchors: Some(ANCHORS),
        dot: false,
        without: None,
    };
}

fn scene(setup: Setup) -> FilmScene {
    let mut actors = Vec::new();
    let mut shapes = Vec::new();
    for (i, (ir, at)) in surfaces().into_iter().enumerate() {
        let shape_id = u16::try_from(i + 7).expect("a few surfaces");
        if setup.without == Some(i) {
            continue;
        }
        actors.push(ActorTransform {
            actor_id: u32::try_from(i).expect("a few surfaces"),
            model_name: "SURFACE".to_string(),
            shape_id,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: at,
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        });
        shapes.push((shape_id, ir));
    }
    let film = film_looking_at(EYE, TARGET, actors, PaletteControls::default().sky);
    let mut world = world_of(if setup.dot {
        world_dot()
    } else {
        SodModelIr::new("EMPTY")
    });
    world.placements.lamps = WorldLamps {
        lamps: setup
            .anchors
            .into_iter()
            .flatten()
            .map(|position| WorldLamp {
                position,
                index: LAMP_INDEX,
                node: GateNode::ROOT,
                reach: None,
            })
            .collect(),
        gates: Vec::new(),
    };
    FilmScene::new(film, shapes.into_iter().collect(), Some(world))
}

/// The effects at dusk, with the lamp lights capped at `lamp_lights`.
fn dusk(lamp_lights: u8) -> ModernEffects {
    ModernEffects {
        sun: SunPreset::Dusk,
        lamp_lights,
        ..PLAIN
    }
}

/// `scene` in `look` with `effects`, drawing the frames `edit` makes of the film's first; `None`
/// without a GPU adapter.
fn shoot_frames(
    setup: Setup,
    look: Look,
    effects: ModernEffects,
    edits: &[fn(&mut SceneFrame)],
) -> Option<Vec<RenderedPage>> {
    let scene = scene(setup);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(640, 480),
        RenderOptions {
            look,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some(
        edits
            .iter()
            .map(|edit| {
                let mut frame = scene.frame(0.0);
                edit(&mut frame);
                test.draw(&frame)
            })
            .collect(),
    )
}

fn shoot(setup: Setup, look: Look, effects: ModernEffects) -> Option<RenderedPage> {
    shoot_frames(setup, look, effects, &[|_| {}])?.pop()
}

fn brighter_or_equal(lit: &RenderedPage, unlit: &RenderedPage, x: usize, y: usize) -> bool {
    pixel(lit, x, y)
        .iter()
        .zip(pixel(unlit, x, y))
        .all(|(&a, b)| a >= b)
}

#[test]
fn at_dusk_lamp_lights_brighten_both_floors_and_the_wall_and_darken_nothing() {
    common::gpu_test(|| {
        for bloom in [false, true] {
            let effects = ModernEffects { bloom, ..dusk(8) };
            let without_lamps = Setup {
                anchors: None,
                ..Setup::LAMPS
            };
            let (Some(lit), Some(unlit)) = (
                shoot(Setup::LAMPS, Look::Modern, effects),
                shoot(without_lamps, Look::Modern, effects),
            ) else {
                return;
            };
            let darkened: Vec<_> = changed(&lit, &unlit)
                .into_iter()
                .filter(|&(x, y)| !brighter_or_equal(&lit, &unlit, x, y))
                .collect();
            assert!(darkened.is_empty(), "bloom {bloom}: darkened {darkened:?}");
            for surface in 0..surfaces().len() {
                let Some(absent) = shoot(
                    Setup {
                        without: Some(surface),
                        ..without_lamps
                    },
                    Look::Modern,
                    effects,
                ) else {
                    return;
                };
                let own = changed(&unlit, &absent);
                let brightened = own
                    .iter()
                    .filter(|&&(x, y)| pixel(&lit, x, y) != pixel(&unlit, x, y))
                    .count();
                assert!(!own.is_empty(), "surface {surface} draws");
                assert!(
                    brightened * 10 >= own.len() * 9,
                    "bloom {bloom}: surface {surface} brightens {brightened} of {}",
                    own.len()
                );
            }
        }
    });
}

#[test]
fn a_day_frame_is_the_same_with_lamp_lights_on() {
    common::gpu_test(|| {
        let day = |lamp_lights| ModernEffects {
            lamp_lights,
            ..PLAIN
        };
        let (Some(on), Some(off)) = (
            shoot(Setup::LAMPS, Look::Modern, day(8)),
            shoot(Setup::LAMPS, Look::Modern, day(0)),
        ) else {
            return;
        };
        assert_eq!(on.rgba(), off.rgba());
    });
}

#[test]
fn a_lamp_out_of_reach_lights_nothing() {
    common::gpu_test(|| {
        let far = Setup {
            anchors: Some(FAR_ANCHORS),
            ..Setup::LAMPS
        };
        let (Some(on), Some(off)) = (
            shoot(far, Look::Modern, dusk(8)),
            shoot(far, Look::Modern, dusk(0)),
        ) else {
            return;
        };
        assert_eq!(on.rgba(), off.rgba());
    });
}

#[test]
fn the_other_looks_ignore_lamp_lights() {
    common::gpu_test(|| {
        for look in [Look::Mode13h, Look::Diagnostic] {
            let (Some(on), Some(off)) = (
                shoot(Setup::LAMPS, look, dusk(8)),
                shoot(Setup::LAMPS, look, dusk(0)),
            ) else {
                return;
            };
            assert_eq!(on.rgba(), off.rgba(), "{look:?}");
        }
    });
}

/// A dot and a floor under it: the ground pool draws unless the scene's lamps light it instead.
#[test]
fn a_scene_with_no_lamps_keeps_its_pools_and_one_with_lamps_drops_them() {
    common::gpu_test(|| {
        let pool = Setup {
            anchors: None,
            dot: true,
            without: None,
        };
        let far = Setup {
            anchors: Some(FAR_ANCHORS),
            ..pool
        };
        let (Some(off), Some(on), Some(replaced)) = (
            shoot(pool, Look::Modern, dusk(0)),
            shoot(pool, Look::Modern, dusk(8)),
            shoot(far, Look::Modern, dusk(8)),
        ) else {
            return;
        };
        assert_eq!(on.rgba(), off.rgba(), "no lamps: the flag changes nothing");
        assert_ne!(
            replaced.rgba(),
            off.rgba(),
            "with lamps the pool is gone, though they are out of reach"
        );
    });
}

#[test]
fn a_frame_drawn_again_is_the_same_after_another_camera_s() {
    common::gpu_test(|| {
        let Some(pages) = shoot_frames(
            Setup::LAMPS,
            Look::Modern,
            dusk(8),
            &[
                |_| {},
                |_| {},
                |frame| frame.view.eye = [8.0, 6.0, 10.0],
                |_| {},
            ],
        ) else {
            return;
        };
        assert_eq!(pages[0].rgba(), pages[1].rgba());
        assert_ne!(pages[0].rgba(), pages[2].rgba(), "the camera moved");
        assert_eq!(pages[0].rgba(), pages[3].rgba());
    });
}
