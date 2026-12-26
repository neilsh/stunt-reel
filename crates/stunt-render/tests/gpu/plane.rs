//! Pins that a plane-shaped open model draws its near faces (#3168): under `--sun-shadows` a lone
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
use stunt_core::world::{
    OpenModelBox, OpenModelMesh, PropClass, PropOpenModel, box_faces, open_model_shape,
};
use stunt_render::Look;

/// The plane's shape id.
const PLANE: u16 = 0x7F23;
/// Variable 13 for a sun 40 degrees up.
const SUN_40: u16 = 0x238E;

/// The body's palette index, and the two a checked wing alternates.
const BODY: u8 = 45;
const CHECKS: [u8; 2] = [32, 40];

/// The two triangles of `quad`, in `colour`.
fn halves([a, b, c, d]: [[f32; 3]; 4], colour: u8) -> [([[f32; 3]; 3], u8); 2] {
    [([a, b, c], colour), ([a, c, d], colour)]
}

/// A fuselage box and a wing slab in `0x7F23`'s box, in metres about its floor centre, the wing's
/// upper face painted in checks when `checked`.
fn jet(checked: bool) -> SodModelIr {
    let part = |min, max| OpenModelBox {
        min,
        max,
        open: None,
        wall: 0.0,
        colour: BODY,
    };
    let fuselage = part([-0.7, 1.0, -10.0], [0.7, 3.5, 10.0]);
    let wing = part([-10.8, 2.0, -3.0], [10.8, 2.4, 3.0]);
    let mut mesh = OpenModelMesh {
        triangles: [fuselage, wing]
            .iter()
            .flat_map(box_faces)
            .flat_map(|quad| halves(quad, BODY))
            .collect(),
        exact_bounds: true,
        ..OpenModelMesh::default()
    };
    if checked {
        let solid = mesh.triangles.len();
        let top = |x: f32| [x, 2.41];
        for column in 0..8u8 {
            for row in 0..3u8 {
                let x = -10.8 + f32::from(column) * 2.7;
                let z = -3.0 + f32::from(row) * 2.0;
                let ([x0, y], [x1, _]) = (top(x), top(x + 2.7));
                // Wound as a box's upper face is.
                let quad = [[x0, y, z], [x0, y, z + 2.0], [x1, y, z + 2.0], [x1, y, z]];
                let colour = CHECKS[usize::from((column + row) % 2)];
                mesh.triangles.extend(halves(quad, colour));
            }
        }
        mesh.decals = mesh.triangles.len() - solid;
        mesh.under_decals = (0..solid).collect();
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
        mesh: Some(mesh),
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
