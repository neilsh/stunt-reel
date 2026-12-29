//! The modern look's ground kept on the device: a slice is copied there the first time a frame
//! draws it, and later frames draw it from there (ADR 0060, amendment 2026-12-28).
//!
//! The copies are [`WorldStream::restage`]'s own, so they hold the bytes the stream would.

use std::collections::{HashMap, HashSet};
use std::mem::size_of;

use stunt_core::contracts::{SodVertex, arena_index};
use stunt_core::hash::FxBuild;

use crate::mesh::{ApexVertex, GpuMeshSlice};
use crate::world_stream::{WorldSource, WorldStream};

/// The most bytes the cache's buffers hold together unless
/// [`RenderOptions::ground_cache_budget`](crate::RenderOptions::ground_cache_budget) says
/// otherwise; a planning trial on #3745 put the whole ground of an open-model world at up to
/// 284 MB.
const GROUND_CACHE_BUDGET: u64 = 64 << 20;

/// What the modern look's ground cache has held over a run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GroundCacheStats {
    /// The bytes of the cache's buffers.
    pub allocated: u64,
    /// The most bytes of them ever filled.
    pub peak: u64,
    /// The times a full cache was emptied to take the frame's ground.
    pub resets: u64,
    /// The frames whose ground did not fit the empty cache, and went on the stream.
    pub streamed: u64,
}

/// Lengths of the cache's vertex, index and outline lists; the apex list is the vertices'.
#[derive(Debug, Clone, Copy, Default)]
struct Lengths {
    vertices: u32,
    indices: u32,
    edges: u32,
}

impl Lengths {
    fn of(stream: &WorldStream) -> Self {
        Self {
            vertices: arena_index(stream.vertices.len()),
            indices: arena_index(stream.indices.len()),
            edges: arena_index(stream.edges.len()),
        }
    }

    fn plus(self, more: Self) -> Self {
        Self {
            vertices: self.vertices.saturating_add(more.vertices),
            indices: self.indices.saturating_add(more.indices),
            edges: self.edges.saturating_add(more.edges),
        }
    }

    fn within(self, capacity: Self) -> bool {
        self.vertices <= capacity.vertices
            && self.indices <= capacity.indices
            && self.edges <= capacity.edges
    }

    fn bytes(self) -> u64 {
        let vertex = (size_of::<SodVertex>() + size_of::<ApexVertex>()) as u64;
        u64::from(self.vertices)
            .saturating_mul(vertex)
            .saturating_add(
                u64::from(self.indices)
                    .saturating_add(u64::from(self.edges))
                    .saturating_mul(size_of::<u32>() as u64),
            )
    }
}

/// The share of `total` bytes of ground that `budget` holds, each list in the ratio of the
/// ground's own, and no list past `limit` bytes.
fn capacity(total: Lengths, budget: u64, limit: u64) -> Lengths {
    let bytes = total.bytes();
    let share = |count: u32, stride: usize| {
        let count = u64::from(count);
        let fair = if bytes > budget {
            let scaled = u128::from(count).saturating_mul(u128::from(budget));
            u64::try_from(scaled / u128::from(bytes)).unwrap_or(count)
        } else {
            count
        };
        let most = limit / stride as u64;
        u32::try_from(fair.min(most)).unwrap_or(u32::MAX)
    };
    Lengths {
        vertices: share(total.vertices, size_of::<SodVertex>()),
        indices: share(total.indices, size_of::<u32>()),
        edges: share(total.edges, size_of::<u32>()),
    }
}

const _: () = assert!(
    size_of::<SodVertex>() == 11 * size_of::<u32>()
        && size_of::<ApexVertex>() == 6 * size_of::<u32>()
        && std::mem::offset_of!(ApexVertex, apex) == 0
        && std::mem::offset_of!(ApexVertex, prop_shape) == 4 * size_of::<u32>()
        && std::mem::offset_of!(ApexVertex, terrain) == 5 * size_of::<u32>(),
    "ground_vertex in mode13h.wgsl unpacks SOD_WORDS=11 and APEX_WORDS=6"
);

#[derive(Debug)]
struct Buffers {
    vertices: wgpu::Buffer,
    apex: wgpu::Buffer,
    indices: wgpu::Buffer,
    edges: wgpu::Buffer,
    /// The quads' indices, `0 1 2 1 3 2` for as many segments as the world's largest ground slice.
    quads: wgpu::Buffer,
    /// `@group(3)` for `vs_modern_ground_edge`: bindings 0, 7, 8 and 9.
    edge_group: wgpu::BindGroup,
    capacity: Lengths,
}

impl Buffers {
    fn new(
        device: &wgpu::Device,
        capacity: Lengths,
        most_segments: u32,
        edge_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let buffer = |label, count: u32, stride: usize, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                // A buffer of no bytes cannot be bound.
                size: u64::from(count).saturating_mul(stride as u64).max(4),
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        // `STORAGE` for a vertex shader that expands outlines into quads (#3817).
        let vertex = wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE;
        let vertices = buffer(
            "stunt_ground_vertices",
            capacity.vertices,
            size_of::<SodVertex>(),
            vertex,
        );
        let apex = buffer(
            "stunt_ground_apex",
            capacity.vertices,
            size_of::<ApexVertex>(),
            vertex,
        );
        let indices = buffer(
            "stunt_ground_indices",
            capacity.indices,
            size_of::<u32>(),
            wgpu::BufferUsages::INDEX,
        );
        let edges = buffer(
            "stunt_ground_edges",
            capacity.edges,
            size_of::<u32>(),
            wgpu::BufferUsages::INDEX | wgpu::BufferUsages::STORAGE,
        );
        let quads: Vec<u32> = (0..most_segments.max(1))
            .flat_map(|q| [0u32, 1, 2, 1, 3, 2].map(|i| q * 4 + i))
            .collect();
        let quads = wgpu::util::DeviceExt::create_buffer_init(
            device,
            &wgpu::util::BufferInitDescriptor {
                label: Some("stunt_ground_quads"),
                contents: bytemuck::cast_slice(&quads),
                usage: wgpu::BufferUsages::INDEX,
            },
        );
        let no_corner = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_ground_no_corner"),
            size: size_of::<crate::gouraud::GpuCorner>() as u64,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let edge_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stunt_ground_edge_quads_group"),
            layout: edge_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: no_corner.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: vertices.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 8,
                    resource: apex.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 9,
                    resource: edges.as_entire_binding(),
                },
            ],
        });
        Self {
            vertices,
            apex,
            indices,
            edges,
            quads,
            edge_group,
            capacity,
        }
    }

    /// Bytes of the four budgeted ground buffers (excluding the shared quad index and zeroed
    /// corner helpers).
    fn size(&self) -> u64 {
        [&self.vertices, &self.apex, &self.indices, &self.edges]
            .iter()
            .fold(0, |sum, buffer| sum.saturating_add(buffer.size()))
    }
}

/// One world's ground on the device.
///
/// The slices [`Self::place`] returns hold until it next empties the cache, which it does only
/// inside a call: whoever keeps a frame's slices for a later frame drops them when it calls
/// again, and a new world takes a new cache.
#[derive(Debug, Default)]
pub(crate) struct GroundCache {
    /// Allocated by the first frame that draws ground.
    buffers: Option<Buffers>,
    /// Each cached source slice's slice of the cache.
    slices: HashMap<GpuMeshSlice, GpuMeshSlice, FxBuild>,
    used: Lengths,
    /// The stream the missing slices are staged in.
    staged: WorldStream,
    stats: GroundCacheStats,
}

impl GroundCache {
    /// Rewrites `ground`, a frame's world ground slices of `source`, to address the cache,
    /// copying there the ones it lacks and emptying it first when they do not fit beside what it
    /// holds. `whole` gives every ground slice of the world, which sizes the buffers once, to at
    /// most `budget` bytes; `edge_layout` is the `@group(3)` layout of `vs_modern_ground_edge`.
    ///
    /// `false`, leaving `ground` as it was for the stream to draw: the frame's ground passes the
    /// empty cache, or a slice lies outside `source`.
    #[expect(
        clippy::too_many_arguments,
        reason = "each parameter is a distinct render input with no natural grouping"
    )]
    pub(crate) fn place(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: &WorldSource<'_>,
        whole: impl Iterator<Item = GpuMeshSlice>,
        budget: Option<u64>,
        edge_layout: &wgpu::BindGroupLayout,
        ground: &mut [GpuMeshSlice],
    ) -> bool {
        if ground.is_empty() {
            return false;
        }
        let buffers = self.buffers.get_or_insert_with(|| {
            let mut most_segments = 1u32;
            let total = whole.fold(Lengths::default(), |sum, slice| {
                let (vertices, indices, edges) = source.extent(slice).unwrap_or_default();
                most_segments = most_segments.max(edges / 2);
                sum.plus(Lengths {
                    vertices,
                    indices,
                    edges,
                })
            });
            let limits = device.limits();
            let limit = limits
                .max_buffer_size
                .min(limits.max_storage_buffer_binding_size);
            let capacity = capacity(total, budget.unwrap_or(GROUND_CACHE_BUDGET), limit);
            let most_segments = most_segments.min(capacity.edges / 2).max(1);
            let buffers = Buffers::new(device, capacity, most_segments, edge_layout);
            self.stats.allocated = buffers.size();
            buffers
        });
        let mut seen = HashSet::with_hasher(FxBuild::default());
        let missing: Vec<GpuMeshSlice> = ground
            .iter()
            .copied()
            .filter(|slice| !self.slices.contains_key(slice) && seen.insert(*slice))
            .collect();
        if !missing.is_empty() {
            let mut keys = missing;
            let mut staged = keys.clone();
            if self
                .staged
                .restage(source, &mut [&mut staged], &[])
                .is_err()
            {
                return false;
            }
            if !self
                .used
                .plus(Lengths::of(&self.staged))
                .within(buffers.capacity)
            {
                seen.clear();
                keys = ground
                    .iter()
                    .copied()
                    .filter(|slice| seen.insert(*slice))
                    .collect();
                staged.clone_from(&keys);
                if self
                    .staged
                    .restage(source, &mut [&mut staged], &[])
                    .is_err()
                {
                    return false;
                }
                if !Lengths::of(&self.staged).within(buffers.capacity) {
                    self.stats.streamed = self.stats.streamed.saturating_add(1);
                    return false;
                }
                self.slices.clear();
                self.used = Lengths::default();
                self.stats.resets = self.stats.resets.saturating_add(1);
            }
            let at = self.used;
            for index in self.staged.indices.iter_mut().chain(&mut self.staged.edges) {
                *index = index.saturating_add(at.vertices);
            }
            append(queue, &buffers.vertices, at.vertices, &self.staged.vertices);
            append(queue, &buffers.apex, at.vertices, &self.staged.apex);
            append(queue, &buffers.indices, at.indices, &self.staged.indices);
            append(queue, &buffers.edges, at.edges, &self.staged.edges);
            for (key, slice) in keys.into_iter().zip(staged) {
                self.slices.insert(
                    key,
                    GpuMeshSlice {
                        index_offset: slice.index_offset.saturating_add(at.indices),
                        edge_offset: slice.edge_offset.saturating_add(at.edges),
                        ..slice
                    },
                );
            }
            self.used = at.plus(Lengths::of(&self.staged));
            self.stats.peak = self.stats.peak.max(self.used.bytes());
        }
        // Every slice of `ground` is cached now.
        for slice in ground {
            if let Some(&cached) = self.slices.get(slice) {
                *slice = cached;
            }
        }
        true
    }

    /// What the cache has held; all zero before the first frame that draws ground.
    pub(crate) fn stats(&self) -> GroundCacheStats {
        self.stats
    }

    /// Encodes `meshes`' triangles into `rpass`, one `draw_indexed` a slice. The pipeline and
    /// bind groups must already be set.
    pub(crate) fn draw_slices(&self, rpass: &mut wgpu::RenderPass<'_>, meshes: &[GpuMeshSlice]) {
        let Some(buffers) = self.buffers.as_ref() else {
            return;
        };
        buffers.bind(rpass, &buffers.indices);
        for mesh in meshes.iter().filter(|mesh| mesh.index_count > 0) {
            let end = mesh.index_offset.saturating_add(mesh.index_count);
            rpass.draw_indexed(mesh.index_offset..end, 0, 0..1);
        }
    }

    /// Encodes `meshes`' outlines into `rpass` as one quad per segment through
    /// `vs_modern_ground_edge`. Restores the triangle index buffer and returns `true` when it
    /// rebound `@group(3)` so the caller can restore that group too.
    pub(crate) fn draw_edge_quads(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        meshes: &[GpuMeshSlice],
    ) -> bool {
        let Some(buffers) = self.buffers.as_ref() else {
            return false;
        };
        let mut bound = false;
        for mesh in meshes.iter().filter(|mesh| mesh.edge_count >= 2) {
            debug_assert_eq!(mesh.edge_offset % 2, 0, "ground edge offset must be paired");
            debug_assert_eq!(mesh.edge_count % 2, 0, "ground edge count must be paired");
            let count = mesh.edge_count / 2;
            let Some(base) = mesh
                .edge_offset
                .checked_mul(2)
                .and_then(|base| i32::try_from(base).ok())
            else {
                continue;
            };
            if !bound {
                rpass.set_bind_group(3, &buffers.edge_group, &[]);
                rpass.set_index_buffer(buffers.quads.slice(..), wgpu::IndexFormat::Uint32);
                bound = true;
            }
            rpass.draw_indexed(0..count * 6, base, 0..1);
        }
        if bound {
            rpass.set_index_buffer(buffers.indices.slice(..), wgpu::IndexFormat::Uint32);
        }
        bound
    }
}

impl Buffers {
    fn bind(&self, rpass: &mut wgpu::RenderPass<'_>, indices: &wgpu::Buffer) {
        rpass.set_vertex_buffer(0, self.vertices.slice(..));
        rpass.set_vertex_buffer(1, self.apex.slice(..));
        rpass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
    }
}

/// Writes `items` after the first `held` items of `buffer`.
fn append<T: bytemuck::NoUninit>(
    queue: &wgpu::Queue,
    buffer: &wgpu::Buffer,
    held: u32,
    items: &[T],
) {
    if !items.is_empty() {
        let offset = u64::from(held).saturating_mul(size_of::<T>() as u64);
        queue.write_buffer(buffer, offset, bytemuck::cast_slice(items));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lengths(vertices: u32, indices: u32, edges: u32) -> Lengths {
        Lengths {
            vertices,
            indices,
            edges,
        }
    }

    fn parts(of: Lengths) -> [u32; 3] {
        [of.vertices, of.indices, of.edges]
    }

    #[test]
    fn a_world_within_the_budget_gets_its_own_size() {
        let total = lengths(100, 150, 80);
        assert_eq!(parts(capacity(total, 1 << 20, 1 << 30)), parts(total));
    }

    #[test]
    fn a_world_past_the_budget_shares_it_in_its_own_ratio() {
        let total = lengths(1000, 1500, 800);
        let budget = total.bytes() / 4;
        let held = capacity(total, budget, 1 << 30);
        assert_eq!(parts(held), [250, 375, 200]);
        assert!(held.bytes() <= budget);
    }

    #[test]
    fn no_list_passes_the_device_limit() {
        let held = capacity(lengths(1000, 1500, 800), u64::MAX, 4400);
        assert_eq!(parts(held), [100, 1100, 800]);
    }
}
