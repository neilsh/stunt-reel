//! The wall recipe (#2576): a mauve diagonal wall in four stepped segments with a door.
//!
//! It preserves the authored proportions and opening silhouette.

use serde::Deserialize;

use crate::prelude::*;
use crate::templates::building::{
    BuildingParams, MASSES, MASSES_FLOOR, Mass, build_masses, check_up_to,
};

/// The wall template.
#[derive(Clone, Copy, Debug)]
pub struct Wall;

/// Which wall a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A diagonal wall in four stepped segments with a doorway.
    Diagonal,
}

/// What a wall row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which wall it is.
    pub kind: Kind,
    /// The side its doorway faces; `+z` when absent.
    #[serde(default)]
    pub front: Option<Side>,
}

impl Template for Wall {
    const NAME: &'static str = "wall";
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
        Kind::Diagonal => diagonal(p.front.unwrap_or(Side::N)),
    }
}

/// Four stepped diagonal wall segments, the third carrying the doorway.
fn diagonal(front: Side) -> BuildingParams {
    let wall = Colour::hex(0xa0_9090);
    let doorway = Colour::hex(0xd0_d0d0);
    let masses = vec![
        Mass {
            rect: [0.75, 0.0, 1.0, 0.3],
            h: 1.0,
            ..Mass::default()
        },
        Mass {
            rect: [0.5, 0.2, 0.75, 0.55],
            h: 1.0,
            ..Mass::default()
        },
        Mass {
            rect: [0.25, 0.45, 0.5, 0.8],
            h: 1.0,
            door: Some(doorway),
            door_at: Some([0.3, 0.7, 0.8]),
            ..Mass::default()
        },
        Mass {
            rect: [0.0, 0.7, 0.25, 1.0],
            h: 1.0,
            ..Mass::default()
        },
    ];
    BuildingParams {
        wall,
        roof_colour: None,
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
    fn wall_fills_its_box_within_its_budget() {
        let cases = [
            case("diagonal", r#"{ kind = "diagonal", front = "n" }"#),
            case("diagonal-default-front", r#"{ kind = "diagonal" }"#),
        ];
        check_template::<Wall>(
            &cases,
            &[(26, 0), (20, 1), (100, 2000), (2500, 1)],
            CheckOpts {
                fit: Wall::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn wall_design_validates_under_the_masses_cap() {
        check_up_to(
            &design(Params {
                kind: Kind::Diagonal,
                front: Some(Side::N),
            }),
            MASSES,
        )
        .unwrap();
    }
}
