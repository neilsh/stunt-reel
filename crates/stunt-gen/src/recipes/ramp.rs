//! The ramp recipe (#2576, #2336): a low patchwork-topped block with a ramp up its side and a low
//! pad, and the pieces of a highway built on grass banks.
//!
//! The highway kinds are a road with edge lines and a dashed centre on a two-facet grass bank
//! ([`crate::parts::ramp`]): `straight` rises along a box axis, `skew` along a box diagonal, and
//! `overpass` crosses the diagonal level over a railed deck with an open gap beneath.
//! `low_platform` keeps its filled-embankment masses design.

use serde::Deserialize;

use crate::parts::railing::{Railing, railing};
use crate::parts::ramp::{Bank, Flanks, Marks, Station, bank, road, road_marks};
use crate::parts::roof::Roof;
use crate::prelude::*;
use crate::recipes::building::{Bands, BuildingParams, MASSES, Mass, build_masses, check_up_to};

/// The ramp recipe.
#[derive(Clone, Copy, Debug)]
pub struct Ramp;

/// Which ramp a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A ramp up to a low patchwork-topped block beside a low pad.
    LowPlatform,
    /// A road rising along a box axis on a grass bank, toward `front`.
    Straight,
    /// A road rising along a box diagonal on a grass bank, toward `front`.
    Skew,
    /// A level road across a box diagonal, over a railed deck with a gap beneath.
    Overpass,
}

/// The diagonal a `skew` or `overpass` road runs along: the two box corners it joins.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Between the `+x+z` and `-x-z` corners.
    NeSw,
    /// Between the `-x+z` and `+x-z` corners.
    NwSe,
}

/// Extras of a `straight` ramp.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Guard rails on the kerbs along the upper part.
    Rails,
    /// A concrete wall in place of the grass flanks, with a grass verge beside it.
    Walled,
}

/// What a ramp row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which ramp it is.
    pub kind: Kind,
    /// The side the ramp rises toward; `n` when absent. Not for `overpass`, which is level.
    #[serde(default)]
    pub front: Option<Side>,
    /// The diagonal of a `skew` or `overpass`.
    #[serde(default)]
    pub style: Option<Style>,
    /// Extras of a `straight`.
    #[serde(default)]
    pub features: Vec<Feature>,
}

impl Recipe for Ramp {
    const NAME: &'static str = "ramp";
    const FLOOR: u32 = 200;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        match p.kind {
            Kind::LowPlatform => build_masses(&low_platform(), site, m),
            Kind::Straight => straight(p, site, m),
            Kind::Skew => skew(p, site, m),
            Kind::Overpass => overpass(p, site, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let diagonal = matches!(p.kind, Kind::Skew | Kind::Overpass);
        if diagonal != p.style.is_some() {
            return Err(RecipeError::invalid(if diagonal {
                "a skew or overpass ramp needs a style"
            } else {
                "style is only for a skew or overpass ramp"
            }));
        }
        if p.kind != Kind::Straight && !p.features.is_empty() {
            return Err(RecipeError::invalid(
                "features are only for a straight ramp",
            ));
        }
        if p.kind == Kind::Overpass && p.front.is_some() {
            return Err(RecipeError::invalid(
                "an overpass is level and has no front",
            ));
        }
        match p.kind {
            Kind::LowPlatform => check_up_to(&low_platform(), MASSES).map_err(RecipeError::from),
            _ => Ok(()),
        }
    }
}

/// Grass.
const BANK: Colour = swatch::GRASS;
/// The road surface.
const ROAD: Colour = swatch::ROAD;
/// Kerbs, walls and decks.
const KERB: Colour = swatch::CONCRETE;
/// The edge lines.
const EDGE: Colour = swatch::WHITE;
/// The centre dashes.
const DASH: Colour = swatch::GOLD;
/// Guard rails and parapets.
const RAIL: Colour = swatch::CHROME;

/// The share of the box height a bank reaches at the high end of a ramp, and the height of the
/// road's top there once the road's thickness is added.
const TOP: f32 = 0.96;
/// The same with guard rails on top.
const TOP_RAILED: f32 = 0.81;

/// The cross-section of a road on a bank, from the foot's half-width `f`.
#[derive(Clone, Copy, Debug)]
struct Section {
    /// The bank's foot half-width, metres.
    foot: f32,
}

impl Section {
    const fn half_top(self) -> f32 {
        0.52 * self.foot
    }
    const fn road(self) -> f32 {
        0.40 * self.foot
    }
    const fn kerb_at(self) -> f32 {
        0.45 * self.foot
    }
    const fn kerb_half(self) -> f32 {
        0.05 * self.foot
    }

    /// The bank's cross-section for a top `top` metres high.
    fn bank(self, top: f32, lip: f32, flanks: Flanks) -> Bank {
        Bank {
            half_top: self.half_top(),
            run: (self.foot - self.half_top()) / top.max(lip),
            knee: 0.45,
            knee_run: 0.35,
            flanks,
            lip,
        }
    }

    fn marks(self, length: f32, proud: f32) -> Marks {
        Marks {
            edge: EDGE,
            centre: DASH,
            inset: 0.04 * self.foot,
            width: 0.024 * self.foot,
            dash: 0.08 * length,
            gap: 0.06 * length,
            proud,
        }
    }
}

/// A ramp's heights, metres.
#[derive(Clone, Copy, Debug)]
struct Heights {
    /// The box height.
    h: f32,
    /// The least bank top.
    lip: f32,
    /// A road's or kerb's thickness.
    thick: f32,
    /// How far a mark stands above the road.
    proud: f32,
}

impl Heights {
    fn of(h: f32) -> Self {
        Self {
            h,
            lip: (0.02 * h).max(0.02),
            thick: (0.04 * h).max(0.05),
            proud: (0.01 * h).max(0.02),
        }
    }
}

/// The plan frame of a ramp along one box axis: `a` runs from the low end (0) to the high end
/// (1), `c` across it from the left (0) to the right (1), looking from the low end toward the
/// high end.
#[derive(Clone, Copy, Debug)]
struct Axial {
    dir: [f32; 2],
    left: [f32; 2],
    /// The box's length along `a`.
    length: f32,
    /// The box's width along `c`.
    width: f32,
}

impl Axial {
    fn new(front: Side, size: [f32; 3]) -> Self {
        let d = front.dir();
        let dir = [d[0], d[2]];
        let left = [dir[1], -dir[0]];
        let length = dir[0].abs() * size[0] + dir[1].abs() * size[2];
        let width = left[0].abs() * size[0] + left[1].abs() * size[2];
        Self {
            dir,
            left,
            length,
            width,
        }
    }

    /// The plan point at `(a, c)`, both shares of the box.
    fn at(self, a: f32, c: f32) -> [f32; 2] {
        let (along, across) = ((a - 0.5) * self.length, (0.5 - c) * self.width);
        [
            self.dir[0] * along + self.left[0] * across,
            self.dir[1] * along + self.left[1] * across,
        ]
    }

    /// A station at `(a, c)` with top `top`.
    fn station(self, a: f32, c: f32, top: f32) -> Station {
        Station {
            at: self.at(a, c),
            top,
        }
    }
}

/// Adds `solids` costing at most `budget`; the last argument drops first when short.
fn add(m: &mut Model, budget: &mut Budget, child: Model) {
    m.try_add(budget, child);
}

/// A road on a grass bank rising along a box axis toward `front`.
fn straight(p: &Params, site: &Site, m: &mut Model) {
    let railed = p.features.contains(&Feature::Rails);
    let walled = p.features.contains(&Feature::Walled);
    let front = p.front.unwrap_or(Side::N);
    let t = Heights::of(site.size[1]);
    let frame = Axial::new(front, site.size);
    let (length, width) = (frame.length, frame.width);
    let high = t.h * if railed { TOP_RAILED } else { TOP };
    let section = Section { foot: 0.5 * width };
    let path = |c: f32, lift: f32| {
        [
            frame.station(0.0, c, t.lip + lift),
            frame.station(1.0, c, high + lift),
        ]
    };
    let mut budget = site.budget();
    let flanks = if walled { Flanks::None } else { Flanks::Both };
    let colour = if walled { KERB } else { BANK };
    add(
        m,
        &mut budget,
        bank(&path(0.5, 0.0), section.bank(high, t.lip, flanks), colour),
    );
    add(
        m,
        &mut budget,
        road(&path(0.5, 0.0), section.road(), t.thick, ROAD),
    );
    for c in [
        0.5 - section.kerb_at() / width,
        0.5 + section.kerb_at() / width,
    ] {
        add(
            m,
            &mut budget,
            road(&path(c, 0.0), section.kerb_half(), t.thick, KERB),
        );
    }
    let marks = road_marks(
        &path(0.5, t.thick),
        section.road(),
        section.marks(length, t.proud),
        budget.left(),
    );
    add(m, &mut budget, marks);
    if walled {
        let verge = [
            frame.station(0.0, 0.16, t.lip),
            frame.station(0.35, 0.16, 0.18 * t.h),
        ];
        let spec = Bank {
            half_top: 0.06 * width,
            run: 0.06 * width / (0.18 * t.h),
            knee: 0.0,
            knee_run: 0.0,
            flanks: Flanks::Left,
            lip: t.lip,
        };
        add(m, &mut budget, bank(&verge, spec, BANK));
    }
    if railed {
        for c in [
            0.5 - section.kerb_at() / width,
            0.5 + section.kerb_at() / width,
        ] {
            let rise = |a: f32| t.lip + (high - t.lip) * a + t.thick;
            let [x0, z0] = frame.at(0.45, c);
            let [x1, z1] = frame.at(1.0, c);
            let points = [[x0, rise(0.45), z0], [x1, rise(1.0), z1]];
            let rail = railing(Path::new(&points), Railing::new(0.15 * t.h), RAIL);
            add(m, &mut budget, rail);
        }
    }
}

/// The plan frame of a diagonal road: the line through the box centre toward the high corner.
#[derive(Clone, Copy, Debug)]
struct Diagonal {
    /// The half-diagonal toward the high end, `(x, z)`.
    half: [f32; 2],
    /// Half the box, `(x, z)`.
    bounds: [f32; 2],
}

impl Diagonal {
    /// The diagonal of `style` toward `front`'s side (north when `None`).
    fn new(style: Style, front: Option<Side>, size: [f32; 3]) -> Self {
        let bounds = [0.5 * size[0], 0.5 * size[2]];
        let mut sign = match style {
            Style::NeSw => [1.0, 1.0],
            Style::NwSe => [-1.0, 1.0],
        };
        if let Some(side) = front {
            let d = side.dir();
            if d[0] * sign[0] + d[2] * sign[1] < 0.0 {
                sign = [-sign[0], -sign[1]];
            }
        }
        Self {
            half: [sign[0] * bounds[0], sign[1] * bounds[1]],
            bounds,
        }
    }

    /// The unit vector across the road.
    fn across(self) -> [f32; 2] {
        let len = self.half[0].hypot(self.half[1]);
        [-self.half[1] / len, self.half[0] / len]
    }

    /// The furthest the road's end may stand along the half-diagonal, as a share of it, so that a
    /// cross-section `reach` wide either side stays inside the box.
    fn room(self, reach: f32) -> f32 {
        let v = self.across();
        v.iter()
            .zip(self.bounds)
            .map(|(v, bound)| 1.0 - reach * v.abs() / bound)
            .fold(1.0, f32::min)
            .max(0.2)
    }

    /// The plan point at `share` of the half-diagonal (negative toward the low end).
    fn at(self, share: f32) -> [f32; 2] {
        [self.half[0] * share, self.half[1] * share]
    }
}

/// A road rising along a box diagonal toward the corner on `front`'s side.
fn skew(p: &Params, site: &Site, m: &mut Model) {
    let Some(style) = p.style else { return };
    let t = Heights::of(site.size[1]);
    let side = site.size[0].min(site.size[2]);
    let diag = Diagonal::new(style, Some(p.front.unwrap_or(Side::N)), site.size);
    let section = Section { foot: 0.30 * side };
    let high = t.h * TOP;
    let (lo, hi) = (
        -diag.room(section.half_top() + 0.02 * side),
        diag.room(section.foot),
    );
    let path = |across: f32, lift: f32| {
        let v = diag.across();
        let off = |share: f32, top: f32| Station {
            at: [
                diag.at(share)[0] + v[0] * across,
                diag.at(share)[1] + v[1] * across,
            ],
            top,
        };
        [off(lo, t.lip + lift), off(hi, high + lift)]
    };
    let length = (hi - lo) * diag.half[0].hypot(diag.half[1]);
    let mut budget = site.budget();
    add(
        m,
        &mut budget,
        bank(
            &path(0.0, 0.0),
            section.bank(high, t.lip, Flanks::Both),
            BANK,
        ),
    );
    add(
        m,
        &mut budget,
        road(&path(0.0, 0.0), section.road(), t.thick, ROAD),
    );
    for across in [-section.kerb_at(), section.kerb_at()] {
        add(
            m,
            &mut budget,
            road(&path(across, 0.0), section.kerb_half(), t.thick, KERB),
        );
    }
    let marks = road_marks(
        &path(0.0, t.thick),
        section.road(),
        section.marks(length, t.proud),
        budget.left(),
    );
    add(m, &mut budget, marks);
}

/// A level road across a box diagonal: two grass banks and a railed deck over an open gap.
fn overpass(p: &Params, site: &Site, m: &mut Model) {
    let Some(style) = p.style else { return };
    let t = Heights::of(site.size[1]);
    let side = site.size[0].min(site.size[2]);
    let diag = Diagonal::new(style, None, site.size);
    let section = Section { foot: 0.30 * side };
    let end = diag.room(section.foot);
    let level = 0.78 * t.h;
    // `u` runs 0..1 from the low end of the road to the high end.
    let path = |from: f32, to: f32, top: f32| {
        let at = |u: f32| Station {
            at: diag.at(end * (2.0 * u - 1.0)),
            top,
        };
        [at(from), at(to)]
    };
    let length = 2.0 * end * diag.half[0].hypot(diag.half[1]);
    let mut budget = site.budget();
    let spec = section.bank(level, t.lip, Flanks::Both);
    add(m, &mut budget, bank(&path(0.0, 0.38, level), spec, BANK));
    add(m, &mut budget, bank(&path(0.62, 1.0, level), spec, BANK));
    let abutment = Bank {
        half_top: section.foot,
        run: 0.0,
        knee: 0.0,
        knee_run: 0.0,
        flanks: Flanks::None,
        lip: t.lip,
    };
    let wall = 0.76 * t.h;
    add(
        m,
        &mut budget,
        bank(&path(0.38, 0.385, wall), abutment, KERB),
    );
    add(
        m,
        &mut budget,
        bank(&path(0.615, 0.62, wall), abutment, KERB),
    );
    add(
        m,
        &mut budget,
        road(&path(0.0, 1.0, level), section.road(), t.thick, ROAD),
    );
    add(
        m,
        &mut budget,
        road(
            &path(0.36, 0.64, 0.70 * t.h),
            section.road() * 1.1,
            0.08 * t.h,
            KERB,
        ),
    );
    let marks = road_marks(
        &path(0.0, 1.0, level + t.thick),
        section.road(),
        section.marks(length, t.proud),
        budget.left(),
    );
    add(m, &mut budget, marks);
    let v = diag.across();
    for sign in [-1.0, 1.0] {
        let off = section.road() * sign;
        let points = [0.33, 0.67].map(|u| {
            let at = diag.at(end * (2.0 * u - 1.0));
            [at[0] + v[0] * off, level + t.thick, at[1] + v[1] * off]
        });
        let rail = railing(Path::new(&points), Railing::new(0.18 * t.h), RAIL);
        add(m, &mut budget, rail);
    }
}

/// A low pad, the sloped ramp mass and the patchwork-topped platform block.
fn low_platform() -> BuildingParams {
    let wall = Colour::hex(0x8c_8458);
    let roof = Colour::hex(0x8c_8080);
    let ramp_roof = Colour::hex(0xb0_9860);
    let patchwork = [
        Colour::hex(0x90_a884),
        Colour::hex(0x8c_5c3c),
        Colour::hex(0x90_a884),
    ];
    let masses = vec![
        Mass {
            rect: [0.0, 0.0, 0.25, 1.0],
            h: 0.05,
            ..Mass::default()
        },
        Mass {
            rect: [0.25, 0.0, 0.5, 1.0],
            h: 1.0,
            roof: Roof::Shed,
            low: Some(Side::W),
            pitch: Some(0.95),
            roof_colour: Some(ramp_roof),
            ..Mass::default()
        },
        Mass {
            rect: [0.5, 0.0, 1.0, 1.0],
            h: 1.0,
            roof_bands: Some(Bands {
                colours: patchwork.to_vec(),
                n: 3,
                across: Axis::Z,
                check: false,
                rows: 0,
            }),
            ..Mass::default()
        },
    ];
    BuildingParams::authored(wall, Side::S, masses).with_roof_colour(roof)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    const CASES: [(&str, &str); 7] = [
        ("low-platform", r#"{ kind = "low_platform" }"#),
        ("straight-w", r#"{ kind = "straight", front = "w" }"#),
        (
            "straight-rails",
            r#"{ kind = "straight", front = "n", features = ["rails"] }"#,
        ),
        (
            "straight-walled",
            r#"{ kind = "straight", front = "s", features = ["walled", "rails"] }"#,
        ),
        (
            "skew-ne-sw",
            r#"{ kind = "skew", front = "n", style = "ne_sw" }"#,
        ),
        (
            "skew-nw-se",
            r#"{ kind = "skew", front = "s", style = "nw_se" }"#,
        ),
        ("overpass", r#"{ kind = "overpass", style = "ne_sw" }"#),
    ];

    fn mesh(text: &'static str, size: [f32; 3], budget: u32) -> OpenModelMesh {
        let params: Params = crate::testing::toml_row(text).try_into().unwrap();
        let site = Site {
            size,
            seed: 1,
            budget,
        };
        let mut m = Model::new();
        Ramp::build(&params, &site, &mut m);
        m.finish_with(size, Ramp::FIT)
    }

    /// The mean height of the corners painted `colour` whose plan point satisfies `keep`.
    fn mean_height(
        mesh: &OpenModelMesh,
        colour: Colour,
        keep: impl Fn(f32, f32) -> bool,
    ) -> Option<f32> {
        let (mut sum, mut n) = (0.0, 0);
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, c) in corners.iter().zip(colours) {
                if *c == colour.0 && keep(p[0], p[2]) {
                    sum += p[1];
                    n += 1;
                }
            }
        }
        (n > 0).then(|| sum / n as f32)
    }

    #[test]
    fn ramp_fills_its_box_within_its_budget() {
        let cases: Vec<_> = CASES.iter().map(|&(l, t)| recipe_case(l, t)).collect();
        check_recipe::<Ramp>(
            &cases,
            &[(36, 0), (20, 1), (100, 2000), (2500, 1), (420, 0), (200, 0)],
            CheckOpts {
                fit: Ramp::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn ramp_design_validates_under_the_masses_cap() {
        check_up_to(&low_platform(), MASSES).unwrap();
    }

    #[test]
    fn each_ramp_rises_toward_its_front() {
        // (front, row text, size): the road's mean height in the front third beats the back third.
        let rows: [(Side, &'static str, [f32; 3]); 6] = [
            (
                Side::W,
                r#"{ kind = "straight", front = "w" }"#,
                [16.0, 3.0, 12.0],
            ),
            (
                Side::N,
                r#"{ kind = "straight", front = "n" }"#,
                [10.0, 1.5, 16.0],
            ),
            (
                Side::E,
                r#"{ kind = "straight", front = "e" }"#,
                [16.0, 3.0, 12.0],
            ),
            (
                Side::S,
                r#"{ kind = "straight", front = "s" }"#,
                [10.0, 1.5, 16.0],
            ),
            (
                Side::N,
                r#"{ kind = "skew", front = "n", style = "ne_sw" }"#,
                [18.0, 3.0, 12.0],
            ),
            (
                Side::S,
                r#"{ kind = "skew", front = "s", style = "nw_se" }"#,
                [12.0, 3.0, 18.0],
            ),
        ];
        for (front, text, size) in rows {
            let mesh = mesh(text, size, 420);
            let d = front.dir();
            let along = |x: f32, z: f32| d[0] * x + d[2] * z;
            let half = 0.5 * d[0].abs().mul_add(size[0], d[2].abs() * size[2]);
            let ahead = mean_height(&mesh, swatch::ROAD, |x, z| along(x, z) > half / 3.0).unwrap();
            let behind =
                mean_height(&mesh, swatch::ROAD, |x, z| along(x, z) < -half / 3.0).unwrap();
            assert!(
                ahead - behind >= 0.3 * size[1],
                "{text}: road rises only {} of {}",
                ahead - behind,
                size[1]
            );
        }
    }

    #[test]
    fn a_skew_road_runs_along_its_diagonal() {
        for (style, sign) in [("ne_sw", 1.0), ("nw_se", -1.0)] {
            let text: &'static str = Box::leak(
                format!(r#"{{ kind = "skew", front = "n", style = "{style}" }}"#).into_boxed_str(),
            );
            let size = [12.0, 3.0, 12.0];
            let mesh = mesh(text, size, 420);
            for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                for (p, c) in corners.iter().zip(colours) {
                    if *c != swatch::ROAD.0 {
                        continue;
                    }
                    // Distance from the named diagonal, `x * sign == z`.
                    let off = (p[0] * sign - p[2]).abs() / 2.0f32.sqrt();
                    assert!(off < 0.25 * 12.0, "{style}: a road corner is {off} m off");
                }
            }
        }
    }

    #[test]
    fn an_overpass_has_a_gap_under_its_deck() {
        let size = [14.0, 3.4, 14.0];
        let mesh = mesh(r#"{ kind = "overpass", style = "ne_sw" }"#, size, 440);
        let (mut grass_near_middle, mut road_high, mut grass_either_side) =
            (false, true, [false; 2]);
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, c) in corners.iter().zip(colours) {
                let along = (p[0] + p[2]) / 2.0f32.sqrt();
                if *c == swatch::GRASS.0 {
                    grass_near_middle |= along.abs() < 0.08 * 14.0;
                    grass_either_side[usize::from(along > 0.0)] = true;
                }
                if *c == swatch::ROAD.0 {
                    road_high &= p[1] >= 0.78 * size[1];
                }
            }
        }
        assert!(!grass_near_middle, "bank stands under the deck's middle");
        assert_eq!(
            grass_either_side, [true; 2],
            "a bank on each side of the gap"
        );
        assert!(road_high, "the road stays level and high");
    }

    #[test]
    fn marks_stand_proud_of_a_level_road() {
        // The overpass's road is level, so the marks' lowest corner must clear its top.
        let mesh = mesh(
            r#"{ kind = "overpass", style = "ne_sw" }"#,
            [14.0, 3.4, 14.0],
            440,
        );
        let mut road_top = f32::MIN;
        let mut mark_foot = f32::MAX;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, c) in corners.iter().zip(colours) {
                if *c == swatch::ROAD.0 {
                    road_top = road_top.max(p[1]);
                } else if *c == swatch::WHITE.0 || *c == swatch::GOLD.0 {
                    mark_foot = mark_foot.min(p[1]);
                }
            }
        }
        assert!(mark_foot < f32::MAX, "the overpass draws road marks");
        assert!(
            mark_foot > road_top,
            "marks at {mark_foot} not above road at {road_top}"
        );
    }

    #[test]
    fn features_and_style_only_where_drawn() {
        for text in [
            r#"{ kind = "straight", style = "ne_sw" }"#,
            r#"{ kind = "skew", front = "n", style = "ne_sw", features = ["rails"] }"#,
            r#"{ kind = "skew", front = "n" }"#,
            r#"{ kind = "overpass", front = "n", style = "ne_sw" }"#,
        ] {
            let value: toml::Value = toml::from_str(&format!("params = {text}")).unwrap();
            let params = value.get("params").cloned().unwrap();
            assert!(
                check_row(Ramp::NAME, params).is_err(),
                "{text} should be refused"
            );
        }
    }
}
