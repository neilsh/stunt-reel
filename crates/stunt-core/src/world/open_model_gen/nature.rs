//! Generators for the scenery families of issue #1928 step 7 beyond buildings: flat ground pieces
//! and standing scenery, each in a unit box.

use super::geometry::hexahedron;
use super::{OpenModelMesh, Paint, tri};

#[cfg(test)]
/// The solid generators: standing scenery.
pub(super) const SOLID: &[&str] = &["hill:peak:olive", "hill:corner:olive", "mound:fairway"];

const GRASS_HILL: Paint = Paint {
    base: 192,
    dim: 1,
    bright: 7,
};
const OLIVE_HILL: Paint = Paint {
    base: 176,
    dim: 1,
    bright: 7,
};
/// Towel stripes (issue #2056): the red ramp, unshaded.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    Some(match name {
        "hill:peak:olive" => hill_peak(OLIVE_HILL),
        "hill:corner:olive" => hill_corner(OLIVE_HILL),
        "mound:fairway" => mound(GRASS_HILL),
        _ => return None,
    })
}

/// Appends triangle `abc` wound to face away from `inside`.
fn tri_out(mesh: &mut OpenModelMesh, [a, b, c]: [[f32; 3]; 3], inside: [f32; 3], paint: Paint) {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let out = n[0] * (a[0] - inside[0]) + n[1] * (a[1] - inside[1]) + n[2] * (a[2] - inside[2]);
    if out >= 0.0 {
        tri(mesh, a, b, c, paint);
    } else {
        tri(mesh, a, c, b, paint);
    }
}

/// A mound in the unit box: from the floor's edge up a bulging ring to a peak at the top's centre,
/// for the hills films fly over the empty corners of (issue #1966).
fn hill_peak(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let apex = [0.5, 1.0, 0.5];
    let inside = [0.5, 0.25, 0.5];
    let around = |k: usize, r: f32, y: f32| {
        let a = std::f32::consts::FRAC_PI_4 * k as f32;
        // The floor ring reaches the box's corners; higher rings are round.
        let (c, s) = (a.cos(), a.sin());
        let scale = if y == 0.0 {
            1.0 / c.abs().max(s.abs())
        } else {
            1.0
        };
        [0.5 + r * c * scale, y, 0.5 + r * s * scale]
    };
    let rings = [(0.5, 0.0), (0.32, 0.5)];
    for k in 0..8 {
        let (lo, lo2) = (
            around(k, rings[0].0, rings[0].1),
            around(k.wrapping_add(1), rings[0].0, rings[0].1),
        );
        let (hi, hi2) = (
            around(k, rings[1].0, rings[1].1),
            around(k.wrapping_add(1), rings[1].0, rings[1].1),
        );
        tri_out(&mut mesh, [lo, lo2, hi2], inside, paint);
        tri_out(&mut mesh, [lo, hi2, hi], inside, paint);
        tri_out(&mut mesh, [hi, hi2, apex], inside, paint);
        tri_out(
            &mut mesh,
            [lo, lo2, [0.5, 0.0, 0.5]],
            [0.5, 0.5, 0.5],
            paint,
        );
    }
    mesh
}

/// A corner slope in the unit box: a tetrahedron over the floor triangle at the low-`x`, low-`z`
/// corner, its edge up that corner (issue #1966); `yaw` turns it to the shape's corner.
fn hill_corner(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (o, x, z, top) = (
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
    );
    let inside = [0.2, 0.2, 0.2];
    let mid = |p: [f32; 3], q: [f32; 3]| {
        [
            p[0].midpoint(q[0]),
            p[1].midpoint(q[1]),
            p[2].midpoint(q[2]),
        ]
    };
    for [a, b, c] in [[o, x, z], [o, x, top], [o, z, top], [x, z, top]] {
        // Each face in four, so the slope shades and clips like the other hills.
        let (ab, bc, ca) = (mid(a, b), mid(b, c), mid(c, a));
        for face in [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]] {
            tri_out(&mut mesh, face, inside, paint);
        }
    }
    mesh
}

/// A low grassy hump over the whole box, its top a third of the footprint: a raised fairway.
fn mound(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    hexahedron(
        &mut mesh,
        |i, j, k| {
            let lo = if j { 0.33 } else { 0.0 };
            let hi = if j { 0.67 } else { 1.0 };
            [
                if i { hi } else { lo },
                if j { 1.0 } else { 0.0 },
                if k { hi } else { lo },
            ]
        },
        paint,
    );
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_has_a_mesh() {
        for &name in SOLID {
            let mesh = mesh(name).expect(name);
            assert!(!mesh.triangles.is_empty(), "{name}");
        }
    }

    #[test]
    fn the_mound_peaks_inside_its_box() {
        let mesh = mesh("mound:fairway").expect("mound:fairway");
        for (corners, _) in &mesh.triangles {
            for c in corners {
                assert!(c.iter().all(|v| (0.0..=1.0).contains(v)), "{c:?}");
                if c[1] > 1.0 - 1e-6 {
                    assert!((0.3..=0.7).contains(&c[0]) && (0.3..=0.7).contains(&c[2]));
                }
            }
        }
    }
}
