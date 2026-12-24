//! Pins that our plane open models draw their near faces (#3168): under `--sun-shadows` a lone
//! plane's wing and fuselage tops stay lit, and a checked wing seen from above shows its checks.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

#![expect(
    clippy::indexing_slicing,
    reason = "test helpers outside #[test]: an out-of-range index is the assertion failure"
)]

use crate::common;
use crate::draw_order::film_looking_at;
use crate::modern_sun_shadow::{pixel, rgb, shoot};

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, SodModelIr};
use stunt_core::scene::FilmScene;
use stunt_core::world::{PlaneKind, PropClass, PropOpenModel, Ramp, WingPattern, open_model_shape};
use stunt_render::Look;

/// The plane's shape id.
const PLANE: u16 = 0x7F23;
/// Variable 13 for a sun 40 degrees up.
const SUN_40: u16 = 0x238E;

/// The jet preset in `0x7F23`'s box, its wing checked when `checked`.
fn jet(checked: bool) -> SodModelIr {
    let mut plane = PlaneKind::Jet.spec();
    if checked && let Some(wing) = plane.wings.first_mut() {
        wing.pattern = Some(WingPattern {
            colours: [Ramp::Black, Ramp::Red],
            cells: [4, 3],
        });
    }
    open_model_shape(&PropOpenModel {
        id: PLANE,
        min: [-10.8, -0.2, -16.1],
        max: [10.8, 6.8, 4.0],
        class: PropClass::Plane,
        solid: false,
        pass_through: false,
        flat: false,
        sprite: false,
        plane: Some(plane),
        mesh: None,
        dressing: None,
        scatter: None,
        colour: None,
        hide_inside: None,
    })
}

/// `ir` alone, seen from nearly straight above.
fn from_above(ir: SodModelIr) -> FilmScene {
    let actor = ActorTransform {
        actor_id: 0,
        model_name: String::new(),
        shape_id: PLANE,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0; 3],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let film = film_looking_at([0.0, 40.0, -5.0], [0.0, 0.0, -6.0], vec![actor], SUN_40);
    FilmScene::new(film, HashMap::from([(PLANE, ir)]), None)
}

/// The middle of each triangle of `ir`'s parts (its markings when `decals`) that faces up, with
/// its area and first corner's palette index.
fn upward(ir: &SodModelIr, decals: bool) -> Vec<([f32; 3], f32, u8)> {
    let (at, count) = ir
        .nodes
        .iter()
        .find_map(|node| match node.kind {
            stunt_core::contracts::NodeKind::Mesh {
                index_offset,
                index_count,
                is_decal,
                ..
            } if is_decal == decals => Some((index_offset as usize, index_count as usize)),
            _ => None,
        })
        .expect("a mesh node");
    ir.indices[at..at + count]
        .as_chunks::<3>()
        .0
        .iter()
        .filter_map(|t| {
            let [a, b, c] = t.map(|i| glam::Vec3::from_array(ir.vertices[i as usize].position));
            // Faces wind clockwise seen from their front, so an upward one's cross points down.
            let cross = (b - a).cross(c - a);
            (cross.y < -0.9 * cross.length()).then(|| {
                (
                    ((a + b + c) / 3.0).to_array(),
                    cross.length() / 2.0,
                    ir.vertices[t[0] as usize].palette_index,
                )
            })
        })
        .collect()
}

#[test]
fn a_lone_planes_tops_stay_lit_under_sun_shadows() {
    common::gpu_test(|| {
        let ir = jet(false);
        let tops = upward(&ir, false);
        let largest = |wing: bool| {
            tops.iter()
                .filter(|([x, ..], ..)| if wing { *x > 2.0 } else { x.abs() < 0.5 })
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .expect("an upward face")
                .0
        };
        let points = [("wing", largest(true)), ("fuselage", largest(false))];
        let scene = from_above(ir);
        let (Some(on), Some(off)) = (
            shoot(&scene, Look::Modern, true),
            shoot(&scene, Look::Modern, false),
        ) else {
            return;
        };
        for (what, point) in points {
            let n = pixel(&scene, &off, point);
            let (got, lit) = (rgb(&on, n), rgb(&off, n));
            assert!(
                got.iter().zip(lit).all(|(g, l)| (g - l).abs() <= 3.0),
                "the {what} at {point:?} shades itself: {got:?}, lit {lit:?}"
            );
        }
    });
}

#[test]
fn a_checked_wing_shows_its_checks_from_above() {
    common::gpu_test(|| {
        let ir = jet(true);
        // Slivers cover too few pixels to sample, and the fuselage hides the wing's root.
        let checks: Vec<_> = upward(&ir, true)
            .into_iter()
            .filter(|&([x, ..], area, _)| area > 0.3 && x.abs() > 2.5)
            .collect();
        assert!(checks.len() >= 8, "{} checks", checks.len());
        let scene = from_above(ir);
        let Some(page) = shoot(&scene, Look::Mode13h, false) else {
            return;
        };
        for (point, _, index) in checks {
            let n = pixel(&scene, &page, point);
            assert_eq!(page.indices()[n], index, "the check at {point:?} broke up");
        }
    });
}
