//! Trees and plants by species: round, pine, poplar, clump, palm, scatter, row, corn, palm
//! path or agave.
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

mod agave;
mod corn;
mod palm_path;
mod row;

use core::f32::consts::{PI, TAU};

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, ball, prism, strip, taper_box, tube};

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
    /// Separate round crowns scattered over the box, no trunks.
    Scatter,
    /// Overlapping crowns in a line over a shared bare base.
    Row,
    /// A maize plant: a jointed stalk, arching leaves, ears and a tassel.
    Corn,
    /// A flat tile of grass crossed corner to corner by a sand path, palms on both sides.
    PalmPath,
    /// A rosette of stiff pointed leaves, with a flower stalk when the row names a bloom.
    Agave,
}

/// The diagonal a row of trees runs along.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Run {
    /// From the `-x -z` corner to the `+x +z` corner.
    Diagonal,
    /// From the `-x +z` corner to the `+x -z` corner.
    Antidiagonal,
}

/// What a tree row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TreeParams {
    /// The kind.
    pub species: Species,
    /// Crown balls, pine tiers, palm fronds, a row's main crowns, a corn plant's leaves (4 to 9),
    /// an agave's leaves or a palm path's palms; 0 takes the species' own. The budget may draw
    /// fewer.
    #[serde(default)]
    pub lobes: u8,
    /// The bare trunk's share of the height, under the crown; the species' own when absent. A
    /// `palm` or `palm_path` takes none.
    #[serde(default)]
    pub trunk: Option<f32>,
    /// The leaves' colour, `#rrggbb`; required by every species but `scatter`, which takes none.
    #[serde(default)]
    pub leaf: Option<Colour>,
    /// The bark's colour, `#rrggbb`.
    #[serde(default)]
    pub bark: Option<Colour>,
    /// A planter's colour, `#rrggbb`: the tree stands in a pot filling the box's lowest
    /// seventh at half its width.
    #[serde(default)]
    pub pot: Option<Colour>,
    /// The side a clipped hedge runs along; `scatter` only.
    #[serde(default)]
    pub hedge: Option<Side>,
    /// The diagonal a `row` runs along; the box's longer side when absent.
    #[serde(default)]
    pub run: Option<Run>,
    /// An `agave`'s flower colour, `#rrggbb`; no flower stalk when absent.
    #[serde(default)]
    pub bloom: Option<Colour>,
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
/// A hedge's depth, of the box across its side.
const HEDGE_DEEP: f32 = 0.06;
/// A hedge's height, of the box's.
const HEDGE_TALL: f32 = 0.45;
/// How far in from a hedge's side the crowns' region starts, of the box across that side.
const HEDGE_CLEAR: f32 = 0.12;

impl Species {
    /// The species' bare trunk share and lobe count when a row gives none.
    const fn defaults(self) -> (f32, u8) {
        match self {
            Self::Round => (0.3, 7),
            Self::Pine => (0.12, 4),
            Self::Poplar => (0.1, 4),
            Self::Clump => (0.0, 3),
            Self::Palm | Self::Scatter => (0.0, 8),
            Self::Row => (0.25, 7),
            Self::Corn => (0.0, 9),
            Self::PalmPath => (0.0, 6),
            Self::Agave => (0.0, 14),
        }
    }
}

impl Recipe for Tree {
    const NAME: &'static str = "tree";
    const FLOOR: u32 = 60;
    const FIT: FitMode = FitMode::Exact;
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
            leaf: p.leaf.unwrap_or(swatch::FOLIAGE),
            bark: p.bark.unwrap_or_else(bark),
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
            m.try_add_solid(&mut budget, solid, pot, Look::Flat);
        }
        match p.species {
            Species::Round => round(m, &mut budget, bounds, &t, bare, lobes),
            Species::Pine => pine(m, &mut budget, bounds, &t, bare, lobes),
            Species::Poplar => poplar(m, &mut budget, bounds, &t, bare, lobes),
            Species::Clump => clump(m, &mut budget, bounds, &t, lobes),
            Species::Palm => palm(m, &mut budget, bounds, &t, lobes),
            Species::Scatter => scatter(m, &mut budget, bounds, t.seed, lobes, p.hedge),
            Species::Row => row::build(m, &mut budget, bounds, &t, bare, lobes, p.run),
            Species::Corn => corn::build(m, &mut budget, bounds, &t, lobes),
            Species::PalmPath => palm_path::build(m, &mut budget, bounds, &t, lobes),
            Species::Agave => agave::build(m, &mut budget, bounds, &t, lobes, p.bloom),
        }
    }

    fn check(p: &TreeParams) -> Result<(), RecipeError> {
        if p.run.is_some() && p.species != Species::Row {
            return Err(RecipeError::invalid("a run is only for a row"));
        }
        if p.bloom.is_some() && p.species != Species::Agave {
            return Err(RecipeError::invalid("a bloom is only for an agave"));
        }
        let plant = matches!(
            p.species,
            Species::Row | Species::Corn | Species::PalmPath | Species::Agave
        );
        if plant && p.pot.is_some() {
            return Err(RecipeError::invalid("a plant takes no pot"));
        }
        if matches!(p.species, Species::Palm | Species::PalmPath) && p.trunk.is_some() {
            return Err(RecipeError::invalid(
                "a palm's fronds set its trunk's height",
            ));
        }
        let herb = matches!(p.species, Species::Corn | Species::Agave);
        if herb && (p.trunk.is_some() || p.bark.is_some()) {
            return Err(RecipeError::invalid("corn and agave take no trunk or bark"));
        }
        if p.species == Species::Scatter {
            if p.leaf.is_some() || p.bark.is_some() || p.trunk.is_some() || p.pot.is_some() {
                return Err(RecipeError::invalid(
                    "a scatter takes no leaf, bark, trunk or pot",
                ));
            }
        } else if p.leaf.is_none() {
            return Err(RecipeError::invalid("a tree needs a leaf colour"));
        } else if p.hedge.is_some() {
            return Err(RecipeError::invalid("a hedge is only for a scatter"));
        }
        Ok(())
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
    m.try_add_solid(budget, solid, t.bark(), look);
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

/// Spreads `cells` over the crown's box above `bare`: its sides and top, and its foot only when
/// `bare` is 0.
fn fill(cells: &mut [([f32; 3], [f32; 3])], bounds: Box3, bare: f32) {
    let (lo, hi) = (at(bounds, [0.0, bare, 0.0]), at(bounds, [1.0; 3]));
    for a in 0..3 {
        let mut from = cells.iter().map(|c| c.0[a]).fold(f32::INFINITY, f32::min);
        let to = cells
            .iter()
            .map(|c| c.1[a])
            .fold(f32::NEG_INFINITY, f32::max);
        if a == 1 && bare > 0.0 {
            from = lo[1];
        }
        if to - from <= 1e-6 {
            continue;
        }
        let k = (hi[a] - lo[a]) / (to - from);
        for c in cells.iter_mut() {
            c.0[a] = lo[a] + (c.0[a] - from) * k;
            c.1[a] = lo[a] + (c.1[a] - from) * k;
        }
    }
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
        m.try_add_solid(b, solid, t.leaf(piece), Look::Canopy(canopy));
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
    fill(&mut cells, bounds, bare);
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
        m.try_add_solid(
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
    fill(&mut cells, bounds, bare);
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
    fill(&mut cells, bounds, 0.0);
    balls(m, b, t, &cells, canopy, 0);
}

fn palm(m: &mut Model, b: &mut Budget, bounds: Box3, t: &Tones, fronds: u8) {
    let [w, h, l] = bounds.size();
    let mut shape = Rng::new(t.seed, "shape");
    let sides: u32 = if b.left() >= 400 { 6 } else { 4 };
    let segments: u32 = if b.left() >= 150 { 3 } else { 2 };
    let trunk_cost = segments * sides * 2 + sides - 2;
    // A frond is two strip segments seen from both sides.
    let frond_cost = 6;
    let lean = [shape.range(-0.12, 0.12) * w, shape.range(-0.12, 0.12) * l];
    let left = Budget(b.left().saturating_sub(if b.left() >= trunk_cost {
        trunk_cost
    } else {
        0
    }));
    let n = afford(left, frond_cost, fronds);
    let spin = shape.range(0.0, TAU / n as f32);
    let mut tips: Vec<[f32; 2]> = (0..n)
        .map(|k| {
            let (s, c) = (spin + TAU * k as f32 / n as f32).sin_cos();
            let reach = shape.range(0.85, 1.0);
            [c * w / 2.0 * reach, s * l / 2.0 * reach]
        })
        .collect();
    // Tips on each side of the trunk top spread out until the farthest meets that side.
    for (i, half) in [w / 2.0, l / 2.0].into_iter().enumerate() {
        let from = lean[i];
        let lo = tips.iter().map(|t| t[i]).fold(0.0, f32::min);
        let hi = tips.iter().map(|t| t[i]).fold(0.0, f32::max);
        for t in &mut tips {
            let k = if t[i] > from {
                (half - from) / (hi - from)
            } else {
                (half + from) / (from - lo)
            };
            t[i] = from + (t[i] - from) * k;
        }
    }
    // A frond's middle is its highest point: the tallest one meets the box's top.
    let span = |t: [f32; 2]| (t[0] - lean[0]).hypot(t[1] - lean[1]);
    let rise = 0.15 * 0.45 * tips.iter().map(|t| span(*t)).fold(0.0, f32::max);
    let bare = (1.0 - rise / h).max(0.0);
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
        m.try_add_solid(
            b,
            tube(&rings, sides as usize, PI / sides as f32),
            t.bark(),
            look,
        );
    }
    let canopy = Canopy::new(top, [w / 2.0, (h * 0.35).max(1e-3), l / 2.0]);
    for (k, far) in tips.into_iter().enumerate() {
        if b.left() < frond_cost {
            break;
        }
        let a = spin + TAU * k as f32 / n as f32;
        let (s, c) = a.sin_cos();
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
        m.try_add_solid(
            b,
            leaf,
            t.leaf(u32::try_from(k).unwrap_or(0)),
            Look::FlatShaded(canopy),
        );
    }
}

/// A hedge along the whole of `side`.
fn hedge_row(m: &mut Model, b: &mut Budget, bounds: Box3, side: Side) {
    let far = 1.0 - HEDGE_DEEP;
    // The top pulls in on both long sides, by this share of the depth.
    let pull = 0.2;
    let (lo, hi, insets) = match side {
        Side::N => ([0.0, far], [1.0, 1.0], [0.0, 0.0, pull, pull]),
        Side::S => ([0.0, 0.0], [1.0, HEDGE_DEEP], [0.0, 0.0, pull, pull]),
        Side::E => ([far, 0.0], [1.0, 1.0], [pull, pull, 0.0, 0.0]),
        Side::W => ([0.0, 0.0], [HEDGE_DEEP, 1.0], [pull, pull, 0.0, 0.0]),
    };
    let solid = taper_box(insets, true).fit(
        at(bounds, [lo[0], 0.0, lo[1]]),
        at(bounds, [hi[0], HEDGE_TALL, hi[1]]),
    );
    m.try_add_solid(b, solid, swatch::FOLIAGE, Look::Flat);
}

/// The box less the strip kept clear beside a hedge on `side`.
fn beside(bounds: Box3, side: Option<Side>) -> Box3 {
    let (mut lo, mut hi) = (bounds.min(), bounds.max());
    let [w, _, d] = bounds.size();
    match side {
        Some(Side::N) => hi[2] -= HEDGE_CLEAR * d,
        Some(Side::S) => lo[2] += HEDGE_CLEAR * d,
        Some(Side::E) => hi[0] -= HEDGE_CLEAR * w,
        Some(Side::W) => lo[0] += HEDGE_CLEAR * w,
        None => {}
    }
    Box3::try_new(lo, hi).unwrap_or(bounds)
}

/// `count` round crowns standing on `region`'s floor and inside it, none wider than `widest`,
/// each as its least and greatest corner, metres.
fn crown_cells(region: Box3, widest: f32, seed: u32, count: usize) -> Vec<([f32; 3], [f32; 3])> {
    let [w, h, d] = region.size();
    let [x0, y0, z0] = region.min();
    let first = h.min(widest).min(w).min(d);
    let mut sizes = Rng::new(seed, "size");
    let mut darts = Rng::new(seed, "dart");
    // Each crown's (x, z) from the region's least corner, and its radius.
    let mut placed: Vec<([f32; 2], f32)> = Vec::with_capacity(count);
    for k in 0..count {
        let share = if k == 0 { 1.0 } else { sizes.range(0.75, 1.0) };
        let r = first * share / 2.0;
        let mut spot = [r, r];
        for _ in 0..40 {
            spot = [darts.range(r, w - r), darts.range(r, d - r)];
            let clear = placed
                .iter()
                .all(|&(c, other)| (spot[0] - c[0]).hypot(spot[1] - c[1]) >= 1.15 * (r + other));
            if clear {
                break;
            }
        }
        placed.push((spot, r));
    }
    let xs = spread(&placed, 0, w);
    let zs = spread(&placed, 1, d);
    placed
        .iter()
        .zip(xs.into_iter().zip(zs))
        .map(|(&(_, r), (x, z))| {
            (
                [x0 + x - r, y0, z0 + z - r],
                [x0 + x + r, y0 + 2.0 * r, z0 + z + r],
            )
        })
        .collect()
}

/// The centres along `axis` spread so the outermost crowns touch both ends of `side`, each
/// crown kept inside; a single or coinciding centre takes the middle.
fn spread(placed: &[([f32; 2], f32)], axis: usize, side: f32) -> Vec<f32> {
    let by = |a: &&([f32; 2], f32), b: &&([f32; 2], f32)| a.0[axis].total_cmp(&b.0[axis]);
    let ends = placed.iter().min_by(by).zip(placed.iter().max_by(by));
    placed
        .iter()
        .map(|&(c, r)| match ends {
            Some((&(from, first), &(to, last))) if to[axis] - from[axis] > 1e-4 => {
                let scale = (side - last - first) / (to[axis] - from[axis]);
                (first + (c[axis] - from[axis]) * scale).clamp(r, (side - r).max(r))
            }
            _ => side / 2.0,
        })
        .collect()
}

fn scatter(m: &mut Model, b: &mut Budget, bounds: Box3, seed: u32, lobes: u8, hedge: Option<Side>) {
    if let Some(side) = hedge {
        hedge_row(m, b, bounds, side);
    }
    let [w, _, d] = bounds.size();
    let n = afford(*b, BallTier::Ring.tris(), lobes);
    let cells = crown_cells(beside(bounds, hedge), 0.9 * w.min(d), seed, n);
    let volumes: Vec<f32> = cells
        .iter()
        .map(|(lo, hi)| (hi[0] - lo[0]).powi(3))
        .collect();
    let tiers = ball_detail(&volumes, b.left());
    let mut yaws = Rng::new(seed, "yaw");
    let mut shades = Rng::new(seed, "shade");
    let leaves = [swatch::FOLIAGE_OLIVE, swatch::FOLIAGE, swatch::FOLIAGE_DARK];
    for (&(lo, hi), tier) in cells.iter().zip(tiers) {
        let tier = tier.min(BallTier::Ico);
        let solid = ball(tier).yaw(yaws.range(0.0, TAU)).fit(lo, hi);
        let middle = [0, 1, 2].map(|a| f32::midpoint(lo[a], hi[a]));
        let radii = [0, 1, 2].map(|a| ((hi[a] - lo[a]) / 2.0).max(1e-3));
        let leaf = leaves[shades.next_u32() as usize % leaves.len()];
        m.try_add_solid(b, solid, leaf, Look::Canopy(Canopy::new(middle, radii)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::build_row;
    use crate::testing::{
        CheckOpts, assert_authored_fills, check_recipe, recipe_case, row_mesh, toml_row,
    };

    const ROWS: [&str; 10] = [
        r##"{ species = "round", leaf = "#647718" }"##,
        r##"{ species = "pine", leaf = "#546814", lobes = 5 }"##,
        r##"{ species = "poplar", leaf = "#607014" }"##,
        r##"{ species = "clump", leaf = "#4b6014", lobes = 4 }"##,
        r##"{ species = "palm", leaf = "#607014", bark = "#8a7a5a", pot = "#8a7a5a" }"##,
        r##"{ species = "pine", leaf = "#546814", trunk = 0.0, lobes = 1 }"##,
        r#"{ species = "scatter", lobes = 9 }"#,
        r##"{ species = "row", leaf = "#647718", run = "diagonal" }"##,
        r##"{ species = "corn", leaf = "#607014" }"##,
        r##"{ species = "palm_path", leaf = "#4c6a1e", bark = "#8a7a5a" }"##,
    ];

    /// The lobed crowns reach their box's sides and top whatever the seed places.
    #[test]
    fn a_lobed_crown_reaches_its_box() {
        let size = [6.0, 9.0, 4.0];
        for row in [ROWS[0], ROWS[2], ROWS[3]] {
            for seed in [0, 7, 542, 1900] {
                let site = Site {
                    size,
                    seed,
                    budget: 2000,
                };
                let mesh = build_row("tree", toml_row(row), &site).unwrap();
                let (lo, hi) = mesh.triangles.iter().flat_map(|(tri, _)| tri).fold(
                    ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]),
                    |(lo, hi), p| {
                        (
                            [0, 1, 2].map(|a| lo[a].min(p[a])),
                            [0, 1, 2].map(|a| hi[a].max(p[a])),
                        )
                    },
                );
                for a in 0..3 {
                    assert!(
                        (hi[a] - lo[a] - size[a]).abs() < 0.01 * size[a],
                        "{row} seed {seed}: axis {a} spans {} of {}",
                        hi[a] - lo[a],
                        size[a]
                    );
                }
            }
        }
    }

    /// The species redrawn for #3463 need no stretch to fill their rows' boxes.
    #[test]
    fn redrawn_species_are_drawn_at_the_size_of_their_boxes() {
        let agave = r##"{ species = "agave", leaf = "#55762c" }"##;
        let bloom = r##"{ species = "agave", leaf = "#55762c", bloom = "#fed963" }"##;
        for (row, size) in [
            (agave, [0.54, 0.81, 0.54]),
            (bloom, [0.14, 0.2, 0.14]),
            (ROWS[8], [0.24, 0.74, 0.24]),
            (ROWS[9], [10.87, 3.06, 10.87]),
            (r#"{ species = "row" }"#, [9.3, 4.9, 5.4]),
            (r#"{ species = "row" }"#, [9.15, 4.68, 5.42]),
            (r#"{ species = "row" }"#, [2.92, 4.97, 16.0]),
            (ROWS[7], [10.8, 4.7, 10.9]),
        ] {
            assert_authored_fills::<Tree>(row, size);
        }
    }

    /// Over species, sizes, seeds and budgets from the floor up: the mesh fills its box on the
    /// floor, holds at most the budget, has aligned corner data and builds the same twice.
    #[test]
    fn every_species_fills_its_box_within_budget() {
        let cases = [
            recipe_case("round", ROWS[0]),
            recipe_case("pine", ROWS[1]),
            recipe_case("poplar", ROWS[2]),
            recipe_case("clump", ROWS[3]),
            recipe_case("palm", ROWS[4]),
            recipe_case("bare-less pine", ROWS[5]),
            recipe_case("scatter", ROWS[6]),
            recipe_case("row", ROWS[7]),
            recipe_case("corn", ROWS[8]),
            recipe_case("palm path", ROWS[9]),
            recipe_case(
                "hedge n",
                r#"{ species = "scatter", lobes = 3, hedge = "n" }"#,
            ),
            recipe_case(
                "hedge s",
                r#"{ species = "scatter", lobes = 3, hedge = "s" }"#,
            ),
            recipe_case(
                "hedge e",
                r#"{ species = "scatter", lobes = 27, hedge = "e" }"#,
            ),
            recipe_case("hedge w", r#"{ species = "scatter", hedge = "w" }"#),
            recipe_case("agave", r##"{ species = "agave", leaf = "#5f7d5a" }"##),
            recipe_case(
                "agave bloom",
                r##"{ species = "agave", leaf = "#5f7d5a", bloom = "#c98a3a" }"##,
            ),
        ];
        check_recipe::<Tree>(
            &cases,
            &[
                (2, 1399),
                (4, 0),
                (10, 2000),
                (12, 933),
                (20, 1),
                (26, 0),
                (42, 0),
                (54, 0),
                (60, 1),
                (100, 1),
                (200, 1),
                (2500, 1),
            ],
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
            let p: TreeParams = toml_row(text).try_into().unwrap();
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
        let mesh = build_row("tree", toml_row(ROWS[0]), &site).unwrap();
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
        let mesh = build_row("tree", toml_row(text), &site).unwrap();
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
            r##"{ species = "corn", leaf = "#647718", trunk = 0.2 }"##,
            r##"{ species = "round", leaf = "#647718", run = "diagonal" }"##,
            r##"{ species = "round", leaf = "#647718", bloom = "#c98a3a" }"##,
            r##"{ species = "corn", leaf = "#647718", bloom = "#c98a3a" }"##,
            r##"{ species = "pine", leaf = "#647718", bloom = "#c98a3a" }"##,
        ] {
            assert!(check_row("tree", toml_row(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_bloom_is_only_for_an_agave() {
        for species in [
            "round",
            "pine",
            "poplar",
            "clump",
            "palm",
            "scatter",
            "row",
            "corn",
            "palm_path",
        ] {
            let bad =
                format!(r##"{{ species = "{species}", leaf = "#647718", bloom = "#c98a3a" }}"##);
            assert!(check_row("tree", toml_row(&bad)).is_err(), "{bad}");
        }
        check_row(
            "tree",
            toml_row(r##"{ species = "agave", leaf = "#647718", bloom = "#c98a3a" }"##),
        )
        .unwrap();
    }

    /// The corners' least and greatest of each connected piece of the built, finished mesh,
    /// and its triangle count.
    fn pieces(text: &str, size: [f32; 3], seed: u32, budget: u32) -> Vec<Piece> {
        let mesh = row_mesh::<Tree>(text, size, seed, budget);
        let mut found: Vec<Joined> = Vec::new();
        for (tri, _) in &mesh.triangles {
            let mut keys: Vec<[u32; 3]> = tri.iter().map(|p| p.map(f32::to_bits)).collect();
            let mut tris = vec![*tri];
            let mut k = 0;
            while k < found.len() {
                if found[k].0.iter().any(|v| keys.contains(v)) {
                    let (other, more) = found.swap_remove(k);
                    keys.extend(other);
                    tris.extend(more);
                } else {
                    k += 1;
                }
            }
            found.push((keys, tris));
        }
        found
            .into_iter()
            .map(|(_, tris)| {
                let (lo, hi) = crate::solid::bounds(tris.iter().flatten().copied());
                Piece {
                    lo,
                    hi,
                    tris: tris.len(),
                }
            })
            .collect()
    }

    /// A piece's corner bits and triangles, while joining.
    type Joined = (Vec<[u32; 3]>, Vec<[[f32; 3]; 3]>);

    struct Piece {
        lo: [f32; 3],
        hi: [f32; 3],
        tris: usize,
    }

    const BOXES: [[f32; 3]; 3] = [[30.0, 6.0, 30.0], [28.5, 5.0, 12.5], [21.0, 6.0, 29.5]];

    #[test]
    fn a_scatter_draws_its_count() {
        for (text, budget, count) in [
            (r#"{ species = "scatter", lobes = 9 }"#, 200, 9),
            (r#"{ species = "scatter", lobes = 27 }"#, 540, 27),
        ] {
            for size in BOXES {
                assert_eq!(
                    pieces(text, size, 5, budget).len(),
                    count,
                    "{text} {size:?}"
                );
            }
        }
    }

    #[test]
    fn scattered_crowns_stay_round() {
        for size in BOXES {
            for seed in [0, 7, 542] {
                for p in pieces(r#"{ species = "scatter", lobes = 27 }"#, size, seed, 540) {
                    let [w, h, d] = [0, 1, 2].map(|a| p.hi[a] - p.lo[a]);
                    for across in [w, d] {
                        assert!(
                            (0.8..=1.25).contains(&(h / across)),
                            "{size:?} seed {seed}: {w} x {h} x {d}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_scatter_crown_is_never_finer_than_ico() {
        for p in pieces(r#"{ species = "scatter", lobes = 9 }"#, BOXES[0], 5, 2000) {
            assert!(p.tris <= 20, "{} triangles", p.tris);
        }
    }

    #[test]
    fn a_scatter_row_takes_no_leaf_and_a_tree_row_needs_one() {
        for bad in [
            r##"{ species = "scatter", leaf = "#647718" }"##,
            r##"{ species = "scatter", bark = "#647718" }"##,
            r#"{ species = "scatter", trunk = 0.2 }"#,
            r##"{ species = "scatter", pot = "#647718" }"##,
            r##"{ species = "round", leaf = "#647718", hedge = "s" }"##,
            r#"{ species = "round" }"#,
            r#"{ species = "palm" }"#,
        ] {
            assert!(check_row("tree", toml_row(bad)).is_err(), "{bad}");
        }
        check_row("tree", toml_row(r#"{ species = "scatter" }"#)).unwrap();
    }

    #[test]
    fn a_hedge_runs_the_whole_of_its_side() {
        // Each side's name, the axis it runs along and whether it stands at that box's high end.
        for (side, along, high) in [
            ("n", 0, true),
            ("s", 0, false),
            ("e", 2, true),
            ("w", 2, false),
        ] {
            let text = format!(r#"{{ species = "scatter", lobes = 9, hedge = "{side}" }}"#);
            let across = 2 - along;
            for size in BOXES {
                for seed in [0, 7, 542] {
                    let mut found = pieces(&text, size, seed, 540);
                    let k = found.iter().position(|p| p.tris == 12).unwrap();
                    let hedge = found.swap_remove(k);
                    let what = format!("{side} {size:?} seed {seed}");
                    assert!(
                        (hedge.hi[along] - hedge.lo[along] - size[along]).abs() < 1e-3,
                        "{what}: end to end"
                    );
                    let edge = if high { hedge.hi } else { hedge.lo }[across];
                    assert!(
                        (edge.abs() - size[across] / 2.0).abs() < 1e-3,
                        "{what}: on its side"
                    );
                    assert!(hedge.hi[1] < size[1] / 2.0, "{what}: low");
                    assert_eq!(found.len(), 9, "{what}: crowns");
                    for crown in found {
                        let clear = if high {
                            crown.hi[across] < hedge.lo[across]
                        } else {
                            crown.lo[across] > hedge.hi[across]
                        };
                        assert!(clear, "{what}: a crown touches the hedge");
                    }
                }
            }
        }
    }
}
