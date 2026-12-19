//! Landmark building kinds (#2334): a domed hall, a mission, a pyramid tower, a spired hall, a
//! colonnade hall and a rotunda.
//!
//! Each kind designs its masses like any other kind; [`extras`] then adds the pieces the
//! masses cannot draw (an arcade) from the budget the masses leave.

use crate::colour::{Colour, swatch};
use crate::model::Model;
use crate::parts::arcade::{Arcade, Head, arcade};
use crate::parts::wall::Plan;
use crate::recipe::{Budget, Site};
use crate::space::{Box3, Detail};

use super::{Bands, BuildingParams, Frame, Kind, Roof, mass, params};

/// The domed hall's walls: a pale wall warmed toward pink.
const HALL_WALL: Colour = Colour::hex(0xd8_c4_bc);
/// The mission's adobe.
const ADOBE: Colour = swatch::DIRT;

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

/// A tan adobe mission: a long range behind an arcade, a chapel at one end with a small dome,
/// and a bell tower at its front corner.
pub(super) fn mission(f: Frame) -> BuildingParams {
    let mut range = mass(f, [0.0, 0.4, 0.7, 1.0], 0.4);
    range.roof = Roof::Gable;
    range.ridge = Some(f.ridge(true));
    range.storeys = Some(1);
    // The arcade's roof, on the arches that `extras` adds below it.
    let mut porch = mass(f, [0.0, 0.1, 0.7, 0.4], 0.05);
    porch.y0 = 0.3;
    porch.roof = Roof::Flat;
    porch.storeys = Some(0);
    let mut chapel = mass(f, [0.7, 0.2, 1.0, 1.0], 0.55);
    chapel.roof = Roof::Gable;
    chapel.ridge = Some(f.ridge(false));
    chapel.storeys = Some(0);
    chapel.door = Some(swatch::DARK_WOOD);
    let mut tower = mass(f, [0.8, 0.0, 0.95, 0.2], 0.7);
    tower.roof = Roof::Flat;
    tower.wall = Some(ADOBE.lighter(0.1));
    tower.storeys = Some(0);
    let mut belfry = mass(f, [0.8, 0.05, 0.95, 0.15], 0.3);
    belfry.y0 = 0.7;
    belfry.roof = Roof::Cone;
    belfry.pitch = Some(0.4);
    belfry.wall = Some(ADOBE.lighter(0.1));
    belfry.storeys = Some(1);
    let mut dome = mass(f, [0.8, 0.5, 0.9, 0.7], 0.2);
    dome.y0 = 0.55;
    dome.plan = Plan::Octagon;
    dome.roof = Roof::Cone;
    dome.pitch = Some(0.6);
    dome.storeys = Some(0);
    params(
        ADOBE,
        swatch::ROOF_BROWN,
        Some(swatch::GLASS),
        vec![range, porch, chapel, tower, belfry, dome],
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

/// A white mansion block with a blue-columned front portico and a lantern on its flat roof.
pub(super) fn colonnade_hall(f: Frame) -> BuildingParams {
    let mut block = mass(f, [0.0, 0.25, 1.0, 1.0], 0.75);
    block.roof = Roof::Flat;
    block.storeys = Some(2);
    let mut portico = mass(f, [0.05, 0.0, 0.95, 0.25], 0.6);
    portico.roof = Roof::Flat;
    portico.storeys = Some(0);
    portico.bands = Some(Bands {
        colours: vec![swatch::WHITE, swatch::DARK_BLUE],
        n: 13,
        across: f.ridge(true),
        check: false,
        rows: 0,
    });
    let mut lantern = mass(f, [0.4, 0.45, 0.6, 0.75], 0.1);
    lantern.y0 = 0.75;
    lantern.roof = Roof::Flat;
    lantern.storeys = Some(0);
    params(
        swatch::WHITE,
        swatch::CONCRETE,
        Some(swatch::DARK_BLUE),
        vec![block, portico, lantern],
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

/// Adds what kind `kind`'s masses cannot draw to `m`, spending what `site`'s budget has left
/// after them.
pub(super) fn extras(kind: Kind, f: Frame, site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else {
        return;
    };
    let mut budget = Budget(site.budget.saturating_sub(m.tris()));
    if kind == Kind::Mission {
        mission_arcade(f, bounds, &mut budget, m);
    }
}

/// The box of the frame rectangle `uv` from height share `y0` to `y1`.
fn region(f: Frame, bounds: Box3, uv: [f32; 4], y0: f32, y1: f32) -> Option<Box3> {
    let [x0, z0, x1, z1] = f.rect(uv);
    Box3::from_min_max(bounds.point_at([x0, y0, z0]), bounds.point_at([x1, y1, z1])).ok()
}

/// The mission's arcade along the front of its range, under the porch roof.
fn mission_arcade(f: Frame, bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let Some(b) = region(f, bounds, [0.0, 0.1, 0.7, 0.15], 0.0, 0.3) else {
        return;
    };
    let spec = Arcade {
        openings: 6,
        opening_share: 0.6,
        spring: 0.55,
        head: Head::Round,
        sill: 0.0,
    };
    let detail = Detail::from_budget(budget.0);
    m.try_add(budget, arcade(b, f.ridge(true), spec, detail, ADOBE));
}
