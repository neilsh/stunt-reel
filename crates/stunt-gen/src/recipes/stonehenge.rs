//! The Stonehenge recipe (#2769): rough sarsen stones as a tapered standing stone, a
//! trilithon, a bent run of uprights under lintels, or a pair of pointed stones.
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
    Colour::hex(0x7d_6a_64),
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
    /// Three uprights under two lintels, bending south at the east end, and a lone stone off
    /// the west end.
    LintelRun,
    /// A pointed stone at each end of the box, with open ground between.
    Pointed,
}

/// An upright's form.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Narrowing to a blunt top that sits south-east of the foot's middle.
    Tapered,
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
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which group of stones it is.
    pub kind: Kind,
    /// The way it runs; an upright has none.
    #[serde(default)]
    pub lie: Option<Lie>,
    /// An upright's form.
    #[serde(default)]
    pub style: Option<Style>,
    /// The sides of each pointed stone, 3 to 8.
    #[serde(default)]
    pub sides: Option<u8>,
}

impl Recipe for Stonehenge {
    const NAME: &'static str = "stonehenge";
    const FLOOR: u32 = 88;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let [w, h, l] = site.size;
        let plan = Plan { w, l };
        let mut budget = site.budget();
        for rough in [true, false] {
            let stones = match p.kind {
                Kind::Upright => upright(site, plan, h, rough),
                Kind::Trilithon => trilithon(p.lie.unwrap_or(Lie::X), site, plan, h, rough),
                Kind::LintelRun => lintel_run(site, plan, h, rough),
                Kind::Pointed => pointed(p.sides.unwrap_or(5), site, plan, h, rough),
            };
            if m.try_add(&mut budget, stones) {
                return;
            }
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let lie_ok = match p.kind {
            Kind::Upright => p.lie.is_none(),
            Kind::Trilithon => p.lie.is_some(),
            Kind::LintelRun | Kind::Pointed => p.lie == Some(Lie::X),
        };
        if !lie_ok {
            return Err(RecipeError::invalid(
                "an upright takes no lie, a trilithon needs one, a lintel_run and pointed lie x",
            ));
        }
        if p.style.is_some() != (p.kind == Kind::Upright) {
            return Err(RecipeError::invalid("style goes with upright only"));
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

/// The box's top view: `u` runs 0 to 1 from west to east, `v` from north to south.
#[derive(Clone, Copy, Debug)]
struct Plan {
    w: f32,
    l: f32,
}

impl Plan {
    /// The `[x, z]` metres of `(u, v)`.
    fn at(self, u: f32, v: f32) -> [f32; 2] {
        [(0.5 - u) * self.w, (0.5 - v) * self.l]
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
                    let dip = if t >= 1.0 && !taper.level {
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

fn upright(site: &Site, plan: Plan, h: f32, rough: bool) -> Model {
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
    // The two long edges' plan points a share `t` along the run, at `share` of the width.
    let edges = |t: f32, share: f32| {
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
    let mut add = |name: &str, foot: [[f32; 2]; 4], height: f32, about: [f32; 2], level: bool| {
        let mut rng = site.rng(name);
        let outline = if rough {
            weathered(&foot, &mut rng)
        } else {
            foot.to_vec()
        };
        let taper = Taper {
            top: rng.range(0.80, 0.90),
            about,
            lean: [0.0; 2],
            level,
        };
        let solid = stone(&outline, height, taper, &mut rng, rough);
        weather(&mut m, &solid, STONE, &mut rng);
    };
    // West, middle and east uprights; the end ones keep their outer faces plumb.
    let stones = [
        (
            "west",
            run_stone(plan, 0.357, 0.17, [0.50, 0.17]),
            Some(0.285),
        ),
        ("middle", run_stone(plan, 0.645, 0.35, [0.79, 0.60]), None),
        ("east", run_stone(plan, 0.928, 0.82, [1.0, 0.82]), Some(1.0)),
    ];
    for (name, (centre, way), outer) in stones {
        let about = match outer {
            Some(u) => [plan.at(u, 0.0)[0], centre[1]],
            None => centre,
        };
        let foot = rect(centre, way, 0.145 * plan.w, width);
        add(name, foot, under, about, true);
    }
    // The lone stone off the west end, its east end turned a little north.
    let (centre, way) = run_stone(plan, 0.072, 0.33, [0.15, 0.27]);
    let foot = rect(centre, way, 0.14 * plan.w, 0.7 * width);
    add("lone", foot, 0.82 * h, centre, false);

    // A lintel station: the run's middle line at `(u, v)`, its edges square to `towards`.
    let station = |u: f32, v: f32, from: [f32; 2], towards: [f32; 2]| {
        let c = plan.at(u, v);
        let (a, b) = (plan.at(from[0], from[1]), plan.at(towards[0], towards[1]));
        let d = [b[0] - a[0], b[1] - a[1]];
        let n = d[0].hypot(d[1]).max(f32::EPSILON);
        let side = [-d[1] / n * 0.42 * width, d[0] / n * 0.42 * width];
        [
            [c[0] + side[0], c[1] + side[1]],
            [c[0] - side[0], c[1] - side[1]],
        ]
    };
    let joint = station(0.645, 0.35, [0.50, 0.19], [0.79, 0.60]);
    let west = [
        station(0.285, 0.17, [0.285, 0.17], [0.50, 0.17]),
        station(0.50, 0.19, [0.36, 0.17], [0.645, 0.35]),
        joint,
    ];
    let east = [
        joint,
        station(0.79, 0.60, [0.645, 0.35], [0.90, 0.81]),
        station(0.90, 0.81, [0.79, 0.60], [1.0, 0.82]),
        station(1.0, 0.82, [0.90, 0.82], [1.0, 0.82]),
    ];
    let mut rng = site.rng("lintel");
    for stations in [&west[..], &east[..]] {
        let solid = lintel(stations, under, h, &mut rng, rough);
        weather(&mut m, &solid, CAP, &mut rng);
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
                [centre[0] + r * a.cos(), centre[1] + r * a.sin()]
            })
            .collect();
        let taper = Taper {
            top: rng.range(0.28, 0.36),
            about: centre,
            // West is `+x`, so each stone leans away from the other.
            lean: [
                outward * rng.range(0.04, 0.12) * radius,
                rng.range(-0.08, 0.08) * radius,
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
    use crate::testing::{CheckOpts, check_recipe, recipe_case, toml_row};

    /// The family's rows, as the pack ships them.
    const ROWS: &str = include_str!("../../../../data/open/packs/stunt-gen/stonehenge.toml");

    const LINTEL_RUN: &str = r#"{ kind = "lintel_run", lie = "x" }"#;
    const POINTED: &str = r#"{ kind = "pointed", lie = "x", sides = 5 }"#;
    const TRILITHON: &str = r#"{ kind = "trilithon", lie = "sw_ne" }"#;
    const UPRIGHT: &str = r#"{ kind = "upright", style = "tapered" }"#;

    fn mesh(toml: &str, size: [f32; 3], seed: u32, budget: u32) -> OpenModelMesh {
        let site = Site { size, seed, budget };
        build_row(Stonehenge::NAME, toml_row(toml), &site).unwrap()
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
        let cases = [
            recipe_case("07D3", LINTEL_RUN),
            recipe_case("07D4", LINTEL_RUN),
            recipe_case("07D8", POINTED),
            recipe_case("07D9", POINTED),
            recipe_case("07DA", TRILITHON),
            recipe_case("07DB", TRILITHON),
            recipe_case("07E5", UPRIGHT),
            recipe_case("07E6", UPRIGHT),
        ];
        check_recipe::<Stonehenge>(
            &cases,
            &[
                (65, 0),
                (110, 1),
                (8, 0),
                (23, 1),
                (30, 0),
                (67, 1),
                (10, 0),
                (14, 1),
            ],
            CheckOpts {
                fit: Stonehenge::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn a_far_row_matches_its_near_partner() {
        let doc: toml::Value = toml::from_str(ROWS).unwrap();
        let rows = doc["recipe"].as_array().unwrap();
        let row = |id: i64| {
            rows.iter()
                .find(|r| r["id"].as_integer() == Some(id))
                .unwrap()
        };
        for (far, near, far_tris, near_tris) in [
            (0x07D3, 0x07D4, (65, 0), (110, 1)),
            (0x07D8, 0x07D9, (8, 0), (23, 1)),
            (0x07DA, 0x07DB, (30, 0), (67, 1)),
            (0x07E5, 0x07E6, (10, 0), (14, 1)),
        ] {
            assert_eq!(row(far)["params"], row(near)["params"], "{far:#06X}");
            let seed = |id: i64| row(id).get("seed").map_or(id, |s| s.as_integer().unwrap());
            assert_eq!(seed(far), seed(near), "{far:#06X}");
            let params = toml::to_string(&row(far)["params"]).unwrap();
            let params: toml::Value = toml::from_str(&params).unwrap();
            let at = |(tris, near_count): (u32, u32)| {
                let site = Site {
                    size: [8.0, 3.0, 2.0],
                    seed: u32::try_from(seed(far)).unwrap(),
                    budget: budget(tris, near_count),
                };
                build_row(Stonehenge::NAME, params.clone(), &site).unwrap()
            };
            assert_eq!(at(far_tris), at(near_tris), "{far:#06X}");
        }
    }

    #[test]
    fn params_only_go_with_their_kinds() {
        for bad in [
            r#"{ kind = "trilithon", lie = "x", style = "tapered" }"#,
            r#"{ kind = "upright" }"#,
            r#"{ kind = "upright", style = "tapered", lie = "x" }"#,
            r#"{ kind = "upright", style = "tapered", sides = 5 }"#,
            r#"{ kind = "trilithon" }"#,
            r#"{ kind = "lintel_run", lie = "z" }"#,
            r#"{ kind = "pointed", lie = "x" }"#,
            r#"{ kind = "pointed", lie = "x", sides = 2 }"#,
        ] {
            assert!(check_row(Stonehenge::NAME, toml_row(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn lie_sets_the_long_axis_in_plan() {
        let size = [6.0, 4.0, 6.0];
        // North is `+z` and east is `-x`: the signs of `x * z` tell the two diagonals apart.
        for (lie, check) in [("sw_ne", -1.0), ("nw_se", 1.0)] {
            let toml = format!(r#"{{ kind = "trilithon", lie = "{lie}" }}"#);
            let (_, stones) = split(&mesh(&toml, size, 0, 600));
            let product: f32 =
                stones.iter().map(|p| p[0] * p[2]).sum::<f32>() / stones.len() as f32;
            assert!(product * check > 1.0, "{lie}: {product}");
        }
        for (lie, along, across) in [("x", 0, 2), ("z", 2, 0)] {
            let toml = format!(r#"{{ kind = "trilithon", lie = "{lie}" }}"#);
            let (_, stones) = split(&mesh(&toml, size, 0, 600));
            // The doorway is a gap along the run; across it each upright spans the box.
            assert!(stones.iter().all(|p| p[along].abs() > 0.5), "{lie}");
            assert!(stones.iter().any(|p| p[across].abs() < 2.0), "{lie}");
        }
    }

    #[test]
    fn a_trilithon_lintel_rests_on_both_uprights() {
        let size = [2.88, 4.36, 6.0];
        for (seed, budget) in [(0, 670), (0x07DB, 300), (9, 88)] {
            let (lintel, stones) = split(&mesh(TRILITHON, size, seed, budget));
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
        let (lintels, stones) = split(&mesh(LINTEL_RUN, size, 0x07D4, 1100));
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
    fn the_pointed_stones_stand_apart_at_the_ends() {
        let mesh = mesh(POINTED, [6.0, 2.0, 1.0], 0x07D9, 230);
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
        let mesh = mesh(UPRIGHT, [2.0, 4.0, 2.0], 0x07E6, 200);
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
