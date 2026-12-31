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
/// another polygon.
#[derive(Clone, Copy)]
enum Corner {
    Own(usize),
    Added(usize, usize),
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
    let mut out = Vec::new();
    for (i, (a, b)) in edges(p).enumerate() {
        out.push(Corner::Own(i));
        let mut added: Vec<(f32, usize, usize)> = need
            .get(&edge(a, b))
            .into_iter()
            .flatten()
            .filter_map(|&(q, j)| Some((dot(sub(position(q, j)?, a), sub(b, a)), q, j)))
            .collect();
        added.sort_by(|x, y| x.0.total_cmp(&y.0));
        out.extend(added.into_iter().map(|(_, q, j)| Corner::Added(q, j)));
    }
    out
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}

/// The first place of `outline` to fan its triangles from so that none is empty or turned over.
///
/// An empty triangle leaves a corner off the drawn side, which reopens a gap; a turned one
/// paints outside a concave outline.
fn fan_root(outline: &[[f32; 3]]) -> Option<usize> {
    let &first = outline.first()?;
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
    outline.iter().position(|&r| {
        sides()
            .filter(|&(&a, &b)| !same(a, r) && !same(b, r) && !same(a, b))
            .all(|(&a, &b)| {
                let side = sub(b, a);
                // The root's height over the side, on the face's side of it.
                dot(cross(sub(a, r), sub(b, r)), normal) > ON * dot(side, side).sqrt() * area
            })
    })
}

/// The positions of `corners`, those of `p` and of the polygons they were taken from.
fn outline(polygons: &[RawPolygon], p: &RawPolygon, corners: &[Corner]) -> Vec<[f32; 3]> {
    corners
        .iter()
        .filter_map(|&corner| match corner {
            Corner::Own(i) => p.vertices.get(i),
            Corner::Added(q, j) => polygons.get(q)?.vertices.get(j),
        })
        .copied()
        .collect()
}

/// Adds to each edge of `polygons`, in painting order, the corners that close the gaps along it.
///
/// A polygon that cannot take its corners (a Gouraud polygon, or one with no place to fan from)
/// has none added on any of its edges, in any polygon, so no neighbour comes apart.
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
                    && (!p.vertex_shade.is_empty()
                        || fan_root(&outline(polygons, p, &out)).is_none())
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
        let Some(fan) = fan_root(&outline(&source, p, &out)) else {
            continue;
        };
        out.rotate_left(fan);
        let old = p.clone();
        let resolve = |corner: Corner| match corner {
            Corner::Own(i) => (Some(&old), i),
            Corner::Added(q, j) => (source.get(q), j),
        };
        p.vertices = out
            .iter()
            .filter_map(|&c| {
                let (from, i) = resolve(c);
                from?.vertices.get(i).copied()
            })
            .collect();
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
