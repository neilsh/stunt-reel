//! The bin recipe (#2576): an octagonal bin with a dark flat lid and a crate sign.
//!
//! It reuses the masses design's existing signage helper and preserves the authored proportions
//! and colours.

use serde::Deserialize;

use crate::parts::symbol::Symbol;
use crate::parts::wall::Plan;
use crate::prelude::*;
use crate::templates::building::{
    BuildingParams, MASSES, MASSES_FLOOR, Mass, build_masses, check_up_to,
};

/// The bin template.
#[derive(Clone, Copy, Debug)]
pub struct Bin;

/// Which bin a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A small octagonal tan bin with a dark lid and a crate sign.
    TrashCan,
}

/// What a bin row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which bin it is.
    pub kind: Kind,
    /// The side its sign faces; `+z` when absent.
    #[serde(default)]
    pub front: Option<Side>,
}

impl Template for Bin {
    const NAME: &'static str = "bin";
    const FLOOR: u32 = MASSES_FLOOR;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        build_masses(&design(*p), site, m);
    }

    fn check(p: &Params) -> Result<(), String> {
        check_up_to(&design(*p), MASSES)
    }
}

/// The design of `p`.
fn design(p: Params) -> BuildingParams {
    match p.kind {
        Kind::TrashCan => trash_can(p.front.unwrap_or(Side::N)),
    }
}

/// An octagonal tan bin with a dark flat lid and a crate sign.
fn trash_can(front: Side) -> BuildingParams {
    let body = Colour::hex(0xd8_bc7c);
    let lid = Colour::hex(0x5c_5434);
    let sign = Colour::hex(0xb8_9c68);
    let ink = Colour::hex(0x4c_4030);
    let masses = vec![Mass {
        rect: [0.0, 0.0, 1.0, 1.0],
        h: 1.0,
        plan: Plan::Octagon,
        sign: Some(sign),
        sign_at: Some([0.15, 0.6, 0.85, 0.8]),
        symbol: Some(Symbol::Crate),
        ink: Some(ink),
        ..Mass::default()
    }];
    BuildingParams {
        wall: body,
        roof_colour: Some(lid),
        windows: None,
        storeys: 0,
        front,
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
    fn bin_fills_its_box_within_its_budget() {
        let cases = [
            case("trash-can", r#"{ kind = "trash_can", front = "n" }"#),
            case("trash-can-default-front", r#"{ kind = "trash_can" }"#),
        ];
        check_template::<Bin>(
            &cases,
            &[(50, 0), (20, 1), (2500, 1)],
            CheckOpts {
                fit: Bin::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn bin_design_validates_under_the_masses_cap() {
        check_up_to(
            &design(Params {
                kind: Kind::TrashCan,
                front: Some(Side::N),
            }),
            MASSES,
        )
        .unwrap();
    }
}
