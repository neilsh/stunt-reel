//! Desert canyon tiles (#2332): broad flat-topped rock mesas that fill a wide, low tile, with
//! narrow V gorges between them.
//!
//! Each kind is a table of mesas, each a run of stations across a prop sheet's top view:
//! `p` runs left to right and `q` bottom to top, so `x = 1 - p` and `z = q`.
//! Heights are shares of the box height, and every value is chosen by eye.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::facing;

/// The canyon recipe.
#[derive(Clone, Copy, Debug)]
pub struct Canyon;

/// Which canyon tile a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Two mesas on the left and one long mesa on the right, split by crossing gorges.
    Quartered,
    /// Two long mesas with a zigzag gorge between them.
    TwinRidge,
    /// Two buttes joined at the top by a thin rock bridge over a gap, one with a falling tail.
    NaturalBridge,
}

/// What a canyon row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which tile it is.
    pub kind: Kind,
}

impl Recipe for Canyon {
    const NAME: &'static str = "canyon";
    /// The smallest real budget (`stunt_gen::budget` never gives less): each kind's main masses
    /// fit within it.
    const FLOOR: u32 = 200;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let draw = |fine| {
            let mut rng = site.rng("rock");
            pieces(p.kind)
                .iter()
                .map(|piece| piece.model(bounds, &mut rng, fine))
                .collect::<Vec<_>>()
        };
        let mut budget = site.budget();
        let mut models = draw(true);
        // All fine or all coarse, so a small budget never spends itself on the first mass.
        if models.iter().map(Model::tris).sum::<u32>() > budget.0 {
            models = draw(false);
        }
        for model in models {
            m.try_add(&mut budget, model);
        }
    }
}

/// One cut across a mesa: its `q`, then from left to right the `p` of its left foot, left rim,
/// right rim and right foot, and the height of its rim.
#[derive(Clone, Copy, Debug)]
struct Cut(f32, [f32; 4], f32);

/// One piece of a tile, in shares of its box.
#[derive(Clone, Copy, Debug)]
enum Piece {
    /// A flat-topped rock mass through its cuts, from the lowest `q` to the highest.
    Mesa(&'static [Cut]),
    /// A thin rock bridge along `p` from `from` to `to` at `q`, `half` of the box's `q` side
    /// either side, its level top `top` high.
    Span {
        from: f32,
        to: f32,
        q: f32,
        half: f32,
        top: f32,
    },
}

/// The pieces of `kind`.
const fn pieces(kind: Kind) -> &'static [Piece] {
    match kind {
        Kind::Quartered => &[
            // The long right-hand mesa.
            Piece::Mesa(&[
                Cut(0.00, [0.50, 0.57, 0.86, 0.93], 0.92),
                Cut(0.18, [0.52, 0.59, 0.91, 1.00], 1.00),
                Cut(0.36, [0.51, 0.60, 0.89, 0.97], 0.94),
                Cut(0.52, [0.45, 0.53, 0.84, 0.92], 0.90),
                Cut(0.69, [0.44, 0.51, 0.93, 1.00], 0.98),
                Cut(0.85, [0.51, 0.57, 0.94, 1.00], 1.00),
                Cut(1.00, [0.63, 0.68, 0.86, 0.91], 0.93),
            ]),
            // The back left mesa.
            Piece::Mesa(&[
                Cut(0.53, [0.05, 0.10, 0.32, 0.39], 0.93),
                Cut(0.69, [0.01, 0.06, 0.37, 0.43], 0.99),
                Cut(0.85, [0.00, 0.05, 0.42, 0.48], 0.95),
                Cut(1.00, [0.00, 0.05, 0.50, 0.57], 0.97),
            ]),
            // The front left mesa.
            Piece::Mesa(&[
                Cut(0.00, [0.00, 0.02, 0.42, 0.47], 0.88),
                Cut(0.17, [0.00, 0.02, 0.43, 0.49], 0.96),
                Cut(0.33, [0.00, 0.05, 0.41, 0.48], 0.92),
                Cut(0.50, [0.08, 0.14, 0.36, 0.43], 0.86),
            ]),
        ],
        Kind::TwinRidge => &[
            // The left mesa.
            Piece::Mesa(&[
                Cut(0.00, [0.10, 0.15, 0.34, 0.41], 0.90),
                Cut(0.19, [0.14, 0.20, 0.39, 0.45], 0.98),
                Cut(0.37, [0.00, 0.06, 0.37, 0.43], 0.92),
                Cut(0.52, [0.00, 0.05, 0.33, 0.40], 0.96),
                Cut(0.72, [0.08, 0.13, 0.34, 0.40], 0.90),
                Cut(0.86, [0.03, 0.09, 0.31, 0.37], 1.00),
                Cut(1.00, [0.00, 0.06, 0.29, 0.35], 0.95),
            ]),
            // The right mesa, widest at its front shoulder.
            Piece::Mesa(&[
                Cut(0.00, [0.45, 0.51, 0.73, 0.80], 0.91),
                Cut(0.18, [0.47, 0.53, 0.86, 0.93], 0.99),
                Cut(0.33, [0.46, 0.53, 0.93, 1.00], 0.94),
                Cut(0.53, [0.43, 0.49, 0.81, 0.88], 1.00),
                Cut(0.70, [0.45, 0.52, 0.77, 0.84], 0.90),
                Cut(0.86, [0.44, 0.51, 0.80, 0.87], 0.97),
                Cut(1.00, [0.43, 0.49, 0.84, 0.90], 0.93),
            ]),
        ],
        // Nothing stands under the span between the two buttes.
        Kind::NaturalBridge => &[
            // The big butte and its tail, which falls away to the front.
            Piece::Mesa(&[
                Cut(0.00, [0.13, 0.18, 0.27, 0.33], 0.14),
                Cut(0.18, [0.09, 0.16, 0.31, 0.39], 0.48),
                Cut(0.36, [0.14, 0.20, 0.31, 0.40], 0.82),
                Cut(0.48, [0.00, 0.11, 0.38, 0.47], 1.00),
                Cut(0.64, [0.00, 0.08, 0.45, 0.49], 0.99),
                Cut(0.81, [0.07, 0.16, 0.40, 0.51], 1.00),
                Cut(0.99, [0.27, 0.31, 0.37, 0.43], 0.94),
            ]),
            // The smaller butte.
            Piece::Mesa(&[
                Cut(0.40, [0.79, 0.83, 0.90, 0.95], 0.95),
                Cut(0.53, [0.72, 0.76, 0.95, 1.00], 1.00),
                Cut(0.68, [0.70, 0.72, 0.95, 1.00], 0.98),
                Cut(0.82, [0.72, 0.78, 0.93, 0.99], 1.00),
                Cut(0.93, [0.79, 0.83, 0.88, 0.93], 0.94),
            ]),
            Piece::Span {
                from: 0.43,
                to: 0.74,
                q: 0.64,
                half: 0.028,
                top: 0.97,
            },
        ],
    }
}

/// The plan point of the shares `p` and `q` at height share `t`.
fn point(b: Box3, p: f32, q: f32, t: f32) -> [f32; 3] {
    b.point_at([1.0 - p, t, q])
}

/// The most a fine mesa leaves between two cuts, as a share of the box's `q` side.
const SPACING: f32 = 0.09;
/// How far the end rims stand in from the end feet, as a share of the box's `q` side.
const END_SLOPE: f32 = 0.045;
/// The most the seed moves a wall point across a mesa, as a share of the box's `p` side.
const JITTER: f32 = 0.014;
/// The least and greatest height of the break between talus and cliff, as shares of the rim's.
const BREAK: [f32; 2] = [0.22, 0.52];
/// The least and greatest run the cliff above that break takes back, so the talus below it
/// lies flatter.
const CLIFF_RUN: [f32; 2] = [0.20, 0.42];
/// The most the seed drops a point of a mesa's top below its rim, as a share of the rim's height.
const ROUGH: f32 = 0.07;
/// The plan direction of the sun the facet shades are painted for.
const SUN: [f32; 2] = [0.6, 0.8];

/// Brown to olive-brown rock from the face the sun strikes to the face turned away: a likeness
/// ramp of island entries picked by eye, as the island palette draws `swatch::OCHRE` pink or
/// olive.
/// A film draws these by entry and darkens them, which turns many brown entries red (the rust
/// ramp 129-135) or blue-grey (the slate ramp 144-159 and the darkest olives).
const ROCK: [Colour; 3] = [
    Colour::hex(0xbc_93_6f),
    Colour::hex(0x98_71_4f),
    Colour::hex(0x75_71_45),
];
/// The weathered tones of a mesa's top, mixed facet by facet: brown with a little olive.
const TOP: [Colour; 2] = [ROCK[1], ROCK[2]];

/// The step down [`ROCK`] for a face looking out along the plan direction `out`: the sun stands
/// toward `+x` and `+z`.
fn shade(out: [f32; 2]) -> usize {
    let toward = (out[0] * SUN[0] + out[1] * SUN[1]) / out[0].hypot(out[1]).max(f32::EPSILON);
    match toward {
        t if t > 0.4 => 0,
        t if t > -0.4 => 1,
        _ => 2,
    }
}

/// [`ROCK`] at `step`, the darkest past its end.
fn rock(step: usize) -> Colour {
    ROCK.get(step).copied().unwrap_or(ROCK[2])
}

/// One of [`TOP`], drawn by `rng`.
fn weathered(rng: &mut Rng) -> Colour {
    let [most, few] = TOP;
    if rng.range(0.0, 1.0) < 0.8 { most } else { few }
}

impl Piece {
    /// The piece's model: a mesa coarse unless `fine`.
    fn model(self, b: Box3, rng: &mut Rng, fine: bool) -> Model {
        match self {
            Self::Mesa(drawn) => mesa(b, drawn, rng, fine),
            Self::Span {
                from,
                to,
                q,
                half,
                top,
            } => {
                let a = point(b, from, q - half, top);
                let c = point(b, to, q + half, top);
                let mut span = Model::new();
                span.add(
                    Solid::sloped_slab(
                        SlopeAxis::X,
                        [a[0], c[0]],
                        [a[2], c[2]],
                        [a[1], a[1]],
                        0.07 * b.height(),
                    ),
                    ROCK[0],
                    Look::Flat,
                );
                span
            }
        }
    }
}

/// `drawn`, with cuts added between them when `fine`, so none are further apart than
/// [`SPACING`].
fn cuts(drawn: &[Cut], fine: bool) -> Vec<Cut> {
    let mut out: Vec<Cut> = drawn.first().copied().into_iter().collect();
    for pair in drawn.windows(2) {
        let &[a, c] = pair else { continue };
        let parts: u16 = match () {
            () if !fine => 1,
            () => (1..20)
                .find(|&n| (c.0 - a.0) <= f32::from(n) * SPACING)
                .unwrap_or(20),
        };
        for n in 1..parts {
            let share = f32::from(n) / f32::from(parts);
            let mix = |x: f32, y: f32| x + (y - x) * share;
            let [a0, a1, a2, a3] = a.1;
            let [c0, c1, c2, c3] = c.1;
            out.push(Cut(
                mix(a.0, c.0),
                [mix(a0, c0), mix(a1, c1), mix(a2, c2), mix(a3, c3)],
                mix(a.2, c.2),
            ));
        }
        out.push(c);
    }
    out
}

/// One side of a cut: its foot, the break between talus and cliff, and its rim.
type Column = [[f32; 3]; 3];

/// The mesa through `drawn`: walls of talus and cliff all round it, broken at uneven heights,
/// and a rough top in mixed weathered tones. A coarse one has bare walls and only its drawn cuts.
fn mesa(b: Box3, drawn: &[Cut], rng: &mut Rng, fine: bool) -> Model {
    let cuts = cuts(drawn, fine);
    let last = cuts.len().saturating_sub(1);
    let mut left: Vec<Column> = Vec::new();
    let mut right: Vec<Column> = Vec::new();
    let mut spine: Vec<[f32; 3]> = Vec::new();
    for (i, cut) in cuts.iter().enumerate() {
        let inset = match i {
            0 => END_SLOPE,
            i if i == last => -END_SLOPE,
            _ => 0.0,
        };
        let &Cut(q, [lf, lr, rr, rf], top) = cut;
        let mut column = |foot: f32, rim: f32| -> Column {
            let mut moved = |p: f32| (p + rng.range(-JITTER, JITTER)).clamp(0.0, 1.0);
            let (foot, rim) = (moved(foot), moved(rim));
            let high = rng.range(BREAK[0], BREAK[1]);
            let run = rng.range(CLIFF_RUN[0], CLIFF_RUN[1]);
            let mix = |share: f32| {
                point(
                    b,
                    foot + (rim - foot) * share,
                    q + inset * share,
                    top * high,
                )
            };
            let crest = point(b, rim, q + inset, top * (1.0 - rng.range(0.0, ROUGH)));
            [point(b, foot, q, 0.0), mix(1.0 - run), crest]
        };
        let (l, r) = (column(lf, lr), column(rf, rr));
        let middle = lr + (rr - lr) * rng.range(0.3, 0.7);
        spine.push(point(
            b,
            middle,
            q + inset,
            top * (1.0 - rng.range(0.0, 2.0 * ROUGH)),
        ));
        left.push(l);
        right.push(r);
    }

    let mut model = Model::new();
    walls(&left, &right, rng, fine, &mut model);
    for i in 0..last {
        for side in [&left, &right] {
            let (Some(a), Some(c), Some(&m), Some(&n)) =
                (side.get(i), side.get(i + 1), spine.get(i), spine.get(i + 1))
            else {
                continue;
            };
            for corners in [[a[2], c[2], n], [a[2], n, m]] {
                model.add(
                    facing(&corners, [0.0, 1.0, 0.0]),
                    weathered(rng),
                    Look::Flat,
                );
            }
        }
    }
    model
}

/// Adds the walls round the mesa whose two sides are `left` and `right`.
fn walls(left: &[Column], right: &[Column], rng: &mut Rng, fine: bool, model: &mut Model) {
    // Once round the mesa: up the left side, then back down the right.
    let ring: Vec<Column> = left.iter().chain(right.iter().rev()).copied().collect();
    for (k, (&a, &c)) in ring.iter().zip(ring.iter().cycle().skip(1)).enumerate() {
        // Square to the wall's foot and away from the mesa, which lies to the foot's right
        // going this way round.
        let out = [c[0][2] - a[0][2], 0.0, a[0][0] - c[0][0]];
        let step = shade([out[0], out[2]]);
        let bands: &[[usize; 2]] = if fine { &[[0, 1], [1, 2]] } else { &[[0, 2]] };
        for (band, &[low, high]) in bands.iter().enumerate() {
            let (Some(&d), Some(&e), Some(&f), Some(&g)) =
                (a.get(low), c.get(low), c.get(high), a.get(high))
            else {
                continue;
            };
            // The diagonal turns about from wall to wall, so no crease runs on round the mesa.
            let halves = if (k + band) % 2 == 0 {
                [[d, e, f], [d, f, g]]
            } else {
                [[d, e, g], [e, f, g]]
            };
            for corners in halves {
                // Now and then a slab a tone off its wall, as broken rock is.
                let off = match () {
                    () if rng.range(0.0, 1.0) >= 0.18 => step,
                    () if step < 2 => step + 1,
                    () => step - 1,
                };
                model.add(facing(&corners, out), rock(off), Look::Flat);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    /// The box every sample row fills, or nearly: 512 x 100 x 512 m.
    const TILE: [f32; 3] = [512.0, 100.0, 512.0];

    const KINDS: [Kind; 3] = [Kind::Quartered, Kind::TwinRidge, Kind::NaturalBridge];

    /// `kind`'s triangles at `seed`, unstretched: `x` and `z` about the centre.
    fn triangles(kind: Kind, seed: u32) -> Vec<[[f32; 3]; 3]> {
        let site = Site {
            size: TILE,
            seed,
            budget: 780,
        };
        let mut m = Model::new();
        Canyon::build(&Params { kind }, &site, &mut m);
        m.finish_with(TILE, FitMode::Exact)
            .triangles
            .iter()
            .map(|(tri, _)| *tri)
            .collect()
    }

    /// The heights, in shares of the box height, at which the plumb line through the shares `p`
    /// and `q` meets `triangles`.
    fn heights_at(triangles: &[[[f32; 3]; 3]], p: f32, q: f32) -> Vec<f32> {
        let b = Box3::from_size(TILE).expect("a valid box");
        let [x, _, z] = point(b, p, q, 0.0);
        triangles
            .iter()
            .filter_map(|[a, c, d]| {
                let area = (c[0] - a[0]) * (d[2] - a[2]) - (d[0] - a[0]) * (c[2] - a[2]);
                if area.abs() < 1e-3 {
                    return None;
                }
                let u = ((x - a[0]) * (d[2] - a[2]) - (d[0] - a[0]) * (z - a[2])) / area;
                let v = ((c[0] - a[0]) * (z - a[2]) - (x - a[0]) * (c[2] - a[2])) / area;
                (u >= 0.0 && v >= 0.0 && u + v <= 1.0)
                    .then(|| (a[1] + u * (c[1] - a[1]) + v * (d[1] - a[1])) / TILE[1])
            })
            .collect()
    }

    /// The top of the rock at the shares `p` and `q`, in shares of the box height.
    fn height_at(triangles: &[[[f32; 3]; 3]], p: f32, q: f32) -> f32 {
        heights_at(triangles, p, q).into_iter().fold(0.0, f32::max)
    }

    #[test]
    fn canyon_fills_its_box_within_its_budget() {
        check_recipe::<Canyon>(
            &[
                recipe_case("0x0479", "{ kind = \"quartered\" }"),
                recipe_case("0x048A", "{ kind = \"twin_ridge\" }"),
                recipe_case("0x0499", "{ kind = \"natural_bridge\" }"),
            ],
            &[(68, 1), (59, 1), (78, 1)],
            CheckOpts {
                fit: FitMode::Stretch,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn gorges_stay_open() {
        let gaps: [(Kind, [f32; 2]); 6] = [
            (Kind::Quartered, [0.505, 0.25]),
            (Kind::Quartered, [0.495, 0.83]),
            (Kind::Quartered, [0.25, 0.515]),
            (Kind::TwinRidge, [0.415, 0.52]),
            (Kind::TwinRidge, [0.405, 0.86]),
            (Kind::NaturalBridge, [0.60, 0.40]),
        ];
        for seed in [1, 7, 0x0479] {
            for (kind, [p, q]) in gaps {
                let top = height_at(&triangles(kind, seed), p, q);
                assert!(
                    top < 0.3,
                    "{kind:?} has rock {top} high in its gorge at {p}, {q}"
                );
            }
        }
    }

    #[test]
    fn the_long_gorged_tiles_are_mostly_rock() {
        const SIDE: u16 = 40;
        for kind in [Kind::Quartered, Kind::TwinRidge] {
            let tris = triangles(kind, 7);
            let share = |i: u16| (f32::from(i) + 0.5) / f32::from(SIDE);
            let high = (0..SIDE)
                .flat_map(|i| (0..SIDE).map(move |j| (share(i), share(j))))
                .filter(|&(p, q)| height_at(&tris, p, q) > 0.5)
                .count();
            let cover =
                f64::from(u32::try_from(high).expect("a small count")) / f64::from(SIDE * SIDE);
            assert!(
                cover > 0.55,
                "{kind:?} stands over half height on only {cover}"
            );
        }
    }

    #[test]
    fn the_natural_bridge_spans_a_gap() {
        let tris = triangles(Kind::NaturalBridge, 0x0499);
        for p in [0.44, 0.73] {
            let top = height_at(&tris, p, 0.64);
            assert!(top > 0.85, "the span ends {top} high at {p}");
        }
        let under = heights_at(&tris, 0.60, 0.64);
        assert!(
            under.iter().all(|&t| !(0.05..0.80).contains(&t)),
            "something stands under the span: {under:?}"
        );
    }

    #[test]
    fn a_small_budget_keeps_every_mass() {
        for kind in KINDS {
            let mut m = Model::new();
            let site = Site {
                size: TILE,
                seed: 7,
                budget: Canyon::FLOOR,
            };
            Canyon::build(&Params { kind }, &site, &mut m);
            let tris: Vec<_> = m
                .finish_with(TILE, FitMode::Exact)
                .triangles
                .iter()
                .map(|(tri, _)| *tri)
                .collect();
            for piece in pieces(kind) {
                let Piece::Mesa(drawn) = piece else {
                    continue;
                };
                let Cut(q, [_, left, right, _], top) = drawn[drawn.len() / 2];
                let p = f32::midpoint(left, right);
                if top > 0.5 {
                    assert!(
                        height_at(&tris, p, q) > 0.5,
                        "{kind:?} drops the mesa at {p}, {q}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_seed_moves_the_jitter_only() {
        let b = Box3::from_size(TILE).expect("a valid box");
        for kind in KINDS {
            assert_ne!(
                triangles(kind, 1),
                triangles(kind, 2),
                "{kind:?}: the seed changes nothing"
            );
            for piece in pieces(kind) {
                // Each piece alone: the middle of its plan and its height.
                let [one, two] = [1, 2].map(|seed| {
                    let m = piece.model(b, &mut Rng::new(seed, "rock"), true);
                    let bounds = m.bounds().expect("a piece has geometry");
                    let (lo, hi) = (bounds.min(), bounds.max());
                    [
                        f32::midpoint(lo[0], hi[0]),
                        f32::midpoint(lo[2], hi[2]),
                        hi[1],
                    ]
                });
                assert!(
                    (one[0] - two[0]).hypot(one[1] - two[1]) < 0.03 * TILE[0],
                    "{piece:?} wanders from {one:?} to {two:?}"
                );
                assert!(
                    (one[2] - two[2]).abs() < ROUGH * TILE[1],
                    "{piece:?} changes height"
                );
            }
        }
    }
}
