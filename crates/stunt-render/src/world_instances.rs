//! The #2263 pilot's instanced draws of the world's shared props (branch only).
//!
//! [`WorldInstances`] holds the meshes a shared prop may be instanced from, uploaded once
//! (the arena), and each frame takes those props' slices out of the world draw's base list
//! before the stream stages it. Each shared mesh then draws once, with one [`PropInstance`] a
//! visible copy, and the vertex shader places the vertices by the bake's own sum.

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
    pub pos: [f32; 3],
    /// The ground height, added to `y` after `pos`, as the bake adds it.
    pub base_y: f32,
    /// The copy's shape word, shape id + 1.
    pub prop_shape: u32,
    pad: [u32; 3],
}

const _: () = assert!(size_of::<PropInstance>() == 32, "PropInstance is 32 bytes");

/// Where one eligible mesh lies in the arena.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ArenaMesh {
    /// Added to each of its mesh-local indices.
    pub base_vertex: i32,
    /// Its triangle indices.
    pub indices: Range<u32>,
    /// Its outline indices.
    pub edges: Range<u32>,
}

/// The arena's contents before upload.
#[derive(Debug, Default)]
pub(crate) struct ArenaPlan {
    /// Every eligible mesh's vertices, back to back.
    pub vertices: Vec<SodVertex>,
    /// Every eligible mesh's triangle indices, then every one's outline indices.
    pub indices: Vec<u32>,
    /// One entry per shared mesh; `None` for a mesh that stays on the stream.
    pub meshes: Vec<Option<ArenaMesh>>,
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

impl ArenaPlan {
    /// The arena of `meshes`, `outlines` giving each one's outline indices.
    pub(crate) fn new(meshes: &[SharedMesh], outlines: &[Vec<u32>]) -> Self {
        let mut plan = Self::default();
        let mut picked = Vec::new();
        for (mesh, outline) in meshes.iter().zip(outlines) {
            let base_vertex = i32::try_from(plan.vertices.len()).ok();
            let Some(base_vertex) = base_vertex.filter(|_| eligible(mesh)) else {
                picked.push(None);
                continue;
            };
            plan.vertices.extend_from_slice(&mesh.vertices);
            picked.push(Some((base_vertex, mesh, outline)));
        }
        let mut triangles = Vec::with_capacity(picked.len());
        for &(_, mesh, _) in picked.iter().flatten() {
            let start = arena_index(plan.indices.len());
            plan.indices.extend_from_slice(&mesh.indices);
            triangles.push(start..arena_index(plan.indices.len()));
        }
        let mut triangles = triangles.into_iter();
        for pick in picked {
            let entry = pick.and_then(|(base_vertex, _, outline)| {
                let start = arena_index(plan.indices.len());
                plan.indices.extend_from_slice(outline);
                Some(ArenaMesh {
                    base_vertex,
                    indices: triangles.next()?,
                    edges: start..arena_index(plan.indices.len()),
                })
            });
            plan.meshes.push(entry);
        }
        plan.meshes.resize(meshes.len(), None);
        plan
    }

    /// The bytes its buffer takes.
    pub(crate) fn bytes(&self) -> u64 {
        (size_of_val(self.vertices.as_slice()) + size_of_val(self.indices.as_slice())) as u64
    }
}

/// The instances of one mesh: `count` of [`PropBatches::instances`] from `first`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PropGroup {
    /// The shared mesh, as an index into the world's.
    pub mesh: u32,
    /// The first of its instances.
    pub first: u32,
    /// How many it has.
    pub count: u32,
}

/// One frame's instances, grouped by mesh.
#[derive(Debug, Default)]
pub(crate) struct PropBatches {
    /// The instances, each group's together and in the walk's order.
    pub instances: Vec<PropInstance>,
    /// The groups, in the order the walk first meets each mesh.
    pub groups: Vec<PropGroup>,
    /// Scratch: each mesh's group, plus 1; 0 while it has none.
    group_of: Vec<u32>,
    /// Scratch: the taken slices' groups and instances, in walk order.
    taken: Vec<(u32, PropInstance)>,
    /// Scratch: the slices that stay.
    kept: Vec<GpuMeshSlice>,
}

impl PropBatches {
    /// Empties the frame's instances.
    pub(crate) fn clear(&mut self) {
        self.instances.clear();
        self.groups.clear();
        self.taken.clear();
        self.kept.clear();
        self.group_of.fill(0);
    }

    /// Takes every slice of `base` that is an un-baked node's, of a mesh `meshes` holds, out of
    /// it, keeping the order of the rest, and groups the taken nodes' instances by mesh,
    /// replacing the last frame's.
    ///
    /// When more than `most` slices would be taken, `base` is left whole and there are no
    /// instances.
    pub(crate) fn partition(
        &mut self,
        source: &WorldSource<'_>,
        meshes: &[Option<ArenaMesh>],
        most: usize,
        base: &mut Vec<GpuMeshSlice>,
    ) {
        self.clear();
        self.group_of.resize(meshes.len(), 0);
        for &slice in base.iter() {
            let node = source
                .unbaked_node(slice)
                .filter(|_| !slice.is_decal)
                .filter(|node| meshes.get(node.mesh as usize).is_some_and(Option::is_some));
            let shape = node.and_then(|node| source.unbaked.meshes.get(node.mesh as usize));
            let (Some(node), Some(mesh)) = (node, shape) else {
                self.kept.push(slice);
                continue;
            };
            let Some(group_of) = self.group_of.get_mut(node.mesh as usize) else {
                self.kept.push(slice);
                continue;
            };
            if *group_of == 0 {
                self.groups.push(PropGroup {
                    mesh: node.mesh,
                    first: 0,
                    count: 0,
                });
                *group_of = arena_index(self.groups.len());
            }
            let at = group_of.saturating_sub(1);
            if let Some(group) = self.groups.get_mut(at as usize) {
                group.count = group.count.saturating_add(1);
            }
            self.taken.push((
                at,
                PropInstance {
                    pos: node.pos,
                    base_y: node.base_y,
                    prop_shape: u32::from(mesh.shape).saturating_add(1),
                    pad: [0; 3],
                },
            ));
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

/// The instance buffer and the bind group that shows it.
#[derive(Debug)]
struct InstanceBuffer {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

/// The arena, the frame's instances and their buffer.
#[derive(Debug)]
pub(crate) struct WorldInstances {
    /// The vertices, then from `index_offset` the indices.
    arena: wgpu::Buffer,
    index_offset: u64,
    meshes: Vec<Option<ArenaMesh>>,
    layout: wgpu::BindGroupLayout,
    /// The zeroed corner at binding 0 (`gouraud_corners`), which no prop vertex reads.
    no_corner: wgpu::Buffer,
    instances: Option<InstanceBuffer>,
    /// The most bytes the instance buffer may hold, a whole number of instances.
    limit: u64,
    batches: PropBatches,
}

impl WorldInstances {
    /// The arena of `source`'s eligible meshes, bound through `layout`; `None` when no mesh is
    /// eligible, or when the arena passes the device's `max_buffer_size`, which is reported.
    #[expect(
        clippy::print_stderr,
        reason = "the renderer has no logger; a pilot switched off must show in the run's output"
    )]
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: &WorldSource<'_>,
        layout: &wgpu::BindGroupLayout,
    ) -> Option<Self> {
        let plan = ArenaPlan::new(&source.unbaked.meshes, &source.unbaked_slices.outlines);
        if plan.vertices.is_empty() {
            return None;
        }
        let limits = device.limits();
        let bytes = plan.bytes();
        if bytes > limits.max_buffer_size {
            eprintln!(
                "[stuntreel] the {bytes} B prop arena passes the device's {} B buffer limit; \
                 instancing is off",
                limits.max_buffer_size
            );
            return None;
        }
        let arena = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_prop_arena"),
            size: bytes,
            usage: wgpu::BufferUsages::VERTEX
                | wgpu::BufferUsages::INDEX
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_offset = size_of_val(plan.vertices.as_slice()) as u64;
        queue.write_buffer(&arena, 0, bytemuck::cast_slice(&plan.vertices));
        queue.write_buffer(&arena, index_offset, bytemuck::cast_slice(&plan.indices));
        let no_corner = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_prop_no_corner"),
            size: size_of::<GpuCorner>() as u64,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let limit = u64::from(limits.max_storage_buffer_binding_size).min(limits.max_buffer_size);
        let stride = size_of::<PropInstance>() as u64;
        Some(Self {
            arena,
            index_offset,
            meshes: plan.meshes,
            layout: layout.clone(),
            no_corner,
            instances: None,
            limit: limit - limit % stride,
            batches: PropBatches::default(),
        })
    }

    /// Takes the eligible props out of `base` ([`PropBatches::partition`]) and writes their
    /// instances; `base` is left whole when they pass the device's storage binding limit.
    pub(crate) fn partition(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: &WorldSource<'_>,
        base: &mut Vec<GpuMeshSlice>,
    ) {
        let most =
            usize::try_from(self.limit / size_of::<PropInstance>() as u64).unwrap_or(usize::MAX);
        self.batches.partition(source, &self.meshes, most, base);
        self.upload(device, queue);
    }

    /// Writes the frame's instances, growing the buffer to the next power of two that holds
    /// them; it never shrinks.
    fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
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
                        resource: self.no_corner.as_entire_binding(),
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

    /// The frame's instanced nodes and meshes, and the arena's and instance buffer's bytes.
    pub(crate) fn figures(&self) -> [u64; 4] {
        [
            self.batches.instances.len() as u64,
            self.batches.groups.len() as u64,
            self.arena.size(),
            self.instances.as_ref().map_or(0, |i| i.buffer.size()),
        ]
    }

    /// Draws each group's triangles, one instance a copy; the fill pipeline and groups 0 to 2
    /// must be set, and group 3 is set here.
    pub(crate) fn draw_fills(&self, rpass: &mut wgpu::RenderPass<'_>) {
        self.draw(rpass, |mesh| mesh.indices.clone(), 1);
    }

    /// Draws each group's outlines, `stamps` brush stamps a copy
    /// (`camera::edge_brush_instances`), as `vs_modern_edge_instanced` reads `instance_index`.
    pub(crate) fn draw_edges(&self, rpass: &mut wgpu::RenderPass<'_>, stamps: u32) {
        self.draw(rpass, |mesh| mesh.edges.clone(), stamps);
    }

    fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        range: impl Fn(&ArenaMesh) -> Range<u32>,
        stamps: u32,
    ) {
        if self.is_empty() {
            return;
        }
        let Some(instances) = &self.instances else {
            return;
        };
        rpass.set_bind_group(3, &instances.bind_group, &[]);
        rpass.set_vertex_buffer(0, self.arena.slice(..self.index_offset));
        rpass.set_index_buffer(
            self.arena.slice(self.index_offset..),
            wgpu::IndexFormat::Uint32,
        );
        for group in &self.batches.groups {
            let Some(Some(mesh)) = self.meshes.get(group.mesh as usize) else {
                continue;
            };
            let indices = range(mesh);
            if indices.is_empty() {
                continue;
            }
            let first = group.first.saturating_mul(stamps);
            let end = group
                .first
                .saturating_add(group.count)
                .saturating_mul(stamps);
            rpass.draw_indexed(indices, mesh.base_vertex, first..end);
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

    #[test]
    fn ranked_line_and_disc_meshes_stay_out_of_the_arena() {
        let (props, slices) = world(&[], None);
        let plan = ArenaPlan::new(&props.meshes, &slices.outlines);
        let held: Vec<bool> = plan.meshes.iter().map(Option::is_some).collect();
        assert_eq!(held, [true, true, false, false, false]);
        assert_eq!(plan.vertices.len(), 6);
        // Both meshes' triangles, then both outlines.
        assert_eq!(plan.indices.len(), 18);
        assert_eq!(
            plan.meshes[1],
            Some(ArenaMesh {
                base_vertex: 3,
                indices: 3..6,
                edges: 12..18,
            })
        );
    }

    #[test]
    fn partition_keeps_the_rest_in_order_and_groups_in_first_met_order() {
        // Node 6 is a decal of an eligible mesh; the slice at 0 is a baked one.
        let (props, slices) = world(&[1, 2, 0, 3, 1, 4, 0, 0], Some(6));
        let source = source(&props, &slices);
        let meshes = ArenaPlan::new(&props.meshes, &slices.outlines).meshes;
        let mut base: Vec<GpuMeshSlice> = std::iter::once(slice(0, false))
            .chain(slices.slices.iter().map(|&(s, _)| s))
            .collect();
        let walk = base.clone();
        let mut batches = PropBatches::default();
        // A second frame must give what the first did.
        for _ in 0..2 {
            base.clone_from(&walk);
            batches.partition(&source, &meshes, usize::MAX, &mut base);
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
        let meshes = ArenaPlan::new(&props.meshes, &slices.outlines).meshes;
        let walk: Vec<GpuMeshSlice> = slices.slices.iter().map(|&(s, _)| s).collect();
        let mut batches = PropBatches::default();
        let mut base = walk.clone();
        batches.partition(&source, &meshes, 1, &mut base);
        assert_eq!(base, walk);
        assert!(batches.instances.is_empty() && batches.groups.is_empty());
        batches.partition(&source, &meshes, 2, &mut base);
        assert_eq!((base.len(), batches.instances.len()), (1, 2));
    }
}
