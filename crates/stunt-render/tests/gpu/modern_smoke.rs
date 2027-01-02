//! Pins the modern look's particle smoke (`smoke_particles` in `particles/mod.rs`,
//! `vs_modern_smoke_card` in `mode13h.wgsl`): a smoke column draws in place of its cels in both
//! particle modes, a nearer wall hides it, its discs leave the planes alone, `Smoke::Cels` and
//! Mode 13h are untouched, and a tick draws the same twice.
//!
//! Each scene has one smoke column: an actor whose shape draws three clock-swept sprites of
//! `SMOKE.BIN`'s four cels stacked 4 m high.
//!
//! The pages are small and each test opens one renderer per smoke mode it draws, so each stays
//! well inside the watchdog on a slow runner.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common::{self, TestRenderer};
use crate::draw_order::film_looking_at;
use crate::modern::{FACET_INDEX, OCEAN, UNSHADED, facet, green_index, pixel};
use crate::modern_sprite::{block, orange};

use stunt_core::contracts::{
    ActorTransform, PaletteControls, ShapeSprite, SodModelIr, VisibilityCondition,
};
use stunt_core::scene::{BlastSolid, FilmScene, SMOKE_CELS, SMOKE_SELECTOR};
use stunt_core::sprite::SpriteImage;
use stunt_render::{
    CameraController, Look, ModernEffects, Offscreen, RenderOptions, RenderedPage, Smoke,
};

/// The column's shape id and a wall's.
const COLUMN: u16 = 0x3A80;
const WALL: u16 = 11;

/// The page's size.
const WIDTH: u32 = 160;
const HEIGHT: u32 = 120;

/// Where every scene is seen from.
const EYE: [f32; 3] = [0.0, 2.0, 20.0];

fn actor(actor_id: u32, shape_id: u16, position_meters: [f32; 3]) -> ActorTransform {
    ActorTransform {
        actor_id,
        model_name: String::new(),
        shape_id,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters,
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    }
}

/// A smoke column: puffs 1.5, 2.5 and 1.5 m across at 0, 2 and 4 m up.
fn column() -> SodModelIr {
    let mut shape = SodModelIr::new("SMOKE");
    for (y, size) in [(0.0, 1.5), (2.0, 2.5), (4.0, 1.5)] {
        shape.sprites.push(ShapeSprite {
            anchor: [0.0, y, 0.0],
            size,
            selector: SMOKE_SELECTOR,
            frames: SMOKE_CELS.to_vec(),
            visibility: VisibilityCondition::Always,
        });
    }
    shape
}

/// Each smoke cel as an all-`index` block.
fn cels_of(index: u8) -> HashMap<u16, SpriteImage> {
    SMOKE_CELS.map(|id| (id, block(index))).into()
}

/// A scene seen from [`EYE`] towards 2 m over the origin with the column at the origin (none
/// when `smoke` is off) and `others` (shape id, shape, position), the columns found
/// ([`FilmScene::with_smoke`]).
fn scene(
    smoke: bool,
    others: Vec<(u16, SodModelIr, [f32; 3])>,
    images: HashMap<u16, SpriteImage>,
) -> FilmScene {
    let mut actors = Vec::new();
    let mut shapes = HashMap::new();
    if smoke {
        actors.push(actor(0, COLUMN, [0.0; 3]));
        shapes.insert(COLUMN, column());
    }
    for (id, (shape_id, ir, position)) in (1..).zip(others) {
        actors.push(actor(id, shape_id, position));
        shapes.insert(shape_id, ir);
    }
    let film = film_looking_at(EYE, [0.0, 2.0, 0.0], actors, PaletteControls::default().sky);
    FilmScene::new(film, shapes, None)
        .with_images(images)
        .with_smoke()
}

/// A renderer over `scene` in `look` with `smoke`, every other effect off; `None` without a GPU.
fn open(scene: &FilmScene, look: Look, smoke: Smoke) -> Option<TestRenderer> {
    open_with(scene, look, smoke, false)
}

/// [`open`], with cel shading when `cel`.
fn open_with(scene: &FilmScene, look: Look, smoke: Smoke, cel: bool) -> Option<TestRenderer> {
    common::gpu_or_skip_offscreen(
        scene,
        Offscreen::new(WIDTH, HEIGHT),
        RenderOptions {
            look,
            effects: ModernEffects {
                smoke,
                cel,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        },
    )
}

/// `scene`'s tick 0 drawn by a renderer opened for it in `look` with `smoke`; `None` without a
/// GPU.
fn shoot(scene: &FilmScene, look: Look, smoke: Smoke) -> Option<RenderedPage> {
    Some(open(scene, look, smoke)?.draw(&scene.frame(0.0)))
}

/// The pixels (column, row) whose colour differs between `a` and `b`.
fn differing(a: &RenderedPage, b: &RenderedPage) -> Vec<(usize, usize)> {
    let (w, h) = (a.width() as usize, a.height() as usize);
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| pixel(a, x, y) != pixel(b, x, y))
        .collect()
}

/// How many of `page`'s pixels are palette entry `index`.
fn count(page: &RenderedPage, index: u8) -> usize {
    page.indices().iter().filter(|&&i| i == index).count()
}

#[test]
fn the_smoke_draws_in_place_of_its_cels() {
    common::gpu_test(|| {
        // Found once: `orange` builds the film palette.
        let orange = orange();
        let empty = scene(false, Vec::new(), cels_of(orange));
        let with = scene(true, Vec::new(), cels_of(orange));
        let Some(mut renderer) = open(&with, Look::Modern, Smoke::Cels) else {
            return;
        };
        // The empty scene's frame has no actors, so the column's renderer draws it as its own
        // would.
        let nothing = renderer.draw(&empty.frame(0.0));
        assert_eq!(count(&nothing, orange), 0);
        let cels = renderer.draw(&with.frame(0.0));
        let cel_pixels = count(&cels, orange);
        assert!(cel_pixels > 125, "{cel_pixels}");
        for mode in [Smoke::Particles, Smoke::Billboards] {
            let smoke = shoot(&with, Look::Modern, mode).unwrap();
            assert_eq!(count(&smoke, orange), 0, "{mode:?}: a cel still draws");
            let covered = differing(&nothing, &smoke).len();
            assert!(
                covered > 125,
                "{mode:?}: the smoke covers only {covered} pixels"
            );
        }
    });
}

/// The bloom mask lives in the scene's alpha; the page keeps none of it.
#[test]
fn every_page_pixel_is_opaque_under_smoke() {
    common::gpu_test(|| {
        let with = scene(true, Vec::new(), cels_of(orange()));
        for bloom in [false, true] {
            let Some(mut renderer) = common::gpu_or_skip_offscreen(
                &with,
                Offscreen::new(WIDTH, HEIGHT),
                RenderOptions {
                    look: Look::Modern,
                    effects: ModernEffects {
                        smoke: Smoke::Billboards,
                        bloom,
                        ..ModernEffects::default()
                    },
                    ..RenderOptions::default()
                },
            ) else {
                return;
            };
            let page = renderer.draw(&with.frame(0.0));
            assert!(
                page.rgba().chunks_exact(4).all(|p| p[3] == 255),
                "bloom {bloom}: a see-through pixel"
            );
        }
    });
}

#[test]
fn a_nearer_wall_hides_the_smoke() {
    common::gpu_test(|| {
        // The wall 8 m nearer than the column, covering the page's left half.
        let wall = (WALL, facet(6.0, FACET_INDEX, UNSHADED), [-6.0, 0.0, 8.0]);
        let with = scene(true, vec![wall], HashMap::new());
        let Some(cels) = shoot(&with, Look::Modern, Smoke::Cels) else {
            return;
        };
        let wall_layer = stunt_render::LAYER_FIRST_ACTOR + 1;
        let covered: Vec<usize> = (cels.layers().iter().enumerate())
            .filter(|&(_, &l)| l == wall_layer)
            .map(|(i, _)| i)
            .collect();
        assert!(covered.len() > 250, "the wall covers {}", covered.len());
        for mode in [Smoke::Particles, Smoke::Billboards] {
            let smoke = shoot(&with, Look::Modern, mode).unwrap();
            let w = WIDTH as usize;
            for &i in &covered {
                let (x, y) = (i % w, i / w);
                assert_eq!(
                    pixel(&cels, x, y),
                    pixel(&smoke, x, y),
                    "{mode:?} ({x}, {y})"
                );
            }
            // The smoke still shows right of the wall.
            assert!(
                differing(&cels, &smoke)
                    .iter()
                    .any(|&(x, _)| x > WIDTH as usize / 2),
                "{mode:?}"
            );
        }
    });
}

#[test]
fn the_smoke_discs_leave_the_planes_alone() {
    common::gpu_test(|| {
        let with = scene(true, Vec::new(), HashMap::new());
        let Some(cels) = shoot(&with, Look::Modern, Smoke::Cels) else {
            return;
        };
        let discs = shoot(&with, Look::Modern, Smoke::Billboards).unwrap();
        assert!(!differing(&cels, &discs).is_empty());
        assert_eq!(cels.layers(), discs.layers());
        assert_eq!(cels.indices(), discs.indices());
        // The spheres are opaque and write the column's layer.
        let spheres = shoot(&with, Look::Modern, Smoke::Particles).unwrap();
        assert!(spheres.layers().contains(&stunt_render::LAYER_FIRST_ACTOR));
    });
}

#[test]
fn cels_and_mode_13h_are_untouched_by_the_smoke() {
    common::gpu_test(|| {
        let orange = cels_of(orange());
        let with = scene(true, Vec::new(), orange.clone());
        let without = FilmScene::new(
            film_looking_at(
                EYE,
                [0.0, 2.0, 0.0],
                vec![actor(0, COLUMN, [0.0; 3])],
                PaletteControls::default().sky,
            ),
            HashMap::from([(COLUMN, column())]),
            None,
        )
        .with_images(orange);
        assert!(without.frame(0.0).smoke.is_empty());
        assert_eq!(with.frame(0.0).smoke.len(), 1);
        // The two scenes differ only in the frames they hand the renderer.
        let Some(mut renderer) = open(&with, Look::Modern, Smoke::Cels) else {
            return;
        };
        let plain = renderer.draw(&without.frame(0.0));
        let cels = renderer.draw(&with.frame(0.0));
        assert_eq!(plain.rgba(), cels.rgba());
        let before = shoot(&without, Look::Mode13h, Smoke::Cels).unwrap();
        for mode in [Smoke::Particles, Smoke::Billboards] {
            let after = shoot(&with, Look::Mode13h, mode).unwrap();
            assert_eq!(before.rgba(), after.rgba(), "{mode:?}");
            assert_eq!(before.indices(), after.indices(), "{mode:?}");
            assert_eq!(before.layers(), after.layers(), "{mode:?}");
        }
    });
}

#[test]
fn a_smoke_tick_draws_the_same_twice() {
    common::gpu_test(|| {
        let with = scene(true, Vec::new(), HashMap::new());
        for mode in [Smoke::Particles, Smoke::Billboards] {
            let Some(first) = shoot(&with, Look::Modern, mode) else {
                return;
            };
            let second = shoot(&with, Look::Modern, mode).unwrap();
            assert_eq!(first.rgba(), second.rgba(), "{mode:?}");
        }
    });
}

/// The wall far behind the column, filling the view.
const BACKING: u16 = 12;

/// Rows through the thick of the column, and rows above it.
const IN_SMOKE: std::ops::Range<usize> = 50..70;
const CLEAR: std::ops::Range<usize> = 22..32;

/// A green wall, unlike the backings and the smoke, as ink draws no line between surfaces of one
/// colour: its half-width, depth and left edge's `x`.
type Edge = (f32, f32, f32);

/// The cel page of the column (none when `smoke` is off) before a backing wall in `backing`,
/// with the wall `edge` when given; `None` without a GPU.
fn inked(smoke: bool, backing: u8, edge: Option<Edge>) -> Option<RenderedPage> {
    let scene = walls(smoke, backing, edge);
    Some(open_with(&scene, Look::Modern, Smoke::Billboards, true)?.draw(&scene.frame(0.0)))
}

/// [`inked`]'s scene.
fn walls(smoke: bool, backing: u8, edge: Option<Edge>) -> FilmScene {
    let mut others = vec![(BACKING, facet(30.0, backing, UNSHADED), [0.0, 2.0, -14.0])];
    if let Some((s, z, left)) = edge {
        others.push((WALL, facet(s, green_index(), UNSHADED), [left + s, 2.0, z]));
    }
    scene(smoke, others, HashMap::new())
}

/// The wall behind the column, its left edge behind the thick of the smoke.
const HIDDEN: Edge = (8.0, -8.0, 0.0);

fn brightness(page: &RenderedPage, x: usize, y: usize) -> f32 {
    pixel(page, x, y).iter().map(|&c| f32::from(c)).sum()
}

/// The column of pixels just beyond the wall's left edge on `edged`, which holds the wall.
fn beyond_edge(edged: &RenderedPage) -> usize {
    // The wall is the actor after the column and the backing.
    let wall = stunt_render::LAYER_FIRST_ACTOR + 2;
    let row = CLEAR.start * WIDTH as usize;
    (0..WIDTH as usize)
        .find(|x| edged.layers()[row + x] == wall)
        .expect("the wall")
        - 1
}

/// The share of its brightness the pixel at (`x`, `y`) loses from `plain` to `edged`.
fn lost(plain: &RenderedPage, edged: &RenderedPage, x: usize, y: usize) -> f32 {
    1.0 - brightness(edged, x, y) / brightness(plain, x, y)
}

/// The mean of [`lost`] beyond the edge over `rows`.
fn mean_lost(plain: &RenderedPage, edged: &RenderedPage, rows: std::ops::Range<usize>) -> f32 {
    let (x, count) = (beyond_edge(edged), rows.len() as f32);
    rows.map(|y| lost(plain, edged, x, y)).sum::<f32>() / count
}

#[test]
fn smoke_hides_the_ink_of_what_is_behind_it() {
    common::gpu_test(|| {
        let (Some(plain), Some(edged)) = (
            inked(true, FACET_INDEX, None),
            inked(true, FACET_INDEX, Some(HIDDEN)),
        ) else {
            return;
        };
        let clear = mean_lost(&plain, &edged, CLEAR);
        let hidden = mean_lost(&plain, &edged, IN_SMOKE);
        assert!(clear > 0.2, "no line clear of the smoke: {clear}");
        assert!(hidden < clear / 2.0, "the line shows: {hidden} of {clear}");
    });
}

#[test]
fn an_object_before_smoke_keeps_its_outline() {
    common::gpu_test(|| {
        let (Some(plain), Some(edged)) = (
            inked(true, FACET_INDEX, None),
            inked(true, FACET_INDEX, Some((8.0, 8.0, 0.0))),
        ) else {
            return;
        };
        // The pixels beyond the edge show the smoke, but the line belongs to the wall before it.
        let kept = mean_lost(&plain, &edged, IN_SMOKE);
        assert!(kept > 0.2, "the outline is gone: {kept}");
    });
}

#[test]
fn overlapping_discs_hide_ink_by_their_combined_opacity() {
    common::gpu_test(|| {
        let (Some(plain), Some(other), Some(bare), Some(other_bare)) = (
            inked(true, FACET_INDEX, None),
            inked(true, OCEAN, None),
            inked(false, FACET_INDEX, None),
            inked(false, OCEAN, None),
        ) else {
            return;
        };
        let (mut expected, mut found, mut pixels) = (0.0, 0.0, 0);
        // Edges from the middle of the column out to its rim, where the smoke is thin.
        for left in [-1.6, -1.3, 1.5, 1.8] {
            let Some(edged) = inked(true, FACET_INDEX, Some((8.0, -8.0, left))) else {
                return;
            };
            let x = beyond_edge(&edged);
            let clear = mean_lost(&plain, &edged, CLEAR);
            for y in CLEAR.end..90 {
                // What the discs let through over the line's owner, the wall's pixel beside it:
                // how much of the backing's change reaches the page there.
                let change = brightness(&bare, x + 1, y) - brightness(&other_bare, x + 1, y);
                assert!(change.abs() > 60.0, "the backings look alike: {change}");
                let through =
                    (brightness(&plain, x + 1, y) - brightness(&other, x + 1, y)) / change;
                if (0.2..0.8).contains(&through) {
                    expected += through;
                    found += lost(&plain, &edged, x, y) / clear;
                    pixels += 1;
                }
            }
        }
        assert!(pixels >= 8, "{pixels} pixels of thin smoke");
        let (expected, found) = (expected / pixels as f32, found / pixels as f32);
        assert!(
            (found - expected).abs() < 0.05,
            "{found} of the line left, {expected} of the scene, over {pixels} pixels"
        );
    });
}

#[test]
fn a_frame_without_smoke_keeps_its_ink() {
    common::gpu_test(|| {
        let with = walls(true, FACET_INDEX, Some(HIDDEN));
        let without = walls(false, FACET_INDEX, Some(HIDDEN));
        let (Some(mut renderer), Some(fresh)) = (
            open_with(&with, Look::Modern, Smoke::Billboards, true),
            inked(false, FACET_INDEX, Some(HIDDEN)),
        ) else {
            return;
        };
        renderer.draw(&with.frame(0.0));
        let after = renderer.draw(&without.frame(0.0));
        assert_eq!(after.rgba(), fresh.rgba());
    });
}

#[test]
fn smoke_covers_an_earlier_actor_but_not_a_later_one_or_through_a_wall() {
    common::gpu_test(|| {
        // A small square between the eye and the column.
        let square = (WALL, facet(1.0, FACET_INDEX, UNSHADED), [0.0, 2.0, 4.0]);
        let film = scene(true, vec![square], HashMap::new());
        let half = |z: f32| BlastSolid::aligned([-1.0, 1.0, z - 0.1], [1.0, 3.0, z + 0.1]);
        for smoke in [Smoke::Billboards, Smoke::Particles] {
            let Some(mut test) = open(&film, Look::Modern, smoke) else {
                return;
            };
            // A synthetic film has no paint order, so the square's box is put in by hand.
            let later = film.frame(0.0);
            let hidden = test.draw(&later);
            let mut earlier = film.frame(0.0);
            earlier.smoke[0].earlier = vec![half(4.0)];
            let covering = test.draw(&earlier);
            assert!(
                !differing(&hidden, &covering).is_empty(),
                "{smoke:?}: the smoke does not cover the earlier actor"
            );
            let mut walled = film.frame(0.0);
            walled.smoke[0].earlier = vec![half(4.0)];
            // A wall between the column and the square, as `sight` would hold it.
            walled.smoke[0].sight =
                vec![BlastSolid::aligned([-20.0, -20.0, 2.0], [20.0, 20.0, 2.2])];
            assert!(
                differing(&hidden, &test.draw(&walled)).is_empty(),
                "{smoke:?}: the smoke crossed a wall"
            );
            let mut painted_later = earlier.clone();
            painted_later.smoke[0].later = vec![half(4.0)];
            assert!(
                differing(&hidden, &test.draw(&painted_later)).is_empty(),
                "{smoke:?}: the smoke covers a later actor"
            );
            // A view a centimetre off the film's is a free camera: true depth.
            let mut free = CameraController::default();
            let mut view = later.view;
            view.eye[0] += 0.01;
            free.set_authored_transform(view);
            assert!(
                differing(
                    &test.draw_with(&later, Some(&free)),
                    &test.draw_with(&earlier, Some(&free)),
                )
                .is_empty(),
                "{smoke:?}: a free camera moved the smoke"
            );
        }
    });
}
