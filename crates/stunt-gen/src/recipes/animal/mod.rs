//! Animals (#2869): the horse and the duck.
//!
//! Each kind builds in the final box orientation, head at `+z` and standing on the floor, from
//! lofts through oval sections rather than boxes.

use serde::Deserialize;

use crate::prelude::*;

mod duck;
mod horse;

/// The animal recipe.
#[derive(Clone, Copy, Debug)]
pub struct Animal;

/// Which animal a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A standing bay horse with a dark mane, tail and hooves.
    Horse,
    /// A sitting white duck with folded wings, a dark cap and a yellow bill.
    Duck,
}

/// What an animal row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which animal it is.
    pub kind: Kind,
}

impl Recipe for Animal {
    const NAME: &'static str = "animal";
    const FLOOR: u32 = 460;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Horse => horse::build(bounds, &mut budget, m),
            Kind::Duck => duck::build(bounds, &mut budget, m),
        }
    }

    fn check(_: &Params) -> Result<(), RecipeError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    const HORSE_ROW: &str = r#"{ kind = "horse" }"#;
    const DUCK_ROW: &str = r#"{ kind = "duck" }"#;
    const SIZE: [f32; 3] = [0.24, 1.0, 1.31];

    fn built(budget: u32) -> OpenModelMesh {
        let doc: toml::Value = toml::from_str(&format!("p = {HORSE_ROW}")).expect("TOML row");
        let row = doc.get("p").cloned().expect("row value");
        let site = Site {
            size: SIZE,
            seed: 0,
            budget,
        };
        build_row(Animal::NAME, row, &site).expect("horse builds")
    }

    fn corners_with(mesh: &OpenModelMesh, colour: Colour) -> Vec<[f32; 3]> {
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .flat_map(|((corners, _), colours)| corners.iter().zip(colours))
            .filter(|(_, rgb)| **rgb == colour.0)
            .map(|(corner, _)| *corner)
            .collect()
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_solids() {
        check_recipe::<Animal>(
            &[
                recipe_case("horse", HORSE_ROW),
                recipe_case("duck", DUCK_ROW),
            ],
            &[(67, 0), (56, 0)],
            CheckOpts {
                fit: Animal::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_horse_faces_plus_z_and_stands_on_its_hooves() {
        let mesh = built(670);
        let blaze = corners_with(&mesh, swatch::WHITE);
        assert!(!blaze.is_empty(), "blaze corners");
        assert!(blaze.iter().all(|p| p[2] > 0.25 * SIZE[2]), "face at +z");
        let hooves = corners_with(&mesh, horse::HOOF);
        assert!(hooves.iter().any(|p| p[1] < 1e-4), "hooves on the floor");
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(c, _)| c.iter())
            .fold(
                [0.0f32; 3],
                |best, p| if p[1] > best[1] { *p } else { best },
            );
        assert!(top[2] > 0.0, "the ears, at +z, are highest: {top:?}");
    }

    #[test]
    fn the_floor_budget_keeps_the_coat_parts() {
        let mesh = built(Animal::FLOOR);
        let coat = corners_with(&mesh, horse::COAT);
        assert!(coat.iter().any(|p| p[1] < 0.2 * SIZE[1]), "legs");
        assert!(coat.iter().any(|p| p[2] > 0.4 * SIZE[2]), "head");
        assert!(!corners_with(&mesh, horse::HAIR).is_empty(), "tail");
    }

    #[test]
    fn the_duck_keeps_its_bill_at_plus_z_and_wings_at_the_floor_budget() {
        let row = toml::from_str::<toml::Value>(&format!("p = {DUCK_ROW}"))
            .expect("TOML row")
            .get("p")
            .cloned()
            .expect("row value");
        let size = [0.1, 0.11, 0.2];
        let site = Site {
            size,
            seed: 0,
            budget: Animal::FLOOR,
        };
        let mesh = build_row(Animal::NAME, row, &site).expect("duck builds");
        let bill = corners_with(&mesh, duck::BILL);
        assert!(!bill.is_empty(), "bill");
        assert!(bill.iter().all(|p| p[2] > 0.25 * size[2]), "bill at +z");
        assert!(!corners_with(&mesh, duck::WING).is_empty(), "wings");
    }
}
