//! Helicopters (#2869): the Black Hawk, a light skid scout and a twin-rotor tandem.
//!
//! Each kind builds in the final box orientation in exact box metres, nose at `+z`, and a tail
//! rotor on the `-x` side where it has one. Every rotor is a joint on the propeller word, so a
//! film turns it.

use serde::Deserialize;

use crate::prelude::*;

mod black_hawk;
mod parts;
mod scout;
mod tandem;

/// The helicopter recipe.
#[derive(Clone, Copy, Debug)]
pub struct Helicopter;

/// Which helicopter a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A dark twin-engine transport with red blade tips and a wheeled undercarriage.
    BlackHawk,
    /// A light utility helicopter with a bubble nose and skids.
    Scout,
    /// A transport with a rotor on a pylon at each end.
    Tandem,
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
            Kind::Scout => scout::build(bounds, &mut budget, m),
            Kind::Tandem => tandem::build(bounds, &mut budget, m),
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
    use stunt_core::contracts::Sheen;
    use stunt_core::world::{OpenModelMesh, PROPELLER_OPERAND};

    const BLACK_HAWK_ROW: &str = r#"{ kind = "black_hawk" }"#;
    const SCOUT_ROW: &str = r#"{ kind = "scout" }"#;
    const TANDEM_ROW: &str = r#"{ kind = "tandem" }"#;
    const SIZE: [f32; 3] = [8.8, 2.7, 12.7];

    fn built(budget: u32) -> OpenModelMesh {
        built_row(BLACK_HAWK_ROW, SIZE, budget)
    }

    fn built_row(row: &str, size: [f32; 3], budget: u32) -> OpenModelMesh {
        let doc: toml::Value = toml::from_str(&format!("p = {row}")).expect("TOML row");
        let row = doc.get("p").cloned().expect("row value");
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        build_row(Helicopter::NAME, row, &site).expect("helicopter builds")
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
            &[
                recipe_case("black-hawk", BLACK_HAWK_ROW),
                recipe_case("scout", SCOUT_ROW),
                recipe_case("tandem", TANDEM_ROW),
            ],
            &[(891, 0), (863, 0), (847, 0)],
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

    #[test]
    fn the_scout_turns_two_rotors_and_the_tandem_two_main_rotors() {
        let scout = built_row(SCOUT_ROW, [8.68, 2.28, 11.9], Helicopter::FLOOR);
        let [main, tail] = scout.joints.as_slice() else {
            panic!("two rotors, got {:?}", scout.joints);
        };
        assert_eq!(main.axis, [0.0, -1.0, 0.0]);
        assert_eq!(tail.axis, [1.0, 0.0, 0.0]);
        assert!(
            main.pivot[2] > tail.pivot[2] && tail.pivot[0] < 0.0,
            "tail on -x, aft"
        );
        let tandem = built_row(TANDEM_ROW, [2.94, 1.92, 4.0], Helicopter::FLOOR);
        let [aft, fore] = tandem.joints.as_slice() else {
            panic!("two rotors, got {:?}", tandem.joints);
        };
        assert!(aft.pivot[2] < 0.0 && fore.pivot[2] > 0.0, "one at each end");
        assert!(aft.pivot[1] > fore.pivot[1], "the aft pylon is taller");
        for joint in [main, tail, aft, fore] {
            assert_eq!(joint.operand, PROPELLER_OPERAND);
            assert!(!joint.triangles.is_empty(), "{joint:?}");
        }
        for joint in [aft, fore] {
            assert_eq!(joint.axis, [0.0, -1.0, 0.0]);
        }
    }

    #[test]
    fn the_new_kinds_lead_with_glass_and_keep_their_gear_at_the_floor() {
        for (row, size, gear) in [
            (SCOUT_ROW, [8.68, 2.28, 11.9], parts::BLADE),
            (TANDEM_ROW, [2.94, 1.92, 4.0], swatch::TYRE),
        ] {
            let mesh = built_row(row, size, Helicopter::FLOOR);
            let glass = corners_with(&mesh, parts::GLASS);
            assert!(
                glass.iter().any(|p| p[2] > 0.35 * size[2]),
                "{row}: nose glass"
            );
            assert!(
                corners_with(&mesh, gear).iter().any(|p| p[1] < 1e-3),
                "{row}: stands on its gear"
            );
        }
    }

    /// Every glass face, the flat windows too, has a sheen, and the airframe has none; the canopy is smooth.
    #[test]
    fn the_new_kinds_glass_alone_has_a_sheen_and_the_canopy_is_smooth() {
        for (row, size) in [
            (SCOUT_ROW, [8.68, 2.28, 11.9]),
            (TANDEM_ROW, [2.94, 1.92, 4.0]),
        ] {
            let mesh = built_row(row, size, 2000);
            let slots: Vec<Sheen> = mesh.materials.slots().map(|m| m.sheen).collect();
            let mut curved = false;
            for (i, (colours, normals)) in mesh
                .corner_colours
                .iter()
                .zip(&mesh.corner_normals)
                .enumerate()
            {
                let glass = colours.iter().all(|&rgb| rgb == parts::GLASS.0);
                let sheen = slots[usize::from(mesh.material_slot(i))];
                let want = if glass { Sheen::Glass } else { Sheen::Matt };
                assert_eq!(sheen, want, "{row}: triangle {i}");
                curved |= glass
                    && normals.map(|n| n.map(f32::to_bits)) != [normals[0].map(f32::to_bits); 3];
            }
            assert!(curved, "{row}: smooth canopy normals");
        }
    }

    #[test]
    fn the_tandem_portholes_lie_on_the_skin() {
        let size = [2.94, 1.92, 4.0];
        let mesh = built_row(TANDEM_ROW, size, 2000);
        // The canopy starts forward of the last window.
        let glass: Vec<_> = corners_with(&mesh, parts::GLASS)
            .into_iter()
            .filter(|p| p[2] / size[2] + 0.5 < 0.75)
            .collect();
        assert_eq!(
            glass.len(),
            6 * 2 * 4 * 3,
            "two glass sheets on each of six"
        );
        for p in glass {
            let off = p[0].abs() / size[0];
            assert!((0.16..0.176).contains(&off), "{off} of the width out");
        }
    }
}
