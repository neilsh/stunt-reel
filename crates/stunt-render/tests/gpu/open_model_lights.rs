//! Pins an open model's lights (#2487): a mesh's lamp draws as an `OP_DOT` does, so the modern
//! look shows it as a lamp by day, and a face painted in palette 213 takes the night-light rule
//! even when the mesh carries corner colours, so it is lit at night and not by day.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::film_with_sky;
use crate::modern_lamps::{LAMP_INDEX, PLAIN, changed, core_luma, footprint};

use stunt_core::contracts::PaletteControls;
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
fn shoot(
    ir: stunt_core::contracts::SodModelIr,
    distance: f32,
    sky: u16,
    look: Look,
) -> Option<RenderedPage> {
    let scene =
        FilmScene::with_single_model(film_with_sky([0.0, 0.0, distance], Vec::new(), sky), ir);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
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
fn lamp_model(lamp: bool) -> stunt_core::contracts::SodModelIr {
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
