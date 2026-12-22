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
    /// Two buttes, one with a falling tail, joined over a gap by a grey haunched arch.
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
        let mut rng = site.rng("rock");
        let mut budget = site.budget();
        for piece in pieces(p.kind) {
            m.try_add(&mut budget, piece.model(bounds, &mut rng));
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
    /// A grey haunched arch along `p` across the gap from `from` to `to` at `q`, `half` of the
    /// box's `q` side either side: a level deck, a sloped haunch at each end and a jamb against
    /// each wall down to the ground.
    Span {
        from: f32,
        to: f32,
        q: f32,
        half: f32,
    },
}

/// The pieces of `kind`.
const fn pieces(kind: Kind) -> &'static [Piece] {
    match kind {
        Kind::Quartered => &[
            // The long right-hand mesa.
            Piece::Mesa(&[
                Cut(0.00, [0.50, 0.57, 0.86, 0.93], 1.00),
                Cut(0.18, [0.52, 0.59, 0.91, 1.00], 1.00),
                Cut(0.36, [0.51, 0.60, 0.89, 0.97], 1.00),
                Cut(0.52, [0.45, 0.53, 0.84, 0.92], 1.00),
                Cut(0.69, [0.44, 0.51, 0.93, 1.00], 1.00),
                Cut(0.85, [0.51, 0.57, 0.94, 1.00], 1.00),
                Cut(1.00, [0.63, 0.68, 0.86, 0.91], 1.00),
            ]),
            // The back left mesa.
            Piece::Mesa(&[
                Cut(0.53, [0.05, 0.10, 0.32, 0.39], 1.00),
                Cut(0.69, [0.01, 0.06, 0.37, 0.43], 1.00),
                Cut(0.85, [0.00, 0.05, 0.42, 0.48], 1.00),
                Cut(1.00, [0.00, 0.05, 0.50, 0.57], 1.00),
            ]),
            // The front left mesa.
            Piece::Mesa(&[
                Cut(0.00, [0.00, 0.02, 0.42, 0.47], 1.00),
                Cut(0.17, [0.00, 0.02, 0.43, 0.49], 1.00),
                Cut(0.33, [0.00, 0.05, 0.41, 0.48], 1.00),
                Cut(0.50, [0.08, 0.14, 0.36, 0.43], 1.00),
            ]),
        ],
        Kind::TwinRidge => &[
            // The left mesa.
            Piece::Mesa(&[
                Cut(0.00, [0.10, 0.15, 0.34, 0.41], 1.00),
                Cut(0.19, [0.14, 0.20, 0.39, 0.45], 1.00),
                Cut(0.37, [0.00, 0.06, 0.37, 0.43], 1.00),
                Cut(0.52, [0.00, 0.05, 0.33, 0.40], 1.00),
                Cut(0.72, [0.08, 0.13, 0.34, 0.40], 1.00),
                Cut(0.86, [0.03, 0.09, 0.31, 0.37], 1.00),
                Cut(1.00, [0.00, 0.06, 0.29, 0.35], 1.00),
            ]),
            // The right mesa, widest at its front shoulder.
            Piece::Mesa(&[
                Cut(0.00, [0.45, 0.51, 0.73, 0.80], 1.00),
                Cut(0.18, [0.47, 0.53, 0.86, 0.93], 1.00),
                Cut(0.33, [0.46, 0.53, 0.93, 1.00], 1.00),
                Cut(0.53, [0.43, 0.49, 0.81, 0.88], 1.00),
                Cut(0.70, [0.45, 0.52, 0.77, 0.84], 1.00),
                Cut(0.86, [0.44, 0.51, 0.80, 0.87], 1.00),
                Cut(1.00, [0.43, 0.49, 0.84, 0.90], 1.00),
            ]),
        ],
        // Nothing stands under the span between the two buttes.
        Kind::NaturalBridge => &[
            // The big butte and its tail, which falls away to the front.
            Piece::Mesa(&[
                Cut(0.00, [0.13, 0.18, 0.27, 0.33], 0.14),
                Cut(0.18, [0.09, 0.16, 0.31, 0.39], 0.48),
                Cut(0.36, [0.14, 0.20, 0.31, 0.40], 0.82),
                Cut(0.48, [0.00, 0.11, 0.50, 0.50], 1.00),
                Cut(0.64, [0.00, 0.08, 0.52, 0.52], 1.00),
                Cut(0.81, [0.07, 0.16, 0.50, 0.50], 1.00),
                Cut(0.99, [0.27, 0.31, 0.37, 0.43], 1.00),
            ]),
            // The smaller butte.
            Piece::Mesa(&[
                Cut(0.40, [0.79, 0.83, 0.90, 0.95], 1.00),
                Cut(0.53, [0.70, 0.70, 0.95, 1.00], 1.00),
                Cut(0.68, [0.69, 0.69, 0.95, 1.00], 1.00),
                Cut(0.82, [0.70, 0.70, 0.93, 0.99], 1.00),
                Cut(0.93, [0.79, 0.83, 0.88, 0.93], 1.00),
            ]),
            Piece::Span {
                from: 0.52,
                to: 0.69,
                q: 0.64,
                half: 0.028,
            },
        ],
    }
}

/// The plan point of the shares `p` and `q` at height share `t`.
fn point(b: Box3, p: f32, q: f32, t: f32) -> [f32; 3] {
    b.point_at([1.0 - p, t, q])
}

/// How far the end rims stand in from the end feet, as a share of the box's `q` side.
const END_SLOPE: f32 = 0.045;
/// The most the seed moves a wall point across a mesa, as a share of the box's `p` side.
const JITTER: f32 = 0.014;
/// The plan direction of the sun the two wall tones are picked for.
const SUN: [f32; 2] = [0.6, 0.8];

/// The rock of a wall that faces the sun and of one turned away: two island entries picked by
/// eye, as the island palette draws `swatch::OCHRE` pink or olive.
/// A film draws these by entry and darkens them, which turns the olives and many browns green or
/// blue-grey; these two and [`TOP`] drew brown in the sample's film frames.
const WALL: [Colour; 2] = [Colour::hex(0xbc_93_6f), Colour::hex(0x85_62_49)];
/// The one dark brown of every level top.
const TOP: Colour = Colour::hex(0x77_55_3c);
/// The bridge's grey stone.
const BRIDGE: Colour = Colour::hex(0x9a_94_90);

/// The bridge's deck top, its underside and its haunches' feet, as shares of the box height.
const DECK_TOP: f32 = 0.955;
const DECK_UNDER: f32 = 0.915;
const HAUNCH_FOOT: f32 = 0.84;
/// How far a haunch runs along the deck, a jamb stands into the gap and a jamb is buried in its
/// wall, as shares of the box's `p` side.
const HAUNCH_RUN: f32 = 0.045;
const JAMB: f32 = 0.016;
const BURIED: f32 = 0.022;

/// The [`WALL`] tone of a face looking out along the plan direction `out`: the sun stands
/// toward `+x` and `+z`.
fn wall_tone(out: [f32; 2]) -> Colour {
    let [lit, shaded] = WALL;
    if out[0] * SUN[0] + out[1] * SUN[1] > 0.0 {
        lit
    } else {
        shaded
    }
}

impl Piece {
    /// The piece's model.
    fn model(self, b: Box3, rng: &mut Rng) -> Model {
        match self {
            Self::Mesa(cuts) => mesa(b, cuts, rng),
            Self::Span { from, to, q, half } => arch(b, [from, to], q, half),
        }
    }
}

/// The haunched arch across the gap between the shares `ends` of `p`, at `q`.
fn arch(b: Box3, [from, to]: [f32; 2], q: f32, half: f32) -> Model {
    // The elevation as (p, height) shares, once round from the deck's `from` end.
    let outline = [
        [from - BURIED, DECK_TOP],
        [to + BURIED, DECK_TOP],
        [to + BURIED, 0.0],
        [to - JAMB, 0.0],
        [to - JAMB, HAUNCH_FOOT],
        [to - JAMB - HAUNCH_RUN, DECK_UNDER],
        [from + JAMB + HAUNCH_RUN, DECK_UNDER],
        [from + JAMB, HAUNCH_FOOT],
        [from + JAMB, 0.0],
        [from - BURIED, 0.0],
    ];
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[p, t]| {
            let [x, y, _] = point(b, p, q, t);
            [x, y]
        })
        .collect();
    let span = point(b, from, q - half, 0.0)[2]..point(b, from, q + half, 0.0)[2];
    let mut model = Model::new();
    if let Ok(profile) = Profile::poly(&points)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Z, span, Caps::Both)
    {
        model.add(solid, BRIDGE, Look::Flat);
    }
    model
}

/// One side of a cut: its foot and its rim.
type Column = [[f32; 3]; 2];

/// The mesa through `cuts`: a broad sloping wall all round it and a top in one dark tone, where
/// it falls away in wall rock.
fn mesa(b: Box3, cuts: &[Cut], rng: &mut Rng) -> Model {
    let last = cuts.len().saturating_sub(1);
    let mut left: Vec<Column> = Vec::new();
    let mut right: Vec<Column> = Vec::new();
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
            [point(b, foot, q, 0.0), point(b, rim, q + inset, top)]
        };
        let (l, r) = (column(lf, lr), column(rf, rr));
        left.push(l);
        right.push(r);
    }

    let mut model = Model::new();
    walls(&left, &right, &mut model);
    for (i, pair) in cuts.windows(2).enumerate() {
        let (Some(&[_, a]), Some(&[_, c]), Some(&[_, m]), Some(&[_, n])) =
            (left.get(i), left.get(i + 1), right.get(i), right.get(i + 1))
        else {
            continue;
        };
        let level = pair.iter().all(|cut| cut.2 >= 1.0);
        let tone = if level { TOP } else { WALL[0] };
        for corners in [[a, c, n], [a, n, m]] {
            model.add(facing(&corners, [0.0, 1.0, 0.0]), tone, Look::Flat);
        }
    }
    model
}

/// Adds the walls round the mesa whose two sides are `left` and `right`.
fn walls(left: &[Column], right: &[Column], model: &mut Model) {
    // Once round the mesa: up the left side, then back down the right.
    let ring: Vec<Column> = left.iter().chain(right.iter().rev()).copied().collect();
    for (&[low, high], &[next_low, next_high]) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        // Square to the wall's foot and away from the mesa, which lies to the foot's right
        // going this way round.
        let out = [next_low[2] - low[2], 0.0, low[0] - next_low[0]];
        let tone = wall_tone([out[0], out[2]]);
        for corners in [[low, next_low, next_high], [low, next_high, high]] {
            model.add(facing(&corners, out), tone, Look::Flat);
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
            (Kind::NaturalBridge, [0.61, 0.40]),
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
        for p in [0.53, 0.605, 0.68] {
            let top = height_at(&tris, p, 0.64);
            assert!(top > 0.9, "the deck is {top} high at {p}");
        }
        let under = heights_at(&tris, 0.605, 0.64);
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
                    let m = piece.model(b, &mut Rng::new(seed, "rock"));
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
                assert!((one[2] - two[2]).abs() < 1e-3, "{piece:?} changes height");
            }
        }
    }
}
