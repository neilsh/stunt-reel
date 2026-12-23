//! The modern look's instanced draws of the world's repeated props (ADR 0060, amendment
//! 2026-12).
//!
//! Each frame [`WorldInstances`] takes the eligible un-baked props' slices out of the world
//! draw's base list before the stream stages it. Each shared mesh then draws once from the
//! arena, with one [`PropInstance`] a visible copy, and the vertex shader places the vertices
//! by the bake's own sum.

use std::ops::Range;

use stunt_core::contracts::{SodVertex, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE, arena_index};
use stunt_core::world::SharedMesh;

use crate::gouraud::GpuCorner;
use crate::mesh::GpuMeshSlice;
use crate::world_stream::WorldSource;

/// One visible copy of a shared mesh, as `PropInstance` in `mode13h.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct PropInstance {
    /// Where the shape's origin stands, before the ground height.
    pos: [f32; 3],
    /// The ground height, added to `y` after `pos`, as the bake adds it.
    base_y: f32,
    /// The copy's shape word, shape id + 1.
    prop_shape: u32,
    pad: [u32; 3],
}

const _: () = assert!(size_of::<PropInstance>() == 32, "PropInstance is 32 bytes");

const STRIDE: u64 = size_of::<PropInstance>() as u64;

/// Where one eligible mesh lies in the arena.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ArenaMesh {
    /// Added to each of its mesh-local indices.
    base_vertex: i32,
    /// Its triangle indices.
    indices: Range<u32>,
    /// Its outline indices.
    edges: Range<u32>,
}

/// Where each eligible mesh's vertices and indices go in the arena.
#[derive(Debug, Default)]
struct ArenaLayout {
    /// The vertices' count; the indices follow them in the buffer.
    vertices: u32,
    /// The indices' count: each mesh's triangles, then its outlines.
    indices: u32,
    /// One entry per shared mesh; `None` for a mesh that stays on the stream.
    meshes: Vec<Option<ArenaMesh>>,
}

/// Whether `mesh` may be instanced: it takes no depth from a rank sphere, and no vertex of it
/// is a line's or a disc's, so placing it moves positions and nothing else.
fn eligible(mesh: &SharedMesh) -> bool {
    mesh.rank_sphere.is_none()
        && mesh
            .vertices
            .iter()
            .all(|v| v.flags & (VERTEX_FLAG_LINE | VERTEX_FLAG_DISC) == 0)
}

impl ArenaLayout {
    /// The layout of the meshes `eligible` marks, `outlines` giving each one's outline indices.
    fn new(meshes: &[SharedMesh], outlines: &[Vec<u32>], eligible: &[bool]) -> Self {
        let mut layout = Self::default();
        for (at, mesh) in meshes.iter().enumerate() {
            let outline = outlines.get(at).map_or(&[][..], Vec::as_slice);
            let base_vertex = i32::try_from(layout.vertices).ok();
            let entry =
                base_vertex
                    .filter(|_| eligible.get(at) == Some(&true))
                    .map(|base_vertex| {
                        let start = layout.indices;
                        let edges = start.saturating_add(arena_index(mesh.indices.len()));
                        layout.indices = edges.saturating_add(arena_index(outline.len()));
                        layout.vertices = layout
                            .vertices
                            .saturating_add(arena_index(mesh.vertices.len()));
                        ArenaMesh {
                            base_vertex,
                            indices: start..edges,
                            edges: edges..layout.indices,
                        }
                    });
            layout.meshes.push(entry);
        }
        layout
    }

    /// The bytes the indices start at.
    fn index_offset(&self) -> u64 {
        u64::from(self.vertices).saturating_mul(size_of::<SodVertex>() as u64)
    }

    /// The bytes its buffer takes.
    fn bytes(&self) -> u64 {
        self.index_offset()
            .saturating_add(u64::from(self.indices).saturating_mul(size_of::<u32>() as u64))
    }
}

/// The instances of one mesh: `count` of [`PropBatches::instances`] from `first`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PropGroup {
    /// The shared mesh, as an index into the world's.
    mesh: u32,
    /// The first of its instances.
    first: u32,
    /// How many it has.
    count: u32,
}

/// One frame's instances, grouped by mesh.
#[derive(Debug, Default)]
struct PropBatches {
    /// The instances, each group's together and in the walk's order.
    instances: Vec<PropInstance>,
    /// The groups, in the order the walk first meets each mesh.
    groups: Vec<PropGroup>,
    /// Scratch: each mesh's group, plus 1; 0 while it has none.
    group_of: Vec<u32>,
    /// Scratch: the taken slices' groups and instances, in walk order.
    taken: Vec<(u32, PropInstance)>,
    /// Scratch: the slices that stay.
    kept: Vec<GpuMeshSlice>,
}

impl PropBatches {
    /// Empties the frame's instances.
    fn clear(&mut self) {
        self.instances.clear();
        self.groups.clear();
        self.taken.clear();
        self.kept.clear();
        self.group_of.fill(0);
    }

    /// Takes every slice of `base` that is an un-baked node's, of a mesh `eligible` marks, out
    /// of it, keeping the order of the rest, and groups the taken nodes' instances by mesh,
    /// replacing the last frame's.
    ///
    /// When more than `most` slices would be taken, `base` is left whole and there are no
    /// instances.
    fn partition(
        &mut self,
        source: &WorldSource<'_>,
        eligible: &[bool],
        most: usize,
        base: &mut Vec<GpuMeshSlice>,
    ) {
        self.clear();
        self.group_of.resize(eligible.len(), 0);
        for &slice in base.iter() {
            let Some((node, mesh)) = taken_node(source, eligible, slice) else {
                self.kept.push(slice);
                continue;
            };
            let Some(group_of) = self.group_of.get_mut(node.0 as usize) else {
                self.kept.push(slice);
                continue;
            };
            if *group_of == 0 {
                self.groups.push(PropGroup {
                    mesh: node.0,
                    first: 0,
                    count: 0,
                });
                *group_of = arena_index(self.groups.len());
            }
            let at = group_of.saturating_sub(1);
            if let Some(group) = self.groups.get_mut(at as usize) {
                group.count = group.count.saturating_add(1);
            }
            self.taken.push((at, mesh));
        }
        if self.taken.is_empty() || self.taken.len() > most {
            self.clear();
            return;
        }
        std::mem::swap(base, &mut self.kept);
        // Each group's `first`, then its `count` again as it fills.
        let mut first = 0u32;
        for group in &mut self.groups {
            group.first = first;
            first = first.saturating_add(group.count);
            group.count = 0;
        }
        self.instances
            .resize(self.taken.len(), PropInstance::default());
        for &(at, instance) in &self.taken {
            let Some(group) = self.groups.get_mut(at as usize) else {
                continue;
            };
            let slot = group.first.saturating_add(group.count) as usize;
            if let Some(slot) = self.instances.get_mut(slot) {
                *slot = instance;
                group.count = group.count.saturating_add(1);
            }
        }
    }
}

/// The mesh index and instance of `slice` when it is drawn instanced: an un-baked node's
/// whole base slice, of a mesh `eligible` marks.
fn taken_node(
    source: &WorldSource<'_>,
    eligible: &[bool],
    slice: GpuMeshSlice,
) -> Option<((u32,), PropInstance)> {
    if slice.is_decal {
        return None;
    }
    let node = source.unbaked_node(slice)?;
    if eligible.get(node.mesh as usize) != Some(&true) {
        return None;
    }
    let mesh = source.unbaked.meshes.get(node.mesh as usize)?;
    let instance = PropInstance {
        pos: node.pos,
        base_y: node.base_y,
        prop_shape: u32::from(mesh.shape).saturating_add(1),
        pad: [0; 3],
    };
    Some(((node.mesh,), instance))
}

/// The eligible meshes, uploaded once.
#[derive(Debug)]
struct Arena {
    /// The vertices, then from `index_offset` the indices.
    buffer: wgpu::Buffer,
    index_offset: u64,
    meshes: Vec<Option<ArenaMesh>>,
    /// The zeroed corner at binding 0 (`gouraud_corners`), which no prop vertex reads.
    no_corner: wgpu::Buffer,
}

impl Arena {
    fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: &WorldSource<'_>,
        layout: ArenaLayout,
    ) -> Self {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_prop_arena"),
            size: layout.bytes(),
            usage: wgpu::BufferUsages::VERTEX
                | wgpu::BufferUsages::INDEX
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_offset = layout.index_offset();
        let index_at = |index: u32| {
            index_offset.saturating_add(u64::from(index).saturating_mul(size_of::<u32>() as u64))
        };
        let meshes = source.unbaked.meshes.iter().zip(&layout.meshes);
        for ((mesh, entry), outline) in meshes.zip(&source.unbaked_slices.outlines) {
            let Some(entry) = entry else {
                continue;
            };
            let vertex_at = u64::try_from(entry.base_vertex)
                .unwrap_or_default()
                .saturating_mul(size_of::<SodVertex>() as u64);
            queue.write_buffer(&buffer, vertex_at, bytemuck::cast_slice(&mesh.vertices));
            queue.write_buffer(
                &buffer,
                index_at(entry.indices.start),
                bytemuck::cast_slice(&mesh.indices),
            );
            queue.write_buffer(
                &buffer,
                index_at(entry.edges.start),
                bytemuck::cast_slice(outline),
            );
        }
        let no_corner = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_prop_no_corner"),
            size: size_of::<GpuCorner>() as u64,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        Self {
            buffer,
            index_offset,
            meshes: layout.meshes,
            no_corner,
        }
    }
}

/// The instance buffer and the bind group that shows it.
#[derive(Debug)]
struct InstanceBuffer {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

/// One world's arena, the frame's instances and their buffer.
#[derive(Debug)]
pub(crate) struct WorldInstances {
    /// Which shared meshes may be instanced.
    eligible: Vec<bool>,
    /// Uploaded at the first frame with a prop to instance, so a run that has none spends no
    /// memory on it.
    arena: Option<Arena>,
    layout: wgpu::BindGroupLayout,
    instances: Option<InstanceBuffer>,
    /// The most bytes the instance buffer may hold, a whole number of instances.
    limit: u64,
    batches: PropBatches,
}

impl WorldInstances {
    /// The instancer of `source`'s eligible meshes, bound through `layout`; `None` when no
    /// mesh is eligible.
    pub(crate) fn new(
        device: &wgpu::Device,
        source: &WorldSource<'_>,
        layout: &wgpu::BindGroupLayout,
    ) -> Option<Self> {
        let eligible: Vec<bool> = source.unbaked.meshes.iter().map(eligible).collect();
        if !eligible.contains(&true) {
            return None;
        }
        let limits = device.limits();
        let limit = limits
            .max_storage_buffer_binding_size
            .min(limits.max_buffer_size);
        Some(Self {
            eligible,
            arena: None,
            layout: layout.clone(),
            instances: None,
            limit: limit - limit % STRIDE,
            batches: PropBatches::default(),
        })
    }

    /// Takes the eligible props out of `base` and writes their instances, replacing the last
    /// frame's. `base` is left whole when they pass the device's storage binding limit, or when
    /// the arena passes its buffer limit, which is reported once and turns instancing off.
    #[expect(
        clippy::print_stderr,
        reason = "the renderer has no logger; a path switched off must show in the run's output"
    )]
    pub(crate) fn partition(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: &WorldSource<'_>,
        base: &mut Vec<GpuMeshSlice>,
    ) {
        self.batches.clear();
        if self.arena.is_none()
            && base
                .iter()
                .any(|&slice| taken_node(source, &self.eligible, slice).is_some())
        {
            let layout = ArenaLayout::new(
                &source.unbaked.meshes,
                &source.unbaked_slices.outlines,
                &self.eligible,
            );
            let max = device.limits().max_buffer_size;
            if layout.bytes() > max {
                eprintln!(
                    "[stuntreel] the {} B prop arena passes the device's {max} B buffer limit; \
                     instancing is off",
                    layout.bytes()
                );
                self.eligible.fill(false);
                return;
            }
            self.arena = Some(Arena::upload(device, queue, source, layout));
        }
        let most = usize::try_from(self.limit / STRIDE).unwrap_or(usize::MAX);
        self.batches.partition(source, &self.eligible, most, base);
        self.upload_instances(device, queue);
    }

    /// Writes the frame's instances, growing the buffer to the next power of two that holds
    /// them; it never shrinks.
    fn upload_instances(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let Some(arena) = &self.arena else {
            return;
        };
        if self.batches.instances.is_empty() {
            return;
        }
        let bytes: &[u8] = bytemuck::cast_slice(&self.batches.instances);
        let needed = bytes.len() as u64;
        if self
            .instances
            .as_ref()
            .is_none_or(|i| i.buffer.size() < needed)
        {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("stunt_prop_instances"),
                size: needed.next_power_of_two().min(self.limit),
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("stunt_prop_instances"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: arena.no_corner.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 5,
                        resource: buffer.as_entire_binding(),
                    },
                ],
            });
            self.instances = Some(InstanceBuffer { buffer, bind_group });
        }
        if let Some(instances) = &self.instances {
            queue.write_buffer(&instances.buffer, 0, bytes);
        }
    }

    /// Drops the frame's instances, so nothing draws.
    pub(crate) fn clear(&mut self) {
        self.batches.clear();
    }

    /// Whether the frame draws no instance.
    pub(crate) fn is_empty(&self) -> bool {
        self.batches.instances.is_empty()
    }

    /// Draws each group's triangles, one instance a copy; the fill pipeline and groups 0 to 2
    /// must be set, and group 3 is set here.
    pub(crate) fn draw_fills(&self, rpass: &mut wgpu::RenderPass<'_>) {
        self.draw(rpass, |mesh| mesh.indices.clone(), 1);
    }

    /// Draws each group's outlines in `stamps` brush stamps (`camera::edge_brush_instances`),
    /// stamp `k` of copy `n` as instance `k * len + n`, `len` the instances the buffer holds,
    /// as `vs_modern_edge_instanced` reads `instance_index`.
    pub(crate) fn draw_edges(&self, rpass: &mut wgpu::RenderPass<'_>, stamps: u32) {
        self.draw(rpass, |mesh| mesh.edges.clone(), stamps);
    }

    fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        range: impl Fn(&ArenaMesh) -> Range<u32>,
        stamps: u32,
    ) {
        let (false, Some(arena), Some(instances)) = (self.is_empty(), &self.arena, &self.instances)
        else {
            return;
        };
        let len = u32::try_from(instances.buffer.size() / STRIDE).unwrap_or(u32::MAX);
        rpass.set_bind_group(3, &instances.bind_group, &[]);
        rpass.set_vertex_buffer(0, arena.buffer.slice(..arena.index_offset));
        rpass.set_index_buffer(
            arena.buffer.slice(arena.index_offset..),
            wgpu::IndexFormat::Uint32,
        );
        for group in &self.batches.groups {
            let Some(Some(mesh)) = arena.meshes.get(group.mesh as usize) else {
                continue;
            };
            let indices = range(mesh);
            if indices.is_empty() {
                continue;
            }
            for stamp in 0..stamps {
                let first = stamp.saturating_mul(len).saturating_add(group.first);
                let end = first.saturating_add(group.count);
                rpass.draw_indexed(indices.clone(), mesh.base_vertex, first..end);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use stunt_core::contracts::NodeId;
    use stunt_core::world::{UnbakedNode, UnbakedProps};

    use super::*;
    use crate::mesh::UnbakedSlices;

    fn mesh(shape: u16, flags: u8, rank_sphere: bool) -> SharedMesh {
        let vertex = SodVertex {
            position: [0.0; 3],
            normal: [0.0, 0.0, 1.0],
            palette_index: 1,
            flags,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        SharedMesh {
            shape,
            vertices: vec![vertex; 3],
            indices: vec![0, 1, 2],
            rank_sphere: rank_sphere.then_some(([0.0; 3], 1.0)),
        }
    }

    /// Meshes 0 and 1 are eligible; 2 has a rank sphere, 3 a line and 4 a disc.
    fn meshes() -> Vec<SharedMesh> {
        vec![
            mesh(10, 0, false),
            mesh(11, 0, false),
            mesh(12, 0, true),
            mesh(13, VERTEX_FLAG_LINE, false),
            mesh(14, VERTEX_FLAG_DISC, false),
        ]
    }

    fn slice(at: u32, is_decal: bool) -> GpuMeshSlice {
        GpuMeshSlice {
            index_offset: at,
            index_count: 3,
            is_decal,
            edge_offset: at,
            edge_count: 6,
        }
    }

    /// One un-baked node for each of `of`, its slice numbered from 100, `pos.x` its place, and
    /// the slice at place `decal` a decal's.
    fn world(of: &[u32], decal: Option<usize>) -> (UnbakedProps, UnbakedSlices) {
        let meshes = meshes();
        let nodes = (0u16..)
            .zip(of)
            .map(|(at, &mesh)| UnbakedNode {
                node: NodeId(u32::from(at)),
                mesh,
                pos: [f32::from(at), 5.1, 0.0],
                base_y: 0.1,
                rank_sphere_at: 0,
            })
            .collect();
        let slices = (0u32..)
            .zip(of)
            .map(|(at, _)| (slice(100 + at * 3, Some(at as usize) == decal), at))
            .collect();
        let outlines = vec![vec![0, 1, 1, 2, 2, 0]; meshes.len()];
        (
            UnbakedProps { meshes, nodes },
            UnbakedSlices { outlines, slices },
        )
    }

    fn source<'a>(unbaked: &'a UnbakedProps, slices: &'a UnbakedSlices) -> WorldSource<'a> {
        WorldSource {
            vertices: &[],
            apex: None,
            rank_spheres: &[],
            indices: &[],
            edges: &[],
            prop_runs: &[],
            terrain: &[],
            unbaked,
            unbaked_slices: slices,
        }
    }

    fn eligibility(meshes: &[SharedMesh]) -> Vec<bool> {
        meshes.iter().map(eligible).collect()
    }

    #[test]
    fn ranked_line_and_disc_meshes_stay_out_of_the_arena() {
        let (props, slices) = world(&[], None);
        let marks = eligibility(&props.meshes);
        assert_eq!(marks, [true, true, false, false, false]);
        let layout = ArenaLayout::new(&props.meshes, &slices.outlines, &marks);
        assert_eq!((layout.vertices, layout.indices), (6, 18));
        assert_eq!(
            layout.meshes[1],
            Some(ArenaMesh {
                base_vertex: 3,
                indices: 9..12,
                edges: 12..18,
            })
        );
        assert!(layout.meshes[2..].iter().all(Option::is_none));
    }

    #[test]
    fn partition_keeps_the_rest_in_order_and_groups_in_first_met_order() {
        // Node 6 is a decal of an eligible mesh; the slice at 0 is a baked one.
        let (props, slices) = world(&[1, 2, 0, 3, 1, 4, 0, 0], Some(6));
        let source = source(&props, &slices);
        let marks = eligibility(&props.meshes);
        let mut base: Vec<GpuMeshSlice> = std::iter::once(slice(0, false))
            .chain(slices.slices.iter().map(|&(s, _)| s))
            .collect();
        let walk = base.clone();
        let mut batches = PropBatches::default();
        // A second frame must give what the first did.
        for _ in 0..2 {
            base.clone_from(&walk);
            batches.partition(&source, &marks, usize::MAX, &mut base);
            let kept: Vec<u32> = base.iter().map(|s| s.index_offset).collect();
            assert_eq!(kept, [0, 103, 109, 115, 118]);
            assert_eq!(
                batches.groups,
                [
                    PropGroup {
                        mesh: 1,
                        first: 0,
                        count: 2
                    },
                    PropGroup {
                        mesh: 0,
                        first: 2,
                        count: 2
                    },
                ]
            );
            let drawn: Vec<(f32, u32)> = batches
                .instances
                .iter()
                .map(|i| (i.pos[0], i.prop_shape))
                .collect();
            assert_eq!(drawn, [(0.0, 12), (4.0, 12), (2.0, 11), (7.0, 11)]);
            assert_eq!(base.len() + batches.instances.len(), walk.len());
        }
    }

    #[test]
    fn a_frame_over_the_limit_is_left_whole() {
        let (props, slices) = world(&[0, 0, 2], None);
        let source = source(&props, &slices);
        let marks = eligibility(&props.meshes);
        let walk: Vec<GpuMeshSlice> = slices.slices.iter().map(|&(s, _)| s).collect();
        let mut batches = PropBatches::default();
        let mut base = walk.clone();
        batches.partition(&source, &marks, 1, &mut base);
        assert_eq!(base, walk);
        assert!(batches.instances.is_empty() && batches.groups.is_empty());
        batches.partition(&source, &marks, 2, &mut base);
        assert_eq!((base.len(), batches.instances.len()), (1, 2));
    }
}
