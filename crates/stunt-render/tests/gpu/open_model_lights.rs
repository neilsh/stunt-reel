//! Pins an open model's lights (#2487): a mesh's lamp draws as an `OP_DOT` does, so the modern
//! look shows it as a lamp by day, and a face painted in palette 213 takes the night-light rule
//! even when the mesh carries corner colours, so it is lit at night and not by day. A face with an
//! emissive material of its own (#2500) glows in that material's colour, in the modern look alone.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{
    NIGHT_SKY, assert_fades, assert_grey, film_looking_at, film_with_sky, shoot_fades, shoot_grey,
};
use crate::modern_lamps::{LAMP_INDEX, PLAIN, changed, core_luma, footprint};
use crate::scene_renderer::world_of;

use stunt_core::contracts::{
    Activation, EmissiveMaterial, PaletteControls, SCENERY_PROP, SodModelIr,
};
use stunt_core::scene::FilmScene;
use stunt_core::world::{OpenModelMesh, PropClass, PropOpenModel, open_model_shape};
use stunt_render::{Look, Offscreen, RenderOptions, RenderedPage};

/// A dark palette index for the square behind the lamp.
const BACKING: u8 = 16;

/// A prop drawing `mesh` in the box from `min` to `max`, kept in its own orientation.
fn prop(mesh: OpenModelMesh, min: [f32; 3], max: [f32; 3]) -> PropOpenModel {
    PropOpenModel {
        id: 0x0100,
        min,
        max,
        class: PropClass::Other,
        solid: false,
        pass_through: false,
        hide_inside: None,
        flat: false,
        sprite: false,
        plane: None,
        mesh: Some(OpenModelMesh {
            keep_orientation: true,
            ..mesh
        }),
        colour: None,
        dressing: None,
        scatter: None,
    }
}

/// The square of half-width 1 at depth `z`, facing `+z`, as two triangles in `index`.
fn square(z: f32, index: u8) -> Vec<([[f32; 3]; 3], u8)> {
    let [a, b, c, d] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[x, y]| [x, y, z]);
    vec![([a, b, c], index), ([a, c, d], index)]
}

/// `ir` seen from `distance` metres down `+z` under variable 13 `sky`, in `look`, on a 1280x960
/// page.
fn shoot(ir: SodModelIr, distance: f32, sky: u16, look: Look) -> Option<RenderedPage> {
    shoot_scene(
        &FilmScene::with_single_model(film_with_sky([0.0, 0.0, distance], Vec::new(), sky), ir),
        look,
    )
}

/// The first frame of `scene` in `look`, on a 1280x960 page.
fn shoot_scene(scene: &FilmScene, look: Look) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::new(1280, 960),
        RenderOptions {
            look,
            effects: PLAIN,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// A dark square 2 m behind the origin, with an edge-on sliver reaching the origin's depth so the
/// mesh's box runs from `z` -2 to 0 and fits the prop's unstretched, and with `lamp` a lamp in
/// [`LAMP_INDEX`] at the origin.
fn lamp_model(lamp: bool) -> SodModelIr {
    let mut triangles = square(-2.0, BACKING);
    triangles.push((
        [[1.0, -1.0, 0.0], [1.0, -1.0, -2.0], [1.0, -0.99, -2.0]],
        BACKING,
    ));
    let mesh = OpenModelMesh {
        triangles,
        lamps: if lamp {
            vec![([0.0; 3], LAMP_INDEX)]
        } else {
            Vec::new()
        },
        ..OpenModelMesh::default()
    };
    open_model_shape(&prop(mesh, [-1.0, -1.0, -2.0], [1.0, 1.0, 0.0]))
}

/// The page's centre pixel.
fn centre(page: &RenderedPage) -> [u8; 3] {
    let at = (page.height() / 2 * page.width() + page.width() / 2) as usize * 4;
    page.rgba()
        .get(at..at + 3)
        .and_then(|rgb| rgb.try_into().ok())
        .expect("the centre is on the page")
}

#[test]
fn an_open_model_lamp_draws_as_a_modern_lamp_by_day() {
    common::gpu_test(|| {
        let day = PaletteControls::default().sky;
        let (Some(lit), Some(unlit), Some(parity)) = (
            shoot(lamp_model(true), 40.0, day, Look::Modern),
            shoot(lamp_model(false), 40.0, day, Look::Modern),
            shoot(lamp_model(true), 40.0, day, Look::Mode13h),
        ) else {
            return;
        };
        assert!(footprint(&unlit).is_empty(), "no lamp without one");
        // The modern look widens the dot to a disc 12 page pixels across at 40 m, its core and
        // glow together, as `modern_lamps` pins for a decoded `OP_DOT`; the parity look keeps
        // PLAYONE's one Mode 13h pixel (4 by 4 page pixels here, at most).
        let disc = changed(&lit, &unlit).len();
        assert!(
            (90..=130).contains(&disc),
            "the lamp is a disc: {disc} pixels"
        );
        let dot = footprint(&parity).len();
        assert!(
            (1..=20).contains(&dot),
            "one Mode 13h pixel in the parity look: {dot}"
        );
        assert!(
            core_luma(&lit) > 0.9,
            "the lamp's core glows by day: luma {}",
            core_luma(&lit)
        );
    });
}

#[test]
fn an_open_model_night_face_lights_at_night_and_not_by_day() {
    common::gpu_test(|| {
        // Corner colours, as a generator gives every triangle: the night face must still take
        // the palette's night-light rule, not the true colour.
        let model = |index| {
            let triangles = square(0.0, index);
            let corner_colours = vec![[[120, 120, 120]; 3]; triangles.len()];
            open_model_shape(&prop(
                OpenModelMesh {
                    triangles,
                    corner_colours,
                    ..OpenModelMesh::default()
                },
                [-1.0, -1.0, 0.0],
                [1.0, 1.0, 0.0],
            ))
        };
        let shot = |index, sky| shoot(model(index), 6.0, sky, Look::Modern).map(|p| centre(&p));
        let (Some(noon), Some(night), Some(grey_night)) =
            (shot(213, 0x002D), shot(213, 0x4000), shot(40, 0x4000))
        else {
            return;
        };
        let amber = |[r, _, b]: [u8; 3]| i32::from(r) - i32::from(b);
        assert!(
            night[0] > 220 && night[2] < 120,
            "213 glows amber at night: {noon:?} -> {night:?}"
        );
        assert!(
            amber(night) > amber(noon) + 100,
            "213 is dark by day: {noon:?} -> {night:?}"
        );
        assert!(
            amber(grey_night) < 40,
            "a face in its own colour stays unlit at night: {grey_night:?}"
        );
    });
}

/// The variable 13 of a film's day, and one past the end of dusk.
const DAY: u16 = 0x002D;
const NIGHT: u16 = 0x4000;

/// A dark grey square of half-width 1 at the origin, its right half in `material`.
fn half_lit(material: Option<EmissiveMaterial>) -> SodModelIr {
    let quad = |x0: f32, x1: f32| {
        let [a, b, c, d] = [[x0, -1.0], [x1, -1.0], [x1, 1.0], [x0, 1.0]].map(|[x, y]| [x, y, 0.0]);
        [([a, b, c], 40), ([a, c, d], 40)]
    };
    let mut mesh = OpenModelMesh {
        triangles: [quad(-1.0, 0.0), quad(0.0, 1.0)].concat(),
        corner_colours: vec![[[60, 60, 60]; 3]; 4],
        ..OpenModelMesh::default()
    };
    if let Some(material) = material {
        assert!(mesh.set_material(2, material) && mesh.set_material(3, material));
    }
    open_model_shape(&prop(mesh, [-1.0, -1.0, 0.0], [1.0, 1.0, 0.0]))
}

/// The pixel of `page` at `x`, `y`.
fn pixel(page: &RenderedPage, [x, y]: [u32; 2]) -> [u8; 3] {
    let at = (y * page.width() + x) as usize * 4;
    page.rgba()
        .get(at..at + 3)
        .and_then(|rgb| rgb.try_into().ok())
        .expect("the pixel is on the page")
}

/// Asserts that `lit` differs from `unlit` all over one patch, the seam between its two triangles
/// included, and nowhere left of the column `from`.
fn assert_one_patch_glows(lit: &RenderedPage, unlit: &RenderedPage, from: usize) {
    let mut rows = std::collections::BTreeMap::<usize, (usize, usize, usize)>::new();
    for (x, y) in changed(lit, unlit) {
        let (lo, hi, count) = rows.entry(y).or_insert((x, x, 0));
        (*lo, *hi, *count) = ((*lo).min(x), (*hi).max(x), *count + 1);
    }
    assert!(rows.len() > 100, "a patch glows: {} rows", rows.len());
    for (y, (lo, hi, count)) in rows {
        assert!(lo >= from, "row {y}: light spilled left, to column {lo}");
        assert_eq!(count, hi + 1 - lo, "row {y}: a dark gap in {lo}..={hi}");
    }
}

/// The first column of [`half_lit`]'s right half head on, its outline's 4 page pixels included.
const RIGHT_HALF: usize = 636;

#[test]
fn a_material_glows_in_its_own_colour_at_night_and_not_by_day() {
    common::gpu_test(|| {
        let blue = EmissiveMaterial::night([0, 60, 220]);
        let shot = |material, sky| shoot(half_lit(material), 6.0, sky, Look::Modern);
        let (Some(day), Some(plain_day), Some(night), Some(plain_night)) = (
            shot(Some(blue), DAY),
            shot(None, DAY),
            shot(Some(blue), NIGHT),
            shot(None, NIGHT),
        ) else {
            return;
        };
        assert!(day.rgba() == plain_day.rgba(), "no pixel changes by day");
        assert_one_patch_glows(&night, &plain_night, RIGHT_HALF);
        let (lit, dark) = (pixel(&night, [720, 480]), pixel(&plain_night, [720, 480]));
        assert!(
            lit[2] > 180 && lit[2] > lit[0] + 100,
            "glows blue at night: {dark:?} -> {lit:?}"
        );
    });
}

#[test]
fn an_always_material_glows_by_day() {
    common::gpu_test(|| {
        let sign = EmissiveMaterial {
            activation: Activation::Always,
            ..EmissiveMaterial::night([220, 0, 0])
        };
        let shot = |material| shoot(half_lit(material), 6.0, DAY, Look::Modern);
        let (Some(lit), Some(plain)) = (shot(Some(sign)), shot(None)) else {
            return;
        };
        assert_one_patch_glows(&lit, &plain, RIGHT_HALF);
        let rgb = pixel(&lit, [720, 480]);
        assert!(rgb[0] > 180, "glows red by day: {rgb:?}");
    });
}

#[test]
fn no_other_look_reads_a_material() {
    common::gpu_test(|| {
        let blue = EmissiveMaterial {
            activation: Activation::Always,
            ..EmissiveMaterial::night([0, 60, 220])
        };
        for look in [Look::Mode13h, Look::Diagnostic] {
            let shot = |material| shoot(half_lit(material), 6.0, NIGHT, look);
            let (Some(lit), Some(plain)) = (shot(Some(blue)), shot(None)) else {
                return;
            };
            assert!(lit.rgba() == plain.rgba(), "{look:?} changed");
        }
    });
}

/// The world's and an actor shape's materials are numbered in one table, and both glow in their
/// own colour.
#[test]
fn the_worlds_faces_glow_as_a_shapes_do() {
    common::gpu_test(|| {
        let shot = |world: Option<EmissiveMaterial>| {
            // Off to the side, where a prop's outline draws over its own faces.
            let film = film_looking_at([-4.0, 1.0, 4.0], [0.5, 0.0, 0.0], Vec::new(), NIGHT);
            // A shape no actor draws, whose red takes the slot before the world's blue.
            let red = half_lit(Some(EmissiveMaterial::night([220, 0, 0])));
            // A world prop, whose faces the world outlines.
            let mut prop = half_lit(world);
            for v in &mut prop.vertices {
                v.scenery_class = SCENERY_PROP;
            }
            let scene = FilmScene::new(
                film,
                std::collections::HashMap::from([(9, red)]),
                Some(world_of(prop)),
            );
            shoot_scene(&scene, Look::Modern)
        };
        let blue = EmissiveMaterial::night([0, 60, 220]);
        let (Some(lit), Some(plain)) = (shot(Some(blue)), shot(None)) else {
            return;
        };
        assert_one_patch_glows(&lit, &plain, 0);
        let rgb = centre(&lit);
        assert!(rgb[2] > 180 && rgb[2] > rgb[0] + 100, "glows blue: {rgb:?}");
    });
}

/// The summed RGB of `rgb`.
fn sum(rgb: [u8; 3]) -> i32 {
    rgb.iter().map(|&c| i32::from(c)).sum()
}

/// A square in palette entry 213, a night light.
fn night_face_shape() -> SodModelIr {
    open_model_shape(&prop(
        OpenModelMesh {
            triangles: square(0.0, 213),
            ..OpenModelMesh::default()
        },
        [-1.0, -1.0, 0.0],
        [1.0, 1.0, 0.0],
    ))
}

#[test]
fn a_films_brightness_fades_night_faces_materials_and_lamps() {
    common::gpu_test(|| {
        let scene = |ir, distance| {
            let film = film_with_sky([0.0, 0.0, distance], Vec::new(), NIGHT_SKY);
            FilmScene::with_single_model(film, ir)
        };
        let shot = |ir, distance| {
            shoot_fades(&scene(ir, distance), Offscreen::new(1280, 960), PLAIN, None)
        };
        let blue = EmissiveMaterial::night([0, 60, 220]);
        let (Some(face), Some(material), Some(lamp)) = (
            shot(night_face_shape(), 6.0),
            shot(half_lit(Some(blue)), 6.0),
            shot(lamp_model(true), 40.0),
        ) else {
            return;
        };
        // Full light at night: only the plain brightness, not the night darkening, fades it.
        assert!(centre(&face[0])[0] > 220, "{:?}", centre(&face[0]));
        assert!(pixel(&material[0], [720, 480])[2] > 180);
        assert!(core_luma(&lamp[0]) > 0.9, "{}", core_luma(&lamp[0]));
        assert_fades("night face", face.each_ref().map(|p| sum(centre(p))));
        assert_fades(
            "material",
            material.each_ref().map(|p| sum(pixel(p, [720, 480]))),
        );
        let core = footprint(&lamp[0])
            .into_iter()
            .max_by_key(|&(x, y)| sum(crate::modern::pixel(&lamp[0], x, y)))
            .expect("the lamp's core draws");
        assert_fades(
            "lamp",
            lamp.each_ref()
                .map(|p| sum(crate::modern::pixel(p, core.0, core.1))),
        );
        for (label, ir, distance) in [
            ("night face", night_face_shape(), 6.0),
            ("material", half_lit(Some(blue)), 6.0),
            ("lamp", lamp_model(true), 40.0),
        ] {
            let scene = scene(ir, distance);
            let grey = shoot_grey(&scene, Offscreen::new(1280, 960), PLAIN, None)
                .expect("a GPU drew the first pages");
            assert_grey(label, &grey);
        }
    });
}
