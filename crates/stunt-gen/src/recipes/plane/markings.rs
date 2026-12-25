//! A plane's painted markings as flat decals, laid after its static parts and before its
//! gear and propeller joints: panel lines as thin strips on each fuselage side face, the
//! anti-glare panel on top, the cheatline and cabin windows per side face, the code and
//! fuselage insignia over the side, and the wing insignia on the wing's upper face. Only
//! [`Model::try_decal`] paints them; each ring is convex and sized inside the body it
//! paints, and a later mark draws over an earlier one.

#![expect(
    clippy::indexing_slicing,
    reason = "axis-indexed [f32; 3] points, ring fields and panel corners in this recipe"
)]

use stunt_core::world::{
    CanopyKind, Fuselage, Insignia, InsigniaKind, InsigniaOn, Panel, Placed, RING_SIDES, Ramp,
    Ring, TailKind, stroke_quads, text_width, wing_panels,
};

use crate::model::Model;
use crate::prelude::*;
use crate::solid::{cross, dot, facet, unit};

use super::fuselage::rings;
use super::paint;

/// Corners of an insignia's discs.
const DISC_SIDES: usize = 16;
/// The share of a face's narrower size an insignia's radius takes.
const INSIGNIA_FILL: f32 = 0.42;
/// The share of the distance from an insignia's centre to its face's nearest edge that its
/// radius may take, so it never hangs past the face.
const EDGE_MARGIN: f32 = 0.9;
/// The span share of the outer panel where painted wingtips start.
const WINGTIP_FROM: f32 = 0.85;
/// The share across a fuselage side face, from its widest edge, that cabin windows span.
const WINDOW_BAND: [f32; 2] = [0.38, 0.58];
/// The distance from one cabin window to the next, as a share of the box's length.
const WINDOW_PITCH: f32 = 0.018;
/// The share across a fuselage side face, from its widest edge, that the cheatline spans.
const CHEATLINE: [f32; 2] = [0.08, 0.32];
/// A panel line's width, as a share of the fuselage's length.
const PANEL_WIDTH: f32 = 0.006;
/// The station (share of the fuselage's length) an anti-glare panel starts at when the plane
/// has no canopy.
const ANTI_GLARE_FROM: f32 = 0.75;
/// The share across a fuselage side face, from its widest edge, a code spans.
const CODE_BAND: [f32; 2] = [0.4, 0.85];
/// [`CODE_BAND`] on a plane with cabin windows: above them.
const CODE_BAND_OVER_WINDOWS: [f32; 2] = [0.62, 0.9];
/// The share of its free stretch of face a code may fill along the fuselage.
const CODE_FILL: f32 = 0.85;
/// A code's stroke width, as a share of its height.
const CODE_STROKE: f32 = 0.16;

/// One painted mark: a convex `ring` in `frame`'s `(s, t)` metres (`u` and `v` unit
/// vectors, the normal `u x v`), laid on faces facing that way within `reach` metres of
/// the frame's plane.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Mark {
    pub(super) frame: FaceFrame,
    pub(super) reach: f32,
    pub(super) ring: Vec<[f32; 2]>,
    pub(super) colour: Colour,
}

/// The fuselage in `b`'s metres, with its rings and side faces.
struct Ctx {
    b: Box3,
    f: Fuselage,
    rings: Vec<Ring>,
}

impl Ctx {
    fn new(f: Fuselage, b: Box3) -> Self {
        let rings = rings(&f);
        Self { b, f, rings }
    }

    /// The point at unit-box `u`.
    fn pt(&self, u: [f32; 3]) -> [f32; 3] {
        self.b.point_at(u)
    }

    /// The centreline's `x` and the centreline `y` at unit `z`, in metres.
    fn axis(&self, z: f32) -> (f32, f32) {
        let (cx, cy) = (self.pt([0.5, 0.0, z])[0], self.pt([0.0, self.f.y, z])[1]);
        (cx, cy)
    }

    /// A ring's half-width and half-height at unit `z`, interpolated between stations.
    fn half_at(&self, z: f32) -> (f32, f32) {
        let Some(first) = self.rings.first() else {
            return (self.f.half_width, self.f.half_height);
        };
        if z <= first[0] {
            return (first[2], first[3]);
        }
        for pair in self.rings.windows(2) {
            let [back, front] = pair else { continue };
            if z <= front[0] {
                let span = front[0] - back[0];
                let t = if span.abs() <= f32::EPSILON {
                    0.0
                } else {
                    (z - back[0]) / span
                };
                return (
                    back[2] + (front[2] - back[2]) * t,
                    back[3] + (front[3] - back[3]) * t,
                );
            }
        }
        self.rings
            .last()
            .map_or((self.f.half_width, self.f.half_height), |last| {
                (last[2], last[3])
            })
    }

    /// Side face `face` of segment `seg` in metres: back corner `face`, back `face + 1`,
    /// front `face + 1`, front `face`; `None` where either ring is a point.
    fn quad(&self, seg: usize, face: usize) -> Option<Panel> {
        let (Some(back), Some(front)) = (self.rings.get(seg), self.rings.get(seg + 1)) else {
            return None;
        };
        if front[0] - back[0] <= f32::EPSILON
            || back[2] <= 1e-6
            || back[3] <= 1e-6
            || front[2] <= 1e-6
            || front[3] <= 1e-6
        {
            return None;
        }
        let corner = |ring: &Ring, i: usize| {
            #[expect(clippy::cast_precision_loss, reason = "i and RING_SIDES are below 8")]
            let a = core::f32::consts::TAU * i as f32 / RING_SIDES as f32;
            self.pt([
                0.5 + ring[2] * a.cos(),
                ring[1] + ring[3] * a.sin(),
                ring[0],
            ])
        };
        let next = face.saturating_add(1) % RING_SIDES;
        Some([
            corner(back, face),
            corner(back, next),
            corner(front, next),
            corner(front, face),
        ])
    }

    /// Every segment's side face `face`.
    fn quads(&self, face: usize) -> Vec<Option<Panel>> {
        (0..self.rings.len().saturating_sub(1))
            .map(|seg| self.quad(seg, face))
            .collect()
    }

    /// The frame of `quad` in segment `seg`: `o` its back corner, `u` unit toward the
    /// front along its first edge, `v` unit across it with `u x v` outward.
    fn frame(&self, seg: usize, quad: &Panel) -> FaceFrame {
        let u = unit(sub(quad[3], quad[0]));
        let centre = bilinear(quad, 0.5, 0.5);
        let z_mid = self
            .rings
            .get(seg)
            .zip(self.rings.get(seg + 1))
            .map_or(0.0, |(back, front)| f32::midpoint(back[0], front[0]));
        let (cx, cy) = self.axis(z_mid);
        let away = [centre[0] - cx, centre[1] - cy, 0.0];
        let raw = cross(sub(quad[1], quad[0]), sub(quad[3], quad[0]));
        let n = unit(if dot(raw, away) < 0.0 {
            raw.map(|v| -v)
        } else {
            raw
        });
        FaceFrame {
            o: quad[0],
            u,
            v: cross(n, u),
        }
    }

    /// The spans of `s` the panel lines cover in segment `seg`.
    fn panel_spans(
        &self,
        seg: usize,
        lines: Option<stunt_core::world::PanelLines>,
    ) -> Vec<[f32; 2]> {
        let Some(lines) = lines else {
            return Vec::new();
        };
        let (Some(back), Some(front)) = (self.rings.get(seg), self.rings.get(seg + 1)) else {
            return Vec::new();
        };
        let span = front[0] - back[0];
        if span.abs() <= f32::EPSILON {
            return Vec::new();
        }
        let half = 0.5 * PANEL_WIDTH * (self.f.z[1] - self.f.z[0]);
        lines
            .along()
            .iter()
            .map(|&along| {
                let z = self.f.z[0] + (self.f.z[1] - self.f.z[0]) * along;
                [
                    ((z - half - back[0]) / span).clamp(0.0, 1.0),
                    ((z + half - back[0]) / span).clamp(0.0, 1.0),
                ]
            })
            .filter(|[a, b]| b - a > 1e-4)
            .collect()
    }

    /// The segment index holding unit `z` (clamped to the ends).
    fn seg_at(&self, z_unit: f32) -> usize {
        self.rings
            .windows(2)
            .position(|pair| match pair {
                [back, front] => back[0] - 1e-6 <= z_unit && z_unit <= front[0] + 1e-6,
                _ => false,
            })
            .unwrap_or_else(|| {
                if z_unit <= self.rings.first().map_or(0.0, |r| r[0]) {
                    0
                } else {
                    self.rings.len().saturating_sub(2)
                }
            })
    }

    /// The side-face quads (in `frame` coordinates) that `ring` crosses: both faces on
    /// the `sign` side, over every segment its `z` range touches.
    fn side_quads(&self, frame: &FaceFrame, sign: f32, ring: &[[f32; 2]]) -> Vec<[[f32; 2]; 4]> {
        let faces = if sign > 0.0 { [0, 7] } else { [3, 4] };
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for &[s, t] in ring {
            let z_unit =
                (frame.point_at(s, t)[2] - self.b.min()[2]) / self.b.length().max(f32::EPSILON);
            lo = lo.min(z_unit);
            hi = hi.max(z_unit);
        }
        let (seg_lo, seg_hi) = (self.seg_at(lo), self.seg_at(hi));
        let mut quads = Vec::new();
        for seg in seg_lo..=seg_hi {
            for face in faces {
                if let Some(q) = self.quad(seg, face) {
                    quads.push(q.map(|p| frame_point(frame, p)));
                }
            }
        }
        quads
    }

    /// How far along `x` the point `p` (on a side frame at `sign * x`) lies from the
    /// fuselage surface at its `y` and `z`: the depth a side mark's reach must cover.
    fn side_depth(&self, sign: f32, p: [f32; 3]) -> f32 {
        let z_unit = (p[2] - self.b.min()[2]) / self.b.length().max(f32::EPSILON);
        let seg = self
            .rings
            .windows(2)
            .position(|pair| match pair {
                [back, front] => back[0] - 1e-6 <= z_unit && z_unit <= front[0] + 1e-6,
                _ => false,
            })
            .unwrap_or_else(|| {
                if z_unit <= self.rings.first().map_or(0.0, |r| r[0]) {
                    0
                } else {
                    self.rings.len().saturating_sub(2)
                }
            });
        let (_, cy) = self.axis(z_unit);
        let face = if sign > 0.0 {
            if p[1] >= cy { 0 } else { 7 }
        } else if p[1] >= cy {
            3
        } else {
            4
        };
        if let Some(q) = self.quad(seg, face) {
            let n = facet([q[0], q[1], q[2]]);
            if n[0].abs() > 1e-9 {
                let x = q[0][0] - (n[1] * (p[1] - q[0][1]) + n[2] * (p[2] - q[0][2])) / n[0];
                return (p[0] - x).abs();
            }
        }
        let (hw_u, hh_u) = self.half_at(z_unit);
        let (cx, _) = self.axis(z_unit);
        let hw_m = hw_u * self.b.width();
        let hh_m = hh_u * self.b.height();
        let ratio = if hh_m > f32::EPSILON {
            ((p[1] - cy) / hh_m).clamp(-1.0, 1.0)
        } else {
            0.0
        };
        (p[0] - (cx + sign * hw_m * (1.0 - ratio * ratio).sqrt())).abs()
    }

    /// The top surface `y` at model `x` and unit `z`: the chords of the two top faces.
    fn top_y(&self, x: f32, z_unit: f32) -> f32 {
        let (hw_u, hh_u) = self.half_at(z_unit);
        let (cx, cy) = self.axis(z_unit);
        let (hw_m, hh_m) = (hw_u * self.b.width(), hh_u * self.b.height());
        if hw_m <= f32::EPSILON {
            return cy + hh_m;
        }
        let corner = core::f32::consts::FRAC_1_SQRT_2;
        let frac = ((x - cx).abs() / (hw_m * corner)).clamp(0.0, 1.0);
        cy + hh_m * (1.0 - frac * (1.0 - corner))
    }

    /// Marks on `quad`: the rectangle of bilinear shares `s` by `t` in its frame, split
    /// by the quad's diagonal so each piece lies in a single triangle of the face.
    fn quad_mark(
        &self,
        seg: usize,
        quad: &Panel,
        s: [f32; 2],
        t: [f32; 2],
        reach: f32,
        colour: Colour,
    ) -> Vec<Mark> {
        let frame = self.frame(seg, quad);
        let rect: Vec<[f32; 2]> = [
            bilinear(quad, s[0], t[0]),
            bilinear(quad, s[1], t[0]),
            bilinear(quad, s[1], t[1]),
            bilinear(quad, s[0], t[1]),
        ]
        .map(|p| frame_point(&frame, p))
        .to_vec();
        let (a, c) = (frame_point(&frame, quad[0]), frame_point(&frame, quad[2]));
        let mut out = Vec::new();
        for sign in [1.0f32, -1.0] {
            let ring = clip_line(&rect, a, c, sign);
            if ring.len() >= 3 && poly_area(&ring) > 1e-5 {
                out.push(Mark {
                    frame,
                    reach,
                    ring,
                    colour,
                });
            }
        }
        out
    }
}

/// The part of the convex `poly` on one side of the line through `a` and `c`, kept by
/// `sign` times the cross product with the line's direction.
fn clip_line(poly: &[[f32; 2]], a: [f32; 2], c: [f32; 2], sign: f32) -> Vec<[f32; 2]> {
    let d = [c[0] - a[0], c[1] - a[1]];
    clip_affine(
        poly,
        [
            sign * -d[1],
            sign * d[0],
            sign * (d[1] * a[0] - d[0] * a[1]),
        ],
    )
}

/// The part of the convex `poly` where `coeff[0]*s + coeff[1]*t + coeff[2]` is not
/// negative.
fn clip_affine(poly: &[[f32; 2]], coeff: [f32; 3]) -> Vec<[f32; 2]> {
    let value = |p: [f32; 2]| coeff[0] * p[0] + coeff[1] * p[1] + coeff[2];
    let mut out = Vec::with_capacity(poly.len() + 1);
    for (&a, &b) in poly.iter().zip(poly.iter().cycle().skip(1)) {
        let (va, vb) = (value(a), value(b));
        if va >= 0.0 {
            out.push(a);
        }
        if (va > 0.0 && vb < 0.0) || (va < 0.0 && vb > 0.0) {
            let k = va / (va - vb);
            out.push([a[0] + k * (b[0] - a[0]), a[1] + k * (b[1] - a[1])]);
        }
    }
    out
}

/// Twice the signed area of `poly`'s absolute value.
fn poly_area(poly: &[[f32; 2]]) -> f32 {
    (poly
        .iter()
        .zip(poly.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum::<f32>()
        / 2.0)
        .abs()
}

/// Splits `ring` by both diagonals of every quad in `quads` (frame coordinates), so each
/// piece lies in a single triangle of every quad it crosses, whichever diagonal the
/// quad's triangulation chose.
fn split_by_diagonals(ring: Vec<[f32; 2]>, quads: &[[[f32; 2]; 4]]) -> Vec<Vec<[f32; 2]>> {
    let mut pieces = vec![ring];
    for quad in quads {
        let mut next = Vec::new();
        for piece in pieces.drain(..) {
            for s1 in [1.0f32, -1.0] {
                let p1 = clip_line(&piece, quad[0], quad[2], s1);
                if p1.len() < 3 {
                    continue;
                }
                for s2 in [1.0f32, -1.0] {
                    let p2 = clip_line(&p1, quad[1], quad[3], s2);
                    if p2.len() >= 3 && poly_area(&p2) > 1e-5 {
                        next.push(p2);
                    }
                }
            }
        }
        pieces = next;
        if pieces.is_empty() {
            break;
        }
    }
    pieces
}

/// Where `p` sits in `frame`'s `(s, t)` metres.
fn frame_point(frame: &FaceFrame, p: [f32; 3]) -> [f32; 2] {
    let d = sub(p, frame.o);
    [dot(d, frame.u), dot(d, frame.v)]
}

/// The point at `s` from back to front and `t` from corner 0 to corner 1 of a fuselage
/// `quad`.
fn bilinear(quad: &Panel, s: f32, t: f32) -> [f32; 3] {
    lerp(lerp(quad[0], quad[1], t), lerp(quad[3], quad[2], t), s)
}

/// The point at span share `s` and chord share `c` of a wing panel's upper face.
fn wing_at(quad: &Panel, s: f32, c: f32) -> [f32; 3] {
    lerp(lerp(quad[0], quad[1], s), lerp(quad[3], quad[2], s), c)
}

/// The distance from `point`, in `quad`'s plane, to the nearest of its edges.
fn inset(point: [f32; 3], quad: &Panel) -> f32 {
    let [a, b, c, d] = *quad;
    let mut nearest = f32::INFINITY;
    for (p, q) in [(a, b), (b, c), (c, d), (d, a)] {
        let edge = sub(q, p);
        let span = dot(edge, edge);
        let t = if span > 1e-12 {
            (dot(sub(point, p), edge) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        nearest = nearest.min(length(sub(point, lerp(p, q, t))));
    }
    nearest
}

/// The distance from `point` in the `x`/`z` plane to the nearest edge of the polygon.
fn inset_xz(point: [f32; 2], poly: &[[f32; 2]; 4]) -> f32 {
    let mut nearest = f32::INFINITY;
    for k in 0..4 {
        let p = poly[k];
        let q = poly[(k + 1) % 4];
        let edge = [q[0] - p[0], q[1] - p[1]];
        let span = edge[0] * edge[0] + edge[1] * edge[1];
        let t = if span > 1e-12 {
            (((point[0] - p[0]) * edge[0] + (point[1] - p[1]) * edge[1]) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let dx = point[0] - (p[0] + t * edge[0]);
        let dz = point[1] - (p[1] + t * edge[1]);
        nearest = nearest.min(dx.hypot(dz));
    }
    nearest
}

/// The spans of `s` in segment `k` that no stretch in `taken` covers.
fn free_spans(k: usize, taken: &[(usize, [f32; 2])]) -> Vec<[f32; 2]> {
    let mut cuts: Vec<[f32; 2]> = taken
        .iter()
        .filter(|(at, _)| *at == k)
        .map(|(_, span)| span.map(|s| s.clamp(0.0, 1.0)))
        .collect();
    cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut pieces = Vec::new();
    let mut from = 0.0f32;
    for [a, bb] in cuts {
        if a - from > 1e-3 {
            pieces.push([from, a]);
        }
        from = from.max(bb);
    }
    if 1.0 - from > 1e-3 {
        pieces.push([from, 1.0]);
    }
    pieces
}

/// A fuselage insignia's place on one side face: its segment, span of `s`, centre and radius.
struct InsSide {
    seg: usize,
    centre: [f32; 3],
    radius: f32,
    gap: [f32; 2],
}

/// The placement today's markings choose on `face`, or `None` off the fuselage.
fn fuselage_inside(ctx: &Ctx, ins: &Insignia, face: usize) -> Option<InsSide> {
    let quads = ctx.quads(face);
    let station = ctx.f.z[0] + (ctx.f.z[1] - ctx.f.z[0]) * ins.along.clamp(0.0, 1.0);
    let seg = ctx.rings.windows(2).position(|pair| match pair {
        [back, front] => back[0] <= station && station <= front[0],
        _ => false,
    })?;
    let quad = quads.get(seg).copied().flatten()?;
    let (back, front) = (
        ctx.rings.get(seg).map_or(0.0, |r| r[0]),
        ctx.rings.get(seg + 1).map_or(1.0, |r| r[0]),
    );
    let s = ((station - back) / (front - back).max(f32::EPSILON)).clamp(0.0, 1.0);
    let centre = bilinear(&quad, s, 0.5);
    let across = length(sub(bilinear(&quad, s, 1.0), bilinear(&quad, s, 0.0)));
    let along = length(sub(bilinear(&quad, 1.0, 0.5), bilinear(&quad, 0.0, 0.5)));
    let radius = (INSIGNIA_FILL * across.min(along)).min(EDGE_MARGIN * inset(centre, &quad));
    let half = 1.1 * radius / along.max(1e-6);
    Some(InsSide {
        seg,
        centre,
        radius,
        gap: [s - half, s + half],
    })
}

/// A disc of `radius` metres about the origin, as a convex ring.
fn disc(radius: f32) -> Vec<[f32; 2]> {
    #[expect(clippy::cast_precision_loss, reason = "i and DISC_SIDES are below 17")]
    let step = core::f32::consts::TAU / DISC_SIDES as f32;
    (0..DISC_SIDES)
        .map(|i| {
            #[expect(clippy::cast_precision_loss, reason = "i and DISC_SIDES are below 17")]
            let a = step * i as f32;
            [radius * a.cos(), radius * a.sin()]
        })
        .collect()
}

/// A rectangle ring about the origin with half sizes `half` in each axis.
fn rect_ring(half: [f32; 2]) -> Vec<[f32; 2]> {
    vec![
        [-half[0], -half[1]],
        [half[0], -half[1]],
        [half[0], half[1]],
        [-half[0], half[1]],
    ]
}

/// An insignia as convex pieces in its local `(across, up)` metres, in draw order: a disc
/// of the first colour, then the design of the last, as today's `push_insignia` shapes them.
fn insignia_pieces(
    kind: InsigniaKind,
    colours: &[Ramp],
    radius: f32,
) -> Vec<(Vec<[f32; 2]>, Colour)> {
    if radius <= 1e-4 || colours.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    match kind {
        InsigniaKind::Roundel => {
            #[expect(clippy::cast_precision_loss, reason = "a roundel has a few rings")]
            let rings = colours.len() as f32;
            for (k, &colour) in colours.iter().enumerate() {
                #[expect(clippy::cast_precision_loss, reason = "a roundel has a few rings")]
                let r = radius * (1.0 - k as f32 / rings);
                out.push((disc(r), paint(colour)));
            }
        }
        InsigniaKind::Star => {
            let (star, behind) = match colours {
                [only] => (*only, None),
                [back, .., star] => (*star, Some(*back)),
                [] => return Vec::new(),
            };
            let tip = if behind.is_some() { 0.95 } else { 1.0 } * radius;
            if let Some(back) = behind {
                out.push((disc(radius), paint(back)));
            }
            let rim: Vec<[f32; 2]> = (0..10)
                .map(|i: usize| {
                    #[expect(clippy::cast_precision_loss, reason = "i is below 11")]
                    let a = core::f32::consts::FRAC_PI_2 + core::f32::consts::TAU * i as f32 / 10.0;
                    let r = if i.is_multiple_of(2) {
                        tip
                    } else {
                        0.382 * tip
                    };
                    [r * a.cos(), r * a.sin()]
                })
                .collect();
            for i in 0..10 {
                let next = rim.get(i + 1).or_else(|| rim.first()).copied();
                if let (Some(p), Some(q)) = (rim.get(i).copied(), next) {
                    out.push((vec![[0.0, 0.0], p, q], paint(star)));
                }
            }
        }
        InsigniaKind::Cross => {
            let outlined = colours.len() > 1;
            let (first, last) = (
                colours.first().copied().unwrap_or_default(),
                colours.last().copied().unwrap_or_default(),
            );
            let bars =
                |length: f32, half: f32, colour: Ramp, out: &mut Vec<(Vec<[f32; 2]>, Colour)>| {
                    out.push((rect_ring([length, half]), paint(colour)));
                    out.push((rect_ring([half, length]), paint(colour)));
                };
            if outlined {
                bars(radius, 0.3 * radius, first, &mut out);
                bars(0.85 * radius, 0.55 * 0.3 * radius, last, &mut out);
            } else {
                bars(radius, 0.3 * radius, last, &mut out);
            }
        }
    }
    out
}

/// The reach a side-frame mark needs: the deepest sampled ring point off the surface,
/// plus a small margin, kept tight so a neighbouring part's face (a cabin side within
/// centimetres of a code's frame plane) stays out of the mark.
fn side_reach(ctx: &Ctx, sign: f32, frame: &FaceFrame, ring: &[[f32; 2]], margin: f32) -> f32 {
    let mut deepest = 0.0f32;
    for &[s, t] in ring {
        deepest = deepest.max(ctx.side_depth(sign, frame.point_at(s, t)));
    }
    deepest * 1.04 + margin
}

/// All of `placed`'s marks in `b`, in draw order; `fuselage` and `wings` say which parts were
/// actually built, so a mark is never laid on a part the budget left out.
#[must_use]
pub(super) fn marks(placed: &Placed, b: Box3, fuselage: bool, wings: bool) -> Vec<Mark> {
    let mut out: Vec<Mark> = Vec::new();
    let m = &placed.markings;
    let windows_z = placed
        .canopy
        .filter(|c| c.kind == CanopyKind::Windows)
        .map(|c| c.z);
    if fuselage && let Some(f) = placed.fuselage {
        let ctx = Ctx::new(f, b);
        // These frames lie in their face's plane (a fuselage quad is planar), so a
        // tenth of a millimetre of reach is enough and keeps a fin face that the
        // fuselage's tail cone is narrower than out of the panel lines.
        let reach = 0.0001 * b.height();
        let insignia = m.insignia.as_ref().filter(|i| !i.colours.is_empty());
        let fus_insignia = insignia.filter(|i| i.on != InsigniaOn::Wings);
        let ins_right = fus_insignia.and_then(|ins| fuselage_inside(&ctx, ins, 0));
        let ins_left = fus_insignia.and_then(|ins| fuselage_inside(&ctx, ins, 3));
        // Panel lines: thin strips, one per fuselage side face per station segment.
        if let Some(lines) = m.panel_lines {
            let half = 0.5 * PANEL_WIDTH * (f.z[1] - f.z[0]);
            for face in 0..RING_SIDES {
                for (seg, quad) in ctx.quads(face).into_iter().enumerate() {
                    let Some(quad) = quad else { continue };
                    let (back, front) = (
                        ctx.rings.get(seg).map_or(0.0, |r| r[0]),
                        ctx.rings.get(seg + 1).map_or(1.0, |r| r[0]),
                    );
                    let span = front - back;
                    if span.abs() <= f32::EPSILON {
                        continue;
                    }
                    for &along in lines.along() {
                        let z = f.z[0] + (f.z[1] - f.z[0]) * along;
                        let s0 = ((z - half - back) / span).clamp(0.005, 0.995);
                        let s1 = ((z + half - back) / span).clamp(0.005, 0.995);
                        if s1 - s0 <= 1e-4 {
                            continue;
                        }
                        out.extend(ctx.quad_mark(
                            seg,
                            &quad,
                            [s0, s1],
                            [0.02, 0.98],
                            reach,
                            paint(f.paint).darker(0.18),
                        ));
                    }
                }
            }
        }
        // Anti-glare: the top of the fuselage from the canopy front to the nose, per segment.
        if let Some(colour) = m.anti_glare {
            let from = placed
                .canopy
                .map_or(f.z[0] + ANTI_GLARE_FROM * (f.z[1] - f.z[0]), |c| c.z[1]);
            let panel_z: Vec<[f32; 2]> = m.panel_lines.map_or_else(Vec::new, |lines| {
                let half = 0.5 * PANEL_WIDTH * (f.z[1] - f.z[0]);
                lines
                    .along()
                    .iter()
                    .map(|&along| {
                        let z = f.z[0] + (f.z[1] - f.z[0]) * along;
                        [z - half, z + half]
                    })
                    .collect()
            });
            for seg in 0..ctx.rings.len().saturating_sub(1) {
                // A segment ending in a point has no top face to paint, as today's.
                let (Some(back_ring), Some(front_ring)) =
                    (ctx.rings.get(seg), ctx.rings.get(seg + 1))
                else {
                    continue;
                };
                if back_ring[2] <= 1e-6
                    || back_ring[3] <= 1e-6
                    || front_ring[2] <= 1e-6
                    || front_ring[3] <= 1e-6
                {
                    continue;
                }
                let (back, front) = (back_ring[0], front_ring[0]);
                // A top face tapered steeply enough (a tall, short box) faces away from
                // +y past the decal pass's cut; paint only the faces that still face up.
                let face_up = |face: usize| {
                    ctx.quad(seg, face).is_some_and(|q| {
                        let n = unit(facet([q[0], q[1], q[2]]));
                        n[1].abs() > 0.55
                    })
                };
                let (right_ok, left_ok) = (face_up(1), face_up(2));
                let mut pieces = vec![[from.max(back), f.z[1].min(front)]];
                if pieces.first().is_none_or(|p| p[1] - p[0] <= 1e-6) {
                    continue;
                }
                for panel in &panel_z {
                    let mut next = Vec::new();
                    for piece in pieces.drain(..) {
                        if panel[1] <= piece[0] || panel[0] >= piece[1] {
                            next.push(piece);
                            continue;
                        }
                        if panel[0] > piece[0] {
                            next.push([piece[0], panel[0]]);
                        }
                        if panel[1] < piece[1] {
                            next.push([panel[1], piece[1]]);
                        }
                    }
                    pieces = next;
                }
                for [za, zb] in pieces {
                    if zb - za <= 1e-4 {
                        continue;
                    }
                    let inset_z = (0.005 * (front - back)).min(0.1 * (zb - za));
                    let (za, zb) = (za + inset_z, zb - inset_z);
                    if zb <= za {
                        continue;
                    }
                    let (hw_a, _) = ctx.half_at(za);
                    let (hw_b, _) = ctx.half_at(zb);
                    let x_half = 0.55 * hw_a.min(hw_b) * b.width();
                    if x_half <= f32::EPSILON {
                        continue;
                    }
                    let zmid = f32::midpoint(za, zb);
                    let (_, hh_mid) = ctx.half_at(zmid);
                    let y0 = ctx.pt([0.5, f.y + hh_mid, zmid])[1];
                    let (cx, _) = ctx.axis(zmid);
                    let z_of = |u: f32| ctx.pt([0.5, 0.5, u])[2];
                    let (za_m, zb_m) = (z_of(za), z_of(zb));
                    let frame = FaceFrame {
                        o: [cx - x_half, y0, zb_m],
                        u: [1.0, 0.0, 0.0],
                        v: [0.0, 0.0, -1.0],
                    };
                    let mut deepest = 0.0f32;
                    for &(x, z_unit) in &[
                        (cx - x_half, za),
                        (cx + x_half, za),
                        (cx - x_half, zb),
                        (cx + x_half, zb),
                    ] {
                        deepest = deepest.max((y0 - ctx.top_y(x, z_unit)).abs());
                    }
                    let hh_max = hh_mid.max(ctx.half_at(za).1).max(ctx.half_at(zb).1) * b.height();
                    let reach = deepest + 0.1 * hh_max + 0.001;
                    // Split the rectangle by the centreline and by each top face's
                    // diagonal (frame `(s, t)` is `(x, zb - z)` from `o`), so each piece
                    // lies in a single triangle of a single top face.
                    let rect = vec![
                        [0.0, 0.0],
                        [2.0 * x_half, 0.0],
                        [2.0 * x_half, zb_m - za_m],
                        [0.0, zb_m - za_m],
                    ];
                    let corner = core::f32::consts::FRAC_1_SQRT_2;
                    let x45_back = ctx.half_at(back).0 * b.width() * corner;
                    let x45_front = ctx.half_at(front).0 * b.width() * corner;
                    let (z_back_m, z_front_m) = (z_of(back), z_of(front));
                    let right = clip_affine(&rect, [1.0, 0.0, -x_half]);
                    let left = clip_affine(&rect, [-1.0, 0.0, x_half]);
                    let diag_right = [x_half + x45_back, zb_m - z_back_m];
                    let diag_right_end = [x_half, zb_m - z_front_m];
                    let diag_left = [x_half, zb_m - z_back_m];
                    let diag_left_end = [x_half - x45_front, zb_m - z_front_m];
                    for (i, piece) in [
                        clip_line(&right, diag_right, diag_right_end, 1.0),
                        clip_line(&right, diag_right, diag_right_end, -1.0),
                        clip_line(&left, diag_left, diag_left_end, 1.0),
                        clip_line(&left, diag_left, diag_left_end, -1.0),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if (i < 2 && !right_ok) || (i >= 2 && !left_ok) {
                            continue;
                        }
                        if piece.len() >= 3 && poly_area(&piece) > 1e-5 {
                            out.push(Mark {
                                frame,
                                reach,
                                ring: piece,
                                colour: paint(colour),
                            });
                        }
                    }
                }
            }
        }
        // Cheatline and cabin windows, per side face (0 right, 3 left), broken around the
        // panel lines and the fuselage insignia as today's.
        for (face, widest_first, ins_side) in [(0usize, true, &ins_right), (3, false, &ins_left)] {
            let quads = ctx.quads(face);
            let mut taken_all: Vec<(usize, [f32; 2])> = Vec::new();
            for seg in 0..quads.len() {
                taken_all.extend(
                    ctx.panel_spans(seg, m.panel_lines)
                        .into_iter()
                        .map(|span| (seg, span)),
                );
            }
            if let Some(ins) = ins_side {
                taken_all.push((ins.seg, ins.gap));
            }
            if let Some(colour) = m.cheatline {
                let [t0, t1] = if widest_first {
                    CHEATLINE
                } else {
                    [1.0 - CHEATLINE[1], 1.0 - CHEATLINE[0]]
                };
                for (seg, quad) in quads.iter().enumerate() {
                    let Some(quad) = quad else { continue };
                    for [s0, s1] in free_spans(seg, &taken_all) {
                        if s1 - s0 <= 0.02 {
                            continue;
                        }
                        out.extend(ctx.quad_mark(
                            seg,
                            quad,
                            [s0 + 0.002, s1 - 0.002],
                            [t0 + 0.02 * (t1 - t0), t1 - 0.02 * (t1 - t0)],
                            reach,
                            paint(colour),
                        ));
                    }
                }
            }
            if let Some([wz0, wz1]) = windows_z {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a cabin has a few dozen windows"
                )]
                let count = ((wz1 - wz0) / WINDOW_PITCH).max(0.0) as u32;
                let [t0, t1] = if widest_first {
                    WINDOW_BAND
                } else {
                    [1.0 - WINDOW_BAND[1], 1.0 - WINDOW_BAND[0]]
                };
                for n in 0..count {
                    #[expect(clippy::cast_precision_loss, reason = "n is a few dozen")]
                    let win = [
                        wz0 + WINDOW_PITCH * n as f32,
                        wz0 + WINDOW_PITCH * (n as f32 + 0.5),
                    ];
                    for (seg, quad) in quads.iter().enumerate() {
                        let Some(quad) = quad else { continue };
                        let (back, front) = (
                            ctx.rings.get(seg).map_or(0.0, |r| r[0]),
                            ctx.rings.get(seg + 1).map_or(1.0, |r| r[0]),
                        );
                        if front - back <= f32::EPSILON || win[0] < back || win[1] > front {
                            continue;
                        }
                        let s = [
                            (win[0] - back) / (front - back),
                            (win[1] - back) / (front - back),
                        ];
                        if taken_all
                            .iter()
                            .any(|&(g, span)| g == seg && s[1] > span[0] && s[0] < span[1])
                        {
                            continue;
                        }
                        let shrink = 0.08 * (s[1] - s[0]);
                        out.extend(ctx.quad_mark(
                            seg,
                            quad,
                            [s[0] + shrink, s[1] - shrink],
                            [t0 + 0.04 * (t1 - t0), t1 - 0.04 * (t1 - t0)],
                            reach,
                            paint(Ramp::Glass),
                        ));
                    }
                }
            }
        }
        // Fuselage insignia over the side: a frame facing ±x at the insignia's centre, free
        // to span the faces above and below the centreline.
        if let Some(ins) = fus_insignia {
            for (sign, ins_side) in [(1.0f32, &ins_right), (-1.0, &ins_left)] {
                let Some(ins_side) = ins_side else { continue };
                let frame = FaceFrame {
                    o: ins_side.centre,
                    u: if sign > 0.0 {
                        [0.0, 0.0, -1.0]
                    } else {
                        [0.0, 0.0, 1.0]
                    },
                    v: [0.0, 1.0, 0.0],
                };
                let pieces = insignia_pieces(ins.kind, &ins.colours, ins_side.radius);
                let all: Vec<[f32; 2]> = pieces
                    .iter()
                    .flat_map(|(ring, _)| ring.iter().copied())
                    .chain(core::iter::once([0.0, 0.0]))
                    .collect();
                let mark_reach = side_reach(&ctx, sign, &frame, &all, 0.0015 * b.height() + 0.0005);
                for (local, colour) in pieces {
                    let ring: Vec<[f32; 2]> = local
                        .iter()
                        .map(|&[a, bb]| if sign > 0.0 { [-a, bb] } else { [a, bb] })
                        .collect();
                    let quads = ctx.side_quads(&frame, sign, &ring);
                    for piece in split_by_diagonals(ring, &quads) {
                        out.push(Mark {
                            frame,
                            reach: mark_reach,
                            ring: piece,
                            colour,
                        });
                    }
                }
            }
        }
        // The code over the side, its place and height chosen as today's on the side faces
        // but laid out on a frame facing ±x, reading left to right from outside.
        if let Some(code) = &m.code {
            for (face, widest_first, ins_side) in
                [(0usize, true, &ins_right), (3, false, &ins_left)]
            {
                let sign = if face == 0 { 1.0 } else { -1.0 };
                let taken: Vec<(usize, [f32; 2])> = ins_side
                    .as_ref()
                    .map_or_else(Vec::new, |ins| vec![(ins.seg, ins.gap)]);
                let band = if windows_z.is_some() {
                    CODE_BAND_OVER_WINDOWS
                } else {
                    CODE_BAND
                };
                let band = if widest_first {
                    band
                } else {
                    [1.0 - band[1], 1.0 - band[0]]
                };
                let quads = ctx.quads(face);
                // The stretch where the code is set tallest, as today's `push_code`.
                let mut best: Option<(usize, [f32; 2], f32)> = None;
                for (seg, quad) in quads.iter().enumerate() {
                    let Some(quad) = quad else { continue };
                    let along = length(sub(bilinear(quad, 1.0, 0.5), bilinear(quad, 0.0, 0.5)));
                    for [s0, s1] in free_spans(seg, &taken) {
                        let across =
                            length(sub(bilinear(quad, s0, 1.0), bilinear(quad, s0, 0.0))).min(
                                length(sub(bilinear(quad, s1, 1.0), bilinear(quad, s1, 0.0))),
                            );
                        let tall = (band[1] - band[0]).abs() * across;
                        let room = CODE_FILL * (s1 - s0) * along;
                        let wide = text_width(code.as_str(), tall);
                        let height = if wide > room {
                            tall * room / wide.max(f32::EPSILON)
                        } else {
                            tall
                        };
                        if best.is_none_or(|(_, _, h)| height > h) {
                            best = Some((seg, [s0, s1], height));
                        }
                    }
                }
                let Some((seg, [s0, s1], height)) = best else {
                    continue;
                };
                let Some(Some(quad)) = quads.get(seg) else {
                    continue;
                };
                if height <= 1e-4 {
                    continue;
                }
                let mid = f32::midpoint(s0, s1);
                let centre_t = f32::midpoint(band[0], band[1]);
                let centre = bilinear(quad, mid, centre_t);
                let width = text_width(code.as_str(), height);
                let frame = if sign > 0.0 {
                    FaceFrame {
                        o: [centre[0], centre[1] - 0.5 * height, centre[2] + 0.5 * width],
                        u: [0.0, 0.0, -1.0],
                        v: [0.0, 1.0, 0.0],
                    }
                } else {
                    FaceFrame {
                        o: [centre[0], centre[1] - 0.5 * height, centre[2] - 0.5 * width],
                        u: [0.0, 0.0, 1.0],
                        v: [0.0, 1.0, 0.0],
                    }
                };
                let strokes = stroke_quads(code.as_str(), height, CODE_STROKE * height);
                let all: Vec<[f32; 2]> = strokes.iter().flat_map(|s| s.iter().copied()).collect();
                let mark_reach = side_reach(&ctx, sign, &frame, &all, 0.0015 * b.height() + 0.0005);
                for stroke in strokes {
                    let ring = stroke.to_vec();
                    let quads = ctx.side_quads(&frame, sign, &ring);
                    for piece in split_by_diagonals(ring, &quads) {
                        out.push(Mark {
                            frame,
                            reach: mark_reach,
                            ring: piece,
                            colour: paint(m.code_paint),
                        });
                    }
                }
            }
        }
    }
    if wings {
        let rise = 0.02 * b.height();
        let wing_ins = m
            .insignia
            .as_ref()
            .filter(|i| !i.colours.is_empty() && i.on != InsigniaOn::Fuselage);
        for wing in &placed.wings {
            for (_, outer, panel) in wing_panels(wing) {
                let lower: Panel = panel.map(|u| b.point_at(u));
                let upper: Panel = lower.map(|c| [c[0], c[1] + rise, c[2]]);
                // A patterned wing paints its pattern over every panel, and has no
                // wingtips or wing insignia over it.
                if let Some(pat) = wing.pattern {
                    let n = pat.cells[0].max(1);
                    let k = pat.cells[1].max(1);
                    for i in 0..n {
                        for j in 0..k {
                            let colour = paint(if (u16::from(i) + u16::from(j)) % 2 == 0 {
                                pat.colours[0]
                            } else {
                                pat.colours[1]
                            });
                            panel_marks(
                                &upper,
                                [f32::from(i) / f32::from(n), f32::from(i + 1) / f32::from(n)],
                                [f32::from(j) / f32::from(k), f32::from(j + 1) / f32::from(k)],
                                b,
                                colour,
                                &mut out,
                            );
                        }
                    }
                    continue;
                }
                if !outer {
                    continue;
                }
                if let Some(colour) = m.wingtips {
                    panel_marks(
                        &upper,
                        [WINGTIP_FROM, 1.0],
                        [0.0, 1.0],
                        b,
                        paint(colour),
                        &mut out,
                    );
                }
                let Some(ins) = wing_ins else { continue };
                let s_share = ins.span;
                let centre = wing_at(&upper, s_share, 0.5);
                let forward = unit(sub(
                    wing_at(&upper, s_share, 0.0),
                    wing_at(&upper, s_share, 1.0),
                ));
                let chord = length(sub(
                    wing_at(&upper, s_share, 0.0),
                    wing_at(&upper, s_share, 1.0),
                ));
                let span_len = length(sub(wing_at(&upper, 1.0, 0.5), wing_at(&upper, 0.0, 0.5)));
                let end = if s_share < WINGTIP_FROM {
                    WINGTIP_FROM
                } else {
                    1.0
                };
                let projected: [[f32; 2]; 4] = upper.map(|c| [c[0], c[2]]);
                let radius = (INSIGNIA_FILL * chord)
                    .min((end - s_share) * span_len)
                    .min(EDGE_MARGIN * inset(centre, &upper))
                    .min(EDGE_MARGIN * inset_xz([centre[0], centre[2]], &projected));
                if radius <= 1e-4 {
                    continue;
                }
                let mut normal = facet([upper[0], upper[1], upper[2]]);
                if normal[1] < 0.0 {
                    normal = normal.map(|v| -v);
                }
                let normal = unit(normal);
                let side_dir = unit(cross(normal, forward));
                let frame = FaceFrame {
                    o: centre,
                    u: [1.0, 0.0, 0.0],
                    v: [0.0, 0.0, -1.0],
                };
                let pieces = insignia_pieces(ins.kind, &ins.colours, radius);
                let to_ring = |local: &[[f32; 2]]| -> Vec<[f32; 2]> {
                    local
                        .iter()
                        .map(|&[a, bb]| {
                            let p = add(
                                centre,
                                add(side_dir.map(|v| v * a), forward.map(|v| v * bb)),
                            );
                            [p[0] - centre[0], -(p[2] - centre[2])]
                        })
                        .collect()
                };
                let mut deepest = 0.0f32;
                for (local, _) in &pieces {
                    for &[s, t] in &to_ring(local) {
                        let p = frame.point_at(s, t);
                        let n = facet([upper[0], upper[1], upper[2]]);
                        let y_surf = if n[1].abs() > 1e-9 {
                            upper[0][1]
                                - (n[0] * (p[0] - upper[0][0]) + n[2] * (p[2] - upper[0][2])) / n[1]
                        } else {
                            centre[1]
                        };
                        deepest = deepest.max((p[1] - y_surf).abs());
                    }
                }
                let mark_reach = deepest * 1.08 + 0.0015 * b.height() + 0.0005;
                let quad_frame = upper.map(|p| frame_point(&frame, p));
                for (local, colour) in &pieces {
                    for piece in split_by_diagonals(to_ring(local), &[quad_frame]) {
                        out.push(Mark {
                            frame,
                            reach: mark_reach,
                            ring: piece,
                            colour: *colour,
                        });
                    }
                }
            }
        }
    }
    out
}

/// The frame of a wing panel's upper face: `o` its root leading corner, `u` unit root to
/// tip along the leading edge, `v` unit across the chord, `u x v` up.
fn panel_frame(upper: &Panel) -> FaceFrame {
    let u = unit(sub(upper[1], upper[0]));
    let across = sub(upper[3], upper[0]);
    let mut v = unit([
        across[0] - u[0] * dot(across, u),
        across[1] - u[1] * dot(across, u),
        across[2] - u[2] * dot(across, u),
    ]);
    if cross(u, v)[1] < 0.0 {
        v = v.map(|c| -c);
    }
    FaceFrame { o: upper[0], u, v }
}

/// Marks over one wing panel's upper face: the rectangle of span shares `s` by chord
/// shares `c`, split by the panel's diagonal so each piece lies in a single triangle of
/// the face, with reach covering how far its corners sit off the frame's plane.
fn panel_marks(
    upper: &Panel,
    s: [f32; 2],
    c: [f32; 2],
    b: Box3,
    colour: Colour,
    out: &mut Vec<Mark>,
) {
    let frame = panel_frame(upper);
    let n = unit(cross(frame.u, frame.v));
    let corners = [
        wing_at(upper, s[0], c[0]),
        wing_at(upper, s[1], c[0]),
        wing_at(upper, s[1], c[1]),
        wing_at(upper, s[0], c[1]),
    ];
    let mut deepest = 0.0f32;
    for p in corners {
        deepest = deepest.max(dot(sub(p, frame.o), n).abs());
    }
    let reach = deepest + 0.0015 * b.height() + 0.0005;
    let ring: Vec<[f32; 2]> = corners.map(|p| frame_point(&frame, p)).to_vec();
    let quad_frame = upper.map(|p| frame_point(&frame, p));
    for piece in split_by_diagonals(ring, &[quad_frame]) {
        if poly_area(&piece) > 1e-5 {
            out.push(Mark {
                frame,
                reach,
                ring: piece,
                colour,
            });
        }
    }
}

/// The fin flash bands and fin band over every fin face, inner and outer, each in its own
/// face's frame: `s` runs trailing (0) to leading (1), `h` root (0) to tip (1). Laid with
/// the other marks, and only where a fin was built.
pub(super) fn fin_marks(placed: &Placed, b: Box3, out: &mut Vec<Mark>) {
    let (Some(tail), Some(f)) = (
        placed.tail.filter(|t| t.kind != TailKind::None),
        placed.fuselage,
    ) else {
        return;
    };
    let m = &placed.markings;
    let mut rects: Vec<([f32; 2], [f32; 2], Colour)> = Vec::new();
    if let Some(colour) = m.fin_band {
        rects.push(([0.0, 1.0], [0.75, 0.92], paint(colour)));
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a fin flash has a handful of bands"
    )]
    let width = 0.6 / m.fin_flash.len().max(1) as f32;
    for (j, &colour) in m.fin_flash.iter().enumerate() {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a fin flash has a handful of bands"
        )]
        let lead = 0.75 - width * j as f32;
        rects.push(([lead - width, lead], [0.3, 0.7], paint(colour)));
    }
    if rects.is_empty() {
        return;
    }
    let reach = 0.001 * b.height();
    for quad_u in super::surfaces::fin_quads(&f, &tail, &placed.wings) {
        // The fin slab is centred on its quad (see `tail_models`), so its faces sit
        // half a thickness either side.
        let half = 0.01 * b.width();
        let inner: Panel = quad_u.map(|u| {
            let p = b.point_at(u);
            [p[0] - half, p[1], p[2]]
        });
        let outer: Panel = inner.map(|c| [c[0] + 2.0 * half, c[1], c[2]]);
        for (quad, flip) in [(inner, false), (outer, true)] {
            let at = |s: f32, h: f32| lerp(lerp(quad[0], quad[1], s), lerp(quad[3], quad[2], s), h);
            let mut u = unit(sub(quad[1], quad[0]));
            // `v` square to `u`, so frame coordinates round-trip through `point_at`
            // on a fin whose trailing edge slants (a leaning or swept fin).
            let across = sub(quad[3], quad[0]);
            let v = unit([
                across[0] - u[0] * dot(across, u),
                across[1] - u[1] * dot(across, u),
                across[2] - u[2] * dot(across, u),
            ]);
            if flip {
                u = u.map(|c| -c);
            }
            let frame = FaceFrame { o: quad[0], u, v };
            for &(s, h, colour) in &rects {
                let ring: Vec<[f32; 2]> = [
                    at(s[0], h[0]),
                    at(s[1], h[0]),
                    at(s[1], h[1]),
                    at(s[0], h[1]),
                ]
                .map(|p| frame_point(&frame, p))
                .to_vec();
                out.push(Mark {
                    frame,
                    reach,
                    ring,
                    colour,
                });
            }
        }
    }
}

/// Lays every mark on `m` in order, so a later mark draws over an earlier one.
pub(super) fn apply(m: &mut Model, budget: &mut Budget, marks: &[Mark]) {
    for mark in marks {
        let _added = m.try_decal(budget, &mark.frame, mark.reach, &mark.ring, mark.colour);
    }
}

fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn length(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}
