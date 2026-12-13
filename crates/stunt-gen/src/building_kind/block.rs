//! Recipes for the block kinds (#2565).

use crate::rng::Rng;

use super::{
    ASPHALT, Awning, Axis, BLUE, Bands, BuildingParams, DARK_BLUE, DARK_RED, DIRT, Frame, GOLD,
    GREEN, ORANGE, RED, ROAD, ROCK, Roof, SAND, Site, Streams, Symbol, WHITE, WOOD, darker, grid,
    mass, params, pick, snap, storeys,
};

/// An office: a bar, an L, an H or a courtyard of storeys, under flat or hipped roofs.
pub(super) fn office(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    const PAIRS: [([u8; 3], [u8; 3]); 6] = [
        (SAND, ROAD),
        (WHITE, ASPHALT),
        (ROCK, DARK_RED),
        (BLUE, ROAD),
        (DIRT, ASPHALT),
        (WOOD, DARK_RED),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = darker(wall, r.tone.range(0.0, 0.1));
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
        m.door = Some(darker(wall, 0.45));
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
    const PAIRS: [([u8; 3], [u8; 3]); 5] = [
        (ROCK, ROAD),
        (ROAD, ASPHALT),
        (WHITE, ROAD),
        (BLUE, DARK_RED),
        (DARK_RED, ASPHALT),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = darker(wall, r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let h = site.size[1];
    let mut masses = Vec::new();
    match pick(&mut r.plan, &[0, 1, 2]) {
        // One slab over the whole box.
        0 => masses.push(mass(f, [0.0, 0.0, 1.0, 1.0], 1.0)),
        // A stepped tower, tallest at the back.
        1 => {
            let parts = pick(&mut r.plan, &[2usize, 3]);
            let heights = if parts == 3 {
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
                let v1 = if k + 1 == parts {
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
            podium.wall = Some(darker(wall, 0.15));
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
    const PAIRS: [([u8; 3], [u8; 3]); 5] = [
        (WHITE, ROAD),
        (SAND, DARK_RED),
        (ROCK, ASPHALT),
        (BLUE, ROAD),
        (DIRT, DARK_RED),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = darker(wall, r.tone.range(0.0, 0.08));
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
        m.wall = Some(darker(base, r.tone.range(0.0, 0.1)));
        m.roof_colour = Some(pick(
            &mut r.tone,
            &[DARK_RED, RED, GREEN, DARK_BLUE, GOLD, ORANGE, ROAD, WOOD],
        ));
        m.storeys = Some(storeys(h * block_h));
        masses.push(m);
    }
    if let Some(m) = masses.get_mut(1) {
        m.door = Some(darker(wall, 0.45));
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
    const PAIRS: [([u8; 3], [u8; 3]); 5] = [
        (WHITE, ROAD),
        (SAND, DARK_RED),
        (ROCK, ASPHALT),
        (WOOD, ROAD),
        (BLUE, DARK_RED),
    ];
    let (wall, roof) = pick(&mut r.tone, &PAIRS);
    let wall = darker(wall, r.tone.range(0.0, 0.1));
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
            darker(wall, r.tone.range(0.1, 0.25))
        });
        m.storeys = Some(storeys(h * block_h));
        if k == 0 {
            m.door = Some(darker(wall, 0.5));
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
    const PAIRS: [([u8; 3], [u8; 3]); 5] = [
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
    let wall = darker(wall, r.tone.range(0.0, 0.08));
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
    hall.door = Some(darker(wall, 0.45));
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
    annex.wall = Some(darker(wall, 0.15));
    annex.storeys = Some(1);
    masses.push(annex);
    if r.plan.chance(0.5) {
        let tw = grid(&mut r.plan, 0.12, 0.2);
        let u0 = if r.plan.chance(0.5) { 0.0 } else { 1.0 - tw };
        let mut tower = mass(f, [u0, depth - 0.05, u0 + tw, 1.0], 1.0);
        tower.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Hip]);
        tower.wall = Some(darker(wall, 0.1));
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
    kiosk.door = Some(darker(wall, 0.45));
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
        (darker(WHITE, 0.04), ROAD),
        (darker(SAND, 0.04), ROAD),
        (darker(WHITE, 0.08), ROAD),
    ];
    let (wall, roof) = pick(&mut r.tone, &pairs);
    let wall = darker(wall, r.tone.range(0.0, 0.05));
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
    wing.wall = Some(darker(wall, 0.08));
    wing.storeys = Some(storeys(h * wing_h).clamp(1, 3));
    wing.door = Some(darker(wall, 0.45));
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

/// Placeholder until the recipe lands (#2565 revision): reuses `station`.
pub(super) fn fast_food(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    station(f, site, r)
}

/// Placeholder until the recipe lands (#2565 revision): reuses `station`.
pub(super) fn big_box(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    station(f, site, r)
}

/// Placeholder until the recipe lands (#2565 revision): reuses `station`.
pub(super) fn kiosk(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    station(f, site, r)
}

/// Placeholder until the recipe lands (#2565 revision): reuses `office`.
pub(super) fn notched_office(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    office(f, site, r)
}

/// Placeholder until the recipe lands (#2565 revision): reuses `office`.
pub(super) fn court_office(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    office(f, site, r)
}

/// Placeholder until the recipe lands (#2565 revision): reuses `station`.
pub(super) fn depot(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    station(f, site, r)
}
