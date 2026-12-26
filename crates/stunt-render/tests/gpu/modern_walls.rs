//! The modern look's windows on walls.

use crate::common;
use crate::modern::{DETAIL, pixel, shoot_scene_at, wall_scene_under, windowed_wall};
use stunt_core::contracts::{SCENERY_PROP, WindowMode};
use stunt_core::scene::FilmScene;
use stunt_render::{Look, ModernEffects};

/// A scenery prop wall 80 m wide and `height` tall facing the camera 60 m ahead, in palette
/// `index`, over the sky.
fn wall_scene(index: u8, height: f32) -> FilmScene {
    wall_scene_under(index, height, 0x002D)
}

/// How many prop pixels surface detail changes in `scene`, and how many prop pixels it shows.
fn detail_changed_wall(scene: &FilmScene) -> Option<(usize, usize)> {
    let off = shoot_scene_at(scene, Look::Modern, ModernEffects::default(), 25.0)?;
    let on = shoot_scene_at(scene, Look::Modern, DETAIL, 25.0)?;
    let width = off.width() as usize;
    let wall: Vec<usize> = (0..off.layers().len())
        .filter(|&n| off.layers()[n] == u32::from(SCENERY_PROP))
        .collect();
    let changed = wall
        .iter()
        .filter(|&&n| pixel(&off, n % width, n / width) != pixel(&on, n % width, n / width))
        .count();
    Some((changed, wall.len()))
}

#[test]
fn detail_puts_windows_only_on_walls_that_ask_for_them() {
    common::gpu_test(|| {
        // Slate grey (150) walls ask, grey (45) walls do not: the palette entry plays no part.
        let sky = 0x002D;
        let (Some((bare, _)), Some((grid, grid_wall)), Some((pane, pane_wall))) = (
            detail_changed_wall(&wall_scene(45, 40.0)),
            detail_changed_wall(&windowed_wall(150, 40.0, sky, WindowMode::Grid)),
            detail_changed_wall(&windowed_wall(150, 40.0, sky, WindowMode::Glass)),
        ) else {
            return;
        };
        let (Some((low_grid, low_wall)), Some((low_pane, _))) = (
            detail_changed_wall(&windowed_wall(150, 4.0, sky, WindowMode::Grid)),
            detail_changed_wall(&windowed_wall(150, 4.0, sky, WindowMode::Glass)),
        ) else {
            return;
        };
        assert!(
            grid_wall > 5000 && pane_wall > 5000 && low_wall > 500,
            "walls too small"
        );
        assert_eq!(bare, 0, "{bare} unmarked wall pixels took windows");
        assert!(
            grid * 5 > grid_wall,
            "a grid changed only {grid} of {grid_wall} wall pixels"
        );
        assert!(
            pane * 10 > pane_wall * 9,
            "a pane changed only {pane} of {pane_wall} wall pixels"
        );
        assert_eq!(low_grid, 0, "{low_grid} ground-floor pixels took a grid");
        assert!(
            low_pane * 10 > low_wall * 9,
            "a ground-floor pane changed only {low_pane} of {low_wall} pixels"
        );
    });
}
