//! The modern look's sky, clouds and fog: a smooth gradient with a soft sun glow that far geometry
//! fades into.

use crate::common;
use crate::modern::{
    DETAIL, FACET_INDEX, FOG_INDEX, Scaled, UNSHADED, centre, column, facet, ground_and_actor,
    largest_step, palette_colour, pitched, pixel, shoot, shoot_cloud_sky, shoot_scene_at,
    shoot_sky, shoot_sky_with, sky_with_the_sun_below,
};
use stunt_core::contracts::{PaletteControls, VERTEX_FLAG_PRESHADED};
use stunt_core::sod::ShadeLight;
use stunt_render::{Look, ModernEffects, Offscreen, RenderedPage};

#[test]
fn a_level_views_sky_at_and_below_the_horizon_is_the_horizon_colour() {
    common::gpu_test(|| {
        let sky = PaletteControls::default().sky;
        let (Some(page), Some(horizon)) = (
            shoot_sky(pitched(0.0), Look::Modern, sky),
            palette_colour(FOG_INDEX, sky),
        ) else {
            return;
        };
        // Column 10 is clear of the (out of view) facet. The horizon is the middle row and edge
        // 14 is 1.02 degrees above it, about four rows at this lens: two rows up is inside it.
        let rows = column(&page, 10);
        let middle = rows.len() / 2;
        for (y, colour) in rows.iter().enumerate().skip(middle - 2) {
            assert_eq!(*colour, horizon, "row {y} of {}", rows.len());
        }
        assert_ne!(
            rows[0], horizon,
            "the sky above is not all the horizon colour"
        );
    });
}

#[test]
fn a_far_facet_at_the_horizon_meets_the_sky_beside_it_with_no_seam() {
    common::gpu_test(|| {
        // A facet beyond the fog's end, centred on the horizon: its colour is the fog colour,
        // and the sky pixel on its row beside it must be the same colour.
        let far = facet(2.0, FACET_INDEX, VERTEX_FLAG_PRESHADED).scaled(2000.0);
        let Some(page) = shoot(far, 20_000.0, Look::Modern) else {
            return;
        };
        let middle = page.height() as usize / 2;
        let beside = pixel(&page, 10, middle);
        assert_eq!(beside, centre(&page));
    });
}

#[test]
fn a_view_straight_up_is_the_zenith_colour() {
    common::gpu_test(|| {
        let sky = sky_with_the_sun_below();
        let (Some(page), Some(zenith)) = (
            // Just short of vertical, which has no up direction to look from.
            shoot_sky([0.0, 100.0, 0.001], Look::Modern, sky),
            palette_colour(224, sky),
        ) else {
            return;
        };
        let at = centre(&page);
        for (channel, (got, want)) in at.iter().zip(zenith).enumerate() {
            assert!(
                got.abs_diff(want) <= 1,
                "channel {channel}: {at:?} vs {zenith:?}"
            );
        }
    });
}

/// The Mode 13h sky's band edges sit on its 200-row raster, so at 640x480 each edge falls at the
/// same fraction of the page height as at 320x240, to within one raster row (1/200) and the
/// base page's own row (1/240), which rounds the edge it is drawn at.
#[test]
fn a_mode13h_sky_band_edge_falls_at_the_same_fraction_of_the_page_at_any_size() {
    common::gpu_test(|| {
        let sky = sky_with_the_sun_below();
        let (Some(small), Some(large)) = (
            shoot_sky_with(
                pitched(20.0),
                Look::Mode13h,
                sky,
                ModernEffects::default(),
                Offscreen::default(),
            ),
            shoot_sky_with(
                pitched(20.0),
                Look::Mode13h,
                sky,
                ModernEffects::default(),
                Offscreen::new(640, 480),
            ),
        ) else {
            return;
        };
        // The fraction of the page height at which the index changes down column w/32.
        let edges = |page: &RenderedPage| -> Vec<f32> {
            let (w, h) = (page.width() as usize, page.height() as usize);
            let col = w / 32;
            let index = |y: usize| page.indices()[y * w + col];
            (1..h)
                .filter(|&y| index(y) != index(y - 1))
                .map(|y| y as f32 / h as f32)
                .collect()
        };
        let (small_edges, large_edges) = (edges(&small), edges(&large));
        assert!(!small_edges.is_empty(), "the parity sky has no band edge");
        assert_eq!(
            small_edges.len(),
            large_edges.len(),
            "{small_edges:?} vs {large_edges:?}"
        );
        for (a, b) in small_edges.iter().zip(&large_edges) {
            assert!(
                (a - b).abs() <= 1.0 / 200.0 + 1.0 / 240.0,
                "edge at {a} of the 320x240 page, {b} of the 640x480"
            );
        }
    });
}

#[test]
fn down_a_column_the_sky_changes_monotonically_and_never_over_the_largest_palette_step() {
    common::gpu_test(|| {
        let sky = sky_with_the_sun_below();
        // Pitched up 20 degrees, the column spans the horizon band to well above it.
        let (Some(parity), Some(modern)) = (
            shoot_sky(pitched(20.0), Look::Mode13h, sky),
            shoot_sky(pitched(20.0), Look::Modern, sky),
        ) else {
            return;
        };
        // The palette entries the parity sky shows, by index: the bound on a step.
        let mut entries = std::collections::BTreeMap::new();
        for (index, &[r, g, b, _]) in parity
            .indices()
            .iter()
            .zip(parity.rgba().as_chunks::<4>().0)
        {
            entries.insert(*index, [r, g, b]);
        }
        let largest_entry_step = entries
            .iter()
            .filter_map(|(index, a)| entries.get(&(index + 1)).map(|b| (a, b)))
            .flat_map(|(a, b)| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)))
            .max()
            .expect("the parity sky shows adjacent entries");
        let rows = column(&modern, 10);
        assert!(
            largest_step(&rows) <= largest_entry_step,
            "{} over {largest_entry_step}",
            largest_step(&rows)
        );
        // Each channel only ever moves one way going down.
        for channel in 0..3 {
            let values: Vec<u8> = rows.iter().map(|c| c[channel]).collect();
            let rising = values.windows(2).any(|w| w[1] > w[0]);
            let falling = values.windows(2).any(|w| w[1] < w[0]);
            assert!(
                !(rising && falling),
                "channel {channel} reverses: {values:?}"
            );
        }
        assert!(
            rows.windows(2).filter(|w| w.first() != w.get(1)).count() > entries.len(),
            "smoother than the parity bands' {} steps",
            entries.len()
        );
    });
}

#[test]
fn the_modern_skys_index_plane_is_the_parity_skys() {
    common::gpu_test(|| {
        let sky = sky_with_the_sun_below();
        for degrees in [0.0, 20.0, 60.0, -30.0] {
            let (Some(parity), Some(modern)) = (
                shoot_sky(pitched(degrees), Look::Mode13h, sky),
                shoot_sky(pitched(degrees), Look::Modern, sky),
            ) else {
                return;
            };
            assert_eq!(parity.indices(), modern.indices(), "pitch {degrees}");
            assert_eq!(parity.layers(), modern.layers(), "pitch {degrees}");
            assert_eq!(parity.shapes(), modern.shapes(), "pitch {degrees}");
        }
    });
}

#[test]
fn the_sun_is_a_soft_glow_not_a_hard_disc() {
    common::gpu_test(|| {
        // The sun between 30 and 50 degrees up, in the palette darkening least.
        let night = |sky: u16| (i32::from(sky.cast_signed()).abs() - 0x2000).clamp(0, 0x4000);
        let sky = (0..=u16::MAX)
            .filter(|&sky| (0.5..=0.75).contains(&ShadeLight::world(sky).sun_direction()[1]))
            .min_by_key(|&sky| night(sky))
            .expect("some sun lies 30 to 50 degrees up");
        let sun = ShadeLight::world(sky).sun_direction().map(|c| c * 100.0);
        let (Some(page), Some(sun_colour)) =
            (shoot_sky(sun, Look::Modern, sky), palette_colour(239, sky))
        else {
            return;
        };
        let middle = page.height() as usize / 2;
        let row: Vec<[u8; 3]> = (0..page.width() as usize)
            .map(|x| pixel(&page, x, middle))
            .collect();
        let at_sun = row[row.len() / 2];
        // The blue channel tells the sun's yellow from the sky's blue: the sun's centre is far
        // nearer the sun colour than the sky 40 pixels off, which no glow reaches.
        let sky_beside = row[row.len() / 2 - 40];
        assert!(
            at_sun[2].abs_diff(sun_colour[2]) < sky_beside[2].abs_diff(sun_colour[2]) / 2,
            "sun centre {at_sun:?}, sky beside {sky_beside:?}, sun colour {sun_colour:?}"
        );
        // Soft: the hard disc was one step of the whole sun-to-sky difference, and no step along
        // the row across the glow reaches a fifth of it.
        let near = &row[row.len() / 2 - 40..row.len() / 2 + 40];
        let whole = sun_colour
            .iter()
            .zip(sky_beside)
            .map(|(a, b)| a.abs_diff(b))
            .max()
            .unwrap_or(0);
        assert!(
            largest_step(near) < whole / 5,
            "step {} over a fifth of {whole}: {near:?}",
            largest_step(near)
        );
    });
}

#[test]
fn a_low_suns_glow_leaves_the_sky_at_and_below_the_horizon_the_horizon_colour() {
    common::gpu_test(|| {
        // The sun a little above the horizon, nearest it: its glow (5 degrees) reaches rays
        // below the horizon, which must stay index 238's colour.
        let sky = (0..=u16::MAX)
            .filter(|&sky| ShadeLight::world(sky).sun_direction()[1] > 0.01)
            .min_by(|&a, &b| {
                let y = |sky: u16| ShadeLight::world(sky).sun_direction()[1];
                y(a).total_cmp(&y(b))
            })
            .expect("some sun lies just above the horizon");
        let [x, y, z] = ShadeLight::world(sky).sun_direction();
        assert!(y < 0.05, "sun elevation sin {y}");
        // A level view toward the sun's heading, and one away from it: the same gradient by
        // elevation, so a row that differs between them is the glow.
        let (Some(page), Some(away), Some(horizon)) = (
            shoot_sky([x * 100.0, 0.0, z * 100.0], Look::Modern, sky),
            shoot_sky([-x * 100.0, 0.0, -z * 100.0], Look::Modern, sky),
            palette_colour(FOG_INDEX, sky),
        ) else {
            return;
        };
        let rows = column(&page, page.width() as usize / 2);
        let away = column(&away, away.width() as usize / 2);
        let middle = rows.len() / 2;
        for (row, colour) in rows.iter().enumerate().skip(middle - 2) {
            assert_eq!(*colour, horizon, "row {row} of {}", rows.len());
        }
        assert!(
            rows.iter()
                .zip(&away)
                .take(middle - 2)
                .any(|(toward, away)| toward != away),
            "the glow tints no row above the horizon: toward the sun is the same as away from it"
        );
    });
}

#[test]
fn a_view_looking_down_is_the_horizon_colour_throughout() {
    common::gpu_test(|| {
        let sky = sky_with_the_sun_below();
        let (Some(page), Some(horizon)) = (
            shoot_sky(pitched(-60.0), Look::Modern, sky),
            palette_colour(FOG_INDEX, sky),
        ) else {
            return;
        };
        assert!(
            page.rgba()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|&[r, g, b, _]| [r, g, b] == horizon)
        );
    });
}

#[test]
fn far_geometry_fades_to_the_horizon_sky_colour() {
    common::gpu_test(|| {
        let preshaded = |index| facet(2.0, index, VERTEX_FLAG_PRESHADED);
        // Beyond the fog's end the facet is the fog colour, which is the horizon index's colour
        // at full brightness: a pre-shaded facet in that index, near.
        let (Some(horizon), Some(near), Some(far)) = (
            shoot(preshaded(FOG_INDEX), 10.0, Look::Modern),
            shoot(preshaded(FACET_INDEX), 10.0, Look::Modern),
            shoot(
                {
                    // The same angular size at 20 km.
                    preshaded(FACET_INDEX).scaled(2000.0)
                },
                20_000.0,
                Look::Modern,
            ),
        ) else {
            return;
        };
        assert_ne!(centre(&near), centre(&horizon));
        assert_eq!(centre(&far), centre(&horizon));
    });
}

#[test]
fn a_space_backdrop_stays_black_where_other_far_shapes_fade() {
    common::gpu_test(|| {
        // An 8 km wall 9 km off, past the fog's end.
        let wall = |half: f32, index| shoot(facet(half, index, UNSHADED), 9_000.0, Look::Modern);
        let (Some(space), Some(small), Some(coloured), Some(horizon)) = (
            wall(4_000.0, 0),
            wall(600.0, 0),
            wall(4_000.0, FACET_INDEX),
            shoot(
                facet(2.0, FOG_INDEX, VERTEX_FLAG_PRESHADED),
                10.0,
                Look::Modern,
            ),
        ) else {
            return;
        };
        assert_eq!(centre(&space), [0, 0, 0]);
        assert_eq!(
            centre(&small),
            centre(&horizon),
            "a small black shape fades"
        );
        assert_eq!(centre(&coloured), centre(&horizon), "a coloured wall fades");
    });
}

/// The clouds' on switch, nothing else.
const CLOUDS: ModernEffects = ModernEffects {
    detail: false,
    clouds: true,
    ..DETAIL
};

#[test]
fn clouds_change_only_the_sky_above_the_horizon_and_move_with_the_tick() {
    common::gpu_test(|| {
        let target = pitched(0.0);
        let (Some(clear), Some(cloudy), Some(again), Some(later)) = (
            shoot_cloud_sky(target, ModernEffects::default(), 0.0),
            shoot_cloud_sky(target, CLOUDS, 0.0),
            shoot_cloud_sky(target, CLOUDS, 0.0),
            shoot_cloud_sky(target, CLOUDS, 3000.0),
        ) else {
            return;
        };
        assert_ne!(clear.rgba(), cloudy.rgba(), "the clouds show");
        assert_eq!(cloudy.rgba(), again.rgba(), "a tick draws the same sky");
        assert_ne!(cloudy.rgba(), later.rgba(), "the clouds drift");
        let middle = clear.height() as usize / 2;
        for x in (0..clear.width() as usize).step_by(7) {
            for y in middle..clear.height() as usize {
                assert_eq!(pixel(&clear, x, y), pixel(&cloudy, x, y), "({x}, {y})");
            }
        }
    });
}

#[test]
fn cloud_shadows_darken_lit_ground_and_never_brighten_it() {
    common::gpu_test(|| {
        let scene = ground_and_actor();
        // The layer drifts about 600 m every 5,000 ticks, so some tick puts a cloud's shadow on
        // the ground in view.
        let mut darkened = false;
        for tick in (0..10).map(|i| 5000.0 * i as f32) {
            let (Some(off), Some(on)) = (
                shoot_scene_at(&scene, Look::Modern, ModernEffects::default(), tick),
                shoot_scene_at(&scene, Look::Modern, CLOUDS, tick),
            ) else {
                return;
            };
            let middle = off.height() as usize / 2;
            for y in middle + 2..off.height() as usize {
                for x in 0..off.width() as usize {
                    let (a, b) = (pixel(&off, x, y), pixel(&on, x, y));
                    assert!(
                        (0..3).all(|c| b[c] <= a[c]),
                        "tick {tick} ({x}, {y}): {a:?} became {b:?}"
                    );
                    darkened |= b != a;
                }
            }
            assert_eq!(off.indices(), on.indices(), "index planes differ");
            if darkened {
                break;
            }
        }
        assert!(darkened, "no cloud shadow fell on the ground");
    });
}

#[test]
fn a_giant_ground_shadow_is_solid_black_while_a_small_one_is_half_dark() {
    use crate::draw_order::{film_looking_at, push_mesh, vertex};
    use crate::scene_renderer::world_of;
    use std::collections::HashMap;
    use stunt_core::contracts::{ActorTransform, SCENERY_TERRAIN, SodModelIr};
    use stunt_core::scene::FilmScene;
    use stunt_render::RenderOptions;

    let plate = |half: f32, index: u8, class: u8| {
        let mut ir = SodModelIr::new("PLATE");
        let v = |x: f32, z: f32| vertex([x, 0.0, z], [0.0, 1.0, 0.0], index, class);
        ir.vertices = vec![
            v(-half, half),
            v(-half, -half),
            v(half, -half),
            v(half, half),
        ];
        push_mesh(&mut ir, "PLATE", 4, &[0, 1, 2, 0, 2, 3], false);
        ir
    };
    let render = |half: f32, sun_shadows: bool| {
        let ground = plate(200.0, 40, SCENERY_TERRAIN);
        let caster = plate(half, 45, 0);
        let actor = ActorTransform {
            actor_id: 0,
            model_name: String::new(),
            shape_id: 1,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0, 40.0, 0.0],
            state_mask: 0,
            casts_shadow: true,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        // Eye is below the 40 m plate, looking down at its shadow on y = 0.
        let film = film_looking_at([0.0, 10.0, 20.0], [0.0, 0.0, 0.0], vec![actor], 0x002D);
        let scene = FilmScene::new(film, HashMap::from([(1, caster)]), Some(world_of(ground)));
        let options = RenderOptions {
            look: Look::Modern,
            effects: ModernEffects {
                sun_shadows,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        };
        let mut test = common::gpu_or_skip_offscreen(&scene, Offscreen::default(), options)?;
        Some(test.draw(&scene.frame(0.0)))
    };

    common::gpu_test(|| {
        let (Some(giant), Some(giant_sun), Some(small)) = (
            render(1_000.0, false),
            render(1_000.0, true),
            render(5.0, false),
        ) else {
            return;
        };
        assert_eq!(centre(&giant), [0, 0, 0], "2,000 m shadow is solid black");
        assert_eq!(
            centre(&giant_sun),
            [0, 0, 0],
            "2,000 m shadow stays solid black with sun shadows on"
        );
        assert_ne!(
            centre(&small),
            [0, 0, 0],
            "10 m shadow stays half-dark, not solid black"
        );
    });
}

#[test]
fn a_blackout_shadow_covers_flat_ground_and_loses_to_a_nearer_wall() {
    use crate::draw_order::{film_looking_at, push_mesh, vertex};
    use crate::scene_renderer::world_of;
    use std::collections::HashMap;
    use stunt_core::contracts::{ActorTransform, SCENERY_PROP, SCENERY_TERRAIN, SodModelIr};
    use stunt_core::scene::FilmScene;
    use stunt_render::RenderOptions;

    common::gpu_test(|| {
        let mut world = SodModelIr::new("WORLD");
        let g = |x: f32, z: f32| vertex([x, 0.0, z], [0.0, 1.0, 0.0], 40, SCENERY_TERRAIN);
        world.vertices = vec![
            g(-200.0, 200.0),
            g(-200.0, -200.0),
            g(200.0, -200.0),
            g(200.0, 200.0),
        ];
        push_mesh(&mut world, "GROUND", 4, &[0, 1, 2, 0, 2, 3], false);
        // A vertical wall right between the eye (z=20) and the origin (z=0), on the left half.
        let w = |x: f32, y: f32| vertex([x, y, 10.0], [0.0, 0.0, 1.0], 45, SCENERY_PROP);
        world
            .vertices
            .extend([w(-12.0, -2.0), w(-12.0, 12.0), w(-2.0, 12.0), w(-2.0, -2.0)]);
        push_mesh(&mut world, "WALL", 4, &[4, 5, 6, 4, 6, 7], false);

        let mut caster = SodModelIr::new("GIANT");
        let p = |x: f32, z: f32| vertex([x, 0.0, z], [0.0, 1.0, 0.0], 31, 0);
        caster.vertices = vec![
            p(-1_000.0, 1_000.0),
            p(-1_000.0, -1_000.0),
            p(1_000.0, -1_000.0),
            p(1_000.0, 1_000.0),
        ];
        push_mesh(&mut caster, "GIANT", 4, &[0, 1, 2, 0, 2, 3], false);

        let actor = ActorTransform {
            actor_id: 0,
            model_name: String::new(),
            shape_id: 1,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0, 40.0, 0.0],
            state_mask: 0,
            casts_shadow: true,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        let film = film_looking_at([0.0, 10.0, 20.0], [0.0, 0.0, 0.0], vec![actor], 0x002D);
        let scene = FilmScene::new(film, HashMap::from([(1, caster)]), Some(world_of(world)));
        let options = RenderOptions {
            look: Look::Modern,
            ..RenderOptions::default()
        };
        let Some(mut test) = common::gpu_or_skip_offscreen(&scene, Offscreen::default(), options)
        else {
            return;
        };
        let page = test.draw(&scene.frame(0.0));
        // Right side shows the blackout shadow over flat ground.
        assert_eq!(
            pixel(
                &page,
                3 * page.width() as usize / 4,
                page.height() as usize / 2
            ),
            [0, 0, 0],
            "blackout shadow covers flat ground"
        );
        // Left side shows the nearer wall.
        assert_ne!(
            pixel(&page, page.width() as usize / 4, page.height() as usize / 2),
            [0, 0, 0],
            "nearer wall hides the blackout shadow"
        );
    });
}

#[derive(Clone, Copy)]
enum NightCover {
    Exposed,
    Backdrop,
    PaintedBackdrop,
    Shadow,
}

fn render_night_cover(
    cover: NightCover,
    floor_y: f32,
    lamp: bool,
    lamp_lights: bool,
) -> Option<RenderedPage> {
    use crate::draw_order::{film_looking_at, push_mesh, vertex};
    use crate::modern::tilted_facet;
    use crate::modern_lamp_lights::push_dots;
    use crate::modern_lamps::PLAIN;
    use crate::scene_renderer::world_of;
    use std::collections::HashMap;
    use stunt_core::contracts::{
        ActorTransform, ListPaint, SCENERY_PROP, SCENERY_TERRAIN, SodModelIr,
    };
    use stunt_core::scene::FilmScene;
    use stunt_render::{RenderOptions, SunPreset};

    let mut world = SodModelIr::new("FLOOR");
    let class = if floor_y == 0.0 {
        SCENERY_TERRAIN
    } else {
        SCENERY_PROP
    };
    let floor = |x, z| vertex([x, floor_y, z], [0.0, 1.0, 0.0], 40, class);
    world.vertices = vec![
        floor(-200.0, 200.0),
        floor(-200.0, -200.0),
        floor(200.0, -200.0),
        floor(200.0, 200.0),
    ];
    push_mesh(&mut world, "FLOOR", 4, &[0, 1, 2, 0, 2, 3], false);
    if lamp {
        // The floor hides the lamp's core. Its light alone can brighten exposed ground.
        push_dots(&mut world, &[[0.0, -0.3, 0.0]]);
    }
    let actor = |position_meters, casts_shadow| ActorTransform {
        actor_id: 0,
        model_name: String::new(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters,
        state_mask: 0,
        casts_shadow,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let mut shapes = HashMap::new();
    let actors = match cover {
        NightCover::Exposed => Vec::new(),
        NightCover::Backdrop | NightCover::PaintedBackdrop => {
            let mut backdrop = facet(1_000.0, 0, UNSHADED);
            if matches!(cover, NightCover::PaintedBackdrop) {
                backdrop.paint = Some(ListPaint {
                    places: vec![0; backdrop.indices.len() / 3],
                    sorts: Vec::new(),
                });
            }
            shapes.insert(1, backdrop);
            // The lamp is behind the backdrop and close enough for its pool to reach it.
            vec![actor([0.0, 0.0, 0.1], false)]
        }
        NightCover::Shadow => {
            shapes.insert(1, tilted_facet(1_000.0, 45, UNSHADED, [0.0, 0.0, -1.0]));
            vec![actor([0.0, 40.0, 0.0], true)]
        }
    };
    let film = film_looking_at([0.0, 9.0, 14.0], [0.0, 0.0, 0.0], actors, 0x002D);
    let scene = FilmScene::new(film, shapes, Some(world_of(world)));
    let options = RenderOptions {
        look: Look::Modern,
        effects: ModernEffects {
            sun: SunPreset::Dusk,
            lamp_lights,
            ..PLAIN
        },
        ..RenderOptions::default()
    };
    let mut test = common::gpu_or_skip_offscreen(&scene, Offscreen::new(640, 480), options)?;
    let mut frame = scene.frame(0.0);
    if matches!(cover, NightCover::PaintedBackdrop) {
        frame.paint_order = vec![0];
    }
    Some(test.draw(&frame))
}

#[test]
fn a_world_lamp_lights_exposed_ground_but_leaves_blackouts_black_at_night() {
    common::gpu_test(|| {
        for lamp_lights in [false, true] {
            let (Some(unlit), Some(lit), Some(backdrop), Some(shadow)) = (
                render_night_cover(NightCover::Exposed, 0.0, false, lamp_lights),
                render_night_cover(NightCover::Exposed, 0.0, true, lamp_lights),
                render_night_cover(NightCover::Backdrop, 0.0, true, lamp_lights),
                render_night_cover(NightCover::Shadow, 0.0, true, lamp_lights),
            ) else {
                return;
            };
            let control = (centre(&unlit), centre(&lit));
            let covered = (centre(&backdrop), centre(&shadow));
            eprintln!("lamp_lights={lamp_lights}, exposed={control:?}, covered={covered:?}");
            assert!(
                control.1 != control.0
                    && control
                        .1
                        .iter()
                        .zip(control.0)
                        .all(|(&lit, unlit)| lit >= unlit),
                "the lamp brightens the exposed floor"
            );
            assert_eq!(covered.0, [0, 0, 0], "the backdrop stays black");
            assert_eq!(covered.1, [0, 0, 0], "the blackout shadow stays black");
        }
    });
}

#[test]
fn a_painted_backdrop_leaves_a_nearer_prop_lit_at_night() {
    common::gpu_test(|| {
        for lamp_lights in [false, true] {
            // Raising the surface 15 cm brings it in front of the backdrop on the centre ray.
            let render = |cover, lamp| render_night_cover(cover, 0.15, lamp, lamp_lights);
            let (Some(unlit), Some(lit), Some(occluded), Some(visible)) = (
                render(NightCover::Exposed, false),
                render(NightCover::Exposed, true),
                render(NightCover::PaintedBackdrop, true),
                render_night_cover(NightCover::PaintedBackdrop, 0.0, true, lamp_lights),
            ) else {
                return;
            };
            let (unlit, lit, occluded, visible) = (
                centre(&unlit),
                centre(&lit),
                centre(&occluded),
                centre(&visible),
            );
            eprintln!(
                "lamp_lights={lamp_lights}, prop={unlit:?} to {lit:?}, with backdrop={occluded:?}, visible backdrop={visible:?}"
            );
            assert!(lit.into_iter().zip(unlit).any(|(lit, unlit)| lit > unlit));
            assert_eq!(occluded, lit, "the lamp still lights the nearer prop");
            assert_eq!(
                visible,
                [0, 0, 0],
                "the visible painted backdrop stays black"
            );
        }
    });
}
