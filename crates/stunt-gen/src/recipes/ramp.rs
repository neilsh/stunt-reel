//! The ramp recipe (#2576, #2336): a low patchwork-topped block with a ramp up its side and a low
//! pad, and the pieces of a highway built on grass banks.
//!
//! A highway piece is a road with edge lines and a dashed centre painted flush into it, on a
//! two-facet grass bank ([`crate::parts::ramp`]), built straight along local `+z` and then warped
//! onto its route in plan.
//! Each row names where its road crosses the box faces, read off the original in 48ths of a
//! face, so the road meets the next piece's road where the game's does: `straight` rises from
//! one face to the opposite one, sheared when its two crossings sit at different places, and
//! `overpass` crosses the box level over a deck with an open corridor beneath it.
//! `low_platform` keeps its filled-embankment masses design.

use serde::Deserialize;

use crate::parts::railing::{Railing, railing};
use crate::parts::ramp::{Bank, Flanks, Station, bank, road};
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
    /// A road on a grass bank rising from its first crossing to its second, on the opposite face.
    Straight,
    /// A level road on grass banks over a deck with an open corridor beneath, between crossings
    /// on any two faces.
    Overpass,
}

/// Extras of a ramp.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Guard rails along the road's edges, standing up to the box's top: along the upper part
    /// of a `straight` ramp, over the deck of an `overpass`.
    Rails,
    /// A concrete wall in place of the grass flanks, with a grass verge beside it (`straight`).
    Walled,
    /// The low end starts at half height: the upper piece of a two-piece ramp (`straight`).
    Raised,
}

impl Feature {
    /// Whether a `kind` row may name this feature.
    const fn fits(self, kind: Kind) -> bool {
        matches!(
            (self, kind),
            (Self::Rails | Self::Walled | Self::Raised, Kind::Straight)
                | (Self::Rails, Kind::Overpass)
        )
    }
}

/// A span along a box face or across the box, written `<letter><from>-<to>` with `from` and `to`
/// in 48ths of the box, counted from its `-x` or `-z` end.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(try_from = "String")]
pub struct Span {
    /// For a road crossing, the face it crosses (`n`, `e`, `s` or `w`); for an overpass's
    /// corridor, the axis it runs along (`x` or `z`).
    letter: char,
    /// The span's two ends in 48ths, the first the lower.
    at: [u8; 2],
}

impl TryFrom<String> for Span {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let bad = || format!("{text:?} is not a letter then <from>-<to> in 48ths, from < to <= 48");
        let mut chars = text.chars();
        let letter = chars
            .next()
            .filter(|c| "neswxz".contains(*c))
            .ok_or_else(bad)?;
        let (from, to) = chars.as_str().split_once('-').ok_or_else(bad)?;
        let at = [from, to].map(|n| n.parse::<u8>().ok());
        match at {
            [Some(from), Some(to)] if from < to && to <= 48 => Ok(Self {
                letter,
                at: [from, to],
            }),
            _ => Err(bad()),
        }
    }
}

impl Span {
    /// The face a road crossing lies on.
    const fn face(self) -> Option<Side> {
        match self.letter {
            'n' => Some(Side::N),
            'e' => Some(Side::E),
            's' => Some(Side::S),
            'w' => Some(Side::W),
            _ => None,
        }
    }

    /// Where a road crossing's middle lies along box axis `axis` (`x` or `z`), in 48ths from
    /// that axis's negative end: at the span's middle on a face along `axis`, else at 0 or 48.
    fn middle_along(self, axis: char) -> f32 {
        let d = self.face().map_or([0.0; 3], Side::dir);
        let out = if axis == 'x' { d[0] } else { d[2] };
        if out == 0.0 {
            f32::midpoint(f32::from(self.at[0]), f32::from(self.at[1]))
        } else {
            24.0f32.mul_add(out, 24.0)
        }
    }

    /// The span's ends as distances from the box's middle along an axis `extent` metres long.
    fn along(self, extent: f32) -> [f32; 2] {
        self.at.map(|k| (f32::from(k) / 48.0 - 0.5) * extent)
    }
}

/// What a ramp row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which ramp it is.
    pub kind: Kind,
    /// Where the road crosses the box faces, first its low or entry end, then its high or exit
    /// end: `straight` and `overpass` rows name both, read off the original.
    #[serde(default)]
    pub road: Vec<Span>,
    /// The axis an overpass's open corridor runs along and where it lies across the box, as `x`
    /// or `z` then its span.
    #[serde(default)]
    pub under: Option<Span>,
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
    /// Kept in metres, so each road end stays where its row puts it on the face.
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        match p.kind {
            Kind::LowPlatform => build_masses(&low_platform(), site, m),
            Kind::Straight => ramp(p, site, m),
            Kind::Overpass => overpass(p, site, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let faces: Vec<Option<Side>> = p.road.iter().map(|s| s.face()).collect();
        let refuse = |why: &str| Err(RecipeError::invalid(why.to_owned()));
        match p.kind {
            Kind::LowPlatform => {
                if !p.road.is_empty() || p.under.is_some() || !p.features.is_empty() {
                    return refuse("a low_platform ramp takes no road, under or features");
                }
                return check_up_to(&low_platform(), MASSES).map_err(RecipeError::from);
            }
            Kind::Straight | Kind::Overpass => {}
        }
        let [Some(a), Some(b)] = faces.as_slice() else {
            return refuse("road needs two crossings, each a face n, e, s or w then <from>-<to>");
        };
        let opposite = a
            .dir()
            .iter()
            .zip(b.dir())
            .all(|(u, v)| (u + v).abs() < 1e-6);
        if p.kind == Kind::Straight {
            if !opposite {
                return refuse("a straight ramp's crossings lie on opposite faces");
            }
            if p.under.is_some() {
                return refuse("under is only for an overpass");
            }
        } else {
            if a == b {
                return refuse("an overpass's crossings lie on two faces");
            }
            let Some(
                under @ Span {
                    letter: 'x' | 'z', ..
                },
            ) = p.under
            else {
                return refuse("an overpass needs under, x or z then <from>-<to>");
            };
            // The road must cross both corridor walls: its ends' middles lie either side of
            // the corridor, across the axis it runs along.
            let across = if under.letter == 'x' { 'z' } else { 'x' };
            let side = |r: &Span| {
                let c = r.middle_along(across);
                i8::from(c > f32::from(under.at[1])) - i8::from(c < f32::from(under.at[0]))
            };
            let sides: Vec<i8> = p.road.iter().map(side).collect();
            if !matches!(sides.as_slice(), [-1, 1] | [1, -1]) {
                return refuse("an overpass's road ends lie either side of its corridor");
            }
            // `Corridor::cut` skips a wall the road meets at a shallow angle. `check` has no
            // box, so this lays the route in a square nominal one; a row's own box can still
            // differ, and `overpass` then draws nothing.
            if overpass_route(p, NOMINAL, 0.0).is_none() {
                return refuse("an overpass's road crosses both corridor walls at a usable angle");
            }
        }
        if let Some(f) = p.features.iter().find(|f| !f.fits(p.kind)) {
            return Err(RecipeError::invalid(format!(
                "feature {f:?} is not drawn on a {:?} ramp",
                p.kind
            )));
        }
        Ok(())
    }
}

/// The bank's colour.
const BANK: Colour = swatch::GRASS;
/// The road's colour.
const ROAD: Colour = swatch::ROAD;
/// The walls', deck's and abutments' colour.
const KERB: Colour = swatch::CONCRETE;
/// The edge lines' colour.
const EDGE: Colour = swatch::WHITE;
/// The centre dashes' colour.
const DASH: Colour = swatch::WHITE;
/// The guard rails' colour.
const RAIL: Colour = swatch::CHROME;

/// How far guard rails stand above the road, metres: the originals' boxes reach this far above
/// a railed road (0x0417's 3.38 m box over its 3 m road).
const RAIL_RISE: f32 = 0.38;
/// The share of the box height a raised ramp's road starts at.
const RAISED: f32 = 0.5;
/// The share of the box height an overpass deck's underside stands at (0x0417's deck underside,
/// 2.625 m in its 3.38 m box).
const DECK_UNDER: f32 = 0.78;
/// The square box `check` lays an overpass's route in, a metre per 48th.
const NOMINAL: [f32; 3] = [48.0, 3.0, 48.0];

/// A road's cross-section on its bank, in local metres across the road.
#[derive(Clone, Copy, Debug)]
struct Section {
    /// The paved half-width, to the edge lines' outer edges.
    half: f32,
    /// The bank's foot half-width where its top is highest.
    foot: f32,
}

impl Section {
    /// A road `half` wide either side, its bank reaching three times as far at its highest.
    const fn of(half: f32) -> Self {
        Self {
            half,
            foot: 3.0 * half,
        }
    }
    const fn half_top(self) -> f32 {
        1.04 * self.half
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

    /// The width of an edge line or a centre dash.
    const fn mark_width(self) -> f32 {
        0.096 * self.half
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
}

impl Heights {
    fn of(h: f32) -> Self {
        Self {
            h,
            lip: (0.02 * h).max(0.02),
            thick: (0.04 * h).max(0.05).min(0.2 * h),
        }
    }
}

/// How far below the box's top a row's road runs: room for its rails, if any.
fn rise(p: &Params) -> f32 {
    if p.has(Feature::Rails) {
        RAIL_RISE
    } else {
        0.0
    }
}

/// One end of a road on a box face, in plan.
#[derive(Clone, Copy, Debug)]
struct End {
    /// The crossing's middle.
    at: [f32; 2],
    /// Half the crossing's length along the face.
    half: f32,
    /// The face's direction, from the crossing's lower end to its higher.
    along: [f32; 2],
    /// The direction into the box, square to the face.
    inward: [f32; 2],
}

impl End {
    /// Where `span` crosses its face of a box `size` (w, h, l) about the floor's middle.
    fn of(span: Span, size: [f32; 3]) -> Option<Self> {
        let d = span.face()?.dir();
        let (normal, along, extent, out) = if d[0] == 0.0 {
            ([0.0, d[2]], [1.0f32, 0.0], size[0], 0.5 * size[2])
        } else {
            ([d[0], 0.0], [0.0f32, 1.0], size[2], 0.5 * size[0])
        };
        let [a, b] = span.along(extent);
        let mid = f32::midpoint(a, b);
        Some(Self {
            at: [
                along[0].mul_add(mid, normal[0] * out),
                along[1].mul_add(mid, normal[1] * out),
            ],
            half: 0.5 * (b - a),
            along,
            inward: [-normal[0], -normal[1]],
        })
    }

    /// The end's cut for a road `half` wide either side, leaving along `dir`: along the face,
    /// pointing to the road's left, scaled so the road's edges land on the crossing's ends.
    fn across(self, dir: [f32; 2], half: f32) -> [f32; 2] {
        let left = [dir[1], -dir[0]];
        let sign = self.along[0]
            .mul_add(left[0], self.along[1] * left[1])
            .signum();
        let k = sign * self.half / half;
        [self.along[0] * k, self.along[1] * k]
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

/// The waypoints of a road from `entry` to `exit`, `half` wide either side, with `lead` metres
/// square to each face whose crossing is square (no longer than the road is wide) before it
/// turns toward the other end; each end cut along its face, each bend mitred.
fn waypoints(entry: End, exit: End, half: f32, lead: f32, tops: [f32; 2]) -> Vec<Waypoint> {
    let square = |e: End| e.half <= 1.05 * half;
    let step = |e: End| {
        [
            e.inward[0].mul_add(lead, e.at[0]),
            e.inward[1].mul_add(lead, e.at[1]),
        ]
    };
    let mut ats = vec![entry.at];
    if lead > 0.0 && square(entry) {
        ats.push(step(entry));
    }
    if lead > 0.0 && square(exit) {
        ats.push(step(exit));
    }
    ats.push(exit.at);
    let n = ats.len();
    let length: f32 = ats
        .windows(2)
        .map(|w| match w {
            [a, b] => (b[0] - a[0]).hypot(b[1] - a[1]),
            _ => 0.0,
        })
        .sum();
    let mut run = 0.0;
    let mut points: Vec<Waypoint> = Vec::with_capacity(n);
    for &at in &ats {
        if let Some(prev) = points.last() {
            run += (at[0] - prev.at[0]).hypot(at[1] - prev.at[1]);
        }
        let f = if length > 0.0 { run / length } else { 0.0 };
        points.push(Waypoint {
            at,
            across: [0.0, 0.0],
            top: (tops[1] - tops[0]).mul_add(f, tops[0]),
        });
    }
    mitre(&mut points);
    let dir = |a: [f32; 2], b: [f32; 2]| {
        let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-6);
        [(b[0] - a[0]) / len, (b[1] - a[1]) / len]
    };
    if let (Some(&a), Some(&b), Some(first)) = (ats.first(), ats.get(1), points.first_mut()) {
        first.across = entry.across(dir(a, b), half);
    }
    if let (Some(&a), Some(&b), Some(last)) =
        (ats.get(n.saturating_sub(2)), ats.last(), points.last_mut())
    {
        last.across = exit.across(dir(a, b), half);
    }
    points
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

    /// `local`, built along local `+z` with its left on `+x`, laid onto the route in plan and
    /// held inside the box `size`: a bank reaching past a face is pressed flat against it, and
    /// with `keep` against that wall too.
    fn lay(&self, local: Model, size: [f32; 3], keep: Option<Wall>) -> Model {
        let (hw, hl) = (0.5 * size[0], 0.5 * size[2]);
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
            let mut plan = [n[0].mul_add(p[0], at[0]), n[1].mul_add(p[0], at[1])];
            if let Some(wall) = keep {
                plan = wall.hold(plan);
            }
            [plan[0].clamp(-hw, hw), p[1], plan[1].clamp(-hl, hl)]
        })
    }
}

/// One wall of a corridor in plan and the side of it a bank must stay on.
#[derive(Clone, Copy, Debug)]
struct Wall {
    /// The wall's normal, along a box axis.
    normal: [f32; 2],
    /// The wall's distance along `normal` from the box's middle.
    at: f32,
    /// `1` to keep points beyond the wall along `normal`, `-1` to keep them short of it.
    side: f32,
}

impl Wall {
    /// `plan`, moved square to the wall onto it when it lies on the wrong side.
    fn hold(self, plan: [f32; 2]) -> [f32; 2] {
        let c = self.normal[0].mul_add(plan[0], self.normal[1] * plan[1]);
        let past = (self.at - c) * self.side;
        if past > 0.0 {
            let d = self.at - c;
            [
                self.normal[0].mul_add(d, plan[0]),
                self.normal[1].mul_add(d, plan[1]),
            ]
        } else {
            plan
        }
    }
}

/// A road from local `from` to `to` along `route`, its lines painted flush into its top: the
/// slab is laid as side-by-side strips of one thickness.
struct Paving {
    /// The white edge lines; or the whole road as one plain slab when the budget is short.
    edges: Model,
    /// The road between the edge lines, plain until [`Paving::dash`] paints its centre.
    middle: Model,
}

impl Paving {
    /// The paving, spent from `budget` whole, plain between its edge lines.
    fn lay(
        route: &Route,
        from: f32,
        to: f32,
        section: Section,
        t: Heights,
        budget: &mut Budget,
    ) -> Self {
        let (half, w) = (section.half, section.mark_width());
        let path = |side: f32| route.stations(side, from, to, 0.0, None);
        let mut edges = Model::new();
        for sign in [-1.0, 1.0] {
            edges.push(road(&path(sign * (half - 0.5 * w)), 0.5 * w, t.thick, EDGE));
        }
        let middle = road(&path(0.0), half - w, t.thick, ROAD);
        if budget.spend(edges.tris() + middle.tris()) {
            return Self { edges, middle };
        }
        let mut plain = Model::new();
        plain.try_add(budget, road(&path(0.0), half, t.thick, ROAD));
        Self {
            edges: plain,
            middle: Model::new(),
        }
    }

    /// The paving with its middle laid as two lanes and a centre strip of seven white dashes
    /// and road-coloured gaps, fewer and longer when `budget`, with the plain middle's
    /// triangles given back, cannot pay for seven; the plain middle when it cannot pay for one.
    fn dash(
        self,
        route: &Route,
        from: f32,
        to: f32,
        section: Section,
        t: Heights,
        budget: &mut Budget,
    ) -> Model {
        let mut out = self.edges;
        if self.middle.tris() == 0 {
            return out;
        }
        let (half, w) = (section.half, section.mark_width());
        let strip = |side: f32, a: f32, b: f32, width: f32, colour: Colour| {
            road(
                &route.stations(side, a, b, 0.0, None),
                width,
                t.thick,
                colour,
            )
        };
        let mut lanes = Model::new();
        for sign in [-1.0, 1.0] {
            lanes.push(strip(
                sign * 0.5 * (half - 0.5 * w),
                from,
                to,
                0.5 * (half - 1.5 * w),
                ROAD,
            ));
        }
        for dashes in [7u8, 3, 1] {
            // A dash takes four sevenths of its period, the gap after it the rest; the last dash
            // ends at `to`.
            let period = (to - from) / (f32::from(dashes) - 3.0 / 7.0);
            let dash = 4.0 / 7.0 * period;
            let mut middle = lanes.clone();
            for k in 0..dashes {
                let at = f32::from(k).mul_add(period, from);
                middle.push(strip(0.0, at, at + dash, 0.5 * w, DASH));
                if k + 1 < dashes {
                    middle.push(strip(0.0, at + dash, at + period, 0.5 * w, ROAD));
                }
            }
            let mut spare = Budget(budget.left() + self.middle.tris());
            if out.try_add(&mut spare, middle) {
                *budget = spare;
                return out;
            }
        }
        out.push(self.middle);
        out
    }
}

/// A pair of guard rails, one along each side of the road over `path`'s local `(side, top,
/// along)` points mirrored across the centreline: railings with posts while `budget` pays for
/// them, else thin solid parapets; none when it pays for neither.
fn rails(points: &[[f32; 3]], spacing: f32, budget: &mut Budget) -> Model {
    let spec = Railing {
        post_spacing: spacing,
        rails: 1,
        ..Railing::new(RAIL_RISE)
    };
    let side = |sign: f32, inset: f32| -> Vec<[f32; 3]> {
        points
            .iter()
            .map(|p| [sign * (p[0] - inset), p[1], p[2]])
            .collect()
    };
    let mut out = Model::new();
    let mut railings = Model::new();
    for sign in [-1.0, 1.0] {
        railings.push(railing(Path::new(&side(sign, spec.post_half)), spec, RAIL));
    }
    if out.try_add(budget, railings) {
        return out;
    }
    let mut parapets = Model::new();
    for sign in [-1.0, 1.0] {
        let path: Vec<Station> = side(sign, spec.rail_half)
            .iter()
            .map(|p| Station {
                at: [p[0], p[2]],
                top: p[1],
            })
            .collect();
        parapets.push(road(&path, spec.rail_half, RAIL_RISE, RAIL));
    }
    out.try_add(budget, parapets);
    out
}

/// A bank along `route` and the paving on it, built locally, spending `budget` on the bank and
/// then the paving with a plain centre: a grass bank, or with `walled` a straight-sided
/// concrete one.
fn highway(
    route: &Route,
    section: Section,
    t: Heights,
    walled: bool,
    budget: &mut Budget,
) -> (Model, Paving) {
    let end = route.length();
    let top = route.points.iter().map(|w| w.top).fold(0.0, f32::max);
    let (spec, colour) = if walled {
        let spec = Bank {
            flanks: Flanks::None,
            ..section.bank(top, t.lip, Flanks::None)
        };
        (spec, KERB)
    } else {
        (section.bank(top, t.lip, Flanks::Both), BANK)
    };
    let mut local = Model::new();
    local.try_add(
        budget,
        bank(&route.stations(0.0, 0.0, end, 0.0, None), spec, colour),
    );
    let paving = Paving::lay(route, 0.0, end, section, t, budget);
    (local, paving)
}

/// The two ends of a row's road, entry then exit.
fn ends(p: &Params, size: [f32; 3]) -> Option<[End; 2]> {
    match p.road.as_slice() {
        [a, b] => Some([End::of(*a, size)?, End::of(*b, size)?]),
        _ => None,
    }
}

/// A `straight` ramp: a road on a grass bank rising from its entry crossing to its exit one on
/// the opposite face, sheared when the two lie at different places along their faces.
fn ramp(p: &Params, site: &Site, m: &mut Model) {
    let Some([entry, exit]) = ends(p, site.size) else {
        return;
    };
    let t = Heights::of(site.size[1]);
    let high = t.h - t.thick - rise(p);
    let low = if p.has(Feature::Raised) {
        t.h.mul_add(RAISED, -t.thick)
    } else {
        0.0
    };
    let half = entry.half.min(exit.half);
    let section = Section::of(half);
    let route = Route::new(waypoints(entry, exit, half, 0.0, [low, high]));
    let mut budget = site.budget();
    let walled = p.has(Feature::Walled);
    let (mut local, paving) = highway(&route, section, t, walled, &mut budget);
    let end = route.length();
    if walled {
        // A grass verge against the wall's left side over the low part.
        let verge = [
            Station {
                at: [1.6 * half, 0.0],
                top: low.max(t.lip),
            },
            Station {
                at: [1.6 * half, 0.35 * end],
                top: 0.18f32.mul_add(t.h, low),
            },
        ];
        let spec = Bank {
            half_top: 0.3 * half,
            run: 0.3 * half / (0.18 * t.h),
            knee: 0.0,
            knee_run: 0.0,
            flanks: Flanks::Left,
            lip: t.lip,
        };
        local.try_add(&mut budget, bank(&verge, spec, BANK));
    }
    if p.has(Feature::Rails) {
        let points = [0.45, 1.0].map(|a| [half, route.top_at(a * end) + t.thick, a * end]);
        local.push(rails(
            &points,
            Railing::new(RAIL_RISE).post_spacing,
            &mut budget,
        ));
    }
    local.push(paving.dash(&route, 0.0, end, section, t, &mut budget));
    m.push(route.lay(local, site.size, None));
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

/// A straight corridor in plan, open from one box face to the other: the band of points whose
/// distance along `normal` lies within `half` of `centre`.
#[derive(Clone, Copy, Debug)]
struct Corridor {
    run: [f32; 2],
    normal: [f32; 2],
    centre: f32,
    half: f32,
}

impl Corridor {
    /// `points` with a waypoint added where the centreline first crosses each of the corridor's
    /// two walls, each cut along the wall; and those two waypoints' indices, in route order.
    fn cut(self, points: &[Waypoint]) -> (Vec<Waypoint>, Option<[usize; 2]>) {
        let coord = |p: [f32; 2]| self.normal[0].mul_add(p[0], self.normal[1] * p[1]);
        let mut out = Vec::with_capacity(points.len() + 2);
        let mut walls = Vec::new();
        for pair in points.windows(2) {
            let [a, b] = pair else { continue };
            out.push(*a);
            let (ca, cb) = (coord(a.at), coord(b.at));
            let mut hits: Vec<f32> = [self.centre - self.half, self.centre + self.half]
                .into_iter()
                .filter(|&w| (ca - w) * (cb - w) < 0.0)
                .map(|w| (w - ca) / (cb - ca))
                .collect();
            hits.sort_by(f32::total_cmp);
            let (dx, dz) = (b.at[0] - a.at[0], b.at[1] - a.at[1]);
            let len = dx.hypot(dz).max(1e-6);
            let left = [dz / len, -dx / len];
            let dot = self.run[0].mul_add(left[0], self.run[1] * left[1]);
            if dot.abs() < 0.2 {
                continue;
            }
            for f in hits {
                if walls.len() < 2 {
                    walls.push(out.len());
                    out.push(Waypoint {
                        at: [(dx).mul_add(f, a.at[0]), dz.mul_add(f, a.at[1])],
                        across: [self.run[0] / dot, self.run[1] / dot],
                        top: (b.top - a.top).mul_add(f, a.top),
                    });
                }
            }
        }
        if let Some(last) = points.last() {
            out.push(*last);
        }
        let walls = match walls.as_slice() {
            [g0, g1] => Some([*g0, *g1]),
            _ => None,
        };
        (out, walls)
    }
}

/// A level road on two grass banks and a deck over an open corridor, between its two
/// crossings: in square to a face whose crossing is square, a bend, then on toward the other.
/// The corridor runs straight through the box where the row's `under` puts it, so a road
/// beneath lines up with the pieces beside it.
fn overpass(p: &Params, site: &Site, m: &mut Model) {
    let t = Heights::of(site.size[1]);
    let level = t.h - t.thick - rise(p);
    // `check` refuses a row whose road does not cross both corridor walls in a square box; at
    // this box a shallow crossing can still leave no route, and the piece draws nothing.
    let (Some([entry, exit]), Some((route, corridor, [g0, g1]))) =
        (ends(p, site.size), overpass_route(p, site.size, level))
    else {
        return;
    };
    let half = entry.half.min(exit.half);
    let section = Section::of(half);
    let end = route.length();
    let thin = 0.02 * end;
    let mut budget = site.budget();
    let spec = section.bank(level, t.lip, Flanks::Both);
    // Each bank, with its concrete abutment slice facing the gap, stays on its own side of the
    // corridor.
    let wall = |at: [f32; 2]| {
        let side = (corridor.normal[0].mul_add(at[0], corridor.normal[1] * at[1])
            - corridor.centre)
            .signum();
        Wall {
            normal: corridor.normal,
            at: side.mul_add(corridor.half, corridor.centre),
            side,
        }
    };
    for (from, to, abut, at) in [
        (0.0, g0 - thin, g0, entry.at),
        (g1 + thin, end, g1, exit.at),
    ] {
        let mut side = Model::new();
        side.try_add(
            &mut budget,
            bank(&route.stations(0.0, from, to, 0.0, None), spec, BANK),
        );
        let (a, b) = if abut < from {
            (abut, from)
        } else {
            (to, abut)
        };
        side.try_add(
            &mut budget,
            bank(&route.stations(0.0, a, b, 0.0, None), spec, KERB),
        );
        m.push(route.lay(side, site.size, Some(wall(at))));
    }
    let paving = Paving::lay(&route, 0.0, end, section, t, &mut budget);
    let mut local = Model::new();
    let under_deck = t.h * DECK_UNDER;
    let deck = route.stations(0.0, g0 - thin, g1 + thin, 0.0, Some(under_deck));
    local.try_add(
        &mut budget,
        road(&deck, section.half_top(), level - under_deck, KERB),
    );
    if p.has(Feature::Rails) {
        let points: Vec<[f32; 3]> = route
            .stations(half, g0 - 2.0 * thin, g1 + 2.0 * thin, t.thick, None)
            .iter()
            .map(|s| [s.at[0], s.top, s.at[1]])
            .collect();
        local.push(rails(&points, 4.0, &mut budget));
    }
    local.push(paving.dash(&route, 0.0, end, section, t, &mut budget));
    m.push(route.lay(local, site.size, None));
}

/// An overpass row's level route at `level` in a box `size` (w, h, l), its corridor, and where
/// along the route it crosses the corridor's two walls; `None` when it does not cross both.
fn overpass_route(p: &Params, size: [f32; 3], level: f32) -> Option<(Route, Corridor, [f32; 2])> {
    let ([entry, exit], under) = (ends(p, size)?, p.under?);
    let half = entry.half.min(exit.half);
    let points = waypoints(entry, exit, half, 1.75 * half, [level, level]);
    let (run, normal, extent) = if under.letter == 'x' {
        ([1.0, 0.0], [0.0, 1.0], size[2])
    } else {
        ([0.0, 1.0], [1.0, 0.0], size[0])
    };
    let [a, b] = under.along(extent);
    let corridor = Corridor {
        run,
        normal,
        centre: f32::midpoint(a, b),
        half: 0.5 * (b - a),
    };
    let (points, walls) = corridor.cut(&points);
    let route = Route::new(points);
    let [g0, g1] = walls?.map(|i| route.s.get(i).copied());
    Some((route, corridor, [g0?, g1?]))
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

    /// The sample rows' params and their game boxes (w, h, l).
    const STRAIGHT: &str =
        r#"{ kind = "straight", road = ["e24-40", "w16-32"], features = ["raised"] }"#;
    const SHEARED: &str = r#"{ kind = "straight", road = ["s0-16", "n21-37"] }"#;
    const TURN: &str = r#"{ kind = "overpass", road = ["e21-34", "s0-18"], under = "z26-36", features = ["rails"] }"#;
    const THROUGH: &str = r#"{ kind = "overpass", road = ["e30-48", "s14-27"], under = "x12-22" }"#;

    const CASES: [(&str, &str); 8] = [
        ("low-platform", r#"{ kind = "low_platform" }"#),
        (
            "straight",
            r#"{ kind = "straight", road = ["s16-32", "n16-32"] }"#,
        ),
        ("straight-raised", STRAIGHT),
        (
            "straight-rails",
            r#"{ kind = "straight", road = ["s16-32", "n18-34"], features = ["rails"] }"#,
        ),
        (
            "straight-walled",
            r#"{ kind = "straight", road = ["n16-32", "s16-32"], features = ["walled", "rails"] }"#,
        ),
        ("sheared", SHEARED),
        ("overpass-turn", TURN),
        ("overpass-through", THROUGH),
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

    fn corners_of(mesh: &OpenModelMesh, colours: &[Colour]) -> Vec<[f32; 3]> {
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .flat_map(|((corners, _), cs)| corners.iter().zip(cs))
            .filter(|(_, c)| colours.iter().any(|k| **c == k.0))
            .map(|(p, _)| *p)
            .collect()
    }

    /// The mean height of the road corners whose plan point satisfies `keep`.
    fn mean_height(mesh: &OpenModelMesh, keep: impl Fn(f32, f32) -> bool) -> Option<f32> {
        let tops: Vec<f32> = corners_of(mesh, &[ROAD])
            .into_iter()
            .filter(|p| keep(p[0], p[2]))
            .map(|p| p[1])
            .collect();
        (!tops.is_empty()).then(|| tops.iter().sum::<f32>() / tops.len() as f32)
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
    fn spans_read_a_letter_and_48ths() {
        let span = Span::try_from("e24-40".to_owned()).unwrap();
        assert_eq!(span.face(), Some(Side::E));
        let [a, b] = span.along(12.0);
        assert!(a.abs() < 1e-5 && (b - 4.0).abs() < 1e-5, "{a}..{b}");
        for bad in ["e40-24", "e0-49", "e24", "24-40", "e2a-40", ""] {
            assert!(Span::try_from(bad.to_owned()).is_err(), "{bad} is refused");
        }
    }

    #[test]
    fn each_road_meets_its_crossings_at_their_heights() {
        // (row, box, entry and exit crossings as (face, from, to) in metres along the face from
        // its middle, and the road's surface height there): the originals' measures.
        type Crossings = [(Side, f32, f32, f32); 2];
        let rows: [(&'static str, [f32; 3], Crossings); 4] = [
            (
                STRAIGHT,
                [16.0, 3.0, 12.0],
                [(Side::E, 0.0, 4.0, 1.5), (Side::W, -2.0, 2.0, 3.0)],
            ),
            (
                SHEARED,
                [18.0, 1.5, 12.0],
                [(Side::S, -9.0, -3.0, 0.0), (Side::N, -1.0, 5.0, 1.5)],
            ),
            (
                TURN,
                [16.0, 3.38, 14.0],
                [(Side::E, -1.0, 3.0, 3.0), (Side::S, -8.0, -2.0, 3.0)],
            ),
            (
                THROUGH,
                [14.0, 3.0, 16.0],
                [(Side::E, 2.0, 8.0, 3.0), (Side::S, -3.0, 1.0, 3.0)],
            ),
        ];
        for (text, size, crossings) in rows {
            let mesh = mesh(text, size, 2000);
            let paved = corners_of(&mesh, &[ROAD, EDGE, DASH]);
            for (face, from, to, height) in crossings {
                let d = face.dir();
                let (axis, across, out) = if d[0] == 0.0 {
                    (2, 0, d[2] * 0.5 * size[2])
                } else {
                    (0, 2, d[0] * 0.5 * size[0])
                };
                let tol = 0.015 * size[across];
                let on: Vec<[f32; 3]> = paved
                    .iter()
                    .copied()
                    .filter(|p| (p[axis] - out).abs() < 1e-3)
                    .collect();
                assert!(!on.is_empty(), "{text} {face:?}: no paving on the face");
                let lo = on.iter().map(|p| p[across]).fold(f32::MAX, f32::min);
                let hi = on.iter().map(|p| p[across]).fold(f32::MIN, f32::max);
                let top = on.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
                assert!(
                    (lo - from).abs() <= tol && (hi - to).abs() <= tol,
                    "{text} {face:?}: crosses {lo}..{hi}, the original {from}..{to}"
                );
                assert!(
                    (top - height).abs() <= 0.04 * size[1] + 1e-3,
                    "{text} {face:?}: surface at {top}, the original {height}"
                );
                // Every paving corner on the face is the road's own slab there, at either end.
                let floor = height - Heights::of(size[1]).thick - 0.04 * size[1] - 1e-3;
                let bottom = on.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
                assert!(
                    bottom >= floor,
                    "{text} {face:?}: paving reaches down to {bottom} on the face"
                );
            }
        }
    }

    #[test]
    fn a_raised_ramp_starts_at_half_height() {
        let size = [16.0, 3.0, 12.0];
        let mesh = mesh(STRAIGHT, size, 420);
        // The low end is at +x.
        let low = mean_height(&mesh, |x, _| x > 0.45 * size[0]).unwrap();
        assert!(
            low > 0.45 * size[1] && low < 0.55 * size[1],
            "the raised road starts at {low} m of {}",
            size[1]
        );
        let high = mean_height(&mesh, |x, _| x < -0.45 * size[0]).unwrap();
        assert!(high > low + 0.3 * size[1], "it rises to {high} m");
    }

    #[test]
    fn an_overpass_leaves_its_corridor_open() {
        for (text, size, axis, from, to) in [
            (TURN, [16.0, 3.38, 14.0], 0, 2.0 / 3.0, 4.0),
            (THROUGH, [14.0, 3.0, 16.0], 2, -4.0, -2.0 / 3.0),
        ] {
            let mesh = mesh(text, size, 440);
            let inside = |p: &[f32; 3]| p[axis] > from + 1e-3 && p[axis] < to - 1e-3;
            let grass = corners_of(&mesh, &[BANK]);
            assert!(!grass.is_empty(), "{text}: draws its banks");
            assert!(
                !grass.iter().any(inside),
                "{text}: a bank stands in the corridor"
            );
            let over = mesh
                .triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, cs)| cs[0] == ROAD.0)
                .any(|((corners, _), _)| {
                    let mid = corners.iter().fold([0.0; 3], |acc, p| {
                        [
                            acc[0] + p[0] / 3.0,
                            acc[1] + p[1] / 3.0,
                            acc[2] + p[2] / 3.0,
                        ]
                    });
                    inside(&mid)
                });
            assert!(over, "{text}: the road crosses over it");
            let lowest = corners_of(&mesh, &[KERB])
                .into_iter()
                .filter(inside)
                .map(|p| p[1])
                .fold(f32::MAX, f32::min);
            assert!(
                (lowest - DECK_UNDER * size[1]).abs() < 1e-3,
                "{text}: the deck's underside is at {lowest}"
            );
        }
    }

    #[test]
    fn stripes_are_flush_with_the_road() {
        // The overpass's road is level: every stripe corner lies within the road's own heights.
        let mesh = mesh(TURN, [16.0, 3.38, 14.0], 440);
        let road = corners_of(&mesh, &[ROAD]);
        let white = corners_of(&mesh, &[EDGE]);
        assert!(!white.is_empty(), "the overpass draws stripes");
        let top = road.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        let low = road.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        for p in &white {
            assert!(
                (low - 1e-4..=top + 1e-4).contains(&p[1]),
                "a stripe corner at {} is off the road ({low}..{top})",
                p[1]
            );
        }
        assert!(
            white.iter().any(|p| (p[1] - top).abs() < 1e-4),
            "stripes reach the road's top"
        );
    }

    #[test]
    fn rows_that_do_not_fit_their_kind_are_refused() {
        for text in [
            r#"{ kind = "straight", road = ["e0-16"] }"#,
            r#"{ kind = "straight", road = ["e0-16", "n0-16"] }"#,
            r#"{ kind = "straight", road = ["e0-16", "w0-16"], under = "x0-8" }"#,
            r#"{ kind = "overpass", road = ["e0-16", "s0-16"] }"#,
            r#"{ kind = "overpass", road = ["e0-16", "e20-36"], under = "x0-8" }"#,
            r#"{ kind = "overpass", road = ["e0-16", "s0-16"], under = "q0-8" }"#,
            r#"{ kind = "overpass", road = ["e0-16", "s0-16"], under = "x0-8", features = ["raised"] }"#,
            r#"{ kind = "overpass", road = ["e0-16", "s0-16"], under = "x0-8", features = ["walled"] }"#,
            r#"{ kind = "low_platform", road = ["e0-16", "w0-16"] }"#,
            r#"{ kind = "straight", road = ["q0-16", "w0-16"] }"#,
            r#"{ kind = "overpass", road = ["e21-34", "s0-18"], under = "z0-20" }"#,
            r#"{ kind = "overpass", road = ["e21-34", "s0-18"], under = "x0-48" }"#,
            r#"{ kind = "overpass", road = ["e21-34", "s30-40"], under = "z0-20" }"#,
            // Ends either side, but the road meets the walls too shallow to cut them.
            r#"{ kind = "overpass", road = ["e20-21", "w26-27"], under = "x22-25" }"#,
            r#"{ kind = "straight", road = ["x0-16", "z0-16"] }"#,
            r#"{ kind = "straight", road = ["s0-16", "s20-30", "n0-16"] }"#,
            r#"{ kind = "overpass", road = ["e0-16", "s20-30", "w0-16"], under = "x30-40" }"#,
            r#"{ kind = "straight", road = [] }"#,
            r#"{ kind = "straight" }"#,
            r#"{ kind = "low_platform", under = "x0-8" }"#,
        ] {
            let value: toml::Value = toml::from_str(&format!("params = {text}")).unwrap();
            let params = value.get("params").cloned().unwrap();
            assert!(
                check_row(Ramp::NAME, params).is_err(),
                "{text} should be refused"
            );
        }
    }

    /// The road's centreline in plan, as the build lays it.
    fn centreline(text: &'static str, size: [f32; 3]) -> Vec<[f32; 2]> {
        let p: Params = crate::testing::toml_row(text).try_into().unwrap();
        let [entry, exit] = ends(&p, size).unwrap();
        let half = entry.half.min(exit.half);
        let lead = if p.kind == Kind::Overpass {
            1.75 * half
        } else {
            0.0
        };
        waypoints(entry, exit, half, lead, [0.0, 0.0])
            .iter()
            .map(|w| w.at)
            .collect()
    }

    /// How far `q` lies to the left of the nearest segment of `line`, signed.
    fn side_of(line: &[[f32; 2]], q: [f32; 2]) -> f32 {
        let mut best = (f32::MAX, 0.0);
        for w in line.windows(2) {
            let &[a, b] = w else { continue };
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let len2 = dx.mul_add(dx, dz * dz).max(1e-9);
            let t = (((q[0] - a[0]) * dx + (q[1] - a[1]) * dz) / len2).clamp(0.0, 1.0);
            let near = [dx.mul_add(t, a[0]), dz.mul_add(t, a[1])];
            let d = (q[0] - near[0]).hypot(q[1] - near[1]);
            if d < best.0 {
                // Left of the direction of travel is `[dz, -dx]`.
                let left = (q[0] - a[0]) * dz - (q[1] - a[1]) * dx;
                best = (d, d * left.signum());
            }
        }
        best.1
    }

    /// Whether a triangle in one of `colours`, facing up, covers plan point `q`.
    fn covered(mesh: &OpenModelMesh, colours: &[Colour], q: [f32; 2]) -> bool {
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, cs)| colours.iter().any(|k| cs[0] == k.0))
            .any(|((c, _), _)| {
                let [a, b, d] = c.map(|p| [p[0], p[2]]);
                let cross = |u: [f32; 2], v: [f32; 2], w: [f32; 2]| {
                    (v[0] - u[0]) * (w[1] - u[1]) - (v[1] - u[1]) * (w[0] - u[0])
                };
                let area = cross(a, b, d);
                if area.abs() < 1e-6 {
                    return false;
                }
                let s = [cross(a, b, q), cross(b, d, q), cross(d, a, q)];
                s.iter().all(|&x| x * area >= -1e-6)
            })
    }

    #[test]
    fn the_sample_rows_pave_their_whole_road_at_their_budgets() {
        // (row, box, the shapes.csv tris and near the loader budgets from).
        for (text, size, tris, near) in [
            (STRAIGHT, [16.0, 3.0, 12.0], 42, 2),
            (SHEARED, [18.0, 1.5, 12.0], 24, 2),
            (TURN, [16.0, 3.38, 14.0], 44, 2),
        ] {
            let mesh = mesh(text, size, budget(tris, near));
            let line = centreline(text, size);
            for w in line.windows(2) {
                for k in 1..10 {
                    let t = k as f32 / 10.0;
                    let q = [
                        (w[1][0] - w[0][0]).mul_add(t, w[0][0]),
                        (w[1][1] - w[0][1]).mul_add(t, w[0][1]),
                    ];
                    assert!(
                        covered(&mesh, &[ROAD, DASH], q),
                        "{text}: the road's centre is bare at {q:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn rails_stand_in_pairs_under_the_box_top() {
        for (text, size, budget) in [
            (TURN, [16.0, 3.38, 14.0], budget(44, 2)),
            (
                r#"{ kind = "straight", road = ["s16-32", "n16-32"], features = ["rails"] }"#,
                [32.0, 4.0, 56.0],
                budget(8, 1),
            ),
            (
                r#"{ kind = "straight", road = ["s8-40", "n8-40"], features = ["walled", "rails"] }"#,
                [8.0, 8.0, 48.0],
                budget(9, 1),
            ),
        ] {
            let mesh = mesh(text, size, budget);
            let line = centreline(text, size);
            let rails = corners_of(&mesh, &[RAIL]);
            assert!(!rails.is_empty(), "{text}: draws its rails");
            let left = rails
                .iter()
                .filter(|p| side_of(&line, [p[0], p[2]]) > 0.0)
                .count();
            assert!(
                left > 0 && left < rails.len(),
                "{text}: rails on one side only"
            );
            let top = rails.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            assert!(
                (top - size[1]).abs() < 0.02 * size[1],
                "{text}: rails reach {top}, the box top is {}",
                size[1]
            );
            // They stand on the road, whose top runs `RAIL_RISE` under the box's at the high end.
            let foot = rails.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
            assert!(
                foot >= 0.0 && foot <= size[1] - RAIL_RISE + 1e-3,
                "{text}: rails stand from {foot}"
            );
        }
    }

    /// The colour and mean height of the highest triangle facing up over plan point `q`.
    fn top_over(mesh: &OpenModelMesh, q: [f32; 2]) -> Option<([u8; 3], f32)> {
        let cross = |u: [f32; 2], v: [f32; 2], w: [f32; 2]| {
            (v[0] - u[0]) * (w[1] - u[1]) - (v[1] - u[1]) * (w[0] - u[0])
        };
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|((c, _), _)| {
                let [a, b, d] = c.map(|p| [p[0], p[2]]);
                let area = cross(a, b, d);
                area.abs() > 1e-6
                    && [cross(a, b, q), cross(b, d, q), cross(d, a, q)]
                        .iter()
                        .all(|&x| x * area >= -1e-6)
            })
            .map(|((c, _), cs)| (cs[0], (c[0][1] + c[1][1] + c[2][1]) / 3.0))
            .max_by(|x, y| x.1.total_cmp(&y.1))
    }

    #[test]
    fn the_shipped_overpass_shows_paving_at_its_centre_at_its_budget() {
        // 0x0417 at its catalog box and shipped budget: just inside its east crossing
        // (e21-34 of 14 m, z -0.875..2.917) the road's centre is paved at the road's top.
        let size = [16.0, 3.38, 14.0];
        let mesh = mesh(TURN, size, 440);
        let (colour, y) = top_over(&mesh, [7.5, 1.02]).expect("the road's centre is covered");
        assert!(
            colour == ROAD.0 || colour == DASH.0,
            "the road's centre shows {colour:?}"
        );
        let surface = size[1] - RAIL_RISE;
        assert!(
            (y - surface).abs() < 0.02,
            "the road's centre is at {y}, its top at {surface}"
        );
    }

    #[test]
    fn a_walled_ramp_stands_between_concrete_walls_beside_a_verge() {
        let text = r#"{ kind = "straight", road = ["s8-40", "n8-40"], features = ["walled"] }"#;
        let size = [8.0, 8.0, 48.0];
        let mesh = mesh(text, size, budget(9, 1));
        let wall = corners_of(&mesh, &[KERB]);
        let high = wall.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        assert!(high > 0.9 * size[1], "the wall reaches {high}");
        // Straight-sided: the wall's corners stand at two distances across the road, the
        // paving's half-width and no farther.
        let half = 0.5 * 32.0 / 48.0 * size[0];
        assert!(
            wall.iter().all(|p| p[0].abs() <= 1.04 * half + 1e-3),
            "the wall slopes out past the paving"
        );
        assert!(
            wall.iter().any(|p| p[1].abs() < 1e-3),
            "the wall stands on the ground"
        );
        // The only grass is the low verge, on the road's left over its low part.
        let grass = corners_of(&mesh, &[BANK]);
        let verge = grass.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        let t = Heights::of(size[1]);
        assert!(
            verge > 0.0 && verge <= 0.18f32.mul_add(t.h, t.lip) + 1e-3,
            "the grass reaches {verge}"
        );
        let line = centreline(text, size);
        assert!(
            grass.iter().all(|p| side_of(&line, [p[0], p[2]]) >= -1e-3),
            "grass stands right of the road"
        );
    }

    #[test]
    fn the_sample_rows_pass_check() {
        for text in [STRAIGHT, SHEARED, TURN, THROUGH] {
            let value: toml::Value = toml::from_str(&format!("params = {text}")).unwrap();
            let params = value.get("params").cloned().unwrap();
            assert!(check_row(Ramp::NAME, params).is_ok(), "{text} passes");
        }
    }
}
