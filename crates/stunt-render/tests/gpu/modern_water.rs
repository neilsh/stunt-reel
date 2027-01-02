//! The modern look's water: the ocean's fog, ripples, reflection and glint.

use crate::common;
use crate::draw_order::film_looking_at;
use crate::modern::{
    DETAIL, FOG_INDEX, OCEAN, distance, flat_world, green_index, ocean_scene, ocean_scene_from,
    palette_colour, pixel, shoot_scene, shoot_scene_at,
};
use crate::scene_renderer::world_of;
use std::collections::HashMap;
use stunt_core::contracts::{SCENERY_OCEAN, SCENERY_TERRAIN};
use stunt_core::island_palette::IslandPalette;
use stunt_core::scene::FilmScene;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

#[test]
fn the_oceans_fog_at_a_pixel_matches_a_small_quad_in_its_plane() {
    common::gpu_test(|| {
        let (Some(big), Some(small)) = (
            shoot_scene(
                &ocean_scene(32_000.0),
                Look::Modern,
                ModernEffects::default(),
            ),
            shoot_scene(&ocean_scene(300.0), Look::Modern, ModernEffects::default()),
        ) else {
            return;
        };
        let Some(fog) = palette_colour(FOG_INDEX, 0x002D) else {
            return;
        };
        let (w, h) = (big.width() as usize, big.height() as usize);
        let x = w / 2;
        let mut visible = false;
        for y in 3 * h / 4..h {
            let (b, s) = (pixel(&big, x, y), pixel(&small, x, y));
            assert!(
                b.iter().zip(s).all(|(&p, q)| p.abs_diff(q) <= 2),
                "row {y}: the 32 km ocean is {b:?}, the 300 m one {s:?}, fog {fog:?}"
            );
            visible |= distance(b, fog) > 30;
        }
        assert!(visible, "no near ocean row differs from the fog {fog:?}");
    });
}

#[test]
fn the_ocean_fades_into_the_fog_toward_the_horizon() {
    common::gpu_test(|| {
        let Some(page) = shoot_scene(
            &ocean_scene(32_000.0),
            Look::Modern,
            ModernEffects::default(),
        ) else {
            return;
        };
        let Some(fog) = palette_colour(FOG_INDEX, 0x002D) else {
            return;
        };
        let (w, h) = (page.width() as usize, page.height() as usize);
        let x = w / 2;
        let near = pixel(&page, x, 3 * h / 4);
        assert!(
            distance(near, fog) > 30,
            "the near ocean {near:?} is the fog {fog:?}"
        );
        let between = |p: [u8; 3]| {
            (0..3).all(|c| {
                let (lo, hi) = (near[c].min(fog[c]), near[c].max(fog[c]));
                p[c] + 2 >= lo && p[c] <= hi + 2
            })
        };
        let partial = (h / 2 + 1..3 * h / 4).any(|y| {
            let p = pixel(&page, x, y);
            between(p) && distance(p, near) > 6 && distance(p, fog) > 6
        });
        assert!(
            partial,
            "no row between the horizon and row {} is a partial fog between {near:?} and {fog:?}: {:?}",
            3 * h / 4,
            (h / 2..3 * h / 4)
                .map(|y| pixel(&page, x, y))
                .collect::<Vec<_>>()
        );
    });
}

/// The rows of `page`'s middle column that a level view's far sea must fill: from two rows above
/// the horizon, inside the last sky band's 1.02 degrees, down to `bottom`.
fn far_sea_rows(page: &RenderedPage, bottom: usize) -> Vec<[u8; 3]> {
    let (w, h) = (page.width() as usize, page.height() as usize);
    (h / 2 - 2..bottom).map(|y| pixel(page, w / 2, y)).collect()
}

/// Both an ocean that reaches the horizon, which the fog takes, and one that ends far short of
/// it, past which the sky shows, leave a darker band up to the horizon (#3862).
#[test]
fn a_shallow_view_over_sea_shows_a_dark_band_up_to_the_horizon() {
    common::gpu_test(|| {
        let Some(fog) = palette_colour(FOG_INDEX, 0x002D) else {
            return;
        };
        for half_width in [32_000.0, 300.0] {
            let Some(page) = shoot_scene(
                &ocean_scene(half_width),
                Look::Modern,
                ModernEffects::default(),
            ) else {
                return;
            };
            let h = page.height() as usize;
            let band = far_sea_rows(&page, 3 * h / 4);
            assert!(
                band.iter().all(|&p| distance(p, fog) > 30),
                "the {half_width} m ocean leaves the horizon colour {fog:?}: {band:?}"
            );
            let sky = pixel(&page, page.width() as usize / 2, h / 4);
            assert!(
                distance(band[0], sky) > 30,
                "the band's top {:?} is the sky {sky:?}",
                band[0]
            );
        }
    });
}

/// A level view's far sea starts on one row from edge to edge, as PLAYONE's straight edge does
/// (#3862): the sea ends short of it here, so the sky paints the whole band.
#[test]
fn the_far_sea_s_top_is_a_straight_line_across_the_view() {
    common::gpu_test(|| {
        let scene = ocean_scene(300.0);
        let Some(page) = shoot_scene(&scene, Look::Modern, ModernEffects::default()) else {
            return;
        };
        let (w, h) = (page.width() as usize, page.height() as usize);
        let sea = pixel(&page, w / 2, h / 2);
        let top = |x| (h / 3..h).find(|&y| distance(pixel(&page, x, y), sea) <= 2);
        assert_eq!(top(0), top(w / 2));
        assert_eq!(top(w - 1), top(w / 2));
    });
}

#[test]
fn a_world_with_no_ocean_keeps_the_horizon_colour_below_the_horizon() {
    common::gpu_test(|| {
        let scene = FilmScene::new(
            film_looking_at([0.0, 22.0, 0.0], [0.0, 22.0, -1000.0], Vec::new(), 0x002D),
            HashMap::new(),
            Some(world_of(flat_world(
                [
                    [-300.0, -300.0],
                    [300.0, -300.0],
                    [300.0, 300.0],
                    [-300.0, 300.0],
                ],
                green_index(),
                SCENERY_TERRAIN,
            ))),
        );
        let (Some(page), Some(fog)) = (
            shoot_scene(&scene, Look::Modern, ModernEffects::default()),
            palette_colour(FOG_INDEX, 0x002D),
        ) else {
            return;
        };
        let (w, h) = (page.width() as usize, page.height() as usize);
        for y in h / 2 - 2..h / 2 + 3 {
            assert_eq!(pixel(&page, w / 2, y), fog, "row {y}");
        }
    });
}

/// The modern page of the ocean reaching 32 km from the origin seen from `eye` toward `target`, and the fog colour.
fn ocean_from_above(eye: [f32; 3], target: [f32; 3]) -> Option<(RenderedPage, [u8; 3])> {
    let page = shoot_scene(
        &ocean_scene_from(32_000.0, eye, target),
        Look::Modern,
        ModernEffects::default(),
    )?;
    Some((page, palette_colour(FOG_INDEX, 0x002D)?))
}

#[test]
fn the_ocean_stays_clear_of_the_fog_from_very_high_up() {
    common::gpu_test(|| {
        let Some((page, fog)) = ocean_from_above([0.0, 10_000.0, 0.0], [0.0, 0.0, -1_000.0]) else {
            return;
        };
        let (w, h) = (page.width() as usize, page.height() as usize);
        let below = pixel(&page, w / 2, h / 2);
        assert!(
            distance(below, fog) > 30,
            "the sea {below:?} from 10 km up is the fog {fog:?}"
        );
    });
}

#[test]
fn the_sea_s_edge_is_fogged_out_for_an_eye_high_up_and_off_centre() {
    common::gpu_test(|| {
        // The centre of the page is the ocean quad's +x edge.
        let Some((page, _)) = ocean_from_above([10_000.0, 10_000.0, 0.0], [32_000.0, 0.0, 0.0])
        else {
            return;
        };
        let (w, h) = (page.width() as usize, page.height() as usize);
        let column: Vec<_> = (h / 4..3 * h / 4).map(|y| pixel(&page, w / 2, y)).collect();
        let step = column.windows(2).map(|p| distance(p[0], p[1])).max();
        assert!(
            step <= Some(6),
            "a step of {step:?} where the sea ends: {column:?}"
        );
    });
}

#[test]
fn from_far_above_the_fog_s_end_the_sea_keeps_its_own_colour() {
    common::gpu_test(|| {
        let Some((page, fog)) = ocean_from_above([0.0, 70_000.0, 0.0], [0.0, 0.0, -1_000.0]) else {
            return;
        };
        let (w, h) = (page.width() as usize, page.height() as usize);
        let below = pixel(&page, w / 2, h / 2);
        assert!(
            distance(below, fog) > 30,
            "the sea {below:?} from 70 km up is the fog {fog:?}"
        );
    });
}

/// The ocean pixels (layer 1) of `page`, as `(x, y)`.
fn ocean_pixels(page: &RenderedPage) -> Vec<(usize, usize)> {
    let width = page.width() as usize;
    page.layers()
        .iter()
        .enumerate()
        .filter(|&(_, &layer)| layer == u32::from(SCENERY_OCEAN))
        .map(|(n, _)| (n % width, n / width))
        .collect()
}

#[test]
fn the_ripples_render_the_same_every_time_at_a_tick() {
    common::gpu_test(|| {
        let scene = ocean_scene(32_000.0);
        let Some(mut test) = common::gpu_or_skip_offscreen(
            &scene,
            Offscreen::default(),
            RenderOptions {
                look: Look::Modern,
                effects: DETAIL,
                ..RenderOptions::default()
            },
        ) else {
            return;
        };
        let first = test.draw(&scene.frame(25.0));
        let again = test.draw(&scene.frame(25.0));
        let Some(fresh) = shoot_scene_at(&scene, Look::Modern, DETAIL, 25.0) else {
            return;
        };
        assert_eq!(
            first.rgba(),
            again.rgba(),
            "one renderer drew tick 25 twice differently"
        );
        assert_eq!(
            first.rgba(),
            fresh.rgba(),
            "two renderers drew tick 25 differently"
        );
    });
}

#[test]
fn the_ripples_move_with_the_tick_on_the_ocean_only_and_fade_with_distance() {
    common::gpu_test(|| {
        let scene = ocean_scene(32_000.0);
        let (Some(before), Some(after)) = (
            shoot_scene_at(&scene, Look::Modern, DETAIL, 0.0),
            shoot_scene_at(&scene, Look::Modern, DETAIL, 25.0),
        ) else {
            return;
        };
        let ocean = ocean_pixels(&before);
        let height = before.height() as usize;
        assert!(
            ocean.len() > 1000,
            "the ocean covers {} pixels",
            ocean.len()
        );
        assert_eq!(before.layers(), after.layers(), "the planes moved");
        let width = before.width() as usize;
        for (n, &layer) in before.layers().iter().enumerate() {
            if layer != u32::from(SCENERY_OCEAN) {
                let (x, y) = (n % width, n / width);
                assert_eq!(
                    pixel(&before, x, y),
                    pixel(&after, x, y),
                    "({x}, {y}) is not ocean"
                );
            }
        }
        // The share of ocean pixels that changed in the quarter of the ocean's rows nearest the
        // horizon and in the quarter nearest the camera.
        let top = ocean.iter().map(|&(_, y)| y).min().expect("ocean rows");
        let quarter = (height - top) / 4;
        let changed_share = |rows: std::ops::Range<usize>| {
            let inside: Vec<_> = ocean.iter().filter(|(_, y)| rows.contains(y)).collect();
            let changed = inside
                .iter()
                .filter(|&&&(x, y)| pixel(&before, x, y) != pixel(&after, x, y))
                .count();
            changed as f64 / inside.len() as f64
        };
        let far = changed_share(top..top + quarter);
        let near = changed_share(height - quarter..height);
        assert!(near > 0.5, "only {near:.3} of the near ocean moved");
        assert!(
            far < near,
            "the far ocean moved more ({far:.3}) than the near ({near:.3})"
        );
    });
}

/// A terrain quad in palette `index` with the ocean scene's camera, no actors.
fn terrain_scene(index: u8) -> FilmScene {
    let h = 32_000.0;
    let ir = flat_world([[-h, -h], [h, -h], [h, h], [-h, h]], index, SCENERY_TERRAIN);
    FilmScene::new(
        film_looking_at([0.0, 22.0, 0.0], [0.0, 22.0, -1000.0], Vec::new(), 0x002D),
        HashMap::new(),
        Some(world_of(ir)),
    )
}

/// How many pixels differ between ticks 0 and 25 with surface detail on.
fn moved_pixels(scene: &FilmScene) -> Option<usize> {
    let before = shoot_scene_at(scene, Look::Modern, DETAIL, 0.0)?;
    let after = shoot_scene_at(scene, Look::Modern, DETAIL, 25.0)?;
    let (width, height) = (before.width() as usize, before.height() as usize);
    Some(
        (0..width * height)
            .filter(|n| pixel(&before, n % width, n / width) != pixel(&after, n % width, n / width))
            .count(),
    )
}

#[test]
fn level_blue_terrain_ripples_as_water_and_green_terrain_does_not() {
    common::gpu_test(|| {
        let (Some(blue), Some(green)) = (
            moved_pixels(&terrain_scene(OCEAN)),
            moved_pixels(&terrain_scene(green_index())),
        ) else {
            return;
        };
        assert!(blue > 1000, "only {blue} pixels of blue terrain moved");
        assert_eq!(green, 0, "{green} pixels of green terrain moved");
    });
}

/// Under the open-model island's palette every grey takes a blue cast (#2469): level ground in
/// a neutral grey or the slate an open model's asphalt snaps to stays dry, and the deep-blue ramp
/// an open model's water snaps to still ripples.
#[test]
fn island_greys_stay_dry_and_its_blue_ramp_ripples() {
    common::gpu_test(|| {
        let island = IslandPalette::new(&[(81, 85, 102), (110, 118, 140), (60, 110, 180)])
            .expect("three anchors");
        let moved = |index| moved_pixels(&terrain_scene(index).with_island_palette(island.clone()));
        let (Some(grey), Some(slate), Some(blue)) = (moved(48), moved(153), moved(141)) else {
            return;
        };
        assert_eq!(grey, 0, "{grey} pixels of island grey ground moved");
        assert_eq!(slate, 0, "{slate} pixels of island asphalt moved");
        assert!(
            blue > 1000,
            "only {blue} pixels of island blue terrain moved"
        );
    });
}

#[test]
fn the_water_reflects_the_sky_toward_the_horizon() {
    common::gpu_test(|| {
        let scene = ocean_scene(32_000.0);
        let (Some(off), Some(on)) = (
            shoot_scene_at(&scene, Look::Modern, ModernEffects::default(), 25.0),
            shoot_scene_at(&scene, Look::Modern, DETAIL, 25.0),
        ) else {
            return;
        };
        // The mean red (the sky's strongest gain over the blue water) that surface detail adds in
        // the quarter of the ocean's rows nearest the horizon and in the quarter nearest the
        // camera.
        let ocean = ocean_pixels(&off);
        let top = ocean.iter().map(|&(_, y)| y).min().expect("ocean rows");
        let height = off.height() as usize;
        let quarter = (height - top) / 4;
        let gain = |rows: std::ops::Range<usize>| {
            let inside: Vec<_> = ocean.iter().filter(|(_, y)| rows.contains(y)).collect();
            inside
                .iter()
                .map(|&&(x, y)| f64::from(pixel(&on, x, y)[0]) - f64::from(pixel(&off, x, y)[0]))
                .sum::<f64>()
                / inside.len() as f64
        };
        // The reflection peaks at `WATER_REFLECT` of the sky at grazing angles and is weaker
        // above them, so the far quarter's mean red stays well under the horizon sky's.
        // The horizon sky is the fog's colour; the rows just over the ocean are the far sea's.
        let Some(horizon) = palette_colour(FOG_INDEX, 0x002D) else {
            return;
        };
        let sky_red = f64::from(horizon[0]);
        let far_rows: Vec<_> = ocean.iter().filter(|&&(_, y)| y < top + quarter).collect();
        let far_red = far_rows
            .iter()
            .map(|&&(x, y)| f64::from(pixel(&on, x, y)[0]))
            .sum::<f64>()
            / far_rows.len() as f64;
        assert!(
            far_red < 0.75 * sky_red,
            "the far water's mean red {far_red:.1} passes the horizon sky's {sky_red:.1}"
        );
        let (far, near) = (gain(top..top + quarter), gain(height - quarter..height));
        assert!(
            far > near + 10.0,
            "the far water gains {far:.1} red, the near {near:.1}"
        );
    });
}

#[test]
fn the_glint_lies_on_the_ocean_ahead_of_the_camera() {
    common::gpu_test(|| {
        let scene = ocean_scene(32_000.0);
        let (Some(off), Some(on)) = (
            shoot_scene_at(&scene, Look::Modern, ModernEffects::default(), 25.0),
            shoot_scene_at(&scene, Look::Modern, DETAIL, 25.0),
        ) else {
            return;
        };
        let width = off.width() as usize;
        let brightness = |p: [u8; 3]| p.iter().map(|&c| f64::from(c)).sum::<f64>();
        // The mean brightening of the ocean in the middle eighth of the columns and in the
        // eighth at each side.
        let gain = |inside: &dyn Fn(usize) -> bool| {
            let pixels: Vec<_> = ocean_pixels(&off)
                .into_iter()
                .filter(|&(x, _)| inside(x))
                .collect();
            pixels
                .iter()
                .map(|&(x, y)| brightness(pixel(&on, x, y)) - brightness(pixel(&off, x, y)))
                .sum::<f64>()
                / pixels.len() as f64
        };
        let middle = gain(&|x| x.abs_diff(width / 2) < width / 16);
        let sides = gain(&|x| x < width / 8 || x >= width - width / 8);
        assert!(
            middle > sides + 10.0,
            "the middle brightened by {middle:.1}, the sides by {sides:.1}"
        );
    });
}

/// An ocean world quad at `y = -1.0` (`stunt-core/src/world/mesh.rs:257`), matching
/// `camera.ground_y - 1.0`.
fn ocean_at_minus_one() -> stunt_core::contracts::SodModelIr {
    use crate::draw_order::{push_mesh, vertex};
    let s = 300.0;
    let mut ir = stunt_core::contracts::SodModelIr::new("OCEAN");
    let v = |x: f32, z: f32| vertex([x, -1.0, z], [0.0, 1.0, 0.0], OCEAN, SCENERY_OCEAN);
    ir.vertices = vec![v(-s, s), v(-s, -s), v(s, -s), v(s, s)];
    push_mesh(&mut ir, "OCEAN", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

/// A box from `x in [-w, w]`, `y in [-1, h]`, `z in [-d, d]` whose front (`+z`) and top (`+y`)
/// faces are painted `front_index` and `top_index` with `flags`.
fn sea_box(
    w: f32,
    h: f32,
    d: f32,
    front_index: u8,
    top_index: u8,
    flags: u8,
    decoded: bool,
) -> stunt_core::contracts::SodModelIr {
    use crate::draw_order::{push_mesh, vertex};
    let mut ir = stunt_core::contracts::SodModelIr::new("SEA_BOX");
    let f = |x: f32, y: f32| {
        let mut v = vertex([x, y, d], [0.0, 0.0, 1.0], front_index, 0);
        v.flags = flags;
        v
    };
    ir.vertices
        .extend([f(-w, -1.0), f(w, -1.0), f(w, h), f(-w, h)]);
    let t = |x: f32, z: f32| {
        let mut v = vertex([x, h, z], [0.0, 1.0, 0.0], top_index, 0);
        v.flags = flags;
        v
    };
    ir.vertices.extend([t(-w, d), t(w, d), t(w, -d), t(-w, -d)]);
    push_mesh(&mut ir, "FRONT", 4, &[0, 2, 1, 0, 3, 2], false);
    push_mesh(&mut ir, "TOP", 4, &[4, 6, 5, 4, 7, 6], false);
    ir.paint = Some(stunt_core::contracts::ListPaint {
        places: vec![0; ir.indices.len() / 3],
        sorts: Vec::new(),
    });
    if decoded { common::as_decoded(ir) } else { ir }
}

fn sea_actor(
    id: u32,
    shape_id: u16,
    pos: [f32; 3],
    casts_shadow: bool,
) -> stunt_core::contracts::ActorTransform {
    stunt_core::contracts::ActorTransform {
        actor_id: id,
        model_name: String::new(),
        shape_id,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: pos,
        state_mask: 0,
        casts_shadow,
        view: false,
        joint_angles_bam: Vec::new(),
    }
}

fn sea_box_scene(
    eye: [f32; 3],
    target: [f32; 3],
    sky: u16,
    actors: Vec<stunt_core::contracts::ActorTransform>,
    shapes: HashMap<u16, stunt_core::contracts::SodModelIr>,
) -> FilmScene {
    let film = film_looking_at(eye, target, actors, sky);
    FilmScene::new(film, shapes, Some(world_of(ocean_at_minus_one())))
}

/// Renders `scene` with actors painted in slot order (`0..actors.len()`), exercising `sea_lay`.
fn shoot_ordered(scene: &FilmScene, look: Look, effects: ModernEffects) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::default(),
        RenderOptions {
            look,
            effects,
            ..RenderOptions::default()
        },
    )?;
    let mut frame = scene.frame(0.0);
    frame.paint_order = (0..u32::try_from(frame.actors.len()).unwrap()).collect();
    Some(test.draw(&frame))
}

#[test]
fn a_flat_sea_coloured_box_matches_the_bare_ocean_by_day_and_night() {
    common::gpu_test(|| {
        let effects = ModernEffects {
            detail: true,
            cel: true,
            sun_shadows: true,
            ..ModernEffects::default()
        };
        let eye = [0.0, 4.0, 14.0];
        let target = [0.0, 0.0, 0.0];
        for sky in [0x002Du16, 0x0000u16] {
            let bare = sea_box_scene(eye, target, sky, Vec::new(), HashMap::new());
            let boxed = sea_box_scene(
                eye,
                target,
                sky,
                vec![sea_actor(0, 1, [0.0, 0.0, 0.0], true)],
                HashMap::from([(1, sea_box(4.0, 1.5, 4.0, OCEAN, 141, 0, true))]),
            );
            let (Some(bare_page), Some(box_page)) = (
                shoot_ordered(&bare, Look::Modern, effects),
                shoot_ordered(&boxed, Look::Modern, effects),
            ) else {
                return;
            };
            let (w, h) = (bare_page.width() as usize, bare_page.height() as usize);
            // Sample across the upright front face and top face of the box (centre column).
            for y in (h / 2 + 8..h - 8).step_by(4) {
                let b = pixel(&bare_page, w / 2, y);
                let g = pixel(&box_page, w / 2, y);
                let n = y * w + w / 2;
                assert_eq!(
                    box_page.layers()[n],
                    stunt_render::LAYER_OCEAN,
                    "row {y} layer"
                );
                assert_eq!(box_page.indices()[n], OCEAN, "row {y} index");
                assert_eq!(box_page.shapes()[n], 0, "row {y} shape");
                assert!(
                    b.iter().zip(g).all(|(&p, q)| p.abs_diff(q) <= 2),
                    "sky {sky:#06x} row {y}: sea box {g:?} differs from bare ocean {b:?}"
                );
            }
        }
    });
}

/// With no ocean in the world there is no far sea, so a fogged sea-coloured actor at the horizon
/// takes the sky's colour (#3862).
#[test]
fn a_sea_coloured_box_in_a_world_with_no_ocean_fogs_to_the_sky() {
    common::gpu_test(|| {
        let ground = flat_world(
            [
                [-300.0, -300.0],
                [300.0, -300.0],
                [300.0, 300.0],
                [-300.0, 300.0],
            ],
            green_index(),
            SCENERY_TERRAIN,
        );
        let film = film_looking_at(
            [0.0, 22.0, 0.0],
            [0.0, 22.0, -1000.0],
            vec![sea_actor(0, 1, [0.0, 0.0, -200.0], false)],
            0x002D,
        );
        let shapes = HashMap::from([(1, sea_box(40.0, 30.0, 4.0, OCEAN, OCEAN, 0, true))]);
        let scene = FilmScene::new(film, shapes, Some(world_of(ground)));
        let Some(page) = shoot_ordered(&scene, Look::Modern, ModernEffects::default()) else {
            return;
        };
        let (w, h) = (page.width() as usize, page.height() as usize);
        let row = h / 2;
        assert_eq!(page.layers()[row * w + w / 2], stunt_render::LAYER_OCEAN);
        assert_eq!(pixel(&page, w / 2, row), pixel(&page, 10, row));
    });
}

#[test]
fn a_sea_coloured_box_hides_an_actor_and_its_shadow_behind_it() {
    common::gpu_test(|| {
        use crate::draw_order::{push_mesh, vertex};
        let eye = [0.0, 6.0, 18.0];
        let target = [0.0, 1.0, -6.0];
        let mut behind = stunt_core::contracts::SodModelIr::new("RED");
        let v = |x: f32, y: f32| vertex([x, y, 0.0], [0.0, 0.0, 1.0], 31, 0);
        behind.vertices = vec![v(-3.0, -1.0), v(3.0, -1.0), v(3.0, 3.0), v(-3.0, 3.0)];
        push_mesh(&mut behind, "RED", 4, &[0, 2, 1, 0, 3, 2], false);
        behind.paint = Some(stunt_core::contracts::ListPaint {
            places: vec![0; behind.indices.len() / 3],
            sorts: Vec::new(),
        });
        let bare = sea_box_scene(eye, target, 0x002D, Vec::new(), HashMap::new());
        let behind = common::as_decoded(behind);
        // The same actor and shadow without the sea box, as the control that the sampled pixel
        // actually shows something behind the box.
        let unboxed = sea_box_scene(
            eye,
            target,
            0x002D,
            vec![sea_actor(0, 2, [0.0, 0.0, -6.0], true)],
            HashMap::from([(2, behind.clone())]),
        );
        // Actor 0 is behind (z = -6), actor 1 is the sea box in front (z = 2), so the walk paints
        // the box over the actor.
        let boxed = sea_box_scene(
            eye,
            target,
            0x002D,
            vec![
                sea_actor(0, 2, [0.0, 0.0, -6.0], true),
                sea_actor(1, 1, [0.0, 0.0, 2.0], false),
            ],
            HashMap::from([
                (1, sea_box(6.0, 3.0, 2.0, OCEAN, OCEAN, 0, true)),
                (2, behind),
            ]),
        );
        let (Some(bare_page), Some(unboxed_page), Some(box_page)) = (
            shoot_ordered(&bare, Look::Modern, DETAIL),
            shoot_ordered(&unboxed, Look::Modern, DETAIL),
            shoot_ordered(&boxed, Look::Modern, DETAIL),
        ) else {
            return;
        };
        let (w, h) = (bare_page.width() as usize, bare_page.height() as usize);
        let b = pixel(&bare_page, w / 2, h / 2);
        let u = pixel(&unboxed_page, w / 2, h / 2);
        assert!(
            distance(u, b) > 10,
            "the actor/shadow behind is visible without the box: {u:?} vs bare ocean {b:?}"
        );
        let g = pixel(&box_page, w / 2, h / 2);
        assert!(
            b.iter().zip(g).all(|(&p, q)| p.abs_diff(q) <= 2),
            "sea box did not hide actor/shadow behind it: {g:?} vs bare ocean {b:?}"
        );
    });
}

#[test]
fn non_qualifying_sea_coloured_boxes_keep_their_shading() {
    common::gpu_test(|| {
        use stunt_core::contracts::VERTEX_FLAG_PRESHADED;
        let eye = [0.0, 4.0, 14.0];
        let target = [0.0, 0.0, 0.0];
        let bare = sea_box_scene(eye, target, 0x002D, Vec::new(), HashMap::new());
        let Some(bare_page) = shoot_ordered(&bare, Look::Modern, DETAIL) else {
            return;
        };
        let (w, h) = (bare_page.width() as usize, bare_page.height() as usize);
        let cases = [
            ("mixed colour", sea_box(4.0, 2.0, 4.0, OCEAN, 31, 0, true)),
            (
                "preshaded",
                sea_box(4.0, 2.0, 4.0, OCEAN, OCEAN, VERTEX_FLAG_PRESHADED, true),
            ),
            ("open model", sea_box(4.0, 2.0, 4.0, OCEAN, OCEAN, 0, false)),
        ];
        for (label, shape) in cases {
            let scene = sea_box_scene(
                eye,
                target,
                0x002D,
                vec![sea_actor(0, 1, [0.0, 0.0, 0.0], false)],
                HashMap::from([(1, shape)]),
            );
            let Some(page) = shoot_ordered(&scene, Look::Modern, DETAIL) else {
                return;
            };
            let differs = (h / 2 + 8..h - 8)
                .any(|y| distance(pixel(&page, w / 2, y), pixel(&bare_page, w / 2, y)) > 10);
            assert!(differs, "{label} box unexpectedly turned into ocean");
        }
        // Eye under the sea (y = -2.0 < -1.0): even a qualifying box keeps its own shading.
        let under_eye = [0.0, -2.0, 14.0];
        let under_bare = sea_box_scene(under_eye, target, 0x002D, Vec::new(), HashMap::new());
        let under_box = sea_box_scene(
            under_eye,
            target,
            0x002D,
            vec![sea_actor(0, 1, [0.0, 0.0, 0.0], false)],
            HashMap::from([(1, sea_box(4.0, 2.0, 4.0, OCEAN, OCEAN, 0, true))]),
        );
        let (Some(ub), Some(ug)) = (
            shoot_ordered(&under_bare, Look::Modern, DETAIL),
            shoot_ordered(&under_box, Look::Modern, DETAIL),
        ) else {
            return;
        };
        let differs = (0..h).any(|y| distance(pixel(&ug, w / 2, y), pixel(&ub, w / 2, y)) > 10);
        assert!(differs, "under-sea box unexpectedly turned into ocean");
    });
}
