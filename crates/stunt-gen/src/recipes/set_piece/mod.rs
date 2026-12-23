//! Film-set pieces (#2869): two movie cameras, a gallows, a concrete block and a prickly pear.
//!
//! Each kind builds in the final box orientation and is stretched to its box.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::SideShading;

mod block;
mod camera;
mod gallows;
mod pear;

/// The set-piece recipe.
#[derive(Clone, Copy, Debug)]
pub struct SetPiece;

/// Which set piece a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A film camera with a twin-reel magazine and a hooded lens.
    MovieCamera,
    /// A film camera with a twin-reel magazine and two lenses, one above the other.
    MovieCameraTwin,
    /// A hanging platform with a trapdoor, two uprights, a crossbar and a noose.
    Gallows,
    /// A plain grey cube with chamfered edges.
    Block,
    /// A clump of prickly-pear pads with fruit and spines.
    PricklyPear,
}

/// What a set-piece row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which piece it is.
    pub kind: Kind,
}

impl Recipe for SetPiece {
    const NAME: &'static str = "set_piece";
    const FLOOR: u32 = 160;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::MovieCamera => camera::build(bounds, &mut budget, m, camera::Front::Hood),
            Kind::MovieCameraTwin => camera::build(bounds, &mut budget, m, camera::Front::Twin),
            Kind::Gallows => gallows::build(bounds, &mut budget, m),
            Kind::Block => block::build(bounds, &mut budget, m),
            Kind::PricklyPear => pear::build(&mut budget, m),
        }
    }
}

/// Adds `solid` in `colour` and `look` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour, look: Look) {
    let mut child = Model::new();
    child.add(solid, colour, look);
    m.try_add(budget, child);
}

/// The closed flat-sided loft through `rings`; empty when it cannot be built.
fn lofted(rings: &[Vec<[f32; 3]>]) -> Solid {
    Solid::loft(rings, Caps::Both, SideShading::Faceted).unwrap_or_default()
}

/// The closed box from the shares `lo` to the shares `hi` of `b`.
fn block_of(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    Box3::try_new(b.point_at(lo), b.point_at(hi)).map_or_else(|_| Solid::default(), Solid::box_)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    const ROWS: [(&str, &str); 5] = [
        ("movie_camera", r#"{ kind = "movie_camera" }"#),
        ("movie_camera_twin", r#"{ kind = "movie_camera_twin" }"#),
        ("gallows", r#"{ kind = "gallows" }"#),
        ("block", r#"{ kind = "block" }"#),
        ("prickly_pear", r#"{ kind = "prickly_pear" }"#),
    ];
    const SIZE: [f32; 3] = [1.0, 2.0, 3.0];

    fn built(row: &str, budget: u32) -> OpenModelMesh {
        let doc: toml::Value = toml::from_str(&format!("p = {row}")).expect("TOML row");
        let row = doc.get("p").cloned().expect("row value");
        let site = Site {
            size: SIZE,
            seed: 0,
            budget,
        };
        build_row(SetPiece::NAME, row, &site).expect("set piece builds")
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
        check_recipe::<SetPiece>(
            &ROWS.map(|(label, row)| recipe_case(label, row)),
            &[(120, 0), (143, 0), (94, 0), (14, 0), (80, 0)],
            CheckOpts {
                fit: SetPiece::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn both_cameras_point_their_lenses_at_plus_z() {
        for (label, row) in &ROWS[..2] {
            let mesh = built(row, SetPiece::FLOOR);
            let glass = corners_with(&mesh, camera::LENS);
            assert!(!glass.is_empty(), "{label}: a lens at the floor budget");
            assert!(glass.iter().all(|p| p[2] > 0.3 * SIZE[2]), "{label}");
        }
    }

    #[test]
    fn the_floor_budget_keeps_the_gallows_deck_crossbar_and_rope() {
        let mesh = built(ROWS[2].1, SetPiece::FLOOR);
        assert!(!corners_with(&mesh, gallows::DECK).is_empty(), "deck");
        let rope = corners_with(&mesh, gallows::ROPE);
        assert!(!rope.is_empty(), "rope");
        assert!(rope.iter().all(|p| p[1] > 0.5 * SIZE[1]), "over the deck");
    }
}
