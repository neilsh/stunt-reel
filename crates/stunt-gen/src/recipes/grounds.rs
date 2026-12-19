//! The grounds recipe: earthworks and their landscaping (#2345, sample rows).
//!
//! Each kind builds in its box's own orientation from shares of the top view (`x = 1 - p`,
//! `z = q`) and of the height (`t`), spending its triangle budget in the order its pieces are
//! listed so later pieces drop first when the budget is short.

use serde::Deserialize;

use crate::parts::post::post;
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism, taper_box};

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
}

/// What a grounds row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which ground it is.
    pub kind: Kind,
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
    mound(
        m,
        budget,
        b,
        Mound {
            centre: [0.5, 0.5],
            sides: 10,
            r: 0.40,
            r_top: 0.36,
            t: [0.0, 1.0],
            phase: 0.0,
            colour: swatch::OLIVE_DRAB,
        },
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
            Piece::new(p, q, 0.45, swatch::FOLIAGE_DARK).hedge(sides),
        );
    }
    e(
        m,
        budget,
        b,
        Piece::new([0.46, 0.54], [0.0, 0.12], 0.02, swatch::DIRT),
    );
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

/// A U-shaped earth bunker with a trench along its top and two gun pits.
fn bunker(b: Box3, budget: &mut Budget, m: &mut Model) {
    e(
        m,
        budget,
        b,
        Piece::new([0.0, 1.0], [0.45, 1.0], 0.75, swatch::OLIVE_DRAB).inset(0.05, Sides::ALL),
    );
    let leg = Sides::new(Sides::P0 | Sides::P1 | Sides::Q0);
    for p in [[0.0, 0.25], [0.75, 1.0]] {
        e(
            m,
            budget,
            b,
            Piece::new(p, [0.0, 0.48], 0.75, swatch::OLIVE_DRAB).inset(0.05, leg),
        );
    }
    e(
        m,
        budget,
        b,
        Piece::new([0.15, 0.85], [0.60, 0.66], 0.75, swatch::DIRT.darker(0.3))
            .between([0.75, 0.77]),
    );
    for centre in [[0.47, 0.55], [0.88, 0.28]] {
        mound(
            m,
            budget,
            b,
            Mound {
                centre,
                sides: 8,
                r: 0.045,
                r_top: 0.03,
                t: [0.75, 1.0],
                phase: 0.0,
                colour: swatch::OLIVE_DRAB.darker(0.2),
            },
        );
    }
    e(
        m,
        budget,
        b,
        Piece::new([0.42, 0.58], [0.44, 0.45], 0.45, swatch::DIRT.darker(0.3)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    const ROWS: [&str; 3] = [
        r#"{ kind = "mound_round" }"#,
        r#"{ kind = "berm" }"#,
        r#"{ kind = "bunker" }"#,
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
        Grounds::build(&Params { kind }, &site, &mut m);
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
        ];
        check_recipe::<Grounds>(
            &cases,
            &[(33, 1), (54, 2), (76, 1), (330, 5), (540, 8), (760, 5)],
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
}
