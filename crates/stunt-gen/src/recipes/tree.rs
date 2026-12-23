//! Trees by species: round, pine, poplar, clump or palm.
//!
//! A row says which, its colours, how much of its height is bare trunk and how many lobes, tiers
//! or fronds; the recipe builds them from balls, pyramids, a tube and leaf strips within the
//! budget.
//!
//! Findings from the sand3d tree template (#2406, #2449): a 16-triangle ringed ball is the
//! cheapest that reads as round; a crown lights as one dome when its leaf normals lean away
//! from its middle ([`Look::Canopy`]); foliage only shades darker and wood only lighter, since
//! a lighter olive snaps to a vivid grass green and a darker brown to a blue-grey; and a little
//! difference from the original is welcome, so the seed varies every piece.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use core::f32::consts::{PI, TAU};

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, ball, prism, strip, tube};

/// The tree recipe.
#[derive(Clone, Copy, Debug)]
pub struct Tree;

/// A tree's kind.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Species {
    /// A trunk under a round crown of balls.
    Round,
    /// A trunk under stacked pyramids, each narrower.
    Pine,
    /// A trunk under a tall narrow crown of stacked balls.
    Poplar,
    /// Bushes on the ground, the biggest in the middle.
    Clump,
    /// A leaning tube of a trunk under drooping fronds.
    Palm,
}

/// What a tree row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TreeParams {
    /// The kind.
    pub species: Species,
    /// Crown balls, pine tiers or palm fronds; 0 takes the species' own. The budget may draw
    /// fewer.
    #[serde(default)]
    pub lobes: u8,
    /// The bare trunk's share of the height, under the crown; the species' own when absent.
    #[serde(default)]
    pub trunk: Option<f32>,
    /// The leaves' colour, `#rrggbb`.
    pub leaf: Colour,
    /// The bark's colour, `#rrggbb`.
    #[serde(default = "bark")]
    pub bark: Colour,
    /// A planter's colour, `#rrggbb`: the tree stands in a pot filling the box's lowest
    /// seventh at half its width.
    #[serde(default)]
    pub pot: Option<Colour>,
}

/// A pot's share of the height and of the width.
const POT_TALL: f32 = 0.14;
/// See [`POT_TALL`].
const POT_WIDE: f32 = 0.5;

/// The default bark: the game's trunk grey-brown.
const fn bark() -> Colour {
    Colour::rgb(0x83, 0x93, 0x83)
}

/// How much darker a leaf piece may draw than the row's colour, and a bark piece lighter.
const TONE: f32 = 0.15;
/// How far a ball's corners push out of its outline, of its radius.
const LUMP: f32 = 0.12;
/// A trunk's width, of the box's narrower side.
const TRUNK_WIDTH: f32 = 0.12;
/// The angle between successive lobes round a crown.
const GOLDEN: f32 = PI * 0.763_932;

impl Species {
    /// The species' bare trunk share and lobe count when a row gives none.
    const fn defaults(self) -> (f32, u8) {
        match self {
            Self::Round => (0.3, 7),
            Self::Pine => (0.12, 4),
            Self::Poplar => (0.1, 4),
            Self::Clump => (0.0, 3),
            Self::Palm => (0.78, 8),
        }
    }
}

impl Recipe for Tree {
    const NAME: &'static str = "tree";
    const FLOOR: u32 = 60;
    type Params = TreeParams;

    fn build(p: &TreeParams, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let (bare, lobes) = p.species.defaults();
        let bare = p.trunk.unwrap_or(bare).clamp(0.0, 0.9);
        let lobes = if p.lobes == 0 { lobes } else { p.lobes }.max(1);
        let mut budget = site.budget();
        let t = Tones {
            seed: site.seed,
            leaf: p.leaf,
            bark: p.bark,
        };
        if let Some(pot) = p.pot {
            let half = POT_WIDE / 2.0;
            // Wider at the rim than the foot.
            let solid = prism(PrismSpec {
                sides: 4,
                top_radius: 1.25,
                phase_radians: PI / 4.0,
                side_shading: SideShading::Faceted,
                bottom_cap: BottomCap::Capped,
            })
            .fit(
                at(bounds, [0.5 - half, 0.0, 0.5 - half]),
                at(bounds, [0.5 + half, POT_TALL, 0.5 + half]),
            );
            add_child(m, &mut budget, solid, pot, Look::Flat);
        }
        match p.species {
            Species::Round => round(m, &mut budget, bounds, &t, bare, lobes),
            Species::Pine => pine(m, &mut budget, bounds, &t, bare, lobes),
            Species::Poplar => poplar(m, &mut budget, bounds, &t, bare, lobes),
            Species::Clump => clump(m, &mut budget, bounds, &t, lobes),
            Species::Palm => palm(m, &mut budget, bounds, &t, bare, lobes),
        }
    }
}

/// The point at box fractions `f` (across, up, along).
fn at(bounds: Box3, [fx, fy, fz]: [f32; 3]) -> [f32; 3] {
    let size = bounds.size();
    [
        (fx - 0.5) * size[0],
        bounds.min()[1] + fy * size[1],
        (fz - 0.5) * size[2],
    ]
}

/// The ellipsoid filling the box's band from `y0` to `y1` (fractions of the height).
fn band(bounds: Box3, y0: f32, y1: f32) -> Canopy {
    let size = bounds.size();
    let centre = bounds.center();
    Canopy::new(
        [
            centre[0],
            bounds.min()[1] + f32::midpoint(y0, y1) * size[1],
            centre[2],
        ],
        [
            size[0] / 2.0,
            ((y1 - y0) / 2.0 * size[1]).max(1e-3),
            size[2] / 2.0,
        ],
    )
}

/// Adds a one-solid child to `m` when `budget` can pay its triangles.
fn add_child(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour, look: Look) {
    let mut child = Model::new();
    child.add(solid, colour, look);
    m.try_add(budget, child);
}

/// A row's colours and the seed that varies them.
#[derive(Clone, Copy, Debug)]
struct Tones {
    seed: u32,
    leaf: Colour,
    bark: Colour,
}

impl Tones {
    /// The leaf colour of piece `k`, darker by up to [`TONE`].
    fn leaf(&self, k: u32) -> Colour {
        let mut r = Rng::new(self.seed, "tone");
        let mut f = 1.0;
        for _ in 0..=k {
            f = 1.0 - TONE * r.unit();
        }
        self.leaf.scale(f)
    }

    /// The bark colour, lighter by up to [`TONE`].
    fn bark(&self) -> Colour {
        self.bark
            .scale(1.0 + TONE * Rng::new(self.seed, "bark").unit())
    }
}

/// A straight tapering trunk from the floor to `top` (a fraction of the height), its sides
/// count fitting the budget; nothing when the budget cannot pay.
fn trunk(m: &mut Model, budget: &mut Budget, bounds: Box3, t: &Tones, top: f32) {
    let sides: u32 = if budget.left() >= 400 { 6 } else { 4 };
    if top <= 0.0 {
        return;
    }
    let size = bounds.size();
    let half = [
        TRUNK_WIDTH * size[0].min(size[2]) / 2.0 / size[0],
        0.0,
        TRUNK_WIDTH * size[0].min(size[2]) / 2.0 / size[2],
    ];
    let solid = prism(PrismSpec {
        sides: sides as usize,
        top_radius: 0.6,
        phase_radians: PI / sides as f32,
        side_shading: if sides > 4 {
            SideShading::Smooth
        } else {
            SideShading::Faceted
        },
        bottom_cap: BottomCap::Open,
    })
    .fit(
        at(bounds, [0.5 - half[0], 0.0, 0.5 - half[2]]),
        at(bounds, [0.5 + half[0], top, 0.5 + half[2]]),
    );
    let look = if sides > 4 { Look::Smooth } else { Look::Flat };
    add_child(m, budget, solid, t.bark(), look);
}

/// Each ball's tier, by index: all [`BallTier::Ring`], then the biggest (by `volumes`) one tier
/// finer at a time while `left` pays.
fn ball_detail(volumes: &[f32], left: u32) -> Vec<BallTier> {
    let mut order: Vec<usize> = (0..volumes.len()).collect();
    order.sort_by(|&a, &b| {
        let va = volumes.get(a).copied().unwrap_or_default();
        let vb = volumes.get(b).copied().unwrap_or_default();
        vb.total_cmp(&va)
    });
    let mut tiers = vec![BallTier::Ring; volumes.len()];
    let mut spare = left
        .saturating_sub(BallTier::Ring.tris() * u32::try_from(volumes.len()).unwrap_or(u32::MAX));
    for finer in [BallTier::Ico, BallTier::Fine] {
        for &k in &order {
            if let Some(tier) = tiers.get_mut(k) {
                let step = finer.tris() - tier.tris();
                if step <= spare {
                    *tier = finer;
                    spare -= step;
                }
            }
        }
    }
    tiers
}

/// How many pieces of `cost` triangles `b` pays for, at most `want`, at least 1.
fn afford(b: Budget, cost: u32, want: u8) -> usize {
    usize::try_from((b.left() / cost.max(1)).clamp(1, u32::from(want))).unwrap_or(1)
}

/// Balls filling the boxes `cells` (each a least and greatest corner, metres), each with its
/// tier from the budget, lumpy, shaded by `canopy`.
fn balls(
    m: &mut Model,
    b: &mut Budget,
    t: &Tones,
    cells: &[([f32; 3], [f32; 3])],
    canopy: Canopy,
    salt: u32,
) {
    let volumes: Vec<f32> = cells
        .iter()
        .map(|(lo, hi)| (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2]))
        .collect();
    let tiers = ball_detail(&volumes, b.left());
    let mut lumps = Rng::new(t.seed, "lumps");
    for (k, (&(lo, hi), tier)) in cells.iter().zip(tiers).enumerate() {
        if b.left() < tier.tris() {
            continue;
        }
        // A ringed ball has too few corners to lump: lumps turn it into a shard. Turning it
        // instead keeps neighbouring lobes from lining up into a square.
        let solid: Solid = if tier == BallTier::Ring {
            ball(tier).yaw(lumps.range(0.0, TAU))
        } else {
            ball(tier).lumpy(&mut lumps, LUMP)
        }
        .fit(lo, hi);
        let piece = u32::try_from(k).unwrap_or(0) + salt;
        add_child(m, b, solid, t.leaf(piece), Look::Canopy(canopy));
    }
}

fn round(m: &mut Model, b: &mut Budget, bounds: Box3, t: &Tones, bare: f32, lobes: u8) {
    if bare > 0.0 {
        trunk(m, b, bounds, t, bare + 0.3 * (1.0 - bare));
    }
    let crown = band(bounds, bare, 1.0);
    let n = afford(*b, BallTier::Ring.tris(), lobes);
    let mut shape = Rng::new(t.seed, "shape");
    // A crown with little bare trunk under it reaches down to its floor; a high one bulges up.
    let low = if bare < 0.15 { 2.0 } else { 1.6 };
    let mut cells = Vec::with_capacity(n);
    for k in 0..n {
        let (s, dir) = if k == 0 {
            (if n == 1 { 1.0 } else { 0.78 }, [0.0; 3])
        } else {
            // A spiral over the sphere, upper half first: the crown's lobes bulge up and out.
            let i = (k - 1) as f32 + 0.5;
            let y = 1.0 - low * i / (n - 1) as f32;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let a = GOLDEN * 2.0 * k as f32 + shape.range(-0.3, 0.3);
            (shape.range(0.42, 0.62), [r * a.cos(), y, r * a.sin()])
        };
        let reach = 1.0 - s;
        let centre = [0, 1, 2].map(|a| crown.centre[a] + dir[a] * reach * crown.radii[a]);
        let half = crown.radii.map(|r| r * s);
        cells.push((
            [0, 1, 2].map(|a| centre[a] - half[a]),
            [0, 1, 2].map(|a| centre[a] + half[a]),
        ));
    }
    balls(m, b, t, &cells, crown, 0);
}

fn pine(m: &mut Model, b: &mut Budget, bounds: Box3, t: &Tones, bare: f32, tiers: u8) {
    if bare > 0.0 {
        trunk(m, b, bounds, t, bare + 0.15 * (1.0 - bare));
    }
    // Never four: a square tier is the game's own conifer (#2956).
    let sides: u32 = if b.left() >= 600 { 8 } else { 6 };
    let cost = 2 * sides - 2;
    let n = afford(*b, cost, tiers);
    let canopy = band(bounds, bare, 1.0);
    let mut shape = Rng::new(t.seed, "shape");
    let crown = 1.0 - bare;
    for k in 0..n {
        if b.left() < cost {
            break;
        }
        let f = k as f32 / n as f32;
        let y0 = bare + crown * 0.72 * f;
        let y1 = if k + 1 == n {
            1.0
        } else {
            (y0 + crown * (0.22 + 0.6 / n as f32)).min(1.0)
        };
        let half = if k == 0 {
            0.5
        } else {
            0.5 * (1.0 - 0.62 * f) * shape.range(0.94, 1.0)
        };
        // Every other tier turned, so its corners stand where the one below has sides.
        let phase = if k % 2 == 0 { PI / sides as f32 } else { 0.0 };
        let solid = prism(PrismSpec {
            sides: sides as usize,
            top_radius: 0.0,
            phase_radians: phase,
            side_shading: SideShading::Faceted,
            bottom_cap: BottomCap::Capped,
        })
        .fit(
            at(bounds, [0.5 - half, y0, 0.5 - half]),
            at(bounds, [0.5 + half, y1, 0.5 + half]),
        );
        add_child(
            m,
            b,
            solid,
            t.leaf(u32::try_from(k).unwrap_or(0)),
            Look::FlatShaded(canopy),
        );
    }
}

fn poplar(m: &mut Model, b: &mut Budget, bounds: Box3, t: &Tones, bare: f32, lobes: u8) {
    trunk(m, b, bounds, t, bare + 0.85 * (1.0 - bare));
    let crown = band(bounds, bare, 1.0);
    let n = afford(*b, BallTier::Ring.tris(), lobes);
    let mut shape = Rng::new(t.seed, "shape");
    // Lobes in pairs up the trunk, each pair turned from the one below, the crown widest a
    // third of the way up and pointed at the top.
    let levels = n.div_ceil(2);
    let tall = (1.5 / levels as f32).min(1.0);
    let mut cells = Vec::with_capacity(n);
    for k in 0..n {
        let level = k / 2;
        let f = (level as f32 + 0.5) / levels as f32;
        let wide = 0.35 + 0.65 * (PI * f.powf(0.8)).sin();
        let span = if levels == 1 {
            0.0
        } else {
            level as f32 / (levels - 1) as f32
        };
        let mid_y = bare + (1.0 - bare) * (tall / 2.0 + (1.0 - tall) * span);
        let a = level as f32 * 1.9 + if k % 2 == 0 { 0.0 } else { PI } + shape.range(-0.3, 0.3);
        let alone = k + 1 == n && n % 2 == 1;
        let s = if alone {
            wide
        } else {
            wide * shape.range(0.6, 0.7)
        };
        let reach = (wide - s) / 2.0;
        let centre = [0.5 + reach * a.cos(), 0.5 + reach * a.sin()];
        let lo = at(
            bounds,
            [
                centre[0] - s / 2.0,
                mid_y - (1.0 - bare) * tall / 2.0,
                centre[1] - s / 2.0,
            ],
        );
        let hi = at(
            bounds,
            [
                centre[0] + s / 2.0,
                mid_y + (1.0 - bare) * tall / 2.0,
                centre[1] + s / 2.0,
            ],
        );
        cells.push((lo, hi));
    }
    balls(m, b, t, &cells, crown, 0);
}

fn clump(m: &mut Model, b: &mut Budget, bounds: Box3, t: &Tones, lobes: u8) {
    let n = afford(*b, BallTier::Ring.tris(), lobes);
    let mut shape = Rng::new(t.seed, "shape");
    let spin = shape.range(0.0, TAU);
    let mut cells = Vec::with_capacity(n);
    for k in 0..n {
        // Separate bushes round the footprint, each reaching its edge; one fills it alone.
        let (s, tall, centre) = if n == 1 {
            (1.0, 1.0, [0.5, 0.5])
        } else {
            let s = shape.range(0.5, 0.66);
            let a = spin + TAU * k as f32 / n as f32 + shape.range(-0.3, 0.3);
            let reach = 0.5 - s / 2.0;
            let tall = if k == 0 { 1.0 } else { shape.range(0.6, 0.9) };
            (s, tall, [0.5 + reach * a.cos(), 0.5 + reach * a.sin()])
        };
        cells.push((
            at(bounds, [centre[0] - s / 2.0, 0.0, centre[1] - s / 2.0]),
            at(bounds, [centre[0] + s / 2.0, tall, centre[1] + s / 2.0]),
        ));
    }
    let [w, h, l] = bounds.size();
    let canopy = Canopy::new([0.0, 0.0, 0.0], [w / 2.0, h, l / 2.0]);
    balls(m, b, t, &cells, canopy, 0);
}

fn palm(m: &mut Model, b: &mut Budget, bounds: Box3, t: &Tones, bare: f32, fronds: u8) {
    let [w, h, l] = bounds.size();
    let mut shape = Rng::new(t.seed, "shape");
    let sides: u32 = if b.left() >= 400 { 6 } else { 4 };
    let segments: u32 = if b.left() >= 150 { 3 } else { 2 };
    let trunk_cost = segments * sides * 2 + sides - 2;
    // A frond is two strip segments seen from both sides.
    let frond_cost = 6;
    let lean = [shape.range(-0.12, 0.12) * w, shape.range(-0.12, 0.12) * l];
    let top = [lean[0], bare * h, lean[1]];
    if b.left() >= trunk_cost {
        let r0 = 0.08 * w.min(l);
        let rings: Vec<([f32; 3], f32)> = (0..=segments)
            .map(|i| {
                let f = i as f32 / segments as f32;
                let bend = f * f;
                (
                    [lean[0] * bend, f * bare * h, lean[1] * bend],
                    r0 * (1.0 - 0.35 * f),
                )
            })
            .collect();
        let look = if sides > 4 { Look::Smooth } else { Look::Flat };
        add_child(
            m,
            b,
            tube(&rings, sides as usize, PI / sides as f32),
            t.bark(),
            look,
        );
    }
    let n = afford(*b, frond_cost, fronds);
    let canopy = Canopy::new(top, [w / 2.0, (h * 0.35).max(1e-3), l / 2.0]);
    let spin = shape.range(0.0, TAU / n as f32);
    for k in 0..n {
        if b.left() < frond_cost {
            break;
        }
        let a = spin + TAU * k as f32 / n as f32;
        let (s, c) = a.sin_cos();
        let reach = shape.range(0.85, 1.0);
        let far = [c * w / 2.0 * reach, s * l / 2.0 * reach];
        let span = ((far[0] - top[0]).powi(2) + (far[1] - top[2]).powi(2)).sqrt();
        // Fronds rise gently to their middle and droop to the tip: level, not a fan.
        let tip = [
            far[0],
            (top[1] - shape.range(0.3, 0.55) * span).max(0.0),
            far[1],
        ];
        let mid = [
            top[0] + (tip[0] - top[0]) * 0.45,
            top[1] + 0.15 * 0.45 * span,
            top[2] + (tip[2] - top[2]) * 0.45,
        ];
        let side = [-s, 0.0, c];
        let wide = |p: [f32; 3], d: f32, sign: f32| {
            [p[0] + side[0] * d * sign, p[1], p[2] + side[2] * d * sign]
        };
        let (base, broad) = (0.02 * span, 0.14 * span);
        let leaf = strip(
            &[wide(top, base, -1.0), wide(mid, broad, -1.0), tip],
            &[wide(top, base, 1.0), wide(mid, broad, 1.0), tip],
        );
        add_child(
            m,
            b,
            leaf,
            t.leaf(u32::try_from(k).unwrap_or(0)),
            Look::FlatShaded(canopy),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::build_row;
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};

    fn row(text: &str) -> toml::Value {
        toml::from_str::<toml::Value>(&format!("p = {text}")).unwrap()["p"].clone()
    }

    fn case(label: &'static str, text: &'static str) -> RecipeCase<'static, TreeParams> {
        let params: TreeParams = row(text).try_into().unwrap();
        RecipeCase {
            label,
            params,
            toml: text,
            flat: false,
        }
    }

    const ROWS: [&str; 6] = [
        r##"{ species = "round", leaf = "#647718" }"##,
        r##"{ species = "pine", leaf = "#546814", lobes = 5 }"##,
        r##"{ species = "poplar", leaf = "#607014" }"##,
        r##"{ species = "clump", leaf = "#4b6014", lobes = 4 }"##,
        r##"{ species = "palm", leaf = "#607014", bark = "#8a7a5a", pot = "#8a7a5a" }"##,
        r##"{ species = "pine", leaf = "#546814", trunk = 0.0, lobes = 1 }"##,
    ];

    /// Over species, sizes, seeds and budgets from the floor up: the mesh fills its box on the
    /// floor, holds at most the budget, has aligned corner data and builds the same twice.
    #[test]
    fn every_species_fills_its_box_within_budget() {
        let cases = [
            case("round", ROWS[0]),
            case("pine", ROWS[1]),
            case("poplar", ROWS[2]),
            case("clump", ROWS[3]),
            case("palm", ROWS[4]),
            case("bare-less pine", ROWS[5]),
        ];
        check_recipe::<Tree>(
            &cases,
            &[(10, 2000), (20, 1), (60, 1), (100, 1), (200, 1), (2500, 1)],
            CheckOpts {
                fit: Tree::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// Build cost per triangle, without and with [`Model::finish`] (the settle, normals and
    /// corner colours): `cargo test -p stunt-gen --release -- --ignored --nocapture ns_per_tri`.
    #[test]
    #[ignore = "a timing, not a check"]
    #[expect(
        clippy::disallowed_methods,
        clippy::disallowed_types,
        reason = "a timing run reads the clock; the crate's models never do"
    )]
    fn ns_per_tri() {
        for text in ROWS {
            let p: TreeParams = row(text).try_into().unwrap();
            for budget in [60, 200, 980, 2000] {
                let site = Site {
                    size: [6.0, 9.0, 6.0],
                    seed: 5,
                    budget,
                };
                let rounds = 2000;
                let (mut tris, mut placed, mut finished) = (0, 0.0, 0.0);
                for _ in 0..rounds {
                    let t = std::time::Instant::now();
                    let mut m = Model::new();
                    Tree::build(&p, &site, &mut m);
                    placed += t.elapsed().as_secs_f64();
                    tris = m.tris();
                    let mesh = std::hint::black_box(m.finish(site.size));
                    finished += t.elapsed().as_secs_f64();
                    assert!(!mesh.triangles.is_empty(), "built");
                }
                let per = |secs: f64| secs * 1e9 / f64::from(rounds) / f64::from(tris);
                println!(
                    "{:>6} budget {budget:>4}: {tris:>4} tris, {:>5.0} ns/tri placed, {:>5.0} ns/tri with normals",
                    format!("{:?}", p.species),
                    per(placed),
                    per(finished)
                );
            }
        }
    }

    #[test]
    fn foliage_never_draws_lighter_than_its_row() {
        let site = Site {
            size: [6.0, 9.0, 6.0],
            seed: 3,
            budget: 980,
        };
        let mesh = build_row("tree", row(ROWS[0]), &site).unwrap();
        let leaf = Colour::rgb(0x64, 0x77, 0x18);
        let bark = bark().scale(1.0 + TONE);
        for c in mesh.corner_colours.iter().flatten() {
            let c = Colour(*c);
            let leafy = c.0.iter().zip(leaf.0).all(|(v, l)| *v <= l);
            let woody = c.0.iter().zip(bark.0).all(|(v, l)| *v <= l) && c.0[2] > c.0[1] / 2;
            assert!(leafy || woody, "{c:?}");
        }
    }

    #[test]
    fn a_pine_with_no_trunk_draws_none() {
        let site = Site {
            size: [4.0, 7.5, 4.0],
            seed: 930,
            budget: 200,
        };
        let text = r##"{ species = "pine", leaf = "#384b0c", trunk = 0.0, lobes = 1 }"##;
        let mesh = build_row("tree", row(text), &site).unwrap();
        assert_eq!(mesh.triangles.len(), 10, "one six-sided tier");
        let bark = bark();
        for c in mesh.corner_colours.iter().flatten() {
            assert!(c[2] <= c[1] / 2, "a bark colour: {c:?} (bark {bark:?})");
        }
    }

    #[test]
    fn a_misspelt_row_fails() {
        for bad in [
            r##"{ species = "oak", leaf = "#647718" }"##,
            r#"{ species = "round", leaf = "green" }"#,
            r##"{ species = "round", leaf = "#647718", leaves = 3 }"##,
        ] {
            assert!(check_row("tree", row(bad)).is_err(), "{bad}");
        }
    }
}
