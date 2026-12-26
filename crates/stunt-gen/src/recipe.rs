//! Recipes: a row says what a model is (its parameters and seed); the recipe decides how
//! to build it within the prop's box and triangle budget.

use core::fmt::Display;

use serde::Deserializer;
use serde::de::DeserializeOwned;
use stunt_core::world::OpenModelMesh;

use crate::model::{FitMode, Model};
use crate::rng::Rng;
use crate::space::{Box3, BoxError, Detail};

/// Where a row's model is built: the prop's box, the row's seed and the triangle budget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// The box's width, height and length (x, y, z), in metres: width and length above zero,
    /// height above zero or zero for a flat site.
    pub size: [f32; 3],
    /// The row's seed.
    pub seed: u32,
    /// The most triangles the model may hold.
    pub budget: u32,
}

impl Site {
    /// The box the model fills, centred in `x` and `z` and standing on `y = 0`.
    ///
    /// # Errors
    /// A non-finite or negative size.
    pub fn box3(&self) -> Result<Box3, BoxError> {
        Box3::from_size(self.size)
    }

    /// The detail tier of the site's triangle budget.
    #[must_use]
    pub const fn detail(&self) -> Detail {
        Detail::from_budget(self.budget)
    }

    /// The site's budget as a ledger.
    #[must_use]
    pub const fn budget(&self) -> Budget {
        Budget(self.budget)
    }

    /// The repeatable draw stream named `stream` from the site's seed.
    #[must_use]
    pub fn rng(&self, stream: &str) -> Rng {
        Rng::new(self.seed, stream)
    }
}

/// Why a recipe row cannot be checked or built.
#[derive(Clone, Debug)]
pub enum RecipeError {
    /// The row names a recipe this build does not know.
    UnknownRecipe {
        /// The name the row gave.
        name: String,
    },
    /// The row's parameters do not deserialize, or its recipe's checks reject them.
    InvalidParams {
        /// The recipe the row named; empty until the registry dispatch names it.
        recipe: String,
        /// What is wrong with the parameters.
        reason: String,
    },
    /// A recipe's masses design does not check.
    Masses {
        /// The recipe the row named; empty until the registry dispatch names it.
        recipe: String,
        /// The concrete masses check that failed; this error's
        /// [`std::error::Error::source`].
        source: crate::recipes::building::MassesError,
    },
}

impl RecipeError {
    /// Parameters `reason` is wrong with, before the registry names their recipe.
    #[must_use]
    pub fn invalid(reason: impl Into<String>) -> Self {
        Self::InvalidParams {
            recipe: String::new(),
            reason: reason.into(),
        }
    }

    /// This error naming `recipe`, for an error a recipe's `check` raised unnamed.
    #[must_use]
    pub fn named(mut self, recipe: &str) -> Self {
        let name = match &mut self {
            Self::InvalidParams { recipe: name, .. } | Self::Masses { recipe: name, .. } => name,
            Self::UnknownRecipe { .. } => return self,
        };
        if name.is_empty() {
            recipe.clone_into(name);
        }
        self
    }
}

impl Display for RecipeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownRecipe { name } => write!(
                f,
                "no recipe named {name}; the recipes are {}",
                RECIPES.join(", ")
            ),
            Self::InvalidParams { recipe, reason } if recipe.is_empty() => {
                write!(f, "{reason}")
            }
            Self::InvalidParams { recipe, reason } => {
                write!(f, "{recipe} params: {reason}")
            }
            Self::Masses { recipe, source } if recipe.is_empty() => {
                write!(f, "{source}")
            }
            Self::Masses { recipe, source } => {
                write!(f, "{recipe} params: {source}")
            }
        }
    }
}

impl std::error::Error for RecipeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Masses { source, .. } => Some(source),
            Self::UnknownRecipe { .. } | Self::InvalidParams { .. } => None,
        }
    }
}

impl From<crate::recipes::building::MassesError> for RecipeError {
    fn from(source: crate::recipes::building::MassesError) -> Self {
        Self::Masses {
            recipe: String::new(),
            source,
        }
    }
}

/// A recipe for a whole prop built from parameters.
pub trait Recipe {
    /// The name a `[[recipe]]` row gives.
    const NAME: &'static str;
    /// The fewest triangles it draws recognisably: a budget at or above it is never exceeded.
    const FLOOR: u32;
    /// The default for [`Recipe::fit`].
    const FIT: FitMode = FitMode::Exact;
    /// What a row says.
    type Params: DeserializeOwned;
    /// Builds the model of `p` at `site` into `m`, within `site.budget` triangles.
    fn build(p: &Self::Params, site: &Site, m: &mut Model);

    /// How the model of `p` is settled into the site's box: [`Recipe::FIT`] unless the recipe
    /// chooses by row.
    #[must_use]
    fn fit(_p: &Self::Params) -> FitMode {
        Self::FIT
    }

    /// Whether `p` is a row this recipe can build as it says: the checks a parse cannot make.
    ///
    /// # Errors
    /// What is wrong with the row.
    fn check(_p: &Self::Params) -> Result<(), RecipeError> {
        Ok(())
    }
}

/// Declares the registered recipes and the row entry points that dispatch to them.
macro_rules! register_recipes {
    ($($recipe:path),+ $(,)?) => {
        /// The recipes a row may name.
        pub const RECIPES: [&str; [$(<$recipe as Recipe>::NAME),+].len()] = [
            $(<$recipe as Recipe>::NAME),+
        ];

        /// The mesh of the `recipe` row with parameters `params` at `site`, in metres at the
        /// box's true size, `y` up, standing on `y = 0`, centred in `x` and `z`
        /// ([`Model::finish_with`]).
        ///
        /// # Errors
        /// An unknown recipe, or parameters it does not take.
        pub fn build_row<'de, D>(
            recipe: &str,
            params: D,
            site: &Site,
        ) -> Result<OpenModelMesh, RecipeError>
        where
            D: Deserializer<'de>,
            D::Error: Display,
        {
            build_row_as(recipe, params, site, None)
        }

        /// As [`build_row`], settled into the box as `fit` says in place of the recipe's own
        /// choice, or as the recipe says for `None`.
        ///
        /// # Errors
        /// As [`build_row`].
        pub fn build_row_as<'de, D>(
            recipe: &str,
            params: D,
            site: &Site,
            fit: Option<FitMode>,
        ) -> Result<OpenModelMesh, RecipeError>
        where
            D: Deserializer<'de>,
            D::Error: Display,
        {
            match recipe {
                $(<$recipe as Recipe>::NAME => Ok(build::<$recipe, D>(params, site, fit)?),)+
                #[cfg(feature = "test-fixture")]
                "test_mixed_night" => Ok(mixed_night_fixture()),
                #[cfg(feature = "test-fixture")]
                "test_flat_canvas" => {
                    Ok(build::<flat_canvas_fixture::FlatCanvasFixture, D>(
                        params, site, fit,
                    )?)
                }
                other => Err(RecipeError::UnknownRecipe {
                    name: other.to_owned(),
                }),
            }
        }

        /// Whether `params` are parameters `recipe` takes.
        ///
        /// # Errors
        /// As [`build_row`].
        pub fn check_row<'de, D>(recipe: &str, params: D) -> Result<(), RecipeError>
        where
            D: Deserializer<'de>,
            D::Error: Display,
        {
            match recipe {
                $(
                    <$recipe as Recipe>::NAME => {
                        parse::<$recipe, D>(params)?;
                        Ok(())
                    }
                )+
                #[cfg(feature = "test-fixture")]
                "test_mixed_night" => Ok(()),
                #[cfg(feature = "test-fixture")]
                "test_flat_canvas" => Ok(()),
                other => Err(RecipeError::UnknownRecipe {
                    name: other.to_owned(),
                }),
            }
        }
    };
}

// One recipe per line, in name order (#2780).
register_recipes!(
    crate::recipes::animal::Animal,
    crate::recipes::balloon::Balloon,
    crate::recipes::barrier::Barrier,
    crate::recipes::bin::Bin,
    crate::recipes::bridge::Bridge,
    crate::recipes::building::Building,
    crate::recipes::canal::Canal,
    crate::recipes::canyon::Canyon,
    crate::recipes::carrier_section::CarrierSection,
    crate::recipes::channel::Channel,
    crate::recipes::cloud::Cloud,
    crate::recipes::crag::Crag,
    crate::recipes::egg::Egg,
    crate::recipes::fence::Fence,
    crate::recipes::flag::Flag,
    crate::recipes::flat_tile::FlatTile,
    crate::recipes::flyer::Flyer,
    crate::recipes::gravestone::Gravestone,
    crate::recipes::grounds::Grounds,
    crate::recipes::harbour::Harbour,
    crate::recipes::hedge::Hedge,
    crate::recipes::helicopter::Helicopter,
    crate::recipes::hill::Hill,
    crate::recipes::interchange::Interchange,
    crate::recipes::islet::Islet,
    crate::recipes::landmark::Landmark,
    crate::recipes::line::Line,
    crate::recipes::military::Military,
    crate::recipes::monument::Monument,
    crate::recipes::paraglider::Paraglider,
    crate::recipes::plane::Plane,
    crate::recipes::playground::Playground,
    crate::recipes::pole::Pole,
    crate::recipes::prod_tool::ProdTool,
    crate::recipes::ramp::Ramp,
    crate::recipes::set_piece::SetPiece,
    crate::recipes::signboard::Signboard,
    crate::recipes::stadium::Stadium,
    crate::recipes::stonehenge::Stonehenge,
    crate::recipes::suspension_bridge::SuspensionBridge,
    crate::recipes::tent::Tent,
    crate::recipes::tower::Tower,
    crate::recipes::town_block::TownBlock,
    crate::recipes::tree::Tree,
    crate::recipes::trough::Trough,
    crate::recipes::vehicle::Vehicle,
    crate::recipes::vessel::Vessel,
    crate::recipes::wall::Wall,
    crate::recipes::windmill::Windmill,
);

/// A loader test fixture with one ordinary and one night-lit face, kept off release builds.
#[cfg(feature = "test-fixture")]
fn mixed_night_fixture() -> OpenModelMesh {
    use crate::model::{Look, Model};
    use crate::solid::{Face, Solid};

    let solid = || Solid {
        verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        faces: vec![Face {
            v: [0, 1, 2],
            smooth: false,
        }],
    };
    let mut model = Model::new();
    model.add(solid(), [220, 40, 30], Look::Flat);
    model.add(solid(), [80, 90, 100], Look::NightLit);
    model.finish_with([4.0, 4.0, 4.0], FitMode::Exact)
}

/// A test-only flat `Exact` recipe built from a layered [`Canvas`](crate::canvas::Canvas), kept
/// off release builds.
#[cfg(feature = "test-fixture")]
mod flat_canvas_fixture {
    use crate::canvas::Canvas;
    use crate::colour::Colour;
    use crate::model::Model;
    use crate::profile::Profile;
    use crate::recipe::{Recipe, Site};

    /// The base ground colour.
    const BASE: Colour = Colour::rgb(90, 120, 70);
    /// The overpaint marking colour.
    const OVER: Colour = Colour::rgb(200, 60, 40);
    /// The fixture's lamp palette index.
    const LAMP: u8 = 219;

    /// The `test_flat_canvas` fixture recipe.
    #[derive(Clone, Copy, Debug)]
    pub(super) struct FlatCanvasFixture;

    impl Recipe for FlatCanvasFixture {
        const NAME: &'static str = "test_flat_canvas";
        const FLOOR: u32 = 19;
        type Params = serde::de::IgnoredAny;

        fn build(_p: &Self::Params, site: &Site, m: &mut Model) {
            let Ok(bounds) = site.box3() else {
                return;
            };
            let size = bounds.size();
            let (hw, hl) = (size[0] / 2.0, size[2] / 2.0);
            let mut canvas = Canvas::blank(bounds);
            // A concave L leaving the top-right quadrant blank.
            let Ok(base) = Profile::poly(&[
                [-hw, -hl],
                [hw, -hl],
                [hw, 0.0],
                [0.0, 0.0],
                [0.0, hl],
                [-hw, hl],
            ]) else {
                return;
            };
            canvas.paint_profile(&base, BASE);
            // Overpaint straddles the painted left column and the blank notch on the right.
            let Ok(over) = Profile::rect(hw, hl / 2.0) else {
                return;
            };
            canvas.overpaint(&over.translate([0.0, hl / 2.0]), OVER);
            canvas.lamp([-hw / 2.0, -hl / 2.0], LAMP);
            let mut budget = site.budget();
            m.try_add(&mut budget, canvas.into_model());
        }
    }
}

fn parse<'de, T: Recipe, D>(params: D) -> Result<T::Params, RecipeError>
where
    D: Deserializer<'de>,
    D::Error: Display,
{
    let p = <T::Params as serde::Deserialize<'de>>::deserialize(params).map_err(|e| {
        RecipeError::InvalidParams {
            recipe: T::NAME.to_owned(),
            reason: e.to_string(),
        }
    })?;
    T::check(&p).map_err(|e| e.named(T::NAME))?;
    Ok(p)
}

fn build<'de, T: Recipe, D>(
    params: D,
    site: &Site,
    fit: Option<FitMode>,
) -> Result<OpenModelMesh, RecipeError>
where
    D: Deserializer<'de>,
    D::Error: Display,
{
    let p = parse::<T, D>(params)?;
    Ok(finish::<T>(&p, site, fit))
}

/// The model of `p` built at `site` and settled as `fit` says, or as the recipe does.
fn finish<T: Recipe>(p: &T::Params, site: &Site, fit: Option<FitMode>) -> OpenModelMesh {
    let mut m = Model::new();
    T::build(p, site, &mut m);
    m.finish_with(site.size, fit.unwrap_or_else(|| T::fit(p)))
}

/// As [`build_row`] for a caller that names recipe `T` and holds its parameters: only `T`
/// is linked into the caller's binary, not every recipe.
///
/// # Errors
/// Parameters `T` does not take.
pub fn build_params<T: Recipe>(p: &T::Params, site: &Site) -> Result<OpenModelMesh, RecipeError> {
    T::check(p).map_err(|e| e.named(T::NAME))?;
    Ok(finish::<T>(p, site, None))
}

/// The triangle budget of a shape of `tris` triangles that the island places `placed` times.
///
/// It is ten times `tris` clamped to 200..=2000, cut to the placement share `max(60, 100000 / placed)`
/// when `placed` is not 0, never below `tris` (#2406's D4b).
#[must_use]
pub fn budget(tris: u32, placed: u32) -> u32 {
    const SCALE: u32 = 10;
    const FLOOR: u32 = 200;
    const CEILING: u32 = 2000;
    const SHARE: u32 = 100_000;
    const SHARE_FLOOR: u32 = 60;
    let mut full = SCALE.saturating_mul(tris).clamp(FLOOR, CEILING);
    if let Some(share) = SHARE.checked_div(placed) {
        full = full.min(share.max(SHARE_FLOOR));
    }
    full.max(tris)
}

/// A budget ledger: children spend from it, and one that cannot pay is left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget(pub u32);

impl Budget {
    /// Spends `tris` when they are left, and says whether it did.
    pub const fn spend(&mut self, tris: u32) -> bool {
        if tris <= self.0 {
            self.0 -= tris;
            true
        } else {
            false
        }
    }

    /// The triangles left.
    #[must_use]
    pub const fn left(self) -> u32 {
        self.0
    }
}

/// `#rrggbb` as three bytes, if it is one.
#[must_use]
pub fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let byte = |k: usize| u8::from_str_radix(digits.get(k..k + 2)?, 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_reads_rrggbb_only() {
        assert_eq!(parse_hex("#0a1B2c"), Some([10, 27, 44]), "mixed case");
        for bad in ["0a1b2c", "#0a1b2", "#0a1b2cc", "#gg0000", "#é0000"] {
            assert_eq!(parse_hex(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_budget_holds_its_clamp_share_and_floor() {
        // (tris, near, budget)
        for (tris, near, want) in [
            (31, 0, 310),
            (5, 0, 200),
            (300, 0, 2000),
            (2676, 0, 2676),
            (31, 499, 200),
            (31, 500, 200),
            (100, 50, 1000),
            (300, 50, 2000),
            (5, 1400, 71),
            (32, 1814, 60),
            (1500, 1400, 1500),
            (0, 0, 200),
            (0, 500, 200),
            (0, 2000, 60),
        ] {
            assert_eq!(budget(tris, near), want, "budget({tris}, {near})");
        }
    }

    #[test]
    fn an_unknown_recipe_names_the_known_ones() {
        let value: toml::Value = toml::from_str("x = 1").unwrap();
        let err = check_row("not_a_recipe", value).unwrap_err();
        assert!(err.to_string().contains("tree"), "{err}");
    }

    #[test]
    fn the_recipes_are_pinned() {
        assert_eq!(
            RECIPES,
            [
                "animal",
                "balloon",
                "barrier",
                "bin",
                "bridge",
                "building",
                "canal",
                "canyon",
                "carrier_section",
                "channel",
                "cloud",
                "crag",
                "egg",
                "fence",
                "flag",
                "flat_tile",
                "flyer",
                "gravestone",
                "grounds",
                "harbour",
                "hedge",
                "helicopter",
                "hill",
                "interchange",
                "islet",
                "landmark",
                "line",
                "military",
                "monument",
                "paraglider",
                "plane",
                "playground",
                "pole",
                "prod_tool",
                "ramp",
                "set_piece",
                "signboard",
                "stadium",
                "stonehenge",
                "suspension_bridge",
                "tent",
                "tower",
                "town_block",
                "tree",
                "trough",
                "vehicle",
                "vessel",
                "wall",
                "windmill",
            ]
        );
    }

    fn real_params(text: &str) -> toml::Value {
        toml::from_str::<toml::Value>(&format!("p = {text}"))
            .unwrap()
            .get("p")
            .cloned()
            .unwrap()
    }

    #[test]
    fn a_named_fit_replaces_the_recipes_own() {
        let params = || real_params(r#"{ kind = "warehouse", front = "n" }"#);
        let site = Site {
            size: [12.0, 7.0, 9.0],
            seed: 1,
            budget: 2000,
        };
        let own = build_row("tree", tree(), &site).unwrap();
        assert_eq!(own, build_row_as("tree", tree(), &site, None).unwrap());
        assert!(own.exact_bounds, "a tree is drawn at its box's size");
        let stretched = build_row_as("tree", tree(), &site, Some(FitMode::Stretch)).unwrap();
        assert!(!stretched.exact_bounds);
        let stretched = build_row_as("building", params(), &site, Some(FitMode::Stretch)).unwrap();
        assert!(!stretched.exact_bounds);
    }

    fn tree() -> toml::Value {
        real_params(
            r##"{ species = "pine", leaf = "#546814", bark = "#837048", trunk = 0.25, lobes = 4 }"##,
        )
    }

    #[test]
    fn the_retired_building_kind_name_is_refused() {
        let params = real_params(r#"{ kind = "warehouse" }"#);
        let site = Site {
            size: [12.0, 7.0, 9.0],
            seed: 1,
            budget: 2000,
        };
        let check = check_row("building_kind", params.clone()).unwrap_err();
        let build = build_row("building_kind", params, &site).unwrap_err();
        for err in [check, build] {
            assert!(
                err.to_string().contains("no recipe named building_kind"),
                "{err}"
            );
            assert!(
                err.to_string()
                    .contains("the recipes are animal, balloon, barrier, bin, bridge, building"),
                "{err}"
            );
        }
    }

    /// A test-only recipe whose params choose its fit.
    struct ByRow;

    #[derive(serde::Deserialize)]
    struct ByRowParams {
        exact: bool,
    }

    impl Recipe for ByRow {
        const NAME: &'static str = "by_row_fixture";
        const FLOOR: u32 = 12;
        type Params = ByRowParams;

        fn build(_p: &ByRowParams, _site: &Site, m: &mut Model) {
            m.add(
                crate::solid::Solid::cuboid(1.0, 1.0, 1.0),
                [90, 90, 90],
                crate::model::Look::Flat,
            );
        }

        fn fit(p: &ByRowParams) -> FitMode {
            if p.exact {
                FitMode::Exact
            } else {
                FitMode::Stretch
            }
        }
    }

    #[test]
    fn a_row_builds_with_the_fit_its_params_choose() {
        let site = Site {
            size: [4.0, 3.0, 2.0],
            seed: 1,
            budget: 200,
        };
        for exact in [true, false] {
            let params = real_params(&format!("{{ exact = {exact} }}"));
            let mesh = build::<ByRow, _>(params, &site, None).unwrap();
            assert_eq!(mesh.exact_bounds, exact, "exact = {exact}");
        }
    }

    /// A test-only recipe that relies on the default [`Recipe::FIT`] and [`Recipe::fit`].
    struct DefaultFit;

    impl Recipe for DefaultFit {
        const NAME: &'static str = "default_fit_fixture";
        const FLOOR: u32 = 12;
        type Params = serde::de::IgnoredAny;

        fn build(_p: &Self::Params, _site: &Site, m: &mut Model) {
            m.add(
                crate::solid::Solid::cuboid(1.0, 1.0, 1.0),
                [90, 90, 90],
                crate::model::Look::Flat,
            );
        }
    }

    #[test]
    fn a_recipe_omitting_fit_defaults_to_exact() {
        let site = Site {
            size: [4.0, 3.0, 2.0],
            seed: 1,
            budget: 200,
        };
        let mesh = build::<DefaultFit, _>(real_params("{}"), &site, None).unwrap();
        assert!(mesh.exact_bounds, "default Recipe::FIT is Exact");
    }

    #[test]
    fn a_masses_failure_keeps_its_concrete_source() {
        let err = RecipeError::from(crate::recipes::building::MassesError::Reach).named("wall");
        assert!(
            matches!(
                &err,
                RecipeError::Masses {
                    recipe,
                    source: crate::recipes::building::MassesError::Reach,
                } if recipe == "wall"
            ),
            "{err:?}"
        );
        assert_eq!(
            err.to_string(),
            "wall params: the masses must reach every side of the box: 0..1 across, along and up",
            "the masses failure keeps its wording"
        );
        let source = <RecipeError as std::error::Error>::source(&err)
            .expect("a masses failure names its source");
        assert!(source.to_string().contains("reach every side"), "{source}");
    }

    #[test]
    fn building_accepts_kind_rows_and_refuses_masses_rows() {
        let kind = real_params(r#"{ kind = "warehouse", front = "n" }"#);
        check_row("building", kind.clone()).unwrap();
        let site = Site {
            size: [12.0, 7.0, 9.0],
            seed: 1,
            budget: 2000,
        };
        build_row("building", kind, &site).unwrap();
        let masses = real_params(
            r##"{ wall = "#808080", front = "n", masses = [ { box = [0, 0, 1, 1], h = 1 } ] }"##,
        );
        let check = check_row("building", masses.clone()).unwrap_err();
        let build = build_row("building", masses, &site).unwrap_err();
        for err in [check, build] {
            assert!(err.to_string().contains("building params"), "{err}");
        }
    }

    #[test]
    fn geometry_and_joint_errors_implement_display_and_error() {
        let errors: [&dyn std::error::Error; 4] = [
            &BoxError::Inverted {
                axis: crate::space::Axis::X,
                min: 2.0,
                max: 1.0,
            },
            &crate::profile::ProfileError::Degenerate,
            &crate::solid::ExtrudeError::BadSpan,
            &crate::model::JointError::NonUniformJointTransform,
        ];
        for err in errors {
            assert!(!err.to_string().is_empty());
            assert!(err.source().is_none());
        }
    }
}
