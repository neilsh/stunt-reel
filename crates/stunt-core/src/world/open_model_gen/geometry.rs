//! Shared geometry for the open-model generators: a slab from its eight corners, in the
//! generators' unit-box coordinates, `y` up, with the palette shading of [`quad`].

use super::{OpenModelMesh, Paint, quad};

/// Append the closed hexahedron whose corner `corner(x_high, y_high, z_high)` sits where a
/// cuboid's would, its faces wound outward as [`cuboid`]'s even when `corner` mirrors the cuboid.
pub(in crate::world) fn hexahedron(
    mesh: &mut OpenModelMesh,
    corner: impl Fn(bool, bool, bool) -> [f32; 3],
    paint: Paint,
) {
    let p = |x: u8, y: u8, z: u8| corner(x == 1, y == 1, z == 1);
    let faces = [
        [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
        [p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
        [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
        [p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)],
        [p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)],
        [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
    ];
    // A corner map that mirrors the cuboid turns every face inward, so wind them back.
    let mirrored = faces.iter().map(|&f| quad_volume(f)).sum::<f32>() < 0.0;
    for [a, b, c, d] in faces {
        let corners = if mirrored { [a, d, c, b] } else { [a, b, c, d] };
        quad(mesh, corners, paint);
    }
}

/// Six times the signed volume between the origin and the quad `a b c d`, positive when it winds
/// counter-clockwise seen from the far side.
fn quad_volume([a, b, c, d]: [[f32; 3]; 4]) -> f32 {
    let triple = |[ax, ay, az]: [f32; 3], [bx, by, bz]: [f32; 3], [cx, cy, cz]: [f32; 3]| {
        ax * (by * cz - bz * cy) + ay * (bz * cx - bx * cz) + az * (bx * cy - by * cx)
    };
    triple(a, b, c) + triple(a, c, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAINT: Paint = Paint {
        base: 32,
        dim: 0,
        bright: 31,
    };

    #[test]
    fn a_hexahedron_faces_outward_even_when_mirrored() {
        let volume = |mesh: &OpenModelMesh| {
            let ones = mesh.triangles.iter();
            ones.map(|&([a, b, c], _)| quad_volume([a, b, c, a]))
                .sum::<f32>()
                / 6.0
        };
        let at = |high: bool| if high { 3.0 } else { 2.0 };
        for flip in [false, true] {
            let mut mesh = OpenModelMesh::default();
            hexahedron(&mut mesh, |x, y, z| [at(x != flip), at(y), at(z)], PAINT);
            assert!((volume(&mesh) - 1.0).abs() < 1e-4, "mirrored {flip}");
        }
    }
}
