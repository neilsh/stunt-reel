//! Channel variants (#2576): the stepped block, grandstand pit, V trough and grassy ditch keep
//! their authored proportions and colours, sharing one sloped-bank construction.

use serde::Deserialize;

use crate::parts::roof::Roof;
use crate::prelude::*;
use crate::templates::building::{
    Bands, BuildingParams, MASSES, MASSES_FLOOR, Mass, build_masses, check_up_to,
};

/// The channel template.
#[derive(Clone, Copy, Debug)]
pub struct Channel;

/// Which channel a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A pink stepped block with brown slopes dipping to a channel.
    Stepped,
    /// A tiered brown grandstand pit with a pale rim.
    Pit,
    /// A brown V trough with a flat bottom and pink sides.
    Trough,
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

impl Template for Channel {
    const NAME: &'static str = "channel";
    const FLOOR: u32 = MASSES_FLOOR;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        build_masses(&design(p.kind), site, m);
    }

    fn check(p: &Params) -> Result<(), String> {
        check_up_to(&design(p.kind), MASSES)
    }
}

/// One channel's authored banks and floor.
struct ChannelSpec {
    /// The row's wall colour.
    wall: Colour,
    /// The row's roof colour.
    roof: Colour,
    /// The left and right bank rectangles (`[x0, z0, x1, z1]`).
    left: [f32; 4],
    right: [f32; 4],
    /// The floor rectangle.
    floor: [f32; 4],
    /// The banks' roof pitch.
    pitch: f32,
    /// The floor mass's height.
    floor_h: f32,
    /// The floor's wall override.
    floor_wall: Option<Colour>,
    /// The floor's roof override.
    floor_roof: Option<Colour>,
    /// The floor's roof bands, when any.
    floor_bands: Option<Bands>,
    /// Whether the floor mass comes before the banks in the mass order.
    floor_first: bool,
}

/// The design of `kind`.
fn design(kind: Kind) -> BuildingParams {
    let spec = match kind {
        Kind::Stepped => ChannelSpec {
            wall: Colour::hex(0xa8_8c80),
            roof: Colour::hex(0x7c_4c30),
            left: [0.0, 0.0, 0.2, 0.75],
            right: [0.8, 0.0, 1.0, 0.75],
            floor: [0.0, 0.0, 1.0, 1.0],
            pitch: 0.5,
            floor_h: 0.5,
            floor_wall: None,
            floor_roof: None,
            floor_bands: None,
            floor_first: true,
        },
        Kind::Pit => ChannelSpec {
            wall: Colour::hex(0xc8_aca4),
            roof: Colour::hex(0x9c_6844),
            left: [0.0, 0.0, 0.3, 1.0],
            right: [0.7, 0.0, 1.0, 1.0],
            floor: [0.3, 0.0, 0.7, 1.0],
            pitch: 0.95,
            floor_h: 0.05,
            floor_wall: None,
            floor_roof: None,
            floor_bands: Some(Bands {
                colours: vec![Colour::hex(0x8c_5c3c), Colour::hex(0xa4_6c48)],
                n: 4,
                across: Axis::X,
                check: false,
                rows: 0,
            }),
            floor_first: false,
        },
        Kind::Trough => ChannelSpec {
            wall: Colour::hex(0xa0_7c70),
            roof: Colour::hex(0x8c_5c3c),
            left: [0.0, 0.0, 0.3, 1.0],
            right: [0.7, 0.0, 1.0, 1.0],
            floor: [0.3, 0.0, 0.7, 1.0],
            pitch: 0.95,
            floor_h: 0.05,
            floor_wall: None,
            floor_roof: Some(Colour::hex(0x7c_4c30)),
            floor_bands: None,
            floor_first: false,
        },
        Kind::Ditch => ChannelSpec {
            wall: Colour::hex(0x8c_5c3c),
            roof: Colour::hex(0x8c_5c3c),
            left: [0.0, 0.0, 0.4, 1.0],
            right: [0.6, 0.0, 1.0, 1.0],
            floor: [0.4, 0.0, 0.6, 1.0],
            pitch: 0.95,
            floor_h: 0.05,
            floor_wall: Some(Colour::hex(0x7c_9670)),
            floor_roof: Some(Colour::hex(0x7c_9670)),
            floor_bands: None,
            floor_first: false,
        },
    };
    channel(&spec)
}

/// A channel from its bank and floor rectangles: two shed-roofed banks sloping down to a low
/// floor mass.
fn channel(spec: &ChannelSpec) -> BuildingParams {
    let bank = |rect: [f32; 4], low: Side| Mass {
        rect,
        h: 1.0,
        roof: Roof::Shed,
        low: Some(low),
        pitch: Some(spec.pitch),
        ..Mass::default()
    };
    let left = bank(spec.left, Side::E);
    let right = bank(spec.right, Side::W);
    let floor = Mass {
        rect: spec.floor,
        h: spec.floor_h,
        wall: spec.floor_wall,
        roof_colour: spec.floor_roof,
        roof_bands: spec.floor_bands.clone(),
        ..Mass::default()
    };
    let masses = if spec.floor_first {
        vec![floor, left, right]
    } else {
        vec![left, right, floor]
    };
    BuildingParams {
        wall: spec.wall,
        roof_colour: Some(spec.roof),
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

    const ROWS: [&str; 4] = [
        r#"{ kind = "stepped" }"#,
        r#"{ kind = "pit" }"#,
        r#"{ kind = "trough" }"#,
        r#"{ kind = "ditch" }"#,
    ];

    #[test]
    fn channel_variants_fill_their_boxes_within_their_budget() {
        let cases = [
            case("stepped", ROWS[0]),
            case("pit", ROWS[1]),
            case("trough", ROWS[2]),
            case("ditch", ROWS[3]),
        ];
        check_template::<Channel>(
            &cases,
            &[(18, 0), (58, 0), (10, 0), (12, 0), (100, 2000)],
            CheckOpts {
                fit: Channel::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn channel_designs_validate_under_the_masses_cap() {
        for kind in [Kind::Stepped, Kind::Pit, Kind::Trough, Kind::Ditch] {
            check_up_to(&design(kind), MASSES).unwrap_or_else(|e| panic!("{kind:?}: {e}"));
        }
    }
}
