//! Faceted rocks lofted from a plan outline to one summit, broken surfaces over a point
//! mesh, and flat prisms.

use std::collections::{HashMap, HashSet};

use crate::prelude::*;
use crate::solid::{Face, SideShading, dot, facet};

/// A rock over a plan outline, rising to one summit.
///
/// Plan points are `[p, q]` shares of a box: `p` runs left to right on a sheet's top view and
/// `q` bottom to top, so `x = 1 - p` and `z = q`. Heights are shares of the box height.
#[derive(Clone, Copy, Debug)]
pub struct Rock<'a> {
    /// The convex plan outline, in order, 4 to 9 corners.
    pub outline: &'a [[f32; 2]],
    /// The plan position of the summit.
    pub peak: [f32; 2],
    /// The summit height share.
    pub height: f32,
    /// The ground height share (usually 0.0).
    pub foot: f32,
}

/// The faceted rock of `r` in the box `b`, jittered by `rng`; empty when it cannot be lofted.
///
/// Corners move only inward toward the peak, so the rock never leaves the outline or passes
/// `height`. The foot ring is never jittered, so the rock keeps to its tile sides.
#[must_use]
pub fn rock(b: Box3, r: &Rock<'_>, rng: &mut Rng) -> Solid {
    let [peak_p, peak_q] = r.peak;
    let at = |[p, q]: [f32; 2], y: f32| b.point_at([1.0 - p, y, q]);
    let toward = |[p, q]: [f32; 2], t: f32| [p + (peak_p - p) * t, q + (peak_q - q) * t];
    let span = r.height - r.foot;
    let ring = |move_share: (f32, f32), height_share: (f32, f32), rng: &mut Rng| {
        r.outline
            .iter()
            .map(|&corner| {
                let t = rng.range(move_share.0, move_share.1);
                let s = rng.range(height_share.0, height_share.1);
                at(toward(corner, t), r.foot + span * s)
            })
            .collect::<Vec<_>>()
    };
    let rings = vec![
        r.outline
            .iter()
            .map(|&corner| at(corner, r.foot))
            .collect::<Vec<_>>(),
        ring((0.08, 0.22), (0.3, 0.5), rng),
        ring((0.42, 0.65), (0.65, 0.92), rng),
        vec![at(r.peak, r.height); r.outline.len()],
    ];
    Solid::loft(&rings, Caps::Start, SideShading::Faceted).unwrap_or_default()
}

/// A flat closed prism: `outline` lofted from height share `foot` to a level top at `top`,
/// capped at both ends. Empty when it cannot be lofted. Plan points read as in [`Rock`].
#[must_use]
pub fn prism(b: Box3, outline: &[[f32; 2]], foot: f32, top: f32) -> Solid {
    let at = |[p, q]: [f32; 2], y: f32| b.point_at([1.0 - p, y, q]);
    let rings = vec![
        outline
            .iter()
            .map(|&corner| at(corner, foot))
            .collect::<Vec<_>>(),
        outline
            .iter()
            .map(|&corner| at(corner, top))
            .collect::<Vec<_>>(),
    ];
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default()
}

/// `v` as a `u32` index.
fn ix(v: usize) -> u32 {
    u32::try_from(v).unwrap_or(u32::MAX)
}

/// The index of the midpoint of edge `x`–`y`, creating it in `pts` on first use.
///
/// A boundary edge's midpoint (in `boundary`) is the exact average of its ends, height
/// included, with no jitter, so neighbouring tiles meet. An interior midpoint's height is
/// the average of its ends' heights times a draw from `0.8..1.1`, clamped to `0..1`, and
/// its `p` and `q` each move by a draw from `-0.02..0.02`.
fn midpoint(
    x: usize,
    y: usize,
    pts: &mut Vec<[f32; 3]>,
    cache: &mut HashMap<(usize, usize), usize>,
    boundary: &HashSet<(usize, usize)>,
    rng: &mut Rng,
) -> usize {
    let key = (x.min(y), x.max(y));
    if let Some(&m) = cache.get(&key) {
        return m;
    }
    let (Some(&a), Some(&b)) = (pts.get(x), pts.get(y)) else {
        return x;
    };
    let ([ap, aq, ah], [bp, bq, bh]) = (a, b);
    let avg = [
        f32::midpoint(ap, bp),
        f32::midpoint(aq, bq),
        f32::midpoint(ah, bh),
    ];
    let [avg_p, avg_q, avg_h] = avg;
    let point = if boundary.contains(&key) {
        avg
    } else {
        let h = (avg_h * rng.range(0.8, 1.1)).clamp(0.0, 1.0);
        [
            avg_p + rng.range(-0.02, 0.02),
            avg_q + rng.range(-0.02, 0.02),
            h,
        ]
    };
    let m = pts.len();
    pts.push(point);
    cache.insert(key, m);
    m
}

/// Pushes one face of `corners` onto `solid` with its own vertices, skipping it when it has
/// no area.
fn push_face(solid: &mut Solid, corners: [[f32; 3]; 3]) {
    let n = facet(corners);
    if dot(n, n) < 1e-12 {
        return;
    }
    let base = ix(solid.verts.len());
    solid.verts.extend(corners);
    solid.faces.push(Face {
        v: [base, base + 1, base + 2],
        smooth: false,
    });
}

/// A broken rock surface over the `[p, q, height]` points `points`, triangulated by `tris`
/// and subdivided `levels` times, jittered by `rng`.
///
/// Each subdivision splits every triangle into four, sharing midpoints between neighbouring
/// triangles (see [`midpoint`]). Surface triangles wind upward. Below every boundary edge
/// with an end above height 0, vertical walls drop to height 0 (two triangles, or one where
/// only one end is above 0), wound away from the middle of the footprint's boundary points.
/// Plan points read as in [`Rock`]; heights are shares of the box height. Triangles naming a
/// missing point are dropped.
#[must_use]
pub fn surface(
    b: Box3,
    points: &[[f32; 3]],
    tris: &[[usize; 3]],
    levels: u32,
    rng: &mut Rng,
) -> Solid {
    let mut pts: Vec<[f32; 3]> = points.to_vec();
    let mut faces: Vec<[usize; 3]> = tris
        .iter()
        .copied()
        .filter(|t| t.iter().all(|&i| i < points.len()))
        .collect();
    for _ in 0..levels {
        let mut counts: HashMap<(usize, usize), usize> = HashMap::new();
        for t in &faces {
            for edge in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let key = (edge.0.min(edge.1), edge.0.max(edge.1));
                *counts.entry(key).or_insert(0) += 1;
            }
        }
        let boundary: HashSet<(usize, usize)> = counts
            .iter()
            .filter(|&(_, &n)| n == 1)
            .map(|(&k, _)| k)
            .collect();
        let mut cache: HashMap<(usize, usize), usize> = HashMap::new();
        let mut next = Vec::with_capacity(faces.len() * 4);
        for [a, b, c] in &faces {
            let (ab, bc, ca) = (
                midpoint(*a, *b, &mut pts, &mut cache, &boundary, rng),
                midpoint(*b, *c, &mut pts, &mut cache, &boundary, rng),
                midpoint(*c, *a, &mut pts, &mut cache, &boundary, rng),
            );
            next.extend([[*a, ab, ca], [ab, *b, bc], [ca, bc, *c], [ab, bc, ca]]);
        }
        faces = next;
    }
    let at = |[p, q, h]: [f32; 3]| b.point_at([1.0 - p, h, q]);
    let mut solid = Solid::default();
    for t in &faces {
        let mut corners = t.map(|i| at(pts.get(i).copied().unwrap_or_default()));
        if facet(corners)[1] < 0.0 {
            corners.swap(1, 2);
        }
        push_face(&mut solid, corners);
    }
    // Walls below the boundary edges, wound away from the boundary points' middle.
    let mut counts: HashMap<(usize, usize), usize> = HashMap::new();
    for t in &faces {
        for edge in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let key = (edge.0.min(edge.1), edge.0.max(edge.1));
            *counts.entry(key).or_insert(0) += 1;
        }
    }
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    let mut edges: Vec<[usize; 2]> = Vec::new();
    for t in &faces {
        for (x, y) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let key = (x.min(y), x.max(y));
            if counts.get(&key) == Some(&1) && seen.insert(key) {
                edges.push([x, y]);
            }
        }
    }
    let raised: Vec<[f32; 3]> = edges
        .iter()
        .flat_map(|&[x, y]| [pts.get(x), pts.get(y)])
        .flatten()
        .copied()
        .filter(|p| p[2] > 0.0)
        .collect();
    if !raised.is_empty() {
        let n = raised.len() as f32;
        let middle = raised
            .iter()
            .fold([0.0; 2], |sum, &[p, q, _]| [sum[0] + p / n, sum[1] + q / n]);
        let middle3 = at([middle[0], middle[1], 0.0]);
        for [x, y] in edges {
            let (Some(&[pu, qu, hu]), Some(&[pv, qv, hv])) = (pts.get(x), pts.get(y)) else {
                continue;
            };
            if hu <= 0.0 && hv <= 0.0 {
                continue;
            }
            let (top_u, top_v) = (at([pu, qu, hu]), at([pv, qv, hv]));
            let (bot_u, bot_v) = (at([pu, qu, 0.0]), at([pv, qv, 0.0]));
            let mut wall: Vec<[[f32; 3]; 3]> = if hu > 0.0 && hv > 0.0 {
                vec![[top_u, top_v, bot_v], [top_u, bot_v, bot_u]]
            } else if hu > 0.0 {
                vec![[top_u, top_v, bot_u]]
            } else {
                vec![[top_u, top_v, bot_v]]
            };
            let mid = [
                f32::midpoint(top_u[0], top_v[0]),
                f32::midpoint(top_u[1], top_v[1]),
                f32::midpoint(top_u[2], top_v[2]),
            ];
            let away = [
                mid[0] - middle3[0],
                mid[1] - middle3[1],
                mid[2] - middle3[2],
            ];
            if wall.first().is_some_and(|tri| dot(facet(*tri), away) < 0.0) {
                for tri in &mut wall {
                    tri.swap(1, 2);
                }
            }
            for tri in wall {
                push_face(&mut solid, tri);
            }
        }
    }
    solid
}

/// One colour per face of `solid`, each drawn from a darker, the base and a lighter shade of
/// `base` by `rng`.
#[must_use]
pub fn tones(solid: &Solid, base: Colour, rng: &mut Rng) -> Vec<[u8; 3]> {
    let shades = [base.darker(0.09).0, base.0, base.lighter(0.06).0];
    solid
        .faces
        .iter()
        .map(|_| match rng.next_u32() % 3 {
            0 => shades[0],
            1 => shades[1],
            _ => shades[2],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundary_midpoints_stay_exactly_on_the_edges() {
        let unit = Box3::try_new([0.0; 3], [1.0; 3]).expect("a box");
        let points: [[f32; 3]; 5] = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.6],
            [1.0, 1.0, 0.2],
            [0.0, 1.0, 1.0],
            [0.5, 0.5, 0.8],
        ];
        let tris: [[usize; 3]; 4] = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
        let solid = surface(unit, &points, &tris, 2, &mut Rng::new(0, "surface-test"));
        let mut checked = 0;
        for face in &solid.faces {
            let corners = solid.corners(*face);
            let n = facet(corners);
            if n[1] <= 0.05 * dot(n, n).sqrt() {
                continue;
            }
            for [x, y, z] in corners {
                let (p, q, h) = (1.0 - x, z, y);
                if q == 0.0 {
                    assert!((h - 0.6 * p).abs() < 1e-6, "bottom edge at {p}: h {h}");
                    checked += 1;
                }
                if (p - 1.0).abs() < 1e-6 {
                    let want = 0.6 * (1.0 - q) + 0.2 * q;
                    assert!((h - want).abs() < 1e-6, "right edge at {q}: h {h}");
                    checked += 1;
                }
                if (q - 1.0).abs() < 1e-6 {
                    let want = 0.2 * p + 1.0 * (1.0 - p);
                    assert!((h - want).abs() < 1e-6, "top edge at {p}: h {h}");
                    checked += 1;
                }
                if p == 0.0 {
                    assert!((h - q).abs() < 1e-6, "left edge at {q}: h {h}");
                    checked += 1;
                }
            }
        }
        assert!(checked > 8, "boundary corners checked: {checked}");
    }
}
