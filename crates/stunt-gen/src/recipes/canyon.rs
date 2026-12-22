//! Desert canyon tiles (#2332): knife-crested rock ridges and banded flat-topped buttes on a
//! wide, low tile, with open gorges between them.
//!
//! Each kind is a table of pieces in shares of its box, as a prop sheet's top view draws it:
//! `p` runs left to right and `q` bottom to top, so `x = 1 - p` and `z = q`.
//! Heights are shares of the box height, and every value is chosen by eye.

use core::f32::consts::TAU;

use serde::Deserialize;

use crate::parts::ramp::{Bank, Flanks, Station, bank};
use crate::prelude::*;
use crate::solid::facing;

/// The canyon recipe.
#[derive(Clone, Copy, Debug)]
pub struct Canyon;

/// Which canyon tile a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A block of rock split into four masses by a straight gorge and a jogging cross gorge.
    Quartered,
    /// Two long zigzag ridges with a gorge between them and a shoulder spur at one end.
    TwinRidge,
    /// Two buttes joined at the top by a thin rock bridge over a gap, one with a crested tail.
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
        let mut budget = site.budget();
        let mut rng = site.rng("rock");
        for piece in pieces(p.kind) {
            piece.add(bounds, &mut rng, &mut budget, m);
        }
    }
}

/// One piece of a tile, in shares of its box.
#[derive(Clone, Copy, Debug)]
enum Piece {
    /// A knife-crested ridge through `path`'s `[p, q, top]` stations, its foot `foot` of the
    /// box's shorter side from the crest at its highest station.
    Ridge {
        path: &'static [[f32; 3]],
        foot: f32,
    },
    /// A banded flat-topped butte of `sides` corners about `at`, its foot radii `radii` of the
    /// box's `p` and `q` sides, its caprock `top` high.
    Butte {
        at: [f32; 2],
        radii: [f32; 2],
        sides: usize,
        top: f32,
    },
    /// A low fallen block with a broken top.
    Boulder {
        at: [f32; 2],
        radii: [f32; 2],
        top: f32,
    },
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

/// The pieces of `kind`, outline pieces first, so a small budget drops detail.
const fn pieces(kind: Kind) -> &'static [Piece] {
    match kind {
        // Gorges between the two buttes, and either side of the first ridge.
        Kind::Quartered => &[
            Piece::Butte {
                at: [0.21, 0.24],
                radii: [0.22, 0.24],
                sides: 7,
                top: 0.80,
            },
            Piece::Butte {
                at: [0.22, 0.80],
                radii: [0.20, 0.20],
                sides: 7,
                top: 0.95,
            },
            Piece::Ridge {
                path: &[
                    [0.70, 0.03, 0.55],
                    [0.64, 0.24, 0.80],
                    [0.58, 0.48, 1.0],
                    [0.66, 0.70, 0.66],
                    [0.66, 0.96, 0.85],
                ],
                foot: 0.17,
            },
            Piece::Ridge {
                path: &[
                    [0.89, 0.08, 0.45],
                    [0.93, 0.34, 0.75],
                    [0.88, 0.58, 0.85],
                    [0.83, 0.90, 0.65],
                ],
                foot: 0.11,
            },
            // A fallen block in the cross gorge.
            Piece::Boulder {
                at: [0.41, 0.63],
                radii: [0.05, 0.06],
                top: 0.35,
            },
        ],
        Kind::TwinRidge => &[
            Piece::Ridge {
                path: &[
                    [0.20, 0.02, 0.60],
                    [0.29, 0.29, 1.0],
                    [0.21, 0.45, 0.62],
                    [0.16, 0.64, 0.92],
                    [0.23, 0.98, 0.70],
                ],
                foot: 0.18,
            },
            Piece::Ridge {
                path: &[
                    [0.64, 0.02, 0.50],
                    [0.56, 0.36, 0.95],
                    [0.66, 0.54, 0.62],
                    [0.69, 0.72, 1.0],
                    [0.60, 0.98, 0.75],
                ],
                foot: 0.19,
            },
            // The shoulder spur.
            Piece::Butte {
                at: [0.90, 0.23],
                radii: [0.09, 0.17],
                sides: 7,
                top: 0.55,
            },
            // A fallen block in the gorge.
            Piece::Boulder {
                at: [0.42, 0.86],
                radii: [0.04, 0.05],
                top: 0.28,
            },
        ],
        // Nothing stands under the span between the two buttes.
        Kind::NaturalBridge => &[
            Piece::Butte {
                at: [0.25, 0.65],
                radii: [0.23, 0.23],
                sides: 9,
                top: 1.0,
            },
            Piece::Butte {
                at: [0.81, 0.65],
                radii: [0.15, 0.19],
                sides: 7,
                top: 1.0,
            },
            Piece::Span {
                from: 0.42,
                to: 0.72,
                q: 0.64,
                half: 0.028,
                top: 0.97,
            },
            // The tail.
            Piece::Ridge {
                path: &[[0.26, 0.52, 0.90], [0.20, 0.28, 0.62], [0.24, 0.03, 0.35]],
                foot: 0.16,
            },
        ],
    }
}

/// The plan point of the shares `p` and `q` at height share `t`.
fn point(b: Box3, p: f32, q: f32, t: f32) -> [f32; 3] {
    b.point_at([1.0 - p, t, q])
}

/// Half a knife edge's width, as a share of the box's shorter side.
const CREST_HALF: f32 = 0.01;
/// The share of a ridge's foot that its cliff reaches; the talus reaches the whole of it.
const CLIFF_REACH: f32 = 0.55;
/// The height of a ridge's talus where it leaves the crest line, as a share of the crest's.
const TALUS_HEIGHT: f32 = 0.45;
/// The least height of a ridge's end, as a share of the box height.
const LIP: f32 = 0.02;
/// The most the seed moves an inner ridge station, as a share of the box's sides.
const WANDER: f32 = 0.015;
/// How far every other corner of a butte juts out, and the ones between draw in.
const JAG: f32 = 0.17;
/// The most the seed scales a butte's corner radius, either way.
const RUGGED: f32 = 0.12;
/// The most the seed lifts or drops a butte's inner ring at a corner, as a share of its height.
const WAVY: f32 = 0.07;
/// The most the seed widens or narrows a ridge's flank at a station, either way.
const RAGGED: f32 = 0.3;
/// The plan direction of the sun the facet shades are painted for.
const SUN: [f32; 2] = [0.6, 0.8];

/// Sandstone from the face the sun strikes to the face turned away: a likeness ramp, as the
/// island palette draws `swatch::OCHRE` and its darker shades pink or olive.
/// None of these snaps to the slate entries 144-159, which the modern look draws as blue steel.
const ROCK: [Colour; 4] = [
    Colour::hex(0xc2_a2_72),
    Colour::hex(0xaa_90_60),
    Colour::hex(0x97_74_4c),
    Colour::hex(0x8a_69_45),
];
/// A butte's weathered top, darker than its sunlit walls.
const CAP: Colour = Colour::hex(0x8a_69_45);
/// The dark band of rock under a butte's top.
const STRATA: Colour = Colour::hex(0x8a_66_40);

/// What a butte's side is painted: a step down [`ROCK`] from the shade it faces, or [`STRATA`].
#[derive(Clone, Copy, Debug)]
enum Paint {
    /// The rock ramp, started this many steps down.
    Rock(usize),
    /// The dark band.
    Strata,
}

/// A butte's outline rings from the ground up, each a radius share of its own and a height
/// share of its top, and the paint of each tier between two rings.
#[derive(Clone, Copy, Debug)]
struct Tiers {
    rings: &'static [[f32; 2]],
    paints: &'static [Paint],
}

/// Talus, cliff, a dark band and a steep brow, narrow enough from above to read as one rock.
const BANDED: Tiers = Tiers {
    rings: &[
        [1.08, 0.0],
        [0.87, 0.30],
        [0.82, 0.62],
        [0.79, 0.72],
        [0.73, 1.0],
    ],
    paints: &[
        Paint::Rock(1),
        Paint::Rock(0),
        Paint::Strata,
        Paint::Rock(0),
    ],
};
/// The two tiers a butte draws when its budget cannot pay four.
const PLAIN: Tiers = Tiers {
    rings: &[[1.08, 0.0], [0.87, 0.30], [0.73, 1.0]],
    paints: &[Paint::Rock(1), Paint::Rock(0)],
};
/// A boulder's one tier.
const BOULDER: Tiers = Tiers {
    rings: &[[1.00, 0.0], [0.55, 1.0]],
    paints: &[Paint::Rock(0)],
};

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
    ROCK.get(step).copied().unwrap_or(ROCK[3])
}

impl Piece {
    /// Adds the piece to `m` when `budget` can pay for it.
    fn add(self, b: Box3, rng: &mut Rng, budget: &mut Budget, m: &mut Model) {
        match self {
            Self::Ridge { path, foot } => {
                let mut bare = rng.clone();
                if !m.try_add(budget, ridge(b, path, foot, rng, true)) {
                    m.try_add(budget, ridge(b, path, foot, &mut bare, false));
                }
            }
            Self::Butte {
                at,
                radii,
                sides,
                top,
            } => {
                let outline = outline(b, at, radii, sides, rng);
                if !m.try_add(budget, butte(b, &outline, top, BANDED)) {
                    m.try_add(budget, butte(b, &outline, top, PLAIN));
                }
            }
            Self::Boulder { at, radii, top } => {
                let outline = outline(b, at, radii, 5, rng);
                m.try_add(budget, butte(b, &outline, top, BOULDER));
            }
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
                m.try_add(budget, span);
            }
        }
    }
}

/// The ridge through `path`, its inner stations moved a little by `rng`: on each side a steep
/// cliff over a low talus slope, both [`bank`]s built straight and then bent onto the path with
/// mitred joints, so a turn leaves no notch.
fn ridge(b: Box3, path: &[[f32; 3]], foot: f32, rng: &mut Rng, talus: bool) -> Model {
    let side = b.width().min(b.length());
    let height = b.height();
    let last = path.len().saturating_sub(1);
    let highest = path.iter().map(|s| s[2]).fold(0.0, f32::max);
    let spine: Vec<([f32; 2], f32)> = path
        .iter()
        .enumerate()
        .map(|(i, &[p, q, t])| {
            let mut wander = || {
                if i == 0 || i == last {
                    0.0
                } else {
                    rng.range(-WANDER, WANDER)
                }
            };
            let (dp, dq) = (wander(), wander());
            let at = point(b, p + dp, q + dq, 0.0);
            ([at[0], at[2]], t * height)
        })
        .collect();
    // How far each station's flanks reach, to its left and to its right.
    let ragged: Vec<[f32; 2]> = spine
        .iter()
        .map(|_| [0, 1].map(|_| 1.0 + rng.range(-RAGGED, RAGGED)))
        .collect();
    let along = distances(&spine);
    let mitres = mitres(&spine);
    let half_top = CREST_HALF * side;
    let slope = |reach: f32, high: f32| Bank {
        half_top,
        run: (reach * foot * side - half_top) / (highest * height * high),
        knee: 0.0,
        knee_run: 0.0,
        flanks: Flanks::Left,
        lip: LIP * height * high,
    };
    let mut model = Model::new();
    for (hand, flanks, sign) in [(0, Flanks::Left, 1.0f32), (1, Flanks::Right, -1.0)] {
        let mut half = Model::new();
        for (k, pair) in spine.windows(2).enumerate() {
            let &[(a, top_a), (c, top_c)] = pair else {
                continue;
            };
            let dir = [c[0] - a[0], c[1] - a[1]];
            let len = dir[0].hypot(dir[1]);
            if len <= 0.0 {
                continue;
            }
            let out = [sign * dir[1] / len, -sign * dir[0] / len];
            // Every other stretch is a step darker, as broken rock is.
            let step = shade(out) + k % 2;
            let straight = |high: f32| {
                [(k, top_a), (k + 1, top_c)].map(|(i, top)| Station {
                    at: [along.get(i).copied().unwrap_or_default(), 0.0],
                    top: top * high,
                })
            };
            let cliff = Bank {
                flanks,
                ..slope(CLIFF_REACH, 1.0)
            };
            half.push(bank(&straight(1.0), cliff, rock(step)));
            if talus {
                let apron = Bank {
                    flanks,
                    ..slope(1.0, TALUS_HEIGHT)
                };
                half.push(bank(&straight(TALUS_HEIGHT), apron, rock(step + 1)));
            }
        }
        // Straight, `+x` runs along the path and `-z` is its left. Each half stops at the
        // crest line, so the two tops never overlap.
        model.push(half.warp(|[u, y, z]| {
            let i = nearest(&along, u);
            let ([x0, z0], [mx, mz]) = (
                spine.get(i).map_or([0.0; 2], |s| s.0),
                mitres.get(i).copied().unwrap_or_default(),
            );
            let s = sign
                * (-z * sign).max(0.0)
                * ragged.get(i).and_then(|r| r.get(hand)).map_or(1.0, |&r| r);
            [x0 + s * mx, y, z0 + s * mz]
        }));
    }
    model
}

/// Each station's distance along the spine.
fn distances(spine: &[([f32; 2], f32)]) -> Vec<f32> {
    let mut out = vec![0.0];
    let mut total = 0.0;
    for pair in spine.windows(2) {
        if let [(a, _), (c, _)] = pair {
            total += (c[0] - a[0]).hypot(c[1] - a[1]);
            out.push(total);
        }
    }
    out
}

/// The index of the distance in `along` closest to `u`.
fn nearest(along: &[f32], u: f32) -> usize {
    along
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1 - u).abs().total_cmp(&(b.1 - u).abs()))
        .map_or(0, |(i, _)| i)
}

/// At each station, the plan offset of one metre to the left of the spine: along the bisector
/// of its two segments, lengthened so both keep that metre.
fn mitres(spine: &[([f32; 2], f32)]) -> Vec<[f32; 2]> {
    let lefts: Vec<[f32; 2]> = spine
        .windows(2)
        .filter_map(|pair| match pair {
            [(a, _), (c, _)] => {
                let (dx, dz) = (c[0] - a[0], c[1] - a[1]);
                let len = dx.hypot(dz).max(f32::EPSILON);
                Some([dz / len, -dx / len])
            }
            _ => None,
        })
        .collect();
    (0..spine.len())
        .map(|i| {
            let before = lefts.get(i.saturating_sub(1)).or_else(|| lefts.first());
            let after = lefts.get(i).or_else(|| lefts.last());
            let (Some(a), Some(c)) = (before, after) else {
                return [0.0; 2];
            };
            let reach = (1.0 + a[0] * c[0] + a[1] * c[1]).max(0.5);
            [(a[0] + c[0]) / reach, (a[1] + c[1]) / reach]
        })
        .collect()
}

/// A butte's foot: its centre and its corners as plan offsets from it, `[x, z]` pairs in
/// metres, and how far each corner's inner rings ride up or down.
struct Outline {
    centre: [f32; 2],
    corners: Vec<[f32; 2]>,
    waves: Vec<f32>,
}

/// An irregular `sides`-cornered outline about `at`, turned and roughened by `rng`.
fn outline(b: Box3, at: [f32; 2], radii: [f32; 2], sides: usize, rng: &mut Rng) -> Outline {
    let centre = point(b, at[0], at[1], 0.0);
    let n = u16::try_from(sides).unwrap_or(u16::MAX);
    let phase = rng.range(0.0, TAU);
    let corners = (0..n)
        .map(|k| {
            let angle = phase + TAU * f32::from(k) / f32::from(n);
            let jag = if k % 2 == 0 { JAG } else { -JAG };
            let reach = 1.0 + jag + rng.range(-RUGGED, RUGGED);
            [
                reach * radii[0] * b.width() * angle.cos(),
                reach * radii[1] * b.length() * angle.sin(),
            ]
        })
        .collect();
    let waves = core::iter::repeat_with(|| rng.range(-WAVY, WAVY))
        .take(sides)
        .collect();
    Outline {
        centre: [centre[0], centre[2]],
        corners,
        waves,
    }
}

/// The flat top `brink` bounds, `height` up, fanned from its middle as a star-shaped outline
/// needs.
fn cap(brink: &[[f32; 3]], height: f32) -> Solid {
    let n = f32::from(u16::try_from(brink.len().max(1)).unwrap_or(u16::MAX));
    let [x, z] = brink
        .iter()
        .fold([0.0, 0.0], |[x, z], &[cx, _, cz]| [x + cx / n, z + cz / n]);
    let mut solid = Solid::default();
    for (&a, &c) in brink.iter().zip(brink.iter().cycle().skip(1)) {
        solid.append(facing(&[[x, height, z], a, c], [0.0, 1.0, 0.0]));
    }
    solid
}

/// A butte on `outline`, `top` of the box high, drawn in `tiers`: each side two facets a step
/// apart, shaded by the way it faces, and a flat broken top.
fn butte(b: Box3, outline: &Outline, top: f32, tiers: Tiers) -> Model {
    let mut model = Model::new();
    let height = top * b.height();
    let last = tiers.rings.len().saturating_sub(1);
    let ring = |i: usize| -> Vec<[f32; 3]> {
        let [radius, share] = tiers.rings.get(i).copied().unwrap_or_default();
        let inner = i > 0 && i < last;
        outline
            .corners
            .iter()
            .zip(&outline.waves)
            .map(|([x, z], wave)| {
                [
                    outline.centre[0] + radius * x,
                    height * if inner { share + wave } else { share },
                    outline.centre[1] + radius * z,
                ]
            })
            .collect()
    };
    for (i, &paint) in tiers.paints.iter().enumerate() {
        let (low, high) = (ring(i), ring(i + 1));
        let foot = low.iter().zip(low.iter().cycle().skip(1));
        let brow = high.iter().zip(high.iter().cycle().skip(1));
        for (k, ((&a, &c), (&d, &e))) in foot.zip(brow).enumerate() {
            let out = [
                f32::midpoint(a[0], c[0]) - outline.centre[0],
                f32::midpoint(a[2], c[2]) - outline.centre[1],
            ];
            for (step, corners) in [[a, c, e], [a, e, d]].iter().enumerate() {
                let colour = match paint {
                    // Every other side breaks into two tones.
                    Paint::Rock(down) => rock(shade(out) + down + step * (k % 2)),
                    Paint::Strata => STRATA,
                };
                model.add(facing(corners, [out[0], 0.0, out[1]]), colour, Look::Flat);
            }
        }
    }
    model.add(cap(&ring(last), height), CAP, Look::Flat);
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    /// The box every sample row fills, or nearly: 512 x 100 x 512 m.
    const TILE: [f32; 3] = [512.0, 100.0, 512.0];

    const KINDS: [Kind; 3] = [Kind::Quartered, Kind::TwinRidge, Kind::NaturalBridge];

    /// The corners of `kind`'s triangles at `seed`, unstretched: `x` and `z` about the centre.
    fn corners(kind: Kind, seed: u32) -> Vec<[f32; 3]> {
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
            .flat_map(|(tri, _)| tri.iter().copied())
            .collect()
    }

    /// The highest corner within `0.03` of the shorter side of the shares `p` and `q`, in shares
    /// of the box height.
    fn height_at(corners: &[[f32; 3]], p: f32, q: f32) -> f32 {
        let b = Box3::from_size(TILE).expect("a valid box");
        let at = point(b, p, q, 0.0);
        corners
            .iter()
            .filter(|c| (c[0] - at[0]).hypot(c[2] - at[2]) < 0.03 * TILE[0])
            .map(|c| c[1] / TILE[1])
            .fold(0.0, f32::max)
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
        let gaps: [(Kind, [f32; 2]); 4] = [
            (Kind::Quartered, [0.40, 0.49]),
            (Kind::Quartered, [0.22, 0.52]),
            (Kind::TwinRidge, [0.41, 0.40]),
            (Kind::NaturalBridge, [0.57, 0.40]),
        ];
        for (kind, [p, q]) in gaps {
            let top = height_at(&corners(kind, 7), p, q);
            assert!(
                top < 0.15,
                "{kind:?} has rock {top} high in its gorge at {p}, {q}"
            );
        }
    }

    #[test]
    fn the_natural_bridge_spans_a_gap() {
        let corners = corners(Kind::NaturalBridge, 0x0499);
        for p in [0.42, 0.72] {
            let top = height_at(&corners, p, 0.64);
            assert!(top > 0.85, "the span ends {top} high at {p}");
        }
        let b = Box3::from_size(TILE).expect("a valid box");
        let at = point(b, 0.57, 0.64, 0.0);
        let under = corners.iter().any(|c| {
            let t = c[1] / TILE[1];
            (c[0] - at[0]).hypot(c[2] - at[2]) < 0.03 * TILE[0] && t > 0.05 && t < 0.80
        });
        assert!(!under, "something stands under the span");
    }

    #[test]
    fn ridges_are_faceted() {
        let b = Box3::from_size(TILE).expect("a valid box");
        let path = [[0.5, 0.0, 1.0], [0.5, 1.0, 1.0]];
        let model = ridge(b, &path, 0.12, &mut Rng::new(1, "rock"), true);
        let mesh = model.finish_with(TILE, FitMode::Exact);
        let crest: Vec<f32> = mesh
            .triangles
            .iter()
            .flat_map(|(tri, _)| tri.iter())
            .filter(|c| c[1] > 0.99 * TILE[1])
            .map(|c| c[0].abs())
            .collect();
        assert!(!crest.is_empty());
        assert!(
            crest.iter().all(|&x| x <= 0.02 * TILE[0]),
            "a knife edge, not a pad: {crest:?}"
        );
    }

    #[test]
    fn a_mitred_bend_keeps_its_width_on_both_sides() {
        let spine = [([0.0, 0.0], 1.0), ([10.0, 0.0], 1.0), ([16.0, 8.0], 1.0)];
        let joint = mitres(&spine)[1];
        // The left normals of the two segments, `+x` and then along `(6, 8)`.
        for [nx, nz] in [[0.0f32, -1.0], [0.8, -0.6]] {
            let reach = joint[0] * nx + joint[1] * nz;
            assert!((reach - 1.0).abs() < 1e-5, "{joint:?} reaches {reach}");
        }
    }

    #[test]
    fn the_seed_moves_the_jitter_only() {
        let b = Box3::from_size(TILE).expect("a valid box");
        for kind in KINDS {
            assert_ne!(
                corners(kind, 1),
                corners(kind, 2),
                "{kind:?}: the seed changes nothing"
            );
            for piece in pieces(kind) {
                // Each piece alone: the middle of its plan and its height.
                let [one, two] = [1, 2].map(|seed| {
                    let mut m = Model::new();
                    piece.add(b, &mut Rng::new(seed, "rock"), &mut Budget(200), &mut m);
                    let bounds = m.bounds().expect("a piece has geometry");
                    let (lo, hi) = (bounds.min(), bounds.max());
                    [
                        f32::midpoint(lo[0], hi[0]),
                        f32::midpoint(lo[2], hi[2]),
                        hi[1],
                    ]
                });
                assert!(
                    (one[0] - two[0]).hypot(one[1] - two[1]) < 0.05 * TILE[0],
                    "{piece:?} wanders from {one:?} to {two:?}"
                );
                assert!((one[2] - two[2]).abs() < 1e-3, "{piece:?} changes height");
            }
        }
    }
}
