//! Landmarks (#2802): one kind per real place.
//!
//! Each kind builds in the box's own orientation from closed solids placed by shares of the box.

mod figures;
mod islands;

use serde::Deserialize;

use crate::prelude::*;

/// The landmark recipe.
#[derive(Clone, Copy, Debug)]
pub struct Landmark;

/// Which landmark a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The Bulldog Cafe: a takeout café that opened in 1928 at 1153 West Washington Boulevard, Los
    /// Angeles, built as a seated bulldog (programmatic architecture), with a pipe in its jaws.
    /// The shape follows the replica now at the Idle Hour café, North Hollywood (Wikimedia Commons
    /// `Idle bulldog.jpg`): an arched glazed doorway in the chest between splayed paws, dark brow
    /// patches and drooping jowls, rose ears, and the pipe at the jaw.
    /// The proportions fitted to the box, the colours and the lack of lettering are our choice.
    BulldogCafe,
    /// Devils Tower, the laccolith in Wyoming: a flat-topped mass of fluted near-vertical
    /// columns that tapers a little toward the top, on a skirt of fallen boulders.
    DevilsTower,
    /// A moai, one of the Easter Island statues: a tall head of volcanic tuff with a heavy brow, a
    /// long nose, thin lips and a jutting chin on a torso block, arms bent to the belly.
    Moai,
    /// Alcatraz, the island prison in San Francisco Bay: a long steep-cliffed rock carrying the
    /// cell house along its crest, the lighthouse on the south summit and the dock and outbuildings.
    Alcatraz,
}

/// A feature some landmark kinds add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Alcatraz seen from afar: the rock, the cell house and the lighthouse only.
    Far,
}

/// What a landmark row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which landmark it is.
    pub kind: Kind,
    /// The extra features its kind draws.
    #[serde(default)]
    pub features: Vec<Feature>,
}

impl Recipe for Landmark {
    const NAME: &'static str = "landmark";
    const FLOOR: u32 = 200;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::BulldogCafe => figures::bulldog_cafe(bounds, &mut budget, m),
            Kind::DevilsTower => figures::devils_tower(bounds, &mut budget, m),
            Kind::Moai => figures::moai(bounds, &mut budget, m),
            Kind::Alcatraz => {
                islands::alcatraz(bounds, p.features.contains(&Feature::Far), &mut budget, m);
            }
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.features.contains(&Feature::Far) && p.kind != Kind::Alcatraz {
            return Err(RecipeError::invalid("far is only for Alcatraz"));
        }
        Ok(())
    }
}

/// The box spanning the shares `lo`..`hi` of `b` when it has volume.
pub(super) fn part(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Option<Box3> {
    let piece = Box3::try_new(b.point_at(lo), b.point_at(hi)).ok()?;
    (piece.size().iter().all(|&extent| extent > 0.0)).then_some(piece)
}

/// Adds `solid` in `colour`, flat-shaded, to `m` when `budget` can pay for it.
pub(super) fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    let mut child = Model::new();
    child.add(solid, colour, Look::Flat);
    m.try_add(budget, child);
}

/// Adds a closed box over the shares `lo` to `hi` of `b` when `budget` can pay for it.
pub(super) fn add_box(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    if let Some(piece) = part(b, lo, hi) {
        add(m, budget, Solid::box_(piece), colour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case, toml_row};

    const PARAMS: &str = r#"{ kind = "bulldog_cafe" }"#;
    const TOWER: &str = r#"{ kind = "devils_tower" }"#;
    const MOAI: &str = r#"{ kind = "moai" }"#;
    const ALCATRAZ: &str = r#"{ kind = "alcatraz" }"#;
    const FAR: &str = r#"{ kind = "alcatraz", features = ["far"] }"#;
    const ALCATRAZ_SIZE: [f32; 3] = [43.3, 16.87, 88.7];
    const SIZE: [f32; 3] = [3.9, 4.88, 7.81];
    const TOWER_SIZE: [f32; 3] = [96.7, 93.8, 85.9];
    const MOAI_SIZE: [f32; 3] = [0.22, 1.22, 0.44];

    #[test]
    fn landmark_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("bulldog_cafe", PARAMS),
            recipe_case("devils_tower", TOWER),
            recipe_case("moai", MOAI),
            recipe_case("alcatraz", ALCATRAZ),
            recipe_case("alcatraz_far", FAR),
            recipe_case("alcatraz_far_thin", FAR),
        ];
        check_recipe::<Landmark>(
            &cases,
            &[(182, 0), (56, 0), (44, 0), (274, 1), (89, 0), (36, 0)],
            CheckOpts {
                fit: Landmark::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The mesh of the bulldog café row in the `SIZE` box at seed 1 and a full budget.
    fn mesh() -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 1,
            budget: 2000,
        };
        build_row("landmark", toml_row(PARAMS), &site).unwrap()
    }

    #[test]
    fn the_bulldog_faces_plus_z() {
        let mesh = mesh();
        let head: Vec<f32> = mesh
            .triangles
            .iter()
            .map(|(corners, _)| {
                let centroid = [0, 1, 2]
                    .map(|axis| corners.iter().map(|corner| corner[axis]).sum::<f32>() / 3.0);
                (centroid[1], centroid[2])
            })
            .filter(|(y, _)| *y > 0.6 * SIZE[1])
            .map(|(_, z)| z)
            .collect();
        #[expect(clippy::cast_precision_loss, reason = "a few hundred triangles")]
        let mean = head.iter().sum::<f32>() / head.len() as f32;
        // The mesh is centred on `z = 0`: a head toward `+z` sits a quarter length ahead.
        assert!(
            mean >= 0.25 * SIZE[2],
            "head triangles average z {mean} in a {SIZE:?} box"
        );
    }

    #[test]
    fn the_bulldog_has_a_pipe_in_its_jaw() {
        let mesh = mesh();
        let face = SIZE[2] / 2.0;
        let found =
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((corners, _), colours)| {
                    colours.iter().all(|colour| *colour == swatch::WOOD.0)
                        && corners.iter().any(|corner| {
                            (corner[2] - face).abs() <= 1e-3
                                && (0.55 * SIZE[1]..=0.80 * SIZE[1]).contains(&corner[1])
                        })
                });
        assert!(
            found,
            "no wood corner on the +z face in the jaw's height band"
        );
    }

    #[test]
    fn the_bulldog_has_an_arched_door_in_its_chest() {
        let mesh = mesh();
        let top = 0.4 * SIZE[1];
        let found =
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((corners, _), colours)| {
                    colours.iter().all(|colour| *colour == swatch::GREEN.0)
                        && corners.iter().all(|corner| corner[1] < top)
                });
        assert!(found, "no green door triangle below 0.4 of the height");
    }

    #[test]
    fn the_bulldog_has_a_service_window_in_its_chest() {
        let mesh = mesh();
        let top = 0.4 * SIZE[1];
        assert!(
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((corners, _), colours)| {
                    colours.iter().all(|colour| *colour == swatch::GLASS.0)
                        && corners.iter().all(|corner| corner[1] < top)
                }),
            "no glass triangle below 0.4 of the height"
        );
    }

    /// The widest reach from the axis of the triangles' corners whose height is in `lo..hi` of `h`.
    fn reach(mesh: &stunt_core::world::OpenModelMesh, h: f32, lo: f32, hi: f32) -> f32 {
        mesh.triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .filter(|c| (lo * h..hi * h).contains(&c[1]))
            .map(|c| c[0].hypot(c[2]))
            .fold(0.0, f32::max)
    }

    #[test]
    fn devils_tower_tapers_and_stands_on_a_wider_skirt() {
        let site = Site {
            size: TOWER_SIZE,
            seed: 1,
            budget: 560,
        };
        let mesh = build_row("landmark", toml_row(TOWER), &site).unwrap();
        let h = TOWER_SIZE[1];
        let foot = reach(&mesh, h, 0.0, 0.05);
        let top = reach(&mesh, h, 0.95, 1.01);
        assert!(top < 0.7 * foot, "top {top} against foot {foot}");
        let waist = reach(&mesh, h, 0.45, 0.55);
        assert!(waist < 0.9 * foot, "waist {waist} against foot {foot}");
    }

    #[test]
    fn the_moai_nose_juts_from_the_middle_of_its_face() {
        let site = Site {
            size: MOAI_SIZE,
            seed: 1,
            budget: 440,
        };
        let mesh = build_row("landmark", toml_row(MOAI), &site).unwrap();
        let h = MOAI_SIZE[1];
        let tip = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .max_by(|a, b| a[2].total_cmp(&b[2]))
            .unwrap();
        assert!(
            (0.5 * h..0.7 * h).contains(&tip[1]),
            "front-most corner at height {} of {h}",
            tip[1]
        );
    }

    /// The mesh of an Alcatraz row in the `ALCATRAZ_SIZE` box at seed 1 and `budget`.
    fn alcatraz(row: &str, budget: u32) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: ALCATRAZ_SIZE,
            seed: 1,
            budget,
        };
        build_row("landmark", toml_row(row), &site).unwrap()
    }

    #[test]
    fn the_alcatraz_lighthouse_is_the_highest_point_at_the_south_end() {
        let mesh = alcatraz(ALCATRAZ, 2000);
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        // Centred on the box, the light stands at the `+z` end.
        assert!(
            top[2] > 0.1 * ALCATRAZ_SIZE[2],
            "highest point z {}",
            top[2]
        );
    }

    #[test]
    fn alcatraz_far_has_no_outbuildings() {
        let full = alcatraz(ALCATRAZ, 2000);
        let far = alcatraz(FAR, 2000);
        assert!(far.triangles.len() < full.triangles.len() / 2);
        let brown = |mesh: &stunt_core::world::OpenModelMesh| {
            mesh.corner_colours
                .iter()
                .any(|colours| colours.iter().all(|c| *c == swatch::ROOF_WOOD.0))
        };
        assert!(brown(&full), "the full island has no water tower");
        assert!(!brown(&far), "the far island draws the water tower");
    }
}
