//! Landmark building kinds (#2334): a domed hall, a mission, a pyramid tower, a spired hall, a
//! colonnade hall and a rotunda.
//!
//! Each kind designs its masses like any other kind; [`extras`] then adds the pieces the
//! masses cannot draw (an arcade, a lattice base, slots) from the budget the masses leave.

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::arcade::{Arcade, Head, arcade};
use crate::parts::cable::strut;
use crate::parts::wall::Plan;
use crate::recipe::{Budget, Site};
use crate::solid::Solid;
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

/// The tower's base height, a share of the box's.
const TOWER_BASE: f32 = 0.15;
/// The tower's footprint, a share of the box each side.
const TOWER_RECT: [f32; 4] = [0.3, 0.3, 0.7, 0.7];
/// The tower's roof share of its height.
const TOWER_PITCH: f32 = 0.95;
/// The tower's steel grey; the lattice is a shade darker.
const TOWER_GREY: Colour = Colour::hex(0xa0_98_98);

/// A slim grey four-sided lattice tower tapering to a needle, on an open base on a plaza.
pub(super) fn pyramid_tower(f: Frame) -> BuildingParams {
    let mut plaza = mass(f, [0.0, 0.0, 1.0, 1.0], 0.05);
    plaza.roof = Roof::Flat;
    plaza.wall = Some(swatch::CONCRETE);
    plaza.roof_colour = Some(swatch::CONCRETE);
    plaza.storeys = Some(0);
    let mut tower = mass(f, TOWER_RECT, 1.0 - TOWER_BASE);
    tower.y0 = TOWER_BASE;
    tower.roof = Roof::Cone;
    tower.pitch = Some(TOWER_PITCH);
    tower.storeys = Some(0);
    params(TOWER_GREY, TOWER_GREY, None, vec![plaza, tower])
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
    match kind {
        Kind::Mission => mission_arcade(f, bounds, &mut budget, m),
        Kind::PyramidTower => tower_base(bounds, &mut budget, m),
        _ => {}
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

/// The tower's open lattice base (four raking legs and a ring), two dark slots high on its
/// front and back faces, and cross-braced lattice tiers standing just proud of its four faces.
fn tower_base(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let steel = TOWER_GREY.darker(0.25);
    let [w, _, l] = bounds.size();
    let half = 0.015 * w.min(l);
    let [t0, s0, t1, s1] = TOWER_RECT;
    let foot = |x: f32, z: f32| bounds.point_at([x, 0.05, z]);
    let head = |x: f32, z: f32| bounds.point_at([x, TOWER_BASE, z]);
    let mut legs = Model::new();
    for (fx, tx) in [(0.22, t0), (0.78, t1)] {
        for (fz, tz) in [(0.22, s0), (0.78, s1)] {
            legs.push(strut(foot(fx, fz), head(tx, tz), half, steel));
        }
    }
    m.try_add(budget, legs);
    let ring_y = f32::midpoint(0.05, TOWER_BASE);
    let at = |x: f32, z: f32| bounds.point_at([x, ring_y, z]);
    let lo = 0.26;
    let hi = 0.74;
    let mut ring = Model::new();
    for (a, b) in [
        ((lo, lo), (hi, lo)),
        ((hi, lo), (hi, hi)),
        ((hi, hi), (lo, hi)),
        ((lo, hi), (lo, lo)),
    ] {
        ring.push(strut(at(a.0, a.1), at(b.0, b.1), half, steel));
    }
    m.try_add(budget, ring);
    // Slots on the `-z` and `+z` faces, where the pyramid's half-width at their height is
    // `inset` short of the box centre.
    let roof_from = TOWER_BASE + (1.0 - TOWER_BASE) * (1.0 - TOWER_PITCH);
    let half_at = |y: f32| 0.2 * (1.0 - (y - roof_from) / (1.0 - roof_from));
    let mut slots = Model::new();
    for (y0, y1) in [(0.62, 0.66), (0.7, 0.74)] {
        let hw = half_at(y0);
        let d = 0.01;
        for (z0, z1) in [(0.5 - hw - d, 0.5 - hw + d), (0.5 + hw - d, 0.5 + hw + d)] {
            if let Ok(b) = Box3::from_min_max(
                bounds.point_at([0.49, y0, z0]),
                bounds.point_at([0.51, y1, z1]),
            ) {
                slots.add(Solid::box_(b), swatch::BLACK, Look::Flat);
            }
        }
    }
    m.try_add(budget, slots);
    // Cross-braced lattice standing just proud of each sloped face, tier by tier.
    let tiers = [0.2, 0.34, 0.48, 0.62, 0.76, 0.88];
    let proud = 0.006;
    let on_face = |face: usize, s: f32, y: f32| {
        let hw = half_at(y) + proud;
        let along = 0.5 + s * hw;
        let [x, z] = match face {
            0 => [along, 0.5 - hw],
            1 => [along, 0.5 + hw],
            2 => [0.5 - hw, along],
            _ => [0.5 + hw, along],
        };
        bounds.point_at([x, y, z])
    };
    let thin = 0.6 * half;
    let mut lattice = Model::new();
    for (&y0, &y1) in tiers.iter().zip(tiers.iter().skip(1)) {
        for face in 0..4 {
            lattice.push(strut(
                on_face(face, -1.0, y0),
                on_face(face, 1.0, y1),
                thin,
                steel,
            ));
            lattice.push(strut(
                on_face(face, 1.0, y0),
                on_face(face, -1.0, y1),
                thin,
                steel,
            ));
            lattice.push(strut(
                on_face(face, -1.0, y1),
                on_face(face, 1.0, y1),
                thin,
                steel,
            ));
        }
    }
    m.try_add(budget, lattice);
}
