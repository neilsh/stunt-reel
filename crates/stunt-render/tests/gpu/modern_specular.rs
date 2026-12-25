//! Pins the modern look's highlight on an actor's Gouraud polygon (#1476): a grey or steel
//! polygon whose authored normals face the half-way vector between the sun and the eye is
//! brighter than the same polygon with its normals turned from the sun; a polygon in another
//! colour, one with no authored normals, and every Mode 13h page are unchanged.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{assert_fades, film_looking_at, push_mesh, shoot_fades, vertex};

use std::collections::HashMap;

use stunt_core::contracts::{
    ActorTransform, EmissiveMaterial, GouraudPolygon, NodeKind, Sheen, SodModelIr,
    VERTEX_FLAG_PRESHADED, VisibilityCondition,
};
use stunt_core::scene::FilmScene;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

/// The film's sun is nearly straight up and the eye is on `+z`, so this normal faces the
/// half-way vector, where the highlight peaks.
const TOWARD: [f32; 3] = [
    0.0,
    std::f32::consts::FRAC_1_SQRT_2,
    std::f32::consts::FRAC_1_SQRT_2,
];
/// A normal facing the eye but turned from the sun: no highlight.
const AWAY: [f32; 3] = [
    0.0,
    -std::f32::consts::FRAC_1_SQRT_2,
    std::f32::consts::FRAC_1_SQRT_2,
];
/// A grey/white ramp index, a slate grey/steel one, and a red one.
const GREY: u8 = 48;
const STEEL: u8 = 150;
const RED: u8 = 20;

/// A Gouraud square of half-width 2 m facing the eye on `+z`, every corner in `index` and
/// carrying the authored normal `normal`, or none when `normal` is `None`.
fn gouraud_square(index: u8, normal: Option<[f32; 3]>) -> SodModelIr {
    let at = |x: f32, y: f32| {
        let mut v = vertex([x, y, 0.0], [0.0, 0.0, 1.0], index, 0);
        v.flags = VERTEX_FLAG_PRESHADED;
        v
    };
    let mut ir = SodModelIr::new("GLOSS");
    // Clockwise from the eye, like the SOD models.
    ir.vertices = vec![at(-2.0, -2.0), at(-2.0, 2.0), at(2.0, 2.0), at(2.0, -2.0)];
    push_mesh(&mut ir, "GLOSS", 4, &[0, 1, 2, 0, 2, 3], false);
    ir.gouraud.push(GouraudPolygon {
        corners: vec![0, 1, 2, 3],
        values: vec![u16::from(index) << 8; 4],
        normals: normal.map_or_else(Vec::new, |n| vec![n; 4]),
        flat: None,
        indices: 0..6,
    });
    ir
}

/// `ir` as an actor at the origin, seen from 10 m on `+z`.
fn scene_of(ir: SodModelIr) -> FilmScene {
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "GLOSS".to_string(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 0.0, 0.0],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let film = film_looking_at([0.0, 0.0, 10.0], [0.0; 3], vec![actor], 0x2D);
    FilmScene::new(film, HashMap::from([(1, ir)]), None)
}

/// The first frame of [`scene_of`] `ir` in `look`, or `None` without a GPU adapter.
fn shoot_actor(ir: SodModelIr, look: Look) -> Option<RenderedPage> {
    let scene = scene_of(ir);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(320, 200),
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The summed RGB of the page's centre pixel.
fn centre_brightness(page: &RenderedPage) -> u32 {
    let at = (page.height() / 2 * page.width() + page.width() / 2) as usize * 4;
    page.rgba()
        .get(at..at + 3)
        .expect("the centre is on the page")
        .iter()
        .map(|&c| u32::from(c))
        .sum()
}

#[test]
fn a_grey_or_steel_actor_polygon_facing_the_half_way_vector_shines() {
    common::gpu_test(|| {
        for index in [GREY, STEEL] {
            let Some(toward) = shoot_actor(gouraud_square(index, Some(TOWARD)), Look::Modern)
            else {
                return;
            };
            let away = shoot_actor(gouraud_square(index, Some(AWAY)), Look::Modern)
                .expect("a GPU drew the first page");
            let bare = shoot_actor(gouraud_square(index, None), Look::Modern)
                .expect("a GPU drew the first page");
            let (t, a, b) = (
                centre_brightness(&toward),
                centre_brightness(&away),
                centre_brightness(&bare),
            );
            assert!(t > a + 30, "index {index}: toward {t}, away {a}");
            assert_eq!(a, b, "index {index}: turned from the sun, no highlight");
        }
    });
}

#[test]
fn an_actor_polygon_in_another_colour_takes_no_highlight() {
    common::gpu_test(|| {
        let Some(toward) = shoot_actor(gouraud_square(RED, Some(TOWARD)), Look::Modern) else {
            return;
        };
        let bare = shoot_actor(gouraud_square(RED, None), Look::Modern)
            .expect("a GPU drew the first page");
        assert_eq!(toward.rgba(), bare.rgba());
    });
}

#[test]
fn authored_normals_leave_the_mode13h_page_unchanged() {
    common::gpu_test(|| {
        let Some(toward) = shoot_actor(gouraud_square(GREY, Some(TOWARD)), Look::Mode13h) else {
            return;
        };
        let bare = shoot_actor(gouraud_square(GREY, None), Look::Mode13h)
            .expect("a GPU drew the first page");
        assert_eq!(toward.rgba(), bare.rgba());
        assert_eq!(toward.indices(), bare.indices());
        assert_eq!(toward.layers(), bare.layers());
    });
}

#[test]
fn a_grey_actor_polygon_with_a_sheen_takes_one_highlight() {
    common::gpu_test(|| {
        let sheened = |normal| {
            let mut ir = gouraud_square(GREY, Some(normal));
            let slot = ir
                .materials
                .intern(EmissiveMaterial {
                    sheen: Sheen::Paint,
                    ..EmissiveMaterial::default()
                })
                .expect("room in the table");
            for v in &mut ir.vertices {
                v.set_surface(slot);
            }
            shoot_actor(ir, Look::Modern)
        };
        let (Some(toward), Some(away)) = (sheened(TOWARD), sheened(AWAY)) else {
            return;
        };
        assert_eq!(
            toward.rgba(),
            away.rgba(),
            "the authored-normal highlight is left out"
        );
    });
}

/// `gouraud_square` with a smaller red square in front of it in a
/// [`VisibilityCondition::ModernLook`] node, as a dressed open model draws its dressing (#1965).
fn dressed_square() -> SodModelIr {
    let mut ir = gouraud_square(GREY, None);
    let at = |x: f32, y: f32| vertex([x, y, 0.5], [0.0, 0.0, 1.0], RED, 0);
    ir.vertices
        .extend([at(-1.0, -1.0), at(-1.0, 1.0), at(1.0, 1.0), at(1.0, -1.0)]);
    ir.indices.extend_from_slice(&[4, 5, 6, 4, 6, 7]);
    ir.allocate_node(
        "DRESSING",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::ModernLook,
        NodeKind::Mesh {
            vertex_offset: 4,
            vertex_count: 4,
            index_offset: 6,
            index_count: 6,
            is_decal: false,
        },
    );
    ir
}

/// A modern-look node is left out of the Mode 13h page, which stays the bare shape's, and drawn
/// in the modern look (#1965).
#[test]
fn a_modern_look_node_draws_only_in_the_modern_look() {
    common::gpu_test(|| {
        let Some(dressed) = shoot_actor(dressed_square(), Look::Mode13h) else {
            return;
        };
        let bare = shoot_actor(gouraud_square(GREY, None), Look::Mode13h)
            .expect("a GPU drew the first page");
        assert_eq!(dressed.rgba(), bare.rgba());
        assert_eq!(dressed.indices(), bare.indices());
        let modern = shoot_actor(dressed_square(), Look::Modern).expect("a GPU drew a page");
        let modern_bare =
            shoot_actor(gouraud_square(GREY, None), Look::Modern).expect("a GPU drew a page");
        assert_ne!(modern.rgba(), modern_bare.rgba(), "the dressing draws");
    });
}

#[test]
fn a_films_brightness_fades_a_highlight() {
    common::gpu_test(|| {
        // Cel shading redraws a highlight at one strength, so the fade must come after it.
        for cel in [false, true] {
            let effects = ModernEffects {
                cel,
                ..ModernEffects::default()
            };
            let shot = |normal| {
                let actor = scene_of(gouraud_square(GREY, normal));
                shoot_fades(&actor, Offscreen::new(320, 200), effects, None)
            };
            let (Some(shiny), Some(bare)) = (shot(Some(TOWARD)), shot(None)) else {
                return;
            };
            let gain = |i: usize| {
                centre_brightness(&shiny[i]).cast_signed()
                    - centre_brightness(&bare[i]).cast_signed()
            };
            assert_fades(&format!("highlight, cel {cel}"), [0, 1, 2].map(gain));
        }
    });
}
