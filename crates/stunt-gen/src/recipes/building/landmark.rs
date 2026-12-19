//! Landmark building kinds (#2334): a domed hall, a spired hall and a rotunda.

use crate::colour::{Colour, swatch};
use crate::parts::wall::Plan;

use super::{Bands, BuildingParams, Frame, Roof, mass, params};

/// The domed hall's walls: a pale wall warmed toward pink.
const HALL_WALL: Colour = Colour::hex(0xd8_c4_bc);
/// A long low pale hall with a green window band, an entrance pavilion at the front and a
/// blue dome on a red rim behind it.
pub(super) fn domed_hall(f: Frame) -> BuildingParams {
    let band = swatch::GREEN.darker(0.25);
    let mut hall = mass(f, [0.0, 0.25, 1.0, 1.0], 0.5);
    hall.roof = Roof::Flat;
    hall.storeys = Some(1);
    let mut entrance = mass(f, [0.35, 0.0, 0.65, 0.25], 0.4);
    entrance.roof = Roof::Flat;
    entrance.storeys = Some(0);
    entrance.door = Some(swatch::GLASS);
    let mut rim = mass(f, [0.35, 0.25, 0.65, 0.65], 0.1);
    rim.y0 = 0.5;
    rim.plan = Plan::Octagon;
    rim.roof = Roof::Flat;
    rim.wall = Some(swatch::RED);
    rim.storeys = Some(0);
    let mut dome = mass(f, [0.4, 0.3, 0.6, 0.6], 0.4);
    dome.y0 = 0.6;
    dome.plan = Plan::Octagon;
    dome.roof = Roof::Cone;
    dome.pitch = Some(0.95);
    dome.wall = Some(swatch::RED);
    dome.roof_colour = Some(swatch::BLUE);
    dome.storeys = Some(0);
    params(
        HALL_WALL,
        HALL_WALL.darker(0.2),
        Some(band),
        vec![hall, entrance, rim, dome],
    )
}

/// An olive-tan hall under a hipped roof with a low colonnaded front, and a side wing carrying a
/// tall needle spire.
pub(super) fn spired_hall(f: Frame) -> BuildingParams {
    let wall = swatch::OCHRE;
    let roof = swatch::FOLIAGE_OLIVE;
    let mut hall = mass(f, [0.0, 0.2, 0.7, 1.0], 0.55);
    hall.roof = Roof::Hip;
    hall.pitch = Some(0.3);
    hall.storeys = Some(1);
    let mut porch = mass(f, [0.1, 0.0, 0.6, 0.2], 0.25);
    porch.roof = Roof::Flat;
    porch.storeys = Some(0);
    porch.bands = Some(Bands {
        colours: vec![wall.lighter(0.2), swatch::GLASS],
        n: 11,
        across: f.ridge(true),
        check: false,
        rows: 0,
    });
    let mut wing = mass(f, [0.7, 0.3, 1.0, 0.9], 0.45);
    wing.roof = Roof::Flat;
    wing.storeys = Some(1);
    let mut spire = mass(f, [0.8, 0.45, 0.9, 0.75], 0.55);
    spire.y0 = 0.45;
    spire.roof = Roof::Cone;
    spire.pitch = Some(0.95);
    spire.storeys = Some(0);
    params(
        wall,
        roof,
        Some(swatch::GLASS),
        vec![hall, porch, wing, spire],
    )
}

/// An octagonal brown kiosk on a wide plinth: a dark band, a low octagonal roof and a small
/// cupola.
pub(super) fn rotunda(f: Frame) -> BuildingParams {
    let wall = swatch::ROOF_WOOD;
    let mut plinth = mass(f, [0.0, 0.0, 1.0, 1.0], 0.2);
    plinth.plan = Plan::Octagon;
    plinth.roof = Roof::Flat;
    plinth.wall = Some(swatch::DARK_WOOD);
    plinth.storeys = Some(0);
    let mut band = mass(f, [0.1, 0.1, 0.9, 0.9], 0.1);
    band.y0 = 0.2;
    band.plan = Plan::Octagon;
    band.roof = Roof::Flat;
    band.wall = Some(swatch::BLACK);
    band.storeys = Some(0);
    let mut body = mass(f, [0.1, 0.1, 0.9, 0.9], 0.35);
    body.y0 = 0.3;
    body.plan = Plan::Octagon;
    body.roof = Roof::Flat;
    body.storeys = Some(0);
    let mut roof = mass(f, [0.05, 0.05, 0.95, 0.95], 0.2);
    roof.y0 = 0.65;
    roof.plan = Plan::Octagon;
    roof.roof = Roof::Cone;
    roof.pitch = Some(0.95);
    roof.storeys = Some(0);
    let mut cupola = mass(f, [0.4, 0.4, 0.6, 0.6], 0.2);
    cupola.y0 = 0.8;
    cupola.plan = Plan::Octagon;
    cupola.roof = Roof::Cone;
    cupola.pitch = Some(0.5);
    cupola.storeys = Some(0);
    params(
        wall,
        swatch::ROOF_BROWN,
        None,
        vec![plinth, band, body, roof, cupola],
    )
}
