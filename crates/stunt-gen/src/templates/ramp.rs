//! The ramp recipe (#2576): a low patchwork-topped block with a ramp up its side and a low pad.
//!
//! The kept draw is a filled embankment preserving the authored proportions and colours; the
//! shared [`crate::parts::ramp`] part draws a thin closed slab, so the internal mass design
//! preserves this silhouette where the shared part is not compatible.

use serde::Deserialize;

use crate::parts::roof::Roof;
use crate::prelude::*;
use crate::templates::building::{
    Bands, BuildingParams, MASSES, MASSES_FLOOR, Mass, build_masses, check_up_to,
};

/// The ramp template.
#[derive(Clone, Copy, Debug)]
pub struct Ramp;

/// Which ramp a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A ramp up to a low patchwork-topped block beside a low pad.
    LowPlatform,
}

/// What a ramp row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which ramp it is.
    pub kind: Kind,
}

impl Template for Ramp {
    const NAME: &'static str = "ramp";
    const FLOOR: u32 = MASSES_FLOOR;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        build_masses(&design(p.kind), site, m);
    }

    fn check(p: &Params) -> Result<(), String> {
        check_up_to(&design(p.kind), MASSES)
    }
}

/// The design of `kind`.
fn design(kind: Kind) -> BuildingParams {
    match kind {
        Kind::LowPlatform => low_platform(),
    }
}

/// A low pad, the sloped ramp mass and the patchwork-topped platform block.
fn low_platform() -> BuildingParams {
    let wall = Colour::hex(0x8c_8458);
    let roof = Colour::hex(0x8c_8080);
    let ramp_roof = Colour::hex(0xb0_9860);
    let patchwork = [
        Colour::hex(0x90_a884),
        Colour::hex(0x8c_5c3c),
        Colour::hex(0x90_a884),
    ];
    let masses = vec![
        Mass {
            rect: [0.0, 0.0, 0.25, 1.0],
            h: 0.05,
            ..Mass::default()
        },
        Mass {
            rect: [0.25, 0.0, 0.5, 1.0],
            h: 1.0,
            roof: Roof::Shed,
            low: Some(Side::W),
            pitch: Some(0.95),
            roof_colour: Some(ramp_roof),
            ..Mass::default()
        },
        Mass {
            rect: [0.5, 0.0, 1.0, 1.0],
            h: 1.0,
            roof_bands: Some(Bands {
                colours: patchwork.to_vec(),
                n: 3,
                across: Axis::Z,
                check: false,
                rows: 0,
            }),
            ..Mass::default()
        },
    ];
    BuildingParams {
        wall,
        roof_colour: Some(roof),
        windows: None,
        storeys: 0,
        front: Side::S,
        masses,
        open_under: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, TemplateCase, check_template};

    fn row(text: &str) -> toml::Value {
        toml::from_str::<toml::Value>(&format!("p = {text}")).unwrap()["p"].clone()
    }

    fn case(label: &'static str, text: &'static str) -> TemplateCase<'static, Params> {
        let params: Params = row(text).try_into().unwrap();
        TemplateCase {
            label,
            params,
            toml: text,
            flat: false,
        }
    }

    #[test]
    fn ramp_fills_its_box_within_its_budget() {
        let cases = [case("low-platform", r#"{ kind = "low_platform" }"#)];
        check_template::<Ramp>(
            &cases,
            &[(36, 0), (20, 1), (100, 2000), (2500, 1)],
            CheckOpts {
                fit: Ramp::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn ramp_design_validates_under_the_masses_cap() {
        check_up_to(&design(Kind::LowPlatform), MASSES).unwrap();
    }
}
