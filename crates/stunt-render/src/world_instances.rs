//! The modern look's instanced draws of the world's repeated props (ADR 0060, amendment
//! 2026-12).
//!
//! Each frame [`WorldInstances`] takes the eligible un-baked props' slices out of the world
//! draw's base list, and out of the walk steps' in a frame with a giant shadow, before the
//! stream stages them. Each shared mesh then draws once from the arena, with one [`PropInstance`] a visible copy, and the vertex shader places the vertices
//! by the bake's own sum. When the sun casts, each of its maps draws the copies whose box
//! touches it, from the same buffers.

use std::ops::Range;

use glam::{Mat4, Vec3};
use stunt_core::contracts::{SodVertex, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE, arena_index};

use stunt_core::world::SharedMesh;

use crate::camera::SUN_CASCADES;
use crate::gouraud::GpuCorner;
use crate::mesh::{GpuMeshSlice, NodeBounds, frustum_keeps};
use crate::world_stream::WorldSource;

/// `SodVertex::flags` bit of a two-sided polygon (`FLAG_TWO_SIDED` in `mode13h.wgsl`).
const VERTEX_FLAG_TWO_SIDED: u8 = 0x02;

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
    /// The share of its own distance each vertex is pushed back by ([`PLANE_PUSH`] a rank).
    push: f32,
    pad: [u32; 2],
}

const _: () = assert!(size_of::<PropInstance>() == 32, "PropInstance is 32 bytes");

const STRIDE: u64 = size_of::<PropInstance>() as u64;

/// The push of one rank ([`crate::coplanar::ties`]), a share of a vertex's distance:
/// 4 mm at 1 km, 8 times the least that steadied LAND's hangar wall on the frames tried
/// (`docs/adr/0082-the-modern-look-takes-32-bit-depth.md`).
const PLANE_PUSH: f32 = 1.0 / 262_144.0;

/// Mode 13h pixel columns, each the width of an outline, in half the picture's height: its 320
/// columns span a 4:3 picture, and a widened view adds columns of the same size.
const COLUMNS_PER_HALF_HEIGHT: f32 = 120.0;

/// Half a Mode 13h row in NDC, the camera uniform's `line_half_ndc[1]`, of an unsqueezed view.
const HALF_ROW_NDC: f32 = 0.005;

/// Which copies are too small on screen to draw their outlines ([#3655]): those whose box's
/// sphere projects to a radius, down the picture, under one outline width.
///
/// [#3655]: https://github.com/neilsh/stunt-reel/issues/3655
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OutlineCut {
    eye: Vec3,
    /// How many of its radii away a copy's sphere spans one outline width.
    reach: f32,
}

impl OutlineCut {
    /// The cut for a perspective view from `eye`, `rotation_proj` taking eye-relative points
    /// to clip space and `half_row` the camera uniform's `line_half_ndc[1]`, which carries the
    /// vertical squeeze of `--viewport-rows`.
    pub(crate) fn new(eye: Vec3, rotation_proj: &Mat4, half_row: f32) -> Self {
        let scale = rotation_proj.row(1).truncate().length() * (HALF_ROW_NDC / half_row);
        Self {
            eye,
            reach: 1.0 + scale * COLUMNS_PER_HALF_HEIGHT,
        }
    }

    /// Bit-exact key of this cut for caching the partitioned instances.
    pub(crate) fn key(&self) -> ([u32; 3], u32) {
        (self.eye.to_array().map(f32::to_bits), self.reach.to_bits())
    }

    /// Whether the copy `instance` of a mesh in `bounds` draws its outlines.
    fn outlines(&self, bounds: NodeBounds, instance: &PropInstance) -> bool {
        let centre = Vec3::from_array(instance.pos)
            + Vec3::new(0.0, instance.base_y, 0.0)
            + (bounds.min + bounds.max) * 0.5;
        let reach = (bounds.max - bounds.min).length() * 0.5 * self.reach;
        centre.distance_squared(self.eye) <= reach * reach
    }
}

/// Where one eligible mesh lies in the arena.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ArenaMesh {
    /// Added to each of its mesh-local indices.
    base_vertex: i32,
    /// Its triangle indices.
    indices: Range<u32>,
    /// Its outline segments in the segment buffer.
    segments: Range<u32>,
}

/// Where each eligible mesh's vertices and indices go in the arena.
#[derive(Debug, Default)]
struct ArenaLayout {
    /// The vertices' count; the indices follow them in the buffer.
    vertices: u32,
    /// The triangle indices' count.
    indices: u32,
    /// The outline segments' count, each two vertices in the segment buffer.
    segments: u32,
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
                        layout.indices = start.saturating_add(arena_index(mesh.indices.len()));
                        let first = layout.segments;
                        layout.segments = first.saturating_add(arena_index(outline.len() / 2));
                        layout.vertices = layout
                            .vertices
                            .saturating_add(arena_index(mesh.vertices.len()));
                        ArenaMesh {
                            base_vertex,
                            indices: start..layout.indices,
                            segments: first..layout.segments,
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

    /// The bytes its segment buffer takes.
    fn segment_bytes(&self) -> u64 {
        u64::from(self.segments).saturating_mul(2 * size_of::<SodVertex>() as u64)
    }

    /// Why a device of these limits cannot hold the arena or its outline segments, if it
    /// cannot.
    fn passes(&self, max_buffer: u64, max_binding: u64) -> Option<(&'static str, u64, u64)> {
        let segments = max_buffer.min(max_binding);
        if self.bytes() > max_buffer {
            Some(("prop arena", self.bytes(), max_buffer))
        } else if self.segment_bytes() > segments {
            Some(("prop outline segments", self.segment_bytes(), segments))
        } else {
            None
        }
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
    /// How many of them, the first ones, draw their outlines; 0 in a caster run.
    outlined: u32,
    /// The batch it is drawn in; 0 in a caster run.
    batch: u32,
}

/// One frame's instances, grouped by mesh.
#[derive(Debug, Default)]
struct PropBatches {
    /// The instances, each group's together: its outlined copies, then the rest, each in the
    /// walk's order.
    instances: Vec<PropInstance>,
    /// The groups, in the order the walk first meets each mesh.
    groups: Vec<PropGroup>,
    /// Each sun map's casters, near to far: runs of [`Self::instances`] of one mesh.
    casters: [Vec<PropGroup>; SUN_CASCADES],
    /// Scratch: each mesh's group, plus 1; 0 while it has none.
    group_of: Vec<u32>,
    /// Scratch: the taken slices' groups, whether each is outlined, and instances, in walk
    /// order.
    taken: Vec<(u32, bool, PropInstance)>,
    /// Scratch: the slices that stay in each list.
    kept: Vec<Vec<GpuMeshSlice>>,
}

impl PropBatches {
    /// Empties the frame's instances.
    fn clear(&mut self) {
        self.instances.clear();
        self.groups.clear();
        self.casters.iter_mut().for_each(Vec::clear);
        self.taken.clear();
        self.kept.iter_mut().for_each(Vec::clear);
        self.group_of.fill(0);
    }

    /// Lists each sun map's casters, `matrices` taking the instances' space to each map's clip
    /// space, near to far, and `bounds` holding each mesh's box.
    ///
    /// Each map lies inside the next one (`camera/modern.rs`), so a copy a map rejects is in no
    /// nearer map either.
    fn cull_casters(&mut self, bounds: &[Option<NodeBounds>], matrices: &[Mat4; SUN_CASCADES]) {
        self.casters.iter_mut().for_each(Vec::clear);
        for group in &self.groups {
            let Some(Some(mesh)) = bounds.get(group.mesh as usize) else {
                continue;
            };
            let end = group.first.saturating_add(group.count);
            for at in group.first..end {
                let Some(instance) = self.instances.get(at as usize) else {
                    continue;
                };
                let pos = Vec3::from_array(instance.pos);
                let lift = Vec3::new(0.0, instance.base_y, 0.0);
                let placed = NodeBounds {
                    min: mesh.min + pos + lift,
                    max: mesh.max + pos + lift,
                };
                for (runs, &matrix) in self.casters.iter_mut().zip(matrices).rev() {
                    if !frustum_keeps(matrix, placed) {
                        break;
                    }
                    match runs.last_mut() {
                        Some(run)
                            if run.mesh == group.mesh
                                && run.first.saturating_add(run.count) == at =>
                        {
                            run.count = run.count.saturating_add(1);
                        }
                        _ => runs.push(PropGroup {
                            mesh: group.mesh,
                            first: at,
                            count: 1,
                            outlined: 0,
                            batch: 0,
                        }),
                    }
                }
            }
        }
    }

    /// Takes every slice that is an un-baked node's, of a mesh `eligible` marks, out of each list
    /// of `bases`, keeping the order of the rest, and groups the taken nodes' instances by the
    /// list's batch number and mesh, replacing the last frame's. `cut` picks the copies drawn without outlines, by their
    /// mesh's box in `bounds`; `None` outlines all.
    ///
    /// When more than `most` slices would be taken, every list is left whole and there are no
    /// instances.
    fn partition(
        &mut self,
        source: &WorldSource<'_>,
        eligible: &[bool],
        bounds: &[Option<NodeBounds>],
        cut: Option<OutlineCut>,
        most: usize,
        bases: &mut [(u32, &mut Vec<GpuMeshSlice>)],
    ) {
        self.clear();
        self.group_of.resize(eligible.len(), 0);
        self.kept
            .resize_with(bases.len().max(self.kept.len()), Vec::new);
        for ((batch, base), kept) in bases.iter().zip(&mut self.kept) {
            self.group_of.fill(0);
            for &slice in base.iter() {
                let Some((node, mesh)) = taken_node(source, eligible, slice) else {
                    kept.push(slice);
                    continue;
                };
                let Some(group_of) = self.group_of.get_mut(node.0 as usize) else {
                    kept.push(slice);
                    continue;
                };
                if *group_of == 0 {
                    self.groups.push(PropGroup {
                        mesh: node.0,
                        first: 0,
                        count: 0,
                        outlined: 0,
                        batch: *batch,
                    });
                    *group_of = arena_index(self.groups.len());
                }
                let at = group_of.saturating_sub(1);
                if let Some(group) = self.groups.get_mut(at as usize) {
                    group.count = group.count.saturating_add(1);
                }
                let outlined = match (cut, bounds.get(node.0 as usize)) {
                    (Some(cut), Some(&Some(bounds))) => cut.outlines(bounds, &mesh),
                    _ => true,
                };
                self.taken.push((at, outlined, mesh));
            }
        }
        if self.taken.is_empty() || self.taken.len() > most {
            self.clear();
            return;
        }
        for ((_, base), kept) in bases.iter_mut().zip(&mut self.kept) {
            std::mem::swap(*base, kept);
        }
        // Each group's `first`, then its `count` again as it fills.
        let mut first = 0u32;
        for group in &mut self.groups {
            group.first = first;
            first = first.saturating_add(group.count);
            group.count = 0;
        }
        self.instances
            .resize(self.taken.len(), PropInstance::default());
        for wanted in [true, false] {
            for &(at, outlined, instance) in &self.taken {
                if outlined != wanted {
                    continue;
                }
                let Some(group) = self.groups.get_mut(at as usize) else {
                    continue;
                };
                let slot = group.first.saturating_add(group.count) as usize;
                if let Some(slot) = self.instances.get_mut(slot) {
                    *slot = instance;
                    group.count = group.count.saturating_add(1);
                    if outlined {
                        group.outlined = group.outlined.saturating_add(1);
                    }
                }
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
    let place = source.unbaked_place(slice)?;
    let node = source.unbaked.nodes.get(place)?;
    if eligible.get(node.mesh as usize) != Some(&true) {
        return None;
    }
    let mesh = source.unbaked.meshes.get(node.mesh as usize)?;
    let instance = PropInstance {
        pos: node.pos,
        base_y: node.base_y,
        prop_shape: u32::from(mesh.shape).saturating_add(1),
        push: source
            .unbaked_slices
            .push_ranks
            .get(place)
            .map_or(0.0, |&rank| f32::from(rank) * PLANE_PUSH),
        pad: [0; 2],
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
    /// Each outline segment's two vertices (`prop_segments`).
    segments: wgpu::Buffer,
    /// The quads' indices, `0 1 2 1 3 2` for as many segments as the largest mesh has.
    quads: wgpu::Buffer,
}

impl Arena {
    fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: &WorldSource<'_>,
        layout: ArenaLayout,
    ) -> Self {
        let mut ends: Vec<SodVertex> = Vec::new();
        let mut most = 1u32;
        let meshes = source.unbaked.meshes.iter().zip(&layout.meshes);
        for ((mesh, entry), outline) in meshes.zip(&source.unbaked_slices.outlines) {
            let Some(entry) = entry else {
                continue;
            };
            let paired = outline.len() / 2 * 2;
            // A bar of a game shape can be drawn with its normal pointing away, as `LOCATION`'s
            // goalposts are; marked two-sided, its outline is not culled by that normal (#3923).
            let bars = if mesh.authored {
                Vec::new()
            } else {
                crate::outline::bar_corners(&mesh.vertices, &mesh.indices)
            };
            ends.extend(outline.iter().take(paired).map(|&i| {
                let mut v: SodVertex = mesh
                    .vertices
                    .get(i as usize)
                    .copied()
                    .unwrap_or_else(bytemuck::Zeroable::zeroed);
                if bars.get(i as usize) == Some(&true) {
                    v.flags |= VERTEX_FLAG_TWO_SIDED;
                }
                v
            }));
            most = most.max(entry.segments.end - entry.segments.start);
        }
        if ends.is_empty() {
            ends.push(bytemuck::Zeroable::zeroed());
        }
        let init = |label, contents: &[u8], usage| {
            wgpu::util::DeviceExt::create_buffer_init(
                device,
                &wgpu::util::BufferInitDescriptor {
                    label: Some(label),
                    contents,
                    usage,
                },
            )
        };
        let segments = init(
            "stunt_prop_segments",
            bytemuck::cast_slice(&ends),
            wgpu::BufferUsages::STORAGE,
        );
        let quads: Vec<u32> = (0..most)
            .flat_map(|q| [0u32, 1, 2, 1, 3, 2].map(|i| q * 4 + i))
            .collect();
        let quads = init(
            "stunt_prop_quads",
            bytemuck::cast_slice(&quads),
            wgpu::BufferUsages::INDEX,
        );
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
        for (mesh, entry) in meshes {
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
            segments,
            quads,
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
    /// Each shared mesh's box about its own origin.
    bounds: Vec<Option<NodeBounds>>,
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
        let bounds = source
            .unbaked
            .meshes
            .iter()
            .map(|mesh| NodeBounds::around(mesh.vertices.iter().map(|v| v.position)))
            .collect();
        Some(Self {
            eligible,
            bounds,
            arena: None,
            layout: layout.clone(),
            instances: None,
            limit: limit - limit % STRIDE,
            batches: PropBatches::default(),
        })
    }

    /// Takes the eligible props out of each list of `bases` and writes their instances, replacing
    /// the last frame's; each list's draw as the batch it is numbered. Every list is left whole when they pass the device's storage binding limit, or when
    /// the arena or its segments pass theirs, which is reported once and turns instancing off.
    /// `sun` is each sun map's clip matrix from the instances' space when the frame casts.
    #[expect(
        clippy::print_stderr,
        reason = "the renderer has no logger; a path switched off must show in the run's output"
    )]
    pub(crate) fn partition(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: &WorldSource<'_>,
        bases: &mut [(u32, &mut Vec<GpuMeshSlice>)],
        cut: Option<OutlineCut>,
        sun: Option<&[Mat4; SUN_CASCADES]>,
    ) {
        self.batches.clear();
        if self.arena.is_none()
            && bases
                .iter()
                .flat_map(|(_, base)| base.iter())
                .any(|&slice| taken_node(source, &self.eligible, slice).is_some())
        {
            let layout = ArenaLayout::new(
                &source.unbaked.meshes,
                &source.unbaked_slices.outlines,
                &self.eligible,
            );
            let limits = device.limits();
            let passed = layout.passes(
                limits.max_buffer_size,
                limits.max_storage_buffer_binding_size,
            );
            if let Some((what, bytes, max)) = passed {
                eprintln!(
                    "[stuntreel] the {bytes} B of {what} pass the device's {max} B limit; \
                     instancing is off"
                );
                self.eligible.fill(false);
                return;
            }
            self.arena = Some(Arena::upload(device, queue, source, layout));
        }
        let most = usize::try_from(self.limit / STRIDE).unwrap_or(usize::MAX);
        self.batches
            .partition(source, &self.eligible, &self.bounds, cut, most, bases);
        if let Some(matrices) = sun {
            self.batches.cull_casters(&self.bounds, matrices);
        }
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
                    wgpu::BindGroupEntry {
                        binding: 6,
                        resource: arena.segments.as_entire_binding(),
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

    /// Whether `batch` draws an instance.
    pub(crate) fn holds(&self, batch: u32) -> bool {
        self.batches.groups.iter().any(|group| group.batch == batch)
    }

    /// Draws the triangles of `batch`'s groups, or of every group for `None`, one instance a
    /// copy; the fill pipeline and groups 0 to 2 must be set, and group 3 is set here.
    pub(crate) fn draw_fills(&self, rpass: &mut wgpu::RenderPass<'_>, batch: Option<u32>) {
        self.draw(
            rpass,
            |mesh| mesh.indices.clone(),
            |group| {
                if batch.is_none_or(|batch| group.batch == batch) {
                    group.count
                } else {
                    0
                }
            },
        );
    }

    /// Draws the outlines of the outlined copies ([`OutlineCut`]) of `batch`'s groups, one quad a
    /// segment.
    pub(crate) fn draw_edges(&self, rpass: &mut wgpu::RenderPass<'_>, batch: u32) {
        let Some(arena) = self.bind(rpass) else {
            return;
        };
        rpass.set_index_buffer(arena.quads.slice(..), wgpu::IndexFormat::Uint32);
        for group in self
            .batches
            .groups
            .iter()
            .filter(|group| group.batch == batch)
        {
            let Some(Some(mesh)) = arena.meshes.get(group.mesh as usize) else {
                continue;
            };
            let count = mesh.segments.end - mesh.segments.start;
            if count == 0 || group.outlined == 0 {
                continue;
            }
            let base = i32::try_from(mesh.segments.start * 4).unwrap_or(i32::MAX);
            let end = group.first.saturating_add(group.outlined);
            rpass.draw_indexed(0..count * 6, base, group.first..end);
        }
    }

    /// Draws sun map `map`'s casters' triangles; the depth pipeline and groups 0 and 2 must be
    /// set, and group 3 is set here.
    pub(crate) fn draw_casters(&self, rpass: &mut wgpu::RenderPass<'_>, map: usize) {
        let Some(runs) = self.batches.casters.get(map) else {
            return;
        };
        let Some(arena) = self.bind(rpass) else {
            return;
        };
        for run in runs {
            let Some(Some(mesh)) = arena.meshes.get(run.mesh as usize) else {
                continue;
            };
            let end = run.first.saturating_add(run.count);
            rpass.draw_indexed(mesh.indices.clone(), mesh.base_vertex, run.first..end);
        }
    }

    /// Sets group 3 and the arena's buffers, giving the arena; `None`, setting nothing, when
    /// the frame draws no instance.
    fn bind(&self, rpass: &mut wgpu::RenderPass<'_>) -> Option<&Arena> {
        let (false, Some(arena), Some(instances)) = (self.is_empty(), &self.arena, &self.instances)
        else {
            return None;
        };
        rpass.set_bind_group(3, &instances.bind_group, &[]);
        rpass.set_vertex_buffer(0, arena.buffer.slice(..arena.index_offset));
        rpass.set_index_buffer(
            arena.buffer.slice(arena.index_offset..),
            wgpu::IndexFormat::Uint32,
        );
        Some(arena)
    }

    fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        range: impl Fn(&ArenaMesh) -> Range<u32>,
        copies: impl Fn(&PropGroup) -> u32,
    ) {
        let Some(arena) = self.bind(rpass) else {
            return;
        };
        for group in &self.batches.groups {
            let Some(Some(mesh)) = arena.meshes.get(group.mesh as usize) else {
                continue;
            };
            let indices = range(mesh);
            let copies = copies(group);
            if indices.is_empty() || copies == 0 {
                continue;
            }
            let end = group.first.saturating_add(copies);
            rpass.draw_indexed(indices, mesh.base_vertex, group.first..end);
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
            authored: false,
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
            UnbakedSlices {
                outlines,
                decal_outlines: std::collections::BTreeMap::new(),
                slices,
                push_ranks: Vec::new(),
                overtakes: Vec::new(),
            },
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
        assert_eq!(
            (layout.vertices, layout.indices, layout.segments),
            (6, 6, 6)
        );
        assert_eq!(
            layout.meshes[1],
            Some(ArenaMesh {
                base_vertex: 3,
                indices: 3..6,
                segments: 3..6,
            })
        );
        assert!(layout.meshes[2..].iter().all(Option::is_none));
        let (arena, segments) = (layout.bytes(), 6 * 2 * size_of::<SodVertex>() as u64);
        assert_eq!(layout.segment_bytes(), segments);
        assert!(arena < segments);
        assert_eq!(layout.passes(segments, segments), None);
        assert_eq!(
            layout.passes(segments, segments - 1),
            Some(("prop outline segments", segments, segments - 1))
        );
        assert_eq!(
            layout.passes(arena - 1, segments),
            Some(("prop arena", arena, arena - 1))
        );
    }

    /// Each list's copies are its own batch's, one mesh in two lists making two groups.
    #[test]
    fn partition_groups_each_list_as_its_own_batch() {
        let (props, slices) = world(&[1, 0, 1, 1], None);
        let source = source(&props, &slices);
        let marks = eligibility(&props.meshes);
        let all: Vec<GpuMeshSlice> = slices.slices.iter().map(|&(s, _)| s).collect();
        let (mut world, mut step) = (all[..2].to_vec(), all[2..].to_vec());
        let mut batches = PropBatches::default();
        let mut bases = [(0, &mut world), (3, &mut step)];
        batches.partition(&source, &marks, &[], None, usize::MAX, &mut bases);
        let groups: Vec<_> = batches
            .groups
            .iter()
            .map(|g| (g.batch, g.mesh, g.first, g.count))
            .collect();
        assert_eq!(groups, [(0, 1, 0, 1), (0, 0, 1, 1), (3, 1, 2, 2)]);
        assert!(world.is_empty() && step.is_empty());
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
            batches.partition(
                &source,
                &marks,
                &[],
                None,
                usize::MAX,
                &mut [(0, &mut base)],
            );
            let kept: Vec<u32> = base.iter().map(|s| s.index_offset).collect();
            assert_eq!(kept, [0, 103, 109, 115, 118]);
            assert_eq!(
                batches.groups,
                [
                    PropGroup {
                        mesh: 1,
                        first: 0,
                        count: 2,
                        outlined: 2,
                        batch: 0,
                    },
                    PropGroup {
                        mesh: 0,
                        first: 2,
                        count: 2,
                        outlined: 2,
                        batch: 0,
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
    fn a_copy_is_pushed_back_by_its_nodes_rank() {
        let (props, mut slices) = world(&[0, 0], None);
        let pushes = |slices: &UnbakedSlices| {
            let source = source(&props, slices);
            let mut base: Vec<GpuMeshSlice> = slices.slices.iter().map(|&(s, _)| s).collect();
            let mut batches = PropBatches::default();
            batches.partition(
                &source,
                &eligibility(&props.meshes),
                &[],
                None,
                usize::MAX,
                &mut [(0, &mut base)],
            );
            batches
                .instances
                .iter()
                .map(|i| i.push)
                .collect::<Vec<f32>>()
        };
        assert_eq!(pushes(&slices), [0.0, 0.0]);
        slices.push_ranks = vec![0, 3];
        assert_eq!(pushes(&slices), [0.0, 3.0 * PLANE_PUSH]);
    }

    #[test]
    fn copies_too_small_for_an_outline_go_last_and_are_not_outlined() {
        // Six copies of mesh 0 at `x` = their place, each a box of radius √3, seen from x = 5.
        let (props, slices) = world(&[0; 6], None);
        let source = source(&props, &slices);
        let marks = eligibility(&props.meshes);
        let unit = NodeBounds {
            min: Vec3::splat(-1.0),
            max: Vec3::splat(1.0),
        };
        let bounds = vec![Some(unit); marks.len()];
        let drawn = |lens: f32| {
            let projection = Mat4::from_scale(Vec3::new(lens, lens, 1.0));
            let cut = OutlineCut::new(Vec3::new(5.0, 5.2, 0.0), &projection, HALF_ROW_NDC);
            let mut base: Vec<GpuMeshSlice> = slices.slices.iter().map(|&(s, _)| s).collect();
            let mut batches = PropBatches::default();
            batches.partition(
                &source,
                &marks,
                &bounds,
                Some(cut),
                usize::MAX,
                &mut [(0, &mut base)],
            );
            let places: Vec<f32> = batches.instances.iter().map(|i| i.pos[0]).collect();
            (places, batches.groups[0].count, batches.groups[0].outlined)
        };
        // Outlines reach two radii, 3.46 away.
        let lens = 1.0 / COLUMNS_PER_HALF_HEIGHT;
        assert_eq!(drawn(lens), (vec![2.0, 3.0, 4.0, 5.0, 0.0, 1.0], 6, 4));
        // A longer lens keeps more.
        assert_eq!(
            drawn(3.0 * lens),
            (vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0], 6, 6)
        );
        // The copy round the eye keeps its outline however short the lens.
        assert_eq!(drawn(0.0).2, 2);
    }

    #[test]
    fn a_squeezed_view_cuts_where_the_whole_one_does() {
        let cut = |squeeze: f32| {
            let projection = Mat4::from_scale(Vec3::new(1.6, 2.56 * squeeze, 1.0));
            OutlineCut::new(Vec3::ZERO, &projection, HALF_ROW_NDC * squeeze)
        };
        assert!((cut(200.0 / 185.0).reach - cut(1.0).reach).abs() < 1e-3);
    }

    #[test]
    fn copies_without_outlines_still_cast() {
        let (props, slices) = world(&[0; 6], None);
        let source = source(&props, &slices);
        let marks = eligibility(&props.meshes);
        let unit = NodeBounds {
            min: Vec3::splat(-1.0),
            max: Vec3::splat(1.0),
        };
        let bounds = vec![Some(unit); marks.len()];
        let eye = Vec3::new(5.0, 5.2, 0.0);
        let cut = OutlineCut::new(eye, &Mat4::ZERO, HALF_ROW_NDC);
        let mut base: Vec<GpuMeshSlice> = slices.slices.iter().map(|&(s, _)| s).collect();
        let mut batches = PropBatches::default();
        batches.partition(
            &source,
            &marks,
            &bounds,
            Some(cut),
            usize::MAX,
            &mut [(0, &mut base)],
        );
        assert_eq!(batches.groups[0].outlined, 2);
        batches.cull_casters(&bounds, &[slab(100.0); SUN_CASCADES]);
        let cast: u32 = batches.casters[0].iter().map(|run| run.count).sum();
        assert_eq!(cast, 6);
    }

    #[test]
    fn a_frame_over_the_limit_is_left_whole() {
        let (props, slices) = world(&[0, 0, 2], None);
        let source = source(&props, &slices);
        let marks = eligibility(&props.meshes);
        let walk: Vec<GpuMeshSlice> = slices.slices.iter().map(|&(s, _)| s).collect();
        let mut batches = PropBatches::default();
        let mut base = walk.clone();
        batches.partition(&source, &marks, &[], None, 1, &mut [(0, &mut base)]);
        assert_eq!(base, walk);
        assert!(batches.instances.is_empty() && batches.groups.is_empty());
        batches.partition(&source, &marks, &[], None, 2, &mut [(0, &mut base)]);
        assert_eq!((base.len(), batches.instances.len()), (1, 2));
    }

    /// A box matrix keeping `x` within `-half..half`, and `y` and `z` within reach.
    fn slab(half: f32) -> Mat4 {
        Mat4::from_cols_array(&[
            1.0 / half,
            0.0,
            0.0,
            0.0,
            0.0,
            0.01,
            0.0,
            0.0,
            0.0,
            0.0,
            0.001,
            0.0,
            0.0,
            0.0,
            0.5,
            1.0,
        ])
    }

    #[test]
    fn each_map_casts_the_copies_it_touches_in_runs_of_one_mesh() {
        // Each node stands at `x` = its place: mesh 0 holds places 0, 1, 2 and 7, mesh 1 holds 3.
        let (props, slices) = world(&[0, 0, 0, 1, 2, 2, 2, 0], None);
        let source = source(&props, &slices);
        let marks = eligibility(&props.meshes);
        let mut base: Vec<GpuMeshSlice> = slices.slices.iter().map(|&(s, _)| s).collect();
        let mut batches = PropBatches::default();
        batches.partition(
            &source,
            &marks,
            &[],
            None,
            usize::MAX,
            &mut [(0, &mut base)],
        );
        let mut bounds = vec![None; marks.len()];
        let point = |x: f32| NodeBounds {
            min: Vec3::new(x, 0.0, 0.0),
            max: Vec3::new(x, 0.0, 0.0),
        };
        bounds[0] = Some(point(0.0));
        bounds[1] = Some(point(0.0));
        // Move the second copy of mesh 0 out of every map but the far one.
        batches.instances[1].pos[0] = 50.0;
        batches.cull_casters(&bounds, &[slab(2.5), slab(5.0), slab(100.0)]);
        let run = |mesh, first, count| PropGroup {
            mesh,
            first,
            count,
            outlined: 0,
            batch: 0,
        };
        assert_eq!(
            batches.casters,
            [
                vec![run(0, 0, 1), run(0, 2, 1)],
                vec![run(0, 0, 1), run(0, 2, 1), run(1, 4, 1)],
                vec![run(0, 0, 4), run(1, 4, 1)],
            ]
        );
        // The ground height counts toward the box: it lifts this copy out of every map.
        batches.instances[3].base_y = 500.0;
        batches.cull_casters(&bounds, &[slab(2.5), slab(5.0), slab(100.0)]);
        assert_eq!(batches.casters[2], [run(0, 0, 3), run(1, 4, 1)]);
        batches.instances[3].base_y = 0.1;
        // A copy no map holds.
        batches.instances[0].pos[0] = 500.0;
        batches.cull_casters(&bounds, &[slab(2.5), slab(5.0), slab(100.0)]);
        assert_eq!(batches.casters[2], [run(0, 1, 3), run(1, 4, 1)]);
        batches.clear();
        assert!(batches.casters.iter().all(Vec::is_empty));
    }

    #[test]
    fn a_frame_that_casts_nothing_lists_no_casters() {
        let (props, slices) = world(&[0], None);
        let source = source(&props, &slices);
        let marks = eligibility(&props.meshes);
        let mut base: Vec<GpuMeshSlice> = slices.slices.iter().map(|&(s, _)| s).collect();
        let mut batches = PropBatches::default();
        batches.partition(
            &source,
            &marks,
            &[],
            None,
            usize::MAX,
            &mut [(0, &mut base)],
        );
        assert!(batches.casters.iter().all(Vec::is_empty));
    }
}
