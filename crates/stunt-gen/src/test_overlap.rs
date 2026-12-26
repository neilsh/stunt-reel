//! Triangle overlap shared by the recipes' coplanarity tests.

use stunt_core::world::OpenModelMesh;

/// The 2D area of the overlap of triangles `a` and `b` (either winding).
pub(crate) fn tri_overlap_2d(mut a: [[f32; 2]; 3], mut b: [[f32; 2]; 3]) -> f32 {
    let area2 = |t: &[[f32; 2]; 3]| {
        (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])
    };
    if area2(&b) < 0.0 {
        b.swap(1, 2);
    }
    if area2(&a) < 0.0 {
        a.swap(1, 2);
    }
    let mut poly: Vec<[f32; 2]> = a.to_vec();
    for k in 0..3 {
        let p = b[k];
        let q = b[(k + 1) % 3];
        let inside =
            |x: [f32; 2]| (q[0] - p[0]) * (x[1] - p[1]) - (q[1] - p[1]) * (x[0] - p[0]) >= -1e-9;
        let mut next = Vec::new();
        for i in 0..poly.len() {
            let cur = poly[i];
            let prev = poly[(i + poly.len() - 1) % poly.len()];
            match (inside(cur), inside(prev)) {
                (true, true) => next.push(cur),
                (true, false) | (false, true) => {
                    let d = [cur[0] - prev[0], cur[1] - prev[1]];
                    let e = [q[0] - p[0], q[1] - p[1]];
                    let denom = d[0] * e[1] - d[1] * e[0];
                    if denom.abs() > 1e-12 {
                        let t = ((p[0] - prev[0]) * e[1] - (p[1] - prev[1]) * e[0]) / denom;
                        let hit = [prev[0] + d[0] * t, prev[1] + d[1] * t];
                        next.push(hit);
                    }
                    if inside(cur) {
                        next.push(cur);
                    }
                }
                (false, false) => {}
            }
        }
        poly = next;
        if poly.is_empty() {
            return 0.0;
        }
    }
    let mut twice = 0.0;
    for i in 0..poly.len() {
        let p = poly[i];
        let q = poly[(i + 1) % poly.len()];
        twice += p[0] * q[1] - q[0] * p[1];
    }
    twice.abs() / 2.0
}

/// Pairs of `mesh`'s triangles of different colours that face the same way in one plane and
/// overlap by more than `min_area` square metres, so they would flicker. Faces lying on the
/// floor and facing down are never seen and are skipped.
pub(crate) fn coplanar_colour_overlaps(mesh: &OpenModelMesh, min_area: f32) -> Vec<String> {
    use crate::solid::{dot, facet};
    struct Tri {
        corners: [[f32; 3]; 3],
        colour: [u8; 3],
        normal: [f32; 3],
    }
    let mut tris = Vec::new();
    // Decals are drawn in their own pass, so they never flicker against the face under them.
    let base = mesh.triangles.len().saturating_sub(mesh.decals);
    for (index, (corners, _)) in mesh.triangles.iter().take(base).enumerate() {
        let colour = mesh
            .corner_colours
            .get(index)
            .and_then(|c| c.first().copied())
            .unwrap_or([0, 0, 0]);
        let normal = facet(*corners);
        let len = dot(normal, normal).sqrt();
        let on_floor = normal[1] < 0.0 && corners.iter().all(|c| c[1].abs() < 1e-3);
        if len > 1e-12 && !on_floor {
            tris.push(Tri {
                corners: *corners,
                colour,
                normal: normal.map(|v| v / len),
            });
        }
    }
    let mut hits = Vec::new();
    for i in 0..tris.len() {
        for j in (i + 1)..tris.len() {
            let (a, b) = (&tris[i], &tris[j]);
            if a.colour == b.colour || dot(a.normal, b.normal) < 0.999 {
                continue;
            }
            let away: [f32; 3] = (0..3)
                .map(|k| b.corners[0][k] - a.corners[0][k])
                .collect::<Vec<_>>()
                .try_into()
                .unwrap_or([0.0; 3]);
            if dot(a.normal, away).abs() > 1e-3 {
                continue;
            }
            let drop = (0..3)
                .max_by(|&x, &y| {
                    a.normal[x]
                        .abs()
                        .partial_cmp(&a.normal[y].abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or(0);
            let axes: Vec<usize> = (0..3).filter(|&k| k != drop).collect();
            let proj = |t: &Tri| t.corners.map(|c| [c[axes[0]], c[axes[1]]]);
            let area = tri_overlap_2d(proj(a), proj(b));
            if area > min_area {
                hits.push(format!(
                    "triangles {i} {:?} and {j} {:?}: {area:.3} m^2 coplanar same-facing overlap",
                    a.colour, b.colour
                ));
            }
        }
    }
    hits
}
