//! The grounds recipe: earthworks and their landscaping (#2345), parking decks, the far
//! airport tiles (#3085), and a road tunnel's rock mouth (#2949) and hill sides (#2345).
//!
//! Each kind builds in its box's own orientation from shares of the top view (`x = 1 - p`,
//! `z = q`) and of the height (`t`), spending its triangle budget in the order its pieces are
//! listed so later pieces drop first when the budget is short.
//! The two terminal tiles repeat the layout of the `flat:air` rows of 0x04C4 and
//! 0x04D0.

use serde::Deserialize;
use stunt_core::contracts::MODE_13H_PALETTE;

use crate::parts::cable::strut;
use crate::parts::mark::{self, On, UP, mark, rect};
use crate::parts::post::post;
use crate::prelude::*;
use crate::solid::{BallTier, BottomCap, PrismSpec, SideShading, ball, prism, taper_box};

/// The grounds recipe.
#[derive(Clone, Copy, Debug)]
pub struct Grounds;

/// Which kind of ground a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A round flat-topped grassy mound inside a square hedge with a gate gap and a path.
    MoundRound,
    /// An L-shaped earth berm with a sandbagged post and a mast.
    Berm,
    /// A U-shaped earth bunker with a trench along its top and two pits.
    Bunker,
    /// A long round-backed field between two hedge rows with furrows along its top.
    FieldRound,
    /// A raised concrete deck ringed by a brown kerb with five bay lines across it.
    PavedDeck,
    /// A paved tile with four parking decks, two terminal halls, two planted lawns and a saucer
    /// landmark under two crossed arches over a pool.
    TerminalPlaza,
    /// A paved road round an open L of ground, with two decks, a terminal hall and a control
    /// building with a tower.
    TerminalLoop,
    /// A faceted rock face leaning back from a stone arch, open right through.
    TunnelMouth,
    /// The closed side of a tunnel hill: the mouth's rock leaning back over two spurs.
    TunnelFlank,
    /// A square pad with a two-storey octagonal core and cables from its top to the corners.
    CablePad,
}

/// What a grounds row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which ground it is.
    pub kind: Kind,
    /// The side a tunnel mouth's arch faces, east (`+x`) or west (`-x`), or a tunnel flank's rock,
    /// north (`+z`) or south (`-z`).
    #[serde(default)]
    pub front: Option<Side>,
}

impl Recipe for Grounds {
    const NAME: &'static str = "grounds";
    const FLOOR: u32 = 200;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::MoundRound => mound_round(bounds, &mut budget, m),
            Kind::Berm => berm(bounds, &mut budget, m),
            Kind::Bunker => bunker(bounds, &mut budget, m),
            Kind::FieldRound => field(bounds, &mut budget, m, &FIELD_ROUND),
            Kind::PavedDeck => paved_deck(bounds, &mut budget, m),
            Kind::TunnelMouth => tunnel_mouth(bounds, &mut budget, m, p.front.unwrap_or(Side::E)),
            Kind::TunnelFlank => tunnel_flank(bounds, &mut budget, m, p.front.unwrap_or(Side::N)),
            Kind::CablePad => cable_pad(bounds, &mut budget, m),
            // These two mark their own ground: their hall roofs are in the tarmac swatch.
            Kind::TerminalPlaza => return terminal_plaza(bounds, &mut budget, m),
            Kind::TerminalLoop => return terminal_loop(bounds, &mut budget, m),
        }
        m.ground_swatches()
            .ground(GroundKind::Sand, |c| c == swatch::DIRT.darker(0.3).0);
        // The berm and the bunker are olive earth, which sand ripples do not suit.
        if matches!(p.kind, Kind::MoundRound | Kind::FieldRound) {
            m.ground(GroundKind::Grass, |c| {
                c == swatch::OLIVE_DRAB.0 || c == swatch::OLIVE_DRAB.darker(0.12).0
            });
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        match (p.kind, p.front) {
            (Kind::TunnelMouth, Some(Side::E | Side::W))
            | (Kind::TunnelFlank, Some(Side::N | Side::S)) => Ok(()),
            (Kind::TunnelFlank, _) => Err(RecipeError::invalid(
                "a tunnel flank names the side it faces, n or s",
            )),
            (Kind::TunnelMouth, _) => Err(RecipeError::invalid(
                "a tunnel mouth names the side it faces, e or w",
            )),
            (_, None) => Ok(()),
            (_, Some(_)) => Err(RecipeError::invalid(
                "front is only for a tunnel mouth or flank",
            )),
        }
    }
}

/// Which sides of an [`e`] piece its top edge moves inward from, as a bit mask.
#[derive(Clone, Copy, Default)]
struct Sides(u8);

impl Sides {
    /// The `p = p0` side.
    const P0: u8 = 1;
    /// The `p = p1` side.
    const P1: u8 = 2;
    /// The `q = q0` side.
    const Q0: u8 = 4;
    /// The `q = q1` side.
    const Q1: u8 = 8;
    /// All four sides.
    const ALL: Self = Self(Self::P0 | Self::P1 | Self::Q0 | Self::Q1);

    /// The sides in `mask`.
    const fn new(mask: u8) -> Self {
        Self(mask)
    }

    /// Whether the side in `mask` is included.
    const fn has(self, mask: u8) -> bool {
        self.0 & mask != 0
    }
}

/// One `e` piece: its foot rectangle `p` × `q`, height span `t`, top inset, inset sides and
/// colour.
#[derive(Clone, Copy)]
struct Piece {
    p: [f32; 2],
    q: [f32; 2],
    t: [f32; 2],
    inset: f32,
    sides: Sides,
    colour: Colour,
}

impl Piece {
    /// A plain piece from the ground to the height share `t[1]`.
    const fn new(p: [f32; 2], q: [f32; 2], top: f32, colour: Colour) -> Self {
        Self {
            p,
            q,
            t: [0.0, top],
            inset: 0.0,
            sides: Sides::new(0),
            colour,
        }
    }

    /// The piece rising from the height share `t[0]` to `t[1]`.
    const fn between(mut self, t: [f32; 2]) -> Self {
        self.t = t;
        self
    }

    /// The piece with its top inset by `inset` of the shorter foot side on `sides`.
    const fn inset(mut self, inset: f32, sides: Sides) -> Self {
        self.inset = inset;
        self.sides = sides;
        self
    }

    /// The piece as a hedge, inset by 40% of its width on `sides`.
    const fn hedge(self, sides: Sides) -> Self {
        self.inset(0.4, sides)
    }
}

/// One `m` piece: a faceted frustum.
#[derive(Clone, Copy)]
struct Mound {
    centre: [f32; 2],
    sides: usize,
    r: f32,
    r_top: f32,
    t: [f32; 2],
    phase: f32,
    colour: Colour,
}

/// The box spanning the top-view shares `p[0]..p[1]` and `q[0]..q[1]` and height shares
/// `t[0]..t[1]` of `b`, or `None` when it has no volume.
fn span(b: Box3, p: [f32; 2], q: [f32; 2], t: [f32; 2]) -> Option<Box3> {
    let piece = Box3::try_new(
        b.point_at([1.0 - p[1], t[0], q[0]]),
        b.point_at([1.0 - p[0], t[1], q[1]]),
    )
    .ok()?;
    (piece.size().iter().all(|&extent| extent > 0.0)).then_some(piece)
}

/// The point at the top-view share `(p, q)` and height share `t` of `b`.
fn at(b: Box3, p: f32, q: f32, t: f32) -> [f32; 3] {
    b.point_at([1.0 - p, t, q])
}

/// Adds the `x` piece: the `(q, t)` `outline` extruded along `x` over the `p` shares, when it
/// is a simple polygon and `budget` can pay.
fn x(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    p: [f32; 2],
    outline: &[[f32; 2]],
    colour: Colour,
) -> bool {
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[q, t]| {
            let point = b.point_at([0.0, t, q]);
            [point[1], point[2]]
        })
        .collect();
    let start = b.point_at([1.0 - p[1], 0.0, 0.0])[0];
    let end = b.point_at([1.0 - p[0], 0.0, 0.0])[0];
    if let Ok(profile) = Profile::poly(&points)
        && let Ok(solid) = Solid::extrude(&profile, Axis::X, start..end, Caps::Both)
    {
        return add(m, budget, solid, colour);
    }
    false
}

/// Adds `solid` in `colour`, flat-shaded, to `m` when `budget` can pay.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) -> bool {
    m.try_add_solid(budget, solid, colour, Look::Flat)
}

/// Adds the `e` piece to `m` when its box has volume and `budget` can pay.
fn e(m: &mut Model, budget: &mut Budget, b: Box3, piece: Piece) -> bool {
    let Some(foot) = span(b, piece.p, piece.q, piece.t) else {
        return false;
    };
    let short = foot.width().min(foot.length());
    let share = |on: bool, axis: f32| {
        if on && axis > 0.0 {
            piece.inset * short / axis
        } else {
            0.0
        }
    };
    let insets = [
        share(piece.sides.has(Sides::P1), foot.width()),
        share(piece.sides.has(Sides::P0), foot.width()),
        share(piece.sides.has(Sides::Q0), foot.length()),
        share(piece.sides.has(Sides::Q1), foot.length()),
    ];
    add(
        m,
        budget,
        taper_box(insets, true).fit_box(foot),
        piece.colour,
    )
}

/// Adds the `m` piece to `m` when it has height and radius and `budget` can pay.
fn mound(m: &mut Model, budget: &mut Budget, b: Box3, piece: Mound) -> bool {
    let height = (piece.t[1] - piece.t[0]) * b.height();
    if height <= 0.0 || piece.r <= 0.0 {
        return false;
    }
    let spec = PrismSpec {
        sides: piece.sides,
        top_radius: piece.r_top / piece.r,
        phase_radians: piece.phase,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    };
    let foot = at(b, piece.centre[0], piece.centre[1], piece.t[0]);
    let solid = prism(spec)
        .scale([piece.r * b.width(), height, piece.r * b.length()])
        .translate(foot);
    add(m, budget, solid, piece.colour)
}

/// A round flat-topped grassy mound inside a square hedge with a gate gap and a path.
fn mound_round(b: Box3, budget: &mut Budget, m: &mut Model) {
    hedged_mound(b, budget, m, 10, 0.346, 0.0);
}

/// A `sides`-sided two-tier mound inside the square hedge frame, with a ramp path up its front,
/// hedge peaks at the frame corners and a tree on its plateau.
fn hedged_mound(b: Box3, budget: &mut Budget, m: &mut Model, sides: usize, r_top: f32, phase: f32) {
    let tier = |r: f32, r_top: f32, t: [f32; 2], colour: Colour| Mound {
        centre: [0.5, 0.5],
        sides,
        r,
        r_top,
        t,
        phase,
        colour,
    };
    let lower = mound(
        m,
        budget,
        b,
        tier(0.385, r_top, [0.0, 0.50], swatch::OLIVE_DRAB),
    );
    mound(
        m,
        budget,
        b,
        tier(0.26, 0.212, [0.50, 0.72], swatch::OLIVE_DRAB.darker(0.12)),
    );
    // A ramp path climbs the front of the lower tier to the plateau, and runs on across it as
    // paint.
    x(
        m,
        budget,
        b,
        [0.452, 0.548],
        &[[0.019, 0.0], [0.019, 0.02], [0.183, 0.50], [0.183, 0.0]],
        swatch::DIRT,
    );
    if lower {
        mark(
            b,
            On::Top(0.50),
            0.01,
            &rect([0.452, 0.548], [0.183, 0.308]),
            swatch::DIRT,
        )
        .lay(m, budget);
    }
    let near = Sides::new(Sides::Q0);
    let far = Sides::new(Sides::Q1);
    let left = Sides::new(Sides::P0);
    let right = Sides::new(Sides::P1);
    for (p, q, sides) in [
        ([0.019, 0.442], [0.019, 0.067], near),
        ([0.558, 0.981], [0.019, 0.067], near),
        ([0.019, 0.981], [0.933, 0.981], far),
        ([0.019, 0.067], [0.067, 0.933], left),
        ([0.933, 0.981], [0.067, 0.933], right),
    ] {
        e(
            m,
            budget,
            b,
            Piece::new(p, q, 0.40, swatch::FOLIAGE_DARK).hedge(sides),
        );
    }
    // Pyramid hedge peaks stand at the four frame corners.
    for (cp, cq) in [
        (0.077, 0.077),
        (0.923, 0.077),
        (0.077, 0.923),
        (0.923, 0.923),
    ] {
        mound(
            m,
            budget,
            b,
            Mound {
                centre: [cp, cq],
                sides: 4,
                r: 0.077,
                r_top: 0.019,
                t: [0.0, 0.62],
                phase: 0.0,
                colour: swatch::FOLIAGE,
            },
        );
    }
    // A round tree crowns the plateau.
    if let Some(crown) = span(b, [0.404, 0.596], [0.404, 0.596], [0.70, 1.0]) {
        add(
            m,
            budget,
            ball(BallTier::Ico).fit_box(crown),
            swatch::FOLIAGE,
        );
    }
}

/// The `(q, t)` profile of the round-backed field.
const FIELD_ROUND: [[f32; 2]; 8] = [
    [0.216, 0.0],
    [0.239, 0.45],
    [0.307, 0.80],
    [0.409, 1.0],
    [0.591, 1.0],
    [0.693, 0.80],
    [0.761, 0.45],
    [0.784, 0.0],
];

/// A long field with the `(q, t)` `outline` between two hedge rows, with a gate gap and furrows.
fn field(b: Box3, budget: &mut Budget, m: &mut Model, outline: &[[f32; 2]]) {
    let body = x(m, budget, b, [0.104, 0.896], outline, swatch::OLIVE_DRAB);
    for p in [[0.0, 0.438], [0.562, 1.0]] {
        e(
            m,
            budget,
            b,
            Piece::new(p, [0.909, 1.0], 0.45, swatch::FOLIAGE_DARK).hedge(Sides::ALL),
        );
    }
    e(
        m,
        budget,
        b,
        Piece::new([0.0, 1.0], [0.0, 0.091], 0.45, swatch::FOLIAGE).hedge(Sides::ALL),
    );
    // Furrows of bare earth painted along the top, each on the flat or the slope under it.
    let top = |q: f32| {
        outline
            .windows(2)
            .find_map(|pair| {
                let &[[q0, t0], [q1, t1]] = pair else {
                    return None;
                };
                (q0..=q1)
                    .contains(&q)
                    .then(|| t0 + (t1 - t0) * (q - q0) / (q1 - q0))
            })
            .unwrap_or_default()
    };
    for centre in [0.386, 0.5, 0.614].into_iter().filter(|_| body) {
        let [near, far] = [centre - 0.009, centre + 0.009];
        let quad = [(0.875, near), (0.125, near), (0.125, far), (0.875, far)]
            .map(|(p, q)| at(b, p, q, top(q)));
        mark::quad(quad, UP, 0.002 * b.height(), swatch::DIRT, budget, m);
    }
}

/// An L-shaped earth berm with a sandbagged post at its corner and a radio mast.
fn berm(b: Box3, budget: &mut Budget, m: &mut Model) {
    let arm = Sides::new(Sides::P1 | Sides::Q0);
    e(
        m,
        budget,
        b,
        Piece::new([0.0, 1.0], [0.70, 1.0], 0.45, swatch::OLIVE_DRAB).inset(0.06, arm),
    );
    let leg = Sides::new(Sides::P1 | Sides::Q0);
    e(
        m,
        budget,
        b,
        Piece::new([0.0, 0.30], [0.0, 0.70], 0.45, swatch::OLIVE_DRAB).inset(0.06, leg),
    );
    // The sandbagged post stands inside the corner square of the two arms, in earth colour with
    // a thin ochre course of sandbags.
    let post_box = Piece::new(
        [0.05, 0.27],
        [0.72, 0.94],
        0.85,
        swatch::OLIVE_DRAB.darker(0.15),
    );
    e(m, budget, b, post_box.inset(0.03, Sides::ALL));
    e(
        m,
        budget,
        b,
        Piece::new([0.05, 0.27], [0.72, 0.94], 0.85, swatch::OCHRE).between([0.62, 0.66]),
    );
    let base = at(b, 0.16, 0.83, 0.85);
    let height = (1.0 - 0.85) * b.height();
    m.try_add(budget, post(base, height, 0.01 * b.width(), swatch::GREY));
}

/// A U-shaped earth bunker: a flat-topped back wall and two legs with chamfered outer edges
/// round a recessed dirt yard, with a trench and two low turrets along the wall top.
fn bunker(b: Box3, budget: &mut Budget, m: &mut Model) {
    // The back wall is flat-topped with a battered back and a short slope into the yard.
    let wall = x(
        m,
        budget,
        b,
        [0.0, 1.0],
        &[[0.42, 0.0], [0.50, 0.689], [0.90, 0.689], [1.0, 0.0]],
        swatch::OLIVE_DRAB,
    );
    // Each leg is a flat-topped block with its open end and outer sides chamfered.
    let leg = Sides::new(Sides::P0 | Sides::P1 | Sides::Q0);
    for p in [[0.0, 0.26], [0.74, 1.0]] {
        e(
            m,
            budget,
            b,
            Piece::new(p, [0.0, 0.50], 0.689, swatch::OLIVE_DRAB).inset(0.12, leg),
        );
    }
    // The dirt yard between the legs.
    e(
        m,
        budget,
        b,
        Piece::new([0.26, 0.74], [0.04, 0.48], 0.044, swatch::DIRT.darker(0.3)),
    );
    // A dark trench strip painted along the wall top, with two low hexagonal gun turrets on it.
    if wall {
        mark(
            b,
            On::Top(0.689),
            0.01,
            &rect([0.10, 0.90], [0.70, 0.76]),
            swatch::OLIVE_DRAB.darker(0.3),
        )
        .lay(m, budget);
    }
    for centre in [[0.30, 0.73], [0.70, 0.73]] {
        mound(
            m,
            budget,
            b,
            Mound {
                centre,
                sides: 6,
                r: 0.07,
                r_top: 0.05,
                t: [0.689, 1.0],
                phase: 0.0,
                colour: swatch::OLIVE_DRAB.darker(0.2),
            },
        );
    }
}

/// A raised concrete deck ringed by a brown kerb with five white bay lines across it.
fn paved_deck(b: Box3, budget: &mut Budget, m: &mut Model) {
    let paved = e(
        m,
        budget,
        b,
        Piece::new([0.0, 1.0], [0.0, 1.0], 0.88, swatch::CONCRETE).inset(0.01, Sides::ALL),
    );
    m.ground(GroundKind::Tarmac, |c| c == swatch::CONCRETE.0);
    for p in [[0.0, 0.03], [0.97, 1.0]] {
        e(
            m,
            budget,
            b,
            Piece::new(p, [0.0, 1.0], 1.0, swatch::ROOF_BROWN).between([0.88, 1.0]),
        );
    }
    for q in [[0.0, 0.03], [0.97, 1.0]] {
        e(
            m,
            budget,
            b,
            Piece::new([0.0, 1.0], q, 1.0, swatch::ROOF_BROWN).between([0.88, 1.0]),
        );
    }
    for centre in [0.2, 0.35, 0.5, 0.65, 0.8].into_iter().filter(|_| paved) {
        mark(
            b,
            On::Top(0.88),
            0.01,
            &rect([1.0 - centre - 0.005, 1.0 - centre + 0.005], [0.20, 0.80]),
            swatch::WHITE,
        )
        .lay(m, budget);
    }
}

/// The paving of the terminal tiles: the colour of the flat `apron` tiles beside them, so the
/// airport does not change colour as they swap in.
const PAVING: Colour = Colour::rgb(98, 108, 122);

/// The top of a terminal tile's paving and of its control pad, as height shares.
const PAVED: f32 = 0.02;
const PAD: f32 = 0.04;

/// Marks what is ground on a terminal tile, by colour.
fn terminal_ground(m: &mut Model) {
    m.ground(GroundKind::Tarmac, |c| {
        c == PAVING.0 || c == swatch::CONCRETE.0
    })
    .ground(GroundKind::Grass, |c| c == swatch::GRASS.0)
    .ground(GroundKind::Water, |c| c == swatch::WATER.0);
}

/// Adds the flat piece with the top-view `(p, q)` `outline`, from the ground to the height
/// share `top`, when it is a simple polygon and `budget` can pay.
fn plate(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    outline: &[[f32; 2]],
    top: f32,
    colour: Colour,
) {
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[p, q]| {
            let point = at(b, p, q, 0.0);
            [point[0], point[2]]
        })
        .collect();
    let height = at(b, 0.0, 0.0, 0.0)[1]..at(b, 0.0, 0.0, top)[1];
    if let Ok(profile) = Profile::poly(&points)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Y, height, Caps::Both)
    {
        add(m, budget, solid, colour);
    }
}

/// A parking deck on the top-view shares `p` × `q`, up to the height share `top`.
fn deck(b: Box3, budget: &mut Budget, m: &mut Model, p: [f32; 2], q: [f32; 2], top: f32) {
    if let Some(part) = span(b, p, q, [0.0, top]) {
        paved_deck(part, budget, m);
    }
}

/// A flat-roofed block on the top-view shares `p` × `q`, from the height share `base` of what it
/// stands on up to `top`.
fn block(
    b: Box3,
    budget: &mut Budget,
    m: &mut Model,
    p: [f32; 2],
    q: [f32; 2],
    [base, top]: [f32; 2],
) {
    let eaves = 0.85 * top;
    e(
        m,
        budget,
        b,
        Piece::new(p, q, eaves, swatch::WOOD).between([base, eaves]),
    );
    e(
        m,
        budget,
        b,
        Piece::new(p, q, top, swatch::ASPHALT).between([eaves, top]),
    );
}

/// Which edge of the tile a terminal hall stands by.
#[derive(Clone, Copy)]
enum Edge {
    /// The `q = 0` edge.
    Near,
    /// The `q = 1` edge.
    Far,
}

/// A terminal hall along `p` on the `q` span, up to the height share `top`, with two stubs to
/// its `edge` and a glass band on the side facing into the tile.
fn terminal_hall(b: Box3, budget: &mut Budget, m: &mut Model, q: [f32; 2], edge: Edge, top: f32) {
    block(b, budget, m, [0.0, 1.0], q, [PAVED, top]);
    let [q0, q1] = q;
    // A glazed monitor runs along the middle of the roof.
    let ridge = [q0 + 0.3 * (q1 - q0), q1 - 0.3 * (q1 - q0)];
    for (t, colour) in [
        ([top, top + 0.05], swatch::GLASS),
        ([top + 0.05, top + 0.065], swatch::CHROME),
    ] {
        e(
            m,
            budget,
            b,
            Piece::new([0.08, 0.92], ridge, t[1], colour).between(t),
        );
    }
    let (band, stub) = match edge {
        Edge::Near => ([q1, q1 + 0.006], [0.0, q0]),
        Edge::Far => ([q0 - 0.006, q0], [q1, 1.0]),
    };
    e(
        m,
        budget,
        b,
        Piece::new([0.02, 0.98], band, top, swatch::GLASS).between([0.35 * top, 0.7 * top]),
    );
    for p in [[0.21, 0.29], [0.71, 0.79]] {
        block(b, budget, m, p, stub, [PAVED, 0.75 * top]);
    }
}

/// A paved tile with four parking decks, two terminal halls, two planted lawns and the
/// landmark.
fn terminal_plaza(b: Box3, budget: &mut Budget, m: &mut Model) {
    e(
        m,
        budget,
        b,
        Piece::new([0.0, 1.0], [0.0, 1.0], PAVED, PAVING),
    );
    for p in [[0.0, 0.25], [0.75, 1.0]] {
        for q in [[0.21, 0.46], [0.54, 0.79]] {
            deck(b, budget, m, p, q, 0.35);
        }
    }
    terminal_hall(b, budget, m, [0.06, 0.13], Edge::Near, 0.37);
    terminal_hall(b, budget, m, [0.87, 0.94], Edge::Far, 0.37);
    for q in [[0.21, 0.35], [0.65, 0.79]] {
        e(
            m,
            budget,
            b,
            Piece::new([0.375, 0.625], q, 0.03, swatch::GRASS).between([0.02, 0.03]),
        );
    }
    plaza_landmark(b, budget, m);
    // A row of round trees on each lawn, listed last as the first pieces to drop.
    for q in [0.27, 0.73] {
        for p in [0.41, 0.5, 0.59] {
            let foot = [p - 0.028, p + 0.028];
            if let Some(crown) = span(b, foot, [q - 0.028, q + 0.028], [0.03, 0.3]) {
                add(
                    m,
                    budget,
                    ball(BallTier::Ico).fit_box(crown),
                    swatch::FOLIAGE,
                );
            }
        }
    }
    terminal_ground(m);
}

/// An eight-sided pool, a dark stem, a pale saucer and two crossed arches meeting at full
/// height.
fn plaza_landmark(b: Box3, budget: &mut Budget, m: &mut Model) {
    let tier = |sides: usize, r: f32, r_top: f32, t: [f32; 2], colour: Colour| Mound {
        centre: [0.5, 0.5],
        sides,
        r,
        r_top,
        t,
        phase: std::f32::consts::PI / sides as f32,
        colour,
    };
    mound(
        m,
        budget,
        b,
        tier(8, 0.125, 0.125, [0.02, 0.08], swatch::WATER),
    );
    mound(
        m,
        budget,
        b,
        tier(4, 0.02, 0.02, [0.08, 0.5], swatch::NAVY_GREY),
    );
    mound(
        m,
        budget,
        b,
        tier(8, 0.035, 0.065, [0.5, 0.55], swatch::CHROME),
    );
    mound(
        m,
        budget,
        b,
        tier(8, 0.065, 0.065, [0.55, 0.61], swatch::GLASS),
    );
    mound(
        m,
        budget,
        b,
        tier(8, 0.072, 0.025, [0.61, 0.68], swatch::CHROME),
    );
    // Each arch runs along a diagonal of the pool's square, in six straight parts.
    let half = 0.004 * b.width();
    let lift = half / b.height();
    for [from, to] in [
        [[0.375, 0.375], [0.625, 0.625]],
        [[0.375, 0.625], [0.625, 0.375]],
    ] {
        let point = |step: u8| {
            let u = f32::from(step) / 6.0;
            at(
                b,
                from[0] + u * (to[0] - from[0]),
                from[1] + u * (to[1] - from[1]),
                lift + (1.0 - 2.0 * lift) * 4.0 * u * (1.0 - u),
            )
        };
        for step in 0..6 {
            m.try_add(
                budget,
                strut(point(step), point(step + 1), half, swatch::CHROME),
            );
        }
    }
}

/// The paving of the terminal loop below `p = 0.5`: the tile less the open L of ground and the
/// two cut corners on the `p = 0` side.
const LOOP_LOW_P: [[f32; 2]; 16] = [
    [0.0, 0.0],
    [0.5, 0.0],
    [0.5, 0.208],
    [0.375, 0.208],
    [0.375, 0.583],
    [0.0625, 0.583],
    [0.0625, 0.854],
    [0.125, 0.9375],
    [0.5, 0.9375],
    [0.5, 1.0],
    [0.125, 1.0],
    [0.0, 0.854],
    [0.0, 0.27],
    [0.125, 0.146],
    [0.0, 0.146],
    [0.0, 0.0],
];

/// The paving of the terminal loop above `p = 0.5`.
const LOOP_HIGH_P: [[f32; 2]; 8] = [
    [0.5, 0.0],
    [1.0, 0.0],
    [1.0, 1.0],
    [0.5, 1.0],
    [0.5, 0.9375],
    [0.625, 0.9375],
    [0.625, 0.208],
    [0.5, 0.208],
];

/// A paved road round an open L of ground, with two decks, a terminal hall and the control
/// building.
fn terminal_loop(b: Box3, budget: &mut Budget, m: &mut Model) {
    plate(m, budget, b, &LOOP_LOW_P, 0.02, PAVING);
    plate(m, budget, b, &LOOP_HIGH_P, 0.02, PAVING);
    for q in [[0.24, 0.53], [0.6, 0.89]] {
        deck(b, budget, m, [0.69, 0.94], q, 0.3);
    }
    terminal_hall(b, budget, m, [0.06, 0.15], Edge::Near, 0.35);
    control_building(b, budget, m);
    terminal_ground(m);
}

/// A paved pad with two low blocks and a square tower under a wider eight-sided glass cab.
fn control_building(b: Box3, budget: &mut Budget, m: &mut Model) {
    e(
        m,
        budget,
        b,
        Piece::new([0.125, 0.375], [0.29, 0.57], 0.04, swatch::CONCRETE).between([0.02, 0.04]),
    );
    block(b, budget, m, [0.125, 0.25], [0.44, 0.57], [PAD, 0.3]);
    block(b, budget, m, [0.29, 0.37], [0.44, 0.57], [PAD, 0.22]);
    e(
        m,
        budget,
        b,
        Piece::new([0.205, 0.265], [0.36, 0.43], 0.72, swatch::WALL),
    );
    let cab = |r: f32, r_top: f32, t: [f32; 2], colour: Colour| Mound {
        centre: [0.235, 0.395],
        sides: 8,
        r,
        r_top,
        t,
        phase: std::f32::consts::PI / 8.0,
        colour,
    };
    mound(m, budget, b, cab(0.04, 0.055, [0.72, 0.92], swatch::GLASS));
    mound(m, budget, b, cab(0.058, 0.03, [0.92, 1.0], swatch::ASPHALT));
}

/// The rock of the tunnel mouths and flanks, the olive brown of their tunnel hill.
const MOUTH_ROCK: Colour = Colour::rgb(112, 102, 58);
/// The stone of the arch.
const MOUTH_STONE: Colour = Colour::rgb(170, 150, 132);
/// The arch wall's share of the width, from each side.
const MOUTH_WALL: [f32; 2] = [0.16, 0.84];

/// A stone arch at the `front` side with a faceted rock face leaning back over it, and rock flanks
/// splaying out behind it. Nothing stands in the way through.
fn tunnel_mouth(b: Box3, budget: &mut Budget, m: &mut Model, front: Side) {
    // The point at the width share `u` (along `z`), the depth share `d` from the back of the box
    // toward `front`, and the height share `h`.
    let point = |u: f32, d: f32, h: f32| {
        let x = if front == Side::W { 1.0 - d } else { d };
        b.point_at([x, h, u])
    };
    let [w0, w1] = MOUTH_WALL;
    let across = (w1 - w0) * b.length();
    if let Ok(wall) = Solid::arch_opening(
        across,
        0.52 * b.height(),
        0.40 * b.length(),
        0.40 * b.height(),
        0.22 * b.height(),
        0.22 * b.width(),
        6,
    ) {
        let centre = point(0.5, 0.89, 0.0);
        add(m, budget, wall.yaw_deg(90.0).translate(centre), MOUTH_STONE);
    }
    // The face over the arch, in two halves that lean differently so it reads as rock.
    let ridge =
        |u: f32, d: f32, h: f32| vec![point(u, 0.0, 0.52), point(u, 0.78, 0.52), point(u, d, h)];
    let halves = [
        (ridge(w0, 0.0, 0.94), ridge(0.5, 0.16, 1.0), MOUTH_ROCK),
        (
            ridge(0.5, 0.16, 1.0),
            ridge(w1, 0.0, 0.90),
            MOUTH_ROCK.darker(0.14),
        ),
    ];
    for (from, to, colour) in halves {
        if let Ok(solid) = Solid::loft(&[from, to], Caps::Both, SideShading::Faceted) {
            add(m, budget, solid, colour);
        }
    }
    // The flanks, full depth at the arch and drawn in toward it at the outer sides.
    let flank = |u: f32, foot: f32, lip: f32, top: f32| {
        vec![
            point(u, 0.0, 0.0),
            point(u, foot, 0.0),
            point(u, foot, lip),
            point(u, 0.0, top),
        ]
    };
    let flanks = [
        (
            flank(0.0, 0.55, 0.22, 0.86),
            flank(w0, 0.95, 0.50, 0.94),
            MOUTH_ROCK.darker(0.22),
        ),
        (
            flank(w1, 0.95, 0.50, 0.90),
            flank(1.0, 0.55, 0.28, 0.80),
            MOUTH_ROCK.darker(0.08),
        ),
    ];
    for (from, to, colour) in flanks {
        if let Ok(solid) = Solid::loft(&[from, to], Caps::Both, SideShading::Faceted) {
            add(m, budget, solid, colour);
        }
    }
}

/// The tunnel flank's cuts, from `-x` to `+x`: the width share, then the depth shares of the foot
/// and of the break in the slope, and the break's height share.
const FLANK_CUTS: [[f32; 4]; 5] = [
    [0.0, 0.16, 0.12, 0.34],
    [0.26, 1.0, 0.58, 0.46],
    [0.48, 0.52, 0.30, 0.60],
    [0.74, 0.82, 0.52, 0.36],
    [1.0, 0.14, 0.10, 0.50],
];

/// The closed side of a tunnel hill: a rock face as wide at its top as at its back, leaning back
/// over two spurs, its slope broken part way up. Its back stands against the hill.
fn tunnel_flank(b: Box3, budget: &mut Budget, m: &mut Model, front: Side) {
    let cut = |[u, foot, lip, h]: [f32; 4]| {
        [(0.0, 0.0), (foot, 0.0), (lip, h), (0.05, 1.0), (0.0, 1.0)]
            .map(|(d, h)| {
                let z = if front == Side::S { 1.0 - d } else { d };
                b.point_at([u, h, z])
            })
            .to_vec()
    };
    let shades = [0.10, 0.0, 0.22, 0.06];
    for (pair, shade) in FLANK_CUTS.windows(2).zip(shades) {
        let &[from, to] = pair else { continue };
        if let Ok(solid) = Solid::loft(&[cut(from), cut(to)], Caps::Both, SideShading::Faceted) {
            add(m, budget, solid, MOUTH_ROCK.darker(shade));
        }
    }
}

/// The colour of legacy palette entry `index`, which the loader recolours as it did the legacy
/// draw.
#[expect(
    clippy::indexing_slicing,
    reason = "a palette index is one of 256 table entries"
)]
const fn idx_colour(index: u8) -> Colour {
    let (r, g, b) = MODE_13H_PALETTE[index as usize];
    Colour::rgb(r, g, b)
}

/// The entries the legacy cable pad's faces drew: its periwinkle pad and deck, its dark post,
/// its blue tier and its cream cables. The loader recolours the tier's blue, which the legacy
/// draw did not, so it reads a little greyer.
const PAD_PERIWINKLE: u8 = 158;
const PAD_POST: u8 = 10;
const PAD_TIER: u8 = 224;
const PAD_CABLE: u8 = 58;

/// The cable pad (0x04D9), authored at the box's true size: a periwinkle square pad, a blue
/// octagonal tier on it, a dark post and a periwinkle deck (the two-storey core), and four
/// cream cables from the pad's corners to a peak above the deck.
fn cable_pad(b: Box3, budget: &mut Budget, m: &mut Model) {
    e(
        m,
        budget,
        b,
        Piece::new([0.0, 1.0], [0.0, 1.0], 0.04, idx_colour(PAD_PERIWINKLE)),
    );
    let tier = |r: f32, t: [f32; 2], colour: Colour| Mound {
        centre: [0.5, 0.5],
        sides: 8,
        r,
        r_top: r,
        t,
        phase: core::f32::consts::PI / 8.0,
        colour,
    };
    mound(m, budget, b, tier(0.3, [0.04, 0.18], idx_colour(PAD_TIER)));
    mound(m, budget, b, tier(0.08, [0.18, 0.5], idx_colour(PAD_POST)));
    mound(
        m,
        budget,
        b,
        tier(0.25, [0.5, 0.58], idx_colour(PAD_PERIWINKLE)),
    );
    for (p, q) in [(0.02, 0.02), (0.98, 0.02), (0.02, 0.98), (0.98, 0.98)] {
        let from = at(b, p, q, 0.04);
        let to = at(b, 0.5, 0.5, 0.994);
        // A beam square to the vertical, as the legacy cable was drawn; its vertical half is
        // a share of the height, as the legacy fit scaled the unit cable.
        add(
            m,
            budget,
            Solid::beam(
                from,
                to,
                [0.0, b.height() / b.width().max(1e-6), 0.0],
                0.006 * b.width(),
            ),
            idx_colour(PAD_CABLE),
        );
    }
    // The pad and tiers are blue paint, not water: mark their level faces plain so the
    // island palette's water ramp does not claim them.
    m.ground(GroundKind::Plain, |c| {
        c == idx_colour(PAD_PERIWINKLE).0
            || c == idx_colour(PAD_TIER).0
            || c == idx_colour(PAD_POST).0
            || c == idx_colour(PAD_CABLE).0
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    const ROWS: [&str; 12] = [
        r#"{ kind = "mound_round" }"#,
        r#"{ kind = "berm" }"#,
        r#"{ kind = "bunker" }"#,
        r#"{ kind = "field_round" }"#,
        r#"{ kind = "paved_deck" }"#,
        r#"{ kind = "terminal_plaza" }"#,
        r#"{ kind = "terminal_loop" }"#,
        r#"{ kind = "tunnel_mouth", front = "e" }"#,
        r#"{ kind = "tunnel_mouth", front = "w" }"#,
        r#"{ kind = "tunnel_flank", front = "n" }"#,
        r#"{ kind = "tunnel_flank", front = "s" }"#,
        r#"{ kind = "cable_pad" }"#,
    ];

    fn site(size: [f32; 3], budget: u32) -> Site {
        Site {
            size,
            seed: 0,
            budget,
        }
    }

    fn mesh(kind: Kind, size: [f32; 3], budget: u32) -> OpenModelMesh {
        let site = site(size, budget);
        let mut m = Model::new();
        Grounds::build(&Params { kind, front: None }, &site, &mut m);
        m.finish_with(size, Grounds::FIT)
    }

    /// The top-view shares of `point` in a box of `size`, centred on the origin.
    fn shares(point: [f32; 3], size: [f32; 3]) -> (f32, f32) {
        let x = (point[0] + 0.5 * size[0]) / size[0];
        let z = (point[2] + 0.5 * size[2]) / size[2];
        (1.0 - x, z)
    }

    #[test]
    fn grounds_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("mound-round", ROWS[0]),
            recipe_case("berm", ROWS[1]),
            recipe_case("bunker", ROWS[2]),
            recipe_case("field-round", ROWS[3]),
            recipe_case("paved-deck", ROWS[4]),
            recipe_case("terminal-plaza", ROWS[5]),
            recipe_case("terminal-loop", ROWS[6]),
            recipe_case("tunnel-mouth-e", ROWS[7]),
            recipe_case("tunnel-mouth-w", ROWS[8]),
            recipe_case("tunnel-flank-n", ROWS[9]),
            recipe_case("tunnel-flank-s", ROWS[10]),
            recipe_case("cable-pad", ROWS[11]),
        ];
        check_recipe::<Grounds>(
            &cases,
            &[
                (58, 4),
                (22, 0),
                (26, 0),
                (34, 4),
                (19, 0),
                (34, 0),
                (54, 8),
                (33, 5),
                (76, 5),
                (142, 0),
                (125, 0),
                (71, 1),
                (14, 0),
                (110, 1),
            ],
            CheckOpts {
                fit: Grounds::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn mound_sits_inside_its_hedge() {
        let size = [16.0, 2.0, 16.0];
        let mesh = mesh(Kind::MoundRound, size, 540);
        let olive = swatch::OLIVE_DRAB.0;
        let mut seen = false;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (corner, colour) in corners.iter().zip(colours) {
                if *colour != olive {
                    continue;
                }
                seen = true;
                let (p, q) = shares(*corner, size);
                assert!(
                    (0.06..=0.94).contains(&p) && (0.06..=0.94).contains(&q),
                    "mound corner at p {p}, q {q} is within 0.06 of the box sides",
                );
            }
        }
        assert!(seen, "the mound has olive corners");
    }

    #[test]
    fn berm_is_an_ell() {
        let size = [12.0, 2.5, 12.0];
        let mesh = mesh(Kind::Berm, size, 330);
        let earth = swatch::OLIVE_DRAB.0;
        let mut seen_high = false;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (corner, colour) in corners.iter().zip(colours) {
                if *colour != earth {
                    continue;
                }
                assert!(corner[1] <= 0.45 * size[1] + 1e-4, "earth above its arm");
                if corner[1] <= 0.1 * size[1] {
                    continue;
                }
                seen_high = true;
                let (p, q) = shares(*corner, size);
                assert!(
                    !(p > 0.35 && q < 0.65),
                    "earth corner above 0.1 H in the open quadrant at p {p}, q {q}",
                );
            }
        }
        assert!(seen_high, "the arms rise above 0.1 H");
    }

    #[test]
    fn bunker_is_open_on_one_side() {
        let size = [32.0, 3.8, 16.0];
        let mesh = mesh(Kind::Bunker, size, 760);
        let mut seen_high = false;
        for (corners, _) in &mesh.triangles {
            for corner in corners {
                if corner[1] <= 0.1 * size[1] {
                    continue;
                }
                seen_high = true;
                let (p, q) = shares(*corner, size);
                assert!(
                    !(p > 0.3 && p < 0.7 && q < 0.4),
                    "bunker corner above 0.1 H in the open side at p {p}, q {q}",
                );
            }
        }
        assert!(seen_high, "the bunker rises above 0.1 H");
    }

    #[test]
    fn paved_deck_is_a_raised_plate() {
        let size = [32.0, 4.0, 32.0];
        let mesh = mesh(Kind::PavedDeck, size, 1000);
        let concrete = swatch::CONCRETE.0;
        let roof = swatch::ROOF_BROWN.0;
        let mut concrete_top = 0.0f32;
        let mut roof_top = 0.0f32;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (corner, colour) in corners.iter().zip(colours) {
                if *colour == concrete {
                    concrete_top = concrete_top.max(corner[1] / size[1]);
                }
                if *colour == roof {
                    roof_top = roof_top.max(corner[1] / size[1]);
                }
            }
        }
        assert!(
            concrete_top > 0.0 && (concrete_top - 0.88).abs() <= 0.02,
            "the concrete deck reaches t {concrete_top}, not the plate top 0.88"
        );
        assert!(
            (roof_top - 1.0).abs() <= 1e-3,
            "the brown kerb reaches t {roof_top}, not the box top"
        );
    }

    #[test]
    fn a_tunnel_mouth_faces_its_front_and_stays_open() {
        let size = [4.0, 12.0, 12.0];
        for (front, sign) in [(Side::E, 1.0f32), (Side::W, -1.0)] {
            let site = site(size, 710);
            let mut m = Model::new();
            let params = Params {
                kind: Kind::TunnelMouth,
                front: Some(front),
            };
            Grounds::build(&params, &site, &mut m);
            let mesh = m.finish_with(size, Grounds::FIT);
            let stone = MOUTH_STONE.0;
            let mut seen = false;
            for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                for (corner, colour) in corners.iter().zip(colours) {
                    if *colour == stone {
                        seen = true;
                        assert!(
                            sign * corner[0] > 0.2 * size[0],
                            "{front:?}: stone at {corner:?}"
                        );
                    }
                }
                // No face crosses the bore: a box inside the arch, right through the depth.
                let lo = [
                    corners.iter().map(|c| c[1]).fold(f32::INFINITY, f32::min),
                    corners.iter().map(|c| c[2]).fold(f32::INFINITY, f32::min),
                ];
                let hi = [
                    corners
                        .iter()
                        .map(|c| c[1])
                        .fold(f32::NEG_INFINITY, f32::max),
                    corners
                        .iter()
                        .map(|c| c[2])
                        .fold(f32::NEG_INFINITY, f32::max),
                ];
                let in_bore =
                    lo[0] < 0.2 * size[1] && lo[1] < 0.1 * size[2] && hi[1] > -0.1 * size[2];
                assert!(
                    !in_bore,
                    "{front:?}: a face stands in the way through: {corners:?}"
                );
            }
            assert!(seen, "{front:?}: the arch is stone");
        }
    }

    #[test]
    fn a_tunnel_flank_leaves_no_gap_and_leans_back_from_its_front() {
        let size = [8.0, 12.0, 5.5];
        for (front, sign) in [(Side::N, 1.0f32), (Side::S, -1.0)] {
            let mut m = Model::new();
            let params = Params {
                kind: Kind::TunnelFlank,
                front: Some(front),
            };
            Grounds::build(&params, &site(size, 200), &mut m);
            let mesh = m.finish_with(size, Grounds::FIT);
            let corners = || mesh.triangles.iter().flat_map(|(corners, _)| corners);
            let top = corners().map(|c| c[1]).fold(f32::MIN, f32::max);
            for corner in corners().filter(|c| c[1] > top - 1e-3) {
                assert!(sign * corner[2] < -0.4 * size[2], "{front:?}: {corner:?}");
            }
            // Every line of sight along `z` through the hill's side meets a face.
            for i in 1..20u8 {
                for j in 1..20u8 {
                    let x = (f32::from(i) / 20.0 - 0.5) * size[0] + 0.01;
                    let y = top - size[1] * (f32::from(j) / 20.0) + 0.01;
                    let met = mesh.triangles.iter().any(|(t, _)| {
                        let side = |a: [f32; 3], b: [f32; 3]| {
                            (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])
                        };
                        let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
                        s.iter().all(|&v| v > 0.0) || s.iter().all(|&v| v < 0.0)
                    });
                    assert!(met, "{front:?}: a gap at x {x}, y {y}");
                }
            }
        }
    }

    #[test]
    fn a_tunnel_mouth_or_flank_names_its_front() {
        for bad in [
            r#"{ kind = "tunnel_mouth" }"#,
            r#"{ kind = "tunnel_mouth", front = "n" }"#,
            r#"{ kind = "tunnel_flank" }"#,
            r#"{ kind = "tunnel_flank", front = "e" }"#,
            r#"{ kind = "berm", front = "e" }"#,
        ] {
            let row: toml::Value = toml::from_str::<toml::Value>(&format!("p = {bad}"))
                .expect("TOML row")
                .get("p")
                .cloned()
                .expect("row value");
            let err = check_row(Grounds::NAME, row).expect_err(bad);
            assert!(err.to_string().contains(Grounds::NAME), "{bad}: {err}");
        }
    }

    #[test]
    fn field_back_is_round() {
        let size = [16.0, 2.0, 8.0];
        let earth = swatch::OLIVE_DRAB.0;
        for kind in [Kind::FieldRound] {
            let mesh = mesh(kind, size, 1000);
            let mut top = f32::NEG_INFINITY;
            for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                for (corner, colour) in corners.iter().zip(colours) {
                    if *colour == earth {
                        top = top.max(corner[1]);
                    }
                }
            }
            let mut seen = false;
            for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                for (corner, colour) in corners.iter().zip(colours) {
                    if *colour != earth || corner[1] < top - 1e-3 {
                        continue;
                    }
                    seen = true;
                    let (p, q) = shares(*corner, size);
                    assert!(
                        (0.1..=0.9).contains(&p) && (0.3..=0.7).contains(&q),
                        "{kind:?} field top corner at p {p}, q {q} lies outside its back",
                    );
                }
            }
            assert!(seen, "{kind:?} field has a top");
        }
    }

    /// Whether a face of `mesh` that is not upright lies over the top-view share `(p, q)`.
    fn covered(mesh: &OpenModelMesh, size: [f32; 3], p: f32, q: f32) -> bool {
        mesh.triangles.iter().any(|(corners, _)| {
            let [a, b, c] = corners.map(|corner| {
                let (cp, cq) = shares(corner, size);
                [cp - p, cq - q]
            });
            let cross = |u: [f32; 2], v: [f32; 2]| u[0] * v[1] - u[1] * v[0];
            let sides = [cross(a, b), cross(b, c), cross(c, a)];
            sides.iter().all(|&side| side > 1e-7) || sides.iter().all(|&side| side < -1e-7)
        })
    }

    /// What the modern look draws triangle `index` of `mesh` as.
    fn ground_of(mesh: &OpenModelMesh, index: usize) -> GroundKind {
        mesh.materials
            .slots()
            .nth(usize::from(mesh.material_slot(index)))
            .map_or(GroundKind::ByColour, |material| material.ground)
    }

    const PLAZA: [f32; 3] = [128.0, 10.0, 128.0];
    const LOOP: [f32; 3] = [128.0, 12.0, 112.0];

    #[test]
    fn the_plaza_landmark_is_its_highest_part() {
        let mesh = mesh(Kind::TerminalPlaza, PLAZA, 1420);
        let mut top = 0.0f32;
        for corner in mesh.triangles.iter().flat_map(|(corners, _)| corners) {
            top = top.max(corner[1]);
            if corner[1] > 0.45 * PLAZA[1] {
                let (p, q) = shares(*corner, PLAZA);
                assert!(
                    (p - 0.5).abs() < 0.14 && (q - 0.5).abs() < 0.14,
                    "corner at p {p}, q {q} rises to {} outside the landmark",
                    corner[1],
                );
            }
        }
        assert!(top > 0.98 * PLAZA[1], "the arches stop at {top}");
    }

    #[test]
    fn the_terminal_hall_roofs_are_not_ground() {
        for (kind, size, budget) in [
            (Kind::TerminalPlaza, PLAZA, 1420),
            (Kind::TerminalLoop, LOOP, 1250),
        ] {
            let mesh = mesh(kind, size, budget);
            let mut roofs = 0;
            let mut paving = 0;
            for (i, ((corners, _), colours)) in
                mesh.triangles.iter().zip(&mesh.corner_colours).enumerate()
            {
                let level = corners.iter().all(|c| (c[1] - corners[0][1]).abs() < 1e-4);
                if colours[0] == swatch::ASPHALT.0 {
                    roofs += 1;
                    assert_eq!(ground_of(&mesh, i), GroundKind::ByColour, "{kind:?}");
                }
                if level && colours[0] == PAVING.0 && corners[0][1] > 0.0 {
                    paving += 1;
                    assert_eq!(ground_of(&mesh, i), GroundKind::Tarmac, "{kind:?}");
                }
            }
            assert!(roofs > 0 && paving > 0, "{kind:?}: {roofs} {paving}");
        }
    }

    #[test]
    fn the_terminal_tiles_pave_their_sides_where_the_flat_rows_do() {
        let plaza = mesh(Kind::TerminalPlaza, PLAZA, 1420);
        for along in [0.03, 0.2, 0.5, 0.8, 0.97] {
            for (p, q) in [(0.01, along), (0.99, along), (along, 0.01), (along, 0.99)] {
                assert!(covered(&plaza, PLAZA, p, q), "plaza bare at p {p}, q {q}");
            }
        }
        let road = mesh(Kind::TerminalLoop, LOOP, 1250);
        for (p, q, paved) in [
            (0.01, 0.03, true),
            (0.01, 0.2, false),
            (0.01, 0.4, true),
            (0.01, 0.7, true),
            (0.01, 0.95, false),
            (0.99, 0.2, true),
            (0.99, 0.95, true),
            (0.3, 0.01, true),
            (0.2, 0.99, true),
            (0.03, 0.99, false),
            (0.8, 0.99, true),
        ] {
            assert_eq!(covered(&road, LOOP, p, q), paved, "loop at p {p}, q {q}");
        }
    }

    #[test]
    fn the_cable_pad_draws_the_same_at_its_budget_as_at_a_huge_one() {
        let size = [32.0, 10.0, 32.0];
        let at_budget = mesh(Kind::CablePad, size, 1100);
        let at_huge = mesh(Kind::CablePad, size, 100_000);
        assert_eq!(
            at_budget.triangles.len(),
            at_huge.triangles.len(),
            "the cable pad draws differently at its budget"
        );
        assert!(
            at_budget.triangles.len() <= 1100,
            "the cable pad draws {} triangles, over its budget 1100",
            at_budget.triangles.len()
        );
        assert!(
            !at_budget.triangles.is_empty(),
            "the cable pad draws nothing"
        );
    }

    #[test]
    fn the_loop_ground_is_left_open() {
        let mesh = mesh(Kind::TerminalLoop, LOOP, 1250);
        for (p, q) in [
            (0.45, 0.3),
            (0.55, 0.5),
            (0.45, 0.8),
            (0.2, 0.8),
            (0.3, 0.65),
        ] {
            assert!(!covered(&mesh, LOOP, p, q), "loop paved at p {p}, q {q}");
        }
    }
}
