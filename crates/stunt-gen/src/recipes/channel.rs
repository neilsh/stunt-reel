//! The grassy ditch (#2576): two banks sloping down to a channel, with its authored
//! proportions and colours.

use serde::Deserialize;

use crate::parts::roof::Roof;
use crate::prelude::*;
use crate::recipes::building::{
    BuildingParams, MASSES, MASSES_FLOOR, Mass, build_masses, check_up_to,
};

/// The grass down the middle of a ditch.
const DITCH_GRASS: Colour = Colour::hex(0x7c_9670);

/// The channel recipe.
#[derive(Clone, Copy, Debug)]
pub struct Channel;

/// Which channel a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A brown ditch with a grassy channel down the middle.
    Ditch,
}

/// What a channel row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which channel it is.
    pub kind: Kind,
}

impl Recipe for Channel {
    const NAME: &'static str = "channel";
    const FIT: FitMode = FitMode::Exact;
    const FLOOR: u32 = MASSES_FLOOR;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        build_masses(&design(p.kind), site, m);
        m.ground(GroundKind::Grass, |c| c == DITCH_GRASS.0);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        check_up_to(&design(p.kind), MASSES).map_err(RecipeError::from)
    }
}

/// The design of `kind`: two shed-roofed banks sloping down to a low floor mass.
fn design(kind: Kind) -> BuildingParams {
    let (brown, grass) = match kind {
        Kind::Ditch => (Colour::hex(0x8c_5c3c), DITCH_GRASS),
    };
    let bank = |rect: [f32; 4], low: Side| Mass {
        rect,
        h: 1.0,
        roof: Roof::Shed,
        low: Some(low),
        pitch: Some(0.95),
        ..Mass::default()
    };
    let floor = Mass {
        rect: [0.4, 0.0, 0.6, 1.0],
        h: 0.05,
        wall: Some(grass),
        roof_colour: Some(grass),
        ..Mass::default()
    };
    let masses = vec![
        bank([0.0, 0.0, 0.4, 1.0], Side::E),
        bank([0.6, 0.0, 1.0, 1.0], Side::W),
        floor,
    ];
    BuildingParams::authored(brown, Side::S, masses).with_roof_colour(brown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    #[test]
    fn the_ditch_fills_its_box_within_its_budget() {
        check_recipe::<Channel>(
            &[recipe_case("ditch", r#"{ kind = "ditch" }"#)],
            &[(12, 0), (100, 2000)],
            CheckOpts {
                fit: Channel::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_ditch_design_validates_under_the_masses_cap() {
        check_up_to(&design(Kind::Ditch), MASSES).unwrap_or_else(|e| panic!("{e}"));
    }
}
