//! The hill recipe (#3456): hills with climbing roads, small slopes, dark mounds, golf holes and a
//! park square, built in the box's own orientation.
//!
//! Plan points are `[p, q]` shares of a box: `p` runs left to right on a sheet's top view and `q`
//! bottom to top, so `x = 1 - p` and `z = q`.

mod golf;
mod mound;
mod park;
mod road_hill;
mod slopes;

use serde::Deserialize;

use crate::model::FitMode;
use crate::prelude::*;

/// The share of its true size a metre-sized detail keeps in `b`, 1 in a box at least
/// `design` wide and long.
fn fit_scale(b: Box3, design: [f32; 2]) -> f32 {
    let [wide, long] = design;
    (b.width() / wide).min(b.length() / long).min(1.0)
}

/// The hill recipe.
#[derive(Clone, Copy, Debug)]
pub struct Hill;

/// Which hill a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Half a flat-topped hill with a road climbing its flank.
    HalfPeak,
    /// A peak with a shoulder and a road on one side.
    Peak,
    /// A hill pointed at one end, high at the other, with a road along one side.
    Wedge,
    /// A small slope falling from one high corner.
    Corner,
    /// A flat green top with a broken rock face along its diagonal.
    Bluff,
    /// An upright triangle of green, a thin closed wall.
    Face,
    /// A low eight-sided dome of dark rock, about 16 × 2 × 16 m.
    Mound,
    /// A square of park: grass banks with trees, a round play circle and a paved rim.
    ParkKnoll,
    /// A golf hole laid over a low mound.
    GolfMound,
}

/// What covers the hill.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Cover {
    /// Olive rough grass.
    Olive,
    /// Dark olive-brown rock.
    Brown,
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
    /// A dugout with its doorway, vent and sandbags.
    Dugout,
    /// A small pond.
    Water,
    /// Trees.
    Trees,
}

/// Which golf hole a `golf_mound` row lays out.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// A long strip with its green on a mound at one end.
    #[default]
    Tee,
    /// A ridged strip with a two-lobed bunker and a pond.
    Ridge,
    /// A berm with a sand strip behind it.
    Berm,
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
    /// Draw a wedge's other layout, with the road on the far side.
    #[serde(default)]
    pub mirror: bool,
    /// Which golf hole to lay out.
    #[serde(default)]
    pub layout: Layout,
}

impl Recipe for Hill {
    const NAME: &'static str = "hill";
    const FLOOR: u32 = 280;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::HalfPeak => road_hill::draw(site, bounds, &road_hill::HALF_PEAK, &mut budget, m),
            Kind::Peak => road_hill::draw(site, bounds, &road_hill::PEAK, &mut budget, m),
            Kind::Wedge if p.mirror => {
                road_hill::draw(site, bounds, &road_hill::WEDGE_FAR, &mut budget, m);
            }
            Kind::Wedge => road_hill::draw(site, bounds, &road_hill::WEDGE, &mut budget, m),
            Kind::Corner => slopes::corner(site, bounds, &mut budget, m),
            Kind::Bluff => slopes::bluff(site, bounds, &mut budget, m),
            Kind::Face => slopes::face(bounds, &mut budget, m),
            Kind::GolfMound => golf::draw(bounds, p.layout, &mut budget, m),
            Kind::ParkKnoll => park::draw(site, bounds, &mut budget, m),
            Kind::Mound => mound::draw(
                site,
                bounds,
                p.features.contains(&Feature::Dugout),
                &mut budget,
                m,
            ),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let (cover, features): (Cover, &[Feature]) = match p.kind {
            Kind::HalfPeak | Kind::Peak | Kind::Wedge => (Cover::Olive, &[Feature::Road]),
            Kind::Corner => (Cover::Olive, &[]),
            Kind::Bluff | Kind::Face => (Cover::Fairway, &[]),
            Kind::GolfMound if p.layout == Layout::Ridge => {
                (Cover::Fairway, &[Feature::Bunker, Feature::Water])
            }
            Kind::GolfMound => (Cover::Fairway, &[Feature::Bunker, Feature::Flag]),
            Kind::ParkKnoll => (Cover::Fairway, &[Feature::Trees]),
            Kind::Mound if p.features.is_empty() => (Cover::Brown, &[]),
            Kind::Mound => (Cover::Brown, &[Feature::Dugout]),
        };
        if p.cover != cover {
            return Err(RecipeError::invalid("this kind does not take this cover"));
        }
        if p.features != features {
            return Err(RecipeError::invalid(
                "this kind draws exactly its own features, in order",
            ));
        }
        if p.layout != Layout::Tee && p.kind != Kind::GolfMound {
            return Err(RecipeError::invalid("only a golf mound takes a layout"));
        }
        if p.mirror && p.kind != Kind::Wedge {
            return Err(RecipeError::invalid("only a wedge can be mirrored"));
        }
        Ok(())
    }
}

/// A level frame whose `(s, t)` are `b`'s plan shares `[p, q]` (`p` runs toward `-x`).
fn plan_frame(b: Box3) -> FaceFrame {
    let at = |p: f32, q: f32| b.point_at([1.0 - p, 0.5, q]);
    let o = at(0.0, 0.0);
    let [ox, oy, oz] = o;
    let edge = |[x, y, z]: [f32; 3]| [x - ox, y - oy, z - oz];
    FaceFrame {
        o,
        u: edge(at(1.0, 0.0)),
        v: edge(at(0.0, 1.0)),
    }
}

/// Paints the convex plan-share `ring` as a decal on the upward faces of `m` under it.
/// Draws nothing in a box too tall for its ground to lie within 60° of level.
fn mark(b: Box3, ring: &[[f32; 2]], colour: Colour, budget: &mut Budget, m: &mut Model) {
    if b.height() > 0.75 * b.width().min(b.length()) {
        return;
    }
    m.try_decal(budget, &plan_frame(b), b.height().max(1.0), ring, colour);
}

/// An octagon about `[p, q]` with plan-share radii `[rp, rq]`, turned `turn` radians.
fn octagon([p, q]: [f32; 2], [rp, rq]: [f32; 2], turn: f32) -> [[f32; 2]; 8] {
    std::array::from_fn(|k| {
        let (sin, cos) = (std::f32::consts::TAU * k as f32 / 8.0 + turn).sin_cos();
        [p + rp * cos, q + rq * sin]
    })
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

    #[test]
    fn road_hills_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case(
                "peak",
                r#"{ kind = "peak", cover = "olive", features = ["road"] }"#,
            ),
            recipe_case(
                "wedge",
                r#"{ kind = "wedge", cover = "olive", features = ["road"] }"#,
            ),
            recipe_case(
                "far wedge",
                r#"{ kind = "wedge", cover = "olive", features = ["road"], mirror = true }"#,
            ),
        ];
        check_recipe::<Hill>(&cases, &[(23, 1), (20, 1), (9, 1)], opts());
    }

    #[test]
    fn other_golf_holes_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case(
                "ridge",
                r#"{ kind = "golf_mound", layout = "ridge", cover = "fairway", features = ["bunker", "water"] }"#,
            ),
            recipe_case(
                "berm",
                r#"{ kind = "golf_mound", layout = "berm", cover = "fairway", features = ["bunker", "flag"] }"#,
            ),
        ];
        check_recipe::<Hill>(&cases, &[(12, 0), (31, 0), (34, 0)], opts());
    }

    #[test]
    fn the_park_fills_its_box_from_the_floor_up() {
        let cases = [recipe_case(
            "park",
            r#"{ kind = "park_knoll", cover = "fairway", features = ["trees"] }"#,
        )];
        // Its grass grid does not fit under the floor, so its own row budget is the least tried.
        check_recipe::<Hill>(&cases, &[(224, 0)], opts());
    }

    #[test]
    fn mounds_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case(
                "dugout",
                r#"{ kind = "mound", cover = "brown", features = ["dugout"] }"#,
            ),
            recipe_case("plain", r#"{ kind = "mound", cover = "brown" }"#),
        ];
        check_recipe::<Hill>(&cases, &[(54, 2), (9, 2)], opts());
    }

    #[test]
    fn plain_pieces_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case("corner", r#"{ kind = "corner", cover = "olive" }"#),
            recipe_case("bluff", r#"{ kind = "bluff", cover = "fairway" }"#),
            recipe_case("face", r#"{ kind = "face", cover = "fairway" }"#),
        ];
        check_recipe::<Hill>(&cases, &[(21, 1), (1, 2), (2, 1)], opts());
    }
}
