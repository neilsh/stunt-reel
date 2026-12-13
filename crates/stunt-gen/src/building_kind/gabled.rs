//! Recipes for the gabled kinds (#2565).

use super::{
    ASPHALT, BLUE, BuildingParams, DARK_BLUE, DARK_RED, DARK_WOOD, DIRT, Frame, GOLD, ROAD, ROCK,
    Roof, SAND, Side, Site, Streams, Symbol, WHITE, WOOD, darker, grid, mass, params, pick,
    storeys,
};
use crate::parts::wall::Plan;

/// A cottage row's pastel walls, one per house.
const COTTAGE_WALLS: [[u8; 3]; 6] = [WHITE, SAND, GOLD, BLUE, DIRT, ROCK];

/// The wall the row starts at, and its shared roof.
const COTTAGE_SCHEMES: [(usize, [u8; 3]); 6] = [
    (0, DARK_RED),
    (1, ASPHALT),
    (2, DARK_WOOD),
    (3, ROAD),
    (4, DARK_RED),
    (5, ASPHALT),
];

/// The side `u`'s end faces: `u = 0` or `u = 1` along the frame's front.
const fn u_side(f: Frame, at_one: bool) -> Side {
    match (f.front, at_one) {
        (Side::S | Side::N, false) => Side::W,
        (Side::S | Side::N, true) => Side::E,
        (Side::E | Side::W, false) => Side::S,
        (Side::E | Side::W, true) => Side::N,
    }
}

/// A barn: a lone steep gable or barrel, one with a lean-to wing, or one with a rear shed.
pub(super) fn barn(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (WOOD, ROAD),
            (DARK_RED, ASPHALT),
            (DIRT, DARK_WOOD),
            (SAND, ROAD),
            (GOLD, DARK_WOOD),
            (WOOD, ASPHALT),
        ],
    );
    let wall = darker(wall, r.tone.range(0.0, 0.1));
    let form = pick(&mut r.roof, &[Roof::Barrel, Roof::Gable]);
    let pitch = grid(&mut r.roof, 0.3, 0.45);
    let door = darker(wall, 0.5);
    let mut masses = Vec::new();
    match pick(&mut r.plan, &[0, 1, 2]) {
        // A lone barn.
        0 => {
            let mut main = mass(f, [0.0, 0.0, 1.0, 1.0], 1.0);
            main.roof = form;
            main.ridge = Some(f.ridge(false));
            main.pitch = Some(pitch);
            main.door = Some(door);
            main.door_at = Some([0.3, 0.7, 0.6]);
            main.storeys = Some(0);
            masses.push(main);
        }
        // A barn with a lower lean-to along one side.
        1 => {
            let wing = grid(&mut r.plan, 0.2, 0.3);
            let mut main = mass(f, [wing, 0.0, 1.0, 1.0], 1.0);
            main.roof = form;
            main.ridge = Some(f.ridge(false));
            main.pitch = Some(pitch);
            main.door = Some(door);
            main.door_at = Some([0.3, 0.7, 0.6]);
            main.storeys = Some(0);
            masses.push(main);
            let mut lean = mass(f, [0.0, 0.0, wing, 1.0], 0.5);
            lean.roof = Roof::Shed;
            lean.pitch = Some(grid(&mut r.roof, 0.2, 0.3));
            lean.low = Some(u_side(f, false));
            lean.storeys = Some(0);
            masses.push(lean);
        }
        // A barn with a smaller shed behind it.
        _ => {
            let depth = grid(&mut r.plan, 0.55, 0.75);
            let inset = grid(&mut r.plan, 0.1, 0.25);
            let mut main = mass(f, [0.0, 0.0, 1.0, depth], 1.0);
            main.roof = form;
            main.ridge = Some(f.ridge(false));
            main.pitch = Some(pitch);
            main.door = Some(door);
            main.door_at = Some([0.3, 0.7, 0.6]);
            main.storeys = Some(0);
            masses.push(main);
            let mut shed = mass(
                f,
                [inset, depth, 1.0 - inset, 1.0],
                grid(&mut r.plan, 0.4, 0.6),
            );
            shed.roof = pick(&mut r.roof, &[Roof::Shed, Roof::Gable]);
            shed.ridge = Some(f.ridge(true));
            shed.low = Some(f.back());
            shed.pitch = Some(grid(&mut r.roof, 0.2, 0.3));
            shed.storeys = Some(0);
            masses.push(shed);
        }
    }
    if let Some(main) = masses.first_mut()
        && r.sign.chance(0.5)
    {
        main.sign = Some(pick(&mut r.sign, &[GOLD, WHITE, ASPHALT]));
        main.symbol = Some(Symbol::Crate);
        main.sign_at = Some([0.62, 0.62, 0.9, 0.8]);
    }
    params(wall, roof, None, masses)
}

/// A house: a gabled volume with a lower wing, a volume with a porch, or an L of two gables.
pub(super) fn house(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (SAND, DARK_RED),
            (WHITE, ASPHALT),
            (DIRT, DARK_WOOD),
            (WOOD, ROAD),
            (ROCK, ASPHALT),
            (DARK_RED, DARK_WOOD),
        ],
    );
    let wall = darker(wall, r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let h = site.size[1];
    let door = darker(wall, 0.45);
    let mut masses = Vec::new();
    match pick(&mut r.plan, &[0, 1, 2]) {
        // A main gabled volume with a lower wing beside it.
        0 => {
            let main_w = grid(&mut r.plan, 0.55, 0.7);
            let wing_h = grid(&mut r.plan, 0.55, 0.7);
            let mut main = mass(f, [0.0, 0.0, main_w, 1.0], 1.0);
            main.roof = Roof::Gable;
            main.ridge = Some(f.ridge(true));
            main.pitch = Some(grid(&mut r.roof, 0.3, 0.4));
            main.door = Some(door);
            main.door_at = Some([0.4, 0.6, 0.6]);
            masses.push(main);
            let mut wing = mass(f, [main_w, 0.0, 1.0, 1.0], wing_h);
            wing.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Shed]);
            wing.low = Some(f.front);
            wing.pitch = (wing.roof == Roof::Shed).then(|| grid(&mut r.roof, 0.2, 0.3));
            wing.storeys = Some(storeys(h * wing_h * 0.7));
            masses.push(wing);
        }
        // A main volume with a porch falling to the front.
        1 => {
            let mut main = mass(f, [0.0, 0.0, 1.0, 1.0], 1.0);
            main.roof = Roof::Gable;
            main.ridge = Some(f.ridge(true));
            main.pitch = Some(grid(&mut r.roof, 0.3, 0.4));
            masses.push(main);
            let mut porch = mass(f, [0.3, 0.0, 0.7, 0.2], grid(&mut r.plan, 0.3, 0.4));
            porch.roof = Roof::Shed;
            porch.low = Some(f.front);
            porch.pitch = Some(grid(&mut r.roof, 0.2, 0.3));
            porch.door = Some(door);
            porch.door_at = Some([0.3, 0.7, 0.6]);
            porch.storeys = Some(0);
            masses.push(porch);
        }
        // An L of two gabled volumes.
        _ => {
            let depth = grid(&mut r.plan, 0.45, 0.6);
            let wing_w = grid(&mut r.plan, 0.5, 0.7);
            let wing_h = grid(&mut r.plan, 0.6, 0.8);
            let mut front = mass(f, [0.0, 0.0, 1.0, depth], 1.0);
            front.roof = Roof::Gable;
            front.ridge = Some(f.ridge(true));
            front.pitch = Some(grid(&mut r.roof, 0.3, 0.4));
            front.door = Some(door);
            front.door_at = Some([0.4, 0.6, 0.6]);
            masses.push(front);
            let mut wing = mass(f, [0.0, depth, wing_w, 1.0], wing_h);
            wing.roof = Roof::Gable;
            wing.ridge = Some(f.ridge(false));
            wing.pitch = Some(grid(&mut r.roof, 0.3, 0.4));
            wing.storeys = Some(storeys(h * wing_h * 0.7));
            masses.push(wing);
        }
    }
    if let Some(main) = masses.first_mut()
        && r.sign.chance(0.6)
    {
        main.sign = Some(pick(&mut r.sign, &[DARK_WOOD, ASPHALT, GOLD]));
        main.symbol = Some(Symbol::H);
        main.sign_at = Some([0.64, 0.72, 0.9, 0.9]);
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * 0.8).max(2);
    p
}

/// Cottages: a straight row, a row with every second set back, or an L of two houses.
pub(super) fn cottages(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (start, roof) = pick(&mut r.tone, &COTTAGE_SCHEMES);
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let h = site.size[1];
    let mut masses = Vec::new();
    let form = pick(&mut r.plan, &[0, 1, 2]);
    if form == 2 {
        // Two houses in an L, sharing the front.
        let main_w = grid(&mut r.plan, 0.5, 0.65);
        let wing_d = grid(&mut r.plan, 0.45, 0.7);
        let wing_h = grid(&mut r.plan, 0.75, 0.95);
        let main_wall = COTTAGE_WALLS.get(start).copied().unwrap_or(WHITE);
        let wing_wall = COTTAGE_WALLS.get(start + 1).copied().unwrap_or(SAND);
        let mut main = mass(f, [0.0, 0.0, main_w, 1.0], 1.0);
        main.roof = Roof::Gable;
        main.ridge = Some(f.ridge(false));
        main.pitch = Some(grid(&mut r.roof, 0.3, 0.4));
        main.wall = Some(darker(main_wall, r.tone.range(0.0, 0.05)));
        main.roof_colour = Some(roof);
        main.door = Some(darker(main_wall, 0.45));
        main.door_at = Some([0.35, 0.65, 0.6]);
        masses.push(main);
        let mut wing = mass(f, [main_w, 0.0, 1.0, wing_d], wing_h);
        wing.roof = Roof::Gable;
        wing.ridge = Some(f.ridge(false));
        wing.pitch = Some(grid(&mut r.roof, 0.3, 0.4));
        wing.wall = Some(darker(wing_wall, r.tone.range(0.0, 0.05)));
        wing.roof_colour = Some(roof);
        wing.door = Some(darker(wing_wall, 0.45));
        wing.door_at = Some([0.35, 0.65, 0.6]);
        masses.push(wing);
    } else {
        // A straight row of three or four, or one with every second set back.
        let setback = form == 1;
        let count = pick(&mut r.plan, &[3usize, 4]);
        let mut cuts = vec![0.0];
        if count == 3 {
            cuts.push(grid(&mut r.plan, 0.3, 0.36));
            cuts.push(grid(&mut r.plan, 0.64, 0.7));
        } else {
            cuts.push(grid(&mut r.plan, 0.22, 0.28));
            cuts.push(grid(&mut r.plan, 0.47, 0.53));
            cuts.push(grid(&mut r.plan, 0.72, 0.78));
        }
        cuts.push(1.0);
        for k in 0..count {
            let u0 = cuts.get(k).copied().unwrap_or(0.0);
            let u1 = cuts.get(k + 1).copied().unwrap_or(1.0);
            let v0 = if setback && k % 2 == 1 {
                grid(&mut r.plan, 0.1, 0.2)
            } else {
                0.0
            };
            let tall = if k == 0 {
                1.0
            } else {
                grid(&mut r.plan, 0.75, 0.95)
            };
            let wall = darker(
                COTTAGE_WALLS
                    .get((start + k) % COTTAGE_WALLS.len())
                    .copied()
                    .unwrap_or(WHITE),
                r.tone.range(0.0, 0.05),
            );
            let mut m = mass(f, [u0, v0, u1, 1.0], tall);
            m.roof = Roof::Gable;
            m.ridge = Some(f.ridge(false));
            m.pitch = Some(grid(&mut r.roof, 0.3, 0.4));
            m.wall = Some(wall);
            m.roof_colour = Some(roof);
            m.door = Some(darker(wall, 0.45));
            m.door_at = Some([0.35, 0.65, 0.6]);
            masses.push(m);
        }
    }
    let wall = masses.first().and_then(|m| m.wall).unwrap_or(WHITE);
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * 0.6);
    p
}

/// A hut: a round octagonal thatch, a square one, or one with a low front porch.
pub(super) fn hut(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (WOOD, GOLD),
            (DIRT, DARK_WOOD),
            (SAND, WOOD),
            (DARK_WOOD, SAND),
            (WOOD, DIRT),
            (SAND, GOLD),
        ],
    );
    let wall = darker(wall, r.tone.range(0.0, 0.06));
    let pitch = grid(&mut r.roof, 0.35, 0.45);
    let door = darker(wall, 0.4);
    let mut masses = Vec::new();
    match pick(&mut r.plan, &[0, 0, 1, 2]) {
        // A round octagonal hut.
        0 => {
            let mut main = mass(f, [0.0, 0.0, 1.0, 1.0], 1.0);
            main.plan = Plan::Octagon;
            main.roof = Roof::Cone;
            main.pitch = Some(pitch);
            main.door = Some(door);
            main.door_at = Some([0.4, 0.6, 0.55]);
            main.storeys = Some(0);
            masses.push(main);
        }
        // A square hut.
        1 => {
            let mut main = mass(f, [0.0, 0.0, 1.0, 1.0], 1.0);
            main.roof = pick(&mut r.roof, &[Roof::Cone, Roof::Hip]);
            main.pitch = Some(pitch);
            main.door = Some(door);
            main.door_at = Some([0.4, 0.6, 0.55]);
            main.storeys = Some(0);
            masses.push(main);
        }
        // A hut with a low porch at the front.
        _ => {
            let mut main = mass(f, [0.0, 0.0, 1.0, 1.0], 1.0);
            main.roof = pick(&mut r.roof, &[Roof::Cone, Roof::Hip]);
            main.pitch = Some(pitch);
            main.storeys = Some(0);
            masses.push(main);
            let mut porch = mass(f, [0.35, 0.0, 0.65, 0.2], 0.25);
            porch.roof = Roof::Shed;
            porch.low = Some(f.front);
            porch.pitch = Some(grid(&mut r.roof, 0.2, 0.3));
            porch.door = Some(door);
            porch.door_at = Some([0.3, 0.7, 0.6]);
            porch.storeys = Some(0);
            masses.push(porch);
        }
    }
    params(wall, roof, None, masses)
}

/// Placeholder until the recipe lands (#2565 revision): reuses `barn`.
pub(super) fn stilt_huts(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    barn(f, site, r)
}

/// Placeholder until the recipe lands (#2565 revision): reuses `barn`.
pub(super) fn pier(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    barn(f, site, r)
}
