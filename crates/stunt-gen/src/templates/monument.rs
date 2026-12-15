//! The tank monument (#2576): a chequered tan base with a dark pit and an authored tank
//! silhouette, preserving the proportions and colours drafted by eye for its row.

use serde::Deserialize;

use crate::parts::roof::Roof;
use crate::prelude::*;
use crate::templates::building::{
    Bands, BuildingParams, MASSES, MASSES_FLOOR, Mass, build_masses, check_up_to,
};

/// The monument template.
#[derive(Clone, Copy, Debug)]
pub struct Monument;

/// Which monument a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A tank monument on a chequered base with a dark pit.
    Tank,
}

/// What a monument row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which monument it is.
    pub kind: Kind,
}

impl Template for Monument {
    const NAME: &'static str = "monument";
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
        Kind::Tank => tank(),
    }
}

/// The chequered bunker base, dark pit, green turret and barrel.
fn tank() -> BuildingParams {
    let tan = Colour::hex(0xa0_8850);
    let cream = Colour::hex(0xd8_b878);
    let pit_colour = Colour::hex(0x4c_1020);
    let green = Colour::hex(0x8c_9c88);
    let masses = vec![
        Mass {
            rect: [0.0, 0.0, 1.0, 1.0],
            h: 0.7,
            bands: Some(Bands {
                colours: vec![tan, cream],
                n: 4,
                across: Axis::X,
                check: true,
                rows: 2,
            }),
            roof_bands: Some(Bands {
                colours: vec![tan, cream],
                n: 6,
                across: Axis::X,
                check: true,
                rows: 0,
            }),
            ..Mass::default()
        },
        Mass {
            rect: [0.25, 0.25, 0.75, 0.75],
            h: 0.75,
            wall: Some(pit_colour),
            roof_colour: Some(pit_colour),
            ..Mass::default()
        },
        Mass {
            rect: [0.3, 0.3, 0.7, 0.65],
            y0: 0.7,
            h: 0.3,
            roof: Roof::Hip,
            pitch: Some(0.5),
            wall: Some(green),
            roof_colour: Some(green),
            ..Mass::default()
        },
        Mass {
            rect: [0.45, 0.65, 0.55, 1.0],
            y0: 0.85,
            h: 0.05,
            wall: Some(green),
            roof_colour: Some(green),
            ..Mass::default()
        },
    ];
    BuildingParams {
        wall: tan,
        roof_colour: None,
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
    fn monument_fills_its_box_within_its_budget() {
        let cases = [case("tank", r#"{ kind = "tank" }"#)];
        check_template::<Monument>(
            &cases,
            &[(348, 0), (20, 1), (2500, 1)],
            CheckOpts {
                fit: Monument::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn monument_design_validates_under_the_masses_cap() {
        check_up_to(&design(Kind::Tank), MASSES).unwrap();
    }
}
