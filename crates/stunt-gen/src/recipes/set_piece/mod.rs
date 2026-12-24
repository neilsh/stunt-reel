//! Film-set and yard pieces (#2869, #3460): movie cameras, a gallows, a concrete block, a prickly
//! pear, a boombox and a mailbox.
//!
//! Each kind builds in the final box orientation and is stretched to its box.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::SideShading;

mod block;
mod boombox;
mod camera;
mod gallows;
mod mailbox;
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
    /// A portable stereo with two round speakers, a cassette deck and a carry handle.
    Boombox,
    /// A mailbox with an arched roof and a raised flag, on a post.
    Mailbox,
}

/// A mailbox's paint.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Blue with a metal door.
    #[default]
    Blue,
}

/// What a set-piece row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which piece it is.
    pub kind: Kind,
    /// A mailbox's paint; blue when not named.
    #[serde(default)]
    pub style: Option<Style>,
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
            Kind::Boombox => boombox::build(bounds, &mut budget, m),
            Kind::Mailbox => mailbox::build(bounds, p.style.unwrap_or_default(), &mut budget, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.style.is_some() && p.kind != Kind::Mailbox {
            return Err(RecipeError::invalid("style is only for a mailbox"));
        }
        Ok(())
    }
}

/// The closed flat-sided loft through `rings`; empty when it cannot be built.
fn lofted(rings: &[Vec<[f32; 3]>]) -> Solid {
    Solid::loft(rings, Caps::Both, SideShading::Faceted).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, corners_in, recipe_case, row_mesh};
    use stunt_core::world::OpenModelMesh;

    const ROWS: [(&str, &str); 7] = [
        ("movie_camera", r#"{ kind = "movie_camera" }"#),
        ("movie_camera_twin", r#"{ kind = "movie_camera_twin" }"#),
        ("gallows", r#"{ kind = "gallows" }"#),
        ("block", r#"{ kind = "block" }"#),
        ("prickly_pear", r#"{ kind = "prickly_pear" }"#),
        ("boombox", r#"{ kind = "boombox" }"#),
        ("mailbox", r#"{ kind = "mailbox" }"#),
    ];
    const SIZE: [f32; 3] = [1.0, 2.0, 3.0];

    fn built(row: &str, budget: u32) -> OpenModelMesh {
        row_mesh::<SetPiece>(row, SIZE, 0, budget)
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_solids() {
        check_recipe::<SetPiece>(
            &ROWS.map(|(label, row)| recipe_case(label, row)),
            &[
                (120, 0),
                (143, 0),
                (94, 0),
                (14, 0),
                (80, 0),
                (66, 0),
                (86, 0),
            ],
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
            let glass = corners_in(&mesh, camera::LENS);
            assert!(!glass.is_empty(), "{label}: a lens at the floor budget");
            assert!(glass.iter().all(|p| p[2] > 0.3 * SIZE[2]), "{label}");
        }
    }

    #[test]
    fn the_floor_budget_keeps_the_gallows_deck_crossbar_and_rope() {
        let mesh = built(ROWS[2].1, SetPiece::FLOOR);
        assert!(!corners_in(&mesh, gallows::DECK).is_empty(), "deck");
        let rope = corners_in(&mesh, gallows::ROPE);
        assert!(!rope.is_empty(), "rope");
        assert!(rope.iter().all(|p| p[1] > 0.5 * SIZE[1]), "over the deck");
    }

    #[test]
    fn the_yard_rows_draw_every_piece_at_their_own_budgets() {
        for (row, budget) in [(ROWS[5].1, 660), (ROWS[6].1, 860)] {
            let full = built(row, 100_000).triangles.len();
            assert_eq!(built(row, budget).triangles.len(), full, "{row}");
        }
    }

    #[test]
    fn a_style_is_refused_off_a_mailbox() {
        let params = Params {
            kind: Kind::Block,
            style: Some(Style::Blue),
        };
        assert!(SetPiece::check(&params).is_err());
    }
}
