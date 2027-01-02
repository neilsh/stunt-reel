//! Closing the hairline gaps between coplanar pieces of a shape (#3893).
//!
//! A piece painted over part of a face can end with a corner on that face's edge, which has
//! no corner there (a T-junction). Drawn at true positions, the two edges round to different
//! pixels and what lies under the piece shows between them.
//! The corner is added to every polygon that has the edge, so they all still share it.

use std::collections::{HashMap, HashSet};

use crate::contracts::shape::NO_CORNER;
use crate::contracts::shape::{VERTEX_FLAG_DISC, VERTEX_FLAG_LINE, is_sphere_corner};
use crate::hash::FxBuild;
use crate::sod::vm::{RawPolygon, compute_polygon_normal};

/// How far a corner may be from an edge, or from a face's plane, and still be on it, in metres.
const ON: f32 = 1e-4;

/// How far inside an edge a corner must be to be added to it, in metres.
const INSIDE: f32 = 4e-4;

/// The most corners one shape gains, so a hostile stream cannot multiply its own size.
const MAX_ADDED: usize = 1 << 12;

/// An edge's two ends, bit for bit, the lesser first.
type Edge = ([u32; 3], [u32; 3]);

/// The corners each edge is to gain: each one's polygon and place in it.
type Needed = HashMap<Edge, Vec<(usize, usize)>, FxBuild>;

/// A corner of a polygon once split: the polygon's own, or one added after it, taken from
/// another polygon's corner `from`, at fraction `t` along this polygon's edge `edge`.
#[derive(Clone, Copy)]
#[cfg_attr(
    target_pointer_width = "32",
    expect(variant_size_differences, reason = "keep polygon corner data inline")
)]
enum Corner {
    Own(usize),
    Added {
        from: (usize, usize),
        edge: (usize, usize),
        t: f32,
    },
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn edge(a: [f32; 3], b: [f32; 3]) -> Edge {
    // Adding zero turns -0.0 into 0.0.
    let (a, b) = (
        a.map(|v| (v + 0.0).to_bits()),
        b.map(|v| (v + 0.0).to_bits()),
    );
    if a < b { (a, b) } else { (b, a) }
}

/// A filled face: not a line, a disc or a sphere.
fn is_face(p: &RawPolygon) -> bool {
    p.vertices.len() >= 3
        && !p.sphere
        && p.flags & (VERTEX_FLAG_LINE | VERTEX_FLAG_DISC) == 0
        && !is_sphere_corner(p.flags)
}

/// Each edge of `p`, as its two ends.
fn edges(p: &RawPolygon) -> impl Iterator<Item = ([f32; 3], [f32; 3])> + '_ {
    let next = p.vertices.iter().cycle().skip(1);
    p.vertices.iter().zip(next).map(|(&a, &b)| (a, b))
}

/// How far along `a`→`b` the point `v` is, as a fraction, when it lies on that line.
fn along(v: [f32; 3], a: [f32; 3], b: [f32; 3]) -> Option<f32> {
    let (ab, av) = (sub(b, a), sub(v, a));
    let length2 = dot(ab, ab);
    if length2 == 0.0 {
        return None;
    }
    let t = dot(av, ab) / length2;
    let off = sub(av, ab.map(|c| c * t));
    (dot(off, off) <= ON * ON).then_some(t)
}

/// The corners each edge needs: those of a later polygon in the same plane with two or more
/// corners on the edge.
fn needed(polygons: &[RawPolygon]) -> Needed {
    let mut need = Needed::default();
    for (me, p) in polygons.iter().enumerate().filter(|(_, p)| is_face(p)) {
        let Some(&first) = p.vertices.first() else {
            continue;
        };
        let normal = compute_polygon_normal(&p.vertices);
        for (other, o) in polygons.iter().enumerate().skip(me.saturating_add(1)) {
            if !is_face(o)
                || o.vertices
                    .iter()
                    .any(|&v| dot(sub(v, first), normal).abs() > ON)
            {
                continue;
            }
            for (a, b) in edges(p) {
                let length = dot(sub(b, a), sub(b, a)).sqrt();
                let margin = ON / length;
                let on_edge = o.vertices.iter().enumerate().filter_map(|(i, &v)| {
                    along(v, a, b)
                        .filter(|t| (-margin..=1.0 + margin).contains(t))
                        .map(|t| (i, v, t))
                });
                if on_edge.clone().nth(1).is_none() {
                    continue;
                }
                for (i, v, t) in on_edge {
                    if t.min(1.0 - t) * length <= INSIDE || p.vertices.contains(&v) {
                        continue;
                    }
                    let list = need.entry(edge(a, b)).or_default();
                    let held = list.iter().any(|&(q, j)| {
                        polygons
                            .get(q)
                            .and_then(|q| q.vertices.get(j))
                            .is_some_and(|&w| dot(sub(w, v), sub(w, v)) <= INSIDE * INSIDE)
                    });
                    if !held {
                        list.push((other, i));
                    }
                }
            }
        }
    }
    need
}

/// `p`'s corners with those `need` adds, in order.
fn split(polygons: &[RawPolygon], p: &RawPolygon, need: &Needed) -> Vec<Corner> {
    let position = |q: usize, j: usize| polygons.get(q).and_then(|q| q.vertices.get(j)).copied();
    let count = p.vertices.len();
    let mut out = Vec::new();
    for (i, (a, b)) in edges(p).enumerate() {
        out.push(Corner::Own(i));
        let ab = sub(b, a);
        let length2 = dot(ab, ab);
        let mut added: Vec<(f32, usize, usize)> = need
            .get(&edge(a, b))
            .into_iter()
            .flatten()
            .filter_map(|&(q, j)| Some((dot(sub(position(q, j)?, a), ab), q, j)))
            .collect();
        added.sort_by(|x, y| x.0.total_cmp(&y.0));
        let end = match i.checked_add(1) {
            Some(next) if next < count => next,
            _ => 0,
        };
        out.extend(added.into_iter().map(|(along, q, j)| {
            let t = if length2 > 0.0 {
                (along / length2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            Corner::Added {
                from: (q, j),
                edge: (i, end),
                t,
            }
        }));
    }
    out
}

/// The 8.8 shade `t` of the way from `a` to `b`, rounded and clamped to `0..=65535`.
fn shade_at(a: u16, b: u16, t: f32) -> u16 {
    let (a, b) = (f32::from(a), f32::from(b));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the clamped value lies in 0..=65535"
    )]
    let shade = (a + (b - a) * t).round().clamp(0.0, 65535.0) as u16;
    shade
}

/// The normal `t` of the way from `a` to `b`, normalized when its length passes `1e-6`,
/// else `[0.0; 3]`.
fn normal_at(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    let n = [ax + (bx - ax) * t, ay + (by - ay) * t, az + (bz - az) * t];
    let length = dot(n, n).sqrt();
    if length > 1e-6 {
        n.map(|c| c / length)
    } else {
        [0.0; 3]
    }
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}

/// How many of the fan's triangles from `root` are empty, or `None` when the outline has no
/// area or a triangle turns over.
///
/// A triangle counts as empty when its height over its side is at most [`ON`]; a negative
/// height below `-ON` turns it over, and one inside that margin is taken as empty.
fn fan_empties(outline: &[[f32; 3]], root: usize) -> Option<usize> {
    let &first = outline.first()?;
    let &r = outline.get(root)?;
    let sides = || outline.iter().zip(outline.iter().cycle().skip(1));
    // Twice the area, along the face's normal (Newell's method).
    let normal = sides().fold([0.0; 3], |sum: [f32; 3], (&a, &b)| {
        let c = cross(sub(a, first), sub(b, first));
        [sum[0] + c[0], sum[1] + c[1], sum[2] + c[2]]
    });
    let area = dot(normal, normal).sqrt();
    if area <= 0.0 {
        return None;
    }
    let same = |a: [f32; 3], b: [f32; 3]| a.map(f32::to_bits) == b.map(f32::to_bits);
    let mut empties = 0usize;
    for (&a, &b) in sides() {
        if same(a, r) || same(b, r) || same(a, b) {
            continue;
        }
        let side = sub(b, a);
        // The root's height over the side, on the face's side of it.
        let height = dot(cross(sub(a, r), sub(b, r)), normal) / (dot(side, side).sqrt() * area);
        if height < -ON {
            return None;
        }
        if height <= ON {
            empties = empties.saturating_add(1);
        }
    }
    Some(empties)
}

/// The first place of `outline` to fan its triangles from so that none is turned over.
///
/// A place that sees every side with room to spare comes first, so no triangle is empty: an
/// empty triangle leaves a corner off the drawn side, which reopens a gap. When every place lies
/// on a subdivided side, as on a quad with corners added on two opposite edges, a place whose
/// empty triangles do not turn over is taken too, so the face still takes its corners. A turned
/// triangle paints outside a concave outline and is refused.
fn fan_root(outline: &[[f32; 3]]) -> Option<usize> {
    (0..outline.len())
        .find(|&i| fan_empties(outline, i) == Some(0))
        .or_else(|| (0..outline.len()).find(|&i| fan_empties(outline, i).is_some()))
}

/// The fan root for `p` with its corners `out` at `outline`: a Gouraud face keeps the diagonals
/// its original fan shaded along, so the fan's triangulation and interpolation do not change.
///
/// A triangle may fan from any corner, a quad only from the ends of its original diagonal, and
/// a polygon with more than four corners only from its first corner; `None` leaves its edges
/// unsplit.
fn seam_root(p: &RawPolygon, out: &[Corner], outline: &[[f32; 3]]) -> Option<usize> {
    if p.vertex_shade.is_empty() {
        return fan_root(outline);
    }
    let own = |i: usize| {
        out.iter()
            .position(|c| matches!(c, Corner::Own(k) if *k == i))
    };
    let candidates: Vec<usize> = match p.vertices.len() {
        3 => (0..outline.len()).collect(),
        4 => [0usize, 2].into_iter().filter_map(own).collect(),
        _ => own(0).into_iter().collect(),
    };
    candidates
        .into_iter()
        .filter_map(|i| fan_empties(outline, i).map(|empties| (empties, i)))
        .min()
        .map(|(_, i)| i)
}

/// The positions of `corners`, those of `p` and of the polygons they were taken from.
fn outline(polygons: &[RawPolygon], p: &RawPolygon, corners: &[Corner]) -> Vec<[f32; 3]> {
    corners
        .iter()
        .filter_map(|&corner| match corner {
            Corner::Own(i) => p.vertices.get(i),
            Corner::Added { from: (q, j), .. } => polygons.get(q)?.vertices.get(j),
        })
        .copied()
        .collect()
}

/// Adds to each edge of `polygons`, in painting order, the corners that close the gaps along it.
///
/// A Gouraud polygon's added corners take its own vertices' linear shade and normal at each
/// corner's place along the edge (the normal re-normalized), and its fan keeps the diagonals it
/// shaded along.
/// A polygon with no place to fan from has none added on any of its edges, in any polygon, so no
/// neighbour comes apart.
/// A shape needing more than [`MAX_ADDED`] corners is left as it is.
pub(crate) fn close_seams(polygons: &mut [RawPolygon]) {
    let mut need = needed(polygons);
    let added: usize = polygons
        .iter()
        .filter(|p| is_face(p))
        .flat_map(edges)
        .filter_map(|(a, b)| need.get(&edge(a, b)).map(Vec::len))
        .fold(0, usize::saturating_add);
    if added > MAX_ADDED {
        return;
    }
    loop {
        let refused: HashSet<Edge, FxBuild> = polygons
            .iter()
            .filter(|p| is_face(p))
            .filter(|p| {
                let out = split(polygons, p, &need);
                out.len() > p.vertices.len()
                    && seam_root(p, &out, &outline(polygons, p, &out)).is_none()
            })
            .flat_map(|p| edges(p).map(|(a, b)| edge(a, b)))
            .collect();
        let before = need.len();
        need.retain(|e, _| !refused.contains(e));
        if need.len() == before {
            break;
        }
    }
    let source = polygons.to_vec();
    for p in polygons.iter_mut().filter(|p| is_face(p)) {
        let mut out = split(&source, p, &need);
        if out.len() == p.vertices.len() {
            continue;
        }
        let Some(fan) = seam_root(p, &out, &outline(&source, p, &out)) else {
            continue;
        };
        out.rotate_left(fan);
        let old = p.clone();
        let resolve = |corner: Corner| match corner {
            Corner::Own(i) => (Some(&old), i),
            Corner::Added { from: (q, j), .. } => (source.get(q), j),
        };
        p.vertices = out
            .iter()
            .filter_map(|&c| {
                let (from, i) = resolve(c);
                from?.vertices.get(i).copied()
            })
            .collect();
        if !old.vertex_shade.is_empty() {
            p.vertex_shade = out
                .iter()
                .map(|&c| match c {
                    Corner::Own(i) => old.vertex_shade.get(i).copied().unwrap_or(0),
                    Corner::Added {
                        edge: (start, end),
                        t,
                        ..
                    } => match (old.vertex_shade.get(start), old.vertex_shade.get(end)) {
                        (Some(&a), Some(&b)) => shade_at(a, b, t),
                        _ => 0,
                    },
                })
                .collect();
        }
        if !old.vertex_normal.is_empty() {
            p.vertex_normal = out
                .iter()
                .map(|&c| match c {
                    Corner::Own(i) => old.vertex_normal.get(i).copied().unwrap_or([0.0; 3]),
                    Corner::Added {
                        edge: (start, end),
                        t,
                        ..
                    } => match (old.vertex_normal.get(start), old.vertex_normal.get(end)) {
                        (Some(&a), Some(&b)) => normal_at(a, b, t),
                        _ => [0.0; 3],
                    },
                })
                .collect();
        }
        if !old.tape_corners.is_empty() {
            p.tape_corners = out
                .iter()
                .map(|&c| {
                    let (from, i) = resolve(c);
                    from.and_then(|q| q.tape_corners.get(i).copied())
                        .unwrap_or(NO_CORNER)
                })
                .collect();
        }
        if !old.floor_bias.is_empty() {
            p.floor_bias = out
                .iter()
                .map(|&c| {
                    let (from, i) = resolve(c);
                    from.and_then(|q| q.floor_bias.get(i).copied())
                        .unwrap_or(0.0)
                })
                .collect();
        }
    }
}
