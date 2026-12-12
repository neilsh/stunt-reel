//! Kind-based buildings (#2559 sample): a row names a kind and the recipe designs the building.
//!
//! A row gives `kind` (and at most the side its front faces); the prop's box and the row's seed
//! do the rest. Each kind's recipe draws, from named [`Rng`] streams, a layout from the kind's
//! plan forms, heights, roofs, a colour scheme from the kind's few, and a sign symbol, then hands
//! the [`BuildingParams`] it designed to the [`Building`] template. Nothing in a recipe comes
//! from a game shape: two rows of one kind differ by seed, not by copying an original (#2559).

use serde::Deserialize;

use crate::building::{Awning, Axis, Bands, Building, BuildingParams, Emblem, Mass};
use crate::model::Model;
use crate::parts::front::Shape;
use crate::parts::roof::Roof;
use crate::parts::symbol::Symbol;
use crate::parts::tone::darker;
use crate::parts::wall::Side;
use crate::rng::Rng;
use crate::template::{Site, Template};

/// The kind-based building template.
#[derive(Clone, Copy, Debug)]
pub struct BuildingKind;

/// What a building is.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A shed for goods: one to two bays under gable, barrel or shed roofs, a loading door.
    Warehouse,
    /// A civic hall: a taller centre or front tower with a clock, lower wings.
    TownHall,
    /// A theatre or cinema: an auditorium behind a lit front with a marquee.
    Theatre,
    /// A shop: one or two units, awnings, a sign.
    Store,
    /// Rooms to stay in: a slab on a podium, or two wings.
    Hotel,
    /// Plain low offices or works: one to three flat-roofed blocks.
    LowBlock,
}

/// What a kind-based row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct KindParams {
    /// What the building is.
    pub kind: Kind,
    /// The side its door and sign face; the long side facing `-z` or `-x` when absent.
    #[serde(default)]
    pub front: Option<Side>,
}

impl Template for BuildingKind {
    const NAME: &'static str = "building_kind";
    const FLOOR: u32 = Building::FLOOR;
    type Params = KindParams;

    fn build(p: &KindParams, site: &Site, m: &mut Model) {
        Building::build(&design(p, site), site, m);
    }
}

// Colours: the open-model island's palette anchors, picked by eye (`data/open/palette.toml`).
const WHITE: [u8; 3] = [230, 235, 240];
const SAND: [u8; 3] = [230, 212, 160];
const DIRT: [u8; 3] = [210, 180, 130];
const WOOD: [u8; 3] = [170, 130, 95];
const DARK_WOOD: [u8; 3] = [130, 95, 70];
const ROCK: [u8; 3] = [150, 160, 180];
const ROAD: [u8; 3] = [110, 118, 140];
const ASPHALT: [u8; 3] = [81, 85, 102];
const BLUE: [u8; 3] = [90, 160, 220];
const DARK_BLUE: [u8; 3] = [60, 110, 180];
const RED: [u8; 3] = [200, 80, 75];
const DARK_RED: [u8; 3] = [150, 60, 60];
const ORANGE: [u8; 3] = [156, 84, 52];
const GREEN: [u8; 3] = [72, 150, 70];
const GOLD: [u8; 3] = [236, 200, 124];

/// About how tall a storey is, in metres.
const STOREY: f32 = 3.2;

/// `xs`' entry the stream picks; `xs` is never empty.
fn pick_ref<'a, T>(r: &mut Rng, xs: &'a [T]) -> &'a T {
    let len = u32::try_from(xs.len()).unwrap_or(1).max(1);
    let k = usize::try_from(r.next_u32() % len).unwrap_or(0);
    xs.get(k)
        .or_else(|| xs.first())
        .unwrap_or_else(|| unreachable!("a kind's lists are never empty"))
}

/// A copy of `xs`' entry the stream picks.
fn pick<T: Clone>(r: &mut Rng, xs: &[T]) -> T {
    pick_ref(r, xs).clone()
}

/// `v` on the 0.05 grid, inside `lo..=hi`.
fn snap(v: f32, lo: f32, hi: f32) -> f32 {
    ((v.clamp(lo, hi) / 0.05).round() * 0.05).clamp(0.0, 1.0)
}

/// A draw in `lo..hi` on the grid.
fn grid(r: &mut Rng, lo: f32, hi: f32) -> f32 {
    snap(r.range(lo, hi), lo, hi)
}

/// The recipe's frame: `u` runs along the front, `v` from the front (0) to the back (1).
#[derive(Clone, Copy, Debug)]
struct Frame {
    front: Side,
}

impl Frame {
    /// The box rectangle `[x0, z0, x1, z1]` of `[u0, v0, u1, v1]`.
    const fn rect(self, [u0, v0, u1, v1]: [f32; 4]) -> [f32; 4] {
        match self.front {
            Side::S => [u0, v0, u1, v1],
            Side::N => [u0, 1.0 - v1, u1, 1.0 - v0],
            Side::W => [v0, u0, v1, u1],
            Side::E => [1.0 - v1, u0, 1.0 - v0, u1],
        }
    }

    /// The ridge axis of a roof running along `u` (or across, from front to back).
    const fn ridge(self, along_u: bool) -> Axis {
        match (self.front, along_u) {
            (Side::S | Side::N, true) | (Side::E | Side::W, false) => Axis::X,
            _ => Axis::Z,
        }
    }

    /// The side behind the front.
    const fn back(self) -> Side {
        match self.front {
            Side::S => Side::N,
            Side::N => Side::S,
            Side::E => Side::W,
            Side::W => Side::E,
        }
    }

    /// Metres along `u` and `v` of a box `[w, h, l]`.
    const fn span(self, [w, _, l]: [f32; 3]) -> [f32; 2] {
        match self.front {
            Side::S | Side::N => [w, l],
            Side::E | Side::W => [l, w],
        }
    }
}

/// A mass over `uv` of the frame, `h` of the box tall.
fn mass(f: Frame, uv: [f32; 4], h: f32) -> Mass {
    Mass {
        rect: f.rect(uv),
        h,
        ..Mass::default()
    }
}

/// Storeys of windows for a wall `metres` tall.
fn storeys(metres: f32) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "1..=12"
    )]
    let n = (metres / STOREY).floor().clamp(1.0, 12.0) as u8;
    n
}

/// The building `p` names at `site`.
#[must_use]
pub fn design(p: &KindParams, site: &Site) -> BuildingParams {
    let [w, _, l] = site.size;
    let front = p.front.unwrap_or(if w >= l { Side::S } else { Side::W });
    let f = Frame { front };
    let mut r = Streams {
        plan: Rng::new(site.seed, "plan"),
        roof: Rng::new(site.seed, "roof"),
        tone: Rng::new(site.seed, "tone"),
        sign: Rng::new(site.seed, "sign"),
    };
    let mut b = match p.kind {
        Kind::Warehouse => warehouse(f, site, &mut r),
        Kind::TownHall => town_hall(f, site, &mut r),
        Kind::Theatre => theatre(f, site, &mut r),
        Kind::Store => store(f, site, &mut r),
        Kind::Hotel => hotel(f, site, &mut r),
        Kind::LowBlock => low_block(f, site, &mut r),
    };
    b.front = front;
    // The tallest mass reaches the box's top, so the model fills it.
    let top = b.masses.iter().map(|m| m.y0 + m.h).fold(0.0, f32::max);
    if let Some(m) = b
        .masses
        .iter_mut()
        .find(|m| (m.y0 + m.h - top).abs() < 1e-4)
    {
        m.h = 1.0 - m.y0;
    }
    b
}

/// The recipe's random streams, one per aspect, so a change to one never reshuffles another.
struct Streams {
    plan: Rng,
    roof: Rng,
    tone: Rng,
    sign: Rng,
}

/// A design with walls `wall`, roofs `roof`, windows `windows` and these masses.
fn params(
    wall: [u8; 3],
    roof: [u8; 3],
    windows: Option<[u8; 3]>,
    masses: Vec<Mass>,
) -> BuildingParams {
    BuildingParams {
        wall,
        roof_colour: Some(roof),
        windows,
        storeys: 1,
        front: Side::S,
        masses,
    }
}

fn warehouse(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (SAND, ASPHALT),
            (ROCK, DARK_RED),
            (WOOD, ROAD),
            (WHITE, DARK_BLUE),
            (DIRT, DARK_RED),
            (DARK_RED, ROAD),
        ],
    );
    let wall = darker(wall, r.tone.range(0.0, 0.1));
    let shed_roof = pick(
        &mut r.roof,
        &[Roof::Gable, Roof::Barrel, Roof::Gable, Roof::Shed],
    );
    let ridge_along = r.roof.chance(0.5);
    let door = darker(wall, 0.45);
    let mut masses = Vec::new();
    match pick(&mut r.plan, &[0, 1, 2]) {
        // One shed.
        0 => masses.push(mass(f, [0.0, 0.0, 1.0, 1.0], 1.0)),
        // Two bays side by side, one lower.
        1 => {
            let m = grid(&mut r.plan, 0.4, 0.6);
            let low = grid(&mut r.plan, 0.7, 0.9);
            let (a, b) = if r.plan.chance(0.5) {
                (1.0, low)
            } else {
                (low, 1.0)
            };
            masses.push(mass(f, [0.0, 0.0, m, 1.0], a));
            masses.push(mass(f, [m, 0.0, 1.0, 1.0], b));
        }
        // A shed with a low office at a front corner.
        _ => {
            let a = grid(&mut r.plan, 0.2, 0.35);
            let depth = grid(&mut r.plan, 0.3, 0.5);
            let left = r.plan.chance(0.5);
            let (o, s) = if left {
                ([0.0, 0.0, a, depth], [a, 0.0, 1.0, 1.0])
            } else {
                ([1.0 - a, 0.0, 1.0, depth], [0.0, 0.0, 1.0 - a, 1.0])
            };
            masses.push(mass(f, s, 1.0));
            let mut office = mass(f, o, grid(&mut r.plan, 0.4, 0.6));
            office.wall = Some(pick(&mut r.tone, &[WHITE, SAND, ROCK]));
            office.windows = Some(ASPHALT);
            office.door = Some(ASPHALT);
            masses.push(office);
        }
    }
    for m in masses.iter_mut().filter(|m| m.windows.is_none()) {
        m.roof = shed_roof;
        m.ridge = Some(f.ridge(ridge_along));
        m.low = Some(f.back());
        m.pitch = Some(r.roof.range(0.2, 0.35));
        m.door = Some(door);
        m.door_at = Some([0.3, 0.7, r.plan.range(0.45, 0.6)]);
        m.storeys = Some(0);
    }
    if let Some(m) = masses.first_mut()
        && r.sign.chance(0.6)
    {
        m.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, ASPHALT]));
        m.symbol = Some(Symbol::Crate);
        m.sign_at = Some([0.62, 0.62, 0.9, 0.8]);
    }
    params(wall, roof, None, masses)
}

fn town_hall(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (WHITE, DARK_RED),
            (SAND, ASPHALT),
            (ROCK, DARK_BLUE),
            (DIRT, DARK_WOOD),
            (WHITE, GREEN),
        ],
    );
    let wall = darker(wall, r.tone.range(0.0, 0.08));
    let h = site.size[1];
    let wing_h = grid(&mut r.plan, 0.5, 0.75);
    let centre_roof = pick(&mut r.roof, &[Roof::Gable, Roof::Hip, Roof::Cone]);
    let wing_roof = pick(&mut r.roof, &[Roof::Hip, Roof::Flat, Roof::Gable]);
    let mut masses = Vec::new();
    let centre = if r.plan.chance(0.5) {
        // Wings either side of a taller centre.
        let c = grid(&mut r.plan, 0.15, 0.25);
        let back = grid(&mut r.plan, 0.05, 0.2);
        let mut wing = mass(f, [0.0, back, 1.0, 1.0], wing_h);
        wing.roof = wing_roof;
        wing.ridge = Some(f.ridge(true));
        masses.push(wing);
        let mut centre = mass(f, [0.5 - c, 0.0, 0.5 + c, 1.0], 1.0);
        centre.ridge = Some(f.ridge(false));
        centre
    } else {
        // A long hall behind a front tower.
        let depth = grid(&mut r.plan, 0.25, 0.4);
        let mut hall = mass(f, [0.0, depth, 1.0, 1.0], wing_h);
        hall.roof = wing_roof;
        hall.ridge = Some(f.ridge(true));
        masses.push(hall);
        let c = grid(&mut r.plan, 0.1, 0.2);
        let off = grid(&mut r.plan, 0.0, 0.5) - 0.25;
        let mut tower = mass(
            f,
            [
                snap(0.5 + off - c, 0.0, 1.0),
                0.0,
                snap(0.5 + off + c, 0.0, 1.0),
                depth + 0.1,
            ],
            1.0,
        );
        tower.ridge = Some(f.ridge(false));
        tower
    };
    let mut centre = centre;
    centre.roof = centre_roof;
    centre.door = Some(DARK_WOOD);
    if r.sign.chance(0.75) {
        centre.emblem = Some(Emblem {
            shape: Shape::Disc,
            colour: pick(&mut r.sign, &[WHITE, GOLD]),
            at: [0.5, 0.75],
            size: 0.16,
        });
    } else {
        centre.sign = Some(pick(&mut r.sign, &[GOLD, ASPHALT]));
        centre.symbol = Some(Symbol::Columns);
        centre.sign_at = Some([0.3, 0.62, 0.7, 0.82]);
    }
    centre.storeys = Some(storeys(h * 0.7));
    masses.push(centre);
    let mut p = params(wall, roof, Some(ASPHALT), masses);
    p.storeys = storeys(h * wing_h * 0.75);
    p
}

fn theatre(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let wall = pick(&mut r.tone, &[DARK_RED, RED, WOOD, DARK_WOOD]);
    let front_wall = pick(&mut r.tone, &[SAND, GOLD, DIRT, ROCK, DARK_RED]);
    let marquee = pick(
        &mut r.tone,
        &[
            vec![RED, WHITE],
            vec![GOLD, DARK_RED],
            vec![BLUE, WHITE],
            vec![ORANGE, WHITE],
        ],
    );
    let [across, _] = f.span(site.size);
    let mut masses = Vec::new();
    let lobby_tall = r.plan.chance(0.5);
    let depth = grid(&mut r.plan, 0.25, 0.4);
    let hall_roof = pick(&mut r.roof, &[Roof::Flat, Roof::Barrel, Roof::Gable]);
    if lobby_tall {
        // A tall lit front before a lower auditorium.
        let inset = grid(&mut r.plan, 0.0, 0.15);
        let mut hall = mass(
            f,
            [inset, depth, 1.0 - inset, 1.0],
            grid(&mut r.plan, 0.6, 0.85),
        );
        hall.roof = hall_roof;
        hall.ridge = Some(f.ridge(false));
        masses.push(hall);
        let mut lobby = mass(f, [0.0, 0.0, 1.0, depth], grid(&mut r.plan, 0.7, 0.9));
        lobby.wall = Some(front_wall);
        masses.push(lobby);
    } else {
        // A low lobby before a tall fly tower.
        let inset = grid(&mut r.plan, 0.05, 0.2);
        let mut hall = mass(f, [inset, depth - 0.05, 1.0 - inset, 1.0], 1.0);
        hall.roof = hall_roof;
        hall.ridge = Some(f.ridge(false));
        masses.push(hall);
        let mut lobby = mass(f, [0.0, 0.0, 1.0, depth], grid(&mut r.plan, 0.45, 0.65));
        lobby.wall = Some(front_wall);
        masses.push(lobby);
    }
    if let Some(lobby) = masses.last_mut() {
        lobby.door = Some(ASPHALT);
        lobby.door_at = Some([0.35, 0.65, 0.4]);
        lobby.awning = Some(Awning {
            colours: marquee,
            stripes: 6,
            depth: 0.25,
            at: 0.5,
        });
        lobby.sign = Some(pick(&mut r.sign, &[ASPHALT, DARK_RED, DARK_BLUE]));
        lobby.symbol = Some(Symbol::Star);
        lobby.ink = Some(GOLD);
        lobby.sign_at = Some(if across > 12.0 {
            [0.15, 0.68, 0.85, 0.95]
        } else {
            [0.1, 0.66, 0.9, 0.95]
        });
    }
    {
        // A blade sign standing up from the front, lit in bands.
        let bw = grid(&mut r.plan, 0.05, 0.1);
        let u0 = pick(&mut r.plan, &[0.05, 0.5 - bw / 2.0, 0.95 - bw]);
        let u0 = snap(u0, 0.0, 1.0 - bw);
        let mut blade = mass(f, [u0, 0.0, u0 + bw, 0.1], 1.0);
        blade.wall = Some(pick(&mut r.sign, &[DARK_RED, DARK_BLUE, ASPHALT]));
        blade.bands = Some(Bands {
            colours: vec![GOLD, pick(&mut r.sign, &[RED, WHITE, ORANGE])],
            n: pick(&mut r.sign, &[5, 7, 9]),
            across: Axis::Y,
            check: false,
            rows: 0,
        });
        blade.storeys = Some(0);
        masses.push(blade);
    }
    params(wall, ASPHALT, None, masses)
}

fn store(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let wall = pick(&mut r.tone, &[WHITE, SAND, DIRT, ROCK, BLUE, WOOD]);
    let roof = pick(&mut r.tone, &[ASPHALT, ROAD, DARK_RED]);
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
        0 => masses.push(mass(f, [0.0, 0.0, 1.0, 1.0], 1.0)),
        1 => {
            // Two shops side by side.
            fronts = 2;
            let m = grid(&mut r.plan, 0.4, 0.6);
            let low = grid(&mut r.plan, 0.7, 0.9);
            masses.push(mass(f, [0.0, 0.0, m, 1.0], 1.0));
            let mut b = mass(f, [m, 0.0, 1.0, 1.0], low);
            b.wall = Some(pick(&mut r.tone, &[WHITE, SAND, DIRT, ROCK]));
            masses.push(b);
        }
        _ => {
            // A shop before a taller stockroom.
            let depth = grid(&mut r.plan, 0.45, 0.65);
            let inset = grid(&mut r.plan, 0.05, 0.2);
            masses.push(mass(
                f,
                [0.0, 0.0, 1.0, depth],
                grid(&mut r.plan, 0.6, 0.85),
            ));
            let mut back = mass(f, [inset, depth - 0.05, 1.0 - inset, 1.0], 1.0);
            back.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Gable]);
            back.ridge = Some(f.ridge(true));
            masses.push(back);
        }
    }
    let symbol = pick(&mut r.sign, &[Symbol::Cart, Symbol::Cart, Symbol::Cup]);
    for m in masses.iter_mut().take(fronts) {
        m.door = Some(darker(wall, 0.5));
        m.awning = Some(Awning {
            colours: pick(&mut r.tone, &awnings),
            stripes: 6,
            depth: 0.2,
            at: 0.55,
        });
        m.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, DARK_RED, DARK_BLUE]));
        m.symbol = Some(symbol);
    }
    let mut p = params(wall, roof, Some(ASPHALT), masses);
    p.storeys = storeys(h * 0.8);
    p
}

fn hotel(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (WHITE, ASPHALT),
            (SAND, DARK_RED),
            (ROCK, DARK_BLUE),
            (DIRT, ASPHALT),
            (BLUE, ROAD),
        ],
    );
    let h = site.size[1];
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let mut masses = Vec::new();
    let tower_roof = pick(&mut r.roof, &[Roof::Flat, Roof::Hip, Roof::Flat]);
    if r.plan.chance(0.55) {
        // A slab on a podium.
        let base = grid(&mut r.plan, 0.15, 0.3);
        let mut podium = mass(f, [0.0, 0.0, 1.0, 1.0], base);
        podium.wall = Some(darker(wall, 0.15));
        podium.storeys = Some(1);
        podium.door = Some(ASPHALT);
        podium.awning = Some(Awning {
            colours: vec![pick(&mut r.tone, &[DARK_RED, DARK_BLUE, GREEN])],
            stripes: 1,
            depth: 0.12,
            at: 0.6,
        });
        let du = grid(&mut r.plan, 0.0, 0.2);
        let dv = grid(&mut r.plan, 0.1, 0.35);
        let mut slab = mass(f, [du, dv, 1.0 - du, 1.0], 1.0 - base);
        slab.y0 = base;
        slab.roof = tower_roof;
        slab.storeys = Some(storeys(h * (1.0 - base)));
        slab.sign = Some(pick(&mut r.sign, &[ASPHALT, DARK_RED, GOLD]));
        slab.symbol = Some(Symbol::Bed);
        slab.sign_at = Some([0.3, 0.86, 0.7, 0.98]);
        masses.push(podium);
        masses.push(slab);
    } else {
        // Two wings in an L.
        let a = grid(&mut r.plan, 0.35, 0.55);
        let b = grid(&mut r.plan, 0.3, 0.5);
        let mut front = mass(f, [0.0, 0.0, 1.0, a], 1.0);
        front.roof = tower_roof;
        front.ridge = Some(f.ridge(true));
        front.door = Some(ASPHALT);
        front.sign = Some(pick(&mut r.sign, &[ASPHALT, DARK_RED, GOLD]));
        front.symbol = Some(Symbol::Bed);
        front.sign_at = Some([0.35, 0.86, 0.65, 0.98]);
        let left = r.plan.chance(0.5);
        let wing_uv = if left {
            [0.0, a, b, 1.0]
        } else {
            [1.0 - b, a, 1.0, 1.0]
        };
        let wing_h = grid(&mut r.plan, 0.55, 0.9);
        let mut wing = mass(f, wing_uv, wing_h);
        wing.roof = tower_roof;
        wing.storeys = Some(storeys(h * wing_h));
        masses.push(front);
        masses.push(wing);
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h);
    p
}

fn low_block(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (ROCK, ROAD),
            (SAND, DIRT),
            (WHITE, ROCK),
            (DIRT, WOOD),
            (WHITE, ROAD),
            (WOOD, ASPHALT),
        ],
    );
    let h = site.size[1];
    let mut masses = Vec::new();
    let parts = pick(&mut r.plan, &[1, 2, 2, 3]);
    let mut cut = 0.0;
    let mut first_end = 1.0;
    for k in 0..parts {
        let end = if k + 1 == parts {
            1.0
        } else {
            grid(&mut r.plan, cut + 0.25, cut + 0.6).min(0.8)
        };
        let tall = if k == 0 {
            1.0
        } else {
            grid(&mut r.plan, 0.55, 1.0)
        };
        let back = if k == 0 {
            0.0
        } else {
            grid(&mut r.plan, 0.0, 0.2)
        };
        let mut m = mass(f, [cut, back, end, 1.0], tall);
        if k > 0 {
            m.wall = Some(darker(wall, r.tone.range(0.05, 0.2)));
        }
        masses.push(m);
        if k == 0 {
            first_end = end;
        }
        cut = end;
    }
    if r.plan.chance(0.4) && masses.len() < 4 {
        // A plant room on the roof.
        let base = grid(&mut r.plan, 0.65, 0.8);
        if let Some(first) = masses.first_mut() {
            first.h = base;
        }
        let u1 = snap(first_end * 0.6, 0.1, 0.6);
        let mut plant = mass(
            f,
            [snap(first_end * 0.15, 0.0, 0.3), 0.3, u1, 0.7],
            1.0 - base,
        );
        plant.y0 = base;
        plant.wall = Some(ROAD);
        plant.storeys = Some(0);
        masses.push(plant);
    }
    if let Some(m) = masses.first_mut() {
        m.door = Some(ASPHALT);
        if r.sign.chance(0.35) {
            m.sign = Some(pick(&mut r.sign, &[WHITE, ASPHALT]));
            m.symbol = Some(Symbol::Gear);
            m.sign_at = Some([0.65, 0.66, 0.92, 0.9]);
        }
    }
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE, ROAD]);
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * 0.9);
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::check;

    const KINDS: [Kind; 6] = [
        Kind::Warehouse,
        Kind::TownHall,
        Kind::Theatre,
        Kind::Store,
        Kind::Hotel,
        Kind::LowBlock,
    ];

    #[test]
    fn every_kind_designs_a_valid_building_for_many_seeds_and_boxes() {
        for kind in KINDS {
            for size in [[12.0, 7.0, 9.0], [6.0, 14.0, 20.0], [30.0, 9.0, 12.0]] {
                for seed in 0..40 {
                    for front in [None, Some(Side::N), Some(Side::E)] {
                        let site = Site {
                            size,
                            seed,
                            budget: 2000,
                        };
                        let p = design(&KindParams { kind, front }, &site);
                        check(&p).unwrap_or_else(|e| panic!("{kind:?} {size:?} seed {seed}: {e}"));
                        let mut m = Model::new();
                        BuildingKind::build(&KindParams { kind, front }, &site, &mut m);
                        assert!(m.tris() <= 2000, "{kind:?} within budget");
                    }
                }
            }
        }
    }

    #[test]
    fn seeds_give_different_layouts() {
        for kind in KINDS {
            let site = |seed| Site {
                size: [16.0, 9.0, 12.0],
                seed,
                budget: 2000,
            };
            let designs: Vec<_> = (0..8)
                .map(|s| design(&KindParams { kind, front: None }, &site(s)).masses)
                .collect();
            let unique = designs
                .iter()
                .enumerate()
                .filter(|(i, d)| !designs.iter().take(*i).any(|e| e == *d))
                .count();
            assert!(unique >= 4, "{kind:?}: {unique} distinct of 8");
        }
    }
}
