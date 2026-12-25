//! How the modern look lights a facet: an unshaded one by its normal against the sun and a sky fill,
//! a pre-shaded one not at all, with its Gouraud ramp smoothed.

use crate::common;
use crate::draw_order::{film_looking_at, vertex};
use crate::modern::{
    FACET_INDEX, UNSHADED, brightness, centre, facet, largest_step, shoot, shoot_scene_at,
    shoot_with_sky, tilted_facet,
};
use stunt_core::contracts::{PaletteControls, SodModelIr, VERTEX_FLAG_PRESHADED};
use stunt_core::scene::FilmScene;
use stunt_core::sod::ShadeLight;
use stunt_render::{Look, ModernEffects, RenderedPage};

/// The least share of the parity colour's brightness a facet turned from the sun keeps: the
/// fill alone, about three fifths of what level ground takes.
const LIT_SHARE: f64 = 0.5;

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
