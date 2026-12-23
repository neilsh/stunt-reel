//! Flying creatures (#2869): a raptor and a pterosaur.
//!
//! Each kind builds in the final box orientation in box shares, head at `+z`, feet on the floor.
//! The wings are still: the game's word `0x1A` swings `FLYDUCK`'s legs, not its wings
//! (`research/playone-exe/angle-bank.md` § 5.1), and a film may hold it at a right angle
//! (§ 2, `INTRO`).

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::SideShading;

mod pterosaur;
mod raptor;

/// The flyer recipe.
#[derive(Clone, Copy, Debug)]
pub struct Flyer;

/// Which creature a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A soaring brown eagle with splayed primaries and a fanned tail.
    Raptor,
    /// A crested reptile on angular membrane wings.
    Pterosaur,
}

/// What a flyer row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which creature it is.
    pub kind: Kind,
}

impl Recipe for Flyer {
    const NAME: &'static str = "flyer";
    const FLOOR: u32 = 400;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Raptor => raptor::build(bounds, &mut budget, m),
            Kind::Pterosaur => pterosaur::build(bounds, &mut budget, m),
        }
    }
}

/// Adds `solid` in `colour` and `look` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour, look: Look) {
    let mut child = Model::new();
    child.add(solid, colour, look);
    m.try_add(budget, child);
}

/// The closed loft through four-cornered `stations` of `[x, y, z, u, v]` shares: each a
/// rectangle about its centre, `u` and `v` its half sizes on the two axes other than `run`, in
/// axis order.
fn spar(b: Box3, run: Axis, stations: &[[f32; 5]]) -> Solid {
    let rings: Vec<_> = stations
        .iter()
        .map(|&[x, y, z, u, v]| {
            [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
                .iter()
                .map(|&[su, sv]: &[f32; 2]| {
                    let (du, dv) = (su * u, sv * v);
                    b.point_at(match run {
                        Axis::X => [x, y + du, z + dv],
                        Axis::Y => [x + du, y, z + dv],
                        Axis::Z => [x + du, y + dv, z],
                    })
                })
                .collect()
        })
        .collect();
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default()
}

/// The closed thin wing through `stations` of `[x, y, leading z, trailing z, half thickness]`
/// shares, mirrored across the box's middle when `right`.
fn blade(b: Box3, right: bool, stations: &[[f32; 5]]) -> Solid {
    let rings: Vec<_> = stations
        .iter()
        .map(|&[x, y, lead, trail, half]| {
            let x = if right { 1.0 - x } else { x };
            let mid = trail + 0.6 * (lead - trail);
            [[y, lead], [y + half, mid], [y, trail], [y - half, mid]]
                .iter()
                .map(|&[y, z]| b.point_at([x, y, z]))
                .collect()
        })
        .collect();
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default()
}

/// Adds the two wings `wing` builds (`false` the `-x` one), when `budget` can pay for both.
fn wings(budget: &mut Budget, m: &mut Model, wing: impl Fn(bool) -> Model) {
    let mut both = wing(false);
    both.push(wing(true));
    m.try_add(budget, both);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    const RAPTOR_ROW: &str = r#"{ kind = "raptor" }"#;
    const PTEROSAUR_ROW: &str = r#"{ kind = "pterosaur" }"#;
    const SIZE: [f32; 3] = [2.0, 0.3, 0.8];

    fn built(row: &str, budget: u32) -> OpenModelMesh {
        let doc: toml::Value = toml::from_str(&format!("p = {row}")).expect("TOML row");
        let row = doc.get("p").cloned().expect("row value");
        let site = Site {
            size: SIZE,
            seed: 0,
            budget,
        };
        build_row(Flyer::NAME, row, &site).expect("flyer builds")
    }

    #[test]
    fn rows_stay_in_their_boxes_with_closed_solids() {
        check_recipe::<Flyer>(
            &[
                recipe_case("raptor", RAPTOR_ROW),
                recipe_case("pterosaur", PTEROSAUR_ROW),
            ],
            &[(67, 0), (90, 0)],
            CheckOpts {
                fit: Flyer::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// A wing turned by the game's `0x1A` word would stand upright where a film holds it at a
    /// right angle.
    #[test]
    fn the_wings_are_still_and_span_the_box() {
        for row in [RAPTOR_ROW, PTEROSAUR_ROW] {
            let mesh = built(row, Flyer::FLOOR);
            assert!(mesh.joints.is_empty(), "{row}: {:?}", mesh.joints);
            for side in [-1.0f32, 1.0] {
                let tip = mesh
                    .triangles
                    .iter()
                    .flat_map(|(corners, _)| corners.iter())
                    .fold(0.0f32, |far, p| far.max(p[0] * side));
                assert!((tip - SIZE[0] / 2.0).abs() < 1e-4, "{row}: tip at {tip}");
            }
        }
    }
}
