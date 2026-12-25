//! The Stonehenge recipe (#2769): rough sarsen stones as a standing stone, a trilithon, a run
//! of uprights under lintels, a far stretch of the ring, fallen stones, or a pointed pair.
//!
//! The groups are authored on the top view with north up: `+z` is north and `-x` is east.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{SideShading, facet, unit};

/// The stonehenge recipe.
#[derive(Clone, Copy, Debug)]
pub struct Stonehenge;

/// Weathered sarsen, lit to shaded, for the standing stones. No swatch role is a warm grey
/// stone (`ROCK` is blue); these sit just above the chroma (0.025) under which a grey draws
/// blue on the island, so they take the palette's warm stone grey.
const STONE: [Colour; 3] = [
    Colour::hex(0x007d_6a64),
    Colour::hex(0x77_63_61),
    Colour::hex(0x6f_5d_56),
];
/// The darker sarsen of the lintels.
const CAP: [Colour; 3] = [
    Colour::hex(0x78_64_62),
    Colour::hex(0x70_63_56),
    Colour::hex(0x6a_57_53),
];

/// The share of the box height a lintel takes.
const LINTEL: f32 = 0.17;

/// What a stonehenge row draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// One standing stone.
    Upright,
    /// Two uprights under one lintel.
    Trilithon,
    /// Three unlike uprights under a thick and a thin lintel, bending south at the east end,
    /// and a slant-topped lone stone off the west end; [`Layout::Straight`] is a straight run with no lone stone.
    LintelRun,
    /// A stretch of the ring seen from afar, picked by [`Layout`].
    Arc,
    /// Two or three fallen stones, picked by `lie` and [`Feature::Standing`].
    Fallen,
    /// A sharp-pointed stone at each end of the box, with open ground between.
    Pointed,
}

/// An upright's form.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// One thick slab running as `lie` says.
    Slab,
    /// Narrowing to a blunt top that sits south-east of the foot's middle.
    Tapered,
}

/// Which group a row draws when its other words do not tell.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// An arc bowing east, running north to south.
    BowEast,
    /// An arc bowing north, running west to east.
    BowNorth,
    /// Broken stones along the south side.
    BrokenSouth,
    /// A standing pair at each end, fallen stones between.
    Flanks,
    /// A north to south string, mostly fallen.
    Fallen,
    /// A straight lintel run.
    Straight,
}

/// An extra piece a row adds.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// One of the fallen group's stones still stands.
    Standing,
}

/// The way a stone or group runs on the top view.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Lie {
    /// West to east.
    X,
    /// North to south.
    Z,
    /// Corner to corner, north-west to south-east.
    NwSe,
    /// Corner to corner, south-west to north-east.
    SwNe,
}

/// What a stonehenge row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which group of stones it is.
    pub kind: Kind,
    /// The way it runs; a tapered upright, an arc and a standing group with no run have none.
    #[serde(default)]
    pub lie: Option<Lie>,
    /// An upright's form; [`Style::Slab`] if unsaid.
    #[serde(default)]
    pub style: Option<Style>,
    /// An arc's stretch, or a straight lintel run.
    #[serde(default)]
    pub layout: Option<Layout>,
    /// A fallen group's extras.
    #[serde(default)]
    pub features: Vec<Feature>,
    /// The sides of each pointed stone, 3 to 8.
    #[serde(default)]
    pub sides: Option<u8>,
}

impl Recipe for Stonehenge {
    const NAME: &'static str = "stonehenge";
    const FLOOR: u32 = 88;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let [w, h, l] = site.size;
        let mut budget = site.budget();
        // An arc drops its lintels before it draws nothing.
        for (rough, capped) in [(true, true), (false, true), (false, false)] {
            let draw = |plan: Plan| match p.kind {
                Kind::Upright => match p.style {
                    Some(Style::Tapered) => tapered(site, plan, h, rough),
                    _ => slab(p.lie.unwrap_or(Lie::Z), site, plan, h, rough),
                },
                Kind::Trilithon => trilithon(p.lie.unwrap_or(Lie::X), site, plan, h, rough),
                Kind::LintelRun if p.layout == Some(Layout::Straight) => {
                    straight_run(site, plan, h, rough)
                }
                Kind::LintelRun => lintel_run(site, plan, h, rough),
                Kind::Arc => arc(
                    p.layout.unwrap_or(Layout::BowEast),
                    site,
                    plan,
                    h,
                    rough,
                    capped,
                ),
                Kind::Fallen => fallen(p, site, plan, h, rough),
                Kind::Pointed => pointed(p.sides.unwrap_or(5), site, plan, h, rough),
            };
            let stones = fill(draw, w, l);
            if m.try_add(&mut budget, stones) {
                return;
            }
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let standing = !p.features.is_empty();
        let lie_ok = match p.kind {
            Kind::Upright if p.style == Some(Style::Tapered) => p.lie.is_none(),
            Kind::Upright => matches!(p.lie, Some(Lie::Z | Lie::NwSe | Lie::SwNe)),
            Kind::Trilithon => p.lie.is_some(),
            Kind::LintelRun | Kind::Pointed => p.lie == Some(Lie::X),
            Kind::Arc => p.lie.is_none(),
            Kind::Fallen => matches!(
                (p.lie, standing),
                (Some(Lie::NwSe), _) | (Some(Lie::X | Lie::SwNe), false) | (None, true)
            ),
        };
        if !lie_ok {
            return Err(RecipeError::invalid(
                "a slab lies z, nw_se or sw_ne; a tapered upright and an arc take no lie; a \
                 trilithon needs one; a lintel_run and pointed lie x; fallen lies nw_se, x, \
                 sw_ne, or none with standing",
            ));
        }
        if p.style.is_some() && p.kind != Kind::Upright {
            return Err(RecipeError::invalid("style goes with upright only"));
        }
        let layout_ok = match p.kind {
            Kind::Arc => p.layout.is_some_and(|l| l != Layout::Straight),
            Kind::LintelRun => matches!(p.layout, None | Some(Layout::Straight)),
            _ => p.layout.is_none(),
        };
        if !layout_ok {
            return Err(RecipeError::invalid(
                "an arc names its layout; a lintel_run may say straight; nothing else has one",
            ));
        }
        if standing && p.kind != Kind::Fallen {
            return Err(RecipeError::invalid("standing goes with fallen only"));
        }
        if p.sides.is_some() != (p.kind == Kind::Pointed)
            || p.sides.is_some_and(|n| !(3..=8).contains(&n))
        {
            return Err(RecipeError::invalid(
                "sides, 3 to 8, goes with pointed only",
            ));
        }
        Ok(())
    }
}

/// Draws `draw` on a plan grown and shifted until its outer stones meet the sides of a `w` by
/// `l` box, centred on it. A stone keeps its thickness, so only the gaps between stones grow.
fn fill(draw: impl Fn(Plan) -> Model, w: f32, l: f32) -> Model {
    let mut plan = Plan {
        w,
        l,
        grow: [1.0; 2],
        shift: [0.0; 2],
    };
    let mut stones = draw(plan);
    // Two passes bring every row within the size rule.
    for _ in 0..2 {
        let Some(b) = stones.bounds() else { break };
        let [x0, _, z0] = b.min();
        let [x1, _, z1] = b.max();
        let axes = plan.grow.iter_mut().zip(plan.shift.iter_mut());
        for ((grow, shift), (lo, hi, side)) in axes.zip([(x0, x1, w), (z0, z1, l)]) {
            let laid = side * *grow;
            let k = ((laid + side - (hi - lo)) / laid).max(0.5);
            *grow *= k;
            *shift = (*shift - f32::midpoint(lo, hi)) * k;
        }
        stones = draw(plan);
    }
    stones
}

/// The box's top view: `u` runs 0 to 1 from west to east, `v` from north to south.
#[derive(Clone, Copy, Debug)]
struct Plan {
    w: f32,
    l: f32,
    /// How far each of `x` and `z` is spread about the middle, and then moved.
    grow: [f32; 2],
    shift: [f32; 2],
}

impl Plan {
    /// The `[x, z]` metres of `(u, v)`.
    fn at(self, u: f32, v: f32) -> [f32; 2] {
        [
            (0.5 - u) * self.w * self.grow[0] + self.shift[0],
            (0.5 - v) * self.l * self.grow[1] + self.shift[1],
        ]
    }
}

/// How a free or load-bearing stone narrows and ends.
#[derive(Clone, Copy, Debug)]
struct Taper {
    /// The top's size as a share of the foot's.
    top: f32,
    /// The point the top shrinks about, `[x, z]`.
    about: [f32; 2],
    /// How far the top leans, `[x, z]` metres.
    lean: [f32; 2],
    /// Whether the top is dead level, to carry a lintel.
    level: bool,
}

fn mean(points: &[[f32; 2]]) -> [f32; 2] {
    let n = points.len().max(1) as f32;
    let sum = points
        .iter()
        .fold([0.0; 2], |a, p| [a[0] + p[0], a[1] + p[1]]);
    [sum[0] / n, sum[1] / n]
}

fn mix2(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// `outline` with each corner cut into two points at uneven depths.
fn weathered(outline: &[[f32; 2]], rng: &mut Rng) -> Vec<[f32; 2]> {
    let n = outline.len();
    outline
        .iter()
        .enumerate()
        .flat_map(|(k, &c)| {
            let prev = outline.get((k + n - 1) % n).copied().unwrap_or(c);
            let next = outline.get((k + 1) % n).copied().unwrap_or(c);
            [
                mix2(c, prev, rng.range(0.05, 0.26)),
                mix2(c, next, rng.range(0.05, 0.26)),
            ]
        })
        .collect()
}

/// A stone standing on `outline`, `height` tall: rough ones have a lumpy waist, so their sides
/// break into uneven facets.
fn stone(outline: &[[f32; 2]], height: f32, taper: Taper, rng: &mut Rng, rough: bool) -> Solid {
    let waist = rng.range(0.36, 0.68);
    let heights: &[f32] = if rough {
        &[0.0, waist, 1.0]
    } else {
        &[0.0, 1.0]
    };
    let rings: Vec<Vec<[f32; 3]>> = heights
        .iter()
        .map(|&t| {
            let scale = 1.0 + (taper.top - 1.0) * t;
            let ring: Vec<[f32; 2]> = outline
                .iter()
                .map(|&p| {
                    let p = mix2(taper.about, p, scale);
                    [p[0] + taper.lean[0] * t, p[1] + taper.lean[1] * t]
                })
                .collect();
            let centre = mean(&ring);
            ring.iter()
                .map(|&p| {
                    let pull = if t > 0.0 && t < 1.0 {
                        rng.range(-0.03, 0.17)
                    } else {
                        0.0
                    };
                    let p = mix2(p, centre, pull);
                    // A top shrunk to nothing stays one point.
                    let dip = if t >= 1.0 && !taper.level && taper.top > 0.0 {
                        rng.range(0.0, 0.09)
                    } else {
                        0.0
                    };
                    [p[0], height * (t - dip), p[1]]
                })
                .collect()
        })
        .collect();
    Solid::loft(&rings, Caps::End, SideShading::Faceted).unwrap_or_default()
}

/// A lintel from `y0` to `y1` through `stations`, each the plan points of its two long edges;
/// its underside is level.
fn lintel(stations: &[[[f32; 2]; 2]], y0: f32, y1: f32, rng: &mut Rng, rough: bool) -> Solid {
    let last = stations.len().saturating_sub(1);
    let rings: Vec<Vec<[f32; 3]>> = stations
        .iter()
        .enumerate()
        .map(|(k, &[a, b])| {
            let inner = k > 0 && k < last;
            let top = if inner {
                y1 - (y1 - y0) * rng.range(0.0, 0.16)
            } else {
                y1 - (y1 - y0) * rng.range(0.0, 0.08)
            };
            let shoulder = y0 + (top - y0) * rng.range(0.55, 0.72);
            let point = |p: [f32; 2], y: f32| [p[0], y, p[1]];
            if rough {
                vec![
                    point(a, y0),
                    point(b, y0),
                    point(b, shoulder),
                    point(mix2(b, a, 0.18), top),
                    point(mix2(a, b, 0.14), top),
                    point(a, shoulder),
                ]
            } else {
                vec![
                    point(a, y0),
                    point(b, y0),
                    point(mix2(b, a, 0.08), top),
                    point(mix2(a, b, 0.08), top),
                ]
            }
        })
        .collect();
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default()
}

/// Adds `solid` facet by facet, each in the tone its way of facing takes, some a tone off, so
/// the stone reads as uneven on an unlit view too.
fn weather(m: &mut Model, solid: &Solid, tones: [Colour; 3], rng: &mut Rng) {
    let mut faces: [Vec<_>; 3] = Default::default();
    for &face in &solid.faces {
        let n = unit(facet(solid.corners(face)));
        // Lit from above and the south-west.
        let lit = n[0].mul_add(0.8, n[2] * -0.6);
        let mut tone = if n[1] > 0.7 || lit > 0.35 {
            0
        } else if lit > -0.55 {
            1
        } else {
            2
        };
        if rng.chance(0.25) {
            tone = if tone == 2 { 1 } else { tone + 1 };
        }
        if let Some(list) = faces.get_mut(tone) {
            list.push(face);
        }
    }
    for (faces, colour) in faces.into_iter().zip(tones) {
        if !faces.is_empty() {
            let verts = solid.verts.clone();
            m.add(Solid { verts, faces }, colour, Look::Flat);
        }
    }
}

/// A stone of `outline`, `height` tall, its top `top` of its foot, seeded by `name`.
fn block(
    site: &Site,
    name: &str,
    outline: &[[f32; 2]],
    height: f32,
    top: f32,
    rough: bool,
) -> Model {
    let mut rng = site.rng(name);
    let taper = Taper {
        top: top + rng.range(-0.04, 0.04),
        about: mean(outline),
        lean: [0.0; 2],
        level: false,
    };
    let outline = if rough {
        weathered(outline, &mut rng)
    } else {
        outline.to_vec()
    };
    let solid = stone(&outline, height, taper, &mut rng, rough);
    let mut m = Model::new();
    weather(&mut m, &solid, STONE, &mut rng);
    m
}

/// One thick slab. A box much longer than wide takes a steep `nw_se`.
fn slab(lie: Lie, site: &Site, plan: Plan, h: f32, rough: bool) -> Model {
    let steep = plan.l > 1.3 * plan.w;
    let shares: &[[f32; 2]] = match lie {
        Lie::NwSe if steep => &[[0.0, 0.07], [0.55, 0.0], [1.0, 0.93], [0.45, 1.0]],
        Lie::NwSe => &[[0.0, 0.36], [0.38, 0.0], [1.0, 0.80], [0.62, 1.0]],
        Lie::SwNe => &[
            [0.0, 0.30],
            [0.80, 0.0],
            [1.0, 0.06],
            [1.0, 0.62],
            [0.20, 0.95],
            [0.0, 1.0],
        ],
        // North to south, wider at the south end.
        Lie::X | Lie::Z => &[[0.16, 0.0], [0.68, 0.02], [1.0, 1.0], [0.04, 0.97]],
    };
    let outline: Vec<_> = shares.iter().map(|&[u, v]| plan.at(u, v)).collect();
    let top = if steep { 0.78 } else { 0.90 };
    block(site, "slab", &outline, h, top, rough)
}

/// A fallen stone: its top view as box shares, its height as a box share and its top as a
/// share of its foot.
type Lying = (&'static [[f32; 2]], f32, f32);

fn fallen(p: &Params, site: &Site, plan: Plan, h: f32, rough: bool) -> Model {
    let stones: &[Lying] = match (p.lie, p.features.contains(&Feature::Standing)) {
        // A long slab north-west to south-east, a small square stone to its south-west.
        (Some(Lie::NwSe), false) => &[
            (
                &[
                    [0.0, 0.09],
                    [0.22, 0.0],
                    [1.0, 0.44],
                    [0.80, 0.57],
                    [0.36, 0.36],
                ],
                1.0,
                0.88,
            ),
            (
                &[[0.0, 0.87], [0.22, 0.74], [0.44, 0.87], [0.22, 1.0]],
                0.6,
                0.80,
            ),
        ],
        // A standing stone north-west, a long slab east, a low slab south-west.
        (Some(Lie::NwSe), true) => &[
            (
                &[[0.0, 0.24], [0.23, 0.0], [0.46, 0.24], [0.23, 0.49]],
                1.0,
                0.80,
            ),
            (
                &[
                    [0.62, 0.40],
                    [0.76, 0.20],
                    [1.0, 0.20],
                    [1.0, 0.74],
                    [0.80, 0.85],
                    [0.62, 0.83],
                ],
                0.34,
                0.86,
            ),
            (
                &[[0.10, 0.73], [0.38, 0.70], [0.50, 1.0], [0.22, 1.0]],
                0.24,
                0.80,
            ),
        ],
        // A long slab north-east, a small upright lump south-west.
        (Some(Lie::X), _) => &[
            (
                &[
                    [0.59, 0.02],
                    [0.95, 0.0],
                    [1.0, 0.11],
                    [0.97, 0.21],
                    [0.60, 0.19],
                ],
                0.6,
                0.84,
            ),
            (
                &[[0.0, 0.79], [0.09, 0.78], [0.11, 1.0], [0.01, 0.99]],
                1.0,
                0.55,
            ),
        ],
        // Two slabs, one north-east and one south-west.
        (Some(Lie::SwNe), _) => &[
            (
                &[
                    [0.33, 0.46],
                    [0.76, 0.0],
                    [1.0, 0.09],
                    [0.98, 0.40],
                    [0.86, 0.54],
                    [0.50, 0.61],
                ],
                1.0,
                0.88,
            ),
            (
                &[
                    [0.0, 0.85],
                    [0.23, 0.60],
                    [0.46, 0.68],
                    [0.55, 0.88],
                    [0.43, 1.0],
                ],
                0.85,
                0.84,
            ),
        ],
        // A small stone west, a big low block north-east, a standing stone south.
        _ => &[
            (
                &[
                    [0.0, 0.20],
                    [0.15, 0.12],
                    [0.30, 0.16],
                    [0.29, 0.25],
                    [0.15, 0.28],
                ],
                0.25,
                0.80,
            ),
            (
                &[
                    [0.46, 0.14],
                    [0.62, 0.0],
                    [0.93, 0.0],
                    [1.0, 0.19],
                    [0.93, 0.36],
                    [0.46, 0.36],
                ],
                0.50,
                0.86,
            ),
            (
                &[[0.40, 0.68], [0.66, 0.69], [0.58, 1.0], [0.34, 0.98]],
                1.0,
                0.55,
            ),
        ],
    };
    let mut m = Model::new();
    for (k, &(shares, tall, top)) in stones.iter().enumerate() {
        let outline: Vec<_> = shares.iter().map(|&[u, v]| plan.at(u, v)).collect();
        let name = ["first", "second", "third"];
        let name = name.get(k).copied().unwrap_or("more");
        m.push(block(site, name, &outline, h * tall, top, rough));
    }
    m
}

/// One piece of a far stretch of the ring, between two top-view points.
#[derive(Clone, Copy, Debug)]
enum Piece {
    /// One standing stone as long as the piece.
    Standing([f32; 2], [f32; 2]),
    /// An upright at each end under a lintel.
    Pair([f32; 2], [f32; 2]),
    /// A fallen stone, its width as a share of the box height.
    Down([f32; 2], [f32; 2], f32),
}

fn arc(layout: Layout, site: &Site, plan: Plan, h: f32, rough: bool, capped: bool) -> Model {
    use Piece::{Down, Pair, Standing};
    let pieces: &[Piece] = match layout {
        Layout::BowEast | Layout::Straight => &[
            Standing([0.10, 0.0], [0.48, 0.07]),
            Standing([0.68, 0.12], [0.90, 0.19]),
            Pair([0.98, 0.28], [0.98, 0.49]),
            Pair([0.85, 0.55], [0.55, 0.69]),
            Down([0.27, 0.78], [0.76, 0.88], 0.34),
            Down([0.06, 0.98], [0.16, 0.985], 0.34),
        ],
        Layout::BowNorth => &[
            Standing([0.0, 1.0], [0.07, 0.75]),
            Standing([0.14, 0.62], [0.24, 0.33]),
            Pair([0.36, 0.08], [0.53, 0.0]),
            Pair([0.54, 0.01], [0.69, 0.25]),
            Standing([0.71, 0.29], [0.84, 0.48]),
            Standing([0.87, 0.51], [1.0, 0.59]),
        ],
        Layout::BrokenSouth => &[
            Standing([0.0, 0.0], [0.09, 0.22]),
            Down([0.26, 0.04], [0.26, 0.46], 0.30),
            Down([0.06, 0.66], [0.06, 0.85], 0.30),
            Pair([0.43, 1.0], [0.68, 1.0]),
            Pair([0.81, 0.87], [1.0, 0.23]),
        ],
        Layout::Flanks => &[
            Down([0.23, 0.07], [0.31, 0.07], 0.48),
            Down([0.60, 0.07], [0.68, 0.07], 0.48),
            Down([0.42, 0.82], [0.42, 1.0], 0.34),
            Down([0.72, 0.87], [0.87, 0.87], 0.30),
            Pair([0.0, 0.56], [0.0, 1.0]),
            Pair([1.0, 0.47], [0.95, 0.91]),
        ],
        Layout::Fallen => &[
            Down([0.19, 0.075], [0.55, 0.075], 0.34),
            Down([0.66, 0.05], [1.0, 0.05], 0.66),
            Standing([0.66, 0.19], [0.60, 0.28]),
            Pair([0.58, 0.39], [0.58, 0.54]),
            Down([0.83, 0.70], [0.30, 0.88], 0.62),
            Down([0.19, 0.93], [0.06, 0.97], 0.55),
        ],
    };
    // The thickness of a standing stone.
    let thick = 0.28 * h;
    let under = h * (1.0 - LINTEL);
    let mut m = Model::new();
    for (k, &piece) in pieces.iter().enumerate() {
        let ([Pair(a, b) | Standing(a, b) | Down(a, b, _)], mut rng) =
            ([piece], site.rng(&format!("piece {k}")));
        let (a, b) = (plan.at(a[0], a[1]), plan.at(b[0], b[1]));
        let d = [b[0] - a[0], b[1] - a[1]];
        let length = d[0].hypot(d[1]).max(f32::EPSILON);
        let way = [d[0] / length, d[1] / length];
        let name = format!("stone {k}");
        match piece {
            Standing(..) => {
                let tall = h * rng.range(0.86, 1.0);
                let foot = rect(mix2(a, b, 0.5), way, length, thick);
                m.push(block(site, &name, &foot, tall, 0.84, rough));
            }
            Down(_, _, width) => {
                let foot = rect(mix2(a, b, 0.5), way, length, width * h);
                let tall = h * rng.range(0.16, 0.26);
                m.push(block(site, &name, &foot, tall, 0.80, rough));
            }
            Pair(..) => {
                let share = 0.32;
                for (end, t) in [(a, share / 2.0), (b, 1.0 - share / 2.0)] {
                    let foot = rect(mix2(a, b, t), way, share * length, thick);
                    let mut rng = site.rng(&format!("{name} {t}"));
                    let outline = if rough {
                        weathered(&foot, &mut rng)
                    } else {
                        foot.to_vec()
                    };
                    let taper = Taper {
                        top: rng.range(0.82, 0.90),
                        about: end,
                        lean: [0.0; 2],
                        level: true,
                    };
                    let solid = stone(&outline, under, taper, &mut rng, rough);
                    weather(&mut m, &solid, STONE, &mut rng);
                }
                if capped {
                    let side = [-way[1] * 0.42 * thick, way[0] * 0.42 * thick];
                    let station = |p: [f32; 2]| {
                        [
                            [p[0] + side[0], p[1] + side[1]],
                            [p[0] - side[0], p[1] - side[1]],
                        ]
                    };
                    let solid = lintel(&[station(a), station(b)], under, h, &mut rng, rough);
                    weather(&mut m, &solid, CAP, &mut rng);
                }
            }
        }
    }
    m
}

fn straight_run(site: &Site, plan: Plan, h: f32, rough: bool) -> Model {
    let under = h * (1.0 - LINTEL);
    let mut m = Model::new();
    for (name, from, to) in [
        ("west", 0.0, 0.16),
        ("middle", 0.42, 0.58),
        ("east", 0.84, 1.0),
    ] {
        let mut rng = site.rng(name);
        let foot = [
            plan.at(from, 0.0),
            plan.at(to, 0.0),
            plan.at(to, 1.0),
            plan.at(from, 1.0),
        ];
        let outline = if rough {
            weathered(&foot, &mut rng)
        } else {
            foot.to_vec()
        };
        let taper = Taper {
            top: rng.range(0.82, 0.90),
            about: mean(&foot),
            lean: [0.0; 2],
            level: true,
        };
        let solid = stone(&outline, under, taper, &mut rng, rough);
        weather(&mut m, &solid, STONE, &mut rng);
    }
    let mut rng = site.rng("lintel");
    let station = |u: f32| [plan.at(u, 0.08), plan.at(u, 0.92)];
    let stations = [station(0.01), station(rng.range(0.44, 0.56)), station(0.99)];
    let solid = lintel(&stations, under, h, &mut rng, rough);
    weather(&mut m, &solid, CAP, &mut rng);
    m
}

fn tapered(site: &Site, plan: Plan, h: f32, rough: bool) -> Model {
    let mut rng = site.rng("upright");
    let foot = [
        plan.at(0.0, 0.0),
        plan.at(1.0, 0.04),
        plan.at(0.96, 1.0),
        plan.at(0.02, 0.97),
    ];
    let outline = if rough {
        weathered(&foot, &mut rng)
    } else {
        foot.to_vec()
    };
    let top = 0.64;
    // The point the top shrinks about lies south-east of the middle.
    let taper = Taper {
        top,
        about: plan.at(rng.range(0.86, 0.92), rng.range(0.72, 0.80)),
        lean: [0.0; 2],
        level: false,
    };
    let mut m = Model::new();
    let solid = stone(&outline, h, taper, &mut rng, rough);
    weather(&mut m, &solid, STONE, &mut rng);
    m
}

fn trilithon(lie: Lie, site: &Site, plan: Plan, h: f32, rough: bool) -> Model {
    // Half the group's width across its run, as a share of the box.
    let half = match lie {
        Lie::X | Lie::Z => 0.5,
        Lie::NwSe | Lie::SwNe => 0.27,
    };
    // A box wider than long (or nearly square) runs a diagonal from corner to corner.
    let corner = matches!(lie, Lie::NwSe | Lie::SwNe) && plan.l <= 1.2 * plan.w;
    // The two long edges' plan points a share `t` along the run, at `share` of the width.
    let edges = |t: f32, share: f32| {
        if corner {
            // `t` runs from the south end.
            let (south, north) = if lie == Lie::SwNe {
                (plan.at(0.10, 0.84), plan.at(0.90, 0.16))
            } else {
                (plan.at(0.90, 0.84), plan.at(0.10, 0.16))
            };
            let d = [north[0] - south[0], north[1] - south[1]];
            let k = 0.18 * plan.l * share / d[0].hypot(d[1]).max(f32::EPSILON);
            let c = mix2(south, north, t);
            let side = [-d[1] * k, d[0] * k];
            return [
                [c[0] + side[0], c[1] + side[1]],
                [c[0] - side[0], c[1] - side[1]],
            ];
        }
        let (a, b) = (0.5 - half * share, 0.5 + half * share);
        let slant = (t - 0.5) * (1.0 - 2.0 * half);
        match lie {
            Lie::X => [plan.at(t, a), plan.at(t, b)],
            Lie::Z => [plan.at(a, t), plan.at(b, t)],
            // `t` runs south to north, so `v` falls.
            Lie::SwNe => [plan.at(a + slant, 1.0 - t), plan.at(b + slant, 1.0 - t)],
            Lie::NwSe => [plan.at(a - slant, 1.0 - t), plan.at(b - slant, 1.0 - t)],
        }
    };
    let mut m = Model::new();
    for (name, from, to, outer) in [("first", 0.0, 0.33, 0.0), ("second", 0.68, 1.0, 1.0)] {
        let mut rng = site.rng(name);
        let [a, b] = edges(from, 1.0);
        let [c, d] = edges(to, 1.0);
        let foot = [a, b, d, c];
        let outline = if rough {
            weathered(&foot, &mut rng)
        } else {
            foot.to_vec()
        };
        // The outer end face stays plumb, so the lintel ends flush with it.
        let taper = Taper {
            top: rng.range(0.82, 0.88),
            about: mean(&edges(outer, 1.0)),
            lean: [0.0; 2],
            level: true,
        };
        let solid = stone(&outline, h * (1.0 - LINTEL), taper, &mut rng, rough);
        weather(&mut m, &solid, STONE, &mut rng);
    }
    let mut rng = site.rng("lintel");
    let stations = [
        edges(0.0, 0.86),
        edges(rng.range(0.42, 0.58), rng.range(0.90, 0.96)),
        edges(1.0, 0.82),
    ];
    let solid = lintel(&stations, h * (1.0 - LINTEL), h, &mut rng, rough);
    weather(&mut m, &solid, CAP, &mut rng);
    m
}

/// A run upright's middle and the unit `[x, z]` way the run goes there.
fn run_stone(plan: Plan, u: f32, v: f32, towards: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    let c = plan.at(u, v);
    let t = plan.at(towards[0], towards[1]);
    let d = [t[0] - c[0], t[1] - c[1]];
    let n = d[0].hypot(d[1]).max(f32::EPSILON);
    (c, [d[0] / n, d[1] / n])
}

/// The rectangle of `length` by `width` metres about `centre`, its length along `way`.
fn rect(centre: [f32; 2], way: [f32; 2], length: f32, width: f32) -> [[f32; 2]; 4] {
    let at = |s: f32, t: f32| {
        [
            centre[0] + way[0] * s * length / 2.0 - way[1] * t * width / 2.0,
            centre[1] + way[1] * s * length / 2.0 + way[0] * t * width / 2.0,
        ]
    };
    [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)]
}

fn lintel_run(site: &Site, plan: Plan, h: f32, rough: bool) -> Model {
    let width = 0.33 * plan.l;
    let under = h * (1.0 - LINTEL);
    let mut m = Model::new();
    // The west, middle and east uprights: middle, way, length as a box share, depth as a share
    // of `width`, the outer face to keep plumb and the westward lean of the top.
    let stones = [
        (
            "west",
            run_stone(plan, 0.380, 0.17, [0.50, 0.17]),
            0.19,
            1.0,
            Some(0.285),
            0.0,
        ),
        (
            "middle",
            run_stone(plan, 0.650, 0.352, [0.79, 0.60]),
            0.092,
            0.9,
            None,
            0.45,
        ),
        (
            "east",
            run_stone(plan, 0.9325, 0.82, [1.0, 0.82]),
            0.135,
            0.95,
            Some(1.0),
            0.0,
        ),
    ];
    for (name, (centre, way), length, depth, outer, lean) in stones {
        let about = match outer {
            Some(u) => [plan.at(u, 0.0)[0], centre[1]],
            None => centre,
        };
        let foot = rect(centre, way, length * plan.w, depth * width);
        let mut rng = site.rng(name);
        let outline = if rough {
            weathered(&foot, &mut rng)
        } else {
            foot.to_vec()
        };
        let taper = Taper {
            top: rng.range(0.82, 0.90),
            about,
            lean: [lean, 0.0],
            level: true,
        };
        let solid = stone(&outline, under, taper, &mut rng, rough);
        weather(&mut m, &solid, STONE, &mut rng);
    }

    // The lone stone off the west end, narrow, its top slanting down towards the run.
    let (centre, way) = run_stone(plan, 0.052, 0.33, [0.15, 0.27]);
    let length = 0.09 * plan.w;
    let foot = rect(centre, way, length, 0.65 * width);
    let mut rng = site.rng("lone");
    let outline = if rough {
        weathered(&foot, &mut rng)
    } else {
        foot.to_vec()
    };
    let taper = Taper {
        top: rng.range(0.78, 0.84),
        about: centre,
        lean: [0.0; 2],
        level: true,
    };
    let tall = 0.90 * h;
    let solid = stone(&outline, tall, taper, &mut rng, rough).map(|p| {
        // West is `+x`, the high side.
        let east = (0.5 - (p[0] - centre[0]) / length).clamp(0.0, 1.0);
        let drop = if p[1] > tall - 1e-4 {
            0.28 * h * east
        } else {
            0.0
        };
        [p[0], p[1] - drop, p[2]]
    });
    weather(&mut m, &solid, STONE, &mut rng);

    // A lintel station: the run's middle line at `(u, v)`, moved `shift` metres on towards
    // `towards`, its edges `half` apart either side and square to the way from `from`.
    let station = |u: f32, v: f32, from: [f32; 2], towards: [f32; 2], half: f32, shift: f32| {
        let c = plan.at(u, v);
        let (a, b) = (plan.at(from[0], from[1]), plan.at(towards[0], towards[1]));
        let d = [b[0] - a[0], b[1] - a[1]];
        let n = d[0].hypot(d[1]).max(f32::EPSILON);
        let way = [d[0] / n, d[1] / n];
        let c = [c[0] + way[0] * shift, c[1] + way[1] * shift];
        let side = [-way[1] * half, way[0] * half];
        [
            [c[0] + side[0], c[1] + side[1]],
            [c[0] - side[0], c[1] - side[1]],
        ]
    };
    // The two lintels stop short of each other over the middle upright.
    let joint = |half, shift| station(0.625, 0.33, [0.50, 0.19], [0.79, 0.60], half, shift);
    let (thick, thin) = (0.48 * width, 0.31 * width);
    let west = [
        station(0.285, 0.17, [0.285, 0.17], [0.50, 0.17], thick, 0.0),
        station(0.50, 0.19, [0.36, 0.17], [0.645, 0.35], thick, 0.0),
        joint(thick, -0.16),
    ];
    let east = [
        joint(thin, 0.16),
        station(0.79, 0.60, [0.645, 0.35], [0.90, 0.81], thin, 0.0),
        station(0.90, 0.81, [0.79, 0.60], [1.0, 0.82], thin, 0.0),
        station(1.0, 0.82, [0.90, 0.82], [1.0, 0.82], thin, 0.0),
    ];
    let mut rng = site.rng("lintel");
    // The thin lintel is a darker stone, so the joint shows from above.
    let dark = [CAP[2], CAP[2], CAP[1]];
    let low = under + 0.55 * (h - under);
    for (stations, top, tones) in [(&west[..], h, CAP), (&east[..], low, dark)] {
        let solid = lintel(stations, under, top, &mut rng, rough);
        weather(&mut m, &solid, tones, &mut rng);
    }
    m
}

fn pointed(sides: u8, site: &Site, plan: Plan, h: f32, rough: bool) -> Model {
    // Each stone is as wide across the box as it is long.
    let radius = plan.l / 2.0;
    let share = radius / plan.w;
    let mut m = Model::new();
    for (name, u, outward, tall) in [("west", share, 1.0, 1.0), ("east", 1.0 - share, -1.0, 0.92)] {
        let mut rng = site.rng(name);
        let centre = plan.at(u, 0.5);
        let phase = rng.range(0.0, std::f32::consts::TAU);
        let outline: Vec<[f32; 2]> = (0..sides)
            .map(|k| {
                let a = phase + std::f32::consts::TAU * f32::from(k) / f32::from(sides);
                let r = radius * rng.range(0.9, 1.1);
                // Held to the box across, which the stone is as wide as.
                let across = (r * a.sin()).clamp(-1.02 * radius, 1.02 * radius);
                [centre[0] + r * a.cos(), centre[1] + across]
            })
            .collect();
        let taper = Taper {
            top: 0.0,
            about: centre,
            // West is `+x`, so each point leans away from the other.
            lean: [
                outward * rng.range(0.16, 0.28) * radius,
                rng.range(-0.12, 0.12) * radius,
            ],
            level: false,
        };
        let solid = stone(&outline, h * tall, taper, &mut rng, rough);
        weather(&mut m, &solid, STONE, &mut rng);
    }
    m
}

#[cfg(test)]
mod tests {
    use stunt_core::world::OpenModelMesh;

    use super::*;
    use crate::testing::{CheckOpts, RowSite, check_rows, recipe_case, row_mesh, toml_row};

    /// The family's rows, as the pack ships them.
    const ROWS: &str = include_str!("../../../../data/open/packs/stunt-gen/stonehenge.toml");

    const ARC_BOW_EAST: &str = r#"{ kind = "arc", layout = "bow_east" }"#;
    const SLAB_NW_SE: &str = r#"{ kind = "upright", lie = "nw_se" }"#;
    const TRILITHON_Z: &str = r#"{ kind = "trilithon", lie = "z" }"#;
    const TRILITHON_SW_NE: &str = r#"{ kind = "trilithon", lie = "sw_ne" }"#;
    const FALLEN_NW_SE: &str = r#"{ kind = "fallen", lie = "nw_se" }"#;
    const ARC_BOW_NORTH: &str = r#"{ kind = "arc", layout = "bow_north" }"#;
    const LINTEL_RUN: &str = r#"{ kind = "lintel_run", lie = "x" }"#;
    const SLAB_SW_NE: &str = r#"{ kind = "upright", lie = "sw_ne" }"#;
    const ARC_FLANKS: &str = r#"{ kind = "arc", layout = "flanks" }"#;
    const POINTED: &str = r#"{ kind = "pointed", lie = "x", sides = 5 }"#;
    const FALLEN_X: &str = r#"{ kind = "fallen", lie = "x" }"#;
    const ARC_BROKEN_SOUTH: &str = r#"{ kind = "arc", layout = "broken_south" }"#;
    const TRILITHON_X: &str = r#"{ kind = "trilithon", lie = "x" }"#;
    const TAPERED: &str = r#"{ kind = "upright", style = "tapered" }"#;
    const FALLEN_NW_SE_STANDING: &str =
        r#"{ kind = "fallen", lie = "nw_se", features = ["standing"] }"#;
    const ARC_FALLEN: &str = r#"{ kind = "arc", layout = "fallen" }"#;
    const FALLEN_STANDING: &str = r#"{ kind = "fallen", features = ["standing"] }"#;
    const SLAB_Z: &str = r#"{ kind = "upright", lie = "z" }"#;
    const FALLEN_SW_NE: &str = r#"{ kind = "fallen", lie = "sw_ne" }"#;
    const LINTEL_RUN_STRAIGHT: &str = r#"{ kind = "lintel_run", lie = "x", layout = "straight" }"#;

    /// The island census: each prop's box and triangle counts.
    const SHAPES: &str = include_str!("../../../../data/open/shapes.csv");
    /// Which far shape stands in for which.
    const FAR: &str = include_str!("../../../../data/open/far-shapes.csv");

    /// A row of the pack, with its box and budget.
    struct Row {
        id: u32,
        params: toml::Value,
        kind: String,
        lie: String,
        site: Site,
    }

    fn rows() -> Vec<Row> {
        let doc: toml::Value = toml::from_str(ROWS).unwrap();
        let rows = doc["recipe"].as_array().unwrap();
        rows.iter()
            .map(|r| {
                let id = u32::try_from(r["id"].as_integer().unwrap()).unwrap();
                let seed = r
                    .get("seed")
                    .map_or(id, |s| u32::try_from(s.as_integer().unwrap()).unwrap());
                let key = format!("0x{id:04X},");
                let line = SHAPES.lines().find(|l| l.starts_with(&key)).unwrap();
                let cells: Vec<&str> = line.split(',').collect();
                let num = |k: usize| cells[k].parse::<f32>().unwrap();
                let count = |k: usize| cells[k].parse::<u32>().unwrap();
                let params = r["params"].clone();
                let word = |k: &str| {
                    params
                        .get(k)
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_owned()
                };
                Row {
                    id,
                    kind: word("kind"),
                    lie: word("lie"),
                    site: Site {
                        size: [num(5) - num(2), num(6) - num(3), num(7) - num(4)],
                        seed,
                        budget: budget(count(cells.len() - 2), count(cells.len() - 1)),
                    },
                    params,
                }
            })
            .collect()
    }

    fn row(id: u32) -> Row {
        rows().into_iter().find(|r| r.id == id).unwrap()
    }

    fn built(row: &Row) -> OpenModelMesh {
        build_row(Stonehenge::NAME, row.params.clone(), &row.site).unwrap()
    }

    /// The corners of each separate piece, joined where triangles share a corner.
    fn pieces(points: &[[f32; 3]]) -> Vec<Vec<[f32; 3]>> {
        let near = |a: &[f32; 3], b: &[f32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-4);
        let mut out: Vec<Vec<[f32; 3]>> = Vec::new();
        for tri in points.chunks(3) {
            let (joined, mut rest): (Vec<_>, Vec<_>) = out
                .into_iter()
                .partition(|g| g.iter().any(|p| tri.iter().any(|q| near(p, q))));
            let mut piece: Vec<[f32; 3]> = joined.into_iter().flatten().collect();
            piece.extend_from_slice(tri);
            rest.push(piece);
            out = rest;
        }
        out
    }

    /// Every corner, split into the lintels' and the standing stones'.
    fn split(mesh: &OpenModelMesh) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
        let (mut lintels, mut stones) = (Vec::new(), Vec::new());
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, colour) in corners.iter().zip(colours) {
                if CAP.iter().any(|c| c.0 == *colour) {
                    lintels.push(*p);
                } else {
                    stones.push(*p);
                }
            }
        }
        (lintels, stones)
    }

    fn least(points: impl Iterator<Item = f32>) -> f32 {
        points.fold(f32::INFINITY, f32::min)
    }

    fn most(points: impl Iterator<Item = f32>) -> f32 {
        points.fold(f32::NEG_INFINITY, f32::max)
    }

    #[test]
    fn stonehenge_fills_its_boxes_within_its_budgets() {
        let table = [
            ("07C7", ARC_BOW_EAST, 20, 0),
            ("07C8", SLAB_NW_SE, 10, 0),
            ("07C9", SLAB_NW_SE, 20, 1),
            ("07CA", SLAB_NW_SE, 10, 0),
            ("07CB", SLAB_NW_SE, 16, 1),
            ("07CC", TRILITHON_Z, 30, 0),
            ("07CD", TRILITHON_Z, 65, 1),
            ("07CE", TRILITHON_SW_NE, 34, 0),
            ("07CF", TRILITHON_SW_NE, 69, 1),
            ("07D0", FALLEN_NW_SE, 12, 0),
            ("07D1", FALLEN_NW_SE, 28, 1),
            ("07D2", ARC_BOW_NORTH, 24, 0),
            ("07D3", LINTEL_RUN, 65, 0),
            ("07D4", LINTEL_RUN, 110, 1),
            ("07D5", SLAB_SW_NE, 10, 0),
            ("07D6", SLAB_SW_NE, 20, 1),
            ("07D7", ARC_FLANKS, 16, 0),
            ("07D8", POINTED, 8, 0),
            ("07D9", POINTED, 23, 1),
            ("07DA", TRILITHON_SW_NE, 30, 0),
            ("07DB", TRILITHON_SW_NE, 67, 1),
            ("07DC", FALLEN_X, 18, 0),
            ("07DD", FALLEN_X, 19, 1),
            ("07DE", TRILITHON_Z, 30, 0),
            ("07DF", TRILITHON_Z, 65, 1),
            ("07E0", ARC_BROKEN_SOUTH, 16, 0),
            ("07E1", TRILITHON_SW_NE, 26, 0),
            ("07E2", TRILITHON_SW_NE, 69, 1),
            ("07E3", TRILITHON_X, 26, 0),
            ("07E4", TRILITHON_X, 66, 1),
            ("07E5", TAPERED, 10, 0),
            ("07E6", TAPERED, 14, 1),
            ("07E7", FALLEN_NW_SE_STANDING, 23, 0),
            ("07E8", FALLEN_NW_SE_STANDING, 44, 1),
            ("07E9", ARC_FALLEN, 16, 0),
            ("07EA", FALLEN_STANDING, 17, 0),
            ("07EB", FALLEN_STANDING, 43, 1),
            ("07EC", SLAB_Z, 10, 0),
            ("07ED", SLAB_Z, 16, 1),
            ("07EE", FALLEN_SW_NE, 19, 0),
            ("07EF", FALLEN_SW_NE, 29, 1),
            ("407B", TRILITHON_X, 38, 0),
            ("407D", LINTEL_RUN_STRAIGHT, 50, 0),
        ];
        // Each row's own box and budget: the thick stones do not fit the made-up boxes.
        let sites: Vec<[RowSite; 1]> = table
            .iter()
            .map(|&(label, _, tris, placed)| {
                let id = u32::from_str_radix(label, 16).unwrap();
                [(row(id).site.size, (tris, placed))]
            })
            .collect();
        let cases: Vec<_> = table
            .iter()
            .zip(&sites)
            .map(|(&(label, toml, ..), site)| (recipe_case(label, toml), &site[..]))
            .collect();
        check_rows::<Stonehenge>(
            &cases,
            CheckOpts {
                fit: Stonehenge::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn a_far_row_matches_its_near_partner() {
        let rows = rows();
        let find = |id: &str| {
            let id = u32::from_str_radix(id.trim_start_matches("0x"), 16).unwrap();
            rows.iter().find(|r| r.id == id)
        };
        let mut pairs = 0;
        for line in FAR.lines() {
            let cells: Vec<&str> = line.split(',').collect();
            let [far, "one", near, _] = cells[..] else {
                continue;
            };
            let (Some(far), Some(near)) = (find(far), find(near)) else {
                continue;
            };
            assert_eq!(far.params, near.params, "{:#06X}", far.id);
            assert_eq!(far.site.seed, near.site.seed, "{:#06X}", far.id);
            pairs += 1;
        }
        assert_eq!(pairs, 18);
    }

    #[test]
    fn rows_of_different_seeds_differ() {
        let rows = rows();
        let site = |seed| Site {
            size: [4.0, 3.0, 4.0],
            seed,
            budget: 2000,
        };
        let mesh =
            |r: &Row| build_row(Stonehenge::NAME, r.params.clone(), &site(r.site.seed)).unwrap();
        let meshes: Vec<_> = rows.iter().map(|r| (r.id, r.site.seed, mesh(r))).collect();
        for (k, (id, seed, a)) in meshes.iter().enumerate() {
            for (other, _, b) in meshes[k + 1..].iter().filter(|(_, s, _)| s != seed) {
                assert!(a != b, "{id:#06X} looks like {other:#06X}");
            }
        }
    }

    #[test]
    fn every_stone_rests_on_the_ground_and_every_lintel_off_it() {
        for r in rows() {
            let (lintels, stones) = split(&built(&r));
            for piece in pieces(&stones) {
                let low = least(piece.iter().map(|p| p[1]));
                assert!(low.abs() < 1e-3, "{:#06X}: a stone at {low}", r.id);
            }
            assert!(lintels.iter().all(|p| p[1] > 0.5), "{:#06X}", r.id);
        }
    }

    #[test]
    fn params_only_go_with_their_kinds() {
        for bad in [
            r#"{ kind = "trilithon", lie = "x", style = "tapered" }"#,
            r#"{ kind = "upright" }"#,
            r#"{ kind = "upright", lie = "x" }"#,
            r#"{ kind = "upright", style = "tapered", lie = "z" }"#,
            r#"{ kind = "upright", style = "tapered", sides = 5 }"#,
            r#"{ kind = "upright", lie = "z", features = ["standing"] }"#,
            r#"{ kind = "upright", lie = "z", layout = "straight" }"#,
            r#"{ kind = "trilithon" }"#,
            r#"{ kind = "trilithon", lie = "x", features = ["standing"] }"#,
            r#"{ kind = "lintel_run", lie = "z" }"#,
            r#"{ kind = "lintel_run", lie = "x", layout = "flanks" }"#,
            r#"{ kind = "arc" }"#,
            r#"{ kind = "arc", layout = "straight" }"#,
            r#"{ kind = "arc", layout = "flanks", lie = "x" }"#,
            r#"{ kind = "arc", layout = "flanks", features = ["standing"] }"#,
            r#"{ kind = "fallen" }"#,
            r#"{ kind = "fallen", lie = "z" }"#,
            r#"{ kind = "fallen", lie = "x", features = ["standing"] }"#,
            r#"{ kind = "pointed", lie = "x" }"#,
            r#"{ kind = "pointed", lie = "x", sides = 2 }"#,
        ] {
            assert!(check_row(Stonehenge::NAME, toml_row(bad)).is_err(), "{bad}");
        }
    }

    /// The correlation of `x` with `z`: positive runs north-west to south-east, since north is
    /// `+z` and east is `-x`.
    fn slant(points: &[[f32; 3]]) -> f32 {
        let n = points.len() as f32;
        let mean = |k: usize| points.iter().map(|p| p[k]).sum::<f32>() / n;
        let (x, z) = (mean(0), mean(2));
        let sum = |f: &dyn Fn(&[f32; 3]) -> f32| points.iter().map(f).sum::<f32>();
        let both = sum(&|p| (p[0] - x) * (p[2] - z));
        both / (sum(&|p| (p[0] - x).powi(2)) * sum(&|p| (p[2] - z).powi(2))).sqrt()
    }

    #[test]
    fn lie_sets_the_long_axis_in_plan() {
        let size = [6.0, 4.0, 6.0];
        for (lie, check) in [("sw_ne", -1.0), ("nw_se", 1.0)] {
            let toml = format!(r#"{{ kind = "trilithon", lie = "{lie}" }}"#);
            let (_, stones) = split(&row_mesh::<Stonehenge>(&toml, size, 0, 600));
            assert!(slant(&stones) * check > 0.5, "{lie}");
        }
        for (lie, along, across) in [("x", 0, 2), ("z", 2, 0)] {
            let toml = format!(r#"{{ kind = "trilithon", lie = "{lie}" }}"#);
            let (_, stones) = split(&row_mesh::<Stonehenge>(&toml, size, 0, 600));
            // The doorway is a gap along the run; across it each upright spans the box.
            assert!(stones.iter().all(|p| p[along].abs() > 0.5), "{lie}");
            assert!(stones.iter().any(|p| p[across].abs() < 2.0), "{lie}");
        }
        let mut diagonals = 0;
        for r in rows() {
            // The standing group is a cluster, not a run.
            if r.kind == "fallen" && r.params.get("features").is_some() {
                continue;
            }
            let check = match r.lie.as_str() {
                "nw_se" => 1.0,
                "sw_ne" => -1.0,
                _ => continue,
            };
            let (_, mut stones) = split(&built(&r));
            // A fallen group runs as its longest stone does.
            if r.kind == "fallen" {
                let long = |g: &Vec<[f32; 3]>| {
                    let span =
                        |k: usize| most(g.iter().map(|p| p[k])) - least(g.iter().map(|p| p[k]));
                    span(0).hypot(span(2))
                };
                let all = pieces(&stones).into_iter();
                stones = all.max_by(|a, b| long(a).total_cmp(&long(b))).unwrap();
            }
            let got = slant(&stones) * check;
            assert!(got > 0.25, "{:#06X}: {got}", r.id);
            diagonals += 1;
        }
        assert_eq!(diagonals, 16);
    }

    #[test]
    fn a_wide_box_runs_its_trilithon_corner_to_corner() {
        for id in [0x07E1, 0x07E2] {
            let r = row(id);
            let (_, stones) = split(&built(&r));
            let got = -slant(&stones);
            assert!(got > 0.75, "{id:#06X}: {got}");
        }
    }

    #[test]
    fn every_trilithon_lintel_rests_on_two_uprights() {
        for r in rows().iter().filter(|r| r.kind == "trilithon") {
            let (lintel, stones) = split(&built(r));
            let underside = least(lintel.iter().map(|p| p[1]));
            let uprights = pieces(&stones);
            assert_eq!(uprights.len(), 2, "{:#06X}", r.id);
            for upright in uprights {
                let top = most(upright.iter().map(|p| p[1]));
                assert!((underside - top).abs() < 1e-3, "{:#06X}", r.id);
                for axis in [0, 2] {
                    let head: Vec<f32> = upright
                        .iter()
                        .filter(|p| p[1] > top - 1e-3)
                        .map(|p| p[axis])
                        .collect();
                    let middle = head.iter().sum::<f32>() / head.len() as f32;
                    assert!(
                        middle >= least(lintel.iter().map(|p| p[axis]))
                            && middle <= most(lintel.iter().map(|p| p[axis])),
                        "{:#06X}: an upright stands clear of the lintel",
                        r.id
                    );
                }
            }
        }
    }

    #[test]
    fn a_standing_group_has_one_tall_stone_where_the_top_view_puts_it() {
        // West is `+x` and north `+z`: north-west in one row, south in the other.
        for (id, x, z) in [(0x07E8, 1.0, 1.0), (0x07EB, 0.0, -1.0)] {
            let r = row(id);
            let (_, stones) = split(&built(&r));
            let tall: Vec<_> = pieces(&stones)
                .into_iter()
                .filter(|g| most(g.iter().map(|p| p[1])) > 0.8 * r.site.size[1])
                .collect();
            assert_eq!(tall.len(), 1, "{id:#06X}");
            let mean = |k: usize| tall[0].iter().map(|p| p[k]).sum::<f32>() / tall[0].len() as f32;
            assert!(z * mean(2) > 1.0, "{id:#06X}: z {}", mean(2));
            assert!(x == 0.0 || x * mean(0) > 1.0, "{id:#06X}: x {}", mean(0));
        }
    }

    #[test]
    fn a_far_stretch_mixes_standing_and_fallen_stones() {
        for r in rows().iter().filter(|r| r.kind == "arc") {
            let (_, stones) = split(&built(r));
            let tops: Vec<f32> = pieces(&stones)
                .iter()
                .map(|g| most(g.iter().map(|p| p[1])) / r.site.size[1])
                .collect();
            assert!(tops.len() >= 5, "{:#06X}: {}", r.id, tops.len());
            assert!(
                tops.iter().filter(|&&t| t > 0.75).count() >= 3,
                "{:#06X}",
                r.id
            );
            // The bow north stands whole.
            if r.id != 0x07D2 {
                assert!(tops.iter().any(|&t| t < 0.4), "{:#06X}", r.id);
            }
        }
    }

    #[test]
    fn a_straight_run_is_three_uprights_under_one_lintel() {
        let r = row(0x407D);
        let (lintel, stones) = split(&built(&r));
        assert_eq!(pieces(&stones).len(), 3);
        assert_eq!(pieces(&lintel).len(), 1);
    }

    #[test]
    fn a_trilithon_lintel_rests_on_both_uprights() {
        let size = [2.88, 4.36, 6.0];
        for (seed, budget) in [(0, 670), (0x07DB, 300), (9, 88)] {
            let (lintel, stones) =
                split(&row_mesh::<Stonehenge>(TRILITHON_SW_NE, size, seed, budget));
            let underside = least(lintel.iter().map(|p| p[1]));
            let top = most(stones.iter().map(|p| p[1]));
            assert!((underside - top).abs() < 1e-4, "{underside} on {top}");
            for end in [-1.0, 1.0] {
                let under = |p: &&[f32; 3]| p[2] * end > 0.0 && (p[1] - top).abs() < 1e-4;
                let carried = most(stones.iter().filter(under).map(|p| p[2] * end));
                let reach = most(lintel.iter().map(|p| p[2] * end));
                assert!(
                    reach <= carried + 0.01 && reach > carried - 0.2,
                    "end {end}: lintel reaches {reach}, upright {carried}"
                );
            }
        }
    }

    #[test]
    fn the_lintel_run_bends_south_at_its_east_end() {
        let size = [15.75, 3.5, 4.5];
        let (lintels, stones) = split(&row_mesh::<Stonehenge>(LINTEL_RUN, size, 0x07D4, 1100));
        let mean_z = |east: bool| {
            let zs: Vec<f32> = lintels
                .iter()
                .filter(|p| if east { p[0] < -5.0 } else { p[0] > 0.0 })
                .map(|p| p[2])
                .collect();
            zs.iter().sum::<f32>() / zs.len() as f32
        };
        assert!(
            mean_z(true) < mean_z(false) - 2.0,
            "the east end lies south"
        );
        let west_end = most(lintels.iter().map(|p| p[0]));
        assert!(
            stones.iter().any(|p| p[0] > west_end + 2.0),
            "a lone stone stands off the west end"
        );
    }

    #[test]
    fn the_lintel_run_lintels_meet_over_the_middle_with_a_joint_and_a_step() {
        for id in [0x07D3, 0x07D4] {
            let r = row(id);
            let (lintels, stones) = split(&built(&r));
            let mut lintels = pieces(&lintels);
            assert_eq!(lintels.len(), 2, "{id:#06X}");
            // West is `+x`.
            let reach = |g: &[[f32; 3]]| most(g.iter().map(|p| p[0]));
            lintels.sort_by(|a, b| reach(b).total_cmp(&reach(a)));
            let (west, east) = (&lintels[0], &lintels[1]);
            let top = |g: &[[f32; 3]]| most(g.iter().map(|p| p[1]));
            assert!(top(west) - top(east) > 0.1 * LINTEL * r.site.size[1] + 0.1);
            let gap = west
                .iter()
                .flat_map(|a| east.iter().map(move |b| (a[0] - b[0]).hypot(a[2] - b[2])))
                .fold(f32::INFINITY, f32::min);
            assert!((0.05..0.6).contains(&gap), "{id:#06X}: joint {gap}");
            // Some upright carries both ends.
            let under = least(west.iter().map(|p| p[1]));
            let carries = |g: &Vec<[f32; 3]>| {
                let head: Vec<_> = g.iter().filter(|p| p[1] > under - 1e-3).collect();
                let (lo, hi) = (
                    least(head.iter().map(|p| p[0])),
                    most(head.iter().map(|p| p[0])),
                );
                !head.is_empty() && lo < least(west.iter().map(|p| p[0])) && hi > reach(east)
            };
            assert!(pieces(&stones).iter().any(carries), "{id:#06X}");
        }
    }

    #[test]
    fn each_pointed_stone_ends_in_one_off_centre_point() {
        for id in [0x07D8, 0x07D9] {
            let r = row(id);
            let (_, stones) = split(&built(&r));
            let stones = pieces(&stones);
            assert_eq!(stones.len(), 2, "{id:#06X}");
            for g in stones {
                let top = most(g.iter().map(|p| p[1]));
                let tip: Vec<_> = g.iter().filter(|p| p[1] > 0.95 * top).collect();
                for axis in [0, 2] {
                    let span =
                        most(tip.iter().map(|p| p[axis])) - least(tip.iter().map(|p| p[axis]));
                    assert!(span < 1e-3, "{id:#06X}: a flat top {span} wide");
                }
                let foot = |k: usize| {
                    let low = g.iter().filter(|p| p[1] < 1e-3).map(move |p| p[k]);
                    f32::midpoint(least(low.clone()), most(low))
                };
                let off = (tip[0][0] - foot(0)).hypot(tip[0][2] - foot(2));
                assert!(off > 0.03, "{id:#06X}: a centred point {off}");
            }
        }
    }

    #[test]
    fn the_pointed_stones_stand_apart_at_the_ends() {
        let mesh = row_mesh::<Stonehenge>(POINTED, [6.0, 2.0, 1.0], 0x07D9, 230);
        let corners = || mesh.triangles.iter().flat_map(|(c, _)| c.iter());
        assert!(corners().all(|p| p[0].abs() > 1.5), "open ground between");
        let widest = |low: bool| {
            let xs: Vec<f32> = corners()
                .filter(|p| p[0] > 0.0 && if low { p[1] < 0.1 } else { p[1] > 1.6 })
                .map(|p| p[0])
                .collect();
            most(xs.iter().copied()) - least(xs.iter().copied())
        };
        assert!(widest(false) < 0.5 * widest(true), "the stone tapers");
    }

    #[test]
    fn the_tapered_stone_tops_out_south_east() {
        let mesh = row_mesh::<Stonehenge>(TAPERED, [2.0, 4.0, 2.0], 0x07E6, 200);
        let top: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(c, _)| c.iter().copied())
            .filter(|p| p[1] > 3.7)
            .collect();
        let mean = |a: usize| top.iter().map(|p| p[a]).sum::<f32>() / top.len() as f32;
        assert!(mean(0) < -0.1, "east of the middle: {}", mean(0));
        assert!(mean(2) < -0.05, "south of the middle: {}", mean(2));
    }
}
