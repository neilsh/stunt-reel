//! Designs for the facade kinds (#2565).

use super::{
    ASPHALT, Awning, Axis, BLUE, Bands, BuildingParams, DARK_BLUE, DARK_RED, DARK_WOOD, DIRT,
    Emblem, Frame, GOLD, GRASS, GREEN, Mass, ORANGE, RED, ROAD, ROCK, Rng, Roof, SAND, Site,
    Streams, Symbol, Trim, WHITE, WOOD, grid, mass, params, pick, snap, storeys,
};
use crate::colour::Colour;
use crate::parts::front::Shape;
use crate::parts::wall::{Plan, TaperSide};

/// The tower at the front end of a church's nave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EndTower {
    /// A square bell tower under a low cap.
    Belfry,
    /// A square tower under a tall spire.
    Spire,
    /// A tower at one front corner under an octagonal spire.
    CornerSpire,
}

/// A stone church with a pitched nave, two low aisles and a decorated entrance, behind the
/// `end` tower when there is one.
pub(super) fn church(f: Frame, end: Option<EndTower>, r: &mut Streams) -> BuildingParams {
    let corner = end == Some(EndTower::CornerSpire);
    let (wall, roof) = if corner {
        (WHITE.darker(0.08), DARK_RED)
    } else {
        pick(
            &mut r.tone,
            &[
                (ROCK, DARK_BLUE.darker(0.25)),
                (Colour::rgb(173, 156, 138), ASPHALT),
                (WHITE.darker(0.18), ROAD.darker(0.22)),
            ],
        )
    };
    // A corner tower's nave sits back and to one side of it, without aisles.
    let nave_uv = if corner {
        [0.0, 0.2, 0.75, 1.0]
    } else {
        [0.15, 0.0, 0.85, 1.0]
    };
    let mut nave = mass(f, nave_uv, 1.0);
    nave.roof = Roof::Gable;
    nave.ridge = Some(f.ridge(false));
    nave.pitch = Some(grid(&mut r.roof, 0.25, 0.4));
    if corner {
        // A shallower roof reads as flat from the ground.
        nave.pitch = Some(0.55);
    }
    nave.door = Some(DARK_WOOD);
    // The door's head stays below the window band's sill (0.38 of the wall), and the
    // diamond sits in the plain strip above the band's head (0.78), under the gable.
    nave.door_at = Some([0.35, 0.65, 0.35]);
    nave.emblem = Some(Emblem {
        shape: Shape::Diamond,
        colour: GOLD,
        at: [0.5, 0.88],
        size: 0.14,
    });
    let aisle_height = grid(&mut r.plan, 0.5, 0.65);
    let mut masses = vec![nave];
    let aisle_spans: [(f32, f32); 2] = if corner {
        [(0.0, 0.0); 2]
    } else {
        [(0.0, 0.15), (0.85, 1.0)]
    };
    for &(u0, u1) in aisle_spans.iter().filter(|(a, b)| b > a) {
        // Aisles run to the back wall, so the rear elevation has no cut-off notch.
        let mut aisle = mass(f, [u0, 0.2, u1, 1.0], aisle_height);
        aisle.roof = Roof::Hip;
        aisle.ridge = Some(f.ridge(false));
        aisle.pitch = Some(0.22);
        aisle.wall = Some(wall.darker(0.09));
        masses.push(aisle);
    }
    if let Some(end) = end {
        stand_tower(&mut masses, f, end, wall, r);
    }
    let mut church = params(wall, roof, Some(ASPHALT), masses);
    church.storeys = 1;
    church
}

/// Stands the `end` tower before the nave: the nave and aisles move back behind it and come
/// down below its top, and the door and the diamond move onto it.
fn stand_tower(masses: &mut Vec<Mass>, f: Frame, end: EndTower, wall: Colour, r: &mut Streams) {
    if end == EndTower::CornerSpire {
        // The nave already sits back and aside; it just comes down below the
        // corner tower, which carries the door and a round window over it.
        for m in masses.iter_mut() {
            m.h = snap(m.h * 0.55, 0.05, 1.0);
            m.blank |= m.door.is_some();
            m.door.take();
            m.emblem.take();
        }
        let uv = [0.75, 0.0, 1.0, 0.25];
        let mut tower = mass(f, uv, 0.60);
        tower.wall = Some(wall.darker(0.06));
        tower.storeys = Some(0);
        tower.blank = true;
        tower.door = Some(DARK_WOOD);
        tower.door_at = Some([0.3, 0.7, 0.38]);
        tower.emblem = Some(Emblem {
            shape: Shape::Disc,
            colour: BLUE,
            at: [0.5, 0.8],
            size: 0.28,
        });
        masses.push(tower);
        let mut spire = mass(f, uv, 0.40);
        spire.y0 = 0.60;
        spire.plan = Plan::Octagon;
        spire.roof = Roof::Cone;
        spire.pitch = Some(0.92);
        spire.wall = Some(wall.darker(0.12));
        spire.roof_colour = Some(WHITE);
        spire.storeys = Some(0);
        spire.blank = true;
        masses.push(spire);
        return;
    }
    let half = pick(&mut r.plan, &[0.15, 0.2]);
    let depth = grid(&mut r.plan, 0.15, 0.25);
    let nave_h = match end {
        EndTower::Belfry => grid(&mut r.plan, 0.7, 0.8),
        EndTower::Spire => grid(&mut r.plan, 0.5, 0.6),
        EndTower::CornerSpire => 0.55,
    };
    let mut door = None;
    let mut emblem = None;
    for m in masses.iter_mut() {
        let [u0, v0, u1, v1] = f.uv(m.rect);
        // The aisles start a step behind the nave's front.
        let v0 = if v0 > 0.0 { depth + 0.05 } else { depth };
        m.rect = f.rect([u0, v0, u1, v1]);
        m.h = snap(m.h * nave_h, 0.05, 1.0);
        // The tower would cut a nave window's sides off; the aisles keep theirs.
        m.blank |= m.door.is_some();
        door = m.door.take().or(door);
        emblem = m.emblem.take().or(emblem);
    }
    let top = match end {
        EndTower::Belfry => 1.0,
        EndTower::Spire => nave_h + 0.1,
        EndTower::CornerSpire => 0.60,
    };
    let uv = [0.5 - half, 0.0, 0.5 + half, depth];
    let mut tower = mass(f, uv, top);
    if end == EndTower::Belfry {
        tower.roof = pick(&mut r.roof, &[Roof::Cone, Roof::Gable]);
        tower.ridge = Some(f.ridge(false));
        tower.pitch = Some(0.2);
    }
    tower.wall = Some(wall.darker(0.06));
    tower.storeys = Some(0);
    tower.blank = true;
    tower.door = door;
    tower.door_at = Some([0.25, 0.75, 0.4]);
    tower.emblem = emblem.map(|e: Emblem| Emblem {
        at: [0.5, 0.75],
        ..e
    });
    masses.push(tower);
    if end == EndTower::Spire {
        let mut spire = mass(f, uv, 1.0 - top);
        spire.y0 = top;
        spire.plan = Plan::Octagon;
        spire.roof = Roof::Cone;
        spire.pitch = Some(0.92);
        spire.wall = Some(wall.darker(0.12));
        spire.storeys = Some(0);
        spire.blank = true;
        masses.push(spire);
    }
}

/// A pavilion: a stepped octagonal platform railed on all sides but the front, and a low post
/// with a bench round it under an open ogee dome of ribs with a finial.
pub(super) fn pavilion(f: Frame, r: &mut Streams) -> BuildingParams {
    let (stone, timber) = pick(
        &mut r.tone,
        &[
            (ROCK.darker(0.1), DARK_WOOD),
            (SAND.darker(0.2), DARK_RED),
            (ROAD, WOOD),
        ],
    );
    let octagon = |inset: f32, y0: f32, h: f32| {
        let mut m = mass(f, [inset, inset, 1.0 - inset, 1.0 - inset], h);
        m.y0 = y0;
        m.plan = Plan::Octagon;
        m.storeys = Some(0);
        m
    };
    let deck_top = 0.1;
    let mut deck = octagon(0.1, 0.05, deck_top - 0.05);
    deck.roof_colour = Some(SAND.darker(0.05));
    let mut bench = octagon(grid(&mut r.plan, 0.35, 0.4), deck_top, 0.05);
    bench.wall = Some(timber.darker(0.2));
    bench.roof_colour = Some(timber.lighter(0.2));
    let mut post = octagon(0.45, deck_top, grid(&mut r.plan, 0.4, 0.5));
    post.wall = Some(timber);
    post.roof = Roof::Cone;
    post.pitch = Some(0.2);
    post.roof_colour = Some(timber.darker(0.2));
    let mut ribs = octagon(0.1, deck_top, 1.0 - deck_top);
    ribs.wall = Some(WHITE.darker(0.1));
    ribs.roof_colour = Some(timber);
    ribs.trim = Some(Trim::Ribs);
    let mut rail = octagon(0.1, deck_top, 0.1);
    rail.wall = Some(WHITE.darker(0.1));
    rail.trim = Some(Trim::Railing);
    let masses = vec![octagon(0.0, 0.0, 0.05), deck, bench, post, ribs, rail];
    params(stone.darker(0.1), stone.lighter(0.1), None, masses)
}

/// A firehouse: two gabled engine bays side by side at one end, a flat-roofed wing at the other
/// and a slim tower with an octagonal lantern before the joint between them.
pub(super) fn firehouse(f: Frame, engine_bays: bool, r: &mut Streams) -> BuildingParams {
    if engine_bays {
        return engine_bay_firehouse(f);
    }
    let (brick, roof) = pick(
        &mut r.tone,
        &[
            (RED.darker(0.15), ROAD),
            (DARK_RED, ROCK.darker(0.2)),
            (RED.darker(0.25), ASPHALT),
        ],
    );
    let stone = SAND.darker(0.1);
    let left = r.plan.chance(0.5);
    // The rectangle over `u0..u1` from the bays' end, whichever that is.
    let span = |u0: f32, v0: f32, u1: f32, v1: f32| {
        if left {
            [u0, v0, u1, v1]
        } else {
            [1.0 - u1, v0, 1.0 - u0, v1]
        }
    };
    let bay_h = grid(&mut r.plan, 0.5, 0.6);
    let mut masses = Vec::new();
    for u in [0.0, 0.25] {
        let mut bay = mass(f, span(u, 0.1, u + 0.25, 1.0), bay_h);
        bay.roof = Roof::Gable;
        bay.ridge = Some(f.ridge(false));
        bay.pitch = Some(0.3);
        bay.storeys = Some(0);
        bay.blank = true;
        bay.door = Some(WHITE.darker(0.05));
        bay.door_at = Some([0.12, 0.88, 0.75]);
        masses.push(bay);
    }
    let wing_h = bay_h - 0.15;
    let mut wing = mass(f, span(0.5, 0.2, 1.0, 1.0), wing_h);
    wing.storeys = Some(1);
    // A pale cornice stands a step proud of the wing's front.
    let mut cornice = mass(f, span(0.55, 0.15, 1.0, 1.0), 0.05);
    cornice.y0 = wing_h;
    cornice.wall = Some(stone);
    cornice.storeys = Some(0);
    cornice.blank = true;
    let mut shaft = mass(f, span(0.5, 0.0, 0.65, 0.35), 0.7);
    shaft.storeys = Some(0);
    shaft.blank = true;
    shaft.roof_colour = Some(stone);
    // The lantern: dark louvres between pale rings, under a pointed cap.
    let mut lantern = mass(f, span(0.5, 0.0, 0.65, 0.35), 0.3);
    lantern.y0 = 0.7;
    lantern.plan = Plan::Octagon;
    lantern.roof = Roof::Cone;
    lantern.pitch = Some(0.45);
    lantern.storeys = Some(0);
    lantern.bands = Some(Bands {
        colours: vec![stone, ASPHALT, stone],
        n: 3,
        across: Axis::Y,
        check: false,
        rows: 0,
    });
    masses.extend([wing, cornice, shaft, lantern]);
    params(brick, roof, Some(ASPHALT), masses)
}

/// A fire station front: three wide pale engine-bay doors side by side under
/// gables and a pale band, a low grey-green roof, and a short octagonal bell
/// cupola on the ridge (its top reaches the box's top, as every tallest mass
/// does, but it is wide and low over the roof).
fn engine_bay_firehouse(f: Frame) -> BuildingParams {
    let brick = RED.darker(0.22);
    let roof = Colour::rgb(90, 120, 94);
    let stone = SAND.darker(0.1);
    let mut masses = Vec::new();
    for k in 0..3 {
        #[expect(clippy::cast_precision_loss, reason = "k is 0..3")]
        let u0 = 0.05 + 0.30 * k as f32;
        let mut bay = mass(f, [u0, 0.05, u0 + 0.30, 1.0], 0.70);
        bay.roof = Roof::Gable;
        bay.ridge = Some(f.ridge(false));
        bay.pitch = Some(0.28);
        bay.storeys = Some(0);
        bay.blank = true;
        bay.door = Some(WHITE.darker(0.06));
        bay.door_at = Some([0.14, 0.86, 0.72]);
        masses.push(bay);
    }
    // A pale band across the front, above the bay doors.
    let mut band = mass(f, [0.0, 0.0, 1.0, 0.05], 0.10);
    band.y0 = 0.45;
    band.wall = Some(stone);
    band.storeys = Some(0);
    band.blank = true;
    masses.push(band);
    // The short bell cupola on the ridge: pale rings round dark louvres
    // under a low cone cap, in the roof's grey-green.
    let mut cupola = mass(f, [0.45, 0.4, 0.55, 0.6], 0.20);
    cupola.y0 = 0.60;
    cupola.plan = Plan::Octagon;
    cupola.roof = Roof::Cone;
    cupola.pitch = Some(0.5);
    cupola.wall = Some(stone);
    cupola.roof_colour = Some(roof.darker(0.15));
    cupola.storeys = Some(0);
    cupola.bands = Some(Bands {
        colours: vec![stone, ASPHALT, stone],
        n: 3,
        across: Axis::Y,
        check: false,
        rows: 0,
    });
    masses.push(cupola);
    params(brick, roof, Some(ASPHALT), masses)
}

/// A tan hall along its box's longer side: a hipped tile roof with a bell turret, an open arched
/// porch round one end, arched windows down its long walls and a green double door in its front.
pub(super) fn arcade_hall(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (DIRT, crate::colour::swatch::BRICK),
            (SAND.darker(0.12), DARK_RED),
            (DIRT.darker(0.08), crate::colour::swatch::BRICK),
        ],
    );
    let stone = SAND.lighter(0.2);
    let [su, sv] = f.span(site.size);
    let deep = sv >= su;
    // `a` runs across the hall and `b` along it, from the end without the porch.
    let lay = |a0: f32, b0: f32, a1: f32, b1: f32| {
        if deep {
            [a0, b0, a1, b1]
        } else {
            [b0, a0, b1, a1]
        }
    };
    let (sides, end) = if deep {
        ([f.u_side(false), f.u_side(true)], f.back())
    } else {
        ([f.front, f.back()], f.u_side(true))
    };
    let eave = grid(&mut r.plan, 0.55, 0.65);
    let porch_at = 0.8;
    let mut hall = mass(f, lay(0.05, 0.0, 0.95, porch_at), eave);
    hall.storeys = Some(0);
    hall.door = Some(GREEN.darker(0.35));
    hall.door_at = Some([0.3, 0.7, 0.7]);
    // The sign patch, plain and thin, is the gap between the door's leaves.
    hall.sign = Some(GREEN.darker(0.65));
    hall.sign_at = Some([0.49, 0.0, 0.51, 0.7]);
    let mut cover = mass(f, lay(0.0, 0.0, 1.0, porch_at + 0.05), 0.2);
    cover.y0 = eave;
    cover.roof = Roof::Hip;
    cover.pitch = Some(0.85);
    cover.storeys = Some(0);
    // The bell turret stands on the ridge, towards the porch.
    let mut turret = mass(f, lay(0.4, 0.45, 0.6, 0.55), snap(0.9 - eave, 0.0, 1.0));
    turret.y0 = snap(eave + 0.1, 0.0, 1.0);
    turret.wall = Some(stone);
    turret.roof = Roof::Cone;
    turret.pitch = Some(0.55);
    turret.storeys = Some(0);
    turret.bands = Some(Bands {
        colours: vec![stone, stone, ASPHALT, stone],
        n: 4,
        across: Axis::Y,
        check: false,
        rows: 0,
    });
    let mut porch = mass(f, lay(0.05, porch_at, 0.95, 1.0), eave - 0.1);
    porch.wall = Some(stone);
    porch.trim = Some(Trim::ArchedPorch {
        out: end,
        arches: pick(&mut r.plan, &[2, 3]),
    });
    let mut porch_roof = mass(f, lay(0.05, porch_at, 0.95, 1.0), 0.15);
    porch_roof.y0 = eave - 0.1;
    porch_roof.roof = Roof::Shed;
    porch_roof.low = Some(end);
    porch_roof.pitch = Some(0.75);
    porch_roof.wall = Some(stone);
    porch_roof.storeys = Some(0);
    let mut masses = vec![hall, cover, porch, porch_roof, turret];
    let count = pick(&mut r.plan, &[3, 4, 5]);
    for (side, a0) in [(sides[0], 0.0), (sides[1], 0.95)] {
        // The door has the front to itself.
        if side == f.front {
            continue;
        }
        let mut row = mass(f, lay(a0, 0.05, a0 + 0.05, porch_at), eave);
        row.wall = Some(stone);
        row.trim = Some(Trim::ArchedWindows { out: side, count });
        masses.push(row);
    }
    params(wall, roof, None, masses)
}

/// A shopfront: a false front before a low body, two units, or one striped wall.
pub(super) fn shopfront(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (DIRT, DARK_RED),
            (WOOD, ASPHALT),
            (SAND, ROAD),
            (RED, ROAD),
            (BLUE, ASPHALT),
            (WHITE, DARK_BLUE),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE, ROAD]);
    let awnings = [
        vec![RED, WHITE],
        vec![GREEN, WHITE],
        vec![DARK_BLUE, WHITE],
        vec![ORANGE, WHITE],
        vec![GOLD],
    ];
    let h = site.size[1];
    let mut masses = Vec::new();
    let mut fronts = 1;
    match pick(&mut r.plan, &[0, 1, 2]) {
        // A false front before a lower roofed body.
        0 => {
            let depth = grid(&mut r.plan, 0.1, 0.15);
            let body_h = grid(&mut r.plan, 0.65, 0.8);
            let mut front = mass(f, [0.0, 0.0, 1.0, depth], 1.0);
            front.storeys = Some(storeys(h));
            let mut body = mass(f, [0.0, depth, 1.0, 1.0], body_h);
            body.roof = pick(&mut r.roof, &[Roof::Gable, Roof::Shed]);
            body.ridge = Some(f.ridge(true));
            body.low = Some(f.back());
            body.storeys = Some(storeys(h * body_h));
            masses.push(front);
            masses.push(body);
        }
        // Two units side by side, of different heights.
        1 => {
            let cut = grid(&mut r.plan, 0.4, 0.6);
            let low = grid(&mut r.plan, 0.7, 0.9);
            let (a, b) = if r.plan.chance(0.5) {
                (1.0, low)
            } else {
                (low, 1.0)
            };
            fronts = 2;
            for (lo, hi, height) in [(0.0, cut, a), (cut, 1.0, b)] {
                let mut unit = mass(f, [lo, 0.0, hi, 1.0], height);
                unit.storeys = Some(storeys(h * height));
                masses.push(unit);
            }
        }
        // One striped wall.
        _ => {
            let striped_h = grid(&mut r.plan, 0.7, 0.95);
            let mut striped = mass(f, [0.0, 0.0, 1.0, 1.0], striped_h);
            striped.bands = Some(Bands {
                colours: vec![wall, pick(&mut r.tone, &[WHITE, GOLD, DARK_RED, DARK_BLUE])],
                n: pick(&mut r.plan, &[5, 7]),
                across: Axis::X,
                check: false,
                rows: 0,
            });
            striped.storeys = Some(0);
            masses.push(striped);
        }
    }
    let symbol = pick(&mut r.sign, &[Symbol::Cart, Symbol::Cart, Symbol::Cup]);
    for m in masses.iter_mut().take(fronts) {
        m.door = Some(wall.darker(0.5));
        m.door_at = Some([0.35, 0.65, 0.6]);
        m.awning = Some(Awning {
            colours: pick(&mut r.tone, &awnings),
            stripes: 6,
            depth: 0.2,
            at: 0.55,
        });
        m.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, DARK_RED, DARK_BLUE]));
        m.symbol = Some(symbol);
        m.sign_at = Some([0.2, 0.7, 0.8, 0.9]);
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * 0.8);
    p
}

/// A cafe: a low building behind a patio of umbrellas, an open canopy, or a wide awning.
pub(super) fn cafe(f: Frame, site: &Site, parasols: bool, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (SAND, DARK_RED),
            (WHITE, ROAD),
            (WOOD, ASPHALT),
            (DIRT, DARK_WOOD),
            (ROCK, DARK_BLUE),
            (SAND, GREEN),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let awnings = [
        vec![RED, WHITE],
        vec![GREEN, WHITE],
        vec![DARK_BLUE, WHITE],
        vec![ORANGE, WHITE],
        vec![GOLD],
    ];
    let patios = [GREEN, SAND, ROAD];
    let umbrellas = [RED, BLUE, GREEN, GOLD, ORANGE];
    let h = site.size[1];
    let mut masses = Vec::new();
    match pick(&mut r.plan, &[0, 1, 2]) {
        // A low building behind a patio of umbrellas.
        0 => {
            let depth = grid(&mut r.plan, 0.4, 0.6);
            let back = 1.0 - depth;
            let building_h = grid(&mut r.plan, 0.4, 0.5);
            // The roof fills the box, so canopies stand lower than it.
            let top = if parasols { 1.0 } else { building_h };
            let mut building = mass(f, [0.0, back, 1.0, 1.0], top);
            building.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Gable, Roof::Hip]);
            building.ridge = Some(f.ridge(true));
            building.storeys = Some(storeys(h * building_h));
            building.door = Some(wall.darker(0.5));
            building.door_at = Some([0.4, 0.6, 0.55]);
            building.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, DARK_RED, DARK_BLUE]));
            building.symbol = Some(Symbol::Cup);
            building.sign_at = Some([0.25, 0.6, 0.75, 0.8]);
            masses.push(building);
            let patio_colour = pick(&mut r.tone, &patios);
            let mut patio = mass(f, [0.0, 0.0, 1.0, back], 0.05);
            patio.wall = Some(patio_colour);
            patio.roof_colour = Some(patio_colour);
            patio.storeys = Some(0);
            patio.open_ground = true;
            masses.push(patio);
            let n = pick(&mut r.plan, &[1u8, 2, 3]);
            let mut uw = grid(&mut r.plan, 0.1, 0.15);
            if parasols {
                uw = snap(uw * 1.6, 0.0, 1.0);
            }
            let uh = grid(&mut r.plan, 0.2, 0.3);
            for k in 0..n {
                let slot = (f32::from(k) + 0.5) / f32::from(n);
                let u0 = snap(slot - uw / 2.0, 0.0, 1.0 - uw);
                let v0 = snap((back - uw) / 2.0, 0.0, back - uw);
                let mut colour = pick(&mut r.tone, &umbrellas);
                // Gold canopies are lost against a sand patio.
                if parasols && colour == GOLD {
                    colour = BLUE;
                }
                let rim = if parasols { 0.45 } else { 0.05 };
                if parasols {
                    let mid = |c: f32| snap(c + uw / 2.0 - 0.025, 0.0, 0.95);
                    let (u, v) = (mid(u0), mid(v0));
                    let mut pole = mass(f, [u, v, u + 0.05, v + 0.05], rim);
                    pole.y0 = 0.05;
                    pole.wall = Some(ASPHALT);
                    pole.roof_colour = Some(ASPHALT);
                    pole.storeys = Some(0);
                    masses.push(pole);
                }
                let canopy_h = if parasols { 0.35 } else { uh };
                let mut umbrella = mass(f, [u0, v0, u0 + uw, v0 + uw], canopy_h);
                umbrella.y0 = rim;
                umbrella.plan = Plan::Octagon;
                umbrella.roof = Roof::Cone;
                umbrella.pitch = Some(0.9);
                umbrella.wall = Some(colour);
                umbrella.roof_colour = Some(colour);
                umbrella.storeys = Some(0);
                masses.push(umbrella);
            }
        }
        // An open canopy over a low counter.
        1 => {
            let counter_depth = grid(&mut r.plan, 0.4, 0.6);
            let mut counter = mass(f, [0.0, 0.0, 1.0, counter_depth], 0.3);
            counter.storeys = Some(0);
            counter.door = Some(wall.darker(0.5));
            counter.door_at = Some([0.35, 0.65, 0.5]);
            counter.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, DARK_RED]));
            counter.symbol = Some(Symbol::Cup);
            counter.sign_at = Some([0.05, 0.62, 0.95, 0.9]);
            let mut canopy = mass(f, [0.0, 0.0, 1.0, 1.0], 0.4);
            canopy.y0 = 0.6;
            canopy.roof = Roof::Hip;
            canopy.pitch = Some(0.4);
            canopy.roof_colour = Some(pick(&mut r.roof, &[RED, BLUE, DARK_RED]));
            canopy.storeys = Some(0);
            masses.push(counter);
            masses.push(canopy);
        }
        // A low block with a wide awning.
        _ => {
            let block_h = grid(&mut r.plan, 0.45, 0.65);
            let mut block = mass(f, [0.0, 0.0, 1.0, 1.0], block_h);
            block.roof = Roof::Flat;
            block.storeys = Some(storeys(h * block_h));
            block.door = Some(wall.darker(0.5));
            block.awning = Some(Awning {
                colours: pick(&mut r.tone, &awnings),
                stripes: 6,
                depth: 0.35,
                at: 0.5,
            });
            block.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, DARK_RED, DARK_BLUE]));
            block.symbol = Some(Symbol::Cup);
            block.sign_at = Some([0.25, 0.7, 0.75, 0.9]);
            masses.push(block);
        }
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * 0.4);
    p
}

/// A stone manor castle for a `corner_spire` row: a grass ground slab, a stone hall and a low
/// battlemented annex, and one eight-sided tower at the back's `u = 1` corner under a
/// red cone, the only mass reaching above 0.6 of the box.
fn manor_castle(f: Frame) -> BuildingParams {
    let mut ground = mass(f, [0.0, 0.0, 1.0, 1.0], 0.03);
    ground.wall = Some(GRASS);
    ground.roof_colour = Some(GRASS);
    ground.storeys = Some(0);
    ground.open_ground = true;
    let mut hall = mass(f, [0.2, 0.15, 0.85, 0.8], 0.52);
    hall.y0 = 0.03;
    hall.roof = Roof::Flat;
    hall.crenel = true;
    hall.roof_colour = Some(ROCK.darker(0.2));
    hall.windows = Some(ASPHALT);
    hall.storeys = Some(1);
    hall.door = Some(DARK_WOOD);
    hall.door_at = Some([0.42, 0.58, 0.72]);
    let mut annex = mass(f, [0.0, 0.4, 0.2, 0.75], 0.32);
    annex.y0 = 0.03;
    annex.roof = Roof::Flat;
    annex.crenel = true;
    annex.wall = Some(ROCK.darker(0.08));
    annex.roof_colour = Some(ROCK.darker(0.25));
    annex.windows = Some(ASPHALT);
    annex.storeys = Some(1);
    let mut tower = mass(f, [0.6, 0.6, 0.85, 0.85], 0.97);
    tower.y0 = 0.03;
    tower.plan = Plan::Octagon;
    tower.roof = Roof::Cone;
    tower.pitch = Some(0.22);
    tower.wall = Some(ROCK.darker(0.12));
    tower.roof_colour = Some(DARK_RED);
    tower.windows = Some(ASPHALT);
    tower.storeys = Some(2);
    let mut p = params(
        ROCK,
        DARK_RED,
        Some(ASPHALT),
        vec![ground, hall, annex, tower],
    );
    // The 0.03 ground slab and the heights standing on it sit between 0.05 grid steps.
    p.fine_plan = true;
    p
}

/// A castle: a centred keep with back towers, a back keep with gate towers, or a corner keep.
/// A `corner_spire` row takes the manor castle instead, and draws nothing here.
pub(super) fn castle(f: Frame, site: &Site, r: &mut Streams, manor: bool) -> BuildingParams {
    if manor {
        return manor_castle(f);
    }
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (ROCK, ROAD),
            (ROAD, ASPHALT),
            (SAND, DIRT),
            (DIRT, DARK_WOOD),
            (ROCK, DARK_BLUE),
            (SAND, ROAD),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.06));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let h = site.size[1];
    // A low ward and 0.5-high towers keep every tower below the keep, so a feature stands on
    // the keep rather than on a tower with no room in front of it.
    let base_h = 0.4;
    let tower_h = 0.5;
    let mut masses = Vec::new();
    let mut base = mass(f, [0.0, 0.0, 1.0, 1.0], base_h);
    base.crenel = true;
    base.storeys = if r.plan.chance(0.5) {
        Some(storeys(h * base_h))
    } else {
        Some(0)
    };
    base.door = Some(wall.darker(0.5));
    base.door_at = Some([0.4, 0.6, 0.6]);
    masses.push(base);
    let kw = grid(&mut r.plan, 0.3, 0.45);
    let kd = grid(&mut r.plan, 0.3, 0.45);
    let tw = grid(&mut r.plan, 0.15, 0.2);
    let (keep_uv, towers) = match pick(&mut r.plan, &[0, 1, 2]) {
        // A centred keep with towers at the back corners.
        0 => {
            let ku = snap((1.0 - kw) / 2.0, 0.0, 1.0 - kw);
            let kv = snap((1.0 - kd) / 2.0, 0.0, 1.0 - kd);
            (
                [ku, kv, ku + kw, kv + kd],
                vec![[0.0, 1.0 - tw, tw, 1.0], [1.0 - tw, 1.0 - tw, 1.0, 1.0]],
            )
        }
        // A keep at the back with towers flanking the front gate.
        1 => {
            let ku = snap((1.0 - kw) / 2.0, 0.0, 1.0 - kw);
            (
                [ku, 1.0 - kd, ku + kw, 1.0],
                vec![[0.0, 0.0, tw, tw], [1.0 - tw, 0.0, 1.0, tw]],
            )
        }
        // A keep in one corner with towers at the other three.
        _ => {
            let left = r.plan.chance(0.5);
            let front = r.plan.chance(0.5);
            let ku = if left { 0.0 } else { 1.0 - kw };
            let kv = if front { 0.0 } else { 1.0 - kd };
            let ou = if left { 1.0 - tw } else { 0.0 };
            let ov = if front { 1.0 - tw } else { 0.0 };
            let su = if left { 0.0 } else { 1.0 - tw };
            let sv = if front { 0.0 } else { 1.0 - tw };
            (
                [ku, kv, ku + kw, kv + kd],
                vec![
                    [ou, ov, ou + tw, ov + tw],
                    [su, ov, su + tw, ov + tw],
                    [ou, sv, ou + tw, sv + tw],
                ],
            )
        }
    };
    let mut keep = mass(f, keep_uv, 1.0 - base_h);
    keep.y0 = base_h;
    keep.roof = if r.roof.chance(0.4) {
        pick(&mut r.roof, &[Roof::Cone, Roof::Hip])
    } else {
        Roof::Flat
    };
    keep.crenel = keep.roof == Roof::Flat;
    keep.pitch = (keep.roof != Roof::Flat).then_some(0.45);
    keep.wall = Some(wall.darker(0.08));
    keep.windows = Some(ASPHALT);
    keep.storeys = Some(2);
    masses.push(keep);
    for uv in towers {
        let mut tower = mass(f, uv, tower_h);
        tower.y0 = base_h;
        tower.roof = Roof::Flat;
        tower.crenel = true;
        tower.wall = Some(wall.darker(0.2));
        tower.storeys = Some(0);
        masses.push(tower);
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * base_h);
    p
}

/// A soundstage: one tall plain box shed.
pub(super) fn soundstage(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    let wall = pick(&mut r.tone, &[SAND, DIRT]);
    let roof = pick(&mut r.tone, &[ASPHALT, ROAD, DARK_RED]);
    let mut main = mass(f, [0.0, 0.0, 1.0, 1.0], 0.9);
    main.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Barrel]);
    main.ridge = Some(f.ridge(true));
    main.storeys = Some(0);
    main.door = Some(wall.darker(0.6));
    main.door_at = Some([0.3, 0.7, 0.7]);
    let mut p = params(wall, roof, None, vec![main]);
    p.storeys = 0;
    p
}

/// Three western store fronts side by side under one porch roof: a gabled one in the middle
/// between two with flat false fronts.
pub(super) fn storefront_row(f: Frame, r: &mut Streams) -> BuildingParams {
    let [left, middle, right] = pick(
        &mut r.tone,
        &[
            [DARK_RED, SAND.darker(0.1), DARK_BLUE],
            [WOOD, WHITE.darker(0.15), RED.darker(0.2)],
            [BLUE.darker(0.2), DIRT, DARK_RED],
        ],
    );
    let porch = Awning {
        colours: vec![DARK_WOOD],
        stripes: 1,
        depth: 0.3,
        at: 0.55,
    };
    let low = grid(&mut r.plan, 0.65, 0.75);
    let mut masses = Vec::new();
    for (u0, u1, wall, h) in [
        (0.0, 0.3, left, low),
        (0.3, 0.7, middle, 1.0),
        (0.7, 1.0, right, low),
    ] {
        let mut unit = mass(f, [u0, 0.0, u1, 1.0], h);
        unit.wall = Some(wall);
        unit.storeys = Some(1);
        unit.door = Some(DARK_WOOD.darker(0.3));
        unit.awning = Some(porch.clone());
        if h >= 1.0 {
            unit.roof = Roof::Gable;
            unit.ridge = Some(f.ridge(false));
            unit.pitch = Some(0.3);
        }
        masses.push(unit);
    }
    params(left, ASPHALT, Some(ASPHALT), masses)
}

/// A police station: a two-storey block under a blue sign band with a white star, an engine bay
/// with a wide door beside it, and a low glazed wing behind.
pub(super) fn police_station(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (WHITE.darker(0.12), ASPHALT),
            (ROCK, ROAD),
            (SAND.darker(0.12), DARK_BLUE),
        ],
    );
    let levels = storeys(site.size[1]);
    let left = r.plan.chance(0.5);
    // The rectangle over `u0..u1` from the glazed wing's end, whichever that is.
    let span = |u0: f32, v0: f32, u1: f32, v1: f32| {
        if left {
            [u0, v0, u1, v1]
        } else {
            [1.0 - u1, v0, 1.0 - u0, v1]
        }
    };
    let split = grid(&mut r.plan, 0.6, 0.7);
    let mut block = mass(f, span(0.0, 0.0, split, 0.55), 1.0);
    block.storeys = Some(levels);
    block.door = Some(DARK_BLUE.darker(0.3));
    block.door_at = Some([0.38, 0.62, 0.4]);
    block.sign = Some(DARK_BLUE);
    block.sign_at = Some([0.1, 0.66, 0.9, 0.93]);
    block.symbol = Some(Symbol::Star);
    block.ink = Some(WHITE);
    let mut bay = mass(f, span(split, 0.1, 1.0, 0.55), grid(&mut r.plan, 0.5, 0.6));
    bay.storeys = Some(0);
    bay.blank = true;
    bay.door = Some(DARK_WOOD);
    bay.door_at = Some([0.12, 0.88, 0.75]);
    bay.roof_colour = Some(DARK_BLUE);
    let mut wing = mass(f, span(0.0, 0.55, split, 1.0), grid(&mut r.plan, 0.45, 0.5));
    wing.storeys = Some(1);
    wing.windows = Some(BLUE);
    wing.wall = Some(wall.darker(0.1));
    let mut p = params(wall, roof, Some(ASPHALT), vec![block, bay, wing]);
    p.storeys = levels;
    p
}

/// A factory: a low hall under a sawtooth roof, with a loading canopy along the front, or a low
/// block with a tapered wing at each end. The form comes from its own stream, so choosing it
/// leaves the tone, plan and roof draws untouched.
pub(super) fn factory(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (SAND, ASPHALT),
            (WHITE, ROAD),
            (DIRT, DARK_RED),
            (DARK_RED, ASPHALT),
            (RED, ROAD),
            (SAND, ROAD),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.05));
    let glass = BLUE;
    let mut form = Rng::new(site.seed, "form");
    if pick(&mut form, &[0, 1]) == 0 {
        return end_wings(f, wall, roof, glass, r);
    }
    // The hall is one low storey; the bays above it are the sawtooth's glazed faces and slopes.
    let base_h = grid(&mut r.plan, 0.3, 0.35);
    let bays = pick(&mut r.plan, &[4u8, 5, 6]);
    let pitch = grid(&mut r.roof, 0.2, 0.35);
    let mut base = mass(f, [0.0, 0.0, 1.0, 1.0], base_h);
    base.roof = Roof::Flat;
    base.storeys = Some(1);
    base.door = Some(wall.darker(0.5));
    base.door_at = Some([0.3, 0.7, 0.6]);
    let mut masses = vec![base];
    // One wedge a bay: its tall side is the glazed face and its slope falls to the front.
    for k in 0..bays {
        let v0 = snap(0.2 + 0.8 * f32::from(k) / f32::from(bays), 0.0, 1.0);
        let v1 = if k + 1 == bays {
            1.0
        } else {
            snap(0.2 + 0.8 * f32::from(k + 1) / f32::from(bays), 0.0, 1.0)
        };
        let mut bay = mass(f, [0.0, v0, 1.0, v1], 1.0 - base_h);
        bay.y0 = base_h;
        bay.roof = Roof::Shed;
        bay.pitch = Some(pitch);
        bay.low = Some(f.front);
        bay.wall = Some(glass);
        bay.storeys = Some(0);
        masses.push(bay);
    }
    let mut canopy = mass(f, [0.0, 0.0, 1.0, 0.2], 0.45);
    canopy.roof = Roof::Shed;
    canopy.pitch = Some(pitch);
    canopy.low = Some(f.front);
    canopy.wall = Some(wall.darker(0.1));
    canopy.storeys = Some(0);
    masses.push(canopy);
    params(wall, roof, Some(glass), masses)
}

/// The end-wing factory: a low central block with a narrower, flat-roofed tapered wing at each
/// end along the front axis (`u`). A wing tapers along `x` only, so its outer end is the narrow
/// one under a south or north front, and it tapers sideways under an east or west one.
fn end_wings(
    f: Frame,
    wall: Colour,
    roof: Colour,
    glass: Colour,
    r: &mut Streams,
) -> BuildingParams {
    let centre_h = grid(&mut r.plan, 0.55, 0.7);
    let wing_h = grid(&mut r.plan, 0.35, 0.5);
    let mut centre = mass(f, [0.3, 0.0, 0.7, 1.0], centre_h);
    centre.storeys = Some(1);
    centre.door = Some(wall.darker(0.5));
    centre.door_at = Some([0.3, 0.7, 0.6]);
    let mut masses = vec![centre];
    for (along, taper) in [([0.0, 0.3], TaperSide::X0), ([0.7, 1.0], TaperSide::X1)] {
        let mut wing = mass(f, [along[0], 0.2, along[1], 0.8], wing_h);
        wing.plan = Plan::Fan { taper };
        wing.roof = Roof::Flat;
        wing.wall = Some(wall.darker(0.12));
        wing.storeys = Some(1);
        masses.push(wing);
    }
    params(wall, roof, Some(glass), masses)
}

#[cfg(test)]
mod tests {
    use super::super::{Building, Kind, KindParams, Mass, Style, design};
    use super::*;
    use crate::colour::Colour;
    use crate::model::Model;
    use crate::recipe::Recipe as _;
    use crate::recipes::building::{DESIGN_MASSES, check_up_to};
    use crate::space::Side;

    /// A mass as the control test pins it: rect, base, height, roof, wall and storeys.
    type MassSummary = ([f32; 4], f32, f32, Roof, Option<Colour>, Option<u8>);

    fn factory_design(seed: u32, size: [f32; 3]) -> BuildingParams {
        let p = KindParams {
            kind: Kind::Factory,
            front: None,
            style: Some(Style::Industrial),
            features: Vec::new(),
            at: None,
            second: None,
        };
        let site = Site {
            size,
            seed,
            budget: 2000,
        };
        design(&p, &site)
    }

    fn taper_of(m: &Mass) -> TaperSide {
        match m.plan {
            Plan::Fan { taper } => taper,
            plan => panic!("expected a fan wing, got {plan:?}"),
        }
    }

    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "the box fractions compared here are exact snapped grid values"
    )]
    fn factory_seed_1730_takes_the_grounded_end_wing_form() {
        // Both front orientations: the wings stay at the ends along the front axis.
        for size in [[12.0, 7.0, 9.0], [9.0, 7.0, 12.0]] {
            let d = factory_design(1730, size);
            assert_eq!(d.masses.len(), 3, "centre block and two wings");
            let fans: Vec<&Mass> = d
                .masses
                .iter()
                .filter(|m| matches!(m.plan, Plan::Fan { .. }))
                .collect();
            assert_eq!(fans.len(), 2, "one tapered wing at each end");
            for wing in &fans {
                assert_eq!(wing.y0, 0.0, "wing grounded");
                assert_eq!(wing.roof, Roof::Flat, "wing roof flat");
                assert!(wing.h > 0.0, "wing has height");
                assert!(
                    wing.rect.iter().all(|v| (0.0..=1.0).contains(v)),
                    "wing rect {:?} inside the box",
                    wing.rect
                );
            }
            // One wing touches a low box edge, the other a high one, whichever axis the
            // front runs along.
            let at_low = fans
                .iter()
                .find(|w| w.rect[0] == 0.0 || w.rect[1] == 0.0)
                .expect("a low-end wing");
            let at_high = fans
                .iter()
                .find(|w| w.rect[2] == 1.0 || w.rect[3] == 1.0)
                .expect("a high-end wing");
            assert_eq!(taper_of(at_low), TaperSide::X0, "low wing tapers x0");
            assert_eq!(taper_of(at_high), TaperSide::X1, "high wing tapers x1");
            let centre = d
                .masses
                .iter()
                .find(|m| m.plan == Plan::Rect)
                .expect("a central block");
            assert!(
                (centre.rect[0] == 0.0 && centre.rect[2] == 1.0)
                    || (centre.rect[1] == 0.0 && centre.rect[3] == 1.0),
                "centre spans across the box between the wings: {:?}",
                centre.rect
            );
            assert_eq!(centre.y0, 0.0, "centre grounded");
            for wing in &fans {
                assert!(wing.h < centre.h, "wings sit below the centre block");
            }
            check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| panic!("{size:?}: {e}"));
            let p = KindParams {
                kind: Kind::Factory,
                front: None,
                style: Some(Style::Industrial),
                features: Vec::new(),
                at: None,
                second: None,
            };
            let site = Site {
                size,
                seed: 1730,
                budget: 2000,
            };
            let mut m = Model::new();
            Building::build(&p, &site, &mut m);
            assert!(m.tris() > 0 && m.tris() <= 2000, "built within budget");
        }
    }

    #[test]
    fn factory_sawtooth_form_is_the_unchanged_control() {
        // Seed 0 picks the sawtooth form; its design is pinned as it was before the
        // end-wing form existed, so the form stream must not shift any shared draw.
        let d = factory_design(0, [12.0, 7.0, 9.0]);
        assert_eq!(d.wall, Colour([140, 150, 169]));
        assert_eq!(d.roof_colour, Some(Colour([110, 118, 140])));
        assert_eq!(d.windows, Some(Colour([90, 160, 220])));
        assert_eq!(d.storeys, 1);
        assert_eq!(d.front, Side::S);
        assert!(
            d.masses.iter().all(|m| m.plan == Plan::Rect),
            "no fan wings in the sawtooth form"
        );
        let got: Vec<MassSummary> = d
            .masses
            .iter()
            .map(|m| (m.rect, m.y0, m.h, m.roof, m.wall, m.storeys))
            .collect();
        let want = vec![
            ([0.0, 0.0, 1.0, 1.0], 0.0, 0.35, Roof::Flat, None, Some(1)),
            (
                [0.0, 0.2, 1.0, 0.35],
                0.35,
                0.65,
                Roof::Barrel,
                Some(Colour([124, 133, 150])),
                Some(0),
            ),
            (
                [0.0, 0.35, 1.0, 0.450_000_02],
                0.35,
                0.65,
                Roof::Shed,
                Some(Colour([90, 160, 220])),
                Some(0),
            ),
            (
                [0.0, 0.450_000_02, 1.0, 0.6],
                0.35,
                0.65,
                Roof::Barrel,
                Some(Colour([115, 123, 139])),
                Some(0),
            ),
            (
                [0.0, 0.6, 1.0, 0.75],
                0.35,
                0.65,
                Roof::Barrel,
                Some(Colour([121, 129, 146])),
                Some(0),
            ),
            (
                [0.0, 0.75, 1.0, 0.85],
                0.35,
                0.65,
                Roof::Shed,
                Some(Colour([90, 160, 220])),
                Some(0),
            ),
            (
                [0.0, 0.85, 1.0, 1.0],
                0.35,
                0.65,
                Roof::Barrel,
                Some(Colour([114, 122, 137])),
                Some(0),
            ),
            (
                [0.0, 0.0, 1.0, 0.2],
                0.0,
                0.45,
                Roof::Barrel,
                Some(Colour([118, 126, 142])),
                Some(0),
            ),
        ];
        assert_eq!(got, want);
    }

    #[test]
    fn police_station_badges_its_block_and_keeps_the_wing_low() {
        for seed in 0..8 {
            let p = KindParams {
                kind: Kind::PoliceStation,
                front: None,
                style: None,
                features: Vec::new(),
                at: None,
                second: None,
            };
            let site = Site {
                size: [6.0, 4.5, 6.0],
                seed,
                budget: 2000,
            };
            let d = design(&p, &site);
            let [block, bay, wing] = &*d.masses else {
                panic!("seed {seed}: expected a block, a bay and a wing");
            };
            assert_eq!(block.symbol, Some(Symbol::Star), "seed {seed}");
            assert!(block.door.is_some() && bay.door.is_some(), "seed {seed}");
            assert!(bay.h < block.h && wing.h < block.h, "seed {seed}");
        }
    }

    #[test]
    fn storefront_row_has_three_porched_units_and_one_gable_in_the_middle() {
        for seed in 0..8 {
            let p = KindParams {
                kind: Kind::StorefrontRow,
                front: Some(Side::N),
                style: None,
                features: Vec::new(),
                at: None,
                second: None,
            };
            let site = Site {
                size: [7.32, 3.66, 1.83],
                seed,
                budget: 2000,
            };
            let d = design(&p, &site);
            let [left, middle, right] = &*d.masses else {
                panic!("seed {seed}: expected three units");
            };
            assert!(
                d.masses
                    .iter()
                    .all(|m| m.door.is_some() && m.awning.is_some()),
                "seed {seed}"
            );
            assert_eq!(middle.roof, Roof::Gable, "seed {seed}");
            assert_eq!([left.roof, right.roof], [Roof::Flat; 2], "seed {seed}");
            assert!(left.h < middle.h && right.h < middle.h, "seed {seed}");
            check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        }
    }

    #[test]
    fn the_soundstage_is_one_shed() {
        for seed in 0..4 {
            let p = KindParams {
                kind: Kind::Soundstage,
                front: Some(Side::S),
                style: None,
                features: Vec::new(),
                at: None,
                second: None,
            };
            let site = Site {
                size: [12.0, 7.0, 9.0],
                seed,
                budget: 2000,
            };
            let d = design(&p, &site);
            // A second mass inside the footprint shares its end planes, and one
            // inset to avoid that leaves a ledge showing at the wall top.
            assert_eq!(d.masses.len(), 1, "seed {seed}");
            check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        }
    }

    #[test]
    fn the_revised_kinds_design_valid_buildings() {
        for kind in [Kind::Soundstage, Kind::PoliceStation, Kind::Factory] {
            for seed in 0..3 {
                let p = KindParams {
                    kind,
                    front: None,
                    style: None,
                    features: Vec::new(),
                    at: None,
                    second: None,
                };
                let site = Site {
                    size: [12.0, 7.0, 9.0],
                    seed,
                    budget: 2000,
                };
                let d = design(&p, &site);
                check_up_to(&d, DESIGN_MASSES)
                    .unwrap_or_else(|e| panic!("{kind:?} seed {seed}: {e}"));
                let mut m = Model::new();
                Building::build(&p, &site, &mut m);
                assert!(m.tris() <= 2000, "{kind:?} seed {seed} is over budget");
            }
        }
    }
}
