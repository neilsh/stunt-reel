//! The grounds recipe: earthworks and their landscaping (#2345), and the rock mouth of a road
//! tunnel (#2949).
//!
//! Each kind builds in its box's own orientation from shares of the top view (`x = 1 - p`,
//! `z = q`) and of the height (`t`), spending its triangle budget in the order its pieces are
//! listed so later pieces drop first when the budget is short.

use serde::Deserialize;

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
    /// A faceted rock face leaning back from a stone arch, open right through.
    TunnelMouth,
}

/// What a grounds row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which ground it is.
    pub kind: Kind,
    /// The side a tunnel mouth's arch faces, east (`+x`) or west (`-x`).
    #[serde(default)]
    pub front: Option<Side>,
}

impl Recipe for Grounds {
    const NAME: &'static str = "grounds";
    const FLOOR: u32 = 200;
    const FIT: FitMode = FitMode::Stretch;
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
            (Kind::TunnelMouth, Some(Side::E | Side::W)) => Ok(()),
            (Kind::TunnelMouth, _) => Err(RecipeError::invalid(
                "a tunnel mouth names the side it faces, e or w",
            )),
            (_, None) => Ok(()),
            (_, Some(_)) => Err(RecipeError::invalid("front is only for a tunnel mouth")),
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
) {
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
        add(m, budget, solid, colour);
    }
}

/// Adds `solid` in `colour`, flat-shaded, to `m` when `budget` can pay.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    let mut child = Model::new();
    child.add(solid, colour, Look::Flat);
    m.try_add(budget, child);
}

/// Adds the `e` piece to `m` when its box has volume and `budget` can pay.
fn e(m: &mut Model, budget: &mut Budget, b: Box3, piece: Piece) {
    let Some(foot) = span(b, piece.p, piece.q, piece.t) else {
        return;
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
    );
}

/// Adds the `m` piece to `m` when it has height and radius and `budget` can pay.
fn mound(m: &mut Model, budget: &mut Budget, b: Box3, piece: Mound) {
    let height = (piece.t[1] - piece.t[0]) * b.height();
    if height <= 0.0 || piece.r <= 0.0 {
        return;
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
    add(m, budget, solid, piece.colour);
}

/// A round flat-topped grassy mound inside a square hedge with a gate gap and a path.
fn mound_round(b: Box3, budget: &mut Budget, m: &mut Model) {
    hedged_mound(b, budget, m, 10, 0.36, 0.0);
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
    mound(
        m,
        budget,
        b,
        tier(0.40, r_top, [0.0, 0.50], swatch::OLIVE_DRAB),
    );
    mound(
        m,
        budget,
        b,
        tier(0.27, 0.22, [0.50, 0.72], swatch::OLIVE_DRAB.darker(0.12)),
    );
    // A ramp path climbs the front of the lower tier to the plateau.
    x(
        m,
        budget,
        b,
        [0.45, 0.55],
        &[
            [0.0, 0.0],
            [0.0, 0.02],
            [0.17, 0.50],
            [0.30, 0.52],
            [0.30, 0.0],
        ],
        swatch::DIRT,
    );
    let near = Sides::new(Sides::Q0);
    let far = Sides::new(Sides::Q1);
    let left = Sides::new(Sides::P0);
    let right = Sides::new(Sides::P1);
    for (p, q, sides) in [
        ([0.0, 0.44], [0.0, 0.05], near),
        ([0.56, 1.0], [0.0, 0.05], near),
        ([0.0, 1.0], [0.95, 1.0], far),
        ([0.0, 0.05], [0.05, 0.95], left),
        ([0.95, 1.0], [0.05, 0.95], right),
    ] {
        e(
            m,
            budget,
            b,
            Piece::new(p, q, 0.40, swatch::FOLIAGE_DARK).hedge(sides),
        );
    }
    // Pyramid hedge peaks stand at the four frame corners.
    for (cp, cq) in [(0.06, 0.06), (0.94, 0.06), (0.06, 0.94), (0.94, 0.94)] {
        mound(
            m,
            budget,
            b,
            Mound {
                centre: [cp, cq],
                sides: 4,
                r: 0.08,
                r_top: 0.02,
                t: [0.0, 0.62],
                phase: 0.0,
                colour: swatch::FOLIAGE,
            },
        );
    }
    // A round tree crowns the plateau.
    if let Some(crown) = span(b, [0.40, 0.60], [0.40, 0.60], [0.70, 1.0]) {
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
    [0.25, 0.0],
    [0.27, 0.45],
    [0.33, 0.80],
    [0.42, 1.0],
    [0.58, 1.0],
    [0.67, 0.80],
    [0.73, 0.45],
    [0.75, 0.0],
];

/// A long field with the `(q, t)` `outline` between two hedge rows, with a gate gap and furrows.
fn field(b: Box3, budget: &mut Budget, m: &mut Model, outline: &[[f32; 2]]) {
    x(m, budget, b, [0.12, 0.88], outline, swatch::OLIVE_DRAB);
    for p in [[0.02, 0.44], [0.56, 0.98]] {
        e(
            m,
            budget,
            b,
            Piece::new(p, [0.86, 0.94], 0.45, swatch::FOLIAGE_DARK).hedge(Sides::ALL),
        );
    }
    e(
        m,
        budget,
        b,
        Piece::new([0.02, 0.98], [0.06, 0.14], 0.45, swatch::FOLIAGE).hedge(Sides::ALL),
    );
    for centre in [0.40, 0.50, 0.60] {
        e(
            m,
            budget,
            b,
            Piece::new(
                [0.14, 0.86],
                [centre - 0.0075, centre + 0.0075],
                1.0,
                swatch::DIRT,
            )
            .between([1.0, 1.02]),
        );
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
    x(
        m,
        budget,
        b,
        [0.0, 1.0],
        &[[0.42, 0.0], [0.50, 0.62], [0.90, 0.62], [1.0, 0.0]],
        swatch::OLIVE_DRAB,
    );
    // Each leg is a flat-topped block with its open end and outer sides chamfered.
    let leg = Sides::new(Sides::P0 | Sides::P1 | Sides::Q0);
    for p in [[0.0, 0.26], [0.74, 1.0]] {
        e(
            m,
            budget,
            b,
            Piece::new(p, [0.0, 0.50], 0.62, swatch::OLIVE_DRAB).inset(0.12, leg),
        );
    }
    // The dirt yard between the legs.
    e(
        m,
        budget,
        b,
        Piece::new([0.26, 0.74], [0.04, 0.48], 0.04, swatch::DIRT.darker(0.3)),
    );
    // A dark trench strip runs along the wall top, with two low hexagonal gun turrets in it.
    e(
        m,
        budget,
        b,
        Piece::new(
            [0.10, 0.90],
            [0.70, 0.76],
            0.62,
            swatch::OLIVE_DRAB.darker(0.3),
        )
        .between([0.62, 0.635]),
    );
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
                t: [0.62, 0.90],
                phase: 0.0,
                colour: swatch::OLIVE_DRAB.darker(0.2),
            },
        );
    }
}

/// A raised concrete deck ringed by a brown kerb with five white bay lines across it.
fn paved_deck(b: Box3, budget: &mut Budget, m: &mut Model) {
    e(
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
    for centre in [0.2, 0.35, 0.5, 0.65, 0.8] {
        e(
            m,
            budget,
            b,
            Piece::new(
                [centre - 0.005, centre + 0.005],
                [0.20, 0.80],
                0.885,
                swatch::WHITE,
            )
            .between([0.88, 0.885]),
        );
    }
}

/// The tunnel mouth's rock, the olive brown of the tunnel hill it stands against.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    const ROWS: [&str; 7] = [
        r#"{ kind = "mound_round" }"#,
        r#"{ kind = "berm" }"#,
        r#"{ kind = "bunker" }"#,
        r#"{ kind = "field_round" }"#,
        r#"{ kind = "paved_deck" }"#,
        r#"{ kind = "tunnel_mouth", front = "e" }"#,
        r#"{ kind = "tunnel_mouth", front = "w" }"#,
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
            recipe_case("tunnel-mouth-e", ROWS[5]),
            recipe_case("tunnel-mouth-w", ROWS[6]),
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
                (71, 1),
                (14, 0),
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
    fn a_tunnel_mouth_names_its_front() {
        for bad in [
            r#"{ kind = "tunnel_mouth" }"#,
            r#"{ kind = "tunnel_mouth", front = "n" }"#,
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
}
