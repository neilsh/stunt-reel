//! Flat roads from one end to another, bent or straight, with an optional stub joining one.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::Face;

/// Where a road or stub meets its neighbour: the straight cut across it, as two points.
///
/// Written `<face><from>-<to>` for a cut along one face, or as two points, each `<face><at>` on
/// a face or `<x>,<z>` in the box, at least one of them on a face; every number is in 48ths
/// from the box's `-x` or `-z` end.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(try_from = "String")]
pub struct End {
    /// The two points as `[x, z]` in 48ths.
    at: [[u8; 2]; 2],
}

impl TryFrom<String> for End {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let bad = || {
            format!("{text:?} is not a face span or two points, in 48ths, with one on a box face")
        };
        let at = if let Some((a, b)) = text.split_once(' ') {
            [point(a).ok_or_else(bad)?, point(b).ok_or_else(bad)?]
        } else {
            let (from, to) = text.split_once('-').ok_or_else(bad)?;
            let letter = from.get(..1).ok_or_else(bad)?;
            let to = format!("{letter}{to}");
            [point(from).ok_or_else(bad)?, point(&to).ok_or_else(bad)?]
        };
        let on_face = at.iter().flatten().any(|&v| v == 0 || v == 48);
        if at[0] == at[1] || !on_face {
            return Err(bad());
        }
        Ok(Self { at })
    }
}

/// The `[x, z]` of `<face><at>` or `<x>,<z>`, in 48ths.
fn point(text: &str) -> Option<[u8; 2]> {
    let number = |n: &str| n.parse::<u8>().ok().filter(|&n| n <= 48);
    if let Some((x, z)) = text.split_once(',') {
        return Some([number(x)?, number(z)?]);
    }
    let n = number(text.get(1..)?)?;
    match text.get(..1)? {
        "n" => Some([n, 48]),
        "s" => Some([n, 0]),
        "e" => Some([48, n]),
        "w" => Some([0, n]),
        _ => None,
    }
}

impl End {
    /// The cut's two points in metres of `bounds`.
    pub(super) fn cut(self, bounds: Box3) -> [[f32; 2]; 2] {
        self.at
            .map(|p| super::at(bounds, f32::from(p[0]) / 48.0, f32::from(p[1]) / 48.0))
    }

    /// The box face the cut lies along, as `(axis, face)` with axis 0 for `x` and 1 for `z` and
    /// face 0 or 48, if both points lie on one face.
    pub(super) fn face(self) -> Option<(usize, u8)> {
        let [p, q] = self.at;
        for (axis, (u, v)) in p.into_iter().zip(q).enumerate() {
            if u == v && (u == 0 || u == 48) {
                return Some((axis, u));
            }
        }
        None
    }
}

/// The white of the edge lines, as on the ramps the roads join.
const PAINT: Colour = swatch::WHITE;
/// A marking's width, metres.
const LINE_M: f32 = 0.19;
/// An edge line's inset from the road's side, as a share of the road's width.
const INSET: f32 = 0.06;
/// A centre dash's length and the gap after it, metres.
const DASH_M: f32 = 1.5;
/// How many straight pieces a bend is drawn with.
const PIECES: u8 = 6;
/// Share of the way from a stub's cut to the main road where a flare leaves its side.
const FLARE_FROM: f32 = 0.25;

type P = [f32; 2];

fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn scale(a: P, k: f32) -> P {
    [a[0] * k, a[1] * k]
}

fn dot(a: P, b: P) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

fn mid(cut: [P; 2]) -> P {
    scale(add(cut[0], cut[1]), 0.5)
}

/// The unit normal of `cut` on the side of `toward`.
fn inward(cut: [P; 2], toward: P) -> P {
    let d = sub(cut[1], cut[0]);
    let len = dot(d, d).sqrt().max(1e-6);
    let n = [-d[1] / len, d[0] / len];
    let side = dot(n, sub(toward, mid(cut)));
    if side < 0.0 { scale(n, -1.0) } else { n }
}

/// The ground faces of a road: quads laid edge to edge, one solid for each colour.
///
/// A [`Canvas`] would cut each quad along every later one's edges, many times over the budget
/// for a marked bend.
pub(super) struct Paving {
    bounds: Box3,
    slabs: Vec<(Colour, Solid)>,
}

impl Paving {
    /// Bare ground in `bounds`.
    pub(super) const fn new(bounds: Box3) -> Self {
        Self {
            bounds,
            slabs: Vec::new(),
        }
    }

    /// Adds the convex quad `corners`, kept inside the box, facing up.
    pub(super) fn quad(&mut self, corners: [P; 4], colour: Colour) {
        let (min, max) = (self.bounds.min(), self.bounds.max());
        let corners = corners.map(|p| [p[0].clamp(min[0], max[0]), p[1].clamp(min[2], max[2])]);
        let index = self.slabs.iter().position(|(c, _)| *c == colour);
        let index = index.unwrap_or_else(|| {
            let solid = Solid {
                verts: Vec::new(),
                faces: Vec::new(),
            };
            self.slabs.push((colour, solid));
            self.slabs.len() - 1
        });
        let Some((_, solid)) = self.slabs.get_mut(index) else {
            return;
        };
        let [p, q, r, t] = corners;
        for tri in [[p, q, r], [p, r, t]] {
            let [a, b, c] = tri;
            let turn = cross(sub(b, a), sub(c, a));
            if turn.abs() < 2e-4 {
                continue;
            }
            // Counter-clockwise in `(x, z)` winds down in 3D, so those are flipped.
            let ordered = if turn > 0.0 { [a, c, b] } else { [a, b, c] };
            let v = ordered.map(|[x, z]| {
                let at = [x, 0.0, z];
                let found = solid
                    .verts
                    .iter()
                    .position(|&v| v.map(f32::to_bits) == at.map(f32::to_bits));
                let i = found.unwrap_or_else(|| {
                    solid.verts.push(at);
                    solid.verts.len() - 1
                });
                u32::try_from(i).unwrap_or(u32::MAX)
            });
            solid.faces.push(Face { v, smooth: false });
        }
    }

    pub(super) fn into_model(self) -> Model {
        let mut model = Model::new();
        for (colour, solid) in self.slabs {
            if !solid.faces.is_empty() {
                model.add(solid, colour, Look::Flat);
            }
        }
        model
    }
}

fn cross(a: P, b: P) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

/// How a road runs from its first end to its second.
#[derive(Clone, Copy)]
pub(super) enum Run {
    /// One smooth bend leaving each cut square to it.
    Bent,
    /// Straight from cut to cut.
    Straight,
    /// Leaving the first face square, then bending one way only; see [`Sides::slant`].
    Slant,
}

/// A road's two sides, matched point for point from its first end to its second.
pub(super) struct Sides {
    pub(super) left: Vec<P>,
    pub(super) right: Vec<P>,
}

impl Sides {
    /// One smooth bend leaving each cut square to it, its width running from one cut's length
    /// to the other's.
    fn bend(a: [P; 2], b: [P; 2]) -> Self {
        let (ma, mb) = (mid(a), mid(b));
        let (da, db) = (inward(a, mb), inward(b, ma));
        let chord = sub(mb, ma);
        let reach = dot(chord, chord).sqrt() / 3.0;
        let control = [ma, add(ma, scale(da, reach)), add(mb, scale(db, reach)), mb];
        // Left of travel: `[-z, x]` of the direction.
        let travel_left = [-da[1], da[0]];
        let order = |cut: [P; 2], left: P| {
            if dot(sub(cut[0], cut[1]), left) >= 0.0 {
                cut
            } else {
                [cut[1], cut[0]]
            }
        };
        let [al, ar] = order(a, travel_left);
        let [bl, br] = order(b, [db[1], -db[0]]);
        let width = |p: P, q: P| dot(sub(p, q), sub(p, q)).sqrt();
        let (wa, wb) = (width(al, ar), width(bl, br));
        let mut left = vec![al];
        let mut right = vec![ar];
        let curve = cubic(control, PIECES);
        for (i, point) in (1..PIECES).zip(curve.iter().skip(1)) {
            let t = f32::from(i) / f32::from(PIECES);
            let (centre, along) = (point.position, point.slope);
            let len = dot(along, along).sqrt().max(1e-6);
            let side = [-along[1] / len, along[0] / len];
            let half = 0.5 * (wb - wa).mul_add(t, wa);
            left.push(add(centre, scale(side, half)));
            right.push(sub(centre, scale(side, half)));
        }
        left.push(bl);
        right.push(br);
        Self { left, right }
    }

    /// One straight quad from cut `a` to cut `b`, its sides paired so they do not cross: `b` is
    /// ordered so left-to-left plus right-to-right is the shorter total.
    pub(super) fn straight(a: [P; 2], b: [P; 2]) -> Self {
        let dist = |p: P, q: P| dot(sub(p, q), sub(p, q)).sqrt();
        let swapped = dist(a[0], b[1]) + dist(a[1], b[0]) < dist(a[0], b[0]) + dist(a[1], b[1]);
        let b = if swapped { [b[1], b[0]] } else { b };
        Self {
            left: vec![a[0], b[0]],
            right: vec![a[1], b[1]],
        }
    }

    /// A road leaving its first face square for a quarter of the way to the opposite face, then
    /// bending one way only on one quadratic Bezier to its end of the second cut: the control
    /// point level with the level run's end, halfway across. The cuts lie on opposite faces, and
    /// their points are paired by the across-face coordinate.
    pub(super) fn slant(a: [P; 2], b: [P; 2]) -> Self {
        // Work with `x` as the travel axis, swapping back after.
        let flat = |[p, q]: [P; 2]| (p[0] - q[0]).abs() < 1e-6;
        let turned = !(flat(a) && flat(b));
        let turn = |[x, z]: P| if turned { [z, x] } else { [x, z] };
        let across_order = |cut: [P; 2]| {
            let [p, q] = cut.map(turn);
            if p[1] <= q[1] { [p, q] } else { [q, p] }
        };
        let ([a0, a1], [b0, b1]) = (across_order(a), across_order(b));
        let span = b0[0] - a0[0];
        let quarter = 0.25 * span;
        let edge = |from: P, to: P| {
            let level = add(from, [quarter, 0.0]);
            let control = add(from, [2.0 * quarter, 0.0]);
            let mut points = vec![from, level];
            // The curve's first point is `level`, already there.
            let curve = quadratic([level, control, to], PIECES);
            points.extend(curve.iter().skip(1).map(|p| p.position));
            points.into_iter().map(turn).collect()
        };
        Self {
            left: edge(a0, b0),
            right: edge(a1, b1),
        }
    }

    /// The point a `share` of the way from the left side to the right at station `i`.
    fn across(&self, i: usize, share: f32) -> Option<P> {
        let (l, r) = (*self.left.get(i)?, *self.right.get(i)?);
        Some(add(l, scale(sub(r, l), share)))
    }

    fn centre(&self) -> Vec<P> {
        (0..self.left.len())
            .filter_map(|i| self.across(i, 0.5))
            .collect()
    }

    fn width(&self, i: usize) -> f32 {
        self.across(i, 1.0)
            .zip(self.across(i, 0.0))
            .map_or(LINE_M, |(r, l)| dot(sub(r, l), sub(r, l)).sqrt())
    }

    /// Where the lanes meet at station `i`, as shares across the road: verge, edge line, lane,
    /// centre line, lane, edge line, verge.
    fn shares(&self, i: usize) -> [f32; 8] {
        let line = (LINE_M / self.width(i).max(LINE_M)).min(0.2);
        let (edge, half) = (INSET + line, 0.5 * line);
        [
            0.0,
            INSET,
            edge,
            0.5 - half,
            0.5 + half,
            1.0 - edge,
            1.0 - INSET,
            1.0,
        ]
    }

    /// Paints segment `i` to `i + 1` between lanes `lane` and `lane + 1`, over the shares
    /// `span` of its length.
    fn lane(&self, c: &mut Paving, i: usize, lane: usize, span: (f32, f32), colour: Colour) {
        let corner = |station: usize, edge: usize| {
            let share = *self.shares(station).get(edge)?;
            self.across(station, share)
        };
        let (Some(a0), Some(a1), Some(b0), Some(b1)) = (
            corner(i, lane),
            corner(i + 1, lane),
            corner(i, lane + 1),
            corner(i + 1, lane + 1),
        ) else {
            return;
        };
        let along = |p: P, q: P, t: f32| add(p, scale(sub(q, p), t));
        let (s, e) = span;
        c.quad(
            [
                along(a0, a1, s),
                along(a0, a1, e),
                along(b0, b1, e),
                along(b0, b1, s),
            ],
            colour,
        );
    }

    /// Paints the road with no edge lines, its centre strip cut into road and, in each of
    /// `count` equal parts of its length, one dash covering 0.2 to 0.8 of that part.
    ///
    /// The strip is 3% of the road's width, centred, so no piece lies on another.
    fn paint_dashes(&self, c: &mut Paving, count: u8) {
        let (Some(&l0), Some(&l1), Some(&r0), Some(&r1)) = (
            self.left.first(),
            self.left.get(1),
            self.right.first(),
            self.right.get(1),
        ) else {
            return;
        };
        let point = |along: f32, share: f32| {
            let start = add(l0, scale(sub(r0, l0), share));
            let end = add(l1, scale(sub(r1, l1), share));
            add(start, scale(sub(end, start), along))
        };
        let mut strip = |along: (f32, f32), share: (f32, f32), colour: Colour| {
            c.quad(
                [
                    point(along.0, share.0),
                    point(along.1, share.0),
                    point(along.1, share.1),
                    point(along.0, share.1),
                ],
                colour,
            );
        };
        strip((0.0, 1.0), (0.0, 0.485), swatch::ROAD);
        strip((0.0, 1.0), (0.515, 1.0), swatch::ROAD);
        let part = 1.0 / f32::from(count.max(1));
        for k in 0..count {
            let from = f32::from(k) * part;
            let dash = (from + 0.2 * part, from + 0.8 * part);
            strip((from, dash.0), (0.485, 0.515), swatch::ROAD);
            strip(dash, (0.485, 0.515), swatch::ROAD_DASH);
            strip((dash.1, from + part), (0.485, 0.515), swatch::ROAD);
        }
    }

    /// The outline of a straight road: its left side, then its right side reversed.
    pub(super) fn quad(&self) -> Vec<P> {
        self.left
            .iter()
            .chain(self.right.iter().rev())
            .copied()
            .collect()
    }

    /// Paints the road lane by lane, so that no piece lies on another, in `road` with edge
    /// lines in `edge` and, where `dashed`, a centre dash in `swatch::ROAD_DASH`; a `plain`
    /// road gets neither line nor dash.
    pub(super) fn paint(
        &self,
        c: &mut Paving,
        plain: bool,
        dashed: bool,
        road: Colour,
        edge: Colour,
    ) {
        if plain {
            for (l, r) in self.left.windows(2).zip(self.right.windows(2)) {
                if let (&[a, b], &[d, e]) = (l, r) {
                    c.quad([a, b, e, d], road);
                }
            }
            return;
        }
        let centre = self.centre();
        let length = Path::new(&centre).total_length();
        // Half a gap at each end, so the spacing carries across a chain of pieces.
        let dashes: Vec<(f32, f32)> = (0..u8::MAX)
            .map(|k| DASH_M * (0.5 + 2.0 * f32::from(k)))
            .take_while(|&from| dashed && from + DASH_M <= length)
            .map(|from| (from, from + DASH_M))
            .collect();
        let mut done = 0.0;
        for (i, w) in centre.windows(2).enumerate() {
            for lane in [0, 2, 4, 6] {
                self.lane(c, i, lane, (0.0, 1.0), road);
            }
            for lane in [1, 5] {
                self.lane(c, i, lane, (0.0, 1.0), edge);
            }
            let &[p, q] = w else {
                continue;
            };
            let step = sub(q, p);
            let step = dot(step, step).sqrt().max(1e-6);
            // The centre lane, split where a dash starts or stops.
            let mut at = 0.0;
            for &(from, to) in &dashes {
                let (s, e) = (
                    ((from - done) / step).max(at),
                    ((to - done) / step).min(1.0),
                );
                if e <= s {
                    continue;
                }
                if s > at {
                    self.lane(c, i, 3, (at, s), road);
                }
                self.lane(c, i, 3, (s, e), swatch::ROAD_DASH);
                at = e;
            }
            if at < 1.0 {
                self.lane(c, i, 3, (at, 1.0), road);
            }
            done += step;
        }
    }
}

/// The distance from `from` along `dir` to the polyline `line`, if the ray meets it.
fn reach_to(from: P, dir: P, line: &[P]) -> Option<f32> {
    line.windows(2)
        .filter_map(|w| {
            let &[p, q] = w else {
                return None;
            };
            let edge = sub(q, p);
            let denom = cross(dir, edge);
            if denom.abs() < 1e-6 {
                return None;
            }
            let gap = sub(p, from);
            let t = cross(gap, edge) / denom;
            let s = cross(gap, dir) / denom;
            (t > 0.0 && (0.0..=1.0).contains(&s)).then_some(t)
        })
        .reduce(f32::min)
}

/// The straight stub from `cut` to the near side of `main`, where each of its sides stops.
fn stub_sides(cut: [P; 2], main: &Sides) -> Sides {
    let from = mid(cut);
    let centre = main.centre();
    let toward = centre.get(centre.len() / 2).copied().unwrap_or(from);
    let dir = inward(cut, toward);
    let fallback = dot(sub(toward, from), dir).max(0.0);
    let end = |p: P| {
        let reach = [&main.left, &main.right]
            .iter()
            .filter_map(|line| reach_to(p, dir, line))
            .reduce(f32::min)
            .unwrap_or(fallback);
        add(p, scale(dir, reach))
    };
    Sides {
        left: vec![cut[0], end(cut[0])],
        right: vec![cut[1], end(cut[1])],
    }
}

/// Whether `p` lies on the polyline `line`.
fn on_polyline(p: P, line: &[P]) -> bool {
    line.windows(2).any(|w| {
        let &[a, b] = w else { return false };
        let d = sub(b, a);
        let len2 = dot(d, d).max(1e-12);
        let t = (dot(sub(p, a), d) / len2).clamp(0.0, 1.0);
        let near = add(a, scale(d, t));
        dot(sub(p, near), sub(p, near)) <= 1e-6
    })
}

/// Whether `p` is inside the polygon `poly`.
fn inside(poly: &[P], p: P) -> bool {
    let mut found = false;
    for (&a, &b) in poly.iter().zip(poly.iter().skip(1).chain(poly.first())) {
        if (a[1] > p[1]) == (b[1] > p[1]) {
            continue;
        }
        let x = a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
        if p[0] < x {
            found = !found;
        }
    }
    found
}

/// The gore triangle on the obtuse side between `stub` and `main`, if there is one: from a
/// point partway along a stub side, to where that side meets the main road's near side, to
/// that side's end on the same side of the stub as the gore. Sharing both edges keeps it off
/// the stub and the main road.
fn flare_triangle(main: &Sides, stub: &Sides) -> Option<[P; 3]> {
    let polygon = |s: &Sides| {
        s.left
            .iter()
            .copied()
            .chain(s.right.iter().rev().copied())
            .collect::<Vec<_>>()
    };
    let (main_poly, stub_poly) = (polygon(main), polygon(stub));
    let stub_lines = [&stub.left, &stub.right];
    let mut best: Option<(f32, [P; 3])> = None;
    for (side, line) in stub_lines.iter().enumerate() {
        let (Some(&cut), Some(&far)) = (line.first(), line.last()) else {
            continue;
        };
        let a = add(cut, scale(sub(far, cut), FLARE_FROM));
        let dir = sub(far, cut);
        let other = stub_lines
            .get(1 - side)
            .and_then(|line| line.first())
            .copied()
            .unwrap_or(cut);
        for main_line in [&main.left, &main.right] {
            if !on_polyline(far, main_line) {
                continue;
            }
            for &c in [main_line.first(), main_line.last()].into_iter().flatten() {
                if cross(dir, sub(c, cut)) * cross(dir, sub(other, cut)) >= 0.0 {
                    continue;
                }
                let (va, vc) = (sub(a, far), sub(c, far));
                if dot(va, vc) >= 0.0 {
                    continue;
                }
                let centroid = scale(add(add(a, far), c), 1.0 / 3.0);
                if inside(&main_poly, centroid) || inside(&stub_poly, centroid) {
                    continue;
                }
                let cos = dot(va, vc) / (dot(va, va).sqrt() * dot(vc, vc).sqrt()).max(1e-12);
                if best.is_none_or(|(held, _)| cos < held) {
                    best = Some((cos, [a, far, c]));
                }
            }
        }
    }
    best.map(|(_, tri)| tri)
}

/// Paints the road between the first two `ends`, with edge lines and a centre dash unless
/// `plain`, running as `run` says. A third end is a stub to that
/// road; further ends are taken in pairs as separate roads of the same kind.
pub(super) fn paint(
    bounds: Box3,
    ends: &[End],
    plain: bool,
    run: Run,
    flare: bool,
    dashes: Option<u8>,
) -> Model {
    let mut c = Paving::new(bounds);
    let [a, b, rest @ ..] = ends else {
        return Model::new();
    };
    let road = |a: &End, b: &End| {
        let (a, b) = (a.cut(bounds), b.cut(bounds));
        match run {
            Run::Bent => Sides::bend(a, b),
            Run::Straight => Sides::straight(a, b),
            Run::Slant => Sides::slant(a, b),
        }
    };
    let main = road(a, b);
    if let [stub] = rest {
        let stub = stub_sides(stub.cut(bounds), &main);
        stub.paint(&mut c, plain, false, swatch::ROAD, PAINT);
        if flare && let Some([a, b, d]) = flare_triangle(&main, &stub) {
            c.quad([a, b, d, d], swatch::ROAD);
        }
    } else {
        for [x, y] in rest.as_chunks::<2>().0 {
            road(x, y).paint(&mut c, plain, true, swatch::ROAD, PAINT);
        }
    }
    if let Some(count) = dashes {
        main.paint_dashes(&mut c, count);
    } else {
        main.paint(&mut c, plain, true, swatch::ROAD, PAINT);
    }
    c.into_model()
}

#[cfg(test)]
mod tests {
    use super::Sides;

    #[test]
    fn a_bend_keeps_its_points() {
        let sides = Sides::bend([[18.0, 0.0], [30.0, 0.0]], [[48.0, 18.0], [48.0, 36.0]]);
        assert_eq!(
            sides.left,
            [
                [18.0, 0.0],
                [18.702_276, 8.003_58],
                [21.424_21, 15.745_912],
                [25.789_58, 22.896_069],
                [31.631_287, 29.079_905],
                [38.992_3, 33.770_622],
                [48.0, 36.0],
            ]
        );
        assert_eq!(
            sides.right,
            [
                [30.0, 0.0],
                [31.180_834, 4.358_638],
                [33.668_41, 8.957_725],
                [37.179_226, 13.135_128],
                [41.220_627, 16.271_917],
                [45.089_924, 17.901_817],
                [48.0, 18.0],
            ]
        );
    }

    #[test]
    fn a_slant_keeps_its_points() {
        let sides = Sides::slant([[0.0, 6.0], [0.0, 18.0]], [[48.0, 30.0], [48.0, 45.0]]);
        assert_eq!(
            sides.left,
            [
                [0.0, 6.0],
                [12.0, 6.0],
                [16.333_334, 6.666_666_5],
                [21.333_332, 8.666_666],
                [27.0, 12.0],
                [33.333_336, 16.666_668],
                [40.333_332, 22.666_666],
                [48.0, 30.0],
            ]
        );
        assert_eq!(
            sides.right,
            [
                [0.0, 18.0],
                [12.0, 18.0],
                [16.333_334, 18.75],
                [21.333_332, 20.999_998],
                [27.0, 24.75],
                [33.333_336, 30.0],
                [40.333_332, 36.75],
                [48.0, 45.0],
            ]
        );
    }
}
