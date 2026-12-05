//! Pins the modern look's particle smoke (`smoke_particles` in `particles.rs`,
//! `vs_modern_smoke_card` in `mode13h.wgsl`): a smoke column draws in place of its cels in both
//! particle modes, a nearer wall hides it, its discs leave the planes alone, `Smoke::Cels` and
//! Mode 13h are untouched, and a tick draws the same twice.
//!
//! Each scene has one smoke column: an actor whose shape draws three clock-swept sprites of
//! `SMOKE.BIN`'s four cels stacked 4 m high.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common;
use crate::draw_order::film_looking_at;
use crate::modern::{FACET_INDEX, UNSHADED, facet, pixel};
use crate::modern_sprite::{block, orange};

use stunt_core::contracts::{
    ActorTransform, PaletteControls, ShapeSprite, SodModelIr, VisibilityCondition,
};
use stunt_core::scene::{FilmScene, SMOKE_CELS, SMOKE_SELECTOR};
use stunt_core::sprite::SpriteImage;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage, Smoke};

/// The column's shape id and a wall's.
const COLUMN: u16 = 0x3A80;
const WALL: u16 = 11;

/// The page's size.
const WIDTH: u32 = 320;
const HEIGHT: u32 = 240;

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

/// Each smoke cel as an all-orange block.
fn orange_cels() -> HashMap<u16, SpriteImage> {
    SMOKE_CELS.map(|id| (id, block(orange()))).into()
}

/// A scene seen from `eye` towards 2 m over the origin with the column at the origin (none
/// when `smoke` is off) and `others` (shape id, shape, position), the columns found
/// ([`FilmScene::with_smoke`]).
fn scene(
    eye: [f32; 3],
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
    let film = film_looking_at(eye, [0.0, 2.0, 0.0], actors, PaletteControls::default().sky);
    FilmScene::new(film, shapes, None)
        .with_images(images)
        .with_smoke()
}

/// `scene`'s tick 0 in `look` with `smoke`, every other effect off; `None` without a GPU.
fn shoot(scene: &FilmScene, look: Look, smoke: Smoke) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::new(WIDTH, HEIGHT),
        RenderOptions {
            look,
            effects: ModernEffects {
                smoke,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The pixels (column, row) whose colour differs between `a` and `b`.
fn differing(a: &RenderedPage, b: &RenderedPage) -> Vec<(usize, usize)> {
    let (w, h) = (a.width() as usize, a.height() as usize);
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| pixel(a, x, y) != pixel(b, x, y))
        .collect()
}

/// How many of `page`'s pixels are the orange cels' index.
fn orange_pixels(page: &RenderedPage) -> usize {
    page.indices().iter().filter(|&&i| i == orange()).count()
}

#[test]
fn the_smoke_draws_in_place_of_its_cels() {
    common::gpu_test(|| {
        let empty = scene([0.0, 2.0, 20.0], false, Vec::new(), orange_cels());
        let with = scene([0.0, 2.0, 20.0], true, Vec::new(), orange_cels());
        let Some(nothing) = shoot(&empty, Look::Modern, Smoke::Cels) else {
            return;
        };
        let cels = shoot(&with, Look::Modern, Smoke::Cels).unwrap();
        assert!(orange_pixels(&cels) > 500, "{}", orange_pixels(&cels));
        for mode in [Smoke::Particles, Smoke::Billboards] {
            let smoke = shoot(&with, Look::Modern, mode).unwrap();
            assert_eq!(orange_pixels(&smoke), 0, "{mode:?}: a cel still draws");
            assert!(
                differing(&nothing, &smoke).len() > 500,
                "{mode:?}: the smoke covers some hundreds of pixels"
            );
        }
    });
}

#[test]
fn a_nearer_wall_hides_the_smoke() {
    common::gpu_test(|| {
        // The wall 8 m nearer than the column, covering the page's left half.
        let wall = (WALL, facet(6.0, FACET_INDEX, UNSHADED), [-6.0, 0.0, 8.0]);
        let with = scene([0.0, 2.0, 20.0], true, vec![wall], HashMap::new());
        let Some(cels) = shoot(&with, Look::Modern, Smoke::Cels) else {
            return;
        };
        let wall_layer = stunt_render::LAYER_FIRST_ACTOR + 1;
        let covered: Vec<usize> = (cels.layers().iter().enumerate())
            .filter(|&(_, &l)| l == wall_layer)
            .map(|(i, _)| i)
            .collect();
        assert!(covered.len() > 1000, "the wall covers {}", covered.len());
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
        let with = scene([0.0, 2.0, 20.0], true, Vec::new(), HashMap::new());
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
        let with = scene([0.0, 2.0, 20.0], true, Vec::new(), orange_cels());
        let without = FilmScene::new(
            film_looking_at(
                [0.0, 2.0, 20.0],
                [0.0, 2.0, 0.0],
                vec![actor(0, COLUMN, [0.0; 3])],
                PaletteControls::default().sky,
            ),
            HashMap::from([(COLUMN, column())]),
            None,
        )
        .with_images(orange_cels());
        assert!(without.frame(0.0).smoke.is_empty());
        assert_eq!(with.frame(0.0).smoke.len(), 1);
        let Some(plain) = shoot(&without, Look::Modern, Smoke::Cels) else {
            return;
        };
        let cels = shoot(&with, Look::Modern, Smoke::Cels).unwrap();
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
        let with = scene([0.0, 2.0, 20.0], true, Vec::new(), HashMap::new());
        for mode in [Smoke::Particles, Smoke::Billboards] {
            let Some(first) = shoot(&with, Look::Modern, mode) else {
                return;
            };
            let second = shoot(&with, Look::Modern, mode).unwrap();
            assert_eq!(first.rgba(), second.rgba(), "{mode:?}");
        }
    });
}
