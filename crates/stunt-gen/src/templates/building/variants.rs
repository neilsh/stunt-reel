//! Authored one-off building variants (#2576): the garage and the lean-to keep the proportions
//! and colours drafted by eye for their rows before the kind migration.

use super::{BuildingParams, Colour, Frame, Mass, Roof, Side, Site, Streams};

/// An olive garage with doorways beside a maroon slab and a red sign plate.
pub(super) fn garage(_f: Frame, _site: &Site, _r: &mut Streams) -> BuildingParams {
    BuildingParams {
        wall: Colour::hex(0x6c_6838),
        roof_colour: None,
        windows: None,
        storeys: 0,
        front: Side::N,
        masses: vec![
            Mass {
                rect: [0.5, 0.0, 1.0, 1.0],
                h: 0.6,
                roof: Roof::Hip,
                pitch: Some(0.35),
                roof_colour: Some(Colour::hex(0x8c_8070)),
                door: Some(Colour::hex(0x3c_3c30)),
                door_at: Some([0.25, 0.75, 0.7]),
                ..Mass::default()
            },
            Mass {
                rect: [0.0, 0.0, 0.5, 1.0],
                h: 0.35,
                wall: Some(Colour::hex(0x70_1830)),
                roof_colour: Some(Colour::hex(0x70_1830)),
                ..Mass::default()
            },
            Mass {
                rect: [0.4, 0.75, 0.5, 0.95],
                y0: 0.35,
                h: 0.65,
                wall: Some(Colour::hex(0xc0_2040)),
                roof_colour: Some(Colour::hex(0xc0_2040)),
                ..Mass::default()
            },
        ],
        open_under: false,
    }
}

/// A small lean-to with a brown sloped roof on a pale pad.
pub(super) fn lean_to(_f: Frame, _site: &Site, _r: &mut Streams) -> BuildingParams {
    BuildingParams {
        wall: Colour::hex(0xd0_c8c8),
        roof_colour: Some(Colour::hex(0x7c_4c30)),
        windows: None,
        storeys: 0,
        front: Side::S,
        masses: vec![
            Mass {
                rect: [0.0, 0.0, 1.0, 1.0],
                h: 0.05,
                wall: Some(Colour::hex(0xe0_e0_e0)),
                roof_colour: Some(Colour::hex(0xe0_e0_e0)),
                ..Mass::default()
            },
            Mass {
                rect: [0.5, 0.0, 1.0, 0.5],
                h: 1.0,
                roof: Roof::Shed,
                low: Some(Side::W),
                pitch: Some(0.5),
                ..Mass::default()
            },
        ],
        open_under: false,
    }
}
