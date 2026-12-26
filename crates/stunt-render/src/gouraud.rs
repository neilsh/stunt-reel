//! Gouraud polygons of per-frame shapes filled by `PLAYONE`'s edge walk
//! (`stunt_core::sod::gouraud`, `research/playone-exe/terrain-shade.md` section 6).
//!
//! Each Gouraud polygon of a shape ([`SodModelIr::gouraud`]) gets its own copy of its
//! corners, so every vertex of its fan names it, and one [`GpuCorner`] per corner in the
//! shape's corner buffer (`@group(3)`). A copied vertex carries `corner + 1` in the second
//! stream's shape word, unused on a shape's vertices ([`crate::mesh::ApexVertex`]); the
//! vertex stage reads its corner's 8.8 shade, and the fragment stage walks the polygon's
//! corners; an actor of our own shape is not walked (`ModelUniform::unplaced`). The world keeps its fan and its shared vertices (#1278;
//! `docs/adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md`).

use stunt_core::contracts::{SodModelIr, arena_index};

use crate::outline::{Outlined, outlined_with_words};
use crate::renderer::Look;

/// One corner of a Gouraud polygon in a shape's corner buffer, as `mode13h.wgsl`'s
/// `GouraudCorner` reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct GpuCorner {
    /// The corner's position in the shape's frame; `w` its vertex's
    /// [`SodVertex::floor_bias`](stunt_core::contracts::SodVertex::floor_bias).
    pub(crate) position: [f32; 4],
    /// `x` the corner's 8.8 shade in its low half and, in its high half, the polygon's
    /// [`flat`](stunt_core::contracts::GouraudPolygon::flat) index plus 1, 0 for none; `y` the
    /// polygon's first corner in the buffer; `z` its corner count; `w` its authored normal ([`GouraudPolygon::normals`]) as WGSL's
    /// `pack4x8snorm` packs it, 0 when it has none. Only the modern look reads `w`.
    ///
    /// [`GouraudPolygon::normals`]: stunt_core::contracts::GouraudPolygon::normals
    pub(crate) info: [u32; 4],
}

/// A shape with its Gouraud polygons given corners of their own ([`walked`]).
#[derive(Debug, Clone)]
pub(crate) struct Walked {
    /// The shape, each walked polygon's fan pointed at its own corners, appended after the
    /// shape's vertices.
    pub(crate) ir: SodModelIr,
    /// One shape word per vertex of `ir`: `corner + 1` for a polygon's own corner, 0 for any
    /// other vertex; empty when no polygon was walked.
    pub(crate) word: Vec<u32>,
    /// The corner buffer, polygon after polygon; empty when no polygon was walked.
    pub(crate) corners: Vec<GpuCorner>,
}

/// `ir` with each of its Gouraud polygons given its own corners; `ir` unchanged, with no
/// words or corners, for a shape with none.
///
/// The copies are appended, so the vertex count grows and the index count does not. A
/// rank sphere covering every vertex is stretched over the copies, which then take their
/// depth from it as their originals do.
#[must_use]
pub(crate) fn walked(ir: &SodModelIr) -> Walked {
    if ir.gouraud.is_empty() {
        return Walked {
            ir: ir.clone(),
            word: Vec::new(),
            corners: Vec::new(),
        };
    }
    let mut out = ir.clone();
    let shared = arena_index(ir.vertices.len());
    let mut word = vec![0u32; ir.vertices.len()];
    let mut corners = Vec::new();
    for polygon in &ir.gouraud {
        let count = polygon.corners.len();
        let fan = polygon.indices.start as usize..polygon.indices.end as usize;
        let (Some(slots), true) = (
            out.indices.get_mut(fan),
            polygon.values.len() == count && count >= 3,
        ) else {
            continue;
        };
        // count is at least 3, and `slots` is a Vec<u32>, so its length is far below usize::MAX / 3.
        if slots.len() != 3 * (count - 2) {
            continue;
        }
        let flat = polygon.flat.map_or(0, |index| (u32::from(index) + 1) << 16);
        let first = arena_index(corners.len());
        let base = arena_index(out.vertices.len());
        for (k, (&corner, &value)) in polygon.corners.iter().zip(&polygon.values).enumerate() {
            let Some(&vertex) = ir.vertices.get(corner as usize) else {
                continue;
            };
            let normal = polygon.normals.get(k).map_or(0, |&n| pack_snorm8(n));
            out.vertices.push(vertex);
            let shade_word = u32::from(value) | flat;
            word.push(first.saturating_add(arena_index(k)).saturating_add(1));
            let [x, y, z] = vertex.position;
            corners.push(GpuCorner {
                position: [x, y, z, vertex.floor_bias],
                info: [shade_word, first, arena_index(count), normal],
            });
        }
        // The fan the decoder laid down, (0, 1, 2), (0, 2, 3), ..., over the copies.
        for (i, triangle) in slots.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            let i = arena_index(i);
            *triangle = [
                base,
                base.saturating_add(i).saturating_add(1),
                base.saturating_add(i).saturating_add(2),
            ];
        }
    }
    for sphere in &mut out.rank_spheres {
        if sphere.vertices.end == shared {
            sphere.vertices.end = arena_index(out.vertices.len());
        }
    }
    out.gouraud.clear();
    Walked {
        ir: out,
        word,
        corners,
    }
}

/// `n` as WGSL's `pack4x8snorm(vec4(n, 0))` packs it: each component clamped to -1..=1,
/// times 127, rounded half up (`floor(x + 0.5)`), one byte each from the low end.
fn pack_snorm8(n: [f32; 3]) -> u32 {
    let [x, y, z] = n.map(|c| {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "clamped to -127..=127, inside i8"
        )]
        let b = (c.clamp(-1.0, 1.0) * 127.0 + 0.5).floor() as i8;
        u32::from(b.to_le_bytes()[0])
    });
    x | (y << 8) | (z << 16)
}

/// `ir`, a shape the renderer places per frame, [`walked`] and outlined for `look`, with its
/// corner buffer.
#[must_use]
pub(crate) fn outlined_shape(ir: &SodModelIr, look: Look) -> (Outlined, Vec<GpuCorner>) {
    let w = walked(ir);
    (outlined_with_words(&w.ir, &w.word, look), w.corners)
}

/// A storage buffer holding `corners` (one zeroed corner when empty, since a binding cannot
/// be empty) and its `@group(3)` bind group under `layout`.
pub(crate) fn corner_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    corners: &[GpuCorner],
) -> (wgpu::Buffer, wgpu::BindGroup) {
    let zero = [GpuCorner::default()];
    let contents: &[GpuCorner] = if corners.is_empty() { &zero } else { corners };
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("stunt_gouraud_corners"),
        size: size_of_val(contents) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: true,
    });
    {
        #[expect(
            clippy::expect_used,
            reason = "a buffer created mapped maps its whole range"
        )]
        let mut mapped = buffer
            .slice(..)
            .get_mapped_range_mut()
            .expect("a buffer created mapped maps its whole range");
        mapped.copy_from_slice(bytemuck::cast_slice(contents));
    }
    buffer.unmap();
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("stunt_gouraud_corners_group"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    });
    (buffer, bind_group)
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::contracts::{GouraudPolygon, NodeKind, SodVertex, VisibilityCondition};

    fn vertex(x: f32, palette_index: u8) -> SodVertex {
        SodVertex {
            position: [x, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            palette_index,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        }
    }

    /// A pentagon fanned from corner 0, its corners welded into vertices 0..5.
    fn pentagon() -> SodModelIr {
        let mut ir = SodModelIr::new("PENTA");
        ir.vertices = (0..5u8).map(|i| vertex(f32::from(i), 16 + i)).collect();
        ir.indices = vec![0, 1, 2, 0, 2, 3, 0, 3, 4];
        ir.allocate_node(
            "BASE",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 5,
                index_offset: 0,
                index_count: 9,
                is_decal: false,
            },
        );
        ir.gouraud.push(GouraudPolygon {
            corners: vec![0, 1, 2, 3, 4],
            values: vec![0x1000, 0x1140, 0x1280, 0x13C0, 0x1400],
            normals: Vec::new(),
            flat: None,
            indices: 0..9,
        });
        ir
    }

    #[test]
    fn a_shape_without_gouraud_polygons_is_left_as_decoded() {
        let mut ir = pentagon();
        ir.gouraud.clear();
        let w = walked(&ir);
        assert_eq!(w.ir, ir);
        assert!(w.word.is_empty() && w.corners.is_empty());
    }

    #[test]
    fn a_walked_polygon_draws_its_own_corners_numbered_in_its_words() {
        let mut ir = pentagon();
        ir.vertices[3].floor_bias = 0.75;
        let w = walked(&ir);
        assert_eq!(w.ir.vertices.len(), 10);
        assert_eq!(w.ir.indices, vec![5, 6, 7, 5, 7, 8, 5, 8, 9]);
        assert_eq!(w.word, vec![0, 0, 0, 0, 0, 1, 2, 3, 4, 5]);
        assert_eq!(w.corners.len(), 5);
        assert_eq!(w.corners[3].info, [0x13C0, 0, 5, 0]);
        assert_eq!(w.corners[3].position, [3.0, 0.0, 0.0, 0.75]);
        assert!(w.ir.gouraud.is_empty());
    }

    #[test]
    fn a_corner_carries_its_normal_packed_as_wgsl_unpacks_it() {
        let mut ir = pentagon();
        ir.gouraud[0].normals = vec![[0.0, 0.0, 1.0], [1.0, -1.0, 0.5], [0.0; 3], [0.0; 3]];
        let w = walked(&ir);
        assert_eq!(w.corners[0].info[3], 0x007F_0000);
        // 127, -127 (0x81) and 63.5 rounded half up (64).
        assert_eq!(w.corners[1].info[3], 0x0040_817F);
        // A corner past the normals listed has none.
        assert_eq!(w.corners[4].info[3], 0);
    }

    #[test]
    fn a_rank_sphere_over_every_vertex_covers_the_copies() {
        let mut ir = pentagon();
        ir.rank_spheres.push(stunt_core::contracts::RankSphere {
            vertices: 0..5,
            centre: [2.0, 0.0, 0.0],
            radius: 2.0,
        });
        assert_eq!(walked(&ir).ir.rank_spheres[0].vertices, 0..10);
    }

    /// The walk rewrites a fan's triangles in place, so a painted shape's places still name
    /// each triangle's polygon.
    #[test]
    fn walking_keeps_a_painted_shapes_places() {
        let mut ir = pentagon();
        ir.gouraud.push(GouraudPolygon {
            corners: vec![0, 1, 2, 3, 4],
            values: vec![0x1000; 5],
            normals: Vec::new(),
            flat: None,
            indices: 0..9,
        });
        let paint = stunt_core::contracts::ListPaint {
            places: vec![3, 3, 3],
            sorts: Vec::new(),
        };
        ir.paint = Some(paint.clone());
        let w = walked(&ir).ir;
        assert_eq!(w.indices.len(), ir.indices.len());
        assert_eq!(w.paint, Some(paint));
    }
}
