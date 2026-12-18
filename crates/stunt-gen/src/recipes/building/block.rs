//! Designs for the block kinds (#2565).

use crate::colour::Colour;
use crate::parts::wall::Plan;
use crate::rng::Rng;

use super::{
    ASPHALT, Awning, Axis, BLUE, Bands, BuildingParams, DARK_BLUE, DARK_RED, DIRT, Frame, GOLD,
    GREEN, ORANGE, RED, ROAD, ROCK, Roof, SAND, Site, Streams, Symbol, WHITE, WOOD, grid, mass,
    params, pick, snap, storeys,
};

/// An office: a bar, an L, an H or a courtyard of storeys, under flat or hipped roofs.
pub(super) fn office(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 6] = [
        (SAND, ROAD),
        (WHITE, ASPHALT),
        (ROCK, DARK_RED),
        (BLUE, ROAD),
        (DIRT, ASPHALT),
        (WOOD, DARK_RED),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = wall.darker(r.tone.range(0.0, 0.1));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let mut masses = Vec::new();
    match pick(&mut r.plan, &[0, 1, 2, 3]) {
        // One bar over the whole box.
        0 => masses.push(mass(f, [0.0, 0.0, 1.0, 1.0], 1.0)),
        // An L: a tall front bar and a lower wing at one side.
        1 => {
            let depth = grid(&mut r.plan, 0.4, 0.65);
            let wing = grid(&mut r.plan, 0.25, 0.4);
            masses.push(mass(f, [0.0, 0.0, 1.0, depth], 1.0));
            let low = grid(&mut r.plan, 0.55, 0.85);
            let uv = if r.plan.chance(0.5) {
                [0.0, depth - 0.05, wing, 1.0]
            } else {
                [1.0 - wing, depth - 0.05, 1.0, 1.0]
            };
            masses.push(mass(f, uv, low));
        }
        // An H: two tall end bars joined by a lower link.
        2 => {
            let bar = grid(&mut r.plan, 0.2, 0.35);
            let link = grid(&mut r.plan, 0.25, 0.45);
            let low = grid(&mut r.plan, 0.45, 0.75);
            masses.push(mass(f, [0.0, 0.0, bar, 1.0], 1.0));
            masses.push(mass(f, [bar, link, 1.0 - bar, 1.0 - link], low));
            let high = grid(&mut r.plan, 0.75, 0.95);
            masses.push(mass(f, [1.0 - bar, 0.0, 1.0, 1.0], high));
        }
        // A courtyard: a tall back bar and two lower front arms.
        _ => {
            let depth = grid(&mut r.plan, 0.35, 0.55);
            let arm = grid(&mut r.plan, 0.2, 0.35);
            let low = grid(&mut r.plan, 0.55, 0.8);
            masses.push(mass(f, [0.0, depth, 1.0, 1.0], 1.0));
            masses.push(mass(f, [0.0, 0.0, arm, depth - 0.05], low));
            masses.push(mass(f, [1.0 - arm, 0.0, 1.0, depth - 0.05], low));
        }
    }
    for m in &mut masses {
        m.roof = if r.roof.chance(0.7) {
            Roof::Flat
        } else {
            Roof::Hip
        };
        m.storeys = Some(storeys(site.size[1] * m.h).clamp(2, 5));
    }
    if let Some(m) = masses.first_mut() {
        m.door = Some(wall.darker(0.45));
        if r.sign.chance(0.35) {
            m.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, ASPHALT]));
            m.symbol = Some(Symbol::Gear);
            m.sign_at = Some([0.6, 0.66, 0.9, 0.88]);
        }
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(site.size[1]).clamp(2, 5);
    p
}

/// A tower: a slab, a stepped tower or a slab on a podium, under flat roofs.
pub(super) fn tower(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 5] = [
        (ROCK, ROAD),
        (ROAD, ASPHALT),
        (WHITE, ROAD),
        (BLUE, DARK_RED),
        (DARK_RED, ASPHALT),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let h = site.size[1];
    let mut masses = Vec::new();
    match pick(&mut r.plan, &[0, 1, 2]) {
        // One slab over the whole box.
        0 => masses.push(mass(f, [0.0, 0.0, 1.0, 1.0], 1.0)),
        // A stepped tower, tallest at the back.
        1 => {
            let stages = pick(&mut r.plan, &[2usize, 3]);
            let heights = if stages == 3 {
                vec![
                    grid(&mut r.plan, 0.3, 0.5),
                    grid(&mut r.plan, 0.6, 0.8),
                    1.0,
                ]
            } else {
                vec![grid(&mut r.plan, 0.35, 0.6), 1.0]
            };
            let mut v0 = 0.0;
            for (k, &height) in heights.iter().enumerate() {
                let v1 = if k + 1 == stages {
                    1.0
                } else {
                    grid(&mut r.plan, v0 + 0.2, v0 + 0.4).min(0.85)
                };
                let inset = if k == 0 {
                    0.0
                } else {
                    grid(&mut r.plan, 0.05, 0.15)
                };
                masses.push(mass(f, [inset, v0, 1.0 - inset, v1], height));
                v0 = v1;
            }
        }
        // A tall slab on a low podium over the whole box.
        _ => {
            let base = grid(&mut r.plan, 0.1, 0.2);
            let mut podium = mass(f, [0.0, 0.0, 1.0, 1.0], base);
            podium.wall = Some(wall.darker(0.15));
            podium.storeys = Some(1);
            podium.door = Some(ASPHALT);
            let du = grid(&mut r.plan, 0.05, 0.2);
            let dv = grid(&mut r.plan, 0.05, 0.25);
            let mut slab = mass(f, [du, dv, 1.0 - du, 1.0 - dv], 1.0 - base);
            slab.y0 = base;
            slab.storeys = Some(storeys(h * (1.0 - base)));
            masses.push(podium);
            masses.push(slab);
        }
    }
    for m in &mut masses {
        m.roof = Roof::Flat;
        if m.storeys.is_none() {
            m.storeys = Some(storeys(h * m.h));
        }
    }
    if let Some(m) = masses.first_mut() {
        m.door.get_or_insert(ASPHALT);
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h);
    p
}

/// A compound: a paved lot with two or three separate blocks in a row or staggered.
pub(super) fn compound(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 5] = [
        (WHITE, ROAD),
        (SAND, DARK_RED),
        (ROCK, ASPHALT),
        (BLUE, ROAD),
        (DIRT, DARK_RED),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let paving = pick(&mut r.tone, &[ROAD, ASPHALT, DIRT, ROCK, GREEN]);
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let h = site.size[1];
    let mut masses = Vec::new();
    let mut slab = mass(f, [0.0, 0.0, 1.0, 1.0], 0.05);
    slab.wall = Some(paving);
    slab.storeys = Some(0);
    masses.push(slab);
    let mut blocks = Vec::new();
    match pick(&mut r.plan, &[0, 1, 2]) {
        // Two blocks side by side.
        0 => {
            let a = grid(&mut r.plan, 0.25, 0.4);
            let b = grid(&mut r.plan, 0.25, 0.4);
            let v1 = grid(&mut r.plan, 0.7, 0.95);
            blocks.push([0.0, 0.0, a, v1]);
            let w0 = grid(&mut r.plan, 0.1, 0.3);
            let w1 = grid(&mut r.plan, 0.7, 0.95);
            blocks.push([1.0 - b, w0, 1.0, w1]);
        }
        // Three blocks in a row.
        1 => {
            let a = grid(&mut r.plan, 0.2, 0.3);
            let b = grid(&mut r.plan, 0.2, 0.3);
            let c = grid(&mut r.plan, 0.2, 0.3);
            blocks.push([0.0, 0.0, a, grid(&mut r.plan, 0.7, 0.95)]);
            let mid = snap(0.5 - b / 2.0, 0.0, 1.0);
            blocks.push([
                mid,
                grid(&mut r.plan, 0.1, 0.3),
                mid + b,
                grid(&mut r.plan, 0.7, 0.95),
            ]);
            blocks.push([1.0 - c, 0.0, 1.0, grid(&mut r.plan, 0.7, 0.95)]);
        }
        // Three blocks staggered from the front to the back.
        _ => {
            let a = grid(&mut r.plan, 0.2, 0.3);
            let b = grid(&mut r.plan, 0.2, 0.3);
            let c = grid(&mut r.plan, 0.2, 0.3);
            blocks.push([0.0, 0.0, a, grid(&mut r.plan, 0.35, 0.55)]);
            let mid = snap(0.5 - b / 2.0, 0.0, 1.0);
            let v0 = grid(&mut r.plan, 0.25, 0.4);
            blocks.push([mid, v0, mid + b, v0 + grid(&mut r.plan, 0.3, 0.4)]);
            blocks.push([1.0 - c, grid(&mut r.plan, 0.6, 0.8), 1.0, 1.0]);
        }
    }
    let mut tall = pick(&mut r.plan, &[0usize, 1, 2]);
    if tall >= blocks.len() {
        tall = 0;
    }
    // Each block gets a colour, a height and a roof of its own.
    let mut pool = vec![WHITE, SAND, ROCK, DIRT, BLUE];
    let mut roofs = vec![Roof::Flat, Roof::Gable, Roof::Hip];
    let mut shorter = 0;
    for (k, uv) in blocks.iter().enumerate() {
        let block_h = if k == tall {
            0.95
        } else {
            let h = if shorter == 0 {
                grid(&mut r.plan, 0.3, 0.55)
            } else {
                grid(&mut r.plan, 0.6, 0.85)
            };
            shorter += 1;
            h
        };
        let mut m = mass(f, *uv, block_h);
        m.y0 = 0.05;
        let roof = pick(&mut r.roof, &roofs);
        roofs.retain(|x| *x != roof);
        m.roof = roof;
        m.ridge = Some(f.ridge(r.roof.chance(0.5)));
        let base = pick(&mut r.tone, &pool);
        pool.retain(|c| *c != base);
        m.wall = Some(base.darker(r.tone.range(0.0, 0.1)));
        m.roof_colour = Some(pick(
            &mut r.tone,
            &[DARK_RED, RED, GREEN, DARK_BLUE, GOLD, ORANGE, ROAD, WOOD],
        ));
        m.storeys = Some(storeys(h * block_h));
        masses.push(m);
    }
    if let Some(m) = masses.get_mut(1) {
        m.door = Some(wall.darker(0.45));
        m.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, ASPHALT]));
        m.symbol = Some(Symbol::Gear);
        m.sign_at = Some([0.62, 0.7, 0.9, 0.9]);
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h);
    p
}

/// A pad: a striped apron with one or two low sheds at its edge or corners.
pub(super) fn pad(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 5] = [
        (WHITE, ROAD),
        (SAND, DARK_RED),
        (ROCK, ASPHALT),
        (WOOD, ROAD),
        (BLUE, DARK_RED),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = wall.darker(r.tone.range(0.0, 0.1));
    let paving = pick(&mut r.tone, &[ROAD, ASPHALT, ROCK, DIRT]);
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let h = site.size[1];
    let mut masses = Vec::new();
    let apron_h = grid(&mut r.plan, 0.05, 0.1);
    let mut apron = mass(f, [0.0, 0.0, 1.0, 1.0], apron_h);
    apron.wall = Some(paving);
    apron.roof_colour = Some(paving);
    apron.storeys = Some(0);
    apron.roof_bands = Some(Bands {
        colours: vec![paving, pick(&mut r.tone, &[WHITE, GOLD])],
        n: pick(&mut r.plan, &[5u8, 7]),
        across: Axis::X,
        check: false,
        rows: 0,
    });
    masses.push(apron);
    let mut blocks = Vec::new();
    match pick(&mut r.plan, &[0, 1, 2]) {
        // One shed at a corner.
        0 => {
            let w = grid(&mut r.plan, 0.5, 0.55);
            let d = grid(&mut r.plan, 0.5, 0.6);
            let u0 = if r.plan.chance(0.5) { 0.0 } else { 1.0 - w };
            let v0 = if r.plan.chance(0.5) { 0.0 } else { 1.0 - d };
            blocks.push([u0, v0, u0 + w, v0 + d]);
        }
        // One shed along the front edge.
        1 => {
            let w = grid(&mut r.plan, 0.5, 0.55);
            let d = grid(&mut r.plan, 0.5, 0.6);
            let u0 = grid(&mut r.plan, 0.0, 1.0 - w);
            blocks.push([u0, 0.0, u0 + w, d]);
        }
        // Two sheds at the front corners.
        _ => {
            let w = grid(&mut r.plan, 0.25, 0.3);
            let d = grid(&mut r.plan, 0.5, 0.6);
            blocks.push([0.0, 0.0, w, d]);
            blocks.push([1.0 - w, 0.0, 1.0, d]);
        }
    }
    for (k, uv) in blocks.iter().enumerate() {
        let sheds = blocks.len();
        let block_h = if k == 0 && sheds == 1 {
            grid(&mut r.plan, 0.35, 0.45)
        } else {
            grid(&mut r.plan, 0.25, 0.35)
        };
        let mut m = mass(f, *uv, block_h);
        m.y0 = apron_h;
        m.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Shed]);
        if m.roof == Roof::Shed {
            m.low = Some(pick(&mut r.roof, &[f.front, f.back()]));
        }
        m.wall = Some(if k == 0 {
            wall
        } else {
            wall.darker(r.tone.range(0.1, 0.25))
        });
        m.storeys = Some(storeys(h * block_h));
        if k == 0 {
            m.door = Some(wall.darker(0.5));
            m.door_at = Some([0.4, 0.6, 0.5]);
        }
        masses.push(m);
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * 0.4);
    p
}

/// A station: a low awninged hall, a rear annex and sometimes a control tower.
pub(super) fn station(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 5] = [
        (WHITE, ROAD),
        (SAND, DARK_RED),
        (ROCK, ROAD),
        (DIRT, DARK_RED),
        (WHITE, DARK_RED),
    ];
    if is_gas_station(site.seed) {
        return gas_station(f, site, r);
    }
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let h = site.size[1];
    let mut masses = Vec::new();
    let depth = grid(&mut r.plan, 0.4, 0.7);
    let hall_h = grid(&mut r.plan, 0.3, 0.55);
    let mut hall = mass(f, [0.0, 0.0, 1.0, depth], hall_h);
    hall.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Shed]);
    if hall.roof == Roof::Shed {
        hall.low = Some(f.front);
    }
    hall.storeys = Some(storeys(h * hall_h));
    hall.door = Some(wall.darker(0.45));
    hall.door_at = Some([0.35, 0.65, 0.45]);
    hall.awning = Some(Awning {
        colours: pick(
            &mut r.tone,
            &[
                vec![RED, WHITE],
                vec![GOLD, DARK_RED],
                vec![BLUE, WHITE],
                vec![GREEN, WHITE],
                vec![ORANGE, WHITE],
            ],
        ),
        stripes: 6,
        depth: 0.2,
        at: 0.6,
    });
    hall.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, ASPHALT]));
    hall.symbol = Some(if r.sign.chance(0.3) {
        Symbol::Star
    } else {
        Symbol::Pump
    });
    hall.sign_at = Some([0.3, 0.62, 0.7, 0.85]);
    masses.push(hall);
    let arm = grid(&mut r.plan, 0.3, 0.5);
    let annex_uv = match pick(&mut r.plan, &[0, 1, 2]) {
        0 => [0.0, depth - 0.05, arm, 1.0],
        1 => [1.0 - arm, depth - 0.05, 1.0, 1.0],
        _ => [0.0, depth - 0.05, 1.0, 1.0],
    };
    let mut annex = mass(f, annex_uv, grid(&mut r.plan, 0.2, 0.35));
    annex.roof = Roof::Flat;
    annex.wall = Some(wall.darker(0.15));
    annex.storeys = Some(1);
    masses.push(annex);
    if r.plan.chance(0.5) {
        let tw = grid(&mut r.plan, 0.12, 0.2);
        let u0 = if r.plan.chance(0.5) { 0.0 } else { 1.0 - tw };
        let mut tower = mass(f, [u0, depth - 0.05, u0 + tw, 1.0], 1.0);
        tower.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Hip]);
        tower.wall = Some(wall.darker(0.1));
        tower.windows = Some(windows);
        tower.storeys = Some(2);
        masses.push(tower);
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * hall_h);
    p
}

/// Whether the seed draws a fuel station: a high canopy on posts in front of a kiosk.
pub(super) fn is_gas_station(seed: u32) -> bool {
    Rng::new(seed, "gas").chance(0.34)
}

/// A fuel station: a small kiosk at the back and a high flat canopy on two posts over the front.
fn gas_station(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (WHITE, ROAD),
            (SAND, DARK_RED),
            (ROCK, ASPHALT),
            (WHITE, DARK_BLUE),
        ],
    );
    let canopy_colour = pick(&mut r.tone, &[RED, DARK_BLUE, GOLD, GREEN, ORANGE, WHITE]);
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let h = site.size[1];
    let kiosk_h = grid(&mut r.plan, 0.3, 0.45);
    let u0 = grid(&mut r.plan, 0.2, 0.45);
    let u1 = snap(u0 + grid(&mut r.plan, 0.3, 0.45), 0.5, 1.0);
    let depth = grid(&mut r.plan, 0.25, 0.4);
    let mut kiosk = mass(f, [u0, 1.0 - depth, u1, 1.0], kiosk_h);
    kiosk.door = Some(wall.darker(0.45));
    kiosk.door_at = Some([0.3, 0.6, 0.45]);
    kiosk.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, ASPHALT]));
    kiosk.symbol = Some(Symbol::Pump);
    kiosk.sign_at = Some([0.2, 0.55, 0.8, 0.9]);
    kiosk.storeys = Some(1);
    let canopy_v = grid(&mut r.plan, 0.5, 0.65);
    let canopy_h = grid(&mut r.plan, 0.15, 0.25);
    let mut canopy = mass(f, [0.0, 0.0, 1.0, canopy_v], canopy_h);
    canopy.y0 = snap(1.0 - canopy_h, 0.5, 0.9);
    canopy.h = snap(1.0 - canopy.y0, 0.05, 0.5);
    canopy.wall = Some(canopy_colour);
    canopy.roof_colour = Some(canopy_colour);
    canopy.storeys = Some(0);
    let post_h = canopy.y0;
    let post = |at: f32| {
        let mut m = mass(f, [at, 0.0, at + 0.05, 0.05], post_h);
        m.wall = Some(ROAD);
        m.storeys = Some(0);
        m
    };
    let masses = vec![kiosk, canopy, post(0.0), post(0.95)];
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * kiosk_h);
    p
}

/// A hospital: a tall slab with a lower wing and an H sign over its front.
pub(super) fn hospital(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let pairs = [
        (WHITE, ROAD),
        (SAND, ROAD),
        (WHITE.darker(0.04), ROAD),
        (SAND.darker(0.04), ROAD),
        (WHITE.darker(0.08), ROAD),
    ];
    let (wall, roof) = pick(&mut r.tone, &pairs);
    let wall = wall.darker(r.tone.range(0.0, 0.05));
    let windows = pick(&mut r.tone, &[DARK_BLUE, GREEN]);
    let h = site.size[1];
    let mut masses = Vec::new();
    let depth = grid(&mut r.plan, 0.45, 0.65);
    let main_h = grid(&mut r.plan, 0.75, 1.0);
    let mut main = mass(f, [0.0, 1.0 - depth, 1.0, 1.0], main_h);
    main.roof = Roof::Flat;
    main.storeys = Some(storeys(h * main_h).clamp(3, 5));
    main.sign = Some(WHITE);
    main.symbol = Some(Symbol::H);
    main.ink = Some(RED);
    main.sign_at = Some([0.4, 0.82, 0.6, 0.97]);
    masses.push(main);
    let wing_h = grid(&mut r.plan, 0.45, 0.65);
    let mut wing = match pick(&mut r.plan, &[0, 1, 2]) {
        0 => mass(
            f,
            [0.0, 0.0, grid(&mut r.plan, 0.25, 0.4), 1.0 - depth + 0.05],
            wing_h,
        ),
        1 => {
            let w = grid(&mut r.plan, 0.25, 0.4);
            mass(f, [1.0 - w, 0.0, 1.0, 1.0 - depth + 0.05], wing_h)
        }
        _ => mass(f, [0.0, 0.0, 1.0, 1.0 - depth + 0.05], wing_h),
    };
    wing.roof = Roof::Flat;
    wing.wall = Some(wall.darker(0.08));
    wing.storeys = Some(storeys(h * wing_h).clamp(1, 3));
    wing.door = Some(wall.darker(0.45));
    wing.door_at = Some([0.35, 0.65, 0.45]);
    if r.tone.chance(0.3) {
        wing.awning = Some(Awning {
            colours: vec![pick(&mut r.tone, &[DARK_BLUE, GREEN, ROAD])],
            stripes: 1,
            depth: 0.12,
            at: 0.55,
        });
    }
    masses.push(wing);
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * main_h).clamp(3, 5);
    p
}

/// A fast-food restaurant: a low box on an apron, with a sign board on its roof's front edge.
pub(super) fn fast_food(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 6] = [
        (WHITE, RED),
        (WHITE, ORANGE),
        (GOLD, RED),
        (ORANGE, WHITE),
        (RED, GOLD),
        (GOLD, ORANGE),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let inset = pick(&mut r.plan, &[0.0f32, 0.05]);
    let building_h = grid(&mut r.plan, 0.5, 0.65);
    let mut apron = mass(f, [0.0, 0.0, 1.0, 1.0], 0.05);
    apron.wall = Some(ASPHALT);
    apron.roof_colour = Some(ASPHALT);
    apron.storeys = Some(0);
    let mut building = mass(f, [inset, 0.15, 1.0 - inset, 0.75], building_h);
    building.roof = Roof::Flat;
    building.storeys = Some(1);
    building.door = Some(wall.darker(0.45));
    building.door_at = Some([0.35, 0.65, 0.55]);
    let mut board = mass(f, [0.1, 0.15, 0.9, 0.2], 1.0 - building_h);
    board.y0 = building_h;
    board.roof = Roof::Flat;
    board.wall = Some(pick(&mut r.tone, &[WHITE, GOLD, RED, ORANGE]));
    board.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, RED, ORANGE]));
    board.symbol = Some(Symbol::Cup);
    board.sign_at = Some([0.05, 0.1, 0.95, 0.9]);
    board.storeys = Some(0);
    let masses = vec![apron, building, board];
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = 1;
    p
}

/// A big-box store: a wide single-storey hall on an asphalt lot, its sign across the front.
pub(super) fn big_box(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 6] = [
        (WHITE, ROAD),
        (SAND, ASPHALT),
        (ROCK, ROAD),
        (BLUE, ASPHALT),
        (WOOD, ROAD),
        (GOLD, ASPHALT),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let hall_h = grid(&mut r.plan, 0.75, 0.9);
    let mut hall = mass(f, [0.0, 0.0, 0.7, 1.0], hall_h);
    hall.roof = Roof::Flat;
    hall.wall = Some(wall);
    hall.storeys = Some(1);
    hall.door = Some(wall.darker(0.45));
    hall.door_at = Some([0.15, 0.35, 0.62]);
    hall.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, RED, ORANGE]));
    hall.symbol = Some(Symbol::Cart);
    hall.sign_at = Some([0.05, 0.72, 0.95, 0.92]);
    let mut lot = mass(f, [0.7, 0.0, 1.0, 1.0], 0.05);
    lot.wall = Some(ASPHALT);
    lot.roof_colour = Some(ASPHALT);
    lot.storeys = Some(0);
    let masses = vec![hall, lot];
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = 1;
    p
}

/// A kiosk: a small booth on a paved lot with a flat canopy over its front.
pub(super) fn kiosk(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 5] = [
        (WHITE, ROAD),
        (SAND, DARK_RED),
        (BLUE, ROAD),
        (RED, WHITE),
        (GREEN, ROAD),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let paving = pick(&mut r.tone, &[ROAD, ASPHALT, ROCK, DIRT]);
    let booth_h = grid(&mut r.plan, 0.6, 0.8);
    let mut lot = mass(f, [0.0, 0.0, 1.0, 1.0], 0.05);
    lot.wall = Some(paving);
    lot.roof_colour = Some(paving);
    lot.storeys = Some(0);
    let mut booth = mass(f, [0.35, 0.35, 0.65, 0.65], booth_h);
    booth.roof = Roof::Flat;
    booth.wall = Some(wall);
    booth.storeys = Some(1);
    booth.door = Some(wall.darker(0.45));
    booth.door_at = Some([0.35, 0.65, 0.55]);
    booth.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, RED, ORANGE]));
    booth.symbol = Some(Symbol::Cup);
    booth.sign_at = Some([0.15, 0.7, 0.85, 0.9]);
    let canopy_colour = pick(&mut r.tone, &[RED, WHITE, GOLD, ORANGE, ROAD]);
    let mut canopy = mass(f, [0.25, 0.0, 0.75, 0.4], 0.05);
    canopy.y0 = 0.4;
    canopy.roof = Roof::Flat;
    canopy.wall = Some(canopy_colour);
    canopy.roof_colour = Some(canopy_colour);
    canopy.storeys = Some(0);
    let masses = vec![lot, booth, canopy];
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = 1;
    p
}

/// A notched office: three storeys on a square plan with one quadrant cut away.
pub(super) fn notched_office(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 5] = [
        (WHITE, ROAD),
        (SAND, ASPHALT),
        (ROCK, ROAD),
        (BLUE, ASPHALT),
        (DIRT, ROAD),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let n = storeys(site.size[1]);
    let mut bar = mass(f, [0.0, 0.0, 1.0, 0.5], 1.0);
    bar.roof = Roof::Flat;
    bar.wall = Some(wall);
    bar.storeys = Some(n);
    bar.door = Some(wall.darker(0.45));
    bar.door_at = Some([0.3, 0.6, 0.55]);
    bar.awning = Some(Awning {
        colours: vec![pick(&mut r.tone, &[RED, ORANGE, GOLD, WHITE])],
        stripes: 1,
        depth: 0.12,
        at: 0.45,
    });
    let mut wing = mass(f, [0.0, 0.5, 0.5, 1.0], 1.0);
    wing.roof = Roof::Flat;
    wing.wall = Some(wall.darker(r.tone.range(0.05, 0.15)));
    wing.storeys = Some(n);
    let masses = vec![bar, wing];
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = n;
    p
}

/// A court office: three sides of a court, open to the east.
pub(super) fn court_office(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 5] = [
        (WHITE, ROAD),
        (SAND, ASPHALT),
        (ROCK, ROAD),
        (BLUE, ASPHALT),
        (DIRT, ROAD),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let n = storeys(site.size[1]).clamp(2, 3);
    let mut front = mass(f, [0.0, 0.0, 1.0, 0.25], 1.0);
    front.roof = Roof::Flat;
    front.wall = Some(wall);
    front.storeys = Some(n);
    front.door = Some(wall.darker(0.45));
    front.door_at = Some([0.3, 0.6, 0.55]);
    front.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, ASPHALT]));
    front.symbol = Some(Symbol::Gear);
    front.sign_at = Some([0.6, 0.66, 0.9, 0.88]);
    let mut back = mass(f, [0.0, 0.75, 1.0, 1.0], 1.0);
    back.roof = Roof::Flat;
    back.wall = Some(wall.darker(r.tone.range(0.05, 0.15)));
    back.storeys = Some(n);
    let mut link = mass(f, [0.0, 0.25, 0.25, 0.75], 1.0);
    link.roof = Roof::Flat;
    link.wall = Some(wall.darker(r.tone.range(0.1, 0.2)));
    link.storeys = Some(n);
    let masses = vec![front, back, link];
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = n;
    p
}

/// A depot: a two-storey building ringed by an elevated loading dock.
pub(super) fn depot(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 5] = [
        (WHITE, ROAD),
        (SAND, ASPHALT),
        (ROCK, ROAD),
        (DIRT, ASPHALT),
        (RED, ROAD),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let mut building = mass(f, [0.2, 0.2, 0.8, 0.8], 1.0);
    building.roof = Roof::Flat;
    building.wall = Some(wall);
    building.roof_colour = Some(roof);
    building.storeys = Some(2);
    building.door = Some(wall.darker(0.45));
    building.door_at = Some([0.35, 0.65, 0.5]);
    building.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, ASPHALT]));
    building.symbol = Some(Symbol::Crate);
    building.sign_at = Some([0.6, 0.68, 0.9, 0.88]);
    let dock = |uv: [f32; 4]| {
        let mut m = mass(f, uv, 0.2);
        m.roof = Roof::Flat;
        m.wall = Some(ROAD);
        m.roof_colour = Some(ASPHALT);
        m.storeys = Some(0);
        m
    };
    let masses = vec![
        building,
        dock([0.0, 0.0, 1.0, 0.2]),
        dock([0.0, 0.8, 1.0, 1.0]),
        dock([0.0, 0.2, 0.2, 0.8]),
        dock([0.8, 0.2, 1.0, 0.8]),
    ];
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = 2;
    p
}

/// The UN General Assembly complex: a block with a drum rising from it, a low fan-shaped hall with a
/// clerestory, and a wing; `half_drum` makes the drum a half-round.
pub(super) fn assembly(f: Frame, site: &Site, r: &mut Streams, half_drum: bool) -> BuildingParams {
    const PAIRS: [(Colour, Colour); 6] = [
        (WHITE, ROCK),
        (WHITE, ASPHALT),
        (WHITE, ROAD),
        (ROCK, ROCK),
        (ROCK, ASPHALT),
        (ROCK, ROAD),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let windows = DARK_BLUE;
    // The hall's clerestory and drum: a pale green-grey, under the green cone.
    let pale = GREEN.lighter(0.45);
    let h = site.size[1];
    // The block on the narrow end; the drum rises above it.
    let mut slab = mass(f, [0.0, 0.0, 0.55, 1.0], 0.80);
    slab.roof = Roof::Flat;
    slab.wall = Some(wall);
    slab.windows = Some(windows);
    slab.storeys = Some(storeys(h));
    // The General Assembly hall: a low fan-shaped hall with a flat roof.
    let mut hall = mass(f, [0.55, 0.10, 1.0, 0.90], 0.40);
    hall.plan = Plan::Fan;
    hall.roof = Roof::Flat;
    hall.wall = Some(wall);
    hall.roof_colour = Some(roof);
    hall.windows = Some(windows);
    hall.storeys = Some(1);
    // The clerestory: a lower fan on the hall, so the fans step up to the wide end.
    let mut clerestory = mass(f, [0.60, 0.20, 0.95, 0.80], 0.10);
    clerestory.y0 = 0.40;
    clerestory.plan = Plan::Fan;
    clerestory.roof = Roof::Flat;
    clerestory.wall = Some(pale);
    clerestory.windows = Some(windows);
    clerestory.storeys = Some(0);
    // The drum: a half-round or octagon on the block, under a green cone.
    let mut drum = mass(f, [0.25, 0.20, 0.50, 0.80], 1.0);
    drum.plan = if half_drum { Plan::Half } else { Plan::Octagon };
    drum.roof = Roof::Cone;
    drum.wall = Some(pale);
    drum.roof_colour = Some(GREEN);
    drum.storeys = Some(0);
    // The conference wing: a low flat mass at the back of the hall.
    let mut wing = mass(f, [0.40, 0.90, 1.0, 1.0], 0.3);
    wing.roof = Roof::Flat;
    wing.wall = Some(wall);
    wing.windows = Some(windows);
    wing.storeys = Some(1);
    let masses = vec![slab, hall, clerestory, drum, wing];
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h);
    p
}

/// The Secretariat: a tall glazed slab, with a small plant cap centred on the top.
pub(super) fn secretariat(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let glass = pick(&mut r.tone, &[BLUE, DARK_BLUE, ROCK]).darker(r.tone.range(0.0, 0.12));
    let h = site.size[1];
    let mut slab = mass(f, [0.0, 0.0, 1.0, 1.0], 0.95);
    slab.roof = Roof::Flat;
    slab.wall = Some(glass);
    slab.windows = Some(DARK_BLUE);
    slab.storeys = Some(storeys(h));
    let mut cap = mass(f, [0.35, 0.35, 0.65, 0.65], 0.05);
    cap.y0 = 0.95;
    cap.roof = Roof::Flat;
    cap.wall = Some(ROCK);
    cap.storeys = Some(0);
    let masses = vec![slab, cap];
    params(glass, ROAD, Some(DARK_BLUE), masses)
}

/// A turret: a small octagonal tower under a pointed roof, on a low plinth for some seeds.
pub(super) fn turret(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let wall = pick(&mut r.tone, &[SAND, WOOD, ROCK, WHITE]).darker(r.tone.range(0.0, 0.08));
    let roof = pick(&mut r.tone, &[ROAD, ASPHALT, DARK_RED]);
    let h = site.size[1];
    let mut masses = Vec::new();
    let base = if r.plan.chance(0.5) {
        grid(&mut r.plan, 0.06, 0.12)
    } else {
        0.0
    };
    if base > 0.0 {
        let mut plinth = mass(f, [0.0, 0.0, 1.0, 1.0], base);
        plinth.plan = Plan::Octagon;
        plinth.wall = Some(wall.darker(0.15));
        plinth.storeys = Some(0);
        masses.push(plinth);
    }
    let inset = if base > 0.0 { 0.1 } else { 0.0 };
    let mut body = mass(f, [inset, inset, 1.0 - inset, 1.0 - inset], 1.0 - base);
    body.y0 = base;
    body.plan = Plan::Octagon;
    body.roof = Roof::Cone;
    body.pitch = Some(grid(&mut r.roof, 0.25, 0.4));
    body.roof_colour = Some(roof);
    body.storeys = Some(storeys(h * (1.0 - base) * 0.65).max(1));
    masses.push(body);
    params(wall, roof, Some(ASPHALT), masses)
}

/// A plant: a tall gantry frame, a round tank and low sheds on one lot.
pub(super) fn plant(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    let steel = pick(&mut r.tone, &[ROAD, ROCK]).darker(r.tone.range(0.0, 0.1));
    let tank_wall = pick(&mut r.tone, &[WHITE, SAND, ROCK]);
    let shed_wall = pick(&mut r.tone, &[ROCK, SAND, DARK_RED]);
    let mut masses = Vec::new();
    // The gantry frame: a tall narrow block with a band of dark girders.
    let w = grid(&mut r.plan, 0.2, 0.3);
    let d = grid(&mut r.plan, 0.3, 0.45);
    let mut frame = mass(f, [0.0, 0.0, w, d], 1.0);
    frame.roof = Roof::Flat;
    frame.storeys = Some(0);
    frame.bands = Some(Bands {
        colours: vec![steel, ASPHALT],
        n: pick(&mut r.plan, &[6, 8, 10]),
        across: Axis::Y,
        check: false,
        rows: 0,
    });
    masses.push(frame);
    // The tank: a round drum beside it under a low dome.
    let tw = grid(&mut r.plan, 0.3, 0.4);
    let mut tank = mass(
        f,
        [w + 0.1, 0.0, w + 0.1 + tw, d],
        grid(&mut r.plan, 0.35, 0.55),
    );
    tank.plan = Plan::Octagon;
    tank.roof = Roof::Cone;
    tank.pitch = Some(0.15);
    tank.wall = Some(tank_wall);
    tank.storeys = Some(0);
    masses.push(tank);
    // Low sheds along the front.
    let shed_h = grid(&mut r.plan, 0.12, 0.22);
    let mut shed = mass(f, [0.0, d + 0.1, 1.0, 1.0], shed_h);
    shed.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Gable]);
    shed.wall = Some(shed_wall);
    shed.storeys = Some(1);
    shed.door = Some(ASPHALT);
    masses.push(shed);
    params(steel, ROAD, Some(ASPHALT), masses)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Model;
    use crate::recipe::Recipe as _;
    use crate::recipes::building::{
        Building, DESIGN_MASSES, Feature, Kind, KindParams, check_up_to, design,
    };

    /// The kinds whose placeholders these designs replaced.
    const NEW_KINDS: [Kind; 6] = [
        Kind::FastFood,
        Kind::BigBox,
        Kind::Kiosk,
        Kind::NotchedOffice,
        Kind::CourtOffice,
        Kind::Depot,
    ];

    #[test]
    fn the_new_kinds_design_a_valid_building_for_three_seeds() {
        for kind in NEW_KINDS {
            for seed in 0..3 {
                let p = KindParams {
                    kind,
                    front: None,
                    style: None,
                    features: Vec::new(),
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
                assert!(m.tris() <= 2000, "{kind:?} seed {seed} within budget");
            }
        }
    }

    #[test]
    fn turret_and_plant_design_valid_buildings_and_pyramid_top_adds_at_most_one_pointed_roof() {
        for size in [[12.0, 7.0, 9.0], [6.0, 14.0, 20.0]] {
            for seed in 0..6 {
                let site = Site {
                    size,
                    seed,
                    budget: 2000,
                };
                for kind in [Kind::Turret, Kind::Plant, Kind::Tower] {
                    let row = |features| KindParams {
                        kind,
                        front: None,
                        style: None,
                        features,
                    };
                    let plain = design(&row(Vec::new()), &site);
                    check_up_to(&plain, DESIGN_MASSES)
                        .unwrap_or_else(|e| panic!("{kind:?} {size:?} seed {seed}: {e}"));
                    let capped = design(&row(vec![Feature::PyramidTop]), &site);
                    check_up_to(&capped, DESIGN_MASSES)
                        .unwrap_or_else(|e| panic!("{kind:?} cap {size:?} seed {seed}: {e}"));
                    let cones = |d: &BuildingParams| {
                        d.masses.iter().filter(|m| m.roof == Roof::Cone).count()
                    };
                    assert!(
                        cones(&capped) <= cones(&plain) + 1,
                        "{kind:?} seed {seed}: at most one more pointed roof"
                    );
                    if kind == Kind::Tower {
                        assert_eq!(
                            cones(&capped),
                            cones(&plain) + 1,
                            "tower seed {seed}: one pointed roof is added"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn assembly_designs_a_valid_building_for_three_seeds_and_two_boxes() {
        for size in [[12.0, 7.0, 9.0], [6.0, 14.0, 20.0]] {
            for seed in 0..3 {
                let p = KindParams {
                    kind: Kind::Assembly,
                    front: None,
                    style: None,
                    features: Vec::new(),
                };
                let site = Site {
                    size,
                    seed,
                    budget: 2000,
                };
                let d = design(&p, &site);
                check_up_to(&d, DESIGN_MASSES)
                    .unwrap_or_else(|e| panic!("assembly {size:?} seed {seed}: {e}"));
            }
        }
    }

    #[test]
    fn the_assembly_drum_is_half_round_with_the_half_drum_feature() {
        let site = Site {
            size: [12.0, 7.0, 9.0],
            seed: 1796,
            budget: 2000,
        };
        let row = |features| KindParams {
            kind: Kind::Assembly,
            front: None,
            style: None,
            features,
        };
        let half = design(&row(vec![Feature::HalfDrum]), &site);
        check_up_to(&half, DESIGN_MASSES).unwrap();
        assert_eq!(
            half.masses.iter().filter(|m| m.plan == Plan::Half).count(),
            1
        );
        assert_eq!(
            half.masses
                .iter()
                .filter(|m| m.plan == Plan::Octagon)
                .count(),
            0
        );
        let oct = design(&row(Vec::new()), &site);
        check_up_to(&oct, DESIGN_MASSES).unwrap();
        assert_eq!(
            oct.masses
                .iter()
                .filter(|m| m.plan == Plan::Octagon)
                .count(),
            1
        );
        assert_eq!(
            oct.masses.iter().filter(|m| m.plan == Plan::Half).count(),
            0
        );
    }

    #[test]
    fn secretariat_designs_a_valid_building_for_three_seeds_and_two_boxes() {
        for size in [[32.0, 48.4, 8.0], [12.0, 7.0, 9.0]] {
            for seed in 0..3 {
                let p = KindParams {
                    kind: Kind::Secretariat,
                    front: None,
                    style: None,
                    features: Vec::new(),
                };
                let site = Site {
                    size,
                    seed,
                    budget: 2000,
                };
                let d = design(&p, &site);
                check_up_to(&d, DESIGN_MASSES)
                    .unwrap_or_else(|e| panic!("secretariat {size:?} seed {seed}: {e}"));
            }
        }
    }
}
