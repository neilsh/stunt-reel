//! A hen's egg lying on its side: a smooth surface of revolution, blunt at `-z`, pointier at `+z`.

// On the module, as the lint fires inside serde's derive. `Hen {}` keeps its braces because a
// unit variant of a tagged enum accepts unknown keys.
#![expect(
    clippy::empty_enums,
    reason = "serde's derive for the field-less `Hen {}`"
)]

use std::f32::consts::TAU;

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::Face;

/// Warm off-white shell: `swatch::WHITE` reads blue-grey, too cold for a hen's egg.
const SHELL: Colour = Colour::rgb(243, 236, 222);

/// The egg recipe.
#[derive(Clone, Copy, Debug)]
pub struct Egg;

/// What an egg row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Params {
    /// A hen's egg.
    Hen {},
}

/// Segments round the egg.
const ROUND: usize = 16;

/// The egg's profile: `(share along its length, radius as a share of the widest radius)` from the
/// blunt end to the pointier end.
const PROFILE: [(f32, f32); 9] = [
    (0.08, 0.52),
    (0.18, 0.78),
    (0.30, 0.94),
    (0.42, 1.00),
    (0.53, 0.98),
    (0.64, 0.90),
    (0.74, 0.78),
    (0.84, 0.62),
    (0.92, 0.42),
];

impl Recipe for Egg {
    const NAME: &'static str = "egg";
    /// The whole egg: two pole fans and eight bands of sixteen.
    const FLOOR: u32 = 288;
    /// The prop box is a cube in exact metres, so the box must not stretch the egg.
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(_p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        m.try_add(&mut budget, egg(bounds));
    }
}

/// The egg in `bounds`: `0.95` of the box depth long, its widest diameter `0.68` of that length,
/// shrunk whole only so it also fits the box's width and height.
fn egg(bounds: Box3) -> Model {
    let size = bounds.size();
    let length = 0.95 * size[2];
    let diameter = 0.68 * length;
    let shrink = [
        1.0,
        (0.95 * size[0] / diameter).min(1.0),
        (0.95 * size[1] / diameter).min(1.0),
    ]
    .into_iter()
    .fold(f32::INFINITY, f32::min);
    let (length, radius) = (length * shrink, 0.5 * diameter * shrink);
    let centre = bounds.center();

    let mut solid = Solid::default();
    // The blunt pole, then the profile rings, then the pointier pole.
    solid
        .verts
        .push([centre[0], radius, centre[2] - 0.5 * length]);
    for &(t, share) in &PROFILE {
        let r = share * radius;
        let z = centre[2] + (t - 0.5) * length;
        for c in 0..ROUND {
            #[expect(clippy::cast_precision_loss, reason = "sixteen segments")]
            let (sin, cos) = (TAU * c as f32 / ROUND as f32).sin_cos();
            solid.verts.push([centre[0] + r * cos, radius + r * sin, z]);
        }
    }
    solid
        .verts
        .push([centre[0], radius, centre[2] + 0.5 * length]);

    #[expect(clippy::cast_possible_truncation, reason = "sixteen segments")]
    let ring = |k: usize, c: usize| (1 + k * ROUND + c % ROUND) as u32;
    let mut face = |v: [u32; 3]| solid.faces.push(Face { v, smooth: true });
    let blunt = 0u32;
    let pointy = u32::try_from(solid.verts.len() - 1).unwrap_or(u32::MAX);
    for c in 0..ROUND {
        face([blunt, ring(0, c + 1), ring(0, c)]);
        face([
            pointy,
            ring(PROFILE.len() - 1, c),
            ring(PROFILE.len() - 1, c + 1),
        ]);
    }
    for k in 0..PROFILE.len() - 1 {
        for c in 0..ROUND {
            let (a, b) = (ring(k, c), ring(k, c + 1));
            let (d, e) = (ring(k + 1, c), ring(k + 1, c + 1));
            face([a, b, e]);
            face([a, e, d]);
        }
    }
    let mut model = Model::new();
    model.add(solid, SHELL, Look::Gouraud);
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{dot, facet};
    use crate::testing::{CheckOpts, check_recipe, recipe_case, toml_row};

    fn mesh() -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: [0.2, 0.2, 0.2],
            seed: 0,
            budget: 1080,
        };
        build_row(Egg::NAME, toml_row(r#"{ kind = "hen" }"#), &site).expect("egg row")
    }

    #[test]
    fn egg_fills_its_box_within_its_budget() {
        let cases = [recipe_case("hen", r#"{ kind = "hen" }"#)];
        check_recipe::<Egg>(
            &cases,
            &[(108, 0)],
            CheckOpts {
                fit: Egg::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_egg_is_smooth_and_facing_out() {
        let mesh = mesh();
        assert!(!mesh.smooth.is_empty(), "some Gouraud triangles");
        assert_eq!(mesh.smooth.len(), 288, "the whole egg");
        // The axis runs along z at x = 0, y = the widest radius (0.68 * 0.95 * 0.2 / 2).
        let radius = 0.0646;
        for s in &mesh.smooth {
            let (corners, _) = mesh.triangles[s.triangle];
            let centre = [0, 1, 2].map(|a| corners.iter().map(|p| p[a]).sum::<f32>() / 3.0);
            let out = [centre[0], centre[1] - radius, 0.0];
            assert!(dot(facet(corners), out) > 0.0, "inward face {}", s.triangle);
        }
        let zs: Vec<f32> = mesh
            .triangles
            .iter()
            .flat_map(|(c, _)| c.iter().map(|p| p[2]))
            .collect();
        assert!(zs.iter().all(|z| z.abs() <= 0.1), "inside the cube");
        assert!(zs.iter().any(|z| *z < -0.09), "reaches the blunt end");
    }
}
