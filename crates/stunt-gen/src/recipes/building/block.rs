//! Designs for the block kinds (#2565).

use crate::colour::Colour;
use crate::parts::wall::Plan;
use crate::rng::Rng;

use super::{
    ASPHALT, Awning, Axis, BLUE, Bands, BuildingParams, DARK_BLUE, DARK_RED, DARK_WOOD, DIRT,
    Frame, GOLD, GREEN, ORANGE, RED, ROAD, ROCK, Roof, SAND, Site, Streams, Symbol, Trim, WHITE,
    WOOD, grid, mass, params, pick, snap, storeys,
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

/// A city block: seven abutting grounded masses tiling the whole box, stepped from one
/// narrow tower-like peak through a secondary mass to very low neighbours (#2522). Muted
/// stone and grey walls in dark grey roofs; the secondary mass alone carries a restrained
/// brick accent and the peak a single slim glazing band. With `street`, [`street_block`]
/// draws it instead.
pub(super) fn city_block(f: Frame, street: bool, site: &Site, r: &mut Streams) -> BuildingParams {
    if street {
        return street_block(f, site, r);
    }
    let wall = pick(
        &mut r.tone,
        &[ROCK, ROAD, SAND.darker(0.38), ROCK.darker(0.18)],
    )
    .darker(r.tone.range(0.0, 0.05));
    let windows = pick(&mut r.tone, &[ASPHALT, ROAD.darker(0.3)]);
    // Muted warm brick and brown, as the doc comment promises: red clearly over green
    // over blue, never the yellow-olive of darkened sand or dirt.
    let accent = pick(
        &mut r.tone,
        &[
            ORANGE.darker(0.08),
            DARK_RED.darker(0.12),
            WOOD.darker(0.22),
            DARK_WOOD.darker(0.08),
        ],
    );
    // Three columns cut at seeded positions. The peak column is cut into three along the
    // depth instead of two, so the middle segment is a narrow cell in both directions
    // (about a third of the box each way) with a low neighbour before and behind it; the
    // other columns split in two. Seven grounded masses tile the box, leaving one mass
    // under the cap for a feature tower.
    let c1 = grid(&mut r.plan, 0.28, 0.38);
    let c2 = grid(&mut r.plan, c1 + 0.28, 0.72);
    let peak_col = pick(&mut r.plan, &[0usize, 1, 2]);
    let mut uvs: Vec<[f32; 4]> = Vec::new();
    let mut peak = 0usize;
    for (col, (u0, u1)) in [(0.0, c1), (c1, c2), (c2, 1.0)].iter().enumerate() {
        if col == peak_col {
            let p1 = grid(&mut r.plan, 0.3, 0.38);
            let p2 = snap(p1 + grid(&mut r.plan, 0.28, 0.34), p1 + 0.25, 0.8);
            uvs.push([*u0, 0.0, *u1, p1]);
            peak = uvs.len();
            uvs.push([*u0, p1, *u1, p2]);
            uvs.push([*u0, p2, *u1, 1.0]);
        } else {
            let d = grid(&mut r.plan, 0.42, 0.58);
            uvs.push([*u0, 0.0, *u1, d]);
            uvs.push([*u0, d, *u1, 1.0]);
        }
    }
    let others: Vec<usize> = (0..uvs.len()).filter(|&i| i != peak).collect();
    let secondary = pick(&mut r.plan, &others);
    let mut masses = Vec::new();
    for (i, &uv) in uvs.iter().enumerate() {
        // One narrow peak at the top, one secondary at about half its height, and very
        // low neighbours: a tower among low roofs, not a mid-rise cluster.
        let h = if i == peak {
            1.0
        } else if i == secondary {
            snap(r.plan.range(0.35, 0.5), 0.35, 0.5)
        } else {
            snap(r.plan.range(0.1, 0.22), 0.1, 0.22)
        };
        let m_wall = if i == secondary {
            accent
        } else {
            wall.darker(r.tone.range(0.0, 0.1))
        };
        let mut m = mass(f, uv, h);
        m.wall = Some(m_wall);
        m.roof = Roof::Flat;
        // Dark greys only, varied a little per mass so the divisions read from above.
        m.roof_colour = Some(pick(
            &mut r.tone,
            &[ASPHALT, ASPHALT.darker(0.15), ROAD.darker(0.22)],
        ));
        m.storeys = Some(storeys(site.size[1] * h).clamp(1, 5));
        if i == peak {
            // One slim horizontal glazing stripe on the peak: wall over and under a dark band.
            m.bands = Some(Bands {
                colours: vec![m_wall, m_wall, m_wall, windows, m_wall, m_wall, m_wall],
                n: 7,
                across: Axis::Y,
                check: false,
                rows: 0,
            });
        }
        if uv[1] == 0.0 {
            m.door = Some(m_wall.darker(0.45));
        }
        masses.push(m);
    }
    let mut p = params(wall, ASPHALT, Some(windows), masses);
    p.storeys = storeys(site.size[1]).clamp(2, 5);
    p
}

/// A city block with open ground through it (#3052): one dark tower and six separate low
/// buildings on flat paving. The front quarter at the `u = 1` end stays open, and a street
/// runs from it to the back.
fn street_block(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let wall = pick(
        &mut r.tone,
        &[ROCK, ROAD, SAND.darker(0.38), ROCK.darker(0.18)],
    )
    .darker(r.tone.range(0.0, 0.05));
    let windows = pick(&mut r.tone, &[ASPHALT, ROAD.darker(0.3)]);
    let accent = pick(&mut r.tone, &[ORANGE.darker(0.08), WOOD.darker(0.22)]);
    let h = site.size[1];

    let mut paving = mass(f, [0.0, 0.0, 1.0, 1.0], 0.05);
    paving.wall = Some(ROCK.darker(0.08));
    paving.storeys = Some(0);
    paving.open_ground = true;
    paving.trim = Some(Trim::Paving);

    // The tower stands beside the lot, its near side on the street.
    let tower_u = grid(&mut r.plan, 0.4, 0.45);
    let tower_v = grid(&mut r.plan, 0.25, 0.3);
    let mut tower = mass(f, [tower_u, 0.05, 0.65, tower_v], 1.0);
    let dark = wall.darker(0.32);
    tower.wall = Some(dark);
    tower.roof = Roof::Hip;
    tower.pitch = Some(0.08);
    tower.roof_colour = Some(ASPHALT.darker(0.25));
    tower.door = Some(dark.darker(0.45));
    tower.bands = Some(Bands {
        colours: vec![dark, dark, windows, dark, dark, windows, dark],
        n: 7,
        across: Axis::Y,
        check: false,
        rows: 0,
    });

    // West column, front and back; the middle column behind the tower; east of the street.
    let west_front = [
        0.0,
        0.0,
        grid(&mut r.plan, 0.25, 0.3),
        grid(&mut r.plan, 0.35, 0.45),
    ];
    let west_back = [
        0.0,
        grid(&mut r.plan, 0.55, 0.6),
        grid(&mut r.plan, 0.25, 0.3),
        1.0,
    ];
    let lows = [
        (west_front, Roof::Flat),
        (west_back, Roof::Gable),
        ([tower_u - 0.05, 0.4, 0.65, 0.65], Roof::Hip),
        ([0.35, 0.75, 0.65, 1.0], Roof::Flat),
        ([0.75, 0.5, 1.0, grid(&mut r.plan, 0.65, 0.75)], Roof::Flat),
        ([0.75, 0.8, 1.0, 1.0], Roof::Shed),
    ];
    let mut masses = vec![paving, tower];
    for (k, (uv, roof)) in lows.into_iter().enumerate() {
        let low = grid(&mut r.plan, 0.15, 0.3);
        let mut m = mass(f, uv, low);
        let own = if k == 4 {
            accent
        } else {
            wall.darker(r.tone.range(0.0, 0.1))
        };
        m.wall = Some(own);
        m.roof = roof;
        m.ridge = Some(f.ridge(k == 1));
        m.low = Some(f.front);
        m.roof_colour = Some(pick(
            &mut r.tone,
            &[ASPHALT, ASPHALT.darker(0.15), ROAD.darker(0.22)],
        ));
        m.storeys = Some(storeys(h * low).clamp(1, 2));
        // Doors face the front: onto the lot, or the block's own front edge.
        if k == 0 || k == 4 {
            m.door = Some(own.darker(0.45));
        }
        masses.push(m);
    }
    let mut p = params(wall, ASPHALT, Some(windows), masses);
    p.storeys = 2;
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
    slab.open_ground = true;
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
    apron.open_ground = true;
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
    lot.open_ground = true;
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
    lot.open_ground = true;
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
    fn city_block_tiles_its_box_with_a_stepped_skyline_and_one_banded_peak() {
        use crate::space::Side;
        for size in [[12.0, 9.0, 12.0], [12.0, 7.0, 9.0], [6.0, 14.0, 20.0]] {
            for front in [None, Some(Side::E), Some(Side::N)] {
                for seed in 0..12 {
                    let p = KindParams {
                        kind: Kind::CityBlock,
                        front,
                        style: None,
                        features: Vec::new(),
                    };
                    let site = Site {
                        size,
                        seed,
                        budget: 2000,
                    };
                    let d = design(&p, &site);
                    let what = format!("{size:?} {front:?} seed {seed}");
                    check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| panic!("{what}: {e}"));
                    assert_eq!(d.masses.len(), 7, "{what}: seven masses");
                    // The masses tile the box: full extent on both ground axes, no gap or overlap.
                    let area: f32 = d
                        .masses
                        .iter()
                        .map(|m| (m.rect[2] - m.rect[0]) * (m.rect[3] - m.rect[1]))
                        .sum();
                    assert!((area - 1.0).abs() < 1e-3, "{what}: tiled area {area}");
                    for (lo, hi) in [(0, 2), (1, 3)] {
                        let lo_v = d.masses.iter().map(|m| m.rect[lo]).fold(f32::MAX, f32::min);
                        let hi_v = d.masses.iter().map(|m| m.rect[hi]).fold(f32::MIN, f32::max);
                        assert!(
                            lo_v.abs() < 1e-4 && (hi_v - 1.0).abs() < 1e-4,
                            "{what}: axis {lo} spans {lo_v}..{hi_v}"
                        );
                    }
                    // Every mass abuts a neighbour along a shared edge segment.
                    for (i, a) in d.masses.iter().enumerate() {
                        let abuts = d.masses.iter().enumerate().any(|(j, b)| {
                            if j == i {
                                return false;
                            }
                            let side_by_side = (a.rect[2] - b.rect[0]).abs() < 1e-4
                                || (b.rect[2] - a.rect[0]).abs() < 1e-4;
                            let z_overlap =
                                a.rect[1].max(b.rect[1]) < a.rect[3].min(b.rect[3]) - 1e-4;
                            let front_to_back = (a.rect[3] - b.rect[1]).abs() < 1e-4
                                || (b.rect[3] - a.rect[1]).abs() < 1e-4;
                            let x_overlap =
                                a.rect[0].max(b.rect[0]) < a.rect[2].min(b.rect[2]) - 1e-4;
                            (side_by_side && z_overlap) || (front_to_back && x_overlap)
                        });
                        assert!(abuts, "{what}: mass {i} abuts a neighbour");
                    }
                    // A stepped skyline: one peak, one secondary, the rest low masses.
                    let mut hs: Vec<f32> = d.masses.iter().map(|m| m.h).collect();
                    hs.sort_by(f32::total_cmp);
                    assert!(
                        (hs.last().copied().unwrap_or(0.0) - 1.0).abs() < 1e-4,
                        "{what}: tallest reaches the top"
                    );
                    let second = hs.iter().rev().nth(1).copied().unwrap_or(0.0);
                    assert!(
                        (0.35..=0.5).contains(&second),
                        "{what}: secondary mass {second}"
                    );
                    for &h in hs.iter().take(hs.len() - 2) {
                        assert!((0.1..=0.22).contains(&h), "{what}: low mass height {h}");
                    }
                    for m in &d.masses {
                        assert_eq!(m.y0, 0.0, "{what}: every mass is grounded");
                    }
                    let mut distinct: Vec<u32> = hs.iter().map(|h| h.to_bits()).collect();
                    distinct.dedup();
                    assert!(
                        distinct.len() >= 3,
                        "{what}: {} distinct heights",
                        distinct.len()
                    );
                    let tallest = d
                        .masses
                        .iter()
                        .max_by(|a, b| a.h.total_cmp(&b.h))
                        .expect("a mass");
                    let t_area =
                        (tallest.rect[2] - tallest.rect[0]) * (tallest.rect[3] - tallest.rect[1]);
                    assert!(
                        (0.05..=0.18).contains(&t_area),
                        "{what}: narrow tallest mass area {t_area}"
                    );
                    assert!(
                        tallest.rect[2] - tallest.rect[0] <= 0.45
                            && tallest.rect[3] - tallest.rect[1] <= 0.45,
                        "{what}: tallest mass spans {} by {}",
                        tallest.rect[2] - tallest.rect[0],
                        tallest.rect[3] - tallest.rect[1]
                    );
                    // Only the peak is banded, and no wall, band or roof is blue or striped
                    // white: dark grey roofs, a quiet wall palette.
                    let banded: Vec<_> = d.masses.iter().filter(|m| m.bands.is_some()).collect();
                    assert_eq!(banded.len(), 1, "{what}: one banded mass");
                    assert!(
                        (banded.first().expect("one banded mass").h - 1.0).abs() < 1e-4,
                        "{what}: the peak carries the band"
                    );
                    for m in &d.masses {
                        assert_ne!(m.wall, Some(BLUE), "{what}: blue wall");
                        assert_ne!(m.wall, Some(DARK_BLUE), "{what}: blue wall");
                        assert_ne!(m.roof_colour, Some(BLUE), "{what}: blue roof");
                        assert_ne!(m.roof_colour, Some(DARK_BLUE), "{what}: blue roof");
                        assert!(m.roof_colour.is_some(), "{what}: grey roof set per mass");
                        if let Some(b) = &m.bands {
                            assert!(
                                !b.colours.contains(&WHITE)
                                    && !b.colours.contains(&BLUE)
                                    && !b.colours.contains(&DARK_BLUE),
                                "{what}: no white/blue stripes"
                            );
                        }
                    }
                    // The secondary mass (the one at half the peak's height) alone
                    // carries the brick accent: muted and warm, red over green over
                    // blue, never the yellow-olive of darkened sand or dirt.
                    let secondaries: Vec<_> = d
                        .masses
                        .iter()
                        .filter(|m| (0.35..=0.5).contains(&m.h))
                        .collect();
                    assert_eq!(secondaries.len(), 1, "{what}: one secondary mass");
                    let accent = secondaries
                        .first()
                        .expect("the secondary mass")
                        .wall
                        .expect("the secondary mass has a wall");
                    let [ar, ag, ab] = accent.0;
                    assert!(
                        ar > ag + 24 && ag >= ab && ar < 170,
                        "{what}: muted warm brick accent {accent:?}"
                    );
                    // Deterministic, and within budget as a built model.
                    assert_eq!(design(&p, &site), d, "{what}: repeats");
                    let mut model = Model::new();
                    Building::build(&p, &site, &mut model);
                    assert!(model.tris() <= 2000, "{what}: within budget");
                }
            }
        }
    }

    /// No wall of the feature tower lies in the plane of another mass's wall facing the same
    /// way where the two overlap: in two colours they would z-fight.
    fn assert_tower_shares_no_wall_plane() {
        use crate::space::Side;
        for front in [Side::S, Side::N, Side::E, Side::W] {
            for seed in 0..64 {
                let site = Site {
                    size: [36.1, 20.0, 36.1],
                    seed,
                    budget: 2000,
                };
                let p = KindParams {
                    kind: Kind::CityBlock,
                    front: Some(front),
                    style: None,
                    features: vec![Feature::Tower],
                };
                let d = design(&p, &site);
                let (tower, bodies) = d.masses.split_last().expect("the tower is last");
                assert!(tower.blank && tower.y0 > 0.0, "{front:?} seed {seed}");
                assert!(
                    bodies.iter().any(|m| (m.y0 + m.h - tower.y0).abs() < 1e-4
                        && m.rect[0] <= tower.rect[0] + 1e-4
                        && m.rect[1] <= tower.rect[1] + 1e-4
                        && m.rect[2] >= tower.rect[2] - 1e-4
                        && m.rect[3] >= tower.rect[3] - 1e-4),
                    "{front:?} seed {seed}: the tower stands on the peak's roof"
                );
                for m in bodies {
                    let tall = m.y0.max(tower.y0) < (m.y0 + m.h).min(tower.y0 + tower.h) - 1e-4;
                    for side in 0..4usize {
                        let (lo, hi) = if side % 2 == 0 { (1, 3) } else { (0, 2) };
                        let wide =
                            m.rect[lo].max(tower.rect[lo]) < m.rect[hi].min(tower.rect[hi]) - 1e-4;
                        let flush = (m.rect[side] - tower.rect[side]).abs() < 1e-4;
                        assert!(
                            !(flush && wide && tall),
                            "{front:?} seed {seed}: the tower shares a wall plane on side {side}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_street_city_block_keeps_its_lot_and_street_open() {
        use crate::space::Side;
        // The open ground, `[u0, v0, u1, v1]` from the front: a lot at one front corner and a
        // street from it to the back.
        const OPEN: [[f32; 4]; 2] = [[0.65, 0.0, 1.0, 0.45], [0.65, 0.0, 0.75, 1.0]];
        let size = [36.1, 20.0, 36.1];
        for front in [Side::S, Side::N, Side::E, Side::W] {
            let frame = Frame { front };
            for seed in 0..40 {
                let what = format!("{front:?} seed {seed}");
                let p = KindParams {
                    kind: Kind::CityBlock,
                    front: Some(front),
                    style: None,
                    features: vec![Feature::Street],
                };
                let site = Site {
                    size,
                    seed,
                    budget: 2000,
                };
                let d = design(&p, &site);
                check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| panic!("{what}: {e}"));
                // Every building stands clear of the next; the first mass is the paving.
                for (i, a) in d.masses.iter().enumerate().skip(1) {
                    for b in &d.masses[i + 1..] {
                        let ([ax0, az0, ax1, az1], [bx0, bz0, bx1, bz1]) = (a.rect, b.rect);
                        let gap = (bx0 - ax1).max(ax0 - bx1).max((bz0 - az1).max(az0 - bz1));
                        let clear = gap > 0.01;
                        assert!(clear, "{what}: two buildings touch");
                    }
                }
                let tall = d.masses.iter().filter(|m| m.y0 + m.h > 0.35).count();
                assert_eq!(tall, 1, "{what}: one tower over low buildings");
                let mut m = Model::new();
                Building::build(&p, &site, &mut m);
                assert!(m.tris() <= 2000, "{what}: within budget");
                let mesh = m.finish(size);
                let points = || mesh.triangles.iter().flat_map(|(t, _)| t.iter());
                let lo: [f32; 3] =
                    std::array::from_fn(|a| points().map(|p| p[a]).fold(f32::MAX, f32::min));
                for open in OPEN {
                    let [x0, z0, x1, z1] = frame.rect(open);
                    // Just inside the open ground, from just above the paving to the low roofs.
                    let min = [lo[0] + x0 * size[0], lo[1] + 0.1, lo[2] + z0 * size[2]];
                    let max = [
                        lo[0] + x1 * size[0],
                        lo[1] + 0.35 * size[1],
                        lo[2] + z1 * size[2],
                    ];
                    for (t, _) in &mesh.triangles {
                        let inside = (0..3).all(|a| {
                            let (a0, a1) = t
                                .iter()
                                .fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p[a]), h.max(p[a])));
                            a0 < max[a] - 0.01 && a1 > min[a] + 0.01
                        });
                        assert!(!inside, "{what}: a face stands in the open ground {t:?}");
                    }
                    // Paving lies under it.
                    let mid = [f32::midpoint(min[0], max[0]), f32::midpoint(min[2], max[2])];
                    let paved = mesh.triangles.iter().any(|(t, _)| {
                        let level = t.iter().all(|p| p[1] <= lo[1] + 0.1);
                        let side = |a: [f32; 3], b: [f32; 3]| {
                            (b[0] - a[0]) * (mid[1] - a[2]) - (b[2] - a[2]) * (mid[0] - a[0])
                        };
                        let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
                        level && (s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0))
                    });
                    assert!(paved, "{what}: the open ground is paved");
                }
            }
        }
    }

    #[test]
    fn city_block_tower_feature_adds_one_tower_within_the_mass_cap() {
        use crate::space::Side;
        // A row-sized box with a fixed seed and an explicit south front.
        assert_tower_shares_no_wall_plane();
        let site = Site {
            size: [36.1, 20.0, 36.1],
            seed: 35,
            budget: 2000,
        };
        let row = |features| KindParams {
            kind: Kind::CityBlock,
            front: Some(Side::S),
            style: None,
            features,
        };
        let plain = design(&row(Vec::new()), &site);
        let featured = design(&row(vec![Feature::Tower]), &site);
        check_up_to(&featured, DESIGN_MASSES).unwrap_or_else(|e| panic!("featured: {e}"));
        assert_eq!(
            featured.masses.len(),
            plain.masses.len() + 1,
            "the tower feature adds exactly one mass"
        );
        assert_eq!(
            featured.masses.len(),
            DESIGN_MASSES,
            "seven bodies and the tower"
        );
        // A plain city block sets a storey count on every mass, so the windowless mass
        // reaching the top over a plain body's footprint is the feature tower.
        let towers: Vec<_> = featured
            .masses
            .iter()
            .filter(|m| m.storeys == Some(0))
            .collect();
        assert_eq!(towers.len(), 1, "exactly one windowless tower mass");
        let tower = towers.first().expect("one tower mass");
        assert!(tower.blank, "the city-block tower draws no windows");
        assert!(
            (tower.y0 + tower.h - 1.0).abs() < 1e-4,
            "the tower reaches the top: {}",
            tower.y0 + tower.h
        );
        // The peak is the plain block's one banded mass, and the tower must stand
        // within that exact footprint, not within any mass's: anchoring on the
        // secondary mass instead would still pass a looser any-mass check when the
        // secondary shares the peak's column.
        let peaks: Vec<_> = plain.masses.iter().filter(|m| m.bands.is_some()).collect();
        assert_eq!(peaks.len(), 1, "exactly one banded peak mass");
        let peak = peaks.first().expect("the one banded peak mass");
        assert!(
            (peak.h - 1.0).abs() < 1e-4,
            "the banded mass is the peak reaching the top"
        );
        assert!(
            tower.rect[0] >= peak.rect[0] - 1e-4
                && tower.rect[1] >= peak.rect[1] - 1e-4
                && tower.rect[2] <= peak.rect[2] + 1e-4
                && tower.rect[3] <= peak.rect[3] + 1e-4,
            "the tower {:?} stands within the exact peak footprint {:?}",
            tower.rect,
            peak.rect
        );
        // On a city block the tower takes most of the peak cell, flat-topped and
        // darker than the peak in wall and roof, so it reads as a block tower over
        // the low masses rather than a chimney on the peak.
        let (pw, pd) = (peak.rect[2] - peak.rect[0], peak.rect[3] - peak.rect[1]);
        let (tw, td) = (tower.rect[2] - tower.rect[0], tower.rect[3] - tower.rect[1]);
        assert!(
            tw >= 0.7 * pw && td >= 0.7 * pd && tw <= pw + 1e-4 && td <= pd + 1e-4,
            "the tower spans {tw} by {td} of the peak's {pw} by {pd}"
        );
        assert_eq!(
            tower.roof,
            Roof::Flat,
            "the city-block tower is flat-topped"
        );
        let ink =
            |c: Option<Colour>| c.map_or(0, |c| c.0.iter().map(|b| u32::from(*b)).sum::<u32>());
        assert!(
            ink(tower.wall) < ink(peak.wall),
            "the tower wall {:?} is darker than the peak wall {:?}",
            tower.wall,
            peak.wall
        );
        assert!(
            ink(tower.roof_colour) < ink(peak.roof_colour),
            "the tower roof {:?} is darker than the peak roof {:?}",
            tower.roof_colour,
            peak.roof_colour
        );
        // Other kinds keep the generic tower: a fifth to a third of their main body's
        // width (and at most two fifths of its depth), never most of it.
        let office = |features| KindParams {
            kind: Kind::Office,
            front: Some(Side::S),
            style: None,
            features,
        };
        let mut checked = false;
        for seed in 0..40u32 {
            let office_site = Site {
                size: [36.1, 20.0, 36.1],
                seed,
                budget: 2000,
            };
            let office_plain = design(&office(Vec::new()), &office_site);
            let Some(main_body) = office_plain
                .masses
                .iter()
                .max_by(|a, b| a.h.total_cmp(&b.h))
            else {
                continue;
            };
            let (mw, md) = (
                main_body.rect[2] - main_body.rect[0],
                main_body.rect[3] - main_body.rect[1],
            );
            if mw < 0.9 || md < 0.9 {
                continue;
            }
            let featured_office = design(&office(vec![Feature::Tower]), &office_site);
            let generic: Vec<_> = featured_office
                .masses
                .iter()
                .filter(|m| m.storeys == Some(0) && (m.y0 + m.h - 1.0).abs() < 1e-4)
                .collect();
            assert_eq!(generic.len(), 1, "seed {seed}: one generic tower mass");
            let generic = generic.first().expect("one generic tower mass");
            let (gw, gd) = (
                generic.rect[2] - generic.rect[0],
                generic.rect[3] - generic.rect[1],
            );
            assert!(
                gw <= 0.3 * mw + 1e-4 && gd <= 0.4 * md + 1e-4,
                "seed {seed}: generic tower spans {gw} by {gd} of its body's {mw} by {md}"
            );
            checked = true;
            break;
        }
        assert!(checked, "some office seed has a whole-box main body");
        let mut model = Model::new();
        Building::build(&row(vec![Feature::Tower]), &site, &mut model);
        assert!(model.tris() <= 2000, "featured design within budget");
    }

    #[test]
    fn rising_features_anchor_on_the_city_block_peak_only() {
        use crate::space::Side;
        fn spires(d: &BuildingParams) -> Vec<&crate::recipes::building::Mass> {
            d.masses
                .iter()
                .filter(|m| m.plan == Plan::Octagon && m.roof == Roof::Cone && m.pitch == Some(0.9))
                .collect()
        }
        let site = |seed| Site {
            size: [36.1, 20.0, 36.1],
            seed,
            budget: 2000,
        };
        let row = |kind, features| KindParams {
            kind,
            front: Some(Side::S),
            style: None,
            features,
        };
        let within = |inner: [f32; 4], outer: [f32; 4]| {
            inner[0] >= outer[0] - 1e-4
                && inner[1] >= outer[1] - 1e-4
                && inner[2] <= outer[2] + 1e-4
                && inner[3] <= outer[3] + 1e-4
        };
        // A spire (no tower to carry it) rises from the city block's banded peak,
        // centred on that exact cell, for every seed tried.
        for seed in 0..6u32 {
            let plain = design(&row(Kind::CityBlock, Vec::new()), &site(seed));
            let peak = plain
                .masses
                .iter()
                .find(|m| m.bands.is_some())
                .expect("the banded peak mass");
            let featured = design(&row(Kind::CityBlock, vec![Feature::Spire]), &site(seed));
            let found = spires(&featured);
            assert_eq!(found.len(), 1, "seed {seed}: one spire mass");
            let spire = found.first().expect("one spire mass");
            assert!(
                within(spire.rect, peak.rect),
                "seed {seed}: spire {:?} within the peak {:?}",
                spire.rect,
                peak.rect
            );
        }
        // The eligibility is the city block's alone: a plant's banded gantry frame
        // stays a fixture, so its spire anchors on the tank beside it, not the frame.
        let plant_plain = design(&row(Kind::Plant, Vec::new()), &site(3));
        let frame = plant_plain
            .masses
            .iter()
            .find(|m| m.bands.is_some())
            .expect("the banded gantry frame");
        let plant_featured = design(&row(Kind::Plant, vec![Feature::Spire]), &site(3));
        let found = spires(&plant_featured);
        assert_eq!(found.len(), 1, "plant: one spire mass");
        let spire = found.first().expect("one spire mass");
        assert!(
            !within(spire.rect, frame.rect),
            "plant: spire {:?} is not within the banded frame {:?}",
            spire.rect,
            frame.rect
        );
    }
}
