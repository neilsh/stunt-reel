//! Pins the viewer-only diagnostic look beside the parity look: it keeps the page's index,
//! layer and shape planes but where its unsnapped edges part from the parity look's snapped ones,
//! and changes its colour; colours an object by its shape word, so two shapes
//! differ and one shape keeps its colour; stripes a decal; draws a shadow dark; lays a world
//! grid over flat terrain; and paints the sky one flat colour.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

#![expect(
    clippy::indexing_slicing,
    reason = "test helpers outside #[test]: an out-of-range index is the assertion failure"
)]

use crate::common;
use crate::draw_order::{film_looking_at, push_mesh, vertex};
use crate::modern::ocean_scene;
use crate::scene_renderer::world_of;

use std::collections::HashMap;

use stunt_core::contracts::{
    ActorTransform, NodeKind, SCENERY_PROP, SCENERY_TERRAIN, SodModelIr, SodVertex,
    VisibilityCondition,
};
use stunt_core::font::PFont;
use stunt_core::scene::{FilmScene, ShapeNames};
use stunt_core::vfs::res_regions;
use stunt_core::world::{GROUND_NODE, PropRun};
use stunt_render::{
    LAYER_FIRST_ACTOR, LAYER_NONE, LAYER_PROP, LAYER_TERRAIN, Look, Offscreen, RenderOptions,
    RenderedPage,
};

/// The flat colour of the diagnostic sky (`DIAG_SKY` in `mode13h.wgsl`).
const SKY: [u8; 3] = [16, 16, 24];

fn shoot(scene: &FilmScene, look: Look) -> Option<RenderedPage> {
    shoot_at(scene, look, Offscreen::default())
}

/// [`shoot`] into a page of `target`'s size.
fn shoot_at(scene: &FilmScene, look: Look, target: Offscreen) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        target,
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The diagnostic page of `scene`, after checking that its index, layer and shape planes are the
/// parity look's off its edges (`common::assert_planes_match_off_edges`).
fn diagnostic(scene: &FilmScene) -> Option<RenderedPage> {
    diagnostic_at(scene, Offscreen::default())
}

/// [`diagnostic`] into a page of `target`'s size.
fn diagnostic_at(scene: &FilmScene, target: Offscreen) -> Option<RenderedPage> {
    let parity = shoot_at(scene, Look::Mode13h, target)?;
    let page = shoot_at(scene, Look::Diagnostic, target)?;
    assert_ne!(parity.rgba(), page.rgba(), "the looks draw differently");
    common::assert_planes_match_off_edges(&parity, &page);
    Some(page)
}

fn colour(page: &RenderedPage, n: usize) -> [u8; 3] {
    page.rgba()[n * 4..n * 4 + 3].try_into().unwrap()
}

fn luma(rgb: [f32; 3]) -> f32 {
    0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2]
}

/// The luma of the pixel `n` of `page`.
fn luma_at(page: &RenderedPage, n: usize) -> f32 {
    luma(colour(page, n).map(f32::from))
}

/// `diagnostic_hue` of `mode13h.wgsl`, in 8-bit channels.
fn hue(k: u32) -> [f32; 3] {
    let h = (k as f32 * 0.618_034).fract();
    [1.0, 2.0 / 3.0, 1.0 / 3.0].map(|offset: f32| {
        let c = (((h + offset).fract() * 6.0 - 3.0).abs() - 1.0).clamp(0.0, 1.0);
        255.0 * (1.0 - 0.6 * (1.0 - c))
    })
}

/// A world of square facets facing a camera at `+z`, each of half-width 1 at `x`, in one mesh;
/// `runs` give the shape word of the first `n` quads.
fn facets(centres: &[f32], decal: bool, words: &[u16]) -> FilmScene {
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    let mut indices = Vec::new();
    for (n, &x) in centres.iter().enumerate() {
        let at = |dx: f32, dy: f32| SodVertex {
            decal_tie: u8::from(decal),
            ..vertex([x + dx, dy, 0.0], [0.0, 0.0, 1.0], 40, SCENERY_PROP)
        };
        ir.vertices
            .extend([at(-1.0, -1.0), at(-1.0, 1.0), at(1.0, 1.0), at(1.0, -1.0)]);
        let b = u32::try_from(4 * n).unwrap();
        indices.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    push_mesh(&mut ir, "WORLD_PROP", 4 * centres.len(), &indices, decal);
    let mut world = world_of(ir);
    world.prop_runs = words
        .iter()
        .enumerate()
        .map(|(n, &shape)| PropRun {
            first: u32::try_from(4 * n).unwrap(),
            end: u32::try_from(4 * n + 4).unwrap(),
            // The run holds the shape id; the plane's word is one more.
            shape: shape - 1,
            authored: false,
        })
        .collect();
    let film = film_looking_at([0.0, 0.0, 10.0], [0.0, 0.0, 0.0], Vec::new(), 0x002D);
    FilmScene::new(film, HashMap::new(), Some(world))
}

/// The pixels of `page` whose shape word is `word` on the prop layer.
fn shape_pixels(page: &RenderedPage, word: u16) -> Vec<usize> {
    (0..page.layers().len())
        .filter(|&n| page.layers()[n] == LAYER_PROP && page.shapes()[n] == u32::from(word))
        .collect()
}

/// The colour `rgb` over `hue(word)`: its brightness factor, or `None` if the colour is not
/// that hue at one brightness (within 4 levels).
fn facing(rgb: [u8; 3], word: u16) -> Option<f32> {
    let key = hue(u32::from(word));
    let widest = (0..3).max_by(|&a, &b| key[a].total_cmp(&key[b]))?;
    let factor = f32::from(rgb[widest]) / key[widest];
    let fits = (0..3).all(|c| (f32::from(rgb[c]) - key[c] * factor).abs() <= 4.0);
    (fits && (0.5..=1.02).contains(&factor)).then_some(factor)
}

#[test]
fn two_shapes_differ_in_colour_and_one_shape_keeps_its_colour() {
    common::gpu_test(|| {
        let scene = facets(&[-3.0, 0.0, 3.0], false, &[40, 41, 40]);
        let Some(page) = diagnostic(&scene) else {
            return;
        };
        let mean = |word: u16, left: bool| {
            let w = page.width() as usize;
            let pixels: Vec<usize> = shape_pixels(&page, word)
                .into_iter()
                .filter(|&n| (n % w < w / 2) == left)
                .collect();
            assert!(
                pixels.len() > 100,
                "word {word} drew {} pixels",
                pixels.len()
            );
            let sum = pixels.iter().fold([0u32; 3], |mut sum, &n| {
                let rgb = colour(&page, n);
                (0..3).for_each(|c| sum[c] += u32::from(rgb[c]));
                sum
            });
            sum.map(|s| u8::try_from(s / u32::try_from(pixels.len()).unwrap()).unwrap())
        };
        let (left, middle, right) = (mean(40, true), mean(41, true), mean(40, false));
        for (rgb, word) in [(left, 40), (middle, 41), (right, 40)] {
            assert!(
                facing(rgb, word).is_some(),
                "{rgb:?} is not shape {word}'s hue"
            );
        }
        let apart: i32 = (0..3)
            .map(|c| (i32::from(left[c]) - i32::from(middle[c])).abs())
            .sum();
        assert!(
            apart > 60,
            "shapes 40 and 41 are {apart} apart: {left:?} {middle:?}"
        );
        assert!(
            (0..3).all(|c| left[c].abs_diff(right[c]) <= 12),
            "one shape, two colours: {left:?} {right:?}"
        );
    });
}

#[test]
fn a_decal_facet_shows_stripes_and_a_plain_one_does_not() {
    common::gpu_test(|| {
        let spread = |decal: bool| {
            let scene = facets(&[0.0], decal, &[41]);
            let page = diagnostic(&scene)?;
            let lumas: Vec<f32> = shape_pixels(&page, 41)
                .into_iter()
                .map(|n| luma_at(&page, n))
                .collect();
            assert!(lumas.len() > 100, "{} pixels", lumas.len());
            Some(lumas)
        };
        let (Some(plain), Some(decal)) = (spread(false), spread(true)) else {
            return;
        };
        // The fill's brightness: the median, past the darker outline pixels at the edge.
        let mut sorted = plain;
        sorted.sort_by(f32::total_cmp);
        let fill = sorted[sorted.len() / 2];
        assert!(
            sorted.iter().all(|&l| l <= fill * 1.08),
            "a plain facet shows stripes: fill {fill}, max {:?}",
            sorted.last()
        );
        let striped = decal.iter().filter(|&&l| l > fill * 1.08).count();
        let unstriped = decal
            .iter()
            .filter(|&&l| (l - fill).abs() <= fill * 0.03)
            .count();
        assert!(
            striped > 20 && unstriped > 20,
            "{striped} striped, {unstriped} plain of {}",
            decal.len()
        );
    });
}

/// A floor triangle at 3 m up that casts a shadow, seen from above.
fn shadow_scene() -> FilmScene {
    triangle_scene(1)
}

/// [`shadow_scene`] with the triangle drawn as shape `shape_id`.
pub(crate) fn triangle_scene(shape_id: u16) -> FilmScene {
    triangle_scene_from(shape_id, [0.0, 10.0, 10.0])
}

/// [`triangle_scene`] seen from `eye`, looking at the origin.
fn triangle_scene_from(shape_id: u16, eye: [f32; 3]) -> FilmScene {
    let at = |x: f32, z: f32| SodVertex {
        normal: [0.0, 1.0, 0.0],
        ..vertex([x, 0.0, z], [0.0, 1.0, 0.0], 45, 0)
    };
    let mut ir = SodModelIr::new("FLOOR");
    ir.vertices = vec![at(-1.0, 1.0), at(1.0, 1.0), at(0.0, -1.0)];
    push_mesh(&mut ir, "FLOOR", 3, &[0, 2, 1], false);
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "FLOOR".to_string(),
        shape_id,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 3.0, 0.0],
        state_mask: 0,
        casts_shadow: true,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let film = film_looking_at(eye, [0.0, 0.0, 0.0], vec![actor], 0x002D);
    FilmScene::new(film, HashMap::from([(shape_id, ir)]), None)
}

/// The shadow hatch lightens every page pixel whose column or row is a multiple of 6 (the
/// shader's `pixel` divided by the page's scale). At `scale` times the base page a hatch band is
/// `scale` device pixels wide and the bands recur every `6 * scale`.
#[test]
fn a_shadow_hatch_keeps_its_period_in_page_pixels_at_any_size() {
    common::gpu_test(|| {
        let scene = shadow_scene();
        for (scale, target) in [
            (1, Offscreen::default()),
            (2, Offscreen::new(640, 480)),
            (4, Offscreen::new(1280, 960)),
        ] {
            let Some(page) = diagnostic_at(&scene, target) else {
                return;
            };
            let width = page.width() as usize;
            // The index and layer planes equal the parity look's (`diagnostic_at`).
            let (mut hatched, mut plain) = (Vec::new(), Vec::new());
            for n in 0..page.layers().len() {
                if page.layers()[n] != LAYER_FIRST_ACTOR || page.indices()[n] != 0 {
                    continue;
                }
                let (x, y) = (n % width, n / width);
                if (x / scale) % 6 == 0 || (y / scale) % 6 == 0 {
                    hatched.push(n);
                } else {
                    plain.push(n);
                }
            }
            assert!(
                hatched.len() > 50 && plain.len() > 50,
                "scale {scale}: {} hatched, {} plain",
                hatched.len(),
                plain.len()
            );
            let brightest_plain = plain
                .iter()
                .map(|&n| luma_at(&page, n))
                .fold(f32::MIN, f32::max);
            let darkest_hatched = hatched
                .iter()
                .map(|&n| luma_at(&page, n))
                .fold(f32::MAX, f32::min);
            assert!(
                brightest_plain < darkest_hatched,
                "scale {scale}: a plain shadow pixel {brightest_plain} is lighter than a hatched one {darkest_hatched}"
            );
        }
    });
}

#[test]
fn a_shadow_is_dark_beside_its_actors_colour() {
    common::gpu_test(|| {
        let scene = shadow_scene();
        let (Some(parity), Some(page)) = (shoot(&scene, Look::Mode13h), diagnostic(&scene)) else {
            return;
        };
        let actor = hue(LAYER_FIRST_ACTOR);
        let full = luma(actor);
        // The parity look fills a shadow with palette index 0 on its actor's layer.
        let (mut shadow, mut body) = (Vec::new(), Vec::new());
        for n in 0..parity.layers().len() {
            if parity.layers()[n] == LAYER_FIRST_ACTOR {
                if parity.indices()[n] == 0 {
                    &mut shadow
                } else {
                    &mut body
                }
                .push(n);
            }
        }
        assert!(
            shadow.len() > 50 && body.len() > 50,
            "{} {}",
            shadow.len(),
            body.len()
        );
        let dark = shadow
            .iter()
            .filter(|&&n| luma_at(&page, n) < 0.3 * full)
            .count();
        assert!(
            dark * 2 > shadow.len(),
            "{dark} of {} shadow pixels are dark",
            shadow.len()
        );
        assert!(
            shadow.iter().all(|&n| luma_at(&page, n) < 0.5 * full),
            "a shadow pixel is lighter than its hatch"
        );
        assert!(
            body.iter().any(|&n| luma_at(&page, n) > 0.5 * full),
            "the actor itself is bright"
        );
    });
}

/// A 600 m wide, 2 km long terrain quad under a camera at `eye_x` 12 m up looking 80 m ahead.
fn terrain_scene(eye_x: f32) -> FilmScene {
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    let root = ir.allocate_node(
        "WORLD_BASE",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    ir.vertices = [
        [-300.0, -2000.0],
        [300.0, -2000.0],
        [300.0, -1.0],
        [-300.0, -1.0],
    ]
    .map(|[x, z]| vertex([x, 0.0, z], [0.0, 1.0, 0.0], 40, SCENERY_TERRAIN))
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
    let film = film_looking_at([eye_x, 12.0, 0.0], [eye_x, 0.0, -80.0], Vec::new(), 0x002D);
    FilmScene::new(film, HashMap::new(), Some(world_of(ir)))
}

#[test]
fn flat_terrain_shows_grid_lines_and_plain_ground() {
    common::gpu_test(|| {
        let scene = terrain_scene(0.0);
        let Some(page) = diagnostic(&scene) else {
            return;
        };
        let w = page.width() as usize;
        let ground: Vec<usize> = (0..page.layers().len())
            .filter(|&n| page.layers()[n] == LAYER_TERRAIN)
            .collect();
        assert!(ground.len() > 10_000, "{} terrain pixels", ground.len());
        // The grid tints toward blue; plain ground is grey (red equals blue).
        let gridded = |page: &RenderedPage, n: usize| {
            let rgb = colour(page, n);
            i32::from(rgb[2]) - i32::from(rgb[0]) > 8
        };
        let lines = ground.iter().filter(|&&n| gridded(&page, n)).count();
        let plain = ground
            .iter()
            .filter(|&&n| colour(&page, n)[2].abs_diff(colour(&page, n)[0]) <= 2)
            .count();
        assert!(lines > 100, "{lines} grid pixels of {}", ground.len());
        assert!(
            plain > ground.len() / 2,
            "{plain} plain pixels of {}",
            ground.len()
        );
        // The grid is in world coordinates: the bottom row, 0.09 m a pixel, crosses the x = 0 line
        // from an eye at x = 0 and no line from one at x = 50, whose view spans x 36 to 64.
        let bottom = |page: &RenderedPage| (0..w).filter(|&x| gridded(page, 239 * w + x)).count();
        assert!(
            (1..=4).contains(&bottom(&page)),
            "{} gridded pixels in the bottom row",
            bottom(&page)
        );
        let Some(shifted) = diagnostic(&terrain_scene(50.0)) else {
            return;
        };
        assert_eq!(bottom(&shifted), 0, "the grid ignored the eye");
    });
}

#[test]
fn the_sky_is_one_flat_colour() {
    common::gpu_test(|| {
        let scene = terrain_scene(0.0);
        let Some(page) = diagnostic(&scene) else {
            return;
        };
        let sky: Vec<usize> = (0..page.layers().len())
            .filter(|&n| page.layers()[n] == LAYER_NONE)
            .collect();
        assert!(sky.len() > 1_000, "{} sky pixels", sky.len());
        assert!(
            sky.iter().all(|&n| colour(&page, n) == SKY),
            "the sky is not flat {SKY:?}"
        );
    });
}

/// [`triangle_scene`] as a prop of the `MILITARY` archive, item 2, labelled `MILITARY #1`, which
/// the synthetic font can ink (`I`, `L` and `1`); the font is attached when `font`.
fn labelled_scene(font: bool) -> FilmScene {
    with_font(triangle_scene(0x3E02), font)
}

/// `scene` with the synthetic font attached when `font`.
pub(crate) fn with_font(scene: FilmScene, font: bool) -> FilmScene {
    if !font {
        return scene;
    }
    let font = PFont::parse(include_bytes!(
        "../../../../tests/fixtures/synthetic_pfont.bin"
    ))
    .expect("synthetic font");
    scene.with_font(font)
}

fn shoot_labels(scene: &FilmScene, look: Look, labels: bool) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::default(),
        RenderOptions {
            look,
            labels,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

fn assert_same_planes(a: &RenderedPage, b: &RenderedPage) {
    assert_eq!(a.indices(), b.indices(), "index planes differ");
    assert_eq!(a.layers(), b.layers(), "layer planes differ");
    assert_eq!(a.shapes(), b.shapes(), "shape planes differ");
}

#[test]
fn a_label_inks_the_page_near_its_object_and_leaves_the_planes() {
    common::gpu_test(|| {
        let scene = labelled_scene(true);
        let (Some(bare), Some(labelled)) = (
            shoot_labels(&scene, Look::Diagnostic, false),
            shoot_labels(&scene, Look::Diagnostic, true),
        ) else {
            return;
        };
        assert_same_planes(&bare, &labelled);
        let width = bare.width() as usize;
        let changed: Vec<usize> = (0..bare.layers().len())
            .filter(|&n| colour(&bare, n) != colour(&labelled, n))
            .collect();
        assert!(changed.len() > 10, "{} label pixels", changed.len());
        assert!(
            changed
                .iter()
                .all(|&n| matches!(colour(&labelled, n), [255, 255, 255] | [0, 0, 0])),
            "a label pixel is neither ink nor shadow"
        );
        // The label sits above its object: every changed pixel is over the object's rows and
        // within 40 pixels of its columns.
        let object: Vec<usize> = (0..bare.layers().len())
            .filter(|&n| bare.layers()[n] == LAYER_FIRST_ACTOR)
            .collect();
        assert!(object.len() > 50, "{} object pixels", object.len());
        let rows = |pixels: &[usize]| {
            let ys = pixels.iter().map(|n| n / width);
            (ys.clone().min().unwrap(), ys.max().unwrap())
        };
        let columns = |pixels: &[usize]| {
            let xs = pixels.iter().map(|n| n % width);
            (xs.clone().min().unwrap(), xs.max().unwrap())
        };
        let (object_top, _) = rows(&object);
        let (_, label_bottom) = rows(&changed);
        assert!(label_bottom < object_top, "{label_bottom} vs {object_top}");
        let ((object_left, object_right), (label_left, label_right)) =
            (columns(&object), columns(&changed));
        assert!(label_left + 40 >= object_left && label_right <= object_right + 40);
    });
}

#[test]
fn labels_off_or_without_a_font_leave_the_diagnostic_page_as_it_was() {
    common::gpu_test(|| {
        let plain = labelled_scene(false);
        let fonted = labelled_scene(true);
        let (Some(was), Some(off), Some(no_font)) = (
            shoot_labels(&plain, Look::Diagnostic, false),
            shoot_labels(&fonted, Look::Diagnostic, false),
            shoot_labels(&plain, Look::Diagnostic, true),
        ) else {
            return;
        };
        assert_eq!(was.rgba(), off.rgba(), "a font alone changed the page");
        assert_eq!(was.rgba(), no_font.rgba(), "labels drew without a font");
        assert_same_planes(&was, &off);
    });
}

#[test]
fn the_other_looks_ignore_the_labels_option() {
    common::gpu_test(|| {
        let scene = labelled_scene(true);
        for look in [Look::Mode13h, Look::Modern] {
            let (Some(off), Some(on)) = (
                shoot_labels(&scene, look, false),
                shoot_labels(&scene, look, true),
            ) else {
                return;
            };
            assert_eq!(off.rgba(), on.rgba(), "{look:?} changed");
            assert_same_planes(&off, &on);
        }
    });
}

/// A `MILITARY` archive whose strings name its items: `Military`, then `Bad Guy` for item 2.
fn military_names() -> ShapeNames {
    let table = b"Military\0Bad Guy\0";
    let first = 4u32 * 5;
    let mut data = vec![b'R', b'S', 0x3E, 0];
    for offset in [first, first + 17, first + 21, first + 25] {
        data.extend(offset.to_le_bytes());
    }
    data.extend(table);
    data.extend([0u8; 8]);
    let regions = res_regions(&data).expect("archive splits");
    ShapeNames::from_regions(&[regions])
}

#[test]
fn a_mode13h_page_is_the_same_with_shape_names_and_a_font() {
    common::gpu_test(|| {
        let names = military_names();
        assert_eq!(names.name(0x3E02), Some("BAD GUY"));
        let plain = labelled_scene(false);
        let named = labelled_scene(true).with_shape_names(names);
        let (Some(was), Some(now)) = (
            shoot_labels(&plain, Look::Mode13h, false),
            shoot_labels(&named, Look::Mode13h, true),
        ) else {
            return;
        };
        assert_eq!(was.rgba(), now.rgba());
        assert_same_planes(&was, &now);
    });
}

#[test]
fn a_label_shows_whichever_way_the_camera_faces() {
    common::gpu_test(|| {
        for eye in [[10.0, 3.0, 0.0], [-10.0, 3.0, 0.0], [7.0, 9.0, 7.0]] {
            let scene = with_font(triangle_scene_from(0x3E02, eye), true);
            let (Some(bare), Some(labelled)) = (
                shoot_labels(&scene, Look::Diagnostic, false),
                shoot_labels(&scene, Look::Diagnostic, true),
            ) else {
                return;
            };
            let changed = (0..bare.layers().len())
                .filter(|&n| colour(&bare, n) != colour(&labelled, n))
                .count();
            assert!(changed > 10, "{changed} label pixels from {eye:?}");
            assert_same_planes(&bare, &labelled);
        }
    });
}

#[test]
fn a_label_stays_in_the_scene_rows_of_a_viewport() {
    common::gpu_test(|| {
        let scene = labelled_scene(true);
        let shoot = |labels: bool| {
            let mut test = common::gpu_or_skip_offscreen(
                &scene,
                Offscreen::new(320, 200).with_viewport_rows(185),
                RenderOptions {
                    look: Look::Diagnostic,
                    labels,
                    ..RenderOptions::default()
                },
            )?;
            Some(test.draw(&scene.frame(0.0)))
        };
        let (Some(bare), Some(labelled)) = (shoot(false), shoot(true)) else {
            return;
        };
        assert_same_planes(&bare, &labelled);
        let width = bare.width() as usize;
        let changed: Vec<usize> = (0..bare.layers().len())
            .filter(|&n| colour(&bare, n) != colour(&labelled, n))
            .collect();
        assert!(changed.len() > 10, "{} label pixels", changed.len());
        assert!(
            changed.iter().all(|&n| n / width < 185),
            "ink below the view"
        );
    });
}

/// A 600 m wide, 2 km long flat world prop quad (class prop, no decal tie) under the camera of
/// [`terrain_scene`], with shape word 5.
fn flat_prop_scene() -> FilmScene {
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    ir.vertices = [
        [-300.0, -2000.0],
        [300.0, -2000.0],
        [300.0, -1.0],
        [-300.0, -1.0],
    ]
    .map(|[x, z]| vertex([x, 0.0, z], [0.0, 1.0, 0.0], 40, SCENERY_PROP))
    .to_vec();
    push_mesh(&mut ir, "WORLD_PROP", 4, &[0, 1, 2, 0, 2, 3], false);
    let mut world = world_of(ir);
    world.prop_runs = vec![PropRun {
        first: 0,
        end: 4,
        shape: 4,
        authored: false,
    }];
    let film = film_looking_at([0.0, 12.0, 0.0], [0.0, 0.0, -80.0], Vec::new(), 0x002D);
    FilmScene::new(film, HashMap::new(), Some(world))
}

#[test]
fn a_flat_world_prop_keeps_its_terrain_grey_tint_and_grid() {
    common::gpu_test(|| {
        let Some(page) = diagnostic(&flat_prop_scene()) else {
            return;
        };
        let prop = shape_pixels(&page, 5);
        assert!(prop.len() > 10_000, "{} prop pixels", prop.len());
        // The tint mixes the hue 65% toward grey, so almost no pixel is the plain hue.
        let plain = prop
            .iter()
            .filter(|&&n| facing(colour(&page, n), 5).is_some())
            .count();
        assert!(
            plain * 4 < prop.len(),
            "{plain} of {} prop pixels are the unmixed hue",
            prop.len()
        );
    });
}

#[test]
fn the_oceans_grid_lands_on_the_pixels_a_small_quad_in_its_plane_shows() {
    common::gpu_test(|| {
        let (Some(big), Some(small)) = (
            shoot(&ocean_scene(32_000.0), Look::Diagnostic),
            shoot(&ocean_scene(300.0), Look::Diagnostic),
        ) else {
            return;
        };
        let (w, h) = (big.width() as usize, big.height() as usize);
        let mut colours = std::collections::HashSet::new();
        for y in 3 * h / 4..h {
            for x in 0..w {
                let (b, s) = (colour(&big, y * w + x), colour(&small, y * w + x));
                assert!(
                    b.iter().zip(s).all(|(&p, q)| p.abs_diff(q) <= 2),
                    "pixel ({x}, {y}): the 32 km ocean is {b:?}, the 300 m one {s:?}"
                );
                colours.insert(s);
            }
        }
        // Grid lines and the plain ocean between them: more than one colour.
        assert!(
            colours.len() > 1,
            "the near ocean is one colour {colours:?}"
        );
    });
}
