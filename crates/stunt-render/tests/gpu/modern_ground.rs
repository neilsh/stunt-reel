//! The modern look's surface detail on the ground, by colour family or by the face's material.

use crate::common;
use crate::draw_order::film_looking_at;
use crate::modern::{
    DETAIL, LEVEL_FACES, LevelFace, flat_world, green_index, grey_index, ground_and_actor,
    ground_scene, index_where, level_ir, level_scene, ocean_scene, pixel, shoot_scene,
    shoot_scene_at,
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

/// Flat ground of `SCENERY_PROP` `tiles` (each `([x0, x1], [near_z, far_z], palette_index)`),
/// marked as game prop runs so the modern look keeps their outlines whole.
fn outlined_ground(tiles: &[([f32; 2], [f32; 2], u8)]) -> FilmScene {
    let mut ir = stunt_core::contracts::SodModelIr::new("OUTLINED_GROUND");
    let root = ir.allocate_node(
        "WORLD_BASE",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        stunt_core::contracts::VisibilityCondition::Always,
        stunt_core::contracts::NodeKind::TransformGroup,
    );
    ir.root_nodes = vec![root];
    for &(x_span, z_span, index) in tiles {
        let vertex_offset = u32::try_from(ir.vertices.len()).unwrap();
        let index_offset = u32::try_from(ir.indices.len()).unwrap();
        let [x0, x1] = x_span;
        let [near, far] = z_span;
        for [x, z] in [[x0, far], [x1, far], [x1, near], [x0, near]] {
            ir.vertices.push(crate::draw_order::vertex(
                [x, 0.0, z],
                [0.0, 1.0, 0.0],
                index,
                SCENERY_PROP,
            ));
        }
        ir.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| vertex_offset + corner));
        ir.allocate_node(
            stunt_core::world::GROUND_NODE,
            Some(root),
            glam::Mat4::IDENTITY.to_cols_array(),
            stunt_core::contracts::VisibilityCondition::Always,
            stunt_core::contracts::NodeKind::Mesh {
                vertex_offset,
                vertex_count: 4,
                index_offset,
                index_count: 6,
                is_decal: false,
            },
        );
    }
    let mut world = world_of(ir);
    world.prop_runs = vec![stunt_core::world::PropRun {
        first: 0,
        end: u32::try_from(world.ir.vertices.len()).unwrap(),
        shape: 4,
        authored: false,
    }];
    let film = film_looking_at([0.0, 12.0, 0.0], [0.0, 0.0, -80.0], Vec::new(), 0x002D);
    FilmScene::new(film, HashMap::new(), Some(world))
}

/// Renders `scene` at `view` and `size` in the modern look with the ground cache on (`None`, quads)
/// or forced onto the stream (`Some(0)`, stamps).
fn shoot_ground_mode(
    scene: &FilmScene,
    view: &stunt_core::contracts::CameraTransform,
    size: Offscreen,
    budget: Option<u64>,
) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        size,
        RenderOptions {
            look: Look::Modern,
            ground_cache_budget: budget,
            ..RenderOptions::default()
        },
    )?;
    let page = test.draw(&scene.frame_from(0.0, view));
    let stats = test
        .renderer
        .ground_cache_stats()
        .expect("modern renderer with world");
    if budget == Some(0) {
        assert_eq!(stats.peak, 0, "fallback must keep ground on the stream");
        assert!(stats.streamed > 0, "fallback must stream ground");
    } else {
        assert!(stats.peak > 0, "ground must be cached");
        assert_eq!(stats.streamed, 0, "ground must not fall back");
    }
    Some(page)
}

/// Whether `page` pixel `(x, y)` lies on a rim: some neighbour within `radius` has a different
/// layer or differs by more than 16 in some RGB channel.
fn on_rim(page: &RenderedPage, x: usize, y: usize, radius: usize) -> bool {
    let (w, h) = (page.width() as usize, page.height() as usize);
    let here_layer = page.layers()[y * w + x];
    let here_rgb = pixel(page, x, y);
    let y0 = y.saturating_sub(radius);
    let y1 = (y + radius).min(h - 1);
    let x0 = x.saturating_sub(radius);
    let x1 = (x + radius).min(w - 1);
    for ny in y0..=y1 {
        for nx in x0..=x1 {
            if page.layers()[ny * w + nx] != here_layer {
                return true;
            }
            let other = pixel(page, nx, ny);
            if here_rgb.iter().zip(other).any(|(&a, b)| a.abs_diff(b) > 16) {
                return true;
            }
        }
    }
    false
}

/// Asserts that `quads` and `stamps` match everywhere except within `rim` pixels of a visible edge.
fn assert_matches_but_for_rim(
    label: &str,
    quads: &RenderedPage,
    stamps: &RenderedPage,
    rim: usize,
) {
    assert_eq!(quads.size(), stamps.size());
    let (w, h) = (quads.width() as usize, quads.height() as usize);
    let mut diff = 0usize;
    let mut stray = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let at = y * w + x;
            let same_layer = quads.layers()[at] == stamps.layers()[at];
            let a = pixel(quads, x, y);
            let b = pixel(stamps, x, y);
            let far_rgb = a.iter().zip(b).any(|(&c, d)| c.abs_diff(d) > 16);
            if !same_layer || far_rgb {
                diff += 1;
                if !on_rim(stamps, x, y, rim) && !on_rim(quads, x, y, rim) && stray.len() < 8 {
                    stray.push((x, y, quads.layers()[at], stamps.layers()[at], a, b));
                }
            }
        }
    }
    assert!(
        stray.is_empty(),
        "{label}: {diff} differing pixels; non-rim samples: {stray:?}"
    );
}

#[test]
fn a_ground_outline_quad_matches_its_stamps_near_far_and_behind_the_eye() {
    common::gpu_test(|| {
        let index = green_index();
        let size = Offscreen::new(640, 480);
        let views = [
            (
                "near",
                [([-4.0, 4.0], [-4.0, -30.0], index)],
                stunt_core::contracts::CameraTransform {
                    eye: [0.0, 6.0, 2.0],
                    target: [0.0, 0.0, -18.0],
                    ..stunt_core::contracts::CameraTransform::default()
                },
            ),
            (
                "far",
                [([-30.0, 30.0], [-120.0, -120.2], index)],
                stunt_core::contracts::CameraTransform {
                    eye: [0.0, 12.0, 0.0],
                    target: [0.0, 0.0, -80.0],
                    ..stunt_core::contracts::CameraTransform::default()
                },
            ),
            (
                "behind_the_eye",
                [([-12.0, 12.0], [30.0, -80.0], index)],
                stunt_core::contracts::CameraTransform {
                    eye: [0.0, 4.0, 0.0],
                    target: [0.0, 0.0, -40.0],
                    ..stunt_core::contracts::CameraTransform::default()
                },
            ),
        ];
        for (label, tiles, view) in views {
            let scene = outlined_ground(&tiles);
            let (Some(stamps), Some(quads)) = (
                shoot_ground_mode(&scene, &view, size, Some(0)),
                shoot_ground_mode(&scene, &view, size, None),
            ) else {
                return;
            };
            let drawn = quads
                .layers()
                .iter()
                .filter(|&&layer| layer != stunt_render::LAYER_NONE)
                .count();
            assert!(drawn > 50, "{label}: only {drawn} non-sky pixels drawn");
            assert_matches_but_for_rim(label, &quads, &stamps, 2);
        }
    });
}

#[test]
fn a_ground_outline_quad_over_the_sky_and_under_a_later_fill_matches_stamps() {
    common::gpu_test(|| {
        let green = green_index();
        let grey = grey_index();
        // The first narrow tile's outline shows over the sky; the second tile covers its middle.
        let scene = outlined_ground(&[
            ([-300.0, 300.0], [-120.0, -120.2], green),
            ([-40.0, 40.0], [-100.0, -140.0], grey),
        ]);
        let view = stunt_core::contracts::CameraTransform {
            eye: [0.0, 12.0, 0.0],
            target: [0.0, 0.0, -80.0],
            ..stunt_core::contracts::CameraTransform::default()
        };
        let size = Offscreen::new(640, 480);
        let (Some(stamps), Some(quads)) = (
            shoot_ground_mode(&scene, &view, size, Some(0)),
            shoot_ground_mode(&scene, &view, size, None),
        ) else {
            return;
        };
        let (w, h) = (quads.width() as usize, quads.height() as usize);
        // On both outer columns, the thin tile's outline shows over the sky.
        for x in [w / 4, 3 * w / 4] {
            assert!(
                (0..h).any(|y| quads.layers()[y * w + x] != stunt_render::LAYER_NONE),
                "column {x} is all sky"
            );
        }
        // Down the centre, the later grey fill paints over the earlier green tile's outline.
        let green_only = outlined_ground(&[([-300.0, 300.0], [-120.0, -120.2], green)]);
        let Some(only_page) = shoot_ground_mode(&green_only, &view, size, None) else {
            return;
        };
        let row = (0..h)
            .find(|&y| only_page.layers()[y * w + w / 2] != stunt_render::LAYER_NONE)
            .expect("thin green tile at centre");
        assert_eq!(
            pixel(&quads, w / 2, row),
            pixel(&stamps, w / 2, row),
            "later fill at centre matches stamps"
        );
        assert_ne!(
            pixel(&quads, w / 2, row),
            pixel(&only_page, w / 2, row),
            "later fill covers the earlier outline"
        );
        assert_matches_but_for_rim("sky_and_cover", &quads, &stamps, 2);
    });
}

#[test]
fn a_ground_page_matches_with_the_ground_fallback_off_and_on() {
    common::gpu_test(|| {
        let green = green_index();
        let grey = grey_index();
        let scene = outlined_ground(&[
            ([-300.0, 300.0], [-20.0, -70.0], green),
            ([-220.0, 220.0], [-70.0, -130.0], grey),
            ([-160.0, 160.0], [-130.0, -130.2], green),
            ([-300.0, -120.0], [-40.0, -160.0], grey),
        ]);
        let view = stunt_core::contracts::CameraTransform {
            eye: [0.0, 18.0, 10.0],
            target: [0.0, 0.0, -80.0],
            ..stunt_core::contracts::CameraTransform::default()
        };
        let size = Offscreen::new(640, 480);
        let (Some(stamps), Some(quads)) = (
            shoot_ground_mode(&scene, &view, size, Some(0)),
            shoot_ground_mode(&scene, &view, size, None),
        ) else {
            return;
        };
        assert_matches_but_for_rim("fallback_off_vs_on", &quads, &stamps, 2);
    });
}

#[test]
fn a_ground_outline_quad_does_not_extend_past_its_ends() {
    common::gpu_test(|| {
        // At 1280x960 (s = 4), stamps reach 1.5 px past each horizontal end; a ground quad without
        // the major end cap stays strictly inside those columns instead of smearing past them.
        let scene = outlined_ground(&[([-5.0, 5.0], [-120.0, -120.2], green_index())]);
        let view = stunt_core::contracts::CameraTransform {
            eye: [0.0, 12.0, 0.0],
            target: [0.0, 0.0, -80.0],
            ..stunt_core::contracts::CameraTransform::default()
        };
        let size = Offscreen::new(1280, 960);
        let (Some(stamps), Some(quads)) = (
            shoot_ground_mode(&scene, &view, size, Some(0)),
            shoot_ground_mode(&scene, &view, size, None),
        ) else {
            return;
        };
        let span = |page: &RenderedPage| {
            let (w, h) = (page.width() as usize, page.height() as usize);
            let cols: Vec<usize> = (0..w)
                .filter(|&x| (0..h).any(|y| page.layers()[y * w + x] != stunt_render::LAYER_NONE))
                .collect();
            (*cols.first().expect("drawn"), *cols.last().expect("drawn"))
        };
        let (s_min, s_max) = span(&stamps);
        let (q_min, q_max) = span(&quads);
        assert!(
            q_min > s_min && q_max < s_max,
            "quad span {q_min}..={q_max} should lie strictly inside stamp span {s_min}..={s_max}"
        );
    });
}
