//! Pins the modern look's summed light pool (`--lamp-lights`, #2489): at night the world's lamps
//! add light to the surfaces facing them, which only ever brightens them, never past a ceiling
//! below white however many lamps overlap, and nothing else changes: not a surface turned away, a day frame, the other
//! looks or a scene with no lamp in reach. The facing is estimated from depth, which the
//! stamps of a facet's outline do not disturb.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{
    NIGHT_SKY, assert_grey, film_looking_at, push_mesh, shoot_fades, shoot_grey,
};
use crate::modern::{FACET_INDEX, UNSHADED, facet, pixel, tilted_facet};
use crate::modern_lamps::{PLAIN, changed, world_dot};
use crate::scene_renderer::world_of;

use stunt_core::contracts::{ActorTransform, PaletteControls, SCENERY_PROP, SodModelIr, SodVertex};
use stunt_core::scene::{FilmScene, SceneFrame};
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage, SunPreset};

/// The camera's eye and target: above and in front, looking down on the floor and the wall.
const EYE: [f32; 3] = [0.0, 9.0, 14.0];
const TARGET: [f32; 3] = [0.0, 1.0, -1.0];

/// Two lamps just under the floor, which hides their discs, in front of the wall.
const UNDER: [[f32; 3]; 2] = [[-2.0, -0.3, -2.0], [2.0, -0.3, -2.0]];
/// Lamps farther than the reach from every surface.
const FAR: [[f32; 3]; 2] = [[-3.0, 40.0, 0.0], [3.0, 40.0, 0.0]];
/// A lamp just under the floor, which hides its disc, so only its light changes the page.
const HIDDEN: [f32; 3] = [0.0, -0.3, 0.0];

/// A lamp just under the floor and off to one side, which lights it at a slant, so a tilt read
/// into the floor changes its light.
const GRAZING: [f32; 3] = [-5.0, -0.8, 0.0];

/// The brightest a lamp's light makes a channel (`LAMP_CEILING` in `lamp_light.wgsl`).
const CEILING: f32 = 0.85;
/// A pale blue, its blue channel at the ceiling.
const PALE_INDEX: u8 = 63;

/// Adds an `OP_DOT` lamp at each of `at` to the world mesh `ir`.
pub(crate) fn push_dots(ir: &mut SodModelIr, at: &[[f32; 3]]) {
    let dot = world_dot();
    for &[x, y, z] in at {
        let first = u32::try_from(ir.vertices.len()).expect("few vertices");
        ir.vertices.extend(dot.vertices.iter().map(|v| SodVertex {
            position: [v.position[0] + x, v.position[1] + y, v.position[2] + z],
            ..*v
        }));
        let indices: Vec<u32> = dot.indices.iter().map(|i| i + first).collect();
        push_mesh(ir, "LAMP", dot.vertices.len(), &indices, false);
    }
}

/// An upright square facing the camera, or the level floor, each of half-width `half`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    Wall,
    Floor,
    PaleFloor,
}

/// The page's surfaces, as actors, and lamps, as the world's.
#[derive(Clone)]
struct Setup {
    surfaces: Vec<Surface>,
    lamps: Vec<[f32; 3]>,
}

impl Setup {
    fn floor_and_wall(lamps: &[[f32; 3]]) -> Self {
        Self {
            surfaces: vec![Surface::Floor, Surface::Wall],
            lamps: lamps.to_vec(),
        }
    }

    fn of(surface: Surface, lamps: &[[f32; 3]]) -> Self {
        Self {
            surfaces: vec![surface],
            lamps: lamps.to_vec(),
        }
    }
}

fn scene(setup: &Setup) -> FilmScene {
    let mut actors = Vec::new();
    let mut shapes = Vec::new();
    for (i, surface) in setup.surfaces.iter().enumerate() {
        let shape_id = u16::try_from(i + 7).expect("a few surfaces");
        // A floor's normal is up: `x` crossed with `-z`.
        let floor = |index| tilted_facet(6.0, index, UNSHADED, [0.0, 0.0, -1.0]);
        let (ir, at) = match surface {
            Surface::Floor => (floor(FACET_INDEX), [0.0, 0.0, 0.0]),
            Surface::PaleFloor => (floor(PALE_INDEX), [0.0, 0.0, 0.0]),
            Surface::Wall => (facet(2.0, FACET_INDEX, UNSHADED), [0.0, 1.5, -4.0]),
        };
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
    let mut world = SodModelIr::new("WORLD_SCENERY");
    push_dots(&mut world, &setup.lamps);
    FilmScene::new(film, shapes.into_iter().collect(), Some(world_of(world)))
}

/// The effects at dusk, with the summed light pool when `lamp_lights`.
fn dusk(lamp_lights: bool) -> ModernEffects {
    ModernEffects {
        sun: SunPreset::Dusk,
        lamp_lights,
        ..PLAIN
    }
}

/// `scene` in `look` with `effects`, drawing the frames `edit` makes of the film's first; `None`
/// without a GPU adapter.
fn shoot_frames(
    scene: &FilmScene,
    look: Look,
    effects: ModernEffects,
    edits: &[fn(&mut SceneFrame)],
) -> Option<Vec<RenderedPage>> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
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

fn shoot_in(setup: &Setup, look: Look, effects: ModernEffects) -> Option<RenderedPage> {
    shoot_frames(&scene(setup), look, effects, &[|_| {}])?.pop()
}

/// `setup` at dusk with the summed light pool.
fn shoot(setup: &Setup) -> Option<RenderedPage> {
    shoot_in(setup, Look::Modern, dusk(true))
}

fn darkened(lit: &RenderedPage, unlit: &RenderedPage) -> Vec<(usize, usize)> {
    changed(lit, unlit)
        .into_iter()
        .filter(|&(x, y)| {
            pixel(lit, x, y)
                .iter()
                .zip(pixel(unlit, x, y))
                .any(|(&a, b)| a < b)
        })
        .collect()
}

/// The pixels `surface` covers with no lamp.
fn footprint_of(surface: Surface) -> Option<Vec<(usize, usize)>> {
    let empty = Setup {
        surfaces: Vec::new(),
        lamps: Vec::new(),
    };
    Some(changed(&shoot(&Setup::of(surface, &[]))?, &shoot(&empty)?))
}

#[test]
fn at_dusk_lamps_brighten_the_floor_and_the_wall_and_darken_nothing() {
    common::gpu_test(|| {
        for bloom in [false, true] {
            let effects = ModernEffects {
                bloom,
                ..dusk(true)
            };
            let (Some(lit), Some(unlit)) = (
                shoot_in(&Setup::floor_and_wall(&UNDER), Look::Modern, effects),
                shoot_in(&Setup::floor_and_wall(&[]), Look::Modern, effects),
            ) else {
                return;
            };
            let darker = darkened(&lit, &unlit);
            assert!(darker.is_empty(), "bloom {bloom}: darkened {darker:?}");
            for surface in [Surface::Floor, Surface::Wall] {
                let Some(own) = footprint_of(surface) else {
                    return;
                };
                let brightened = own
                    .iter()
                    .filter(|&&(x, y)| pixel(&lit, x, y) != pixel(&unlit, x, y))
                    .count();
                assert!(!own.is_empty());
                assert!(
                    brightened * 2 >= own.len(),
                    "bloom {bloom}: {brightened} of {} brighten",
                    own.len()
                );
            }
        }
    });
}

#[test]
fn overlapping_lamps_never_burn_a_surface_out() {
    common::gpu_test(|| {
        for surface in [Surface::Floor, Surface::PaleFloor] {
            let floor = |count| Setup::of(surface, &vec![HIDDEN; count]);
            let (Some(unlit), Some(one), Some(many)) =
                (shoot(&floor(0)), shoot(&floor(1)), shoot(&floor(48)))
            else {
                return;
            };
            let lit = changed(&many, &unlit);
            assert!(lit.len() > 1000, "the lamps light the floor: {}", lit.len());
            let darker = darkened(&many, &unlit);
            assert!(darker.is_empty(), "darkened {darker:?}");
            for &(x, y) in &lit {
                let own = pixel(&unlit, x, y);
                for (got, own) in pixel(&many, x, y).iter().zip(own) {
                    let most = f32::from(own).max(CEILING * 255.0);
                    assert!(
                        f32::from(*got) <= most + 1.0,
                        "{got} past {most} at {x}, {y}"
                    );
                }
            }
            let sum = |page: &RenderedPage, (x, y): (usize, usize)| {
                pixel(page, x, y).iter().map(|&c| u32::from(c)).sum::<u32>()
            };
            let brighter = changed(&many, &one)
                .into_iter()
                .filter(|&at| sum(&many, at) > sum(&one, at))
                .count();
            assert!(brighter > 1000, "more lamps light more: {brighter}");
        }
    });
}

#[test]
fn a_surface_turned_away_from_a_lamp_takes_none() {
    common::gpu_test(|| {
        // Behind the wall, which hides the disc; 2 m under the floor, within the height a lamp
        // lights above itself, so only the floor's facing keeps its light off.
        for (surface, away, toward) in [
            (Surface::Wall, [0.0, 1.5, -7.0], [0.0, 0.0, -2.0]),
            (Surface::Floor, [0.0, -2.0, 0.0], HIDDEN),
        ] {
            let (Some(unlit), Some(behind), Some(front), Some(own)) = (
                shoot(&Setup::of(surface, &[])),
                shoot(&Setup::of(surface, &[away])),
                shoot(&Setup::of(surface, &[toward])),
                footprint_of(surface),
            ) else {
                return;
            };
            let behind_on_it = own
                .iter()
                .filter(|&&(x, y)| pixel(&behind, x, y) != pixel(&unlit, x, y))
                .count();
            assert_eq!(behind_on_it, 0, "a lamp behind lights nothing");
            let front_on_it = own
                .iter()
                .filter(|&&(x, y)| pixel(&front, x, y) != pixel(&unlit, x, y))
                .count();
            assert!(
                front_on_it * 4 >= own.len(),
                "{front_on_it} of {}",
                own.len()
            );
        }
    });
}

/// The most a channel may differ along a seam: the trace the outline stamps still leave.
const SEAM_TRACE: u8 = 10;

/// A level world floor under [`GRAZING`], cut into a grid of facets when `seamed`.
fn floor_under_a_grazing_lamp(seamed: bool) -> FilmScene {
    let at = |x: f32, z: f32| SodVertex {
        position: [x, 0.0, z],
        normal: [0.0, 1.0, 0.0],
        palette_index: FACET_INDEX,
        flags: UNSHADED | 0x02,
        scenery_class: SCENERY_PROP,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    // The cuts run at a slant, so their outlines cross the page's rows and columns.
    let (across, along): (&[f32], &[f32]) = if seamed {
        (&[-6.0, -2.5, 1.0, 6.0], &[6.0, 2.0, -2.0, -6.0])
    } else {
        (&[-6.0, 6.0], &[6.0, -6.0])
    };
    let corner = |i: usize, j: usize| {
        let inner = |k: usize, cuts: &[f32]| {
            if k > 0 && k + 1 < cuts.len() {
                1.0
            } else {
                0.0
            }
        };
        at(
            across[i] + 0.1 * along[j] * inner(i, across),
            along[j] + 0.1 * across[i] * inner(j, along),
        )
    };
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    for i in 0..across.len() - 1 {
        for j in 0..along.len() - 1 {
            let first = u32::try_from(ir.vertices.len()).expect("few vertices");
            ir.vertices.extend([
                corner(i, j),
                corner(i, j + 1),
                corner(i + 1, j + 1),
                corner(i + 1, j),
            ]);
            let indices = [0, 1, 2, 0, 2, 3].map(|k| k + first);
            push_mesh(&mut ir, "FLOOR", 4, &indices, false);
        }
    }
    push_dots(&mut ir, &[GRAZING]);
    let film = film_looking_at(EYE, TARGET, Vec::new(), PaletteControls::default().sky);
    FilmScene::new(film, std::collections::HashMap::new(), Some(world_of(ir)))
}

#[test]
fn a_seam_between_facets_does_not_read_as_a_tilt() {
    common::gpu_test(|| {
        let page = |seamed, lit| {
            let scene = floor_under_a_grazing_lamp(seamed);
            shoot_frames(&scene, Look::Modern, dusk(lit), &[|_| {}])?.pop()
        };
        let (Some(plain), Some(seamed), Some(unlit)) =
            (page(false, true), page(true, true), page(true, false))
        else {
            return;
        };
        assert!(!changed(&seamed, &unlit).is_empty(), "the lamp lights it");
        let apart: Vec<_> = changed(&seamed, &plain)
            .into_iter()
            .filter(|&(x, y)| {
                pixel(&seamed, x, y)
                    .iter()
                    .zip(pixel(&plain, x, y))
                    .any(|(&a, b)| a.abs_diff(b) > SEAM_TRACE)
            })
            .collect();
        assert!(apart.is_empty(), "{} pixels differ: {apart:?}", apart.len());
    });
}

#[test]
fn a_day_frame_is_the_same_with_lamp_lights_on() {
    common::gpu_test(|| {
        let day = |lamp_lights| ModernEffects {
            lamp_lights,
            ..PLAIN
        };
        let setup = Setup::floor_and_wall(&UNDER);
        let (Some(on), Some(off)) = (
            shoot_in(&setup, Look::Modern, day(true)),
            shoot_in(&setup, Look::Modern, day(false)),
        ) else {
            return;
        };
        assert_eq!(on.rgba(), off.rgba());
    });
}

#[test]
fn a_lamp_out_of_reach_lights_nothing() {
    common::gpu_test(|| {
        let setup = Setup::floor_and_wall(&FAR);
        let (Some(on), Some(off)) = (
            shoot_in(&setup, Look::Modern, dusk(true)),
            shoot_in(&setup, Look::Modern, dusk(false)),
        ) else {
            return;
        };
        assert_eq!(on.rgba(), off.rgba());
    });
}

#[test]
fn the_other_looks_ignore_lamp_lights() {
    common::gpu_test(|| {
        let setup = Setup::floor_and_wall(&UNDER);
        for look in [Look::Mode13h, Look::Diagnostic] {
            let (Some(on), Some(off)) = (
                shoot_in(&setup, look, dusk(true)),
                shoot_in(&setup, look, dusk(false)),
            ) else {
                return;
            };
            assert_eq!(on.rgba(), off.rgba(), "{look:?}");
        }
    });
}

#[test]
fn a_frame_drawn_again_is_the_same_after_another_camera_s() {
    common::gpu_test(|| {
        let Some(pages) = shoot_frames(
            &scene(&Setup::floor_and_wall(&UNDER)),
            Look::Modern,
            dusk(true),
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

#[test]
fn a_films_brightness_fades_a_lamps_light() {
    common::gpu_test(|| {
        // The film's own night lights the lamps, so a grey film's page has no preset's colour.
        let effects = ModernEffects {
            lamp_lights: true,
            ..PLAIN
        };
        let shot = |lamps: &[[f32; 3]]| {
            shoot_fades(
                &scene(&Setup::of(Surface::Floor, lamps)),
                Offscreen::new(640, 480),
                effects,
                Some(NIGHT_SKY),
            )
        };
        let (Some(lit), Some(unlit)) = (shot(&[HIDDEN]), shot(&[])) else {
            return;
        };
        let gain = |i: usize, (x, y): (usize, usize)| {
            let (a, b) = (pixel(&lit[i], x, y), pixel(&unlit[i], x, y));
            a.iter()
                .zip(b)
                .map(|(&a, b)| i32::from(a) - i32::from(b))
                .sum::<i32>()
        };
        let brightest = changed(&lit[0], &unlit[0])
            .into_iter()
            .max_by_key(|&at| gain(0, at))
            .expect("a lit floor");
        // The light multiplies the scene, which fades too, so half brightness leaves less than half.
        let [full, half] = [0, 1].map(|i| gain(i, brightest));
        assert!(full > 40, "no light to fade: {full}");
        // The apply pass's gain stays warm in a colour film.
        let (a, b) = (
            pixel(&lit[0], brightest.0, brightest.1),
            pixel(&unlit[0], brightest.0, brightest.1),
        );
        let [red, blue] = [0, 2].map(|c| i32::from(a[c]) - i32::from(b[c]));
        assert!(red > 5 * blue, "a warm light: red {red}, blue {blue}");
        assert!(
            (full / 5..=full / 2).contains(&half),
            "{full} at full brightness, {half} at half"
        );
        assert!(lit[2].rgba() == unlit[2].rgba(), "light on a black screen");
        let grey = shoot_grey(
            &scene(&Setup::of(Surface::Floor, &[HIDDEN])),
            Offscreen::new(640, 480),
            effects,
            Some(NIGHT_SKY),
        )
        .expect("a GPU drew the first pages");
        assert_grey("lamp light", &grey);
    });
}
