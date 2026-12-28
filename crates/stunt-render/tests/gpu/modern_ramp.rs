//! Pins the modern look's relight of a pre-shaded polygon's palette ramp (#3151): it is painted
//! by the frame's sun about its authored normal, or its facet, not by its baked shade; Mode 13h
//! and Diagnostic pages are unchanged.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_looking_at, push_mesh, vertex};

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, GouraudPolygon, SodModelIr, VERTEX_FLAG_PRESHADED};
use stunt_core::scene::FilmScene;
use stunt_core::sod::ShadeLight;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage, SunPreset};

const SUN: u16 = 0x2D;
/// The red ramp of a 32-step polygon.
const LO: u8 = 16;
const HI: u8 = 47;
/// Normals toward and away from the dusk sun, which stands low on `-x`.
const WEST: [f32; 3] = [-1.0, 0.0, 0.0];
const EAST: [f32; 3] = [1.0, 0.0, 0.0];

/// A pre-shaded square of half-width 2 m facing the eye on `+z`, its baked colour `baked`,
/// carrying `ramp` unless `None` on the corners `tagged`, and the authored normal `normal`
/// unless `None`.
#[derive(Clone, Copy)]
struct Square {
    ramp: Option<[u8; 2]>,
    tagged: [bool; 4],
    baked: u8,
    normal: Option<[f32; 3]>,
    /// The vertex normal every corner carries; zero leaves the square with no facet.
    face: [f32; 3],
}

impl Square {
    const RED: Self = Self {
        ramp: Some([LO, HI]),
        tagged: [true; 4],
        baked: 30,
        normal: None,
        face: [0.0, 0.0, 1.0],
    };

    fn ir(&self) -> SodModelIr {
        let mut ir = SodModelIr::new("RAMP");
        // Clockwise from the eye, like the SOD models.
        let corners = [[-2.0, -2.0], [-2.0, 2.0], [2.0, 2.0], [2.0, -2.0]];
        for ([x, y], tagged) in corners.into_iter().zip(self.tagged) {
            let mut v = vertex([x, y, 0.0], self.face, self.baked, 0);
            v.flags = VERTEX_FLAG_PRESHADED;
            if let Some(ramp) = self.ramp.filter(|_| tagged) {
                v.set_ramp(ramp);
            }
            ir.vertices.push(v);
        }
        push_mesh(&mut ir, "RAMP", 4, &[0, 1, 2, 0, 2, 3], false);
        if let Some(normal) = self.normal {
            ir.gouraud.push(GouraudPolygon {
                corners: vec![0, 1, 2, 3],
                values: vec![u16::from(self.baked) << 8 | 200; 4],
                normals: vec![normal; 4],
                flat: None,
                indices: 0..6,
            });
        }
        ir
    }
}

/// `square` drawn as an actor seen from 10 m on `+z` in `look` under `sun`, or `None` without a
/// GPU adapter.
fn shoot(square: &Square, look: Look, sun: SunPreset) -> Option<RenderedPage> {
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "RAMP".to_string(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 0.0, 0.0],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let film = film_looking_at([0.0, 0.0, 10.0], [0.0; 3], vec![actor], SUN);
    let scene = FilmScene::new(film, HashMap::from([(1, square.ir())]), None);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(320, 200),
        RenderOptions {
            look,
            effects: ModernEffects {
                sun,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The summed RGB of the page's centre pixel.
fn centre(page: &RenderedPage) -> u32 {
    let at = (page.height() / 2 * page.width() + page.width() / 2) as usize * 4;
    page.rgba()[at..at + 3].iter().map(|&c| u32::from(c)).sum()
}

#[test]
fn a_ramp_is_lit_from_the_frames_sun() {
    common::gpu_test(|| {
        let toward = |normal| Square {
            normal: Some(normal),
            ..Square::RED
        };
        for (sun, lit, unlit) in [(SunPreset::Dusk, WEST, EAST), (SunPreset::Dawn, EAST, WEST)] {
            let Some(a) = shoot(&toward(lit), Look::Modern, sun) else {
                return;
            };
            let b = shoot(&toward(unlit), Look::Modern, sun).expect("a GPU drew a page");
            let (a, b) = (centre(&a), centre(&b));
            assert!(a > b + 30, "{sun:?}: toward {a}, away {b}");
        }
    });
}

/// The baked shade, a fraction past the ramp's end included, shows nowhere, outlines included,
/// and a corner facing the sun takes the ramp's last colour and none past it.
#[test]
fn a_ramp_ignores_the_baked_shade_and_stops_at_its_end() {
    common::gpu_test(|| {
        let sun = ShadeLight::world(SUN).sun_direction();
        let lit = Square {
            normal: Some(sun),
            ..Square::RED
        };
        let Some(ramp) = shoot(&lit, Look::Modern, SunPreset::Film) else {
            return;
        };
        for other in [
            Square { baked: LO, ..lit },
            Square { baked: HI, ..lit },
            Square {
                ramp: Some([HI, HI]),
                ..lit
            },
        ] {
            let page = shoot(&other, Look::Modern, SunPreset::Film).expect("a GPU drew a page");
            assert_eq!(page.rgba(), ramp.rgba());
        }
    });
}

#[test]
fn a_ramp_with_no_authored_normal_is_lit_by_its_facet() {
    common::gpu_test(|| {
        let Some(bare) = shoot(&Square::RED, Look::Modern, SunPreset::Dusk) else {
            return;
        };
        let toward_eye = Square {
            normal: Some([0.0, 0.0, 1.0]),
            ..Square::RED
        };
        let authored =
            shoot(&toward_eye, Look::Modern, SunPreset::Dusk).expect("a GPU drew a page");
        assert_eq!(centre(&bare), centre(&authored));
        let baked = Square {
            ramp: None,
            ..Square::RED
        };
        let baked = shoot(&baked, Look::Modern, SunPreset::Dusk).expect("a GPU drew a page");
        assert_ne!(centre(&bare), centre(&baked));
    });
}

#[test]
fn a_ramp_with_an_authored_normal_and_no_facet_is_relit() {
    common::gpu_test(|| {
        let toward = |normal| Square {
            normal: Some(normal),
            face: [0.0; 3],
            ..Square::RED
        };
        let Some(lit) = shoot(&toward(WEST), Look::Modern, SunPreset::Dusk) else {
            return;
        };
        let unlit = shoot(&toward(EAST), Look::Modern, SunPreset::Dusk).expect("a GPU drew a page");
        let (lit, unlit) = (centre(&lit), centre(&unlit));
        assert!(lit > unlit + 30, "toward {lit}, away {unlit}");
    });
}

/// A triangle with an untagged corner, as a weld with a plain polygon leaves it, draws its baked
/// colour.
#[test]
fn a_triangle_with_an_untagged_corner_keeps_its_baked_colour() {
    common::gpu_test(|| {
        let mixed = Square {
            tagged: [true, false, true, false],
            ..Square::RED
        };
        let Some(mixed) = shoot(&mixed, Look::Modern, SunPreset::Dusk) else {
            return;
        };
        let plain = Square {
            ramp: None,
            ..Square::RED
        };
        let plain = shoot(&plain, Look::Modern, SunPreset::Dusk).expect("a GPU drew a page");
        // Off the diagonal the triangles share, inside the lower one.
        let at = |page: &RenderedPage| {
            let n = (page.height() * 3 / 5 * page.width() + page.width() * 11 / 20) as usize * 4;
            page.rgba()[n..n + 4].to_vec()
        };
        assert_eq!(at(&mixed), at(&plain));
    });
}

/// `GVPOLY16`'s red ramp `[16, 31]` stops at entry `29` in the modern look so sunlit faces do not
/// sample the pink entries `30` and `31` (#3742).
#[test]
fn the_red_gvpoly16_ramp_stops_before_the_pink_entries() {
    common::gpu_test(|| {
        let sun = ShadeLight::world(SUN).sun_direction();
        let red_16 = Square {
            ramp: Some([16, 31]),
            baked: 29,
            normal: Some(sun),
            ..Square::RED
        };
        let red_29 = Square {
            ramp: Some([16, 29]),
            ..red_16
        };
        let Some(full) = shoot(&red_16, Look::Modern, SunPreset::Film) else {
            return;
        };
        let capped = shoot(&red_29, Look::Modern, SunPreset::Film).expect("a GPU drew a page");
        assert_eq!(full.rgba(), capped.rgba());
        for look in [Look::Mode13h, Look::Diagnostic] {
            let a = shoot(&red_16, look, SunPreset::Film).expect("a GPU drew a page");
            let b = shoot(&red_29, look, SunPreset::Film).expect("a GPU drew a page");
            assert_eq!(a.rgba(), b.rgba());
            assert_eq!(a.indices(), b.indices());
        }
    });
}

#[test]
fn a_ramp_leaves_the_other_looks_unchanged() {
    common::gpu_test(|| {
        let tagged = Square {
            normal: Some(WEST),
            ..Square::RED
        };
        let plain = Square {
            ramp: None,
            ..tagged
        };
        for look in [Look::Mode13h, Look::Diagnostic] {
            let Some(a) = shoot(&tagged, look, SunPreset::Dusk) else {
                return;
            };
            let b = shoot(&plain, look, SunPreset::Dusk).expect("a GPU drew a page");
            assert_eq!(a.rgba(), b.rgba());
            assert_eq!(a.indices(), b.indices());
        }
    });
}
