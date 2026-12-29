//! Designs for the gabled kinds (#2565).

use super::{
    ASPHALT, Axis, BLUE, Bands, BuildingParams, DARK_BLUE, DARK_RED, DARK_WOOD, DIRT, Frame, GOLD,
    Mass, ROAD, ROCK, Roof, SAND, Site, Streams, Symbol, Trim, WHITE, WOOD, grid, mass, params,
    pick, snap, storeys,
};
use crate::colour::{Colour, swatch};
use crate::parts::wall::Plan;
use crate::rng::Rng;

/// A cottage row's pastel walls, one per house.
const COTTAGE_WALLS: [Colour; 6] = [WHITE, SAND, GOLD, BLUE, DIRT, ROCK];

/// The wall the row starts at, and its shared roof.
const COTTAGE_SCHEMES: [(usize, Colour); 6] = [
    (0, DARK_RED),
    (1, ASPHALT),
    (2, DARK_WOOD),
    (3, ROAD),
    (4, DARK_RED),
    (5, ASPHALT),
];

/// An aircraft hangar: a shallow roof over a large sliding door in one end, or a rounder shell
/// whose door stands in a frame proud of the end wall.
/// When `open`, it is always the shallow roof, on side walls with both ends open.
pub(super) fn hangar(f: Frame, open: bool, site: &Site, r: &mut Streams) -> BuildingParams {
    // A stream of its own, so the shallow form's draws stay where they were.
    let mut shell = Rng::new(site.seed, "arch");
    if !open && shell.chance(0.6) {
        return hangar_shell(f, &mut shell);
    }
    let (wall, roof, door) = pick(
        &mut r.tone,
        &[
            (ROCK, Colour::rgb(154, 136, 136), DARK_BLUE),
            (
                Colour::rgb(165, 151, 133),
                Colour::rgb(140, 124, 126),
                ASPHALT,
            ),
            (ROAD, Colour::rgb(148, 132, 132), ASPHALT),
        ],
    );
    let mut shed = mass(f, [0.0, 0.0, 1.0, 1.0], 1.0);
    shed.roof = pick(&mut r.roof, &[Roof::Barrel, Roof::Barrel, Roof::Gable]);
    let pitch = grid(&mut r.roof, 0.22, 0.32);
    shed.pitch = Some(pitch);
    shed.ridge = Some(f.ridge(false));
    if open {
        shed.roof = Roof::Gable;
        shed.pitch = Some(0.28);
        return open_hangar(
            f,
            shed,
            0.65,
            SAND.darker(0.08),
            DARK_RED.darker(0.08),
            ASPHALT,
        );
    }
    shed.door = Some(door);
    shed.door_at = Some([0.14, 0.84, 0.88]);
    params(wall, roof, None, vec![shed])
}

/// The shallow hangar open right through: `shed`'s roof raised onto bayed side walls with a
/// raised central ridge monitor, and a sliding door leaf parked at each side of the front opening.
fn open_hangar(
    f: Frame,
    mut cover: Mass,
    eave: f32,
    wall: Colour,
    roof: Colour,
    door: Colour,
) -> BuildingParams {
    let eave = snap(eave, 0.5, 0.70);
    cover.y0 = eave;
    cover.h = 0.90 - eave;
    // All roof but a fascia board.
    cover.pitch = Some(0.88);
    cover.storeys = Some(0);
    cover.blank = true;
    // Raised clerestory / ridge monitor running along the roof crown above `eave`.
    let mut monitor = mass(f, [0.35, 0.15, 0.65, 0.85], 0.20);
    monitor.y0 = 0.80;
    monitor.roof = Roof::Gable;
    monitor.ridge = Some(f.ridge(false));
    monitor.pitch = Some(0.55);
    monitor.wall = Some(ASPHALT);
    monitor.roof_colour = Some(roof.darker(0.18));
    monitor.storeys = Some(0);
    monitor.blank = true;
    let part = |rect: [f32; 4], h: f32, colour: Colour| {
        let mut m = mass(f, rect, h);
        m.wall = Some(colour);
        m.roof_colour = Some(colour);
        m.storeys = Some(0);
        m.blank = true;
        m
    };
    let mut masses = vec![cover, monitor];
    for (side, leaf, pier) in [
        ([0.05, 0.10], [0.10, 0.20], [0.0, 0.05]),
        ([0.90, 0.95], [0.80, 0.90], [0.95, 1.0]),
    ] {
        masses.push(part([side[0], 0.0, side[1], 1.0], eave, wall));
        masses.push(part([leaf[0], 0.0, leaf[1], 0.05], eave - 0.05, door));
        masses.push(part(
            [pier[0], 0.35, pier[1], 0.65],
            eave,
            roof.darker(0.25),
        ));
    }
    params(wall, roof, None, masses)
}

/// A round-roofed hangar: a Quonset hut curving down nearly to the ground, or an arched shed
/// with windows along its sides.
///
/// The door stands in a frame proud of the end wall, since the wall under a round roof's eave is
/// too low for one.
fn hangar_shell(f: Frame, r: &mut Rng) -> BuildingParams {
    let (wall, roof, door) = pick(
        r,
        &[
            (ROCK, swatch::OLIVE_DRAB, ASPHALT),
            (SAND.darker(0.1), ROAD, DARK_WOOD),
            (ROAD, ROCK, DARK_BLUE),
            (WHITE.darker(0.12), DARK_RED, ASPHALT),
        ],
    );
    let quonset = r.chance(0.5);
    let mut shed = mass(f, [0.0, 0.05, 1.0, 1.0], 1.0);
    shed.roof = Roof::Barrel;
    shed.ridge = Some(f.ridge(false));
    let half = if quonset {
        shed.pitch = Some(grid(r, 0.7, 0.85));
        shed.storeys = Some(0);
        shed.blank = true;
        grid(r, 0.15, 0.2)
    } else {
        shed.pitch = Some(grid(r, 0.45, 0.55));
        grid(r, 0.25, 0.35)
    };
    let mut frame = mass(f, [0.5 - half, 0.0, 0.5 + half, 0.05], grid(r, 0.55, 0.7));
    frame.wall = Some(wall.darker(0.15));
    frame.door = Some(door);
    frame.door_at = Some([0.1, 0.9, 0.9]);
    frame.storeys = Some(0);
    frame.blank = true;
    params(wall, roof, Some(ASPHALT), vec![shed, frame])
}

/// An open shed: a gable roof on two solid long walls, open at both ends, with a ridge vent, or
/// with a cupola and an open lean-to along one side.
pub(super) fn open_shed(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (OLIVE_BOARD, OLIVE_BOARD.darker(0.15)),
            (DARK_RED, DARK_WOOD),
            (WOOD, DARK_RED),
            (ROCK, ASPHALT),
        ],
    );
    // A stream of its own, so the vented form's draws stay where they were.
    let mut form = Rng::new(site.seed, "form");
    if form.chance(0.5) {
        return aisled_shed(f, wall, roof, &mut form);
    }
    let eave = grid(&mut r.plan, 0.55, 0.65);
    let mut cover = mass(f, [0.0, 0.0, 1.0, 1.0], 0.95 - eave);
    cover.y0 = eave;
    cover.roof = Roof::Gable;
    cover.ridge = Some(f.ridge(false));
    // What is left of the height is the eaves' fascia board.
    cover.pitch = Some(0.9);
    cover.wall = Some(wall.darker(0.2));
    cover.storeys = Some(0);
    let mut vent = mass(f, [0.4, 0.2, 0.6, 0.8], 0.15);
    vent.y0 = 0.85;
    vent.roof = Roof::Gable;
    vent.ridge = Some(f.ridge(false));
    vent.pitch = Some(0.4);
    vent.wall = Some(wall.darker(0.35));
    vent.storeys = Some(0);
    let mut masses = vec![cover, vent];
    for u in [0.05, 0.9] {
        let mut side = mass(f, [u, 0.0, u + 0.05, 1.0], eave);
        side.roof_colour = Some(wall);
        side.storeys = Some(0);
        // A dark skirting board along the foot.
        side.bands = Some(Bands {
            colours: vec![wall.darker(0.3), wall, wall, wall, wall, wall],
            n: 6,
            across: Axis::Y,
            check: false,
            rows: 0,
        });
        masses.push(side);
    }
    params(wall, roof, None, masses)
}

/// An open shed with a cupola on its ridge and a lean-to on posts along one side; its other long
/// wall has windows.
fn aisled_shed(f: Frame, wall: Colour, roof: Colour, r: &mut Rng) -> BuildingParams {
    let left = r.chance(0.5);
    let span = |u0: f32, v0: f32, u1: f32, v1: f32| {
        if left {
            [u0, v0, u1, v1]
        } else {
            [1.0 - u1, v0, 1.0 - u0, v1]
        }
    };
    let trim = WHITE.darker(0.1);
    let eave = grid(r, 0.5, 0.55);
    let mut cover = mass(f, span(0.0, 0.0, 0.7, 1.0), 0.85 - eave);
    cover.y0 = eave;
    cover.roof = Roof::Gable;
    cover.ridge = Some(f.ridge(false));
    cover.pitch = Some(0.85);
    cover.wall = Some(wall.darker(0.2));
    cover.storeys = Some(0);
    let mut aisle = mass(f, span(0.7, 0.0, 1.0, 1.0), 0.15);
    aisle.y0 = eave - 0.15;
    aisle.roof = Roof::Shed;
    aisle.low = Some(f.u_side(left));
    aisle.pitch = Some(0.7);
    aisle.wall = Some(trim);
    aisle.storeys = Some(0);
    let mut cupola = mass(f, span(0.25, 0.4, 0.45, 0.6), 0.25);
    cupola.y0 = 0.75;
    cupola.roof = Roof::Hip;
    cupola.pitch = Some(0.4);
    cupola.wall = Some(trim);
    cupola.storeys = Some(0);
    let mut masses = vec![cover, aisle, cupola];
    for (u, windowed) in [(0.0, true), (0.65, false)] {
        let mut side = mass(f, span(u, 0.0, u + 0.05, 1.0), eave);
        side.roof_colour = Some(wall);
        side.storeys = Some(u8::from(windowed));
        side.windows = windowed.then_some(swatch::GLASS);
        masses.push(side);
    }
    for v in [0.0, 0.5, 0.95] {
        let mut post = mass(f, span(0.95, v, 1.0, v + 0.05), eave - 0.15);
        post.wall = Some(trim);
        post.storeys = Some(0);
        masses.push(post);
    }
    params(wall, roof, None, masses)
}

/// An open shed's olive boards, which no swatch names; a sandier olive snaps to a tan on the
/// island.
const OLIVE_BOARD: Colour = Colour::rgb(140, 128, 68);

/// A ridge tent in pale canvas.
pub(super) fn tent(f: Frame, r: &mut Streams) -> BuildingParams {
    // Warmer pale tones, such as `swatch::WALL`, snap to a peach on the island.
    let canvas = pick(
        &mut r.tone,
        &[WHITE.darker(0.04), WHITE.darker(0.1), SAND.lighter(0.4)],
    );
    let canvas = canvas.darker(r.tone.range(0.0, 0.03));
    let mut body = mass(f, [0.0, 0.0, 1.0, 1.0], 1.0);
    body.trim = Some(Trim::Tent {
        strips: pick(&mut r.plan, &[3, 5, 7]),
    });
    body.wall = Some(canvas.darker(0.18));
    body.roof_colour = Some(canvas);
    params(canvas.darker(0.18), canvas, None, vec![body])
}

/// A bar: a brown hall under a low gable, a door beside a lit window, and a neon cocktail glass
/// on a board hanging out from the front.
pub(super) fn bar(f: Frame, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (WOOD.darker(0.1), DARK_WOOD.darker(0.1)),
            (DARK_WOOD, ROAD),
            (swatch::BRICK, ASPHALT),
        ],
    );
    let left = r.plan.chance(0.5);
    let mut hall = mass(f, [0.0, 0.2, 1.0, 1.0], 0.9);
    hall.roof = Roof::Gable;
    hall.ridge = Some(f.ridge(false));
    hall.pitch = Some(grid(&mut r.roof, 0.1, 0.2));
    hall.storeys = Some(0);
    hall.blank = true;
    hall.door = Some(swatch::BLACK);
    // The window's glass is the sign patch, plain.
    hall.sign = Some(GOLD);
    let (door, window) = if left {
        ([0.5, 0.75], [0.2, 0.38])
    } else {
        ([0.25, 0.5], [0.62, 0.8])
    };
    hall.door_at = Some([door[0], door[1], 0.6]);
    hall.sign_at = Some([window[0], 0.32, window[1], 0.58]);
    // Over the window, clear of the door's head.
    let u0 = if left { 0.1 } else { 0.8 };
    let mut sign = mass(f, [u0, 0.0, u0 + 0.1, 0.2], 0.55);
    sign.y0 = 0.45;
    sign.wall = Some(swatch::BLACK);
    sign.roof_colour = Some(ROAD);
    sign.trim = Some(Trim::CocktailSign);
    params(wall, roof, None, vec![hall, sign])
}

/// A silo's wall, hoops and cap, each drawn by the seed.
const SILO_SCHEMES: [(Colour, Colour); 4] = [
    (ROCK, ROAD),
    (SAND, DARK_RED),
    (WHITE, ASPHALT),
    (DIRT, DARK_WOOD),
];

/// A silo's round tank over `uv`, `h` tall under a cone of `pitch`, hooped in a darker tone.
fn tank(f: Frame, uv: [f32; 4], h: f32, pitch: f32, r: &mut Rng) -> Mass {
    let (wall, roof) = pick(r, &SILO_SCHEMES);
    let mut m = mass(f, uv, h);
    m.plan = Plan::Octagon;
    m.roof = Roof::Cone;
    m.pitch = Some(pitch);
    m.wall = Some(wall);
    m.roof_colour = Some(roof);
    m.storeys = Some(0);
    let hoop = wall.darker(0.25);
    m.bands = Some(Bands {
        colours: vec![wall, wall, wall, hoop],
        n: pick(r, &[11, 15, 19]),
        across: Axis::Y,
        check: false,
        rows: 0,
    });
    m
}

/// A silo: a hooped round tank under a cone, or under a shallow cap with a vent on it.
pub(super) fn silo(f: Frame, r: &mut Streams) -> BuildingParams {
    let vented = r.plan.chance(0.5);
    let mut masses = Vec::new();
    if vented {
        let shoulder = grid(&mut r.plan, 0.9, 0.95);
        let drum = tank(f, [0.0, 0.0, 1.0, 1.0], shoulder, 0.12, &mut r.tone);
        let mut vent = mass(f, [0.3, 0.3, 0.7, 0.7], 1.0 - (shoulder - 0.05));
        vent.y0 = shoulder - 0.05;
        vent.plan = Plan::Octagon;
        vent.roof = Roof::Cone;
        vent.pitch = Some(0.5);
        vent.wall = drum.wall.map(|c| c.darker(0.1));
        vent.roof_colour = drum.roof_colour;
        vent.storeys = Some(0);
        masses.push(drum);
        masses.push(vent);
    } else {
        let pitch = grid(&mut r.roof, 0.1, 0.2);
        masses.push(tank(f, [0.0, 0.0, 1.0, 1.0], 1.0, pitch, &mut r.tone));
    }
    let (wall, roof) = masses.first().map_or((ROCK, ROAD), |m| {
        (m.wall.unwrap_or(ROCK), m.roof_colour.unwrap_or(ROAD))
    });
    params(wall, roof, None, masses)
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
    let wall = wall.darker(r.tone.range(0.0, 0.1));
    let form = pick(&mut r.roof, &[Roof::Barrel, Roof::Gable]);
    let pitch = grid(&mut r.roof, 0.3, 0.45);
    let door = wall.darker(0.5);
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
            lean.low = Some(f.u_side(false));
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

/// A house with deep eaves ([`super::Feature::DeepEaves`]): pale walls set back 0.15 of
/// the footprint on every side, up to three quarters of the height, under a low dark-red hip
/// roof whose eaves span the whole footprint. Two masses only, so it stays well within budget.
fn deep_eaves_house(f: Frame) -> BuildingParams {
    let mut walls = mass(f, [0.15, 0.15, 0.85, 0.85], 0.75);
    walls.roof = Roof::Flat;
    walls.pitch = Some(0.0);
    walls.wall = Some(ROCK);
    walls.roof_colour = Some(ROCK);
    walls.door = Some(ROCK.darker(0.45));
    walls.door_at = Some([0.4, 0.6, 0.36]);
    let mut cover = mass(f, [0.0, 0.0, 1.0, 1.0], 0.25);
    cover.y0 = 0.75;
    cover.roof = Roof::Hip;
    // All roof but a thin fascia at the eave.
    cover.pitch = Some(0.9);
    cover.wall = Some(DARK_RED);
    cover.roof_colour = Some(DARK_RED);
    cover.storeys = Some(0);
    cover.blank = true;
    let mut p = params(ROCK, DARK_RED, Some(ASPHALT), vec![walls, cover]);
    p.storeys = 1;
    p
}

/// A house: a gabled volume with a lower wing, a volume with a porch, or an L of two gables;
/// with `deep_eaves`, walls set back under wide eaves instead.
pub(super) fn house(f: Frame, deep_eaves: bool, site: &Site, r: &mut Streams) -> BuildingParams {
    if deep_eaves {
        return deep_eaves_house(f);
    }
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
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let h = site.size[1];
    let door = wall.darker(0.45);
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
        main.wall = Some(main_wall.darker(r.tone.range(0.0, 0.05)));
        main.roof_colour = Some(roof);
        main.door = Some(main_wall.darker(0.45));
        main.door_at = Some([0.35, 0.65, 0.6]);
        masses.push(main);
        let mut wing = mass(f, [main_w, 0.0, 1.0, wing_d], wing_h);
        wing.roof = Roof::Gable;
        wing.ridge = Some(f.ridge(false));
        wing.pitch = Some(grid(&mut r.roof, 0.3, 0.4));
        wing.wall = Some(wing_wall.darker(r.tone.range(0.0, 0.05)));
        wing.roof_colour = Some(roof);
        wing.door = Some(wing_wall.darker(0.45));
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
        for (k, w) in cuts.windows(2).enumerate() {
            let &[u0, u1] = w else { continue };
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
            let wall = COTTAGE_WALLS
                .get((start + k) % COTTAGE_WALLS.len())
                .copied()
                .unwrap_or(WHITE)
                .darker(r.tone.range(0.0, 0.05));
            let mut m = mass(f, [u0, v0, u1, 1.0], tall);
            m.roof = Roof::Gable;
            m.ridge = Some(f.ridge(false));
            m.pitch = Some(grid(&mut r.roof, 0.3, 0.4));
            m.wall = Some(wall);
            m.roof_colour = Some(roof);
            m.door = Some(wall.darker(0.45));
            m.door_at = Some([0.35, 0.65, 0.6]);
            masses.push(m);
        }
    }
    let wall = masses.first().and_then(|m| m.wall).unwrap_or(WHITE);
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * 0.6);
    p
}

/// Two houses apart on a lawn, one long across the back and one end-on at the front, so their
/// ridges cross.
pub(super) fn house_pair(f: Frame) -> BuildingParams {
    let mut lawn = mass(f, [0.0, 0.0, 1.0, 1.0], 0.05);
    lawn.roof = Roof::Flat;
    lawn.wall = Some(swatch::GRASS);
    lawn.roof_colour = Some(swatch::GRASS);
    lawn.storeys = Some(0);
    lawn.blank = true;
    lawn.open_ground = true;
    let mut masses = vec![lawn];
    for (uv, along_u, wall, roof) in [
        ([0.55, 0.5, 0.95, 0.75], true, WHITE, DARK_RED),
        ([0.25, 0.05, 0.5, 0.4], false, SAND, ASPHALT),
    ] {
        let mut house = mass(f, uv, 0.95);
        house.y0 = 0.05;
        house.on_slab = true;
        house.roof = Roof::Gable;
        house.ridge = Some(f.ridge(along_u));
        house.pitch = Some(0.35);
        house.wall = Some(wall);
        house.roof_colour = Some(roof);
        house.door = Some(wall.darker(0.45));
        house.door_at = Some([0.4, 0.6, 0.6]);
        masses.push(house);
    }
    let mut p = params(WHITE, DARK_RED, Some(DARK_BLUE), masses);
    p.storeys = 1;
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
    let wall = wall.darker(r.tone.range(0.0, 0.06));
    let pitch = grid(&mut r.roof, 0.35, 0.45);
    let door = wall.darker(0.4);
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

/// A raised deck's params: its masses stand over open water, which the island draws.
fn open_water(mut p: BuildingParams) -> BuildingParams {
    p.open_under = true;
    p.fine_plan = true;
    p
}

/// A thin post `plan` wide and deep from the ground up to `top`, at `[u, v]`.
fn post(f: Frame, at: [f32; 2], plan: [f32; 2], top: f32, colour: Colour) -> Mass {
    let [u, v] = at;
    let [width, depth] = plan;
    let mut m = mass(f, [u, v, u + width, v + depth], top);
    m.roof = Roof::Flat;
    m.wall = Some(colour);
    m.roof_colour = Some(colour);
    m.storeys = Some(0);
    m
}

/// A raised deck's top and underside, in box-height shares.
#[derive(Clone, Copy, Debug)]
struct DeckLevels {
    /// Where the buildings above it stand.
    top: f32,
    /// Where its posts meet it.
    under: f32,
}

/// The deck over `uv` and the posts at `at`, each from the ground to its underside.
///
/// This is the mass-level counterpart of [`crate::parts::stilts::stilted_deck`]: that helper
/// spaces its own posts evenly, which would move the two designs' explicit positions.
fn raised_deck(
    f: Frame,
    uv: [f32; 4],
    levels: DeckLevels,
    at: &[[f32; 2]],
    plan: [f32; 2],
    post_colour: Colour,
    timber: Colour,
) -> (Mass, Vec<Mass>) {
    let mut deck = mass(f, uv, levels.top - levels.under);
    deck.y0 = levels.under;
    deck.roof = Roof::Flat;
    deck.wall = Some(timber);
    deck.roof_colour = Some(timber.darker(0.2));
    deck.storeys = Some(0);
    let posts = at
        .iter()
        .map(|&p| post(f, p, plan, levels.under, post_colour))
        .collect();
    (deck, posts)
}

/// Two small huts on short stilts beside a pier.
pub(super) fn stilt_huts(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (WOOD, DARK_WOOD),
            (DARK_WOOD, SAND),
            (SAND, DARK_WOOD),
            (DIRT, ROAD),
            (ROCK, ASPHALT),
            (WHITE, ROAD),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let timber = pick(&mut r.tone, &[WOOD, DARK_WOOD]);
    let post_colour = timber.darker(0.25);
    let deck_under = 0.25;
    let deck_top = 0.30;
    let door = wall.darker(0.45);
    let mut masses = Vec::new();
    // The deck, two huts and four posts fill the mass cap.
    let (deck, posts) = raised_deck(
        f,
        [0.0, 0.0, 1.0, 1.0],
        DeckLevels {
            top: deck_top,
            under: deck_under,
        },
        &[[0.056, 0.0], [0.056, 0.929], [0.889, 0.0], [0.889, 0.929]],
        [0.056, 0.071],
        post_colour,
        timber,
    );
    masses.push(deck);
    for uv in [[0.056, 0.071, 0.444, 0.929], [0.556, 0.071, 0.944, 0.929]] {
        let mut hut = mass(f, uv, 1.0 - deck_top);
        hut.y0 = deck_top;
        hut.roof = Roof::Gable;
        hut.ridge = Some(f.ridge(false));
        hut.pitch = Some(grid(&mut r.roof, 0.3, 0.45));
        hut.door = Some(door);
        hut.door_at = Some([0.4, 0.6, 0.6]);
        hut.storeys = Some(1);
        masses.push(hut);
    }
    // Two posts under each hut's outer edge, from the ground to the deck.
    masses.extend(posts);
    open_water(params(wall, roof, None, masses))
}

/// A fishing pier: a long deck on posts, a building at one end and a shelter at the other.
pub(super) fn pier(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (WOOD, DARK_WOOD),
            (DARK_WOOD, SAND),
            (SAND, DARK_WOOD),
            (DIRT, ROAD),
            (ROCK, ASPHALT),
            (WHITE, ROAD),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let timber = pick(&mut r.tone, &[WOOD, DARK_WOOD]);
    let post_colour = timber.darker(0.25);
    let deck_under = 0.25;
    let deck_top = 0.30;
    let door = wall.darker(0.45);
    let mut masses = Vec::new();
    // The deck, two buildings and four posts fill the mass cap.
    let (deck, posts) = raised_deck(
        f,
        [0.0, 0.0, 1.0, 1.0],
        DeckLevels {
            top: deck_top,
            under: deck_under,
        },
        &[[0.0, 0.0], [0.0, 0.75], [0.944, 0.0], [0.944, 0.75]],
        [0.056, 0.25],
        post_colour,
        timber,
    );
    masses.push(deck);
    // The building at the back end of the deck.
    let mut building = mass(f, [0.611, 0.0, 1.0, 1.0], 1.0 - deck_top);
    building.y0 = deck_top;
    building.roof = Roof::Gable;
    building.ridge = Some(f.ridge(false));
    building.pitch = Some(grid(&mut r.roof, 0.3, 0.45));
    building.door = Some(door);
    building.door_at = Some([0.4, 0.6, 0.6]);
    building.storeys = Some(1);
    masses.push(building);
    // The open shelter at the front end.
    let mut shelter = mass(f, [0.0, 0.0, 0.222, 1.0], 0.25);
    shelter.y0 = deck_top;
    shelter.roof = Roof::Shed;
    shelter.low = Some(f.front);
    shelter.pitch = Some(grid(&mut r.roof, 0.2, 0.3));
    shelter.storeys = Some(1);
    masses.push(shelter);
    // Two posts on each long side, from the ground to the deck.
    masses.extend(posts);
    open_water(params(wall, roof, None, masses))
}

#[cfg(test)]
mod tests {
    use super::super::Side;
    use super::*;
    use crate::model::Model;
    use crate::recipe::{Recipe as _, Site};
    use crate::recipes::building::{
        Building, DESIGN_MASSES, Kind, KindParams, check_up_to, design,
    };

    #[test]
    fn pier_and_stilt_huts_design_valid_buildings_for_three_seeds() {
        for kind in [Kind::Pier, Kind::StiltHuts] {
            for seed in 0..3 {
                for size in [[12.0, 7.0, 9.0], [6.0, 14.0, 20.0], [30.0, 9.0, 12.0]] {
                    for front in [None, Some(Side::E)] {
                        let p = KindParams {
                            kind,
                            front,
                            style: None,
                            features: Vec::new(),
                            at: None,
                            second: None,
                        };
                        let site = Site {
                            size,
                            seed,
                            budget: 2000,
                        };
                        let d = design(&p, &site);
                        check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| {
                            panic!("{kind:?} seed {seed} size {size:?} front {front:?}: {e}")
                        });
                        let mut m = Model::new();
                        Building::build(&p, &site, &mut m);
                        assert!(m.tris() <= site.budget, "{kind:?} within budget");
                    }
                }
            }
        }
    }

    #[test]
    fn a_raised_deck_hangs_its_posts_from_its_underside_at_the_given_positions() {
        let f = Frame { front: Side::S };
        let timber = Colour([90, 70, 50]);
        let post_colour = timber.darker(0.25);
        let (deck, posts) = raised_deck(
            f,
            [0.1, 0.2, 0.9, 0.8],
            DeckLevels {
                top: 0.4,
                under: 0.3,
            },
            &[[0.1, 0.2], [0.9, 0.8]],
            [0.05, 0.1],
            post_colour,
            timber,
        );
        assert_eq!(deck.rect, [0.1, 0.2, 0.9, 0.8]);
        assert!(
            (deck.y0 - 0.3).abs() < 1e-6,
            "the deck hangs from its underside"
        );
        assert!(
            (deck.h - 0.1).abs() < 1e-6,
            "its top is the height above it"
        );
        assert_eq!(deck.roof, Roof::Flat);
        assert_eq!(deck.wall, Some(timber));
        assert_eq!(deck.roof_colour, Some(timber.darker(0.2)));
        assert_eq!(deck.storeys, Some(0));
        assert_eq!(posts.len(), 2);
        for (p, at) in posts.iter().zip([[0.1, 0.2], [0.9, 0.8]]) {
            assert_eq!(p.rect, [at[0], at[1], at[0] + 0.05, at[1] + 0.1]);
            assert_eq!(p.y0, 0.0, "a post stands on the ground");
            assert!((p.h - 0.3).abs() < 1e-6, "a post reaches the underside");
            assert_eq!(p.wall, Some(post_colour));
        }
    }
}
