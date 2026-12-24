//! Landmark building kinds (#2334): a domed hall and a rotunda.

use crate::colour::{Colour, swatch};
use crate::parts::wall::Plan;

use super::{BuildingParams, Frame, Roof, mass, params};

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
