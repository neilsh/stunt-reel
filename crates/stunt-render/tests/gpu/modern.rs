//! Pins the viewer-only modern look beside the parity look: it lights an unshaded facet by its
//! normal against the sun (brighter toward it than away from it) with a sky fill that keeps a
//! facet turned from the sun well above the dark floor, smooths a pre-shaded Gouraud ramp that
//! the parity look steps, leaves a pre-shaded facet unlit, fades distance into the horizon sky
//! colour, and changes no index or layer of the page, only its colour. Its sky is a smooth
//! gradient that is the horizon colour at and below the horizon, the zenith colour straight up,
//! never steps by more than one palette entry, glows softly round the sun, and leaves the parity
//! sky's index plane alone. It also pins the ocean's fog against a small quad in the same plane.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{
    NIGHT_SKY, assert_fades, assert_grey, film_in_palette, film_looking_at, film_with_sky,
    push_mesh, shoot_fades, shoot_grey, terrain_world, tile, vertex,
};
use crate::scene_renderer::world_of;

use std::collections::HashMap;

use stunt_core::contracts::{
    ActorTransform, EmissiveMaterial, GroundKind, MaterialTable, NodeKind, PaletteControls,
    SCENERY_OCEAN, SCENERY_PROP, SCENERY_TERRAIN, Sheen, SodModelIr, SodVertex,
    VERTEX_FLAG_PRESHADED, VisibilityCondition, WindowMode,
};
use stunt_core::flm::FilmTimeline;
use stunt_core::island_palette::IslandPalette;
use stunt_core::scene::FilmScene;
use stunt_core::sod::ShadeLight;
use stunt_core::world::GROUND_NODE;
use stunt_render::{
    DEFAULT_CLEAR_PALETTE_INDEX, Look, ModernEffects, ModernUniform, Offscreen, RenderOptions,
    RenderedPage,
};

/// `SodVertex::flags` of an unshaded face, which the modern look lights by its normal.
pub(crate) const UNSHADED: u8 = 4;
/// The horizon sky band the modern fog fades to (`FOG_INDEX` in `mode13h.wgsl`).
const FOG_INDEX: u8 = 238;
/// The index the probe facet is drawn in.
pub(crate) const FACET_INDEX: u8 = 40;
/// The ocean's palette index (`OCEAN_COLOR` in stunt-core world/mesh.rs).
const OCEAN: u8 = 208;

/// A square facing the camera at `+z`, of half-width `s`, in palette index `index`.
pub(crate) fn facet(s: f32, index: u8, flags: u8) -> SodModelIr {
    tilted_facet(s, index, flags, [0.0, 1.0, 0.0])
}

/// A square of half-width `s` spanned by the `x` axis and `up` (in the `y`-`z` plane), whose
/// normal is `x × up`: `[0, 1, 0]` is upright, facing the camera at `+z`. The film's sun is
/// nearly straight up, so `[0, 0.7071, -0.7071]` (normal toward the sun and the camera) is lit
/// and `[0, 0.7071, 0.7071]` (normal away from the sun, still toward the camera) is not.
pub(crate) fn tilted_facet(s: f32, index: u8, flags: u8, up: [f32; 3]) -> SodModelIr {
    let normal = [0.0, -up[2], up[1]];
    let at = |x: f32, y: f32| SodVertex {
        position: [x, y * up[1], y * up[2]],
        normal,
        palette_index: index,
        flags,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let mut ir = SodModelIr::new("FACET");
    // Clockwise from the camera, like the SOD models.
    ir.vertices = vec![at(-s, -s), at(-s, s), at(s, s), at(s, -s)];
    push_mesh(&mut ir, "FACET", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

/// The least share of the parity colour's brightness a facet turned from the sun keeps: the
/// fill alone, about three fifths of what level ground takes.
const LIT_SHARE: f64 = 0.5;

/// Renders `ir` seen from `distance` metres in `look`, or `None` without a GPU adapter.
fn shoot(ir: SodModelIr, distance: f32, look: Look) -> Option<RenderedPage> {
    shoot_with_sky(ir, distance, look, PaletteControls::default().sky)
}

/// [`shoot`] in a film whose variable 13 is `sky`, which sets the sun.
fn shoot_with_sky(ir: SodModelIr, distance: f32, look: Look, sky: u16) -> Option<RenderedPage> {
    let scene =
        FilmScene::with_single_model(film_with_sky([0.0, 0.0, distance], Vec::new(), sky), ir);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::default(),
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The page's colour at its centre pixel.
fn centre(page: &RenderedPage) -> [u8; 3] {
    let at = (page.height() / 2 * page.width() + page.width() / 2) as usize * 4;
    let pixel = page
        .rgba()
        .get(at..at + 3)
        .expect("the centre is on the page");
    pixel.try_into().expect("three bytes")
}

fn brightness(rgb: [u8; 3]) -> u32 {
    rgb.iter().map(|&c| u32::from(c)).sum()
}

#[test]
fn an_upright_facet_is_dimmed_and_only_its_colour_changes() {
    common::gpu_test(|| {
        let ir = || facet(2.0, FACET_INDEX, UNSHADED);
        let (Some(parity), Some(modern)) = (
            shoot(ir(), 10.0, Look::Mode13h),
            shoot(ir(), 10.0, Look::Modern),
        ) else {
            return;
        };
        assert_ne!(parity.rgba(), modern.rgba(), "the looks draw differently");
        assert!(
            brightness(centre(&modern)) < brightness(centre(&parity)),
            "{:?} not darker than {:?}",
            centre(&modern),
            centre(&parity)
        );
        // The index, layer and shape planes are the parity look's but at the edges, which the
        // modern look draws unsnapped.
        common::assert_planes_match_off_edges(&parity, &modern);
    });
}

#[test]
fn a_facet_toward_the_sun_is_brighter_than_one_turned_from_it() {
    common::gpu_test(|| {
        let tilt = std::f32::consts::FRAC_1_SQRT_2;
        let facet = |up| tilted_facet(2.0, FACET_INDEX, UNSHADED, up);
        let (Some(toward), Some(away), Some(parity)) = (
            shoot(facet([0.0, tilt, -tilt]), 10.0, Look::Modern),
            shoot(facet([0.0, tilt, tilt]), 10.0, Look::Modern),
            shoot(facet([0.0, tilt, -tilt]), 10.0, Look::Mode13h),
        ) else {
            return;
        };
        let (toward, away, parity) = (centre(&toward), centre(&away), centre(&parity));
        assert!(
            brightness(toward) > brightness(away),
            "toward {toward:?} not brighter than away {away:?}"
        );
        assert!(
            brightness(toward) <= brightness(parity),
            "lighting only dims: {toward:?} vs {parity:?}"
        );
    });
}

#[test]
fn a_facet_turned_from_the_sun_keeps_most_of_its_colour() {
    common::gpu_test(|| {
        // The film's sun is nearly straight up, a hair off the wall's plane: whichever side the
        // camera is on, the wall takes almost no sun, so what it keeps is the fill.
        let mut darkest = None;
        for z in [10.0, -10.0] {
            let (Some(parity), Some(modern)) = (
                shoot(facet(2.0, FACET_INDEX, UNSHADED), z, Look::Mode13h),
                shoot(facet(2.0, FACET_INDEX, UNSHADED), z, Look::Modern),
            ) else {
                return;
            };
            // Only a shot that draws the facet at its centre: from behind it is culled, and the
            // centre is the sky, which the two looks colour differently.
            let middle = (parity.height() / 2 * parity.width() + parity.width() / 2) as usize;
            if parity.indices()[middle] != FACET_INDEX {
                continue;
            }
            let share =
                f64::from(brightness(centre(&modern))) / f64::from(brightness(centre(&parity)));
            assert!(share <= 1.0, "lighting only dims: {share} at z {z}");
            darkest = Some(darkest.map_or(share, |d: f64| d.min(share)));
        }
        let darkest = darkest.expect("the facet is drawn from one side at least");
        assert!(
            darkest >= LIT_SHARE,
            "a wall turned from the sun keeps {darkest} of its colour, under {LIT_SHARE}"
        );
    });
}

/// The horizon sky and a sub-pixel facet the sky tests aim away from: the scene they shoot has
/// no geometry in view, so only the sky's pixels are read.
fn nothing() -> SodModelIr {
    facet(0.001, FACET_INDEX, UNSHADED)
}

/// Renders the sky seen from the origin looking toward `target` (the facet is at the origin,
/// out of view), in a film whose variable 13 is `sky`, or `None` without a GPU adapter.
fn shoot_sky(target: [f32; 3], look: Look, sky: u16) -> Option<RenderedPage> {
    shoot_sky_with(
        target,
        look,
        sky,
        ModernEffects::default(),
        Offscreen::default(),
    )
}

/// [`shoot_sky`] with the modern `effects` on, into `target`.
pub(crate) fn shoot_sky_with(
    target: [f32; 3],
    look: Look,
    sky: u16,
    effects: ModernEffects,
    page: Offscreen,
) -> Option<RenderedPage> {
    let scene = FilmScene::with_single_model(
        film_looking_at([0.0, 0.0, 0.0], target, Vec::new(), sky),
        nothing(),
    );
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        page,
        RenderOptions {
            look,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The colour at column `x`, row `y`.
pub(crate) fn pixel(page: &RenderedPage, x: usize, y: usize) -> [u8; 3] {
    let at = (y * page.width() as usize + x) * 4;
    page.rgba()
        .get(at..at + 3)
        .and_then(|rgb| rgb.try_into().ok())
        .expect("the pixel is on the page")
}

/// The colours down column `x`, top row first.
fn column(page: &RenderedPage, x: usize) -> Vec<[u8; 3]> {
    (0..page.height() as usize)
        .map(|y| pixel(page, x, y))
        .collect()
}

/// The colour of palette index `index` as the modern look draws a pre-shaded facet in it (full
/// brightness, no light, near) in a film whose variable 13 is `sky`.
fn palette_colour(index: u8, sky: u16) -> Option<[u8; 3]> {
    shoot_with_sky(
        facet(2.0, index, VERTEX_FLAG_PRESHADED),
        10.0,
        Look::Modern,
        sky,
    )
    .map(|page| centre(&page))
}

/// A film variable 13 whose sun is at least `0.5` below the horizon, so no glow reaches the
/// views that look up or level; the one darkening the palette least.
fn sky_with_the_sun_below() -> u16 {
    let night = |sky: u16| (i32::from(sky.cast_signed()).abs() - 0x2000).clamp(0, 0x4000);
    (0..=u16::MAX)
        .filter(|&sky| ShadeLight::world(sky).sun_direction()[1] <= -0.5)
        .min_by_key(|&sky| night(sky))
        .expect("some sun lies below the horizon")
}

/// A target 100 m away at `degrees` above the horizon, heading `+z`.
fn pitched(degrees: f32) -> [f32; 3] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [0.0, 100.0 * sin, 100.0 * cos]
}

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

/// A film variable 13 whose sun is behind both facets of
/// [`an_upward_facet_is_brighter_than_a_downward_one_at_the_same_angle`], so neither takes any
/// Lambert light and the test sees only the sky fill; the one darkening the palette least.
fn sky_with_the_sun_behind(sin: f32, cos: f32) -> u16 {
    let night = |sky: u16| (i32::from(sky.cast_signed()).abs() - 0x2000).clamp(0, 0x4000);
    (0..=u16::MAX)
        .filter(|&sky| {
            let [_, y, z] = ShadeLight::world(sky).sun_direction();
            // The facets' normals are (0, +-sin, cos), toward the camera at +z.
            y.abs() * sin + z * cos <= 0.0
        })
        .min_by_key(|&sky| night(sky))
        .expect("some sun lies behind both facets")
}

#[test]
fn an_upward_facet_is_brighter_than_a_downward_one_at_the_same_angle() {
    common::gpu_test(|| {
        // Both are tilted 20 degrees from upright, toward the camera at +z: the upward one
        // faces the sky, the downward one the ground. The sun is put behind both, so the
        // difference is the hemisphere fill's alone.
        let (sin, cos) = 20.0f32.to_radians().sin_cos();
        let sky = sky_with_the_sun_behind(sin, cos);
        let tilted = |up| tilted_facet(2.0, FACET_INDEX, UNSHADED, up);
        let (Some(upward), Some(downward)) = (
            shoot_with_sky(tilted([0.0, cos, -sin]), 10.0, Look::Modern, sky),
            shoot_with_sky(tilted([0.0, cos, sin]), 10.0, Look::Modern, sky),
        ) else {
            return;
        };
        let (upward, downward) = (centre(&upward), centre(&downward));
        assert!(
            brightness(upward) > brightness(downward),
            "upward {upward:?} not brighter than downward {downward:?} with sky {sky:#x}"
        );
    });
}

/// The facet of [`facet`] drawn pre-shaded as a Gouraud ramp from palette index `left` to `right`.
fn ramp(left: u8, right: u8) -> SodModelIr {
    let mut ir = facet(2.0, left, VERTEX_FLAG_PRESHADED);
    for vertex in ir.vertices.iter_mut().skip(2) {
        vertex.palette_index = right;
    }
    ir
}

/// The page's colours along its middle row.
fn middle_row(page: &RenderedPage) -> Vec<[u8; 3]> {
    let width = page.width() as usize;
    page.rgba()
        .chunks_exact(width * 4)
        .nth(page.height() as usize / 2)
        .expect("the middle row is on the page")
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&[r, g, b, _]| [r, g, b])
        .collect()
}

/// The largest per-channel jump between adjacent pixels of `row`.
fn largest_step(row: &[[u8; 3]]) -> u8 {
    row.iter()
        .zip(row.iter().skip(1))
        .flat_map(|(a, b)| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)))
        .max()
        .unwrap_or(0)
}

#[test]
fn a_preshaded_ramp_is_smoother_than_the_parity_looks_steps() {
    common::gpu_test(|| {
        let (Some(parity), Some(modern)) = (
            shoot(common::as_decoded(ramp(16, 31)), 10.0, Look::Mode13h),
            shoot(ramp(16, 31), 10.0, Look::Modern),
        ) else {
            return;
        };
        // Only the facet's pixels: the middle row's parity indices 16..=31. Its edge against
        // the sky is a far larger jump than any inside the ramp.
        let on_facet = |row: &[[u8; 3]], indices: &[u8]| -> Vec<[u8; 3]> {
            row.iter()
                .zip(indices)
                .filter(|&(_, index)| (16..=31).contains(index))
                .map(|(colour, _)| *colour)
                .collect()
        };
        let width = parity.width() as usize;
        let indices = parity
            .indices()
            .chunks_exact(width)
            .nth(parity.height() as usize / 2)
            .expect("the middle row is on the page");
        let parity_facet = on_facet(&middle_row(&parity), indices);
        let modern_facet = on_facet(&middle_row(&modern), indices);
        assert_eq!(parity_facet.len(), modern_facet.len());
        let distinct = |row: &[[u8; 3]]| {
            let mut colours = row.to_vec();
            colours.sort_unstable();
            colours.dedup();
            colours.len()
        };
        assert_eq!(
            distinct(&parity_facet),
            16,
            "the parity ramp steps through 16 entries"
        );
        assert!(
            distinct(&modern_facet) > distinct(&parity_facet),
            "{} colours, the parity look's {}",
            distinct(&modern_facet),
            distinct(&parity_facet)
        );
        // The parity facet's largest step is the largest between adjacent entries 16..=31;
        // the blend between two adjacent entries never jumps further than that.
        assert!(
            largest_step(&modern_facet) <= largest_step(&parity_facet),
            "step {} over the largest palette step {}",
            largest_step(&modern_facet),
            largest_step(&parity_facet)
        );
        // The planes stay the parity look's but at the edges, which the modern look draws
        // unsnapped.
        common::assert_planes_match_off_edges(&parity, &modern);
    });
}

#[test]
fn a_preshaded_facet_is_not_lit_again() {
    common::gpu_test(|| {
        let ir = || facet(2.0, FACET_INDEX, VERTEX_FLAG_PRESHADED);
        let (Some(parity), Some(modern)) = (
            shoot(ir(), 10.0, Look::Mode13h),
            shoot(ir(), 10.0, Look::Modern),
        ) else {
            return;
        };
        assert_eq!(centre(&modern), centre(&parity));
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

const GRADE: ModernEffects = ModernEffects {
    grade: true,
    vignette: false,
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
const VIGNETTE: ModernEffects = ModernEffects {
    grade: false,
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

/// [`shoot_with_sky`] in the modern look with `effects`, at the default sky.
fn shoot_effects(ir: SodModelIr, distance: f32, effects: ModernEffects) -> Option<RenderedPage> {
    let scene = FilmScene::with_single_model(
        film_with_sky(
            [0.0, 0.0, distance],
            Vec::new(),
            PaletteControls::default().sky,
        ),
        ir,
    );
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::default(),
        RenderOptions {
            look: Look::Modern,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// A pre-shaded facet in palette `index`, which the modern look draws in that index's colour
/// untouched, filling the page's centre.
pub(crate) fn preshaded(index: u8) -> SodModelIr {
    facet(2.0, index, VERTEX_FLAG_PRESHADED)
}

/// What the grade makes of `rgb`, in 8-bit units, by the formula in `modern_finish`.
fn graded(rgb: [u8; 3]) -> [f32; 3] {
    let c = rgb.map(|v| f32::from(v) / 255.0);
    let luma = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let channel = |c: f32, warm: f32| {
        let saturated = luma + (c - luma) * ModernUniform::GRADE_SATURATION;
        let contrasted = (saturated - 0.5) * ModernUniform::GRADE_CONTRAST + 0.5;
        (contrasted + ModernUniform::GRADE_WARM * warm).clamp(0.0, 1.0) * 255.0
    };
    let [r, g, b] = c;
    [channel(r, 1.0), channel(g, 0.35), channel(b, -1.0)]
}

/// Whether `got` is within `tolerance` of `want` on each channel.
fn near(got: [u8; 3], want: [f32; 3], tolerance: f32) -> bool {
    got.iter()
        .zip(want)
        .all(|(&got, want)| (f32::from(got) - want).abs() <= tolerance)
}

/// A pair of palette indices (`0..224`, clear of the sky) whose entries read as a light grey
/// and as the most saturated colour of middling brightness: both are changed by the grade and
/// neither is clamped by it.
fn grey_and_colour_indices() -> (u8, u8) {
    let palette = PaletteControls::default().film_palette();
    let entries = || (0..224u8).zip(palette);
    let grey = entries()
        .filter(|&(_, (r, g, b))| r == g && g == b && (150..235).contains(&r))
        .map(|(i, _)| i)
        .next()
        .expect("a light grey in the palette");
    let chroma = |(r, g, b): (u8, u8, u8)| i32::from(r.max(g).max(b)) - i32::from(r.min(g).min(b));
    let colour = entries()
        .filter(|&(_, (r, g, b))| {
            (60..200).contains(&((u32::from(r) + u32::from(g) + u32::from(b)) / 3))
        })
        .max_by_key(|&(_, rgb)| chroma(rgb))
        .map(|(i, _)| i)
        .expect("a saturated colour in the palette");
    (grey, colour)
}

#[test]
fn each_effect_alone_changes_the_modern_page_and_only_its_colour() {
    common::gpu_test(|| {
        let ir = || facet(2.0, FACET_INDEX, UNSHADED);
        let (Some(plain), Some(graded), Some(vignetted)) = (
            shoot(ir(), 10.0, Look::Modern),
            shoot_effects(ir(), 10.0, GRADE),
            shoot_effects(ir(), 10.0, VIGNETTE),
        ) else {
            return;
        };
        assert_ne!(plain.rgba(), graded.rgba(), "the grade changes the page");
        assert_ne!(
            plain.rgba(),
            vignetted.rgba(),
            "the vignette changes the page"
        );
        // Only the colour: the index, layer and shape planes are the parity look's.
        for page in [&graded, &vignetted] {
            assert_eq!(plain.indices(), page.indices());
            assert_eq!(plain.layers(), page.layers());
            assert_eq!(plain.shapes(), page.shapes());
        }
    });
}

#[test]
fn the_effects_do_nothing_in_the_mode13h_look() {
    common::gpu_test(|| {
        let scene = || {
            FilmScene::with_single_model(
                film_with_sky([0.0, 0.0, 10.0], Vec::new(), PaletteControls::default().sky),
                facet(2.0, FACET_INDEX, UNSHADED),
            )
        };
        let draw = |effects| {
            let scene = scene();
            let mut test = common::gpu_or_skip_offscreen(
                &scene,
                Offscreen::default(),
                RenderOptions {
                    effects,
                    ..RenderOptions::default()
                },
            )?;
            Some(test.draw(&scene.frame(0.0)))
        };
        let (Some(plain), Some(both)) = (
            draw(ModernEffects::default()),
            draw(ModernEffects {
                grade: true,
                vignette: true,
                detail: false,
                antialias: true,
                cel: false,
                bloom: true,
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
            }),
        ) else {
            return;
        };
        assert_eq!(plain.rgba(), both.rgba());
    });
}

/// The vignette's darkening at distance `r` from the view's centre over its half-diagonal.
fn vignette_factor(r: f32) -> f32 {
    let t = ((r - ModernUniform::VIGNETTE_START)
        / (ModernUniform::VIGNETTE_END - ModernUniform::VIGNETTE_START))
        .clamp(0.0, 1.0);
    1.0 - ModernUniform::VIGNETTE * t * t * (3.0 - 2.0 * t)
}

/// Every pixel of `with` inside `view` (`[x, y, width, height]` in whole pixels) is `without` times the
/// vignette's factor at its distance from the view's centre, to within `1.5` levels: the stored
/// `plain` level is up to half a level from the float it was written from, and the vignetted value
/// rounds again, so exact rounding totals 1.0 and an API's permitted 0.6 per conversion about 1.2;
/// returns the pixels checked and how many the vignette took at least `30` from in the sum of the three channels.
fn check_vignette(without: &RenderedPage, with: &RenderedPage, view: [u16; 4]) -> (u32, u32) {
    let [vx, vy, vw, vh] = view.map(f32::from);
    let half_diagonal = 0.5 * vw.hypot(vh);
    let (mut checked, mut darkened) = (0, 0);
    for y in 0..usize::from(view[1] + view[3]) {
        for x in 0..usize::from(view[0] + view[2]) {
            let (px, py) = (u16::try_from(x).unwrap(), u16::try_from(y).unwrap());
            let r = (f32::from(px) + 0.5 - (vx + 0.5 * vw))
                .hypot(f32::from(py) + 0.5 - (vy + 0.5 * vh))
                / half_diagonal;
            let (plain, got) = (pixel(without, x, y), pixel(with, x, y));
            let factor = vignette_factor(r);
            assert!(
                near(got, plain.map(|c| f32::from(c) * factor), 1.5),
                "pixel ({x}, {y}) at r {r}: {plain:?} * {factor} is not {got:?}"
            );
            checked += 1;
            darkened += u32::from(brightness(plain) >= brightness(got) + 30);
        }
    }
    (checked, darkened)
}

#[test]
fn the_vignette_leaves_the_centre_and_darkens_the_corners_by_its_formula() {
    common::gpu_test(|| {
        let (Some(without), Some(with)) = (
            shoot_sky(pitched(20.0), Look::Modern, PaletteControls::default().sky),
            shoot_sky_with(
                pitched(20.0),
                Look::Modern,
                PaletteControls::default().sky,
                VIGNETTE,
                Offscreen::default(),
            ),
        ) else {
            return;
        };
        let (w, h) = (without.width() as usize, without.height() as usize);
        assert_eq!(pixel(&without, w / 2, h / 2), pixel(&with, w / 2, h / 2));
        let corner = [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)];
        for (x, y) in corner {
            // The corner pixel's r is within a pixel of 1, so it takes all of the vignette.
            let (plain, got) = (pixel(&without, x, y), pixel(&with, x, y));
            let darkest = brightness(plain) as f32 * (1.0 - 0.9 * ModernUniform::VIGNETTE);
            assert!(
                brightness(got) as f32 <= darkest,
                "corner ({x}, {y}) {got:?} is not darker than {plain:?} by most of the vignette"
            );
        }
        let (checked, darkened) = check_vignette(
            &without,
            &with,
            [0, 0, u16::try_from(w).unwrap(), u16::try_from(h).unwrap()],
        );
        assert_eq!(checked as usize, w * h);
        assert!(
            darkened > checked / 10,
            "{darkened} of {checked} pixels darkened"
        );
    });
}

#[test]
fn the_vignette_centres_on_the_rows_the_scene_is_drawn_into() {
    common::gpu_test(|| {
        // The scene fills the top 40 rows of the page: the view's centre is row 20, not the
        // page's row 120, so the top row's middle (r = 0.12 of the view) keeps its colour where
        // it would be a few levels dimmer measured from the page's centre, and the rows below the
        // view, which the scene does not draw, are untouched.
        let page = Offscreen::default().with_viewport_rows(40);
        let sky = PaletteControls::default().sky;
        let (Some(without), Some(with)) = (
            shoot_sky_with(
                pitched(20.0),
                Look::Modern,
                sky,
                ModernEffects::default(),
                page,
            ),
            shoot_sky_with(pitched(20.0), Look::Modern, sky, VIGNETTE, page),
        ) else {
            return;
        };
        let w = without.width() as usize;
        assert_eq!(pixel(&without, w / 2, 0), pixel(&with, w / 2, 0));
        let (checked, darkened) =
            check_vignette(&without, &with, [0, 0, u16::try_from(w).unwrap(), 40]);
        assert_eq!(checked as usize, w * 40);
        assert!(
            darkened > checked / 10,
            "{darkened} of {checked} pixels darkened"
        );
        let below = 40 * w * 4;
        assert!(without.rgba().len() > below, "rows below the view exist");
        assert_eq!(
            without.rgba().get(below..),
            with.rgba().get(below..),
            "rows 40 and below, which the scene does not draw, are untouched"
        );
    });
}

#[test]
fn the_grade_on_a_known_grey_and_a_known_colour_matches_its_formula() {
    common::gpu_test(|| {
        let (grey, colour) = grey_and_colour_indices();
        for index in [grey, colour] {
            let (Some(plain), Some(with)) = (
                shoot_effects(preshaded(index), 10.0, ModernEffects::default()),
                shoot_effects(preshaded(index), 10.0, GRADE),
            ) else {
                return;
            };
            let (before, after) = (centre(&plain), centre(&with));
            assert!(
                near(after, graded(before), 1.01),
                "index {index}: {before:?} graded is {after:?}, not {:?}",
                graded(before)
            );
            assert_ne!(after, before, "index {index} is not changed by the grade");
        }
    });
}

#[test]
fn the_grade_saturates_a_colour_and_leaves_a_grey_grey_but_for_the_warm_shift() {
    common::gpu_test(|| {
        let (grey, colour) = grey_and_colour_indices();
        let chroma = |rgb: [u8; 3]| {
            i32::from(rgb.iter().max().copied().unwrap_or(0))
                - i32::from(rgb.iter().min().copied().unwrap_or(0))
        };
        let (Some(plain), Some(with)) = (
            shoot_effects(preshaded(colour), 10.0, ModernEffects::default()),
            shoot_effects(preshaded(colour), 10.0, GRADE),
        ) else {
            return;
        };
        assert!(
            chroma(centre(&with)) > chroma(centre(&plain)),
            "{:?} is not more saturated than {:?}",
            centre(&with),
            centre(&plain)
        );
        let Some(with) = shoot_effects(preshaded(grey), 10.0, GRADE) else {
            return;
        };
        let [r, g, b] = centre(&with);
        // A grey is warmed: red above blue by twice the shift, green between them.
        let warm = 2.0 * ModernUniform::GRADE_WARM * 255.0;
        let spread = f32::from(r) - f32::from(b);
        assert!(r > b && g >= b && g <= r, "{:?} is not warmed", [r, g, b]);
        assert!(
            (spread - warm).abs() <= 1.01,
            "{:?} is not {warm} warmer",
            [r, g, b]
        );
    });
}

#[test]
fn the_grade_reaches_the_sky_by_its_formula() {
    common::gpu_test(|| {
        let sky = PaletteControls::default().sky;
        let (Some(without), Some(with)) = (
            shoot_sky(pitched(20.0), Look::Modern, sky),
            shoot_sky_with(
                pitched(20.0),
                Look::Modern,
                sky,
                GRADE,
                Offscreen::default(),
            ),
        ) else {
            return;
        };
        let (w, h) = (without.width() as usize, without.height() as usize);
        let mut changed = 0;
        for y in 0..h {
            for x in 0..w {
                let (plain, got) = (pixel(&without, x, y), pixel(&with, x, y));
                assert!(
                    near(got, graded(plain), 1.6),
                    "sky pixel ({x}, {y}): {plain:?} graded is {got:?}, not {:?}",
                    graded(plain)
                );
                changed += usize::from(got != plain);
            }
        }
        assert!(changed > w * h / 2, "{changed} of {} pixels changed", w * h);
    });
}

/// A palette index (`0..224`) whose entry is the greenest of middling brightness, for ground the
/// grain takes.
fn green_index() -> u8 {
    let palette = PaletteControls::default().film_palette();
    (0..224u8)
        .zip(palette)
        .filter(|&(_, (r, g, b))| {
            (60..200).contains(&((u32::from(r) + u32::from(g) + u32::from(b)) / 3))
        })
        .max_by_key(|&(_, (r, g, b))| i32::from(g) - i32::from(r.max(b)))
        .map(|(i, _)| i)
        .expect("a green in the palette")
}

/// A flat world of one ground quad at height 0 over `corners` (`[x, z]`), in palette `index` and
/// scenery `class`.
pub(crate) fn flat_world(corners: [[f32; 2]; 4], index: u8, class: u8) -> SodModelIr {
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    let root = ir.allocate_node(
        "WORLD_BASE",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    ir.vertices = corners
        .map(|[x, z]| vertex([x, 0.0, z], [0.0, 1.0, 0.0], index, class))
        .to_vec();
    ir.indices = vec![0, 1, 2, 0, 2, 3];
    ir.allocate_node(
        GROUND_NODE,
        Some(root),
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 4,
            index_offset: 0,
            index_count: 6,
            is_decal: false,
        },
    );
    ir.root_nodes = vec![root];
    ir
}

/// A 600 m wide, 2 km long terrain quad in `index` under a camera at `eye` looking at `target`,
/// with a 6 m triangle actor 30 m ahead when `actor`.
fn ground_scene(eye: [f32; 3], target: [f32; 3], index: u8, actor: bool) -> FilmScene {
    let ir = flat_world(
        [
            [-300.0, -2000.0],
            [300.0, -2000.0],
            [300.0, 300.0],
            [-300.0, 300.0],
        ],
        index,
        SCENERY_TERRAIN,
    );
    let mut shapes = HashMap::new();
    let mut actors = Vec::new();
    if actor {
        let at = |x: f32, y: f32| SodVertex {
            palette_index: 45,
            ..vertex([x, y, 0.0], [0.0, 0.0, 1.0], 45, 0)
        };
        let mut model = SodModelIr::new("TRIANGLE");
        model.vertices = vec![at(-3.0, -3.0), at(0.0, 3.0), at(3.0, -3.0)];
        push_mesh(&mut model, "TRIANGLE", 3, &[0, 1, 2], false);
        shapes.insert(1, model);
        actors.push(ActorTransform {
            actor_id: 0,
            model_name: "TRIANGLE".to_string(),
            shape_id: 1,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0, 4.0, -30.0],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        });
    }
    FilmScene::new(
        film_looking_at(eye, target, actors, 0x002D),
        shapes,
        Some(world_of(ir)),
    )
}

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

/// The page of `scene` in `look` with `effects`, or `None` without an adapter.
fn shoot_scene(scene: &FilmScene, look: Look, effects: ModernEffects) -> Option<RenderedPage> {
    shoot_scene_at(scene, look, effects, 0.0)
}

/// [`shoot_scene`] at film tick `tick`.
fn shoot_scene_at(
    scene: &FilmScene,
    look: Look,
    effects: ModernEffects,
    tick: f32,
) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::default(),
        RenderOptions {
            look,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(tick)))
}

/// The detail on switch, nothing else.
const DETAIL: ModernEffects = ModernEffects {
    grade: false,
    vignette: false,
    detail: true,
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

/// Ground and an actor under a level camera, over the sky.
fn ground_and_actor() -> FilmScene {
    ground_scene([0.0, 12.0, 0.0], [0.0, 0.0, -85.0], green_index(), true)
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

/// The first palette index (`0..224`) of middling brightness whose entry `pick` accepts, as
/// `(r, g, b)` in 0..255.
fn index_where(pick: impl Fn(i32, i32, i32) -> bool) -> u8 {
    let palette = PaletteControls::default().film_palette();
    (0..224u8)
        .zip(palette)
        .find(|&(_, (r, g, b))| {
            let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
            (60..200).contains(&((r + g + b) / 3)) && pick(r, g, b)
        })
        .map(|(i, _)| i)
        .expect("a matching palette entry")
}

/// A grey palette index of middling brightness, for tarmac-like ground.
fn grey_index() -> u8 {
    index_where(|r, g, b| r.max(g).max(b) - r.min(g).min(b) < 6)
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

/// A model with every vertex scaled by `factor` about the origin.
trait Scaled {
    fn scaled(self, factor: f32) -> Self;
}

impl Scaled for SodModelIr {
    fn scaled(mut self, factor: f32) -> Self {
        for vertex in &mut self.vertices {
            vertex.position = vertex.position.map(|c| c * factor);
        }
        self
    }
}

/// An ocean quad of half-width `half_width` under a level camera 22 m up (as on `LOCATION` tick
/// 6500), no actors.
pub(crate) fn ocean_scene(half_width: f32) -> FilmScene {
    let h = half_width;
    let ir = flat_world([[-h, -h], [h, -h], [h, h], [-h, h]], OCEAN, SCENERY_OCEAN);
    FilmScene::new(
        film_looking_at([0.0, 22.0, 0.0], [0.0, 22.0, -1000.0], Vec::new(), 0x002D),
        HashMap::new(),
        Some(world_of(ir)),
    )
}

/// The channel-sum distance between two colours.
fn distance(a: [u8; 3], b: [u8; 3]) -> i32 {
    a.iter()
        .zip(b)
        .map(|(&p, q)| (i32::from(p) - i32::from(q)).abs())
        .sum()
}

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

/// FXAA alone.
const ANTIALIAS: ModernEffects = ModernEffects {
    grade: false,
    vignette: false,
    detail: false,
    antialias: true,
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

/// A pre-shaded square of half-width `s` in palette `index`, facing the camera at `+z` and turned
/// `degrees` about the view axis, so its edges cross the page as shallow stairs.
pub(crate) fn turned_facet(s: f32, index: u8, degrees: f32) -> SodModelIr {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let at = |x: f32, y: f32| SodVertex {
        position: [x * cos - y * sin, x * sin + y * cos, 0.0],
        normal: [0.0, 0.0, 1.0],
        palette_index: index,
        flags: VERTEX_FLAG_PRESHADED,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let mut ir = SodModelIr::new("FACET");
    ir.vertices = vec![at(-s, -s), at(-s, s), at(s, s), at(s, -s)];
    push_mesh(&mut ir, "FACET", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

/// The darkest palette entry clear of the sky (`0..224`): the most luma contrast against it.
fn darkest_index() -> u8 {
    let palette = PaletteControls::default().film_palette();
    (0..224u8)
        .zip(palette)
        .min_by_key(|&(_, (r, g, b))| {
            2126 * u32::from(r) + 7152 * u32::from(g) + 722 * u32::from(b)
        })
        .map(|(i, _)| i)
        .expect("a palette entry")
}

/// `ir` at `distance` in the modern look with `effects`, onto `page`.
pub(crate) fn shoot_page(
    ir: SodModelIr,
    distance: f32,
    effects: ModernEffects,
    page: Offscreen,
) -> Option<RenderedPage> {
    let scene = FilmScene::with_single_model(
        film_with_sky(
            [0.0, 0.0, distance],
            Vec::new(),
            PaletteControls::default().sky,
        ),
        ir,
    );
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        page,
        RenderOptions {
            look: Look::Modern,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

#[test]
fn antialiasing_a_flat_view_changes_no_byte() {
    common::gpu_test(|| {
        // FXAA's contrast test leaves every pixel of the even horizon colour to its own texel,
        // so the post pass round-trips the page exactly.
        let sky = sky_with_the_sun_below();
        let page = Offscreen::new(640, 480);
        let (Some(plain), Some(smoothed)) = (
            shoot_sky_with(
                pitched(-60.0),
                Look::Modern,
                sky,
                ModernEffects::default(),
                page,
            ),
            shoot_sky_with(pitched(-60.0), Look::Modern, sky, ANTIALIAS, page),
        ) else {
            return;
        };
        assert!(plain.rgba() == smoothed.rgba(), "the page changed");
    });
}

#[test]
fn antialiasing_smooths_a_facets_edges_and_nothing_else() {
    common::gpu_test(|| {
        let index = darkest_index();
        let page = Offscreen::new(640, 480);
        let ir = || turned_facet(2.0, index, 10.0);
        let (Some(plain), Some(smoothed)) = (
            shoot_page(ir(), 10.0, ModernEffects::default(), page),
            shoot_page(ir(), 10.0, ANTIALIAS, page),
        ) else {
            return;
        };
        let (width, height) = (plain.width() as usize, plain.height() as usize);
        let at = |x: usize, y: usize| y * width + x;
        let rgb = |page: &RenderedPage, i: usize| -> [u8; 3] {
            page.rgba()
                .get(i * 4..i * 4 + 3)
                .and_then(|rgb| rgb.try_into().ok())
                .expect("on the page")
        };
        let facet = |x: usize, y: usize| plain.indices().get(at(x, y)) == Some(&index);
        // Within `reach` pixels of the facet's edge in the unsmoothed page.
        let near_edge = |x: usize, y: usize, reach: usize| {
            let inside = facet(x, y);
            (y.saturating_sub(reach)..=(y + reach).min(height - 1)).any(|ny| {
                (x.saturating_sub(reach)..=(x + reach).min(width - 1))
                    .any(|nx| facet(nx, ny) != inside)
            })
        };
        assert!(
            (0..width * height).any(|i| plain.indices().get(i) == Some(&index)),
            "the facet is on the page"
        );

        let mut blended = 0;
        for y in 0..height {
            for x in 0..width {
                let (before, after) = (rgb(&plain, at(x, y)), rgb(&smoothed, at(x, y)));
                if before == after {
                    continue;
                }
                assert!(
                    near_edge(x, y, 3),
                    "({x}, {y}) changed four or more pixels from the edge"
                );
                // FXAA blends a pixel with a neighbour across the edge: each channel stays inside
                // its 3x3 neighbourhood's range.
                for channel in 0..3 {
                    let values = (y.saturating_sub(1)..=(y + 1).min(height - 1)).flat_map(|ny| {
                        (x.saturating_sub(1)..=(x + 1).min(width - 1)).map(move |nx| (nx, ny))
                    });
                    let values: Vec<u8> = values
                        .filter_map(|(nx, ny)| rgb(&plain, at(nx, ny)).get(channel).copied())
                        .collect();
                    let (lo, hi) = (
                        values.iter().min().copied().unwrap_or(0),
                        values.iter().max().copied().unwrap_or(255),
                    );
                    let got = after.get(channel).copied().unwrap_or(0);
                    assert!(
                        (lo..=hi).contains(&got),
                        "({x}, {y}) channel {channel} is {got}, outside {lo}..={hi}"
                    );
                }
                blended += 1;
            }
        }
        // FXAA blends a run along each step of the 10-degree stairs, across the edge: 1,668
        // pixels on lavapipe. Searching along the wrong axis (`horz_span` inverted) blends only
        // the step corners, 288, so the bound catches a wrong edge direction.
        assert!(blended >= 1000, "only {blended} pixels were smoothed");

        // Only the colour: the planes are the unsmoothed page's.
        assert_eq!(plain.indices(), smoothed.indices());
        assert_eq!(plain.layers(), smoothed.layers());
        assert_eq!(plain.shapes(), smoothed.shapes());
    });
}

#[test]
fn antialiasing_leaves_the_page_outside_the_view_at_the_clear_colour() {
    common::gpu_test(|| {
        let index = darkest_index();
        // A tall page (bars above and below; the viewer looks fill a wide one) and a page with a button-bar strip below the view;
        // the facet fills the frame's edges, so FXAA runs against the frame's border.
        for (page, view) in [
            (Offscreen::new(320, 300), [0, 30, 320, 240]),
            (
                Offscreen::new(320, 240).with_viewport_rows(185),
                [0, 0, 320, 185],
            ),
        ] {
            let (Some(plain), Some(smoothed)) = (
                shoot_page(
                    turned_facet(6.0, index, 10.0),
                    10.0,
                    ModernEffects::default(),
                    page,
                ),
                shoot_page(turned_facet(6.0, index, 10.0), 10.0, ANTIALIAS, page),
            ) else {
                return;
            };
            let [vx, vy, vw, vh] = view;
            let width = plain.width() as usize;
            let outside: Vec<usize> = (0..plain.height() as usize)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .filter(|&(x, y)| x < vx || x >= vx + vw || y < vy || y >= vy + vh)
                .map(|(x, y)| y * width + x)
                .collect();
            assert!(!outside.is_empty());
            let texel = |page: &RenderedPage, i: usize| {
                page.rgba().get(i * 4..i * 4 + 4).map(<[u8]>::to_vec)
            };
            let clear = texel(&plain, outside[0]);
            for &i in &outside {
                assert_eq!(texel(&smoothed, i), clear, "pixel {i} outside the view");
                assert_eq!(texel(&plain, i), clear, "pixel {i} outside the view");
            }
        }
    });
}

#[test]
fn antialiasing_does_nothing_in_the_diagnostic_look() {
    common::gpu_test(|| {
        let draw = |effects| {
            let scene = FilmScene::with_single_model(
                film_with_sky([0.0, 0.0, 10.0], Vec::new(), PaletteControls::default().sky),
                turned_facet(2.0, FACET_INDEX, 10.0),
            );
            let mut test = common::gpu_or_skip_offscreen(
                &scene,
                Offscreen::new(640, 480),
                RenderOptions {
                    look: Look::Diagnostic,
                    effects,
                    ..RenderOptions::default()
                },
            )?;
            Some(test.draw(&scene.frame(0.0)))
        };
        let (Some(plain), Some(smoothed)) = (draw(ModernEffects::default()), draw(ANTIALIAS))
        else {
            return;
        };
        assert!(plain.rgba() == smoothed.rgba(), "the page changed");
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
        // above them, so the far quarter's mean red stays well under the horizon sky's (about
        // 0.57 of it on lavapipe; 0.97 when the mix overshot by `DETAIL_SCALE`).
        let sky_red = (0..off.width() as usize)
            .map(|x| f64::from(pixel(&on, x, top - 2)[0]))
            .fold(0.0, f64::max);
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

/// The column of the facet's left edge on the page's middle row in `look`, on a 1280x960 page
/// (four page pixels to a Mode 13h pixel), seen from each `(x, 0, 10)` of `xs` looking down -z;
/// and how many page pixels the true edge moves per metre the eye moves.
///
/// One renderer draws every eye through a camera override: opening one per eye made the test
/// the `gpu` binary's slowest, past its deadline on a slow runner.
#[expect(
    clippy::unwrap_in_result,
    reason = "None is a missing GPU adapter; a page without the facet is the test's failure"
)]
fn left_edges_at(look: Look, xs: &[f32]) -> Option<Vec<(usize, f32)>> {
    let scene_from = |x: f32| {
        FilmScene::with_single_model(
            film_looking_at(
                [x, 0.0, 10.0],
                [x, 0.0, 0.0],
                Vec::new(),
                PaletteControls::default().sky,
            ),
            common::as_decoded(facet(2.0, FACET_INDEX, UNSHADED)),
        )
    };
    let scene = scene_from(0.0);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(1280, 960),
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    let frame = scene.frame(0.0);
    let edges = xs
        .iter()
        .map(|&x| {
            let mut controller = stunt_render::CameraController::default();
            controller.set_authored_transform(scene_from(x).frame(0.0).view);
            let page = test.draw_with(&frame, Some(&controller));
            let project = |px: f32| {
                let clip = controller.world_view_proj() * glam::Vec4::new(px, 0.0, 0.0, 1.0);
                clip.x / clip.w * 640.0
            };
            let width = page.width() as usize;
            let row = page.height() as usize / 2;
            let column = (0..width)
                .find(|&c| page.indices().get(row * width + c) == Some(&FACET_INDEX))
                .expect("the facet crosses the middle row");
            (column, project(1.0) - project(0.0))
        })
        .collect();
    Some(edges)
}

/// On a large page the modern look moves an edge a page pixel at a time as the eye moves a
/// quarter of a Mode 13h pixel, where the parity look's snapping holds it, then jumps four
/// (#1488).
#[test]
fn a_modern_edge_moves_smoothly_on_a_large_page() {
    common::gpu_test(|| {
        let Some(&[(_, per_metre)]) = left_edges_at(Look::Modern, &[0.0]).as_deref() else {
            return;
        };
        // One page pixel of the true edge's motion per step, the eye moving right.
        let step = 1.0 / per_metre;
        let xs: Vec<f32> = (0..=8u8).map(|k| (f32::from(k) + 0.3) * step).collect();
        let edges = |look: Look| -> Option<Vec<usize>> {
            Some(
                left_edges_at(look, &xs)?
                    .into_iter()
                    .map(|(c, _)| c)
                    .collect(),
            )
        };
        let (Some(modern), Some(parity)) = (edges(Look::Modern), edges(Look::Mode13h)) else {
            return;
        };
        for (a, b) in modern.iter().zip(modern.iter().skip(1)) {
            assert_eq!(
                a.abs_diff(*b),
                1,
                "the modern edge moves a page pixel a step: {modern:?}"
            );
        }
        assert!(
            parity
                .iter()
                .zip(parity.iter().skip(1))
                .any(|(a, b)| a == b),
            "the parity edge holds on a Mode 13h pixel for a step: {parity:?}"
        );
    });
}

/// A level view of a 4 m facet 10 m ahead, drawn in `look` on `page`.
fn facet_on(look: Look, page: Offscreen) -> Option<RenderedPage> {
    let scene = FilmScene::with_single_model(
        film_with_sky([0.0, 0.0, 10.0], Vec::new(), PaletteControls::default().sky),
        turned_facet(2.0, darkest_index(), 0.0),
    );
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        page,
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

#[test]
fn a_wide_page_widens_the_viewer_looks_view_and_keeps_its_middle() {
    // Small 4:3 and 16:9 pages keep the run short under coverage instrumentation (#1591).
    common::gpu_test(|| {
        for look in [Look::Modern, Look::Diagnostic] {
            let (Some(four_three), Some(wide)) = (
                facet_on(look, Offscreen::new(480, 360)),
                facet_on(look, Offscreen::new(640, 360)),
            ) else {
                return;
            };
            // Hor+: the 4:3 view's pixels are the 16:9 one's middle 480 columns, one for one.
            // Found once, not per pixel: a palette per pixel took most of the test's run in debug.
            let darkest = darkest_index();
            let mut differ = 0;
            let mut facet = 0;
            for y in 0..360 {
                for x in 0..480 {
                    let (narrow, wide_at) = (y * 480 + x, y * 640 + x + 80);
                    let index = four_three.indices()[narrow];
                    facet += usize::from(index == darkest);
                    differ += usize::from(index != wide.indices()[wide_at]);
                }
            }
            assert!(facet > 2_500, "{look:?}: the facet covers {facet} pixels");
            assert!(differ <= 8, "{look:?}: {differ} middle pixels differ");
            // Edge to edge: the side columns hold the sky, as the 4:3 view's edge columns do, not
            // the clear colour's index a bar keeps.
            for y in [0, 50, 150] {
                for (x, edge) in [(0, 0), (639, 479)] {
                    let index = wide.indices()[y * 640 + x];
                    assert_eq!(
                        index,
                        four_three.indices()[y * 480 + edge],
                        "{look:?} ({x}, {y})"
                    );
                    assert_ne!(
                        index, DEFAULT_CLEAR_PALETTE_INDEX,
                        "{look:?} ({x}, {y}) is a bar"
                    );
                }
            }
        }
    });
}

#[test]
fn the_mode13h_look_still_pillarboxes_a_wide_page() {
    common::gpu_test(|| {
        let Some(page) = facet_on(Look::Mode13h, Offscreen::new(1280, 720)) else {
            return;
        };
        let rgba =
            |x: usize, y: usize| page.rgba()[(y * 1280 + x) * 4..(y * 1280 + x) * 4 + 4].to_vec();
        let bar = rgba(0, 0);
        for y in [0, 360, 719] {
            for x in [0, 80, 159, 1120, 1279] {
                assert_eq!(rgba(x, y), bar, "({x}, {y}) is in a bar");
            }
        }
        assert_ne!(rgba(640, 360), bar, "the facet is drawn in the frame");
    });
}

/// The clouds' on switch, nothing else.
const CLOUDS: ModernEffects = ModernEffects {
    detail: false,
    clouds: true,
    ..DETAIL
};

/// The sky seen from 12 m up looking toward `target` at film tick `tick`, with `effects`.
fn shoot_cloud_sky(target: [f32; 3], effects: ModernEffects, tick: f32) -> Option<RenderedPage> {
    let scene = FilmScene::with_single_model(
        film_looking_at(
            [0.0, 0.0, 0.0],
            target,
            Vec::new(),
            PaletteControls::default().sky,
        ),
        nothing(),
    );
    shoot_scene_at(&scene, Look::Modern, effects, tick)
}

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

/// The time of day `sun` on its own.
fn sun_at(sun: stunt_render::SunPreset) -> ModernEffects {
    ModernEffects {
        detail: false,
        sun,
        ..DETAIL
    }
}

#[test]
fn the_dusk_sky_is_warmer_toward_the_sun_and_deeper_away_from_it() {
    common::gpu_test(|| {
        // The dusk sun stands low on `-x`: look that way, just above the horizon.
        let target = [-100.0, 5.0, 0.0];
        let (Some(film), Some(dusk)) = (
            shoot_cloud_sky(target, sun_at(stunt_render::SunPreset::Film), 0.0),
            shoot_cloud_sky(target, sun_at(stunt_render::SunPreset::Dusk), 0.0),
        ) else {
            return;
        };
        let warmth = |rgb: [u8; 3]| f64::from(rgb[0]) / f64::from(rgb[2].max(1));
        let (x, y) = (film.width() as usize / 2, film.height() as usize / 3);
        let (before, after) = (pixel(&film, x, y), pixel(&dusk, x, y));
        assert!(
            warmth(after) > warmth(before) + 0.2,
            "{before:?} -> {after:?}"
        );
        // Away from the sun no glow reaches: only the time of day's tint changes the sky.
        let away = [100.0, 30.0, 0.0];
        let (Some(film_away), Some(dusk_away)) = (
            shoot_cloud_sky(away, sun_at(stunt_render::SunPreset::Film), 0.0),
            shoot_cloud_sky(away, sun_at(stunt_render::SunPreset::Dusk), 0.0),
        ) else {
            return;
        };
        let (before, after) = (pixel(&film_away, x, y), pixel(&dusk_away, x, y));
        assert!(
            brightness(after) * 10 < brightness(before) * 9,
            "the zenith side deepens: {before:?} -> {after:?}"
        );
    });
}

/// [`facet`] turned to face `-x`, toward the dusk sun.
fn facet_toward_minus_x(s: f32, index: u8) -> SodModelIr {
    let mut ir = facet(s, index, UNSHADED);
    for v in &mut ir.vertices {
        let [x, y, z] = v.position;
        v.position = [-z, y, x];
        let [nx, ny, nz] = v.normal;
        v.normal = [-nz, ny, nx];
    }
    ir
}

#[test]
fn a_wall_facing_the_dusk_sun_is_warmer_than_under_the_films() {
    common::gpu_test(|| {
        let scene = FilmScene::with_single_model(
            film_looking_at(
                [-30.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                Vec::new(),
                PaletteControls::default().sky,
            ),
            facet_toward_minus_x(2.0, FACET_INDEX).scaled(5.0),
        );
        let shot = |sun| shoot_scene_at(&scene, Look::Modern, sun_at(sun), 0.0);
        let (Some(film), Some(dusk), Some(unlit)) = (
            shot(stunt_render::SunPreset::Film),
            shot(stunt_render::SunPreset::Dusk),
            palette_colour(FACET_INDEX, PaletteControls::default().sky),
        ) else {
            return;
        };
        // The noon sun stands overhead, so the wall takes the fill alone; at dusk it takes the
        // orange sun too, warmer than its own palette colour, which a white light would keep.
        let warmth = |rgb: [u8; 3]| f64::from(rgb[0]) / f64::from(rgb[2].max(1));
        let (before, after) = (centre(&film), centre(&dusk));
        assert_ne!(before, pixel(&film, 0, 0), "the wall fills the centre");
        assert!(warmth(after) > warmth(before), "{before:?} -> {after:?}");
        assert!(
            warmth(after) > warmth(unlit) * 1.03,
            "{unlit:?} -> {after:?}"
        );
    });
}

#[test]
fn facets_tilted_further_from_level_draw_darker_under_the_films_sun() {
    common::gpu_test(|| {
        let shades: Vec<_> = [0.0f32, 30.0, 45.0, 60.0, 90.0]
            .into_iter()
            .map(|tilt| {
                let (sin, cos) = tilt.to_radians().sin_cos();
                let scene = FilmScene::with_single_model(
                    film_looking_at(
                        [0.0, 10.0, 10.0],
                        [0.0; 3],
                        Vec::new(),
                        PaletteControls::default().sky,
                    ),
                    tilted_facet(2.0, FACET_INDEX, UNSHADED, [0.0, sin, -cos]),
                );
                shoot_scene_at(&scene, Look::Modern, ModernEffects::default(), 0.0)
                    .map(|page| brightness(centre(&page)))
            })
            .collect::<Option<_>>()
            .unwrap_or_default();
        assert!(
            shades.windows(2).all(|pair| pair[0] > pair[1]),
            "level to upright: {shades:?}"
        );
    });
}

#[test]
fn dusk_and_a_night_sun_light_window_panes_and_dawn_and_noon_do_not() {
    common::gpu_test(|| {
        let shot = |mode, sky, sun| {
            let effects = ModernEffects { sun, ..DETAIL };
            shoot_scene_at(
                &windowed_wall(45, 40.0, sky, mode),
                Look::Modern,
                effects,
                25.0,
            )
        };
        let lit = |page: &RenderedPage| {
            (0..page.height() as usize)
                .flat_map(|y| (0..page.width() as usize).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    let [r, g, b] = pixel(page, x, y);
                    r > 200 && g > 140 && u16::from(r) > u16::from(b) + 60
                })
                .count()
        };
        for mode in [WindowMode::Grid, WindowMode::Glass] {
            let (Some(noon), Some(night), Some(dawn), Some(dusk)) = (
                shot(mode, 0x002D, stunt_render::SunPreset::Film),
                shot(mode, 0x4000, stunt_render::SunPreset::Film),
                shot(mode, 0x002D, stunt_render::SunPreset::Dawn),
                shot(mode, 0x002D, stunt_render::SunPreset::Dusk),
            ) else {
                return;
            };
            assert_eq!(lit(&noon), 0, "{mode:?}: no pane is lit at noon");
            assert_eq!(lit(&dawn), 0, "{mode:?}: no pane is lit at dawn");
            assert!(
                lit(&dusk) > 100,
                "{mode:?}: {} lit pixels at dusk",
                lit(&dusk)
            );
            assert!(
                lit(&night) > 100,
                "{mode:?}: {} lit pixels at night",
                lit(&night)
            );
        }
    });
}

#[test]
fn night_light_faces_fade_in_with_the_night_and_glow_at_dusk() {
    common::gpu_test(|| {
        let shot = |index, sky, sun| {
            let page = shoot_scene_at(
                &wall_scene_under(index, 40.0, sky),
                Look::Modern,
                sun_at(sun),
                25.0,
            )?;
            Some(centre(&page))
        };
        let film = stunt_render::SunPreset::Film;
        // Variable 13 at noon, half-way into the night term's fade, and past PLAYONE's switch.
        let (Some(noon), Some(evening), Some(night), Some(dusk)) = (
            shot(213, 0x002D, film),
            shot(213, 0x3000, film),
            shot(213, 0x4000, film),
            shot(213, 0x002D, stunt_render::SunPreset::Dusk),
        ) else {
            return;
        };
        let amber = |[r, _, b]: [u8; 3]| i32::from(r) - i32::from(b);
        assert!(
            amber(noon) < amber(evening) && amber(evening) < amber(night),
            "213 fades in: {noon:?} -> {evening:?} -> {night:?}"
        );
        assert!(
            night[0] > 220 && night[2] < 120,
            "213 glows amber at night: {night:?}"
        );
        assert!(
            amber(dusk) > amber(noon) + 100,
            "213 glows at dusk: {noon:?} -> {dusk:?}"
        );
        let (Some(white_noon), Some(white_night)) =
            (shot(214, 0x002D, film), shot(214, 0x4000, film))
        else {
            return;
        };
        assert!(
            white_night.iter().all(|&c| c > 200),
            "214 glows white at night: {white_noon:?} -> {white_night:?}"
        );
        // Its neighbour 212, a magenta, takes no light: a light's share of white would lift green.
        let (Some(plain_noon), Some(plain_night)) =
            (shot(212, 0x002D, film), shot(212, 0x4000, film))
        else {
            return;
        };
        assert!(
            plain_night[1] < 40,
            "212 stays unlit: {plain_noon:?} -> {plain_night:?}"
        );
    });
}

#[test]
fn dawn_and_dusk_leave_the_mode13h_look_alone() {
    common::gpu_test(|| {
        let target = [-100.0, 5.0, 0.0];
        let scene = FilmScene::with_single_model(
            film_looking_at(
                [0.0, 0.0, 0.0],
                target,
                Vec::new(),
                PaletteControls::default().sky,
            ),
            facet(2.0, FACET_INDEX, UNSHADED).scaled(10.0),
        );
        let pages: Vec<_> = [
            stunt_render::SunPreset::Film,
            stunt_render::SunPreset::Dawn,
            stunt_render::SunPreset::Dusk,
        ]
        .into_iter()
        .map(|sun| shoot_scene_at(&scene, Look::Mode13h, sun_at(sun), 0.0))
        .collect();
        let [Some(film), Some(dawn), Some(dusk)] = pages.as_slice() else {
            return;
        };
        assert_eq!(film.rgba(), dawn.rgba());
        assert_eq!(film.rgba(), dusk.rgba());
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

/// A scenery prop wall 80 m wide and `height` tall facing the camera 60 m ahead, in palette
/// `index`, over the sky.
fn wall_scene(index: u8, height: f32) -> FilmScene {
    wall_scene_under(index, height, 0x002D)
}

/// [`wall_scene`] in a film whose variable 13 is `sky`.
fn wall_scene_under(index: u8, height: f32, sky: u16) -> FilmScene {
    wall_scene_with(index, height, sky, 0)
}

/// [`wall_scene_under`] with the wall's face naming material `slot`.
fn wall_scene_with(index: u8, height: f32, sky: u16, slot: u8) -> FilmScene {
    let mut ir = flat_world([[0.0; 2]; 4], index, SCENERY_PROP);
    ir.vertices = [[-40.0, 0.0], [-40.0, height], [40.0, height], [40.0, 0.0]]
        .map(|[x, y]| {
            let mut v = vertex([x, y, -60.0], [0.0, 0.0, 1.0], index, SCENERY_PROP);
            v.set_surface(slot);
            v
        })
        .to_vec();
    FilmScene::new(
        film_looking_at([0.0, 10.0, 0.0], [0.0, 10.0, -60.0], Vec::new(), sky),
        HashMap::new(),
        Some(world_of(ir)),
    )
}

/// [`wall_scene_under`] with the wall's face asking for `mode` windows.
fn windowed_wall(index: u8, height: f32, sky: u16, mode: WindowMode) -> FilmScene {
    let slot = MaterialTable::default()
        .intern(EmissiveMaterial {
            window: mode,
            ..EmissiveMaterial::default()
        })
        .expect("a built-in slot");
    wall_scene_with(index, height, sky, slot)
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

/// `facet` with every corner in `rgb`, an open model's own colour (#1950).
fn true_colour_facet(rgb: [u8; 3]) -> SodModelIr {
    let mut ir = facet(2.0, FACET_INDEX, UNSHADED);
    for v in &mut ir.vertices {
        v.true_colour = [rgb[0], rgb[1], rgb[2], 255];
    }
    ir
}

#[test]
fn the_modern_look_draws_a_true_colour_and_the_parity_look_its_index() {
    common::gpu_test(|| {
        let (Some(parity), Some(plain), Some(green), Some(modern)) = (
            shoot(true_colour_facet([0, 200, 0]), 10.0, Look::Mode13h),
            shoot(facet(2.0, FACET_INDEX, UNSHADED), 10.0, Look::Mode13h),
            shoot(true_colour_facet([0, 200, 0]), 10.0, Look::Modern),
            shoot(facet(2.0, FACET_INDEX, UNSHADED), 10.0, Look::Modern),
        ) else {
            return;
        };
        assert_eq!(
            parity.rgba(),
            plain.rgba(),
            "the parity look ignores the true colour"
        );
        let [r, g, b] = centre(&green);
        assert!(g > 2 * r.max(b), "{:?} is not green", [r, g, b]);
        assert_ne!(centre(&modern), centre(&green));
        common::assert_planes_match_off_edges(&parity, &green);
    });
}

/// The draw paths an own colour reaches the modern look by.
#[derive(Clone, Copy, Debug)]
enum ColouredFace {
    Actor,
    Prop(LevelFace),
}

/// The centre colour of a face drawn by `path` in palette `index`, with `own`, where given, as an
/// open model's own colour over it, in a film whose variables 13 to 15 are `palette`.
fn faded_face(
    path: ColouredFace,
    index: u8,
    own: Option<[u8; 3]>,
    palette: PaletteControls,
) -> Option<[u8; 3]> {
    let true_colour = own.map_or([0; 4], |[r, g, b]| [r, g, b, 255]);
    let scene = match path {
        ColouredFace::Actor => {
            let mut ir = facet(2.0, index, UNSHADED);
            for v in &mut ir.vertices {
                v.true_colour = true_colour;
            }
            let film = film_in_palette([0.0, 0.0, 10.0], [0.0; 3], Vec::new(), palette);
            FilmScene::with_single_model(film, ir)
        }
        ColouredFace::Prop(level) => {
            let film = film_in_palette([0.0, 30.0, 30.0], [0.0; 3], Vec::new(), palette);
            let ir = level_ir(level, index, 0);
            level_scene(level, ir, &MaterialTable::default(), true_colour, film)
        }
    };
    let page = shoot_scene(&scene, Look::Modern, ModernEffects::default())?;
    Some(centre(&page))
}

#[test]
fn an_own_colour_takes_the_films_night_brightness_and_saturation() {
    common::gpu_test(|| {
        // A saturated red entry, below the night lights and the sky's, and a grey under the own
        // colour, so a path that drops the own colour shows.
        let index = 28;
        let under = grey_index();
        let (r, g, b) = PaletteControls::default().film_palette()[usize::from(index)];
        let day = PaletteControls::default();
        let half = PaletteControls {
            brightness: 0x4000,
            ..day
        };
        let night = PaletteControls { sky: 0x6000, ..day };
        let black = PaletteControls {
            brightness: 0,
            ..day
        };
        let grey = PaletteControls {
            saturation: 0,
            ..day
        };
        let paths = [ColouredFace::Actor]
            .into_iter()
            .chain(LEVEL_FACES.map(ColouredFace::Prop));
        for path in paths {
            for (name, palette) in [
                ("day", day),
                ("half", half),
                ("night", night),
                ("black", black),
                ("grey", grey),
            ] {
                let (Some(own), Some(game)) = (
                    faded_face(path, under, Some([r, g, b]), palette),
                    faded_face(path, index, None, palette),
                ) else {
                    return;
                };
                let label = format!("{path:?} {name}: own {own:?}, palette {game:?}");
                // The game floors the faded entry to 6-bit levels, twice over.
                let apart = own.into_iter().zip(game).map(|(a, b)| a.abs_diff(b)).max();
                let slack = if name == "day" { 0 } else { 12 };
                assert!(apart <= Some(slack), "{label}");
                let spread = own.into_iter().max().zip(own.into_iter().min());
                let (most, least) = spread.expect("three channels");
                match name {
                    "black" => assert_eq!(own, [0; 3], "{label}"),
                    "grey" => assert!(most - least <= 12, "{label}"),
                    _ => assert!(most - least > 30, "{label}"),
                }
            }
        }
    });
}

#[test]
fn an_island_palette_loses_its_colour_with_the_film() {
    common::gpu_test(|| {
        let island = IslandPalette::new(&[(96, 178, 80)]).expect("an anchor");
        let grey = PaletteControls {
            saturation: 0,
            ..PaletteControls::default()
        };
        let film = film_in_palette([0.0, 30.0, 30.0], [0.0; 3], Vec::new(), grey);
        let ir = level_ir(LevelFace::Flat, green_index(), 0);
        let scene = level_scene(LevelFace::Flat, ir, &MaterialTable::default(), [0; 4], film)
            .with_island_palette(island);
        let Some(page) = shoot_scene(&scene, Look::Mode13h, ModernEffects::default()) else {
            return;
        };
        let [r, g, b] = centre(&page);
        assert!(r > 0 && r == g && g == b, "{:?} is not grey", [r, g, b]);
    });
}

/// Which path draws a level prop face: the world's standing geometry, or the terrain pipeline
/// that paints a face lying flat on the ground.
#[derive(Clone, Copy, Debug)]
enum LevelFace {
    Standing,
    Flat,
}

const LEVEL_FACES: [LevelFace; 2] = [LevelFace::Standing, LevelFace::Flat];

/// A level 80 m scenery prop face in palette `index` naming material `slot`, seen from above.
fn level_face(path: LevelFace, index: u8, slot: u8) -> FilmScene {
    level_face_with(path, index, slot, &MaterialTable::default())
}

/// [`level_face`], its slot naming a material of `materials`.
fn level_face_with(path: LevelFace, index: u8, slot: u8, materials: &MaterialTable) -> FilmScene {
    let film = film_looking_at([0.0, 30.0, 30.0], [0.0, 0.0, 0.0], Vec::new(), 0x002D);
    level_scene(path, level_ir(path, index, slot), materials, [0; 4], film)
}

/// The mesh of a [`level_face`].
fn level_ir(path: LevelFace, index: u8, slot: u8) -> SodModelIr {
    let mut ir = match path {
        LevelFace::Standing => flat_world(
            [[-40.0, -40.0], [40.0, -40.0], [40.0, 40.0], [-40.0, 40.0]],
            index,
            SCENERY_PROP,
        ),
        LevelFace::Flat => tile(40.0, 0.0),
    };
    for v in &mut ir.vertices {
        v.palette_index = index;
        v.set_surface(slot);
    }
    ir
}

/// `ir`, a [`level_ir`], standing in the world of `film`, its corners in `true_colour`.
fn level_scene(
    path: LevelFace,
    ir: SodModelIr,
    materials: &MaterialTable,
    true_colour: [u8; 4],
    film: FilmTimeline,
) -> FilmScene {
    let mut world = match path {
        LevelFace::Standing => world_of(ir),
        LevelFace::Flat => terrain_world(ir),
    };
    // The world builders leave the shape's own table behind.
    world.ir.materials = materials.clone();
    // Nor do they keep an own colour, which the open-model build writes on the finished world.
    for v in &mut world.ir.vertices {
        if v.scenery_class == SCENERY_PROP {
            v.true_colour = true_colour;
        }
    }
    FilmScene::new(film, HashMap::new(), Some(world))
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

#[test]
fn a_films_brightness_fades_lit_panes_unlit_glass_and_clouds() {
    common::gpu_test(|| {
        let total = |page: &RenderedPage, (x, y): (usize, usize)| {
            pixel(page, x, y).iter().map(|&c| i32::from(c)).sum::<i32>()
        };
        for mode in [WindowMode::Grid, WindowMode::Glass] {
            let scene = windowed_wall(45, 40.0, NIGHT_SKY, mode);
            let Some(wall) = shoot_fades(&scene, Offscreen::default(), DETAIL, None) else {
                return;
            };
            let width = wall[0].width() as usize;
            let panes: Vec<(usize, usize)> = (0..wall[0].layers().len())
                .filter(|&n| wall[0].layers()[n] == u32::from(SCENERY_PROP))
                .map(|n| (n % width, n / width))
                .collect();
            let lit = panes
                .iter()
                .copied()
                .max_by_key(|&at| total(&wall[0], at))
                .expect("a wall");
            assert!(total(&wall[0], lit) > 400, "{mode:?}: no lit pane");
            assert_fades(
                &format!("{mode:?} pane"),
                wall.each_ref().map(|p| total(p, lit)),
            );
            let glowing = panes.iter().filter(|&&at| total(&wall[2], at) > 0).count();
            assert_eq!(glowing, 0, "{mode:?}: glass on a black screen");
            let darkest = panes.iter().map(|&at| total(&wall[0], at)).min();
            // The glass's own tint takes the night darkening, as scene colour; a light's fade would not.
            assert!(
                darkest < Some(65),
                "{mode:?}: unlit glass {darkest:?} at night"
            );
            let grey = shoot_grey(&scene, Offscreen::default(), DETAIL, None)
                .expect("a GPU drew the first pages");
            assert_grey(&format!("{mode:?} windows"), &grey);
        }
        let scene = FilmScene::with_single_model(
            film_looking_at([0.0; 3], pitched(20.0), Vec::new(), NIGHT_SKY),
            nothing(),
        );
        let clouds = ModernEffects {
            clouds: true,
            ..ModernEffects::default()
        };
        let clear = ModernEffects::default();
        let (Some(cloudy), Some(bare)) = (
            shoot_fades(&scene, Offscreen::default(), clouds, None),
            shoot_fades(&scene, Offscreen::default(), clear, None),
        ) else {
            return;
        };
        let width = cloudy[0].width() as usize;
        let gain = |i: usize, at| total(&cloudy[i], at) - total(&bare[i], at);
        let thickest = (0..cloudy[0].layers().len())
            .map(|n| (n % width, n / width))
            .max_by_key(|&at| gain(0, at))
            .expect("a page");
        assert!(gain(0, thickest) > 40, "no cloud in view");
        assert_fades("cloud", [0, 1, 2].map(|i| total(&cloudy[i], thickest)));
        let cloud = total(&cloudy[0], thickest);
        assert!(
            cloud < 300,
            "a cloud keeps its brightness at night: {cloud}"
        );
        let grey = shoot_grey(&scene, Offscreen::default(), clouds, None)
            .expect("a GPU drew the first pages");
        assert_grey("clouds", &grey);
    });
}
