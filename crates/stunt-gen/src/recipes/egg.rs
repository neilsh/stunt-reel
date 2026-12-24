//! A hen's egg lying on its side: a smooth surface of revolution, blunt at `-z`, pointier at `+z`.

// On the module, as the lint fires inside serde's derive. `Hen {}` keeps its braces because a
// unit variant of a tagged enum accepts unknown keys.
#![expect(
    clippy::empty_enums,
    reason = "serde's derive for the field-less `Hen {}`"
)]

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{Round, SideShading};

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

    let round = Round {
        axis: Axis::Z,
        centre: [centre[0], radius, centre[2]],
        radii: [radius; 2],
        sides: ROUND,
        turn: 0.0,
    };
    let stations: Vec<_> = std::iter::once((0.0, 0.0))
        .chain(PROFILE)
        .chain([(1.0, 0.0)])
        .map(|(t, share)| [(t - 0.5) * length, share])
        .collect();
    let solid =
        Solid::revolve(round, &stations, Caps::Neither, SideShading::Smooth).unwrap_or_default();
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
