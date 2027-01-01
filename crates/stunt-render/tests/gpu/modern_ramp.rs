//! Pins the modern look's light on a pre-shaded polygon's palette ramp (#3151, #3805, #3844): a
//! chosen sun lights its one unlit paint about its authored normal, or its facet, not by its baked
//! shade; the film's own sun lights it by that shade; Mode 13h and Diagnostic pages are unchanged.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_in_palette, film_looking_at, push_mesh, vertex};

use std::collections::HashMap;

use stunt_core::contracts::{
    ActorTransform, GouraudPolygon, PaletteControls, SodModelIr, VERTEX_FLAG_PRESHADED,
};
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
    shoot_ir(square.ir(), look, sun, false)
}

/// [`shoot`] for a shape, with the sun's cast shadows when `sun_shadows`.
fn shoot_ir(ir: SodModelIr, look: Look, sun: SunPreset, sun_shadows: bool) -> Option<RenderedPage> {
    shoot_ir_in_palette(
        ir,
        look,
        sun,
        sun_shadows,
        PaletteControls {
            sky: SUN,
            ..PaletteControls::default()
        },
    )
}

/// [`shoot_ir`] under the film palette `palette`.
fn shoot_ir_in_palette(
    ir: SodModelIr,
    look: Look,
    sun: SunPreset,
    sun_shadows: bool,
    palette: PaletteControls,
) -> Option<RenderedPage> {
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
    let film = film_in_palette([0.0, 0.0, 10.0], [0.0; 3], vec![actor], palette);
    let scene = FilmScene::new(film, HashMap::from([(1, ir)]), None);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(320, 200),
        RenderOptions {
            look,
            effects: ModernEffects {
                sun,
                sun_shadows,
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
fn a_ramp_is_lit_from_a_chosen_sun() {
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

/// Under a chosen sun the baked shade shows nowhere, outlines included.
#[test]
fn a_ramp_ignores_the_baked_shade_under_a_chosen_sun() {
    common::gpu_test(|| {
        let page = |baked| {
            let square = Square {
                baked,
                ..Square::RED
            };
            shoot_ir(
                common::as_decoded(square.ir()),
                Look::Modern,
                SunPreset::Dusk,
                false,
            )
        };
        let Some(low) = page(LO) else {
            return;
        };
        assert!(low.rgba() == page(HI).expect("a GPU drew a page").rgba());
    });
}

/// Under the film's own sun a ramp is darker where the game drew it darker, whichever way its
/// normal points; a grey or sand ramp's dark side stays above its first entry, and the black ramp's
/// foot is black, not brown (#3844).
#[test]
fn a_ramp_follows_the_games_shade_under_the_films_sun() {
    common::gpu_test(|| {
        let sun = ShadeLight::world(SUN).sun_direction();
        let away = sun.map(|c| -c);
        let page = |ramp, baked, normal| {
            let square = Square {
                ramp: Some(ramp),
                baked,
                normal: Some(normal),
                ..Square::RED
            };
            shoot(&square, Look::Modern, SunPreset::Film)
        };
        for [lo, hi] in [[32, 63], [0, 15], [64, 95], [224, 239]] {
            let Some(dark) = page([lo, hi], lo, sun) else {
                return;
            };
            let bright = page([lo, hi], hi, away).expect("a GPU drew a page");
            assert!(
                centre(&bright) > centre(&dark) + 60,
                "ramp {lo}..={hi}: bright {}, dark {}",
                centre(&bright),
                centre(&dark)
            );
        }
        // The dark side of a ramp that is not black or sky blue stays above its first entry.
        for [lo, hi] in [[32, 63], [64, 95]] {
            let dark = page([lo, hi], lo, sun).expect("a GPU drew a page");
            let foot = page([lo, lo], lo, sun).expect("a GPU drew a page");
            assert!(
                centre(&dark) > centre(&foot) + 30,
                "ramp {lo}..={hi}: dark {}, its foot {}",
                centre(&dark),
                centre(&foot)
            );
        }
        // On a ramp that starts at its paint the colour is constant, which leaves the light: the
        // sun by the game's shade, and the fill by the normal.
        let up = [0.0, 1.0, 0.0];
        let [dim, lit, below] = [(29, up), (47, up), (29, up.map(|c: f32| -c))]
            .map(|(baked, n)| centre(&page([29, 47], baked, n).expect("a GPU drew a page")));
        assert!(lit > dim + 30, "lit {lit}, dim {dim}");
        assert!(dim > below + 5, "fill from above {dim}, below {below}");
        // Halfway along lies between, the outline takes the shade too, and a black ramp running
        // on into red stays grey.
        let shades = [64, 80, 95]
            .map(|baked| centre(&page([64, 95], baked, sun).expect("a GPU drew a page")));
        assert!(shades.is_sorted_by(|a, b| a + 30 < *b), "{shades:?}");
        let outlined = [64, 95].map(|baked| {
            let square = Square {
                ramp: Some([64, 95]),
                baked,
                ..Square::RED
            };
            let ir = common::as_decoded(square.ir());
            let page = shoot_ir(ir, Look::Modern, SunPreset::Film, false);
            let page = page.expect("a GPU drew a page");
            page.rgba().iter().map(|&c| u64::from(c)).sum::<u64>()
        });
        assert!(outlined[0] < outlined[1], "{outlined:?}");
        let grey = page([0, 31], 20, sun).expect("a GPU drew a page");
        let at = (grey.height() / 2 * grey.width() + grey.width() / 2) as usize * 4;
        let [r, _, b] = [0, 1, 2].map(|c| grey.rgba()[at + c]);
        assert!(r < b.saturating_add(40), "red {r}, blue {b}");
        let black = page([0, 15], 0, sun).expect("a GPU drew a page");
        assert!(centre(&black) < 30, "{}", centre(&black));
    });
}

/// A ramp running past its colour's shades, into pink, the sun's yellow or the next colour, draws
/// as one ending at its colour's paint; the blacks end at their last entry under the film's own
/// sun and at 12 under a chosen one (#3941).
#[test]
fn a_ramp_keeps_to_its_own_colour() {
    common::gpu_test(|| {
        // Baked at its last entry, so the film's own sun shows its paint too.
        let page = |[lo, hi]: [u8; 2], sun| {
            let square = Square {
                ramp: Some([lo, hi]),
                baked: hi,
                ..Square::RED
            };
            shoot(&square, Look::Modern, sun)
        };
        for ([lo, hi], film, chosen) in [
            ([0, 15], 15, 12),
            ([7, 22], 15, 12),
            ([13, 28], 15, 13),
            ([16, 31], 29, 29),
            ([32, 47], 47, 47),
            ([35, 66], 63, 63),
            ([99, 130], 127, 127),
            ([139, 154], 143, 143),
            ([144, 159], 151, 151),
            ([161, 176], 167, 167),
            ([224, 239], 234, 234),
            ([240, 255], 255, 255),
        ] {
            for (sun, paint) in [(SunPreset::Film, film), (SunPreset::Dusk, chosen)] {
                let Some(past) = page([lo, hi], sun) else {
                    return;
                };
                let own = page([paint, paint], sun).expect("a GPU drew a page");
                assert!(past.rgba() == own.rgba(), "{sun:?}, {lo}..={hi}, {paint}");
            }
        }
    });
}

/// A sky-blue ramp whose shade reaches the UI entries keeps those entries' colours, which never
/// fade, under the film's own sun; a chosen sun keeps the run's paint (#3810).
#[test]
fn a_sky_blue_ramp_above_240_keeps_the_upper_entry_and_does_not_fade() {
    common::gpu_test(|| {
        let red = Square {
            ramp: Some([224, 255]),
            baked: 247,
            ..Square::RED
        };
        let Some(full) = shoot(&red, Look::Modern, SunPreset::Film) else {
            return;
        };
        let rgb = |page: &RenderedPage| {
            let at = (page.height() / 2 * page.width() + page.width() / 2) as usize * 4;
            [0, 1, 2].map(|c| i32::from(page.rgba()[at + c]))
        };
        let full_rgb = rgb(&full);
        let [r, g, b] = full_rgb;
        // Entry 247 of the UI palette is red (236, 12, 0), where entry 234 is blue-grey.
        assert!(r > g + 60 && r > b + 60, "full: ({r}, {g}, {b})");
        let faded = shoot_ir_in_palette(
            red.ir(),
            Look::Modern,
            SunPreset::Film,
            false,
            PaletteControls {
                sky: SUN,
                brightness: 0x2666,
                saturation: 0x8000,
            },
        )
        .expect("a GPU drew a page");
        let [fr, fg, fb] = rgb(&faded);
        // The entry does not fade; only the sun fill's sky tint moves slightly with the fade.
        assert!(
            fr > 150 && fr > fg + 60 && fr > fb + 60,
            "faded: ({fr}, {fg}, {fb})"
        );
        assert!(
            (fr - r).abs() <= 8,
            "entry 247 does not fade: full ({r}, {g}, {b}), faded ({fr}, {fg}, {fb})"
        );
        // Canopy glass keeps the run's blue, not the upper entries, when its baked shade stays
        // below 240, also when the declared ramp crosses 240 as a GVPOLY base-224 ramp does.
        for (ramp, baked) in [([224, 239], 239), ([224, 255], 239)] {
            let glass = Square {
                ramp: Some(ramp),
                baked,
                ..Square::RED
            };
            let Some(page) = shoot(&glass, Look::Modern, SunPreset::Film) else {
                return;
            };
            let [gr, gg, gb] = rgb(&page);
            assert!(
                gb > gr + 40 && gb > 100 && !(gr > 200 && gg > 200 && gb > 200),
                "film-sun canopy {ramp:?} at {baked}: ({gr}, {gg}, {gb})"
            );
        }
        let Some(dusk) = shoot(&red, Look::Modern, SunPreset::Dusk) else {
            return;
        };
        let [dr, dg, db] = rgb(&dusk);
        assert!(db > dr, "chosen-sun paint: ({dr}, {dg}, {db})");
    });
}

/// Under a chosen sun a ramp takes the light a plain polygon in its paint takes, once, cast-shadow
/// maps on or off.
#[test]
fn a_ramp_is_lit_as_a_plain_polygon_in_its_paint() {
    common::gpu_test(|| {
        for face in [
            [0.0, 0.0, 1.0],
            [-0.8, 0.0, 0.6],
            [0.8, 0.0, 0.6],
            [0.0, 0.8, 0.6],
        ] {
            let ramp = Square {
                ramp: Some([64, 95]),
                baked: 70,
                face,
                ..Square::RED
            };
            let mut plain = Square {
                ramp: None,
                baked: 95,
                ..ramp
            }
            .ir();
            for v in &mut plain.vertices {
                v.flags = 0;
            }
            for (sun, shadows) in [
                (SunPreset::Afternoon, false),
                (SunPreset::Afternoon, true),
                (SunPreset::Dusk, false),
                (SunPreset::Dusk, true),
            ] {
                let Some(a) = shoot_ir(ramp.ir(), Look::Modern, sun, shadows) else {
                    return;
                };
                let b =
                    shoot_ir(plain.clone(), Look::Modern, sun, shadows).expect("a GPU drew a page");
                assert_eq!(
                    centre(&a),
                    centre(&b),
                    "{sun:?}, shadows {shadows}, {face:?}"
                );
            }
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

/// At dawn and dusk under cast shadows, a relit polygon darkens by the normal it is lit by, not
/// its facet.
#[test]
fn a_ramp_darkens_at_dusk_about_its_authored_normal() {
    common::gpu_test(|| {
        for (normal, face, darkens) in [
            ([-1.0, 0.0, 0.0], [0.8, 0.0, 0.6], false),
            ([1.0, 0.0, 0.0], [-0.8, 0.0, 0.6], true),
        ] {
            let square = Square {
                normal: Some(normal),
                face,
                ..Square::RED
            };
            let Some(open) = shoot_ir(square.ir(), Look::Modern, SunPreset::Dusk, false) else {
                return;
            };
            let cast = shoot_ir(square.ir(), Look::Modern, SunPreset::Dusk, true)
                .expect("a GPU drew a page");
            assert_eq!(centre(&open) != centre(&cast), darkens, "{normal:?}");
        }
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
        let Some(full) = shoot(&red_16, Look::Modern, SunPreset::Afternoon) else {
            return;
        };
        let capped = shoot(&red_29, Look::Modern, SunPreset::Afternoon).expect("a GPU drew a page");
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
