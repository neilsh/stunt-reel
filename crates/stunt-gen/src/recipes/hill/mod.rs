//! The hill recipe (#3456): half hills beside a climbing road and golf mounds, built in the box's
//! own orientation.
//!
//! Plan points are `[p, q]` shares of a box: `p` runs left to right on a sheet's top view and `q`
//! bottom to top, so `x = 1 - p` and `z = q`.

mod golf;
mod half_peak;

use serde::Deserialize;

use crate::prelude::*;

/// The hill recipe.
#[derive(Clone, Copy, Debug)]
pub struct Hill;

/// Which hill a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Half a flat-topped hill with a road climbing its flank.
    HalfPeak,
    /// A golf hole laid over a low mound.
    GolfMound,
}

/// What covers the hill.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Cover {
    /// Olive rough grass.
    Olive,
    /// Mown golf grass.
    Fairway,
}

/// A feature a hill may carry.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// The road up the flank.
    Road,
    /// A sand bunker.
    Bunker,
    /// A cup and flag.
    Flag,
}

/// What a hill row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which hill it is.
    pub kind: Kind,
    /// What covers it.
    pub cover: Cover,
    /// Features it carries.
    #[serde(default)]
    pub features: Vec<Feature>,
}

impl Recipe for Hill {
    const NAME: &'static str = "hill";
    const FLOOR: u32 = 200;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::HalfPeak => half_peak::draw(site, bounds, &mut budget, m),
            Kind::GolfMound => golf::draw(bounds, &mut budget, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let (cover, features): (Cover, &[Feature]) = match p.kind {
            Kind::HalfPeak => (Cover::Olive, &[Feature::Road]),
            Kind::GolfMound => (Cover::Fairway, &[Feature::Bunker, Feature::Flag]),
        };
        if p.cover != cover {
            return Err(RecipeError::invalid("this kind does not take this cover"));
        }
        if p.features != features {
            return Err(RecipeError::invalid(
                "this kind draws exactly its own features, in order",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    fn opts() -> CheckOpts {
        CheckOpts {
            fit: Hill::FIT,
            closed_solids: false,
            allow_empty: false,
        }
    }

    #[test]
    fn half_peak_fills_its_box_within_its_budget() {
        let cases = [recipe_case(
            "half_peak",
            r#"{ kind = "half_peak", cover = "olive", features = ["road"] }"#,
        )];
        check_recipe::<Hill>(&cases, &[(9, 1)], opts());
    }

    #[test]
    fn golf_mound_fills_its_box_within_its_budget() {
        let cases = [recipe_case(
            "golf_mound",
            r#"{ kind = "golf_mound", cover = "fairway", features = ["bunker", "flag"] }"#,
        )];
        check_recipe::<Hill>(&cases, &[(47, 0)], opts());
    }
}
