//! The ramp recipe (#2576, #2336): a low patchwork-topped block with a ramp up its side and a low
//! pad, and the pieces of a highway built on grass banks.
//!
//! A highway piece is a road with edge lines and a dashed centre on a two-facet grass bank
//! ([`crate::parts::ramp`]), built straight along local `+z` and then warped onto its route in
//! plan, so each end is cut along the box face it meets and adjoining pieces line up:
//! `straight` rises along a box axis, `skew` rises across the box on a slant, and `overpass`
//! crosses the box level over a railed deck with an open gap beneath.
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
    /// A road rising on a slant across the box on a grass bank, from one end face to the
    /// `front` one, toward the `style` corner there.
    Skew,
    /// A level road on grass banks over a railed deck with a gap beneath, leaving by `front`.
    Overpass,
}

/// The diagonal a `skew` or `overpass` road follows: the two box corners it runs between.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Between the `+x+z` and `-x-z` corners.
    NeSw,
    /// Between the `-x+z` and `+x-z` corners.
    NwSe,
}

impl Style {
    /// The plan direction `(x, z)` from the box centre to the style's corner on `side`'s half.
    fn corner(self, side: Side) -> [f32; 2] {
        let c = match self {
            Self::NeSw => [1.0, 1.0],
            Self::NwSe => [-1.0, 1.0],
        };
        let d = side.dir();
        if d[0].mul_add(c[0], d[2] * c[1]) < 0.0 {
            [-c[0], -c[1]]
        } else {
            c
        }
    }
}

/// Extras of a ramp.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Guard rails on the kerbs along the upper part (`straight`).
    Rails,
    /// A concrete wall in place of the grass flanks, with a grass verge beside it (`straight`).
    Walled,
    /// The low end starts at half height: the upper piece of a two-piece ramp (`straight`,
    /// `skew`).
    Raised,
    /// The road comes in through the side face at the far corner and turns toward `front`
    /// (`overpass`).
    Turn,
}

impl Feature {
    /// Whether a `kind` row may name this feature.
    const fn fits(self, kind: Kind) -> bool {
        matches!(
            (self, kind),
            (Self::Rails | Self::Walled | Self::Raised, Kind::Straight)
                | (Self::Raised, Kind::Skew)
                | (Self::Turn, Kind::Overpass)
        )
    }
}

/// What a ramp row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which ramp it is.
    pub kind: Kind,
    /// The side a ramp rises toward, or an overpass road leaves by; `n` for a ramp and `s` for
    /// an overpass when absent.
    #[serde(default)]
    pub front: Option<Side>,
    /// The diagonal of a `skew` or `overpass`.
    #[serde(default)]
    pub style: Option<Style>,
    /// Extras, each on the kinds [`Feature`] names.
    #[serde(default)]
    pub features: Vec<Feature>,
}

impl Params {
    fn has(&self, feature: Feature) -> bool {
        self.features.contains(&feature)
    }
}

impl Recipe for Ramp {
    const NAME: &'static str = "ramp";
    const FLOOR: u32 = 200;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        match p.kind {
            Kind::LowPlatform => build_masses(&low_platform(), site, m),
            Kind::Straight | Kind::Skew => ramp(p, site, m),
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
        if let Some(f) = p.features.iter().find(|f| !f.fits(p.kind)) {
            return Err(RecipeError::invalid(format!(
                "feature {f:?} is not drawn on a {:?} ramp",
                p.kind
            )));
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
/// The centre dashes: white as the edge lines, since gold dashes read as planks up close.
const DASH: Colour = swatch::WHITE;
/// Guard rails and parapets.
const RAIL: Colour = swatch::CHROME;

/// The share of the box height a ramp's bank reaches at its high end; the road's thickness
/// takes it to the top.
const TOP: f32 = 0.96;
/// The same with guard rails on top.
const TOP_RAILED: f32 = 0.81;
/// The share of the box height a `raised` ramp starts at.
const RAISED: f32 = 0.5;
/// The share of the box height an overpass's banks reach.
const LEVEL: f32 = 0.78;

/// A road on a bank's cross-section, from the bank's foot half-width at the high end.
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

    /// The bank's cross-section, its flanks reaching the foot at a top `top` metres high.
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

    /// The marks of a road `length` metres long.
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
    /// How far a mark stands above the road: a centimetre, so it reads as paint up close.
    proud: f32,
}

impl Heights {
    fn of(h: f32) -> Self {
        Self {
            h,
            lip: (0.02 * h).max(0.02),
            thick: (0.04 * h).max(0.05),
            proud: 0.01,
        }
    }
}

/// The plan frame of a piece along one box axis: `a` runs from the face opposite `front` (0)
/// to the `front` face (1), and `left` is the left hand looking toward `front`, as
/// [`Flanks::Left`] names it.
#[derive(Clone, Copy, Debug)]
struct Axial {
    dir: [f32; 2],
    left: [f32; 2],
    /// The box's length along `a`.
    length: f32,
    /// The box's width across it.
    width: f32,
}

impl Axial {
    fn new(front: Side, size: [f32; 3]) -> Self {
        let d = front.dir();
        let dir = [d[0], d[2]];
        let left = [dir[1], -dir[0]];
        Self {
            dir,
            left,
            length: dir[0].abs().mul_add(size[0], dir[1].abs() * size[2]),
            width: left[0].abs().mul_add(size[0], left[1].abs() * size[2]),
        }
    }

    /// The plan point `a` along and `side` metres to the left of the centreline.
    fn at(self, a: f32, side: f32) -> [f32; 2] {
        let along = (a - 0.5) * self.length;
        [
            self.dir[0].mul_add(along, self.left[0] * side),
            self.dir[1].mul_add(along, self.left[1] * side),
        ]
    }

    /// How far toward the left a plan direction points.
    fn leftward(self, v: [f32; 2]) -> f32 {
        self.left[0].mul_add(v[0], self.left[1] * v[1])
    }
}

/// A station of a route in plan: where the centreline passes, the direction a metre to the left
/// of it is laid along (the cut there), and the bank's top there.
#[derive(Clone, Copy, Debug)]
struct Waypoint {
    at: [f32; 2],
    across: [f32; 2],
    top: f32,
}

/// A road's route in plan, and the same route laid straight along local `+z` for the parts to
/// build on: station `i` sits at `z = s[i]`, the plan distance along the centreline.
#[derive(Clone, Debug)]
struct Route {
    points: Vec<Waypoint>,
    s: Vec<f32>,
}

impl Route {
    fn new(points: Vec<Waypoint>) -> Self {
        let mut s = vec![0.0];
        for pair in points.windows(2) {
            if let [a, b] = pair {
                let last = s.last().copied().unwrap_or(0.0);
                s.push(last + (b.at[0] - a.at[0]).hypot(b.at[1] - a.at[1]));
            }
        }
        Self { points, s }
    }

    /// The centreline's length.
    fn length(&self) -> f32 {
        self.s.last().copied().unwrap_or(0.0)
    }

    /// The local stations `side` metres to the left, between local `from` and `to` (clamped),
    /// with every waypoint between as a station, each top raised by `lift`; or with `top` in
    /// place of the waypoints' tops.
    fn stations(&self, side: f32, from: f32, to: f32, lift: f32, top: Option<f32>) -> Vec<Station> {
        let station = |z: f32| Station {
            at: [side, z],
            top: top.unwrap_or_else(|| self.top_at(z)) + lift,
        };
        let mut out = vec![station(from)];
        out.extend(
            self.s
                .iter()
                .copied()
                .filter(|&z| z > from + 1e-4 && z < to - 1e-4)
                .map(station),
        );
        out.push(station(to));
        out
    }

    /// The waypoint segment holding local `z` and how far along it, clamped to the ends.
    fn locate(&self, z: f32) -> (usize, f32) {
        let last = self.s.len().saturating_sub(2);
        let i = self
            .s
            .windows(2)
            .position(|w| matches!(w, [_, b] if z <= *b))
            .unwrap_or(last)
            .min(last);
        let (a, b) = (self.s.get(i).copied(), self.s.get(i + 1).copied());
        match (a, b) {
            (Some(a), Some(b)) if b > a => (i, ((z - a) / (b - a)).clamp(0.0, 1.0)),
            _ => (i, 0.0),
        }
    }

    fn top_at(&self, z: f32) -> f32 {
        let (i, t) = self.locate(z);
        match (self.points.get(i), self.points.get(i + 1)) {
            (Some(a), Some(b)) => (b.top - a.top).mul_add(t, a.top),
            (Some(a), None) => a.top,
            _ => 0.0,
        }
    }

    /// `local`, built along local `+z` with its left on `+x`, laid onto the route in plan.
    fn lay(&self, local: Model) -> Model {
        local.warp(|p| {
            let (i, t) = self.locate(p[2]);
            let (Some(a), Some(b)) = (self.points.get(i), self.points.get(i + 1)) else {
                return p;
            };
            let lerp = |u: [f32; 2], v: [f32; 2]| {
                [
                    (v[0] - u[0]).mul_add(t, u[0]),
                    (v[1] - u[1]).mul_add(t, u[1]),
                ]
            };
            let at = lerp(a.at, b.at);
            let n = lerp(a.across, b.across);
            [n[0].mul_add(p[0], at[0]), p[1], n[1].mul_add(p[0], at[1])]
        })
    }
}

/// A road with kerbs and marks on a grass bank along `route`, built locally, spending `budget`.
fn highway(route: &Route, section: Section, t: Heights, budget: &mut Budget) -> Model {
    let end = route.length();
    let mut local = Model::new();
    let spec = section.bank(
        route.points.iter().map(|w| w.top).fold(0.0, f32::max),
        t.lip,
        Flanks::Both,
    );
    let raised = |side: f32| route.stations(side, 0.0, end, 0.0, None);
    local.try_add(budget, bank(&raised(0.0), spec, BANK));
    local.try_add(budget, road(&raised(0.0), section.road(), t.thick, ROAD));
    for side in [-section.kerb_at(), section.kerb_at()] {
        local.try_add(
            budget,
            road(&raised(side), section.kerb_half(), t.thick, KERB),
        );
    }
    let marks = road_marks(
        &route.stations(0.0, 0.0, end, t.thick, None),
        section.road(),
        section.marks(end, t.proud),
        budget.left(),
    );
    local.try_add(budget, marks);
    local
}

/// A `straight` or `skew` ramp: a road on a grass bank rising toward `front`.
fn ramp(p: &Params, site: &Site, m: &mut Model) {
    let front = p.front.unwrap_or(Side::N);
    let t = Heights::of(site.size[1]);
    let frame = Axial::new(front, site.size);
    let width = frame.width;
    let high = t.h
        * if p.has(Feature::Rails) {
            TOP_RAILED
        } else {
            TOP
        };
    let low = if p.has(Feature::Raised) {
        t.h * RAISED
    } else {
        t.lip
    };
    let mut budget = site.budget();
    // A skew road's centre runs from beside the far corner to beside the `front` corner, its
    // ends cut along the end faces; a straight one stays on the box's centreline.
    let (section, shift) = match p.style {
        Some(style) => {
            let section = Section { foot: 0.28 * width };
            let low_reach = section.half_top() + (section.foot - section.half_top()) * low / high;
            let toward = frame.leftward(style.corner(front)).signum();
            (
                section,
                [
                    -toward * (0.5 * width - low_reach),
                    toward * (0.5 * width - section.foot),
                ],
            )
        }
        None => (Section { foot: 0.5 * width }, [0.0, 0.0]),
    };
    let route = Route::new(vec![
        Waypoint {
            at: frame.at(0.0, shift[0]),
            across: frame.left,
            top: low,
        },
        Waypoint {
            at: frame.at(1.0, shift[1]),
            across: frame.left,
            top: high,
        },
    ]);
    let mut local = if p.has(Feature::Walled) {
        walled(&route, section, t, &mut budget)
    } else {
        highway(&route, section, t, &mut budget)
    };
    if p.has(Feature::Walled) {
        let end = route.length();
        let verge = [
            Station {
                at: [0.33 * width, 0.0],
                top: low,
            },
            Station {
                at: [0.33 * width, 0.35 * end],
                top: 0.18f32.mul_add(t.h, low),
            },
        ];
        let spec = Bank {
            half_top: 0.06 * width,
            run: 0.06 * width / (0.18 * t.h),
            knee: 0.0,
            knee_run: 0.0,
            flanks: Flanks::Left,
            lip: t.lip,
        };
        local.try_add(&mut budget, bank(&verge, spec, BANK));
    }
    if p.has(Feature::Rails) {
        let end = route.length();
        for side in [-section.kerb_at(), section.kerb_at()] {
            let points = [0.45, 1.0].map(|a| [side, route.top_at(a * end) + t.thick, a * end]);
            let rail = railing(Path::new(&points), Railing::new(0.15 * t.h), RAIL);
            local.try_add(&mut budget, rail);
        }
    }
    m.push(route.lay(local));
}

/// A road with kerbs and marks between concrete walls, its bank standing straight-sided.
fn walled(route: &Route, section: Section, t: Heights, budget: &mut Budget) -> Model {
    let end = route.length();
    let mut local = Model::new();
    let spec = Bank {
        flanks: Flanks::None,
        ..section.bank(t.h, t.lip, Flanks::None)
    };
    let tops = |side: f32| route.stations(side, 0.0, end, 0.0, None);
    local.try_add(budget, bank(&tops(0.0), spec, KERB));
    local.try_add(budget, road(&tops(0.0), section.road(), t.thick, ROAD));
    for side in [-section.kerb_at(), section.kerb_at()] {
        local.try_add(
            budget,
            road(&tops(side), section.kerb_half(), t.thick, KERB),
        );
    }
    let marks = road_marks(
        &route.stations(0.0, 0.0, end, t.thick, None),
        section.road(),
        section.marks(end, t.proud),
        budget.left(),
    );
    local.try_add(budget, marks);
    local
}

/// Sets each inner waypoint's cut to the mitre of the segments meeting there, scaled so the
/// cross-section keeps its width square to both.
fn mitre(points: &mut [Waypoint]) {
    let normal = |a: [f32; 2], b: [f32; 2]| {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dz).max(1e-6);
        [dz / len, -dx / len]
    };
    let ats: Vec<[f32; 2]> = points.iter().map(|w| w.at).collect();
    for (i, w) in points.iter_mut().enumerate() {
        let (Some(prev), Some(here), Some(next)) = (
            i.checked_sub(1).and_then(|j| ats.get(j)),
            ats.get(i),
            ats.get(i + 1),
        ) else {
            continue;
        };
        let (n1, n2) = (normal(*prev, *here), normal(*here, *next));
        let sum = [n1[0] + n2[0], n1[1] + n2[1]];
        let cos = sum[0].mul_add(n1[0], sum[1] * n1[1]) / sum[0].hypot(sum[1]).max(1e-6);
        let len = sum[0].hypot(sum[1]).max(1e-6) * cos.max(0.3);
        w.across = [sum[0] / len, sum[1] / len];
    }
}

/// A level road on two grass banks and a railed deck over an open gap, leaving by `front`:
/// it comes in through the opposite face, or with `turn` through the side face at the far
/// `style` corner, and runs on a slant toward the `front` corner before straightening out.
fn overpass(p: &Params, site: &Site, m: &mut Model) {
    let Some(style) = p.style else { return };
    let front = p.front.unwrap_or(Side::S);
    let t = Heights::of(site.size[1]);
    let frame = Axial::new(front, site.size);
    let short = frame.length.min(frame.width);
    let section = Section { foot: 0.28 * short };
    let level = LEVEL * t.h;
    let toward = frame.leftward(style.corner(front)).signum();
    let reach = section.foot;
    let tail = toward * (0.5 * frame.width - reach) * 0.6;
    let along = frame.left;
    let mut points = Vec::new();
    if p.has(Feature::Turn) {
        // In through the side face, heading across the box, its cut along that face.
        let a = (reach / frame.length + 0.02).max(0.3);
        let across = [-toward * frame.dir[0], -toward * frame.dir[1]];
        for side in [-0.5 * frame.width, -(0.5 * frame.width - 0.8 * reach)] {
            points.push(Waypoint {
                at: frame.at(a, toward * side),
                across,
                top: level,
            });
        }
    } else {
        points.push(Waypoint {
            at: frame.at(0.0, -toward * (0.5 * frame.width - reach)),
            across: along,
            top: level,
        });
    }
    for a in [0.72, 1.0] {
        points.push(Waypoint {
            at: frame.at(a, tail),
            across: along,
            top: level,
        });
    }
    if p.has(Feature::Turn) {
        mitre(&mut points);
    }
    let route = Route::new(points);
    let end = route.length();
    // The gap sits in the middle of the slanted run.
    let slant = route.s.len().saturating_sub(3);
    let (s0, s1) = (
        route.s.get(slant).copied().unwrap_or(0.0),
        route.s.get(slant + 1).copied().unwrap_or(end),
    );
    let mid = f32::midpoint(s0, s1);
    let half_gap = 0.12 * end;
    let (g0, g1) = (mid - half_gap, mid + half_gap);
    let mut budget = site.budget();
    let mut local = Model::new();
    let thin = 0.02 * end;
    let spec = section.bank(level, t.lip, Flanks::Both);
    local.try_add(
        &mut budget,
        bank(&route.stations(0.0, 0.0, g0, 0.0, None), spec, BANK),
    );
    local.try_add(
        &mut budget,
        bank(&route.stations(0.0, g1, end, 0.0, None), spec, BANK),
    );
    // Each bank's face onto the gap is a concrete abutment slice of the bank's own section.
    for (from, to) in [(g0, g0 + thin), (g1 - thin, g1)] {
        local.try_add(
            &mut budget,
            bank(&route.stations(0.0, from, to, 0.0, None), spec, KERB),
        );
    }
    let full = |side: f32, lift: f32| route.stations(side, 0.0, end, lift, None);
    local.try_add(
        &mut budget,
        road(&full(0.0, 0.0), section.road(), t.thick, ROAD),
    );
    let deck = route.stations(0.0, g0 - thin, g1 + thin, 0.0, Some(level - 0.08 * t.h));
    local.try_add(
        &mut budget,
        road(&deck, 1.1 * section.road(), 0.08 * t.h, KERB),
    );
    let marks = road_marks(
        &full(0.0, t.thick),
        section.road(),
        section.marks(end, t.proud),
        budget.left(),
    );
    local.try_add(&mut budget, marks);
    for side in [-section.road(), section.road()] {
        let points: Vec<[f32; 3]> = route
            .stations(side, g0 - 2.0 * thin, g1 + 2.0 * thin, t.thick, None)
            .iter()
            .map(|s| [s.at[0], s.top, s.at[1]])
            .collect();
        let rail = railing(Path::new(&points), Railing::new(0.18 * t.h), RAIL);
        local.try_add(&mut budget, rail);
    }
    m.push(route.lay(local));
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

    const CASES: [(&str, &str); 9] = [
        ("low-platform", r#"{ kind = "low_platform" }"#),
        ("straight-w", r#"{ kind = "straight", front = "w" }"#),
        (
            "straight-raised",
            r#"{ kind = "straight", front = "w", features = ["raised"] }"#,
        ),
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
            "skew-nw-se-raised",
            r#"{ kind = "skew", front = "s", style = "nw_se", features = ["raised"] }"#,
        ),
        ("overpass", r#"{ kind = "overpass", style = "ne_sw" }"#),
        (
            "overpass-turn",
            r#"{ kind = "overpass", front = "s", style = "ne_sw", features = ["turn"] }"#,
        ),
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
    fn a_skew_road_slants_toward_its_style_corner() {
        // Front n: the road's high (north) end lies toward the style's north corner in x.
        for (style, sign) in [("ne_sw", 1.0), ("nw_se", -1.0)] {
            let text: &'static str = Box::leak(
                format!(r#"{{ kind = "skew", front = "n", style = "{style}" }}"#).into_boxed_str(),
            );
            let size = [18.0, 1.5, 12.0];
            let mesh = mesh(text, size, 420);
            let x_north = mean_x(&mesh, swatch::ROAD, |z| z > 4.0).unwrap();
            let x_south = mean_x(&mesh, swatch::ROAD, |z| z < -4.0).unwrap();
            assert!(
                (x_north - x_south) * sign > 0.25 * size[0],
                "{style}: the road shifts only {} m",
                x_north - x_south
            );
        }
    }

    #[test]
    fn a_raised_ramp_starts_at_half_height() {
        let size = [16.0, 3.0, 12.0];
        let mesh = mesh(
            r#"{ kind = "straight", front = "w", features = ["raised"] }"#,
            size,
            420,
        );
        // The low end is at +x for a west-facing ramp.
        let low = mean_height(&mesh, swatch::ROAD, |x, _| x > 0.45 * size[0]).unwrap();
        assert!(
            low > 0.45 * size[1],
            "the raised road starts at {low} m of {}",
            size[1]
        );
    }

    /// The mean `x` of the corners painted `colour` whose `z` satisfies `keep`.
    fn mean_x(mesh: &OpenModelMesh, colour: Colour, keep: impl Fn(f32) -> bool) -> Option<f32> {
        let (mut sum, mut n) = (0.0, 0);
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, c) in corners.iter().zip(colours) {
                if *c == colour.0 && keep(p[2]) {
                    sum += p[0];
                    n += 1;
                }
            }
        }
        (n > 0).then(|| sum / n as f32)
    }

    #[test]
    fn an_overpass_has_a_gap_under_its_deck() {
        for text in [
            r#"{ kind = "overpass", style = "ne_sw" }"#,
            r#"{ kind = "overpass", style = "ne_sw", features = ["turn"] }"#,
        ] {
            let size = [16.0, 3.4, 14.0];
            let mesh = mesh(text, size, 440);
            let concrete: Vec<[f32; 3]> = corners_of(&mesh, swatch::CONCRETE);
            let grass: Vec<[f32; 3]> = corners_of(&mesh, swatch::GRASS);
            let road: Vec<[f32; 3]> = corners_of(&mesh, swatch::ROAD);
            assert!(!concrete.is_empty() && !grass.is_empty(), "{text}: draws");
            assert!(
                road.iter().all(|p| p[1] >= 0.78 * size[1]),
                "{text}: the road stays level and high"
            );
            // Under the deck, between the abutments, no grass corner stands: the deck's middle
            // is the concrete corners' centre in plan, and no grass corner lies near it.
            let n = concrete.len() as f32;
            let mid = concrete
                .iter()
                .fold([0.0, 0.0], |acc, p| [acc[0] + p[0] / n, acc[1] + p[2] / n]);
            let near = grass
                .iter()
                .any(|p| (p[0] - mid[0]).hypot(p[2] - mid[1]) < 0.06 * 14.0);
            assert!(!near, "{text}: bank stands under the deck's middle");
        }
    }

    fn corners_of(mesh: &OpenModelMesh, colour: Colour) -> Vec<[f32; 3]> {
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .flat_map(|((corners, _), colours)| corners.iter().zip(colours))
            .filter(|(_, c)| **c == colour.0)
            .map(|(p, _)| *p)
            .collect()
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
                } else if *c == swatch::WHITE.0 {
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
            r#"{ kind = "straight", features = ["turn"] }"#,
            r#"{ kind = "overpass", style = "ne_sw", features = ["raised"] }"#,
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
