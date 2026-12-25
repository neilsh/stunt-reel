//! A hull: the flat-faceted body of today's `push_hull`, mirrored about the centreline,
//! drawn with flat facets and no smoothing.

use stunt_core::world::Hull;

use crate::model::Model;
use crate::prelude::*;
use crate::solid::{Face, dot, facet};

use super::paint;
use super::surfaces::flat_model;

/// Appends one hull triangle to `solid`, unless it has no area.
fn push_tri(solid: &mut Solid, tri: [[f32; 3]; 3]) {
    let n = facet(tri);
    if dot(n, n) <= 1e-12 {
        return;
    }
    let base = u32::try_from(solid.verts.len()).unwrap_or(u32::MAX);
    solid.verts.extend(tri);
    solid.faces.push(Face {
        v: [base, base + 1, base + 2],
        smooth: false,
    });
}

/// The hull as a flat-faceted solid in `b`: both halves off the shared centreline
/// section, capped at the outer station when it has area.
#[must_use]
pub(super) fn hull_model(hull: &Hull, b: Box3) -> Model {
    let mut solid = Solid::default();
    if hull.stations.len() < 2 {
        return flat_model(solid, paint(hull.paint));
    }
    let sides: Vec<(f32, Vec<[[f32; 3]; 4]>)> = [-1.0f32, 1.0]
        .iter()
        .map(|&side| {
            let stations = hull
                .stations
                .iter()
                .map(|&[u, le, te, crest, top, bottom]| {
                    let x = 0.5 + side * u;
                    [
                        b.point_at([x, hull.edge, le]),
                        b.point_at([x, top, crest]),
                        b.point_at([x, hull.edge, te]),
                        b.point_at([x, bottom, crest]),
                    ]
                })
                .collect();
            (side, stations)
        })
        .collect();
    for (side, stations) in &sides {
        for pair in stations.windows(2) {
            let [back, front] = pair else { continue };
            let edges = back
                .iter()
                .zip(back.iter().cycle().skip(1))
                .zip(front.iter().zip(front.iter().cycle().skip(1)));
            for ((&a, &bb), (&d, &c)) in edges {
                let tris = if *side > 0.0 {
                    [[a, d, c], [a, c, bb]]
                } else {
                    [[a, bb, c], [a, c, d]]
                };
                for tri in tris {
                    push_tri(&mut solid, tri);
                }
            }
        }
    }
    let Some(&[_, le, te, crest, top, bottom]) = hull.stations.last() else {
        return flat_model(solid, paint(hull.paint));
    };
    let section = [
        (le, hull.edge),
        (crest, top),
        (te, hull.edge),
        (crest, bottom),
    ];
    let area: f32 = section
        .iter()
        .zip(section.iter().cycle().skip(1))
        .take(4)
        .map(|((z0, y0), (z1, y1))| z0 * y1 - z1 * y0)
        .sum();
    if area.abs() > 2.0 * f32::EPSILON {
        for (side, stations) in &sides {
            let Some([l, t, e, bb]) = stations.last() else {
                continue;
            };
            let tris = if *side > 0.0 {
                [[*l, *e, *t], [*l, *bb, *e]]
            } else {
                [[*l, *t, *e], [*l, *e, *bb]]
            };
            for tri in tris {
                push_tri(&mut solid, tri);
            }
        }
    }
    flat_model(solid, paint(hull.paint))
}
