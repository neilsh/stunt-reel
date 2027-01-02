//! Pins the modern look's opt-in bloom (`ModernEffects::bloom`): the sun's glow and a glowing face
//! gain a halo past their edges, paint (near-white facets and ground under landing dust too), a
//! mid-grey facet and the sky gain nothing (byte-identical), a cloud over the sun takes its glow, a
//! glowing face in a vignetted corner still blooms, the planes and the page outside the view are
//! untouched, and the other looks ignore it.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_looking_at, push_mesh};
use crate::modern::{
    FACET_INDEX, facet, flat_world, pixel, preshaded, shoot_page, shoot_scene_at, shoot_sky_with,
};
use crate::modern_dust::{LANDS, landing_on};

use stunt_core::contracts::{
    Activation, EmissiveMaterial, MaterialTable, PaletteControls, SCENERY_PROP, SodModelIr,
    VERTEX_FLAG_PRESHADED,
};
use stunt_core::scene::FilmScene;
use stunt_core::sod::ShadeLight;
use stunt_render::{
    BLOOM_FIRST_DIVISOR, BLOOM_LEVEL_ROWS, BLOOM_THRESHOLD_LOW, Look, ModernEffects, Offscreen,
    RenderOptions, RenderedPage,
};

/// Bloom alone.
const BLOOM: ModernEffects = ModernEffects {
    grade: false,
    vignette: false,
    detail: false,
    antialias: false,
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
};

/// `effects` with bloom on as well.
fn with_bloom(effects: ModernEffects) -> ModernEffects {
    ModernEffects {
        bloom: true,
        sun_shadows: false,
        ambient_occlusion: false,
        lamp_lights: false,
        atmosphere: stunt_render::Atmosphere::Fade,
        clouds: false,
        ..effects
    }
}

/// The palette entry clear of the sky (`0..224`) with the highest luma: a near-white.
fn whitest_index() -> u8 {
    let palette = PaletteControls::default().film_palette();
    (0..224u8)
        .zip(palette)
        .max_by_key(|&(_, (r, g, b))| {
            2126 * u32::from(r) + 7152 * u32::from(g) + 722 * u32::from(b)
        })
        .map(|(i, _)| i)
        .expect("a palette entry")
}

/// `ir` with its vertices `range` glowing by day in the grey `level`.
fn glowing(mut ir: SodModelIr, range: std::ops::Range<usize>, level: u8) -> SodModelIr {
    let mut table = MaterialTable::default();
    let slot = table
        .intern(EmissiveMaterial {
            activation: Activation::Always,
            ..EmissiveMaterial::night([level; 3])
        })
        .expect("a free slot");
    for v in ir.vertices.get_mut(range).expect("the face's vertices") {
        v.set_surface(slot);
    }
    ir.materials = table;
    ir
}

/// A near-white face of half-width `s` that gives a faint light, so it looks as the paint does.
fn glowing_facet(s: f32) -> SodModelIr {
    glowing(facet(s, whitest_index(), VERTEX_FLAG_PRESHADED), 0..4, 24)
}

/// The Rec. 709 luma of an 8-bit colour, `0..=1`.
fn luma([r, g, b]: [u8; 3]) -> f32 {
    (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / 255.0
}

/// The sum of a pixel's channels.
fn brightness(rgb: [u8; 3]) -> u32 {
    rgb.iter().map(|&c| u32::from(c)).sum()
}

/// How far in page pixels the bloom chain reaches from a bright pixel on a page `height` rows
/// tall, level `i`'s texel `d << i` page pixels for `d` = [`BLOOM_FIRST_DIVISOR`]: the first
/// downsample's 13 taps (2 pixels and a bilinear one), each later downsample's (3 of its source
/// level's texels), each upsample's tent (2 of its source's texels), and the composite's bilinear
/// tap (a first-level texel), with a pixel to spare.
fn reach(height: u32) -> usize {
    let d = BLOOM_FIRST_DIVISOR as usize;
    let mut levels = 1;
    let mut rows = height.div_ceil(BLOOM_FIRST_DIVISOR);
    while rows > BLOOM_LEVEL_ROWS {
        rows = rows.div_ceil(2);
        levels += 1;
    }
    let doublings = (1 << (levels - 1)) - 1;
    let down = 3 + 3 * d * doublings;
    let up = 4 * d * doublings;
    down + up + d + 1
}

/// `ir` at the origin seen from `eye` looking at `target` in a film whose variable 13 is `sky`, in
/// `look` with `effects`, onto `page`.
fn shoot_at(
    ir: SodModelIr,
    eye: [f32; 3],
    target: [f32; 3],
    look: Look,
    effects: ModernEffects,
    page: Offscreen,
) -> Option<RenderedPage> {
    let scene = FilmScene::with_single_model(
        film_looking_at(eye, target, Vec::new(), PaletteControls::default().sky),
        ir,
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

/// The bounding box `[x0, y0, x1, y1]` (inclusive) of the pixels of `page` whose luma reaches the
/// bright pass's lower threshold, less a level for rounding; `None` when none does.
fn bright_box(page: &RenderedPage) -> Option<[usize; 4]> {
    let (width, height) = (page.width() as usize, page.height() as usize);
    let mut bounds: Option<[usize; 4]> = None;
    for y in 0..height {
        for x in 0..width {
            if luma(pixel(page, x, y)) + 1.0 / 255.0 < BLOOM_THRESHOLD_LOW {
                continue;
            }
            bounds = Some(bounds.map_or([x, y, x, y], |[x0, y0, x1, y1]| {
                [x0.min(x), y0.min(y), x1.max(x), y1.max(y)]
            }));
        }
    }
    bounds
}

/// Asserts the pixels of `bloomed` more than [`reach`] from `bright` (`[x0, y0, x1, y1]`) equal
/// `plain`'s, and returns how many were checked.
fn unchanged_beyond_reach(plain: &RenderedPage, bloomed: &RenderedPage, bright: [usize; 4]) -> u32 {
    let reach = reach(plain.height());
    let [x0, y0, x1, y1] = bright;
    let mut checked = 0;
    for y in 0..plain.height() as usize {
        for x in 0..plain.width() as usize {
            let dx = x0.saturating_sub(x).max(x.saturating_sub(x1));
            let dy = y0.saturating_sub(y).max(y.saturating_sub(y1));
            if dx.max(dy) <= reach {
                continue;
            }
            assert_eq!(
                pixel(plain, x, y),
                pixel(bloomed, x, y),
                "({x}, {y}) is {reach}+ pixels from the bright box {bright:?}"
            );
            checked += 1;
        }
    }
    checked
}

/// Asserts the index, layer and shape planes of `a` and `b` are equal.
fn same_planes(a: &RenderedPage, b: &RenderedPage) {
    assert_eq!(a.indices(), b.indices(), "the index plane changed");
    assert_eq!(a.layers(), b.layers(), "the layer plane changed");
    assert_eq!(a.shapes(), b.shapes(), "the shape plane changed");
}

#[test]
fn bloom_adds_nothing_to_a_mid_grey_facet_against_the_sky() {
    common::gpu_test(|| {
        // The default sun is near the zenith, out of a level view: nothing reaches the threshold.
        let page = Offscreen::new(640, 480);
        for base in [ModernEffects::default(), ANTIALIAS] {
            let (Some(plain), Some(bloomed)) = (
                shoot_page(preshaded(FACET_INDEX), 10.0, base, page),
                shoot_page(preshaded(FACET_INDEX), 10.0, with_bloom(base), page),
            ) else {
                return;
            };
            assert!(
                bright_box(&plain).is_none(),
                "something on the page is bright"
            );
            assert!(
                plain.rgba() == bloomed.rgba(),
                "the page changed with {base:?}"
            );
        }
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

/// A film variable 13 with the sun between 30 and 50 degrees up, in the palette darkening least.
fn glow_sky() -> u16 {
    let night = |sky: u16| (i32::from(sky.cast_signed()).abs() - 0x2000).clamp(0, 0x4000);
    (0..=u16::MAX)
        .filter(|&sky| (0.5..=0.75).contains(&ShadeLight::world(sky).sun_direction()[1]))
        .min_by_key(|&sky| night(sky))
        .expect("some sun lies 30 to 50 degrees up")
}

#[test]
fn the_suns_glow_blooms_and_the_sky_beyond_its_reach_does_not_change() {
    common::gpu_test(|| {
        let sky = glow_sky();
        let sun = ShadeLight::world(sky).sun_direction().map(|c| c * 100.0);
        let page = Offscreen::new(640, 480);
        let (Some(plain), Some(bloomed)) = (
            shoot_sky_with(sun, Look::Modern, sky, ModernEffects::default(), page),
            shoot_sky_with(sun, Look::Modern, sky, BLOOM, page),
        ) else {
            return;
        };
        let bright = bright_box(&plain).expect("the sun's core is bright");
        let [x0, y0, x1, y1] = bright;
        // Just past the bright core, on the middle row and column, the bloom adds light.
        let (mx, my) = (usize::midpoint(x0, x1), usize::midpoint(y0, y1));
        for (x, y) in [(x1 + 4, my), (x0 - 4, my), (mx, y1 + 4), (mx, y0 - 4)] {
            assert!(
                brightness(pixel(&bloomed, x, y)) > brightness(pixel(&plain, x, y)),
                "({x}, {y}) just past the core {bright:?}: {:?} with bloom, {:?} without",
                pixel(&bloomed, x, y),
                pixel(&plain, x, y)
            );
        }
        assert!(unchanged_beyond_reach(&plain, &bloomed, bright) > 10_000);
        same_planes(&plain, &bloomed);
    });
}

#[test]
fn a_near_white_facet_gains_nothing() {
    common::gpu_test(|| {
        let page = Offscreen::new(640, 480);
        let index = whitest_index();
        for base in [ModernEffects::default(), ANTIALIAS] {
            let (Some(plain), Some(bloomed)) = (
                shoot_page(preshaded(index), 30.0, base, page),
                shoot_page(preshaded(index), 30.0, with_bloom(base), page),
            ) else {
                return;
            };
            assert!(bright_box(&plain).is_some(), "the facet is bright");
            assert!(
                plain.rgba() == bloomed.rgba(),
                "the paint bloomed with {base:?}"
            );
        }
    });
}

#[test]
fn a_glowing_face_blooms_and_the_paint_beside_it_does_not() {
    common::gpu_test(|| {
        // Two near-white squares 2 m wide, 6 m apart; only the right one glows.
        let index = whitest_index();
        let mut ir = facet(1.0, index, VERTEX_FLAG_PRESHADED);
        let mut right = ir.vertices.clone();
        for v in &mut ir.vertices {
            v.position[0] -= 4.0;
        }
        for v in &mut right {
            v.position[0] += 4.0;
        }
        ir.vertices.append(&mut right);
        push_mesh(&mut ir, "RIGHT", 4, &[4, 5, 6, 4, 6, 7], false);
        let ir = glowing(ir, 4..8, 24);
        let page = Offscreen::new(640, 480);
        let (Some(plain), Some(bloomed)) = (
            shoot_page(ir.clone(), 20.0, ModernEffects::default(), page),
            shoot_page(ir, 20.0, BLOOM, page),
        ) else {
            return;
        };
        let changed: Vec<usize> = (0..480)
            .flat_map(|y| (0..640).map(move |x| (x, y)))
            .filter(|&(x, y)| pixel(&plain, x, y) != pixel(&bloomed, x, y))
            .map(|(x, _)| x)
            .collect();
        assert!(!changed.is_empty(), "the glowing face gains a halo");
        assert!(
            changed.iter().all(|&x| x > 320),
            "the paint gained light: column {:?}",
            changed.iter().min()
        );
        let [x0, ..] = bright_box(&plain).expect("both faces are bright");
        assert!(x0 < 320, "the left square is bright too: {x0}");
    });
}

#[test]
fn a_glowing_face_already_white_still_blooms() {
    common::gpu_test(|| {
        let mut ir = glowing_facet(2.0);
        for v in &mut ir.vertices {
            v.true_colour = [255; 4];
        }
        let page = Offscreen::new(640, 480);
        let (Some(plain), Some(bloomed)) = (
            shoot_page(ir.clone(), 30.0, ModernEffects::default(), page),
            shoot_page(ir, 30.0, BLOOM, page),
        ) else {
            return;
        };
        assert!(plain.rgba() != bloomed.rgba(), "no halo");
    });
}

#[test]
fn landing_dust_over_near_white_ground_gains_nothing() {
    common::gpu_test(|| {
        let ground = flat_world(
            [[-40.0, -40.0], [40.0, -40.0], [40.0, 40.0], [-40.0, 40.0]],
            whitest_index(),
            SCENERY_PROP,
        );
        let scene = landing_on(Some(ground));
        #[expect(clippy::cast_precision_loss, reason = "a small tick")]
        let landed = LANDS as f32 + 15.0;
        let dust = ModernEffects {
            dust: true,
            ..ModernEffects::default()
        };
        let shoot = |effects| shoot_scene_at(&scene, Look::Modern, effects, landed);
        let (Some(bare), Some(plain), Some(bloomed)) = (
            shoot(ModernEffects::default()),
            shoot(dust),
            shoot(with_bloom(dust)),
        ) else {
            return;
        };
        let (w, h) = (plain.width() as usize, plain.height() as usize);
        assert!(
            (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .any(|(x, y)| pixel(&plain, x, y) != pixel(&bare, x, y)
                    && luma(pixel(&plain, x, y)) >= BLOOM_THRESHOLD_LOW),
            "no dust pixel is bright enough to test"
        );
        assert!(plain.rgba() == bloomed.rgba(), "the dust or ground bloomed");
    });
}

#[test]
fn a_cloud_over_the_sun_takes_its_glow() {
    common::gpu_test(|| {
        // Reuse the device across viewpoints without extending its Windows lifetime past this test.
        let Some(context) = common::context_or_skip(false) else {
            return;
        };
        let sky = glow_sky();
        let sun = ShadeLight::world(sky).sun_direction().map(|c| c * 100.0);
        let clouds = ModernEffects {
            clouds: true,
            ..ModernEffects::default()
        };
        // The light bloom adds over the whole page, seen from `x`, `z` metres.
        let added = |effects: ModernEffects, [x, z]: [f32; 2]| {
            let scene = FilmScene::with_single_model(
                film_looking_at(
                    [x, 0.0, z],
                    [x + sun[0], sun[1], z + sun[2]],
                    Vec::new(),
                    sky,
                ),
                SodModelIr::new("NOTHING"),
            );
            let mut on = effects;
            on.bloom = true;
            let shoot = |effects| {
                let options = RenderOptions {
                    look: Look::Modern,
                    effects,
                    ..RenderOptions::default()
                };
                common::offscreen_on(&context, &scene, Offscreen::default(), options)
                    .draw(&scene.frame(0.0))
            };
            let plain = shoot(effects);
            let bloomed = shoot(on);
            let sum = |page: &RenderedPage| page.rgba().iter().map(|&c| u64::from(c)).sum::<u64>();
            sum(&bloomed).saturating_sub(sum(&plain))
        };
        let clear = added(ModernEffects::default(), [0.0; 2]);
        assert!(clear > 0, "the sun blooms");
        // Each viewpoint sees the sun through another stretch of the layer; some is thick.
        #[expect(clippy::cast_precision_loss, reason = "small steps")]
        let covered = (0..64).any(|i| {
            let at = [900.0 * (i % 8) as f32, 900.0 * (i / 8) as f32];
            2 * added(clouds, at) < clear
        });
        assert!(covered, "no cloud took the sun's glow");
    });
}

/// The facet in `index` on `plain`: its pixels' rightmost column and the row of its middle pixel.
fn facet_right_edge(plain: &RenderedPage, index: u8) -> (usize, usize) {
    let width = plain.width() as usize;
    let facet: Vec<(usize, usize)> = (0..plain.height() as usize)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .filter(|&(x, y)| plain.indices().get(y * width + x) == Some(&index))
        .collect();
    let right = facet
        .iter()
        .map(|&(x, _)| x)
        .max()
        .expect("the facet is on the page");
    let (_, row) = facet.get(facet.len() / 2).copied().unwrap_or_default();
    (right, row)
}

#[test]
fn a_glowing_face_in_a_vignetted_corner_still_blooms() {
    common::gpu_test(|| {
        // Aimed at the facet, and down and to the right of it so it sits near the top-left
        // corner, where the vignette darkens it below the threshold; the bright pass undoes that.
        let page = Offscreen::new(640, 480);
        let vignette = ModernEffects {
            vignette: true,
            ..ModernEffects::default()
        };
        let index = whitest_index();
        let shoot = |target, effects| {
            shoot_at(
                glowing_facet(1.0),
                [0.0, 0.0, 30.0],
                target,
                Look::Modern,
                effects,
                page,
            )
        };
        let (corner, centre) = ([16.0, -11.0, 0.0], [0.0, 0.0, 0.0]);
        let (Some(plain), Some(bloomed), Some(centre_plain), Some(centre_bloomed)) = (
            shoot(corner, vignette),
            shoot(corner, with_bloom(vignette)),
            shoot(centre, vignette),
            shoot(centre, with_bloom(vignette)),
        ) else {
            return;
        };
        assert!(
            bright_box(&plain).is_none(),
            "the vignette keeps the facet under the threshold"
        );
        let (right, row) = facet_right_edge(&plain, index);
        assert!(
            right < plain.width() as usize / 2 && row < plain.height() as usize / 2,
            "the facet is in the top-left quarter: right {right}, row {row}"
        );
        // Three pixels past the right edge, the corner's halo adds at least half what the same
        // facet's does at the centre: the composite vignettes it (about 0.8 there), nothing more.
        let added = |plain: &RenderedPage, bloomed: &RenderedPage, (x, y): (usize, usize)| {
            brightness(pixel(bloomed, x + 3, y)).saturating_sub(brightness(pixel(plain, x + 3, y)))
        };
        let at_corner = added(&plain, &bloomed, (right, row));
        let at_centre = added(
            &centre_plain,
            &centre_bloomed,
            facet_right_edge(&centre_plain, index),
        );
        assert!(at_centre > 0, "the facet at the centre gains a halo");
        assert!(
            2 * at_corner >= at_centre,
            "the corner's halo adds {at_corner}, the centre's {at_centre}"
        );
        same_planes(&plain, &bloomed);
    });
}

#[test]
fn bloom_leaves_the_page_outside_the_view_at_the_clear_colour() {
    common::gpu_test(|| {
        // A tall page (bars above and below; the viewer looks fill a wide one) and a page with a button-bar strip below the view; the
        // glowing face fills the frame's edges, so the halo meets the frame's border.
        for (page, view) in [
            (Offscreen::new(320, 300), [0, 30, 320, 240]),
            (
                Offscreen::new(320, 240).with_viewport_rows(185),
                [0, 0, 320, 185],
            ),
        ] {
            let (Some(plain), Some(bloomed)) = (
                shoot_page(glowing_facet(6.0), 10.0, ModernEffects::default(), page),
                shoot_page(glowing_facet(6.0), 10.0, BLOOM, page),
            ) else {
                return;
            };
            let [vx, vy, vw, vh] = view;
            let width = plain.width() as usize;
            let texel = |page: &RenderedPage, i: usize| {
                page.rgba().get(i * 4..i * 4 + 4).map(<[u8]>::to_vec)
            };
            let outside: Vec<usize> = (0..plain.height() as usize)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .filter(|&(x, y)| x < vx || x >= vx + vw || y < vy || y >= vy + vh)
                .map(|(x, y)| y * width + x)
                .collect();
            assert!(!outside.is_empty());
            for &i in &outside {
                assert_eq!(
                    texel(&bloomed, i),
                    texel(&plain, i),
                    "pixel {i} outside the view"
                );
            }
        }
    });
}

#[test]
fn bloom_does_nothing_in_the_mode13h_and_diagnostic_looks() {
    common::gpu_test(|| {
        for look in [Look::Mode13h, Look::Diagnostic] {
            let shoot = |effects| {
                shoot_at(
                    preshaded(whitest_index()),
                    [0.0, 0.0, 30.0],
                    [0.0, 0.0, 0.0],
                    look,
                    effects,
                    Offscreen::new(640, 480),
                )
            };
            let (Some(plain), Some(bloomed)) = (shoot(ModernEffects::default()), shoot(BLOOM))
            else {
                return;
            };
            assert!(plain.rgba() == bloomed.rgba(), "{look:?} changed");
        }
    });
}
