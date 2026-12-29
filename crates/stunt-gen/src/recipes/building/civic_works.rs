//! Civic and pavilion building kinds (#3060): a setback tower of pale stone, a dark-red lodge
//! under green gables, twin ochre pavilions joined by a gabled middle, and a sound studio.

use crate::colour::swatch;
use crate::parts::front::Shape;
use crate::parts::roof::Roof;
use crate::parts::wall::Plan;
use crate::space::{Axis, Side};

use super::{Awning, Bands, BuildingParams, Emblem, Frame, mass, params};

/// A warm stone tower stepping in three tiers above a full-width base with copper-green roofs,
/// under an octagonal crown and a needle (#3060).
pub(super) fn setback_tower(f: Frame) -> BuildingParams {
    let tiers = [
        ([0.0, 0.0, 1.0, 1.0], 0.0, 0.15, 1),
        ([0.2, 0.35, 0.65, 0.65], 0.15, 0.35, 2),
        ([0.25, 0.35, 0.55, 0.65], 0.5, 0.25, 2),
    ];
    let mut masses = Vec::new();
    for &(uv, y0, h, storeys) in &tiers {
        let mut m = mass(f, uv, h);
        m.y0 = y0;
        m.roof = Roof::Flat;
        m.storeys = Some(storeys);
        masses.push(m);
    }
    if let Some(base) = masses.first_mut() {
        base.door = Some(swatch::GLASS);
        base.door_at = Some([0.4, 0.6, 0.9]);
    }
    let mut crown = mass(f, [0.3, 0.35, 0.5, 0.65], 0.15);
    crown.y0 = 0.75;
    crown.plan = Plan::Octagon;
    crown.roof = Roof::Cone;
    crown.pitch = Some(0.6);
    crown.storeys = Some(1);
    masses.push(crown);
    let mut needle = mass(f, [0.35, 0.45, 0.45, 0.55], 0.15);
    needle.y0 = 0.85;
    needle.plan = Plan::Octagon;
    needle.roof = Roof::Cone;
    needle.pitch = Some(0.95);
    needle.wall = Some(swatch::GOLD);
    needle.roof_colour = Some(swatch::GOLD);
    needle.storeys = Some(0);
    needle.blank = true;
    masses.push(needle);
    let roof = swatch::FOLIAGE_OLIVE.lighter(0.3);
    params(swatch::SAND, roof, Some(swatch::GLASS), masses)
}

/// A dark-red lodge on its own lawn: a gabled hall whose gable ends face the front and back,
/// with a lower gabled bay at each side (#3060).
pub(super) fn lodge(f: Frame) -> BuildingParams {
    let wall = swatch::DARK_RED.darker(0.2);
    let roof = swatch::FOLIAGE_OLIVE.lighter(0.15);
    let mut lawn = mass(f, [0.0, 0.0, 1.0, 1.0], 0.05);
    lawn.roof = Roof::Flat;
    lawn.wall = Some(swatch::GRASS);
    lawn.roof_colour = Some(swatch::GRASS);
    lawn.storeys = Some(0);
    lawn.open_ground = true;
    let mut hall = mass(f, [0.15, 0.1, 0.85, 0.9], 1.0);
    hall.roof = Roof::Gable;
    hall.ridge = Some(f.ridge(false));
    hall.pitch = Some(0.4);
    hall.storeys = Some(1);
    hall.door = Some(swatch::GLASS);
    hall.door_at = Some([0.4, 0.6, 0.55]);
    hall.emblem = Some(Emblem {
        shape: Shape::Diamond,
        colour: swatch::WHITE,
        at: [0.5, 0.8],
        size: 0.15,
    });
    let mut masses = vec![lawn, hall];
    for uv in [[0.05, 0.4, 0.15, 0.65], [0.85, 0.4, 0.95, 0.65]] {
        let mut bay = mass(f, uv, 0.7);
        bay.roof = Roof::Gable;
        bay.ridge = Some(f.ridge(true));
        bay.storeys = Some(1);
        masses.push(bay);
    }
    params(wall, roof, Some(swatch::GLASS), masses)
}

/// A studio's twin sound stages: two sand-walled vaults side by side under brown barrel roofs,
/// beside a low office that carries a painted billboard (#3060).
pub(super) fn studio(_f: Frame) -> BuildingParams {
    let s = Frame { front: Side::S };
    let mut masses = Vec::new();
    for uv in [[0.2, 0.0, 0.6, 1.0], [0.6, 0.0, 1.0, 1.0]] {
        let mut stage = mass(s, uv, 1.0);
        stage.roof = Roof::Barrel;
        stage.ridge = Some(Axis::Z);
        stage.pitch = Some(0.35);
        stage.storeys = Some(0);
        stage.door = Some(swatch::DARK_WOOD);
        stage.door_at = Some([0.25, 0.75, 0.6]);
        masses.push(stage);
    }
    let mut office = mass(s, [0.0, 0.15, 0.2, 0.85], 0.35);
    office.roof = Roof::Flat;
    office.storeys = Some(1);
    office.door = Some(swatch::DARK_WOOD);
    masses.push(office);
    let mut board = mass(s, [0.0, 0.3, 0.05, 0.7], 0.4);
    board.y0 = 0.35;
    board.roof = Roof::Flat;
    board.storeys = Some(0);
    board.bands = Some(Bands {
        colours: vec![
            swatch::BLACK,
            swatch::GREEN,
            swatch::BLUE,
            swatch::BLUE,
            swatch::WHITE,
            swatch::BLACK,
        ],
        n: 6,
        across: Axis::Y,
        check: false,
        rows: 0,
    });
    masses.push(board);
    params(
        swatch::SAND,
        swatch::ROOF_BROWN,
        Some(swatch::GLASS),
        masses,
    )
}

/// Twin ochre pavilions along the `-z` and `+z` edges, a gabled middle between them opening to a front
/// wall strip and a paved court (#3060). Drawn in raw `x`/`z` shares whatever the row's front:
/// the frame here stays south, so `[x0, z0, x1, z1]` is the row's shares as given.
pub(super) fn twin_pavilion(_f: Frame) -> BuildingParams {
    let s = Frame { front: Side::S };
    let pavilion_roof = swatch::FOLIAGE_OLIVE.lighter(0.3);
    let mut masses = Vec::new();
    for uv in [[0.0, 0.0, 0.75, 0.25], [0.0, 0.75, 0.75, 1.0]] {
        let mut pavilion = mass(s, uv, 0.75);
        pavilion.roof = Roof::Hip;
        pavilion.pitch = Some(0.35);
        pavilion.wall = Some(swatch::OCHRE);
        pavilion.roof_colour = Some(pavilion_roof);
        pavilion.storeys = Some(1);
        masses.push(pavilion);
        // A cupola on each pavilion.
        let [x0, z0, _, _] = uv;
        let near = z0 + 0.05;
        let mut cupola = mass(s, [x0 + 0.3, near, x0 + 0.45, near + 0.1], 0.3);
        cupola.y0 = 0.7;
        cupola.plan = Plan::Octagon;
        cupola.roof = Roof::Cone;
        cupola.pitch = Some(0.6);
        cupola.wall = Some(swatch::WALL);
        cupola.roof_colour = Some(pavilion_roof);
        cupola.storeys = Some(0);
        cupola.blank = true;
        masses.push(cupola);
    }
    let mut lean_to = mass(s, [0.0, 0.25, 0.5, 0.75], 0.6);
    lean_to.roof = Roof::Gable;
    lean_to.ridge = Some(Axis::Z);
    lean_to.wall = Some(swatch::WALL);
    lean_to.roof_colour = Some(swatch::ROOF_BROWN);
    lean_to.storeys = Some(1);
    masses.push(lean_to);
    let mut strip = mass(s, [0.5, 0.25, 0.75, 0.75], 0.4);
    strip.roof = Roof::Flat;
    strip.wall = Some(swatch::WALL);
    strip.roof_colour = Some(swatch::WALL);
    strip.storeys = Some(0);
    strip.blank = true;
    strip.door = Some(swatch::GLASS);
    strip.door_at = Some([0.1, 0.9, 0.9]);
    strip.awning = Some(Awning {
        colours: vec![swatch::RED, swatch::WHITE],
        stripes: 8,
        depth: 0.2,
        at: 0.9,
    });
    masses.push(strip);
    let mut paving = mass(s, [0.75, 0.0, 1.0, 1.0], 0.05);
    paving.roof = Roof::Flat;
    paving.wall = Some(swatch::ROAD);
    paving.roof_colour = Some(swatch::ROAD);
    paving.storeys = Some(0);
    paving.open_ground = true;
    masses.push(paving);
    let mut p = params(swatch::OCHRE, pavilion_roof, Some(swatch::GLASS), masses);
    p.storeys = 1;
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Model;
    use crate::recipe::{Recipe as _, Site};
    use crate::recipes::building::{Building, Kind, KindParams, Mass};

    /// Each tier of the setback tower is narrower in `x` than the one below, stands on it, and
    /// stays within its footprint, so the tower steps in twice over and stacks to the top.
    #[test]
    fn the_setback_tower_narrows_twice() {
        let d = setback_tower(Frame { front: Side::S });
        assert_eq!(d.masses.len(), 5);
        for pair in d.masses.windows(2).take(3) {
            let [below, above] = pair else { continue };
            let width = |m: &Mass| m.rect[2] - m.rect[0];
            assert!(
                width(above) < width(below),
                "{} narrows from {}",
                width(above),
                width(below)
            );
            assert!(
                (above.y0 - (below.y0 + below.h)).abs() < 1e-4,
                "the tiers stack: {} on {}",
                above.y0,
                below.y0 + below.h
            );
            assert!(
                above.rect[0] >= below.rect[0] - 1e-4
                    && above.rect[2] <= below.rect[2] + 1e-4
                    && above.rect[1] >= below.rect[1] - 1e-4
                    && above.rect[3] <= below.rect[3] + 1e-4,
                "the upper tier stands within the lower"
            );
        }
        let top = d.masses.last().expect("the top tier");
        assert!((top.y0 + top.h - 1.0).abs() < 1e-4, "stacks to the top");
    }

    /// The far rows' budgets still pay for the new kinds, not the fallback box.
    #[test]
    fn the_new_kinds_fit_their_budget() {
        for kind in [
            Kind::SetbackTower,
            Kind::Lodge,
            Kind::TwinPavilion,
            Kind::Studio,
        ] {
            for size in [[13.5, 30.0, 9.0], [30.0, 9.0, 20.0]] {
                for budget in [200, 2000] {
                    let p = KindParams {
                        kind,
                        front: None,
                        style: None,
                        features: Vec::new(),
                        at: None,
                        second: None,
                    };
                    let site = Site {
                        size,
                        seed: 1,
                        budget,
                    };
                    let mut m = Model::new();
                    Building::build(&p, &site, &mut m);
                    assert!(
                        m.tris() <= budget && m.tris() > 20,
                        "{kind:?} {size:?} budget {budget}: {} tris",
                        m.tris()
                    );
                }
            }
        }
    }
}
