//! The modern look's page: antialiasing, edge motion on a large page and wide pages.

use crate::common;
use crate::draw_order::{film_looking_at, film_with_sky, push_mesh};
use crate::modern::{
    FACET_INDEX, UNSHADED, facet, pitched, shoot_page, shoot_sky_with, sky_with_the_sun_below,
};
use stunt_core::contracts::{PaletteControls, SodModelIr, SodVertex, VERTEX_FLAG_PRESHADED};
use stunt_core::scene::FilmScene;
use stunt_render::{
    DEFAULT_CLEAR_PALETTE_INDEX, Look, ModernEffects, Offscreen, RenderOptions, RenderedPage,
};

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
    // FXAA blends a run along each step of the 10-degree stairs, across the edge: 1,668 pixels
    // at 640x480 and 756 at 320x200 on lavapipe. Searching along the wrong axis (`horz_span`
    // inverted) blends only the step corners, 304 at 640x480 and 147 at 320x200, so each bound
    // catches a wrong edge direction. A small page keeps one-pixel marks (#3776) and still smooths a polygon's edge.
    for ((width, height), at_least) in [((640, 480), 1000), ((320, 200), 450)] {
        a_facets_edges_are_smoothed_on(Offscreen::new(width, height), at_least);
    }
}

fn a_facets_edges_are_smoothed_on(page: Offscreen, at_least: usize) {
    common::gpu_test(|| {
        let index = darkest_index();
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
        assert!(blended >= at_least, "only {blended} pixels were smoothed");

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
