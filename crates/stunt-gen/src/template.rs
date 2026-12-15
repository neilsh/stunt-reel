//! Templates: a row says what a model is (its parameters and seed); the template decides how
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

/// A family of models built from parameters.
pub trait Template {
    /// The name a `[[template]]` row gives.
    const NAME: &'static str;
    /// The fewest triangles it draws recognisably: a budget at or above it is never exceeded.
    const FLOOR: u32;
    /// How the built model is settled into the site's box.
    const FIT: FitMode = FitMode::Stretch;
    /// What a row says.
    type Params: DeserializeOwned;
    /// Builds the model of `p` at `site` into `m`, within `site.budget` triangles.
    fn build(p: &Self::Params, site: &Site, m: &mut Model);

    /// Whether `p` is a row this template can build as it says: the checks a parse cannot make.
    ///
    /// # Errors
    /// What is wrong with the row.
    fn check(_p: &Self::Params) -> Result<(), String> {
        Ok(())
    }
}

/// Declares the registered templates and the row entry points that dispatch to them.
macro_rules! register_templates {
    ($($template:path),+ $(,)?) => {
        /// The templates a row may name.
        pub const TEMPLATES: [&str; [$(<$template as Template>::NAME),+].len()] = [
            $(<$template as Template>::NAME),+
        ];

        /// The mesh of the `template` row with parameters `params` at `site`, in metres at the
        /// box's true size, `y` up, standing on `y = 0`, centred in `x` and `z`
        /// ([`Model::finish_with`]).
        ///
        /// # Errors
        /// An unknown template, or parameters it does not take.
        pub fn build_row<'de, D>(
            template: &str,
            params: D,
            site: &Site,
        ) -> Result<OpenModelMesh, String>
        where
            D: Deserializer<'de>,
            D::Error: Display,
        {
            match template {
                $(<$template as Template>::NAME => Ok(build::<$template, D>(params, site)?),)+
                #[cfg(feature = "test-fixture")]
                "test_mixed_night" => Ok(mixed_night_fixture()),
                #[cfg(feature = "test-fixture")]
                "test_flat_canvas" => {
                    Ok(build::<flat_canvas_fixture::FlatCanvasFixture, D>(
                        params, site,
                    )?)
                }
                other => Err(unknown(other)),
            }
        }

        /// Whether `params` are parameters `template` takes.
        ///
        /// # Errors
        /// As [`build_row`].
        pub fn check_row<'de, D>(template: &str, params: D) -> Result<(), String>
        where
            D: Deserializer<'de>,
            D::Error: Display,
        {
            match template {
                $(
                    <$template as Template>::NAME => {
                        parse::<$template, D>(params)?;
                        Ok(())
                    }
                )+
                #[cfg(feature = "test-fixture")]
                "test_mixed_night" => Ok(()),
                #[cfg(feature = "test-fixture")]
                "test_flat_canvas" => Ok(()),
                other => Err(unknown(other)),
            }
        }
    };
}

register_templates!(
    crate::templates::tree::Tree,
    crate::templates::building::Building,
    crate::templates::channel::Channel,
    crate::templates::monument::Monument,
    crate::templates::ramp::Ramp,
    crate::templates::bin::Bin,
    crate::templates::wall::Wall,
    crate::templates::arched_bridge::ArchedBridge,
);

fn unknown(template: &str) -> String {
    format!(
        "no template named {template}; the templates are {}",
        TEMPLATES.join(", ")
    )
}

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

/// A test-only flat `Exact` template built from a layered [`Canvas`](crate::canvas::Canvas), kept
/// off release builds.
#[cfg(feature = "test-fixture")]
mod flat_canvas_fixture {
    use crate::canvas::Canvas;
    use crate::colour::Colour;
    use crate::model::{FitMode, Model};
    use crate::profile::Profile;
    use crate::template::{Site, Template};

    /// The base ground colour.
    const BASE: Colour = Colour::rgb(90, 120, 70);
    /// The overpaint marking colour.
    const OVER: Colour = Colour::rgb(200, 60, 40);
    /// The fixture's lamp palette index.
    const LAMP: u8 = 219;

    /// The `test_flat_canvas` fixture template.
    #[derive(Clone, Copy, Debug)]
    pub(super) struct FlatCanvasFixture;

    impl Template for FlatCanvasFixture {
        const NAME: &'static str = "test_flat_canvas";
        const FLOOR: u32 = 19;
        const FIT: FitMode = FitMode::Exact;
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

fn parse<'de, T: Template, D>(params: D) -> Result<T::Params, String>
where
    D: Deserializer<'de>,
    D::Error: Display,
{
    let p = <T::Params as serde::Deserialize<'de>>::deserialize(params)
        .map_err(|e| format!("{} params: {e}", T::NAME))?;
    T::check(&p).map_err(|e| format!("{} params: {e}", T::NAME))?;
    Ok(p)
}

fn build<'de, T: Template, D>(params: D, site: &Site) -> Result<OpenModelMesh, String>
where
    D: Deserializer<'de>,
    D::Error: Display,
{
    let p = parse::<T, D>(params)?;
    let mut m = Model::new();
    T::build(&p, site, &mut m);
    Ok(m.finish_with(site.size, T::FIT))
}

/// The triangle budget of a shape of `tris` triangles with `near` near island placements.
///
/// It is ten times `tris` clamped to 200..=2000, cut to the placement share `max(60, 100000 / near)`
/// when `near` is not 0, never below `tris` (#2406's D4b; `stunt_reel.sand3d_pack.budget`).
#[must_use]
pub fn budget(tris: u32, near: u32) -> u32 {
    const SCALE: u32 = 10;
    const FLOOR: u32 = 200;
    const CEILING: u32 = 2000;
    const SHARE: u32 = 100_000;
    const SHARE_FLOOR: u32 = 60;
    let mut full = SCALE.saturating_mul(tris).clamp(FLOOR, CEILING);
    if let Some(share) = SHARE.checked_div(near) {
        full = full.min(share.max(SHARE_FLOOR));
    }
    full.max(tris)
}

/// A budget ledger: parts spend from it, and one that cannot pay is left out.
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
    fn an_unknown_template_names_the_known_ones() {
        let value: toml::Value = toml::from_str("x = 1").unwrap();
        let err = check_row("bridge", value).unwrap_err();
        assert!(err.contains("tree"), "{err}");
    }

    #[test]
    fn the_templates_are_pinned() {
        assert_eq!(
            TEMPLATES,
            [
                "tree",
                "building",
                "channel",
                "monument",
                "ramp",
                "bin",
                "wall",
                "arched_bridge",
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
            assert!(err.contains("no template named building_kind"), "{err}");
            assert!(err.contains("the templates are tree, building"), "{err}");
        }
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
            assert!(err.contains("building params"), "{err}");
        }
    }
}
