//! Animals (#2869, #3467): the horse, duck, cow, pig and goat.
//!
//! Each kind builds head at `+z` and standing on the floor, from lofts through oval sections
//! rather than boxes; a box longer along `x` turns the cow, pig and goat to face `+x`.

use serde::Deserialize;

use crate::parts::body::heading;
use crate::prelude::*;

mod cow;
mod duck;
mod goat;
mod horse;
mod pig;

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
    /// A grazing cow with horns, ears, udder and a tufted tail.
    Cow,
    /// A standing pig with upright ears, a snout disc and a curly tail.
    Pig,
    /// A standing goat with swept horns, a beard and a short tail.
    Goat,
}

/// A coat colour, chosen by eye. The island palette draws a near-white or near-grey blue.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Coat {
    /// Icy white.
    #[default]
    White,
    /// Blue-grey.
    Grey,
    /// Warm brown.
    Brown,
    /// Orange-tan.
    Tan,
    /// Near black.
    Black,
}

impl Coat {
    /// The coat's colour.
    const fn colour(self) -> Colour {
        match self {
            Self::White => Colour::rgb(243, 236, 222),
            Self::Grey => Colour::rgb(150, 142, 142),
            Self::Brown => Colour::rgb(122, 82, 54),
            Self::Tan => Colour::rgb(184, 150, 98),
            Self::Black => swatch::BLACK,
        }
    }
}

/// What an animal row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which animal it is.
    pub kind: Kind,
    /// The coat of a horse, cow, pig or goat; unnamed, the horse is bay and the rest white.
    /// The duck keeps its own colours.
    #[serde(default)]
    pub coat: Option<Coat>,
}

/// Builds with `build` head-first along the box's longer horizontal side into `m`.
fn turned(
    build: fn(Box3, Colour, &mut Budget, &mut Model),
    coat: Colour,
    size: [f32; 3],
    budget: &mut Budget,
    m: &mut Model,
) {
    let (local, frame) = heading(size, None);
    let Ok(local) = Box3::from_size(local) else {
        return;
    };
    let mut animal = Model::new();
    build(local, coat, budget, &mut animal);
    m.place(&animal, frame);
}

impl Recipe for Animal {
    const NAME: &'static str = "animal";
    const FLOOR: u32 = 200;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        let coat = p.coat.unwrap_or_default().colour();
        match p.kind {
            Kind::Horse => {
                let bay = p.coat.map_or(horse::COAT, Coat::colour);
                horse::build(bounds, bay, &mut budget, m);
            }
            Kind::Duck => duck::build(bounds, &mut budget, m),
            Kind::Cow => turned(cow::build, coat, site.size, &mut budget, m),
            Kind::Pig => turned(pig::build, coat, site.size, &mut budget, m),
            Kind::Goat => turned(goat::build, coat, site.size, &mut budget, m),
        }
    }

    fn check(_: &Params) -> Result<(), RecipeError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, RowSite, check_rows, corners_in, recipe_case, row_mesh};
    use stunt_core::world::OpenModelMesh;

    const HORSE_ROW: &str = r#"{ kind = "horse" }"#;
    const DUCK_ROW: &str = r#"{ kind = "duck" }"#;
    const SIZE: [f32; 3] = [0.24, 1.0, 1.31];
    const COW_ROW: &str = r#"{ kind = "cow", coat = "grey" }"#;
    const PIG_ROW: &str = r#"{ kind = "pig", coat = "tan" }"#;
    const GOAT_ROW: &str = r#"{ kind = "goat", coat = "white" }"#;
    /// The goat's, pig's and cow's rows, box sizes and row budgets.
    const NEW_ROWS: [(&str, [f32; 3], u32); 3] = [
        (GOAT_ROW, [0.87, 0.75, 0.25], 200),
        (PIG_ROW, [0.22, 0.42, 0.88], 2000),
        (COW_ROW, [0.30, 0.52, 1.02], 1180),
    ];

    fn built(budget: u32) -> OpenModelMesh {
        row_mesh::<Animal>(HORSE_ROW, SIZE, 0, budget)
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_solids() {
        const HORSE: &[RowSite] = &[([0.24, 1.0, 1.31], (67, 0))];
        const COW: &[RowSite] = &[([0.3, 0.52, 1.02], (118, 0))];
        const PIG: &[RowSite] = &[([0.22, 0.42, 0.88], (520, 0))];
        const GOAT: &[RowSite] = &[
            ([0.87, 0.75, 0.25], (15, 15)),
            ([0.87, 0.75, 0.25], (4, 8)),
            ([0.87, 0.75, 0.25], (4, 7)),
        ];
        check_rows::<Animal>(
            &[
                (recipe_case("horse", HORSE_ROW), HORSE),
                (
                    recipe_case("tan_horse", r#"{ kind = "horse", coat = "tan" }"#),
                    HORSE,
                ),
                (
                    recipe_case("black_horse", r#"{ kind = "horse", coat = "black" }"#),
                    HORSE,
                ),
                (
                    recipe_case("duck", DUCK_ROW),
                    &[([0.1, 0.11, 0.2], (56, 0))],
                ),
                (recipe_case("cow", COW_ROW), COW),
                (
                    recipe_case("brown_cow", r#"{ kind = "cow", coat = "brown" }"#),
                    COW,
                ),
                (recipe_case("pig", PIG_ROW), PIG),
                (
                    recipe_case("brown_pig", r#"{ kind = "pig", coat = "brown" }"#),
                    PIG,
                ),
                (recipe_case("goat", GOAT_ROW), GOAT),
            ],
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
        let blaze = corners_in(&mesh, swatch::WHITE);
        assert!(!blaze.is_empty(), "blaze corners");
        assert!(blaze.iter().all(|p| p[2] > 0.25 * SIZE[2]), "face at +z");
        let hooves = corners_in(&mesh, horse::HOOF);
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
        let coat = corners_in(&mesh, horse::COAT);
        assert!(coat.iter().any(|p| p[1] < 0.2 * SIZE[1]), "legs");
        assert!(coat.iter().any(|p| p[2] > 0.4 * SIZE[2]), "head");
        assert!(!corners_in(&mesh, horse::HAIR).is_empty(), "tail");
    }

    #[test]
    fn a_named_coat_repaints_the_horse_and_keeps_its_hair_dark() {
        let row = r#"{ kind = "horse", coat = "tan" }"#;
        let mesh = row_mesh::<Animal>(row, SIZE, 0, 670);
        assert!(!corners_in(&mesh, Coat::Tan.colour()).is_empty(), "tan");
        assert!(corners_in(&mesh, horse::COAT).is_empty(), "no bay left");
        assert!(!corners_in(&mesh, horse::HAIR).is_empty(), "dark hair");
    }

    #[test]
    fn the_duck_keeps_its_bill_at_plus_z_and_wings_at_a_small_budget() {
        let size = [0.1, 0.11, 0.2];
        let mesh = row_mesh::<Animal>(DUCK_ROW, size, 0, 460);
        let bill = corners_in(&mesh, duck::BILL);
        assert!(!bill.is_empty(), "bill");
        assert!(bill.iter().all(|p| p[2] > 0.25 * size[2]), "bill at +z");
        assert!(!corners_in(&mesh, duck::WING).is_empty(), "wings");
    }

    #[test]
    fn the_cow_pig_and_goat_draw_whole_at_their_row_budgets() {
        for (row, size, budget) in NEW_ROWS {
            let spent = row_mesh::<Animal>(row, size, 0, budget).triangles.len();
            let all = row_mesh::<Animal>(row, size, 0, 100_000).triangles.len();
            assert_eq!(spent, all, "{row}: budget {budget} drops a piece");
        }
    }

    #[test]
    fn the_cow_pig_and_goat_stand_on_four_feet() {
        for (row, size, budget) in NEW_ROWS {
            let mesh = row_mesh::<Animal>(row, size, 0, budget);
            let mut feet = [false; 4];
            for p in mesh.triangles.iter().flat_map(|(c, _)| c.iter()) {
                if p[1] < 0.02 * size[1] {
                    feet[usize::from(p[0] > 0.0) * 2 + usize::from(p[2] > 0.0)] = true;
                }
            }
            assert_eq!(feet, [true; 4], "{row}");
        }
    }

    #[test]
    fn a_box_long_in_x_turns_the_goat_to_face_plus_x() {
        let (row, size, budget) = NEW_ROWS[0];
        let horns = corners_in(&row_mesh::<Animal>(row, size, 0, budget), goat::HORN);
        assert!(!horns.is_empty(), "horns");
        assert!(horns.iter().all(|p| p[0] > 0.0), "horns at +x");
    }

    #[test]
    fn the_floor_budget_draws_the_new_kinds_with_head_and_legs() {
        let builds = [cow::build, pig::build, goat::build];
        for (build, (row, size, _)) in
            builds
                .into_iter()
                .zip([NEW_ROWS[2], NEW_ROWS[1], NEW_ROWS[0]])
        {
            let (size, _) = heading(size, None);
            let mut m = Model::new();
            let b = Box3::from_size(size).expect("box");
            build(b, Coat::Tan.colour(), &mut Budget(Animal::FLOOR), &mut m);
            // Unstretched, so a missing head or leg is not filled out to the box.
            let mesh = m.finish_with(size, FitMode::Exact);
            let corners: Vec<_> = mesh.triangles.iter().flat_map(|(c, _)| c.iter()).collect();
            assert!(corners.iter().any(|p| p[2] > 0.35 * size[2]), "{row}: head");
            let mut feet = [false; 4];
            for p in corners.iter().filter(|p| p[1] < 0.06 * size[1]) {
                feet[usize::from(p[0] > 0.0) * 2 + usize::from(p[2] > 0.0)] = true;
            }
            assert_eq!(feet, [true; 4], "{row}: feet");
        }
    }
}
