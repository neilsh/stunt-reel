//! The sky is drawn after the flat ground, where the ground left the depth clear (#3650).

use std::collections::HashMap;

use crate::common::{self, RecordingSink};
use crate::draw_order::film_looking_at;
use crate::modern::{flat_world, green_index, nothing};
use crate::scene_renderer::world_of;
use stunt_core::contracts::SCENERY_TERRAIN;
use stunt_core::scene::FilmScene;
use stunt_render::{
    CameraController, LAYER_NONE, LAYER_TERRAIN, Look, Offscreen, Projection, RenderOptions,
    RenderedPage,
};

const SKY: u16 = 0x002D;
const WIDTH: usize = 320;

/// A film looking from `eye` at the origin, over a green ground square of half-width `half`, or
/// over nothing without one.
fn scene(eye: [f32; 3], half: Option<f32>) -> FilmScene {
    let film = film_looking_at(eye, [0.0, eye[1].min(5.0), 0.0], Vec::new(), SKY);
    let Some(half) = half else {
        return FilmScene::with_single_model(film, nothing());
    };
    let ground = flat_world(
        [[-half, -half], [half, -half], [half, half], [-half, half]],
        green_index(),
        SCENERY_TERRAIN,
    );
    FilmScene::new(film, HashMap::new(), Some(world_of(ground)))
}

/// The main view's page and a 160x120 inset's, drawn with `half_height` metres of parallel
/// projection where given.
fn pages(scene: &FilmScene, look: Look, half_height: Option<f32>) -> Option<[RenderedPage; 2]> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::default(),
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    let frame = scene.frame(0.0);
    let camera = half_height.map(|half_height| {
        let mut camera = CameraController::default();
        camera.set_authored_transform(frame.view);
        camera.projection = Projection::Orthographic { half_height };
        camera
    });
    let main = test.draw_with(&frame, camera.as_ref());
    let sink = RecordingSink::default();
    let inset = test
        .renderer
        .open_inset_offscreen(Offscreen::new(160, 120), Box::new(sink.clone()));
    test.renderer.draw_inset(inset, &frame);
    test.renderer.finish().expect("inset page reads back");
    Some([main, sink.take()])
}

fn at(page: &RenderedPage, i: usize) -> (&[u8], u8, u32) {
    (
        &page.rgba()[i * 4..i * 4 + 4],
        page.indices()[i],
        page.layers()[i],
    )
}

/// Asserts that pixel `(x, y)` of `page` is the sky `bare` shows there.
fn assert_sky(page: &RenderedPage, bare: &RenderedPage, x: usize, y: usize, what: &str) {
    let i = y * page.size().width as usize + x;
    assert_eq!(at(page, i).2, LAYER_NONE, "{what} ({x}, {y}) layer");
    assert_eq!(at(page, i), at(bare, i), "{what} ({x}, {y})");
    // The sky's own indices, not the clear's.
    assert!(
        (224..=238).contains(&at(page, i).1),
        "{what} ({x}, {y}) index {}",
        at(page, i).1
    );
}

/// Asserts that pixel `(x, y)` of `page` is the ground, not the sky `bare` shows there.
fn assert_ground(page: &RenderedPage, bare: &RenderedPage, x: usize, y: usize, what: &str) {
    let i = y * page.size().width as usize + x;
    let (rgba, index, layer) = at(page, i);
    assert_eq!(layer, LAYER_TERRAIN, "{what} ({x}, {y}) layer");
    assert_eq!(index, green_index(), "{what} ({x}, {y}) index");
    assert_ne!(rgba, at(bare, i).0, "{what} ({x}, {y}) colour");
}

#[test]
fn the_sky_shows_above_the_horizon_and_the_ground_covers_it_below() {
    common::gpu_test(|| {
        for look in [Look::Mode13h, Look::Modern, Look::Diagnostic] {
            let eye = [0.0, 5.0, 60.0];
            let (Some([main, inset]), Some([bare, bare_inset])) = (
                pages(&scene(eye, Some(2000.0)), look, None),
                pages(&scene(eye, None), look, None),
            ) else {
                return;
            };
            let what = format!("{look:?}");
            assert_sky(&main, &bare, WIDTH / 2, 20, &what);
            assert_ground(&main, &bare, WIDTH / 2, 220, &what);
            assert_sky(&inset, &bare_inset, 80, 10, &what);
            assert_ground(&inset, &bare_inset, 80, 110, &what);
        }
    });
}

#[test]
fn an_orthographic_view_shows_the_sky_around_the_ground() {
    common::gpu_test(|| {
        for look in [Look::Mode13h, Look::Modern, Look::Diagnostic] {
            let eye = [0.0, 100.0, 100.0];
            let (Some([main, _]), Some([bare, _])) = (
                pages(&scene(eye, Some(10.0)), look, Some(60.0)),
                pages(&scene(eye, None), look, Some(60.0)),
            ) else {
                return;
            };
            let what = format!("{look:?} orthographic");
            assert_sky(&main, &bare, 10, 10, &what);
            assert_ground(&main, &bare, WIDTH / 2, 120, &what);
        }
    });
}
