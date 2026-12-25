//! The modern look's surface detail on the ground, by colour family or by the face's material.

use crate::common;
use crate::draw_order::film_looking_at;
use crate::modern::{
    DETAIL, LEVEL_FACES, LevelFace, brightness, flat_world, green_index, grey_index,
    ground_and_actor, ground_scene, index_where, level_ir, level_scene, near, nothing, ocean_scene,
    pixel, shoot, shoot_scene, shoot_scene_at,
};
use crate::scene_renderer::world_of;
use std::collections::HashMap;
use stunt_core::contracts::{
    EmissiveMaterial, GroundKind, MaterialTable, SCENERY_PROP, SCENERY_TERRAIN, Sheen, WindowMode,
};
use stunt_core::scene::FilmScene;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

/// The material at the ground under the page's centre: the mean over its middle 5 x 5 pixels of the
/// green channel with surface detail on over the same page with it off, or `None` without an adapter.
fn material_at_centre(scene: &FilmScene) -> Option<f64> {
    let page = |detail: bool| {
        let mut test = common::gpu_or_skip_offscreen(
            scene,
            Offscreen::default(),
            RenderOptions {
                look: Look::Modern,
                effects: ModernEffects {
                    detail,
                    ..ModernEffects::default()
                },
                ..RenderOptions::default()
            },
        )?;
        Some(test.draw(&scene.frame(0.0)))
    };
    let (off, on) = (page(false)?, page(true)?);
    let (cx, cy) = (off.width() as usize / 2, off.height() as usize / 2);
    let mean = |page: &RenderedPage| {
        let mut sum = 0.0;
        for y in cy - 2..cy + 3 {
            for x in cx - 2..cx + 3 {
                sum += f64::from(pixel(page, x, y)[1]);
            }
        }
        sum / 25.0
    };
    Some(mean(&on) / mean(&off))
}

#[test]
fn the_material_at_a_ground_point_matches_from_two_camera_positions() {
    common::gpu_test(|| {
        let index = green_index();
        let mut strongest: f64 = 0.0;
        // The camera moves 20 m along its own viewing ray, so the ground under the page's centre
        // is the same world point from both positions.
        for x in [-30.0f32, 0.0, 33.0] {
            let eye = [0.0, 12.0, 0.0];
            let target = [x, 0.0, -85.0];
            let norm = ((x * x) + 144.0 + 85.0 * 85.0).sqrt();
            let step = [x / norm * 20.0, -12.0 / norm * 20.0, -85.0 / norm * 20.0];
            let moved = |p: [f32; 3]| [p[0] + step[0], p[1] + step[1], p[2] + step[2]];
            let (Some(near), Some(far)) = (
                material_at_centre(&ground_scene(moved(eye), moved(target), index, false)),
                material_at_centre(&ground_scene(eye, target, index, false)),
            ) else {
                return;
            };
            assert!(
                (near - far).abs() < 0.015,
                "target x {x}: material {far:.4} from the far camera and {near:.4} from 20 m nearer"
            );
            strongest = strongest.max((far - 1.0).abs()).max((near - 1.0).abs());
        }
        assert!(
            strongest > 0.02,
            "the material never showed: {strongest:.4}"
        );
    });
}

#[test]
fn the_material_keeps_the_index_layer_and_shape_planes() {
    common::gpu_test(|| {
        for scene in [ground_and_actor(), ocean_scene(32_000.0)] {
            let (Some(plain), Some(grained)) = (
                shoot_scene_at(&scene, Look::Modern, ModernEffects::default(), 25.0),
                shoot_scene_at(&scene, Look::Modern, DETAIL, 25.0),
            ) else {
                return;
            };
            assert_ne!(
                plain.rgba(),
                grained.rgba(),
                "the detail changes the colour"
            );
            assert_eq!(plain.indices(), grained.indices(), "index planes differ");
            assert_eq!(plain.layers(), grained.layers(), "layer planes differ");
            assert_eq!(plain.shapes(), grained.shapes(), "shape planes differ");
        }
    });
}

#[test]
fn with_detail_off_the_page_is_unchanged() {
    common::gpu_test(|| {
        for scene in [ground_and_actor(), ocean_scene(32_000.0)] {
            with_detail_off_this_page_is_unchanged(&scene);
        }
    });
}

/// [`with_detail_off_the_page_is_unchanged`] for one scene.
fn with_detail_off_this_page_is_unchanged(scene: &FilmScene) {
    let finish = ModernEffects {
        grade: true,
        vignette: true,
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
    let (Some(plain), Some(explicit), Some(finished), Some(finished_default)) = (
        shoot_scene(scene, Look::Modern, ModernEffects::default()),
        shoot_scene(
            scene,
            Look::Modern,
            ModernEffects {
                detail: false,
                ..ModernEffects::default()
            },
        ),
        shoot_scene(scene, Look::Modern, finish),
        shoot_scene(
            scene,
            Look::Modern,
            ModernEffects {
                grade: true,
                vignette: true,
                ..ModernEffects::default()
            },
        ),
    ) else {
        return;
    };
    assert_eq!(
        plain.rgba(),
        explicit.rgba(),
        "detail: false changes the page"
    );
    let Some(grained) = shoot_scene(scene, Look::Modern, DETAIL) else {
        return;
    };
    assert_ne!(plain.rgba(), grained.rgba(), "detail: true changes nothing");
    assert_eq!(
        finished.rgba(),
        finished_default.rgba(),
        "detail: false changes the finished page"
    );
}

#[test]
fn the_material_changes_only_the_ground_and_not_its_mean_brightness() {
    common::gpu_test(|| {
        // Grey ground: grass's 160 m hue patches move a frame's mean on purpose.
        let scene = ground_scene([0.0, 12.0, 0.0], [0.0, 0.0, -85.0], grey_index(), true);
        let (Some(off), Some(on)) = (
            shoot_scene(&scene, Look::Modern, ModernEffects::default()),
            shoot_scene(&scene, Look::Modern, DETAIL),
        ) else {
            return;
        };
        let (mut ground, mut changed, mut sky, mut actor) = (0.0f64, 0, 0, 0);
        let (mut mean_off, mut mean_on) = (0.0f64, 0.0f64);
        for (n, &layer) in off.layers().iter().enumerate() {
            let (a, b) = (&off.rgba()[n * 4..n * 4 + 3], &on.rgba()[n * 4..n * 4 + 3]);
            match layer {
                stunt_render::LAYER_TERRAIN => {
                    ground += 1.0;
                    changed += usize::from(a != b);
                    mean_off += a.iter().map(|&c| f64::from(c)).sum::<f64>();
                    mean_on += b.iter().map(|&c| f64::from(c)).sum::<f64>();
                }
                stunt_render::LAYER_NONE => {
                    sky += 1;
                    assert_eq!(a, b, "a sky pixel changed");
                }
                l if l >= stunt_render::LAYER_FIRST_ACTOR => {
                    actor += 1;
                    assert_eq!(a, b, "an actor pixel changed");
                }
                _ => {}
            }
        }
        assert!(ground > 5_000.0, "{ground} ground pixels");
        assert!(
            sky > 500 && actor > 50,
            "{sky} sky and {actor} actor pixels"
        );
        assert!(changed > 1_000, "{changed} ground pixels changed");
        assert!(
            (mean_on / mean_off - 1.0).abs() < 0.02,
            "mean ground brightness {mean_off} became {mean_on}"
        );
    });
}

#[test]
fn each_ground_family_takes_a_material() {
    common::gpu_test(|| {
        let warm = index_where(|r, g, b| r >= g && g >= b && r - b > r * 2 / 5);
        for (name, index) in [
            ("green", green_index()),
            ("warm", warm),
            ("grey", grey_index()),
        ] {
            let scene = ground_scene([0.0, 12.0, 0.0], [0.0, 0.0, -85.0], index, false);
            let (Some(off), Some(on)) = (
                shoot_scene(&scene, Look::Modern, ModernEffects::default()),
                shoot_scene(&scene, Look::Modern, DETAIL),
            ) else {
                return;
            };
            let mut seen = std::collections::HashSet::new();
            let mut changed = 0;
            for (n, &layer) in off.layers().iter().enumerate() {
                if layer == stunt_render::LAYER_TERRAIN {
                    let (a, b) = (&off.rgba()[n * 4..n * 4 + 3], &on.rgba()[n * 4..n * 4 + 3]);
                    changed += usize::from(a != b);
                    seen.insert([b[0], b[1], b[2]]);
                }
            }
            assert!(
                changed > 1_000 && seen.len() > 8,
                "{name} ground (index {index}): {changed} pixels changed, {} colours",
                seen.len()
            );
        }
    });
}

#[test]
fn steep_blue_ground_takes_no_material() {
    common::gpu_test(|| {
        let blue = index_where(|r, g, b| b > r + 40 && b >= g);
        let mut ir = flat_world(
            [
                [-300.0, -2000.0],
                [300.0, -2000.0],
                [300.0, 300.0],
                [-300.0, 300.0],
            ],
            blue,
            SCENERY_TERRAIN,
        );
        // Tilt the ground about 27 degrees, rising away from the camera: too steep for water.
        for v in &mut ir.vertices {
            v.position[1] = -0.5 * v.position[2] - 40.0;
            v.normal = [0.0, 0.894, 0.447];
        }
        let scene = FilmScene::new(
            film_looking_at([0.0, 12.0, 0.0], [0.0, 0.0, -85.0], Vec::new(), 0x002D),
            HashMap::new(),
            Some(world_of(ir)),
        );
        let (Some(off), Some(on)) = (
            shoot_scene(&scene, Look::Modern, ModernEffects::default()),
            shoot_scene(&scene, Look::Modern, DETAIL),
        ) else {
            return;
        };
        let ground = off
            .layers()
            .iter()
            .filter(|&&l| l == stunt_render::LAYER_TERRAIN)
            .count();
        assert!(ground > 1_000, "{ground} ground pixels");
        assert_eq!(
            off.rgba(),
            on.rgba(),
            "steep blue ground changed under surface detail"
        );
    });
}

/// A level 80 m scenery prop face in palette `index` naming material `slot`, seen from above.
fn level_face(path: LevelFace, index: u8, slot: u8) -> FilmScene {
    level_face_with(path, index, slot, &MaterialTable::default())
}

/// [`level_face`], its slot naming a material of `materials`.
fn level_face_with(path: LevelFace, index: u8, slot: u8, materials: &MaterialTable) -> FilmScene {
    let film = film_looking_at([0.0, 30.0, 30.0], [0.0, 0.0, 0.0], Vec::new(), 0x002D);
    level_scene(path, level_ir(path, index, slot), materials, [0; 4], film)
}

/// The built-in slot of an unlit face of ground `kind`.
fn ground_slot(kind: GroundKind) -> u8 {
    MaterialTable::default()
        .intern(EmissiveMaterial {
            ground: kind,
            ..EmissiveMaterial::default()
        })
        .expect("a built-in slot")
}

/// An index of the water ramp `water_index` reads below the sky's entries.
const RAMP_BLUE: u8 = 139;

/// The page of a [`level_face`] with `effects` at `tick`.
fn level_page(
    path: LevelFace,
    index: u8,
    slot: u8,
    effects: ModernEffects,
    tick: f32,
) -> Option<RenderedPage> {
    shoot_scene_at(&level_face(path, index, slot), Look::Modern, effects, tick)
}

/// The prop pixels of `page`.
fn prop_pixels(page: &RenderedPage) -> Vec<usize> {
    let pixels: Vec<usize> = (0..page.layers().len())
        .filter(|&n| page.layers()[n] == u32::from(SCENERY_PROP))
        .collect();
    assert!(pixels.len() > 5_000, "{} prop pixels", pixels.len());
    pixels
}

/// How many prop pixels of `a` differ in `b`.
fn prop_changed(a: &RenderedPage, b: &RenderedPage) -> usize {
    let width = a.width() as usize;
    prop_pixels(a)
        .into_iter()
        .filter(|&n| pixel(a, n % width, n / width) != pixel(b, n % width, n / width))
        .count()
}

#[test]
fn a_face_marked_water_ripples_whatever_its_colour() {
    common::gpu_test(|| {
        for path in LEVEL_FACES {
            let water = ground_slot(GroundKind::Water);
            let grey = grey_index();
            let (Some(first), Some(later), Some(bare), Some(bare_later)) = (
                level_page(path, grey, water, DETAIL, 0.0),
                level_page(path, grey, water, DETAIL, 10.0),
                level_page(path, grey, 0, DETAIL, 0.0),
                level_page(path, grey, 0, DETAIL, 10.0),
            ) else {
                return;
            };
            let moved = prop_changed(&first, &later);
            assert!(moved > 1_000, "{path:?}: only {moved} pixels moved");
            assert_eq!(
                prop_changed(&bare, &bare_later),
                0,
                "{path:?}: unmarked grey moved"
            );
        }
    });
}

#[test]
fn a_blue_face_marked_plain_is_still_and_bare() {
    common::gpu_test(|| {
        for path in LEVEL_FACES {
            let plain = ground_slot(GroundKind::Plain);
            let (Some(first), Some(later), Some(off), Some(water), Some(water_later)) = (
                level_page(path, RAMP_BLUE, plain, DETAIL, 0.0),
                level_page(path, RAMP_BLUE, plain, DETAIL, 10.0),
                level_page(path, RAMP_BLUE, plain, ModernEffects::default(), 0.0),
                level_page(path, RAMP_BLUE, 0, DETAIL, 0.0),
                level_page(path, RAMP_BLUE, 0, DETAIL, 10.0),
            ) else {
                return;
            };
            assert!(
                prop_changed(&water, &water_later) > 1_000,
                "{path:?}: unmarked, it is water"
            );
            assert_eq!(prop_changed(&first, &later), 0, "{path:?}: plain moved");
            assert_eq!(prop_changed(&first, &off), 0, "{path:?}: plain took detail");
        }
    });
}

#[test]
fn a_blue_face_with_a_sheen_is_not_water() {
    common::gpu_test(|| {
        let mut table = MaterialTable::default();
        let slot = table
            .intern(EmissiveMaterial {
                sheen: Sheen::Paint,
                ..EmissiveMaterial::default()
            })
            .expect("room in the table");
        for path in LEVEL_FACES {
            let shoot = |tick| {
                let scene = level_face_with(path, RAMP_BLUE, slot, &table);
                shoot_scene_at(&scene, Look::Modern, DETAIL, tick)
            };
            let (Some(first), Some(later)) = (shoot(0.0), shoot(10.0)) else {
                return;
            };
            assert_eq!(prop_changed(&first, &later), 0, "{path:?}: it rippled");
        }
    });
}

/// What surface detail multiplies each prop pixel's brightness by.
fn detail_factors(path: LevelFace, index: u8, slot: u8) -> Option<Vec<f64>> {
    let off = level_page(path, index, slot, ModernEffects::default(), 0.0)?;
    let on = level_page(path, index, slot, DETAIL, 0.0)?;
    let width = off.width() as usize;
    let luma = |page: &RenderedPage, n: usize| {
        let [r, g, b] = pixel(page, n % width, n / width).map(f64::from);
        0.299 * r + 0.587 * g + 0.114 * b
    };
    Some(
        prop_pixels(&off)
            .into_iter()
            .map(|n| luma(&on, n) / luma(&off, n))
            .collect(),
    )
}

#[test]
fn a_marked_ground_family_takes_that_familys_pattern_whatever_the_colour() {
    common::gpu_test(|| {
        let blue = index_where(|r, g, b| b > r + 40 && b >= g);
        let warm = index_where(|r, g, b| r >= g && g >= b && r - b > r * 2 / 5);
        for path in LEVEL_FACES {
            for (kind, family) in [
                (GroundKind::Grass, green_index()),
                (GroundKind::Sand, warm),
                (GroundKind::Tarmac, grey_index()),
            ] {
                let (Some(marked), Some(own)) = (
                    detail_factors(path, blue, ground_slot(kind)),
                    detail_factors(path, family, 0),
                ) else {
                    return;
                };
                assert_eq!(marked.len(), own.len(), "the same face");
                let count = own.len() as f64;
                let apart: f64 = marked
                    .iter()
                    .zip(&own)
                    .map(|(a, b)| (a - b).abs())
                    .sum::<f64>()
                    / count;
                let pattern: f64 = own.iter().map(|f| (f - 1.0).abs()).sum::<f64>() / count;
                assert!(
                    apart < pattern / 2.0 && apart < 0.01,
                    "{path:?} {kind:?}: factors {apart} apart, a pattern of {pattern}"
                );
            }
        }
    });
}

#[test]
fn a_material_of_no_ground_kind_draws_a_level_face_as_none_does() {
    common::gpu_test(|| {
        // A window grid: built in, of ground kind by-colour, and drawn on no level face.
        let grid = MaterialTable::default()
            .intern(EmissiveMaterial {
                window: WindowMode::Grid,
                ..EmissiveMaterial::default()
            })
            .expect("a built-in slot");
        for path in LEVEL_FACES {
            for index in [RAMP_BLUE, green_index()] {
                let (Some(bare), Some(named)) = (
                    level_page(path, index, 0, DETAIL, 10.0),
                    level_page(path, index, grid, DETAIL, 10.0),
                ) else {
                    return;
                };
                assert!(
                    bare.rgba() == named.rgba(),
                    "{path:?} index {index} differs"
                );
            }
        }
    });
}
