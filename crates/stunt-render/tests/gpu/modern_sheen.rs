//! Pins the modern look's sheen on an open-model face (#3152): each sheen's sun highlight, gone
//! when the face is turned from the sun or in a cast shadow; glass reflecting more at a grazing
//! angle and a greyed sky; glossy paint never darkening; and every matt face and other look unchanged.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_looking_at, push_mesh, vertex};
use crate::modern_sun_shadow::{SUN_45, rgb};

use std::collections::HashMap;

use glam::Vec3;
use stunt_core::contracts::{ActorTransform, EmissiveMaterial, Sheen, SodModelIr};
use stunt_core::scene::FilmScene;
use stunt_core::sod::ShadeLight;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

const SHEENS: [Sheen; 3] = [Sheen::Metal, Sheen::Glass, Sheen::Paint];
/// A mid red of the model's own, so no palette ramp reads it as water or ground.
const RED: [u8; 3] = [120, 30, 30];
/// Variable 13 of the film's own sun here.
const SKY: u16 = SUN_45;

fn sun() -> Vec3 {
    Vec3::from_array(ShadeLight::world(SKY).sun_direction())
}

/// A square of half-width `half` about `at`, its normal `n`, wound clockwise seen along `-n`, in
/// the colour `rgb` with `sheen`, appended to `ir`.
fn add_square(ir: &mut SodModelIr, at: Vec3, n: Vec3, half: f32, rgb: [u8; 3], sheen: Sheen) {
    let slot = ir
        .materials
        .intern(EmissiveMaterial {
            sheen,
            ..EmissiveMaterial::default()
        })
        .expect("room in the table");
    let right = Vec3::Y.cross(n).normalize_or(Vec3::X) * half;
    let up = n.cross(right.normalize()) * half;
    let first = u32::try_from(ir.vertices.len()).expect("a small model");
    for p in [-right - up, -right + up, right + up, right - up] {
        let mut v = vertex((at + p).to_array(), n.to_array(), 45, 0);
        v.true_colour = [rgb[0], rgb[1], rgb[2], 255];
        v.set_surface(slot);
        ir.vertices.push(v);
    }
    let quad = [0, 1, 2, 0, 2, 3].map(|i| first + i);
    push_mesh(ir, "SHEEN", 4, &quad, false);
}

/// `ir` as an actor at the origin seen from `eye`, in `look`, under sun shadows when
/// `sun_shadows`.
fn shoot_from(ir: SodModelIr, eye: Vec3, look: Look, sun_shadows: bool) -> Option<RenderedPage> {
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "SHEEN".to_string(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 0.0, 0.0],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let film = film_looking_at(eye.to_array(), [0.0; 3], vec![actor], SKY);
    let scene = FilmScene::new(film, HashMap::from([(1, ir)]), None);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::new(320, 200),
        RenderOptions {
            look,
            effects: ModernEffects {
                sun_shadows,
                ..ModernEffects::default()
            },
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

const EYE: Vec3 = Vec3::new(0.0, 0.0, 10.0);

/// The centre pixel of one square facing `n`.
fn centre(n: Vec3, colour: [u8; 3], sheen: Sheen) -> Option<[f64; 3]> {
    let mut ir = SodModelIr::new("SHEEN");
    add_square(&mut ir, Vec3::ZERO, n, 2.0, colour, sheen);
    let page = shoot_from(ir, EYE, Look::Modern, false)?;
    let at = page.height() / 2 * page.width() + page.width() / 2;
    Some(rgb(&page, at as usize))
}

fn brightness(c: [f64; 3]) -> f64 {
    c.iter().sum()
}

/// The normal that mirrors the sun into the eye, and one facing the eye but turned from the sun.
fn half_way_and_away() -> (Vec3, Vec3) {
    let s = sun();
    let half = (s + Vec3::Z).normalize();
    let away = (Vec3::Z - Vec3::new(s.x, s.y, 0.0)).normalize();
    assert!(away.dot(s) < 0.0 && away.z > 0.0, "{away} against {s}");
    (half, away)
}

#[test]
fn each_sheen_shines_toward_the_sun_and_not_turned_from_it() {
    common::gpu_test(|| {
        let (half, away) = half_way_and_away();
        for sheen in SHEENS {
            let (Some(toward), Some(turned), Some(matt)) = (
                centre(half, RED, sheen),
                centre(away, RED, sheen),
                centre(half, RED, Sheen::Matt),
            ) else {
                return;
            };
            let (t, a, m) = (brightness(toward), brightness(turned), brightness(matt));
            assert!(t > m + 100.0, "{sheen:?}: {t} over matt {m}");
            assert!(t > a + 100.0, "{sheen:?}: {t} over turned away {a}");
        }
    });
}

#[test]
fn glossy_paint_is_nowhere_darker_than_matt() {
    common::gpu_test(|| {
        let (half, away) = half_way_and_away();
        for n in [half, away, Vec3::Z, Vec3::new(0.9, 0.0, 0.4).normalize()] {
            for colour in [RED, [230, 235, 240], [34, 34, 34]] {
                let (Some(paint), Some(matt)) = (
                    centre(n, colour, Sheen::Paint),
                    centre(n, colour, Sheen::Matt),
                ) else {
                    return;
                };
                // The highlight goes toward the sun's colour, which may be under a white's blue.
                let lit = n == half;
                assert!(
                    lit || paint.iter().zip(matt).all(|(p, m)| *p >= m - 1.0),
                    "{colour:?} facing {n}: {paint:?} under {matt:?}"
                );
            }
        }
    });
}

/// Glossy paint tints its reflection, so a blue-white sky does not turn red paint pink, and
/// white and black paint keep the sky's own colour.
#[test]
fn glossy_red_paint_stays_red_at_a_grazing_angle() {
    common::gpu_test(|| {
        let grazing = Vec3::new(0.97, 0.0, 0.243).normalize();
        let gain = |colour| {
            let paint = centre(grazing, colour, Sheen::Paint)?;
            let matt = centre(grazing, colour, Sheen::Matt)?;
            Some(std::array::from_fn::<f64, 3, _>(|i| paint[i] - matt[i]))
        };
        let (Some(red), Some(white), Some(black)) = (gain(RED), gain([230; 3]), gain([34; 3]))
        else {
            return;
        };
        assert!(
            red[0] > red[1].max(red[2]),
            "red paint gains {red:?}, which whitens it"
        );
        for grey in [white, black] {
            assert!(grey[2] > grey[0], "white or black paint gains {grey:?}");
        }
    });
}

#[test]
fn glass_reflects_more_sky_at_a_grazing_angle() {
    common::gpu_test(|| {
        let black = [0, 0, 0];
        let grazing = Vec3::new(0.97, 0.0, 0.243).normalize();
        let (Some(head_on), Some(edge)) = (
            centre(Vec3::Z, black, Sheen::Glass),
            centre(grazing, black, Sheen::Glass),
        ) else {
            return;
        };
        let (h, e) = (brightness(head_on), brightness(edge));
        assert!(e > h * 1.3, "grazing {e} against head on {h}");
    });
}

#[test]
fn glass_reflects_a_greyed_sky() {
    common::gpu_test(|| {
        // Halfway between the eye and straight up, so the pane mirrors the zenith's blue.
        let up = Vec3::new(0.0, 1.0, 1.0).normalize();
        let Some([r, g, b]) = centre(up, [0, 0, 0], Sheen::Glass) else {
            return;
        };
        assert!(b - r < 0.5 * b, "a black pane shows {r}, {g}, {b}");
    });
}

#[test]
fn a_cast_shadow_takes_the_highlight() {
    common::gpu_test(|| {
        let s = sun();
        // A level square seen along the sun's mirror, so it shines, and a slab between it and
        // the sun but clear of the eye's line.
        let eye = Vec3::new(-s.x, s.y, -s.z) * 14.0;
        for sheen in SHEENS {
            let mut pages = Vec::new();
            for (sheen, shadows) in [
                (sheen, false),
                (sheen, true),
                (Sheen::Matt, false),
                (Sheen::Matt, true),
            ] {
                let mut ir = SodModelIr::new("SHEEN");
                add_square(&mut ir, Vec3::ZERO, Vec3::Y, 4.0, RED, sheen);
                add_square(&mut ir, s * 6.0, Vec3::Y, 1.5, RED, Sheen::Matt);
                let Some(page) = shoot_from(ir, eye, Look::Modern, shadows) else {
                    return;
                };
                let at = page.height() / 2 * page.width() + page.width() / 2;
                pages.push(brightness(rgb(&page, at as usize)));
            }
            let &[lit, shadowed, matt_lit, matt_shadowed] = pages.as_slice() else {
                panic!("four pages");
            };
            assert!(matt_shadowed < matt_lit, "the slab shadows the centre");
            assert!(
                lit - shadowed > matt_lit - matt_shadowed + 60.0,
                "{sheen:?}: {lit} to {shadowed}, matt {matt_lit} to {matt_shadowed}"
            );
        }
    });
}

/// Two squares side by side facing the half-way normal, the left one with `sheen`.
fn pair(sheen: Sheen) -> SodModelIr {
    let (half, _) = half_way_and_away();
    let mut ir = SodModelIr::new("SHEEN");
    add_square(&mut ir, Vec3::new(-2.0, 0.0, 0.0), half, 1.0, RED, sheen);
    add_square(
        &mut ir,
        Vec3::new(2.0, 0.0, 0.0),
        half,
        1.0,
        RED,
        Sheen::Matt,
    );
    ir
}

#[test]
fn a_sheen_changes_no_matt_face_and_no_other_look() {
    common::gpu_test(|| {
        for sheen in SHEENS {
            for look in [Look::Modern, Look::Mode13h, Look::Diagnostic] {
                let (Some(sheened), Some(matt)) = (
                    shoot_from(pair(sheen), EYE, look, false),
                    shoot_from(pair(Sheen::Matt), EYE, look, false),
                ) else {
                    return;
                };
                assert_eq!(sheened.indices(), matt.indices(), "{sheen:?} {look:?}");
                assert_eq!(sheened.layers(), matt.layers(), "{sheen:?} {look:?}");
                if look == Look::Modern {
                    let width = sheened.width() as usize;
                    let row = sheened.height() as usize / 2;
                    let changed: Vec<usize> = (0..width)
                        .filter(|&x| rgb(&sheened, row * width + x) != rgb(&matt, row * width + x))
                        .collect();
                    assert!(!changed.is_empty(), "{sheen:?} draws");
                    assert!(
                        changed.iter().all(|&x| x < width / 2),
                        "{sheen:?} changed the matt square: {changed:?}"
                    );
                } else {
                    assert_eq!(sheened.rgba(), matt.rgba(), "{sheen:?} {look:?}");
                }
            }
        }
    });
}
