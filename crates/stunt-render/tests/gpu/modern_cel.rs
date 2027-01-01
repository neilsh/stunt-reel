//! Pins cel shading (`ModernEffects::cel`): an ink line runs round a facet's silhouette
//! against another colour,
//! flat surfaces away from an edge get none, the planes are untouched and the other looks ignore
//! it.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_looking_at, push_mesh, vertex};
use crate::modern::{FACET_INDEX, OCEAN, flat_world, green_index, pixel, preshaded, shoot_page};
use crate::modern_lamps::dot_shape;
use crate::scene_renderer::world_of;

use std::collections::HashMap;
use stunt_core::contracts::{
    NodeKind, SCENERY_PROP, SodModelIr, SodVertex, VERTEX_FLAG_NO_OUTLINE, VisibilityCondition,
};
use stunt_core::scene::FilmScene;
use stunt_core::world::{GROUND_NODE, PropRun};
use stunt_render::{LAYER_NONE, Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

/// The sum of a pixel's channels.
fn brightness(rgb: [u8; 3]) -> u32 {
    rgb.iter().map(|&c| u32::from(c)).sum()
}

/// A mesh of preshaded parallelograms facing a camera 10 m off, each `[left, top, width, height,
/// lean]` in pixels of a `page` that shows `scale` pixels a metre; `lean` moves the top edge right of
/// the foot, so a `lean` of `height` makes a 45 degree bar `width` pixels across.
fn bars(page: Offscreen, scale: [f32; 2], bars: &[[i32; 5]]) -> SodModelIr {
    let centre = [page.size.width as f32 / 2.0, page.size.height as f32 / 2.0];
    let mut ir = preshaded(FACET_INDEX);
    // No outlines, which would widen a bar.
    let template = SodVertex {
        flags: ir.vertices[0].flags | VERTEX_FLAG_NO_OUTLINE,
        ..ir.vertices[0]
    };
    ir = SodModelIr::new("BARS");
    for &[left, top, width, height, lean] in bars {
        let first = u32::try_from(ir.vertices.len()).unwrap();
        let at = |x: i32, y: i32| SodVertex {
            position: [
                (x as f32 - centre[0]) / scale[0],
                (centre[1] - y as f32) / scale[1],
                0.0,
            ],
            ..template
        };
        ir.vertices.extend([
            at(left, top + height),
            at(left + lean, top),
            at(left + lean + width, top),
            at(left + width, top + height),
        ]);
        let indices = [0, 1, 2, 0, 2, 3].map(|i| i + first);
        push_mesh(&mut ir, "BAR", 4, &indices, false);
    }
    ir
}

/// Pixels a metre across and down a `page` at the camera of [`bars`], from a 4 m square.
fn pixels_a_metre(page: Offscreen) -> Option<[f32; 2]> {
    let square = shoot_page(preshaded(FACET_INDEX), 10.0, ModernEffects::default(), page)?;
    let (width, height) = (square.width() as usize, square.height() as usize);
    let covered = |x: usize, y: usize| square.layers()[y * width + x] != LAYER_NONE;
    let across = (0..width).filter(|&x| covered(x, height / 2)).count();
    let down = (0..height).filter(|&y| covered(width / 2, y)).count();
    Some([across as f32 / 4.0, down as f32 / 4.0])
}

#[test]
fn cel_shading_does_not_darken_a_thin_foreground_post() {
    common::gpu_test(|| {
        // Ink is 1 pixel wide on the first page and 2 on the second.
        for (page, width) in [
            (Offscreen::new(640, 480), 1),
            (Offscreen::new(1024, 768), 2),
        ] {
            let Some(scale) = pixels_a_metre(page) else {
                return;
            };
            let top = 100;
            let tall = 120;
            let posts = [
                [100, top, width, tall, 0],
                [140, top, 2 * width, tall, 0],
                // A 45 degree bar.
                [180, top, width, tall, tall],
                [180 + 3 * tall / 2, top, 2 * width, tall, tall],
            ];
            // Level bars, `width` and `2 * width` rows thick, and a slab too wide to be a post.
            let rails = [[100, 260, tall, width, 0], [100, 290, tall, 2 * width, 0]];
            let slab = [300, 260, 3 * width + 2, tall, 0];
            let model = bars(page, scale, &[&posts[..], &rails[..], &[slab]].concat());
            let cel = ModernEffects {
                cel: true,
                ..ModernEffects::default()
            };
            let (Some(plain), Some(inked)) = (
                shoot_page(model.clone(), 10.0, ModernEffects::default(), page),
                shoot_page(model, 10.0, cel, page),
            ) else {
                return;
            };
            let (w, h) = (plain.width() as usize, plain.height() as usize);
            let covered = |x: usize, y: usize| plain.layers()[y * w + x] != LAYER_NONE;
            // The posts' middle rows and the rails' middle columns: a bar's ends keep a line.
            let thin = (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    let post = (130..190).contains(&y) && covered(x, y);
                    let rail = (130..190).contains(&x) && (250..310).contains(&y) && covered(x, y);
                    post || rail
                })
                .collect::<Vec<_>>();
            let expected = 60 * (1 + 2 + 1 + 2 + 1 + 2) * width as usize;
            assert_eq!(thin.len(), expected, "the bars are not the sizes asked for");
            for (x, y) in thin {
                let (a, b) = (pixel(&plain, x, y), pixel(&inked, x, y));
                assert!(
                    brightness(b) * 50 >= brightness(a) * 49,
                    "width {width}: ({x}, {y}) went from {a:?} to {b:?}"
                );
            }
            // The slab keeps its line on both sides of each edge.
            let y = 320;
            let left = (290..340).find(|&x| covered(x, y)).expect("the slab");
            let right = (290..340).rfind(|&x| covered(x, y)).expect("the slab");
            for x in [left - 1, left, right, right + 1] {
                let (a, b) = (pixel(&plain, x, y), pixel(&inked, x, y));
                assert!(
                    brightness(b) * 10 < brightness(a) * 9,
                    "width {width}: no line at column {x}: {a:?} to {b:?}"
                );
            }
        }
    });
}

/// A wall `(index, left, right, deeper)`: palette entry `index` over columns `left..right` of the
/// page, `deeper` metres further off than 10 m.
type Wall = (u8, i32, i32, f32);

/// The brightness each pixel of the middle row's columns 310 to 330 loses to cel shading over
/// `walls`, as a share, from a 640x480 page 10 m off; `None` without a GPU.
fn ink_over(walls: &[Wall]) -> Option<Vec<f32>> {
    const FAR: f32 = 10.0;
    let page = Offscreen::new(640, 480);
    let scale = pixels_a_metre(page)?;
    let mut ir = SodModelIr::new("WALLS");
    for &(index, left, right, deeper) in walls {
        let first = u32::try_from(ir.vertices.len()).unwrap();
        let mut template = preshaded(index).vertices[0];
        template.flags |= VERTEX_FLAG_NO_OUTLINE;
        let spread = (FAR + deeper) / FAR;
        let at = |x: i32, y: f32| SodVertex {
            position: [(x - 320) as f32 / scale[0] * spread, y * spread, -deeper],
            ..template
        };
        ir.vertices.extend([
            at(left, -1.0),
            at(left, 1.0),
            at(right, 1.0),
            at(right, -1.0),
        ]);
        let indices = [0, 1, 2, 0, 2, 3].map(|i| i + first);
        push_mesh(&mut ir, "WALL", 4, &indices, false);
    }
    let cel = ModernEffects {
        cel: true,
        ..ModernEffects::default()
    };
    let plain = shoot_page(ir.clone(), FAR, ModernEffects::default(), page)?;
    let inked = shoot_page(ir, FAR, cel, page)?;
    let y = plain.height() as usize / 2;
    Some(
        (310..330)
            .map(|x| {
                1.0 - brightness(pixel(&inked, x, y)) as f32
                    / brightness(pixel(&plain, x, y)) as f32
            })
            .collect(),
    )
}

#[test]
fn cel_shading_inks_a_step_only_between_two_colours() {
    common::gpu_test(|| {
        // A wall in front of one 1 m, 10% of the distance, further off.
        for (behind, lined) in [(FACET_INDEX, false), (OCEAN, true)] {
            let walls = [(FACET_INDEX, 200, 320, 0.0), (behind, 300, 440, 1.0)];
            let Some(lost) = ink_over(&walls) else {
                return;
            };
            let most = lost.iter().copied().fold(0.0, f32::max);
            assert_eq!(most > 0.1, lined, "entry {behind} behind: {lost:?}");
        }
    });
}

#[test]
fn cel_shading_inks_a_gap_between_walls_of_one_colour() {
    common::gpu_test(|| {
        // Two walls of one colour, a pixel apart, before another colour.
        let walls = [
            (FACET_INDEX, 200, 320, 0.0),
            (FACET_INDEX, 321, 440, 0.0),
            (OCEAN, 300, 340, 1.0),
        ];
        let Some(lost) = ink_over(&walls) else {
            return;
        };
        assert!(lost[10] > 0.1, "no line in the gap: {lost:?}");
    });
}

/// Whether ink darkens the crest of a convex fold 10 m off that faces the camera. Each side of the
/// crest falls away so that the depth buffer drops by its `drop`, as a share, in the first pixel;
/// a side with a drop of 0 faces the camera.
fn fold_takes_ink(drop: [f32; 2]) -> Option<bool> {
    // Pixels each side of the crest, and the camera's distance.
    const WIDE: f32 = 3.0;
    const FAR: f32 = 10.0;
    let page = Offscreen::new(640, 480);
    let scale = pixels_a_metre(page)?;
    let template = preshaded(FACET_INDEX).vertices[0];
    let mut ir = SodModelIr::new("FOLD");
    // A corner `x` pixels right of the crest's pixel centre and `y` above it, `deeper` metres
    // behind the crest.
    let at = |x: f32, y: f32, deeper: f32| {
        let spread = (FAR + deeper) / FAR;
        SodVertex {
            position: [
                (x + 0.5) / scale[0] * spread,
                y / scale[1] * spread,
                -deeper,
            ],
            ..template
        }
    };
    // The depth buffer is affine across a face on screen, so the far edge's drop is `WIDE` times
    // the first pixel's.
    let [left, right] = drop.map(|drop| FAR * WIDE * drop / (1.0 - WIDE * drop));
    // The two faces differ in colour, as a crease between faces of one takes no line, so the crest
    // has its vertices twice.
    let second = |x: f32, y: f32, deeper: f32| SodVertex {
        palette_index: OCEAN,
        ..at(x, y, deeper)
    };
    ir.vertices = vec![
        at(-WIDE, -100.0, left),
        at(-WIDE, 100.0, left),
        at(0.0, 100.0, 0.0),
        at(0.0, -100.0, 0.0),
        second(0.0, -100.0, 0.0),
        second(0.0, 100.0, 0.0),
        second(WIDE, 100.0, right),
        second(WIDE, -100.0, right),
    ];
    push_mesh(
        &mut ir,
        "FOLD",
        8,
        &[0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7],
        false,
    );
    let cel = ModernEffects {
        cel: true,
        ..ModernEffects::default()
    };
    let plain = shoot_page(ir.clone(), FAR, ModernEffects::default(), page)?;
    let inked = shoot_page(ir, FAR, cel, page)?;
    let y = plain.height() as usize / 2;
    let x = plain.width() as usize / 2;
    let (a, b) = (pixel(&plain, x, y), pixel(&inked, x, y));
    assert!(plain.layers()[y * plain.width() as usize + x] != LAYER_NONE);
    Some(brightness(b) * 100 < brightness(a) * 92)
}

#[test]
fn cel_shading_inks_a_fold_only_past_the_crease_threshold() {
    common::gpu_test(|| {
        // One face toward the camera, the other falling by less than the threshold's start, then
        // by more than its end; and a ridge falling both ways by less than a silhouette's step.
        for (drop, lined) in [
            ([0.0, 0.045], false),
            ([0.0, 0.14], true),
            ([0.028, 0.028], false),
        ] {
            let Some(took) = fold_takes_ink(drop) else {
                return;
            };
            assert_eq!(took, lined, "a fold dropping {drop:?}");
        }
    });
}

/// The darkest pixel along the middle row, as its brightness.
fn darkest_in_middle_row(page: &RenderedPage) -> u32 {
    let y = page.height() as usize / 2;
    (0..page.width() as usize)
        .map(|x| brightness(pixel(page, x, y)))
        .min()
        .expect("a row")
}

#[test]
fn cel_shading_inks_a_silhouette_and_leaves_flat_surfaces() {
    common::gpu_test(|| {
        let page = Offscreen::new(640, 480);
        let cel = ModernEffects {
            cel: true,
            ..ModernEffects::default()
        };
        let (Some(plain), Some(inked)) = (
            shoot_page(preshaded(FACET_INDEX), 10.0, ModernEffects::default(), page),
            shoot_page(preshaded(FACET_INDEX), 10.0, cel, page),
        ) else {
            return;
        };
        assert!(
            darkest_in_middle_row(&inked) * 5 < darkest_in_middle_row(&plain) * 4,
            "no line round the facet"
        );
        // The facet's centre and the sky's top row are far from any edge.
        for (x, y) in [(320, 240), (10, 10)] {
            let (a, b) = (pixel(&plain, x, y), pixel(&inked, x, y));
            assert!(
                brightness(b) * 10 >= brightness(a) * 9,
                "({x}, {y}) went from {a:?} to {b:?}"
            );
        }
        assert_eq!(plain.indices(), inked.indices(), "the index plane changed");
        assert_eq!(plain.layers(), inked.layers(), "the layer plane changed");
        assert_eq!(plain.shapes(), inked.shapes(), "the shape plane changed");
    });
}

#[test]
fn cel_shading_inks_a_facet_that_is_all_decal() {
    common::gpu_test(|| {
        // The colour passes write a decal's depth only behind it: the ink depth pass writes it at
        // the decal for the lines.
        let page = Offscreen::new(640, 480);
        let mut decal = preshaded(FACET_INDEX);
        for node in &mut decal.nodes {
            if let NodeKind::Mesh { is_decal, .. } = &mut node.kind {
                *is_decal = true;
            }
        }
        let cel = ModernEffects {
            cel: true,
            ..ModernEffects::default()
        };
        let (Some(plain), Some(inked)) = (
            shoot_page(decal.clone(), 10.0, ModernEffects::default(), page),
            shoot_page(decal, 10.0, cel, page),
        ) else {
            return;
        };
        assert!(
            darkest_in_middle_row(&inked) * 5 < darkest_in_middle_row(&plain) * 4,
            "no line round the decal"
        );
    });
}

#[test]
fn cel_shading_inks_round_a_decal_lamps_core() {
    common::gpu_test(|| {
        // The ink depth pass discards what the colour pass does, so a lamp's quad gives depth
        // over its core alone: no line at the quad's edge.
        let page = Offscreen::new(2560, 1920);
        let mut lamp = dot_shape();
        for node in &mut lamp.nodes {
            if let NodeKind::Mesh { is_decal, .. } = &mut node.kind {
                *is_decal = true;
            }
        }
        let cel = ModernEffects {
            cel: true,
            ..ModernEffects::default()
        };
        let (Some(plain), Some(inked)) = (
            shoot_page(lamp.clone(), 4.0, ModernEffects::default(), page),
            shoot_page(lamp, 4.0, cel, page),
        ) else {
            return;
        };
        let (width, height) = (plain.width() as usize, plain.height() as usize);
        // How far from the page's centre, where the lamp is, the pixels that `pick` picks reach.
        let reach = |pick: &dyn Fn(usize, usize) -> bool| {
            (0..height)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .filter(|&(x, y)| pick(x, y))
                .map(|(x, y)| x.abs_diff(width / 2).max(y.abs_diff(height / 2)))
                .max()
        };
        let core = reach(&|x, y| plain.layers()[y * width + x] != LAYER_NONE).expect("a core");
        let inked_reach = reach(&|x, y| pixel(&plain, x, y) != pixel(&inked, x, y))
            .expect("no ink round the core");
        // The quad is 1 / `LAMP_CORE_RADIUS`, nearly three, times as wide as the core, and the
        // ink line round the core is a few pixels wide.
        assert!(core >= 4, "the core is too small to tell: {core}");
        assert!(
            inked_reach <= core * 3,
            "ink {inked_reach} pixels out, round a core of {core}"
        );
    });
}

#[test]
fn the_other_looks_ignore_cel_shading() {
    common::gpu_test(|| {
        let page = Offscreen::new(320, 200);
        let cel = ModernEffects {
            cel: true,
            ..ModernEffects::default()
        };
        for look in [Look::Mode13h, Look::Diagnostic] {
            let (Some(plain), Some(with)) = (
                crate::modern::shoot_sky_with(
                    [0.0, 0.0, -1.0],
                    look,
                    0x4000,
                    ModernEffects::default(),
                    page,
                ),
                crate::modern::shoot_sky_with([0.0, 0.0, -1.0], look, 0x4000, cel, page),
            ) else {
                return;
            };
            assert!(plain.rgba() == with.rgba(), "{look:?} changed");
        }
    });
}

/// Flat ground of the game's own props 600 m wide, a tile between each pair of `edges` (z, near
/// to far), under a camera 12 m up looking 80 m ahead. Not terrain, whose outlines the viewer
/// looks drop.
fn tiled_ground(edges: &[[f32; 2]]) -> FilmScene {
    let index = green_index();
    let corners =
        |[near, far]: [f32; 2]| [[-300.0, far], [300.0, far], [300.0, near], [-300.0, near]];
    let mut ir = flat_world(corners(edges[0]), index, SCENERY_PROP);
    let root = ir.root_nodes[0];
    for &edge in &edges[1..] {
        let vertex_offset = u32::try_from(ir.vertices.len()).unwrap();
        let index_offset = u32::try_from(ir.indices.len()).unwrap();
        ir.vertices.extend(
            corners(edge).map(|[x, z]| vertex([x, 0.0, z], [0.0, 1.0, 0.0], index, SCENERY_PROP)),
        );
        ir.indices
            .extend([0, 1, 2, 0, 2, 3].map(|i| i + vertex_offset));
        ir.allocate_node(
            GROUND_NODE,
            Some(root),
            glam::Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset,
                vertex_count: 4,
                index_offset,
                index_count: 6,
                is_decal: false,
            },
        );
    }
    let film = film_looking_at([0.0, 12.0, 0.0], [0.0, 0.0, -80.0], Vec::new(), 0x002D);
    // The game's own shapes, whose outlines the modern look keeps whole.
    let mut world = world_of(ir);
    world.prop_runs = vec![PropRun {
        first: 0,
        end: u32::try_from(world.ir.vertices.len()).unwrap(),
        shape: 4,
        authored: false,
    }];
    FilmScene::new(film, HashMap::new(), Some(world))
}

/// `scene` in the modern look on a 640x480 page, where a ground outline has four brush stamps.
fn shoot_ground(scene: &FilmScene, cel: bool) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::new(640, 480),
        RenderOptions {
            look: Look::Modern,
            effects: ModernEffects {
                cel,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

#[test]
fn cel_shading_leaves_the_seams_between_ground_tiles() {
    common::gpu_test(|| {
        let scene = tiled_ground(&[
            [300.0, -60.0],
            [-60.0, -130.0],
            [-130.0, -180.0],
            [-180.0, -250.0],
            [-250.0, -2000.0],
        ]);
        let (Some(plain), Some(inked)) = (shoot_ground(&scene, false), shoot_ground(&scene, true))
        else {
            return;
        };
        let (width, height) = (plain.width() as usize, plain.height() as usize);
        let horizon = (0..height)
            .find(|&y| plain.layers()[y * width + width / 2] != LAYER_NONE)
            .expect("ground");
        // Below the far edge's own line.
        for y in horizon + 8..height {
            let (a, b) = (pixel(&plain, width / 2, y), pixel(&inked, width / 2, y));
            assert!(
                brightness(b) * 50 >= brightness(a) * 49,
                "row {y} went from {a:?} to {b:?}"
            );
        }
    });
}

#[test]
fn a_ground_outline_wider_than_its_tile_shows_over_the_sky() {
    common::gpu_test(|| {
        // 20 cm of ground 120 m off covers a tenth of a row: its outline is what shows.
        let scene = tiled_ground(&[[-120.0, -120.2]]);
        let Some(page) = shoot_ground(&scene, false) else {
            return;
        };
        let (width, height) = (page.width() as usize, page.height() as usize);
        for x in [width / 4, width / 2, 3 * width / 4] {
            assert!(
                (0..height).any(|y| page.layers()[y * width + x] != LAYER_NONE),
                "column {x} is all sky"
            );
        }
    });
}
