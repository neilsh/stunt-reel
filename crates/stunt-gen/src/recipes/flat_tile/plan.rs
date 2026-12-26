//! Ground plans laid on a unit square: the perimeter points and openings that `bands`, `link` and
//! `curve` tiles are drawn from, and the road markings along them.
//!
//! The square is laid on the box as its longer axis asks: `x` runs along the box's `x`, and in a
//! box longer in `z` the square is turned a quarter. Perimeter positions are in 48ths of a side,
//! `0` at `(0, 0)`, `48` at `(1, 0)`, `96` at `(1, 1)` and `144` at `(0, 1)`.

use serde::Deserialize;

use super::road::Paving;
use crate::prelude::*;

/// A point of the unit square, `[x, z]`.
pub(super) type P = [f32; 2];

/// The box point of the square's point `p`.
pub(super) fn square(bounds: Box3, [x, z]: P) -> [f32; 2] {
    let [sx, _, sz] = bounds.size();
    if sz > sx {
        super::at(bounds, z, 1.0 - x)
    } else {
        super::at(bounds, x, z)
    }
}

/// The point `s` 48ths round the square's perimeter.
pub(super) fn perimeter(s: f32) -> P {
    let p = (s / 48.0).rem_euclid(4.0);
    if p <= 1.0 {
        [p, 0.0]
    } else if p <= 2.0 {
        [1.0, p - 1.0]
    } else if p <= 3.0 {
        [3.0 - p, 1.0]
    } else {
        [0.0, 4.0 - p]
    }
}

/// The points of the opening `a-b` round the perimeter: its ends and the square's corners
/// between, one point when `a == b`, and the square's corners for the whole perimeter.
pub(super) fn opening([a, b]: [u16; 2]) -> Vec<P> {
    if a == b {
        return vec![perimeter(f32::from(a))];
    }
    if b.saturating_sub(a) >= 192 {
        return vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    }
    let mut points = vec![perimeter(f32::from(a))];
    points.extend(
        (1..8u16)
            .map(|corner| corner * 48)
            .filter(|&at| at > a && at < b)
            .map(|at| perimeter(f32::from(at))),
    );
    points.push(perimeter(f32::from(b)));
    points
}

/// The middle of an opening's chord, from its first point to its last.
pub(super) fn chord_middle(mouth: &[P]) -> Option<P> {
    let (first, last) = (mouth.first()?, mouth.last()?);
    Some([
        f32::midpoint(first[0], last[0]),
        f32::midpoint(first[1], last[1]),
    ])
}

/// Half the opening's width across the line from `from` to `to`.
pub(super) fn across(mouth: &[P], from: P, to: P) -> Option<f32> {
    let (first, last) = (mouth.first()?, mouth.last()?);
    let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dz).max(1e-6);
    let (nx, nz) = (-dz / length, dx / length);
    Some(0.5 * ((last[0] - first[0]) * nx + (last[1] - first[1]) * nz).abs())
}

/// The unit normal of `mouth`'s chord that points toward the square's middle.
fn inward(mouth: &[P]) -> Option<P> {
    let (first, last) = (*mouth.first()?, *mouth.last()?);
    let (dx, dz) = (last[0] - first[0], last[1] - first[1]);
    let length = dx.hypot(dz).max(1e-6);
    let (nx, nz) = (-dz / length, dx / length);
    let middle = chord_middle(mouth)?;
    Some(if (0.5 - middle[0]) * nx + (0.5 - middle[1]) * nz < 0.0 {
        [-nx, -nz]
    } else {
        [nx, nz]
    })
}

/// The chord of `mouth` moved `depth` in, square to it, toward the middle.
pub(super) fn stub_by(mouth: &[P], depth: f32) -> Option<[P; 2]> {
    let (first, last) = (*mouth.first()?, *mouth.last()?);
    let [nx, nz] = inward(mouth)?;
    Some([
        [first[0] + nx * depth, first[1] + nz * depth],
        [last[0] + nx * depth, last[1] + nz * depth],
    ])
}

/// The middle of `mouth`'s chord moved `depth` in, square to it, toward the middle.
pub(super) fn stub_at(mouth: &[P], depth: f32) -> Option<P> {
    let middle = chord_middle(mouth)?;
    let [nx, nz] = inward(mouth)?;
    Some([
        (middle[0] + nx * depth).clamp(0.0, 1.0),
        (middle[1] + nz * depth).clamp(0.0, 1.0),
    ])
}

/// Whether `from` and `to` both lie on the same side of the square.
pub(super) fn along_a_side(from: P, to: P) -> bool {
    let on_edge = |v: f32| !(1e-4..=1.0 - 1e-4).contains(&v);
    (0..2).any(|axis| {
        let (Some(&a), Some(&b)) = (from.get(axis), to.get(axis)) else {
            return false;
        };
        on_edge(a) && on_edge(b) && (a - b).abs() < 1e-4
    })
}

/// The distance from `from` to `to`.
pub(super) fn from_to(from: P, to: P) -> f32 {
    (to[0] - from[0]).hypot(to[1] - from[1])
}

/// Two points between `from` and `to`, pushed off the straight line by up to 8% of its length
/// but kept off the square's edge, for a ragged edge between two areas.
/// They depend on `seed` and the chord alone, not its direction, so two areas sharing a chord
/// share its zigzag.
pub(super) fn zigzag(from: P, to: P, seed: u32) -> Vec<P> {
    let swapped = (to[0], to[1]) < (from[0], from[1]);
    let (from, to) = if swapped { (to, from) } else { (from, to) };
    let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dz);
    if length < 0.05 {
        return Vec::new();
    }
    let key = from.iter().chain(&to).fold(seed, |key, v| {
        key.wrapping_mul(31).wrapping_add(quantise(*v))
    });
    let mut state = key.wrapping_mul(2_654_435_761).wrapping_add(1);
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f32::from(u16::try_from(state >> 16).unwrap_or(u16::MAX)) / 65_536.0
    };
    let (nx, nz) = (-dz / length, dx / length);
    let mut points: Vec<P> = [0.33f32, 0.66]
        .into_iter()
        .map(|t| {
            let push = (next() - 0.5) * 0.16 * length;
            [
                (from[0] + dx * t + nx * push).clamp(0.05, 0.95),
                (from[1] + dz * t + nz * push).clamp(0.05, 0.95),
            ]
        })
        .collect();
    if swapped {
        points.reverse();
    }
    points
}

/// `v` in 96ths, as a hash key.
fn quantise(v: f32) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the value lies in 0..=1, so the rounded product fits"
    )]
    let key = (v * 96.0).round() as u32;
    key
}

/// Paints the square's polygon `outline` in `colour`, or cuts it bare without one.
pub(super) fn polygon(c: &mut Canvas, bounds: Box3, outline: &[P], colour: Option<Colour>) {
    let mapped: Vec<[f32; 2]> = outline.iter().map(|&p| square(bounds, p)).collect();
    let Ok(profile) = Profile::poly(&mapped) else {
        return;
    };
    match colour {
        Some(colour) => c.paint_profile(&profile, colour),
        None => c.cut(&profile),
    };
}

/// `line` moved `d` to its left (from `+x` toward `+z` seen along it), mitred at each joint.
fn offset(line: &[P], d: f32) -> Vec<P> {
    let normal = |a: P, b: P| {
        let [dx, dz] = [b[0] - a[0], b[1] - a[1]];
        let length = dx.hypot(dz).max(1e-6);
        [-dz / length, dx / length]
    };
    line.iter()
        .enumerate()
        .map(|(i, &p)| {
            let before = i.checked_sub(1).and_then(|j| line.get(j)).copied();
            let after = line.get(i.wrapping_add(1)).copied();
            let n = match (before, after) {
                (Some(a), Some(b)) => {
                    let (n1, n2) = (normal(a, p), normal(p, b));
                    let mitre = [n1[0] + n2[0], n1[1] + n2[1]];
                    let along = (mitre[0] * n1[0] + mitre[1] * n1[1]).max(0.2);
                    [mitre[0] / along, mitre[1] / along]
                }
                (Some(a), None) => normal(a, p),
                (None, Some(b)) => normal(p, b),
                (None, None) => [0.0, 0.0],
            };
            [p[0] + n[0] * d, p[1] + n[1] * d]
        })
        .collect()
}

/// A marking line's half width, in sides of the square.
const LINE: f32 = 0.008;

/// Paints the line `at` sideways of `line` over the stretch `s0..s1` of its length.
fn stripe(c: &mut Canvas, bounds: Box3, line: &[P], at: f32, (s0, s1): (f32, f32), colour: Colour) {
    let (inner, outer) = (offset(line, at - LINE), offset(line, at + LINE));
    Path::new(line).visit_strip((s0, s1), &inner, &outer, |corners| {
        c.paint_convex(&corners.map(|p| square(bounds, p)), colour);
    });
}

/// The lines a road is marked with.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// A yellow centre line and dashed grey lanes.
    Centre,
    /// A yellow centre line and white edge lines.
    Edges,
    /// Yellow edge lines and a dashed grey centre.
    Dashed,
    /// A taxiway's yellow centre line between double yellow edge lines.
    Taxiway,
    /// No lines.
    Plain,
}

/// How narrow a triangle of a plan may be before it is left out, in metres.
pub(super) const HAIRLINE_M: f32 = 0.001;

/// Paints yellow edge lines and a dashed grey centre along `line` for a road `half` wide each
/// side, over what is drawn.
pub(super) fn dashed_markings(c: &mut Canvas, bounds: Box3, line: &[P], half: f32) {
    let length = Path::new(line).total_length();
    for at in [-half * 0.85, half * 0.85] {
        stripe(c, bounds, line, at, (0.0, length), swatch::YELLOW);
    }
    for k in 0..64u8 {
        let s = f32::from(k) * DASH_PERIOD;
        if s >= length {
            break;
        }
        let end = (s + DASH_PERIOD * 0.5).min(length);
        stripe(c, bounds, line, 0.0, (s, end), swatch::ROAD_DASH);
    }
}

/// A line along a road, laid across its width.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lane {
    /// The line's middle, as a share of the road's width from its left side.
    pub(super) at: f32,
    /// The line's colour.
    pub(super) colour: Colour,
    /// Whether the line is dashed.
    pub(super) dashed: bool,
}

/// Lays the road between the matched sides `left` and `right`, in box metres, with each of
/// `lanes`, in order of `at`, `half` of the width wide each side of its middle.
/// A dashed line's dash and gap are each half of `period` metres.
///
/// The road and its lines lie side by side, so that no piece lies on another.
pub(super) fn lay(
    c: &mut Paving,
    left: &[[f32; 2]],
    right: &[[f32; 2]],
    lanes: &[Lane],
    half: f32,
    period: f32,
) {
    let mix =
        |p: [f32; 2], q: [f32; 2], t: f32| [p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])];
    let mut done = 0.0;
    for (l, r) in left.windows(2).zip(right.windows(2)) {
        let (&[l0, l1], &[r0, r1]) = (l, r) else {
            continue;
        };
        let (start, end) = (mix(l0, r0, 0.5), mix(l1, r1, 0.5));
        let length = (end[0] - start[0]).hypot(end[1] - start[1]);
        let mut strip = |(from, to): (f32, f32), (a, b): (f32, f32), colour: Colour| {
            let at = |along: f32, share: f32| mix(mix(l0, r0, share), mix(l1, r1, share), along);
            c.quad([at(from, a), at(to, a), at(to, b), at(from, b)], colour);
        };
        let mut edge = 0.0;
        for lane in lanes {
            let across = (lane.at - half, lane.at + half);
            strip((0.0, 1.0), (edge, across.0), swatch::ROAD);
            edge = across.1;
            if !lane.dashed {
                strip((0.0, 1.0), across, lane.colour);
                continue;
            }
            let mut at = 0.0;
            // The dashes that reach into this piece of the road, the period running on from
            // the pieces before it.
            for k in 0..64u8 {
                let dash = f32::from(k) * period;
                let from = ((dash - done) / length).clamp(0.0, 1.0);
                let to = ((dash + 0.5 * period - done) / length).clamp(0.0, 1.0);
                if to <= from {
                    continue;
                }
                strip((at, from), across, swatch::ROAD);
                strip((from, to), across, lane.colour);
                at = to;
            }
            strip((at, 1.0), across, swatch::ROAD);
        }
        strip((0.0, 1.0), (edge, 1.0), swatch::ROAD);
        done += length;
    }
}

/// A marked line's dash and the gap after it together, in sides of the square.
pub(super) const DASH_PERIOD: f32 = 0.12;

/// The half width of a line on a road `width` sides of the square wide, as a share of it.
pub(super) fn line_share(width: f32) -> f32 {
    LINE / width.max(16.0 * LINE)
}

/// `line` lengthened by 0.05 past each end along its end segments, so its markings reach the
/// square's edge.
pub(super) fn reach_out(line: &[P]) -> Vec<P> {
    let push = |end: P, before: P| {
        let (dx, dz) = (end[0] - before[0], end[1] - before[1]);
        let length = dx.hypot(dz).max(1e-6);
        [end[0] + dx * 0.05 / length, end[1] + dz * 0.05 / length]
    };
    let mut out = line.to_vec();
    if let (Some(&first), Some(&second), Some(head)) = (line.first(), line.get(1), out.first_mut())
    {
        *head = push(first, second);
    }
    if let ([.., before, last], Some(tail)) = (line, out.last_mut()) {
        *tail = push(*last, *before);
    }
    out
}

/// Marks the paint of `model` by the ground it shows: road paint as tarmac, verges and scrub
/// as grass, beaches and earth as sand.
pub(super) fn mark_ground(model: &mut Model) {
    model
        .ground(GroundKind::Tarmac, |c| {
            c == swatch::ROAD.0 || c == swatch::YELLOW.0 || c == swatch::WHITE.0
        })
        .ground(GroundKind::Grass, |c| {
            c == swatch::VERGE.0
                || c == swatch::FOLIAGE_OLIVE.0
                || c == swatch::FOLIAGE_DARK.darker(0.2).0
                || c == swatch::SCRUB.0
                || c == swatch::FOLIAGE.0
        })
        .ground(GroundKind::Sand, |c| {
            c == swatch::BEACH.0 || c == swatch::TRUNK.0 || c == swatch::OCHRE.0
        });
}
