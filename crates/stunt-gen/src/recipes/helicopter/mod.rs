//! Helicopters (#2869): the Black Hawk.
//!
//! Each kind builds in the final box orientation in exact box metres, nose at `+z` and tail
//! rotor on the `-x` side. Both rotors are joints on the propeller word, so a film turns them;
//! the main rotor is a `+` so its blade tips fill the box's width and front.

use serde::Deserialize;

use crate::prelude::*;

mod black_hawk;
mod parts;

/// The helicopter recipe.
#[derive(Clone, Copy, Debug)]
pub struct Helicopter;

/// Which helicopter a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A dark twin-engine transport with red blade tips and a wheeled undercarriage.
    BlackHawk,
}

/// What a helicopter row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which helicopter it is.
    pub kind: Kind,
}

impl Recipe for Helicopter {
    const NAME: &'static str = "helicopter";
    const FLOOR: u32 = 760;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::BlackHawk => black_hawk::build(bounds, &mut budget, m),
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
    use stunt_core::world::{OpenModelMesh, PROPELLER_OPERAND};

    const BLACK_HAWK_ROW: &str = r#"{ kind = "black_hawk" }"#;
    const SIZE: [f32; 3] = [8.8, 2.7, 12.7];

    fn built(budget: u32) -> OpenModelMesh {
        let doc: toml::Value = toml::from_str(&format!("p = {BLACK_HAWK_ROW}")).expect("TOML row");
        let row = doc.get("p").cloned().expect("row value");
        let site = Site {
            size: SIZE,
            seed: 0,
            budget,
        };
        build_row(Helicopter::NAME, row, &site).expect("black hawk builds")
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
        check_recipe::<Helicopter>(
            &[recipe_case("black-hawk", BLACK_HAWK_ROW)],
            &[(891, 0)],
            CheckOpts {
                fit: Helicopter::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_glass_leads_and_the_tail_rotor_trails_on_minus_x() {
        let mesh = built(2000);
        let glass = corners_with(&mesh, parts::GLASS);
        assert!(!glass.is_empty(), "glass corners");
        assert!(glass.iter().all(|p| p[2] > 0.0), "glass in the +z half");
        let red = corners_with(&mesh, parts::TIP);
        for (label, hit) in [
            ("+x", red.iter().any(|p| p[0] > 0.45 * SIZE[0])),
            ("-x", red.iter().any(|p| p[0] < -0.45 * SIZE[0])),
            ("+z", red.iter().any(|p| p[2] > 0.45 * SIZE[2])),
        ] {
            assert!(hit, "a red main blade tip at {label}");
        }
        let tail = corners_with(&mesh, parts::BLADE)
            .into_iter()
            .filter(|p| p[2] < -0.4 * SIZE[2])
            .collect::<Vec<_>>();
        assert!(!tail.is_empty(), "tail rotor blades");
        assert!(tail.iter().all(|p| p[0] < 0.0), "tail rotor on -x");
    }

    #[test]
    fn both_rotors_turn_on_the_propeller_word() {
        let mesh = built(2000);
        let [main, tail] = mesh.joints.as_slice() else {
            panic!("two rotors, got {:?}", mesh.joints);
        };
        assert_eq!(main.axis, [0.0, -1.0, 0.0]);
        assert_eq!(tail.axis, [1.0, 0.0, 0.0]);
        assert!(main.pivot[1] > tail.pivot[1], "the main rotor sits on top");
        assert!(
            main.pivot[2] > tail.pivot[2],
            "the tail rotor is at the back"
        );
        for joint in [main, tail] {
            assert_eq!(joint.operand, PROPELLER_OPERAND);
            assert!(!joint.triangles.is_empty(), "{joint:?}");
        }
    }

    #[test]
    fn the_floor_budget_keeps_rotors_glass_and_wheels() {
        let mesh = built(Helicopter::FLOOR);
        for (label, colour) in [
            ("blades", parts::BLADE),
            ("tips", parts::TIP),
            ("glass", parts::GLASS),
            ("wheels", swatch::TYRE),
        ] {
            assert!(!corners_with(&mesh, colour).is_empty(), "{label}");
        }
    }
}
