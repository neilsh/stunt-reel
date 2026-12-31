//! GPU Mesh and Display-List Scene Graph Arena.
//!
//! Complies with Architectural Invariants:
//! - `[I2]` Flat contiguous arena allocation (`Vec<SodNode>` indexed by `NodeId(u32)`).
//! - `[I5]` Separation of base meshes from coplanar decal batches.
//!
//! A shape is uploaded unchanged as one vertex/index buffer pair. The static world, the one
//! model that can outgrow a buffer (a `--sidata` world can need 500 MB of vertices), is not
//! uploaded: [`GpuModel::plan_outlined`] plans its nodes, slices and outline on the CPU, and the
//! scene renderer streams the slices a frame draws (`crate::world_stream`), or, in the modern
//! look, draws repeated props instanced (`crate::world_instances`).

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

use crate::camera::prop_draw_words;
use crate::eye_clip::EyeClip;
use crate::gouraud::GpuCorner;
use crate::outline::{Apex, Outlined, own_apexes};
use glam::{Mat4, Vec3, Vec4};
use stunt_core::contracts::{
    CameraTransform, NodeId, RegisterTape, ReplayScratch, SCENERY_PROP, SodModelIr, SodVertex,
    VERTEX_FLAG_DISC, VERTEX_FLAG_SPHERE, VisibilityCondition, arena_index,
};
use stunt_core::scene::GateView;
use stunt_core::world::{
    GROUND_NODE, PropRun, SharedMesh, TerrainRun, UnbakedProps, WorldFaceReplay, WorldFaceReplays,
    placed_position,
};

/// One vertex of the second vertex stream, which follows the first vertex for vertex.
///
/// `apex` is the vertex's apex ([`Outlined`], [`Apex`]): a point and a radius. `prop_shape` is the shape
/// word of a world prop vertex, `shape id + 1` of the prop that placed it ([`PropRun`]), and 0
/// for every other vertex; the plane's shape word reads it, so the fragment stage searches
/// nothing.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct ApexVertex {
    pub(crate) apex: Apex,
    pub(crate) prop_shape: u32,
    /// For a world terrain vertex, [`terrain_word`]; 0 for every other vertex.
    pub(crate) terrain: u32,
}

/// The terrain word of corner `corner` of the patch `run`: `area + 1` in the low half and
/// `across + 1` in the high half, `across` the patch across its edge from this corner to the
/// next ([`TerrainRun::across`]), 0 in the high half when there is none. A terrain line's
/// first end is its edge's first corner, so its word names the patch on each side of the
/// line (`edge_depth` in `mode13h.wgsl`).
pub(crate) fn terrain_word(run: &TerrainRun, corner: usize) -> u32 {
    let across = run
        .across
        .get(corner)
        .copied()
        .flatten()
        .map_or(0, |a| u32::from(a).saturating_add(1));
    (u32::from(run.area).saturating_add(1) & 0xFFFF) | (across << 16)
}

/// Sets the terrain word of each of `stream`'s vertices, which are the source vertices of
/// `range` in order, that lies in one of `runs` (in vertex order, each run as long as its
/// [`TerrainRun::across`]).
pub(crate) fn mark_terrain(stream: &mut [ApexVertex], range: Range<usize>, runs: &[TerrainRun]) {
    let first = runs.partition_point(|run| {
        (run.first_vertex as usize).saturating_add(run.across.len()) <= range.start
    });
    for run in runs.get(first..).unwrap_or_default() {
        let start = run.first_vertex as usize;
        if start >= range.end {
            break;
        }
        for corner in 0..run.across.len() {
            let source = start.saturating_add(corner);
            if let Some(v) = source
                .checked_sub(range.start)
                .filter(|_| range.contains(&source))
                .and_then(|at| stream.get_mut(at))
            {
                v.terrain = terrain_word(run, corner);
            }
        }
    }
}

/// Cached node data inside GPU model representation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct GpuNode {
    /// Arena identifier matching the source `SodNode`.
    pub(crate) id: NodeId,
    /// Authoring or procedural node name.
    pub(crate) name: String,
    /// Child nodes in draw order.
    pub(crate) children: Vec<NodeId>,
    /// Dynamic visibility gate evaluated at presentation time.
    pub(crate) visibility: VisibilityCondition,
    /// The node's geometry; `None` for a pure transform group.
    pub(crate) mesh: Option<GpuMeshSlice>,
    /// Box around this node's slices and every descendant's, in the model's space; `None` when
    /// neither holds a vertex.
    pub(crate) bounds: Option<NodeBounds>,
    /// Whether this node's slices or a descendant's hold a disc's rim vertex
    /// ([`VERTEX_FLAG_DISC`]), which the vertex shader moves off its position under a lens other
    /// than the default (`squeeze_disc`), so [`Self::bounds`] no longer bounds where it draws.
    pub(crate) discs: bool,
}

/// An axis-aligned box in a model's space, the unit of the view-frustum cull.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct NodeBounds {
    /// Corner holding the smallest value on every axis.
    pub(crate) min: Vec3,
    /// Corner holding the largest value on every axis.
    pub(crate) max: Vec3,
}

impl NodeBounds {
    /// The box around a slice's vertex positions, or `None` when there are none.
    pub(crate) fn around(positions: impl Iterator<Item = [f32; 3]>) -> Option<Self> {
        let mut box_: Option<Self> = None;
        for position in positions {
            let point = Vec3::from_array(position);
            box_ = Some(match box_ {
                None => Self {
                    min: point,
                    max: point,
                },
                Some(current) => Self {
                    min: current.min.min(point),
                    max: current.max.max(point),
                },
            });
        }
        box_
    }

    /// This box with *other*'s extent added, if there is one.
    fn union(self, other: Option<Self>) -> Self {
        match other {
            Some(other) => Self {
                min: self.min.min(other.min),
                max: self.max.max(other.max),
            },
            None => self,
        }
    }
}

/// Every node's box: its own slices' vertices and its descendants', as the vertex shader
/// takes them, in the model's space.
///
/// A node's `local_matrix` is not applied: the draw does not apply it either (a slice is
/// drawn with its model's one matrix), so the box is around the vertices that are drawn. The
/// arena numbers a parent before its children (`SodModelIr::allocate_node`), so one pass
/// backward adds each subtree's box to its parent's.
///
/// An `unbaked` node's own box is around its shared mesh's vertices where it places them, so
/// it is the box its baked slice would have.
fn node_bounds(ir: &SodModelIr, unbaked: &UnbakedProps) -> Vec<Option<NodeBounds>> {
    let mut bounds: Vec<Option<NodeBounds>> = vec![None; ir.nodes.len()];
    for mesh in ir.meshes() {
        let Some(own) = NodeBounds::around(mesh.vertices.iter().map(|v| v.position)) else {
            continue;
        };
        if let Some(slot) = bounds.get_mut(mesh.node.id.0 as usize) {
            *slot = Some(own.union(*slot));
        }
    }
    let local: Vec<Option<NodeBounds>> = unbaked
        .meshes
        .iter()
        .map(|mesh| NodeBounds::around(mesh.vertices.iter().map(|v| v.position)))
        .collect();
    for node in &unbaked.nodes {
        let Some(Some(own)) = local.get(node.mesh as usize) else {
            continue;
        };
        let placed = [own.min, own.max]
            .into_iter()
            .map(|p| placed_position(p.to_array(), node.pos, node.base_y));
        if let (Some(own), Some(slot)) = (
            NodeBounds::around(placed),
            bounds.get_mut(node.node.0 as usize),
        ) {
            *slot = Some(own.union(*slot));
        }
    }
    add_subtrees_to_parents(ir, &mut bounds, |subtree, parent| {
        subtree.map_or(parent, |subtree| Some(subtree.union(parent)))
    });
    bounds
}

/// Whether each node's slices or a descendant's hold a disc rim vertex, as [`node_bounds`] boxes
/// them, an `unbaked` node's being its shared mesh's.
fn node_discs(ir: &SodModelIr, unbaked: &UnbakedProps) -> Vec<bool> {
    let mut discs = vec![false; ir.nodes.len()];
    let shared: Vec<bool> = unbaked
        .meshes
        .iter()
        .map(|m| has_disc(&m.vertices))
        .collect();
    let unbaked_meshes = unbaked
        .nodes
        .iter()
        .filter_map(|node| Some((node.node, *shared.get(node.mesh as usize)?)));
    for (node, disc) in ir
        .meshes()
        .map(|mesh| (mesh.node.id, has_disc(mesh.vertices)))
        .chain(unbaked_meshes)
    {
        if disc && let Some(slot) = discs.get_mut(node.0 as usize) {
            *slot = true;
        }
    }
    add_subtrees_to_parents(ir, &mut discs, |subtree, parent| subtree || parent);
    discs
}

/// Whether any of `vertices` is an `OP_PERFDISK` rim vertex ([`VERTEX_FLAG_DISC`] without
/// [`VERTEX_FLAG_SPHERE`]'s other bit): a sphere's corners do not move with the lens, and its
/// disc lies within the box they span.
fn has_disc(vertices: &[SodVertex]) -> bool {
    vertices
        .iter()
        .any(|vertex| vertex.flags & VERTEX_FLAG_SPHERE == VERTEX_FLAG_DISC)
}

/// Folds each node's per-node value, its own slices' plus its descendants' so far, into its
/// parent's with `merge(subtree, parent)`.
fn add_subtrees_to_parents<T: Copy>(ir: &SodModelIr, values: &mut [T], merge: impl Fn(T, T) -> T) {
    for (n, node) in ir.nodes.iter().enumerate().rev() {
        let Some(subtree) = values.get(n).copied() else {
            continue;
        };
        let Some(parent) = node
            .parent
            .and_then(|parent| values.get_mut(parent.0 as usize))
        else {
            continue;
        };
        *parent = merge(subtree, *parent);
    }
}

/// The box around every root's subtree, from [`node_bounds`]; `None` when no root has one.
fn model_bounds(roots: &[NodeId], bounds: &[Option<NodeBounds>]) -> Option<NodeBounds> {
    roots
        .iter()
        .filter_map(|root| bounds.get(root.0 as usize).copied().flatten())
        .reduce(|all, root| all.union(Some(root)))
}

/// Whether any of `bounds` is inside `view_proj`'s view frustum; `false` only when the box lies
/// wholly outside one plane, so a box that touches the frustum is kept.
///
/// `bounds` is in the space `view_proj` takes to clip space. The six planes are its rows, for a
/// clip space whose depth runs over `[0, w]` as `glam::rh::proj::directx` gives and the vertex
/// shader multiplies by: left `w + x`, right `w - x`, bottom `w + y`, top `w - y`, far `z` and
/// near `w - z`, depth being reversed. Under the infinite perspective clip z is the constant
/// near distance, so the far plane keeps every box in front of the eye
/// (`docs/adr/0054-depth-is-reversed-and-infinite.md`).
///
/// The test has no margin: `view_proj` is an `f32` product the GPU does not form, so a box
/// within rounding of a plane can fall either way; such a box covers no more than a
/// sub-pixel sliver of the view.
pub(crate) fn frustum_keeps(view_proj: Mat4, bounds: NodeBounds) -> bool {
    Frustum::from_view_proj(view_proj).classify(bounds) != FrustumHit::Outside
}

/// Result of testing an axis-aligned box against a [`Frustum`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FrustumHit {
    /// Wholly outside at least one clip plane (or touching NaN).
    Outside,
    /// Not wholly outside any plane, and straddling at least one.
    Intersecting,
    /// Wholly inside all six clip planes (so every bounded descendant is too).
    Inside,
}

/// Six clip planes extracted once per frame from a view-projection matrix.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frustum {
    planes: [Vec4; 6],
}

impl Frustum {
    /// Extracts the reversed-depth `[0, w]` clip planes matching [`frustum_keeps`].
    pub(crate) fn from_view_proj(view_proj: Mat4) -> Self {
        let [x, y, z, w] = [
            view_proj.row(0),
            view_proj.row(1),
            view_proj.row(2),
            view_proj.row(3),
        ];
        Self {
            planes: [w + x, w - x, w + y, w - y, z, w - z],
        }
    }

    /// Classifies `bounds` against the six planes using the exact corner test of [`frustum_keeps`].
    pub(crate) fn classify(&self, bounds: NodeBounds) -> FrustumHit {
        let mut inside = true;
        for plane in self.planes {
            let (px, nx) = if plane.x >= 0.0 {
                (bounds.max.x, bounds.min.x)
            } else {
                (bounds.min.x, bounds.max.x)
            };
            let (py, ny) = if plane.y >= 0.0 {
                (bounds.max.y, bounds.min.y)
            } else {
                (bounds.min.y, bounds.max.y)
            };
            let (pz, nz) = if plane.z >= 0.0 {
                (bounds.max.z, bounds.min.z)
            } else {
                (bounds.min.z, bounds.max.z)
            };
            let normal = plane.truncate();
            // Treat NaN as outside to match `frustum_keeps`.
            let p_dist = normal.dot(Vec3::new(px, py, pz)) + plane.w;
            if p_dist.is_nan() || p_dist < 0.0 {
                return FrustumHit::Outside;
            }
            if inside {
                let n_dist = normal.dot(Vec3::new(nx, ny, nz)) + plane.w;
                if n_dist.is_nan() || n_dist < 0.0 {
                    inside = false;
                }
            }
        }
        if inside {
            FrustumHit::Inside
        } else {
            FrustumHit::Intersecting
        }
    }
}

/// Whether the vertex shader may move a disc rim vertex of a model or node that holds `discs`
/// under the lens `disc_depth_scale`, so its box no longer bounds where the vertex draws.
///
/// It rescales a rim vertex's clip depth and `w` about the disc's centre (`squeeze_disc`), which
/// can bring a vertex outside the box's side planes into the view; the default lens sets the
/// scale to exactly 1, where it moves none.
fn squeezes_discs(discs: bool, disc_depth_scale: f32) -> bool {
    #[expect(
        clippy::float_cmp,
        reason = "the default lens sets the scale to exactly 1, where the shader moves no rim"
    )]
    let moved = disc_depth_scale != 1.0;
    discs && moved
}

/// Polygonal geometry slice of a model's index buffer, whose indices address its whole vertex
/// buffer, of the world stream's, or of the ground cache's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub(crate) struct GpuMeshSlice {
    /// First index of the slice within the consolidated index buffer.
    pub(crate) index_offset: u32,
    /// Number of indices in the slice (three per triangle).
    pub(crate) index_count: u32,
    /// Whether the slice is a coplanar decal drawn through the depth-bias pipeline `[I5]`.
    pub(crate) is_decal: bool,
    /// First index of the slice's outline in its model's outline list.
    pub(crate) edge_offset: u32,
    /// Number of outline indices of the slice (two per edge); zero when it has no outline.
    pub(crate) edge_count: u32,
}

/// Base and decal slices with the nodes that own them.
#[derive(Debug, Default)]
pub(crate) struct TaggedSlices {
    /// Base slices, last sibling first.
    pub(crate) base: Vec<(NodeId, GpuMeshSlice)>,
    /// Decal slices, in draw order.
    pub(crate) decals: Vec<(NodeId, GpuMeshSlice)>,
}

/// One world visibility walk's slices: its ground in draw order, then the base and decal slices
/// of the other nodes, each with its node.
#[derive(Debug, Default)]
pub(crate) struct WorldSlices {
    /// Ground slices with their nodes, in draw order.
    pub(crate) ground: Vec<(NodeId, GpuMeshSlice)>,
    /// Base and decal slices of the other nodes.
    pub(crate) tagged: TaggedSlices,
}

/// Where the world stream finds the un-baked props of a planned world
/// ([`GpuModel::plan_outlined`]): each shared mesh's outline, and each un-baked node's slice.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct UnbakedSlices {
    /// The outline of each of [`UnbakedProps::meshes`], two indices into its vertices an edge.
    pub(crate) outlines: Vec<Vec<u32>>,
    /// The outline a decal node draws instead, by mesh, where it differs.
    pub(crate) decal_outlines: BTreeMap<u32, Vec<u32>>,
    /// Each un-baked node's slice, with the node's place in [`UnbakedProps::nodes`], ascending
    /// by index offset. The slices are numbered past the end of the world's index arena and
    /// outline list, back to back in node order, so none names a real index or edge.
    pub(crate) slices: Vec<(GpuMeshSlice, u32)>,
    /// Each of [`UnbakedProps::nodes`]' push rank ([`crate::coplanar::ties`]); empty when
    /// no node is pushed.
    pub(crate) push_ranks: Vec<u8>,
    /// The clear pairs among the tied nodes ([`crate::coplanar::Ties::overtakes`]).
    pub(crate) overtakes: Vec<(u32, u32)>,
}

impl UnbakedSlices {
    /// The outline a node of mesh `mesh` draws, by whether it is a decal node.
    pub(crate) fn outline_of(&self, mesh: u32, is_decal: bool) -> Option<&[u32]> {
        is_decal
            .then(|| self.decal_outlines.get(&mesh))
            .flatten()
            .or_else(|| self.outlines.get(mesh as usize))
            .map(Vec::as_slice)
    }

    /// The bytes of the outlines and slices held.
    pub(crate) fn bytes(&self) -> usize {
        self.outlines
            .iter()
            .chain(self.decal_outlines.values())
            .map(|outline| size_of_val(&**outline))
            .fold(
                size_of_val(&*self.outlines)
                    .saturating_add(size_of_val(&*self.slices))
                    .saturating_add(size_of_val(&*self.push_ranks))
                    .saturating_add(size_of_val(&*self.overtakes)),
                usize::saturating_add,
            )
    }
}

/// GPU-resident representation of a transpiled `SodModelIr`.
#[derive(Debug)]
pub(crate) struct GpuModel {
    /// The model's buffers; `None` for the world, which is planned ([`Self::plan_outlined`])
    /// and drawn from the world stream, the ground cache and the instanced props' arena.
    pub(crate) buffers: Option<GpuBuffers>,
    /// Total vertex count of the source model.
    pub(crate) vertex_count: u32,
    /// Total index count of the source model.
    pub(crate) index_count: u32,
    /// Flat arena of scene nodes per `[I2]`.
    pub(crate) nodes: Vec<GpuNode>,
    /// Root node IDs.
    pub(crate) root_nodes: Vec<NodeId>,
    /// Box around every vertex the model can draw, in its own space: the union of its roots'
    /// [`GpuNode::bounds`], or `None` when it has no mesh. [`Self::rewrite_vertices`] leaves it,
    /// and every node's box, as uploaded.
    pub(crate) bounds: Option<NodeBounds>,
    /// Whether any vertex is a disc's rim vertex ([`VERTEX_FLAG_DISC`]), which the vertex shader
    /// moves off its position under a lens other than the default (`squeeze_disc`).
    pub(crate) discs: bool,
    /// The shape's Gouraud corner buffer and its `@group(3)` bind group
    /// ([`crate::gouraud::walked`]); `None` for a model drawn with the shared empty one.
    pub(crate) corners: Option<CornerBuffer>,
    /// The shape's register program, which decides its facing gates per draw
    /// ([`SodModelIr::register_tape`]); empty for the world.
    pub(crate) register_tape: RegisterTape,
    /// The order its triangles are painted in, for a shape decoded painted
    /// ([`SodModelIr::paint`]); `None` for the world and every other shape.
    pub(crate) paint: Option<crate::paint::PaintOrder>,
    /// Where an eye keeps an actor's body from drawing ([`SodModelIr::hide_inside`]).
    pub(crate) hide_inside: Option<NodeBounds>,
    /// Whether the shape is one of ours ([`SodModelIr::decode`] is `None`), which the parity look
    /// draws off `PLAYONE`'s pixels as an actor ([`ModelUniform::unplaced`]).
    ///
    /// [`ModelUniform::unplaced`]: crate::pipeline::ModelUniform::unplaced
    pub(crate) authored: bool,
    /// Flat pre-order walk plan for the static world; `None` for actors and shapes.
    pub(crate) walk_plan: Option<WalkPlan>,
}

/// A shape's Gouraud corner buffer ([`crate::gouraud::GpuCorner`]) and its bind group.
#[derive(Debug)]
pub(crate) struct CornerBuffer {
    buffer: wgpu::Buffer,
    /// The bind group for `@group(3)`.
    pub(crate) bind_group: wgpu::BindGroup,
    /// How many corners `buffer` holds.
    count: usize,
}

impl GpuModel {
    /// Uploads a `SodModelIr` into GPU buffers.
    ///
    /// Each vertex's apex ([`Outlined`]) is its own position, so no line corner is culled.
    pub(crate) fn from_ir(device: &wgpu::Device, queue: &wgpu::Queue, ir: &SodModelIr) -> Self {
        Self::upload(device, queue, ir, &own_apexes(ir), &[])
    }

    /// Uploads an outlined shape with its apexes and shape words, so its outline corners
    /// cull with the triangles their edges bound.
    pub(crate) fn from_outlined(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        shape: &Outlined,
    ) -> Self {
        Self::upload(device, queue, &shape.ir, &shape.apex, &shape.word)
    }

    /// Whether `eye`, in the model's space, is where it keeps an actor's body from drawing.
    pub(crate) fn hidden_from(&self, eye: Vec3) -> bool {
        self.hide_inside
            .is_some_and(|b| eye.cmpge(b.min).all() && eye.cmple(b.max).all())
    }

    /// This model with the corner buffer `corners`, which its vertices' shape words name, bound
    /// through `layout` (`@group(3)`); unchanged when `corners` is empty.
    #[must_use]
    pub(crate) fn with_corners(
        mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        corners: &[GpuCorner],
    ) -> Self {
        if !corners.is_empty() {
            let (buffer, bind_group) = crate::gouraud::corner_bind_group(device, layout, corners);
            self.corners = Some(CornerBuffer {
                buffer,
                bind_group,
                count: corners.len(),
            });
        }
        self
    }

    /// Uploads `ir` with `apex` and `word`, one per vertex (`word` may be empty), as one
    /// buffer set.
    fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        ir: &SodModelIr,
        apex: &[Apex],
        word: &[u32],
    ) -> Self {
        let (mut model, ..) = Self::plan(ir, None, None, &UnbakedProps::default());
        model.buffers = Some(GpuBuffers::upload(device, queue, ir, apex, word));
        model.authored = ir.decode().is_none();
        model
    }

    /// Plans the model without creating any buffer: its nodes, each with its slice, its box and
    /// its disc flag. With `outlined` (which vertices' triangles the outline takes), each slice
    /// gets its outline, and the outline list is returned; without, the list is empty. Each
    /// `unbaked` node gets its box and disc flag from its shared mesh and, with `outlined`, a
    /// slice of its own ([`UnbakedSlices`]). `ours` is [`Self::plan_outlined`]'s.
    fn plan(
        ir: &SodModelIr,
        outlined: Option<fn(&SodVertex) -> bool>,
        ours: Option<OurProps<'_>>,
        unbaked: &UnbakedProps,
    ) -> (Self, Vec<u32>, UnbakedSlices) {
        // `meshes()` walks the nodes in arena order and already skips a node whose window is
        // unsafe, so each node takes the next mesh if that mesh is its own.
        let mut meshes = ir.meshes().peekable();
        let mut slices: Vec<Option<GpuMeshSlice>> = ir
            .nodes
            .iter()
            .map(|node| {
                let mesh = meshes.next_if(|mesh| std::ptr::eq(mesh.node, node))?;
                // The IR's indices are absolute, so the whole buffer is drawn from vertex 0.
                Some(GpuMeshSlice {
                    index_offset: mesh.index_offset,
                    index_count: arena_index(mesh.indices.len()),
                    is_decal: mesh.is_decal(),
                    edge_offset: 0,
                    edge_count: 0,
                })
            })
            .collect();
        let edges = match outlined {
            Some(keep) => plan_edges(&mut slices, ir, keep, ours),
            None => Vec::new(),
        };
        let unbaked_slices = match outlined {
            Some(keep) => plan_unbaked(&mut slices, ir, unbaked, keep, ours, &edges),
            None => UnbakedSlices::default(),
        };
        let paint =
            crate::paint::PaintOrder::of(ir, &slices.iter().flatten().copied().collect::<Vec<_>>());
        let bounds = node_bounds(ir, unbaked);
        let discs = node_discs(ir, unbaked);
        let any_disc_node = discs.contains(&true);
        let nodes = ir
            .nodes
            .iter()
            .zip(slices)
            .enumerate()
            .map(|(n, (node, mesh))| GpuNode {
                id: node.id,
                name: node.name.clone(),
                children: node.children.clone(),
                visibility: node.visibility,
                mesh,
                bounds: bounds.get(n).copied().flatten(),
                discs: discs.get(n).copied().unwrap_or(false),
            })
            .collect();

        let bounds = model_bounds(&ir.root_nodes, &bounds);
        let model = Self {
            buffers: None,
            vertex_count: arena_index(ir.vertices.len()),
            index_count: arena_index(ir.indices.len()),
            nodes,
            root_nodes: ir.root_nodes.clone(),
            bounds,
            discs: has_disc(&ir.vertices) || any_disc_node,
            corners: None,
            register_tape: ir.register_tape.clone(),
            paint,
            authored: false,
            hide_inside: ir.hide_inside.map(|[min, max]| NodeBounds {
                min: Vec3::from_array(min),
                max: Vec3::from_array(max),
            }),
            walk_plan: None,
        };
        (model, edges, unbaked_slices)
    }

    /// Plans the static world without a device buffer, for the world stream: the model, with no
    /// [`Self::buffers`], its outline list, two indices into `ir.vertices` an edge, and where
    /// the stream finds the `unbaked` props ([`UnbakedSlices`]).
    ///
    /// Each slice's outline is every edge exactly one of its triangles uses, so it costs eight
    /// bytes an edge; triangles with a corner `outlined` rejects are left out. A shared mesh's
    /// outline is computed once, for every node drawing it. An un-baked node's slice is
    /// streamed or instanced from its shared mesh.
    ///
    /// `ours` says which props are our own and how the look outlines them ([`OurProps`]).
    pub(crate) fn plan_outlined(
        ir: &SodModelIr,
        unbaked: &UnbakedProps,
        outlined: fn(&SodVertex) -> bool,
        ours: Option<OurProps<'_>>,
    ) -> (Self, Vec<u32>, UnbakedSlices) {
        let (mut model, edges, unbaked_slices) = Self::plan(ir, Some(outlined), ours, unbaked);
        model.walk_plan = Some(WalkPlan::build(&model.nodes, &model.root_nodes));
        (model, edges, unbaked_slices)
    }

    /// The bytes of the nodes held, their names, child lists and walk plan included; the device
    /// buffers are not counted.
    pub(crate) fn node_bytes(&self) -> usize {
        self.nodes
            .iter()
            .map(|node| node.name.len().saturating_add(size_of_val(&*node.children)))
            .fold(
                size_of_val(&*self.nodes).saturating_add(size_of_val(&*self.root_nodes)),
                usize::saturating_add,
            )
            .saturating_add(self.walk_plan.as_ref().map_or(0, WalkPlan::bytes))
    }

    /// Whether the model's box, taken through `matrix` to `clip`'s coordinates, reaches behind
    /// the eye plane; false for a model with no mesh.
    pub(crate) fn reaches_behind(&self, clip: &EyeClip, matrix: Mat4) -> bool {
        self.bounds.is_some_and(|b| {
            (0..8u8).any(|corner| {
                let pick = |bit: u8, min: f32, max: f32| if corner & bit == 0 { min } else { max };
                let at = Vec3::new(
                    pick(1, b.min.x, b.max.x),
                    pick(2, b.min.y, b.max.y),
                    pick(4, b.min.z, b.max.z),
                );
                // The first plane is the eye's.
                clip.sides(matrix.transform_point3(at).to_array())[0] < 0.0
            })
        })
    }

    /// Whether any vertex the model can draw may land inside `view_proj`'s view frustum, by
    /// [`Self::bounds`] and `frustum_keeps`; false for a model with no mesh. `view_proj` takes a
    /// model vertex to clip space, as the vertex shader does.
    ///
    /// A model with [`Self::discs`] is always kept when `disc_depth_scale` (the camera's) is not
    /// 1: the shader then rescales a rim vertex's clip depth and `w` about the disc's centre,
    /// which can bring a vertex outside the box's side planes into the view.
    pub(crate) fn in_frustum(&self, view_proj: Mat4, disc_depth_scale: f32) -> bool {
        self.bounds.is_some_and(|bounds| {
            squeezes_discs(self.discs, disc_depth_scale) || frustum_keeps(view_proj, bounds)
        })
    }

    /// Overwrites the vertices and apexes with `shape`'s, keeping the indices, nodes and slices, and returns
    /// true; returns false, writing nothing, when `shape`'s vertex or index count differs from
    /// the uploaded model's.
    ///
    /// `shape` must have the indices and nodes the model was uploaded from: only the counts are
    /// checked here, and other indices at equal counts would bind triangles to the wrong
    /// vertices. For a model whose geometry stays and whose vertex attributes change, such as
    /// an actor's shape decoded under another light: it costs two buffer writes instead of a
    /// new model's buffers.
    ///
    /// The corner buffer is overwritten with `corners` too, which must hold as many corners as
    /// the uploaded one; false, writing nothing, when it does not.
    pub(crate) fn rewrite_vertices(
        &self,
        queue: &wgpu::Queue,
        shape: &Outlined,
        corners: &[GpuCorner],
    ) -> bool {
        let ir = &shape.ir;
        if arena_index(ir.vertices.len()) != self.vertex_count
            || arena_index(ir.indices.len()) != self.index_count
            || self.corners.as_ref().map_or(0, |c| c.count) != corners.len()
        {
            return false;
        }
        if let Some(buffers) = &self.buffers {
            buffers.rewrite_vertices(queue, &ir.vertices, &shape.apex, &shape.word);
        }
        if let Some(c) = &self.corners {
            queue.write_buffer(&c.buffer, 0, bytemuck::cast_slice(corners));
        }
        true
    }

    /// The `@group(3)` bind group this model draws with: its own corner buffer's, else
    /// `shared`, the empty one.
    pub(crate) fn corner_group<'a>(&'a self, shared: &'a wgpu::BindGroup) -> &'a wgpu::BindGroup {
        self.corners.as_ref().map_or(shared, |c| &c.bind_group)
    }

    /// Evaluates visibility and collects visible mesh slices split by decal pass flag.
    ///
    /// `verdicts` are this draw's [`RegisterTape`](RegisterTape)
    /// verdicts: a [`VisibilityCondition::FacesEye`] gate whose `replay` indexes one takes it.
    /// `eye` is the camera position in this model's space, which tests the other
    /// [`VisibilityCondition::FacesEye`] gates. `view` is the camera that tests
    /// [`VisibilityCondition::LodBranch`], [`VisibilityCondition::BeyondDepth`] and
    /// [`VisibilityCondition::ScaleReach`] gates, whose points must then be in its space;
    /// without one every subtree branch, every far section and every far object is drawn
    /// and no stand-in is.
    ///
    /// Base slices come last sibling first, decal slices in the nodes' own order: the base
    /// pipeline's `Greater` keeps the first draw of an exact depth tie and the decal pipeline's
    /// `GreaterEqual` the last, so both let `PLAYONE`'s later sibling win the tie.
    pub(crate) fn collect_visible_meshes(
        &self,
        state_mask: u16,
        distance_to_cam: f32,
        eye: Vec3,
        view: Option<&CameraTransform>,
        verdicts: &[bool],
        modern: bool,
    ) -> (Vec<GpuMeshSlice>, Vec<GpuMeshSlice>) {
        VisibleWalk {
            nodes: &self.nodes,
            roots: &self.root_nodes,
            state_mask,
            dist_sq: distance_to_cam * distance_to_cam,
            eye,
            view,
            view_proj: None,
            disc_depth_scale: 1.0,
            flattened_by: None,
            verdicts,
            modern,
        }
        .collect()
    }

    /// [`Self::collect_visible_meshes`] with the slices of the [`GROUND_NODE`] nodes apart, in
    /// draw order: the base and decal slices, then the ground's.
    pub(crate) fn collect_ground_apart(
        &self,
        state_mask: u16,
        distance_to_cam: f32,
        eye: Vec3,
        view: &CameraTransform,
        modern: bool,
    ) -> ((Vec<GpuMeshSlice>, Vec<GpuMeshSlice>), Vec<GpuMeshSlice>) {
        let WorldSlices { ground, tagged } = VisibleWalk {
            nodes: &self.nodes,
            roots: &self.root_nodes,
            state_mask,
            dist_sq: distance_to_cam * distance_to_cam,
            eye,
            view: Some(view),
            view_proj: None,
            disc_depth_scale: 1.0,
            flattened_by: None,
            verdicts: &[],
            modern,
        }
        .collect_world();
        let untag = |tagged: Vec<(NodeId, GpuMeshSlice)>| -> Vec<GpuMeshSlice> {
            tagged.into_iter().map(|(_, m)| m).collect()
        };
        ((untag(tagged.base), untag(tagged.decals)), untag(ground))
    }

    /// [`Self::collect_visible_meshes`] for the shadow draw of an actor whose eye-relative
    /// shadow matrix is `shadow`: each facing gate tests its face flattened by `shadow`, as
    /// `PLAYONE`'s `REJ` reads the vertex registers the flattening matrix produced
    /// ([`faces_flattened`]).
    pub(crate) fn collect_shadow_meshes(
        &self,
        state_mask: u16,
        distance_to_cam: f32,
        shadow: Mat4,
        view: Option<&CameraTransform>,
        modern: bool,
    ) -> (Vec<GpuMeshSlice>, Vec<GpuMeshSlice>) {
        VisibleWalk {
            nodes: &self.nodes,
            roots: &self.root_nodes,
            state_mask,
            dist_sq: distance_to_cam * distance_to_cam,
            eye: Vec3::ZERO,
            view,
            view_proj: None,
            disc_depth_scale: 1.0,
            flattened_by: Some(shadow),
            verdicts: &[],
            modern,
        }
        .collect()
    }

    /// Like [`Self::collect_visible_meshes`] for the static world, with the slices of its
    /// [`GROUND_NODE`] nodes taken out first, in the nodes' own order: ground, base and decal
    /// slices. A ground slice is drawn over whatever is there, so the walk's order is the
    /// order the flat ground is painted in (`stunt_core::world::GROUND_NODE`).
    ///
    /// `view_proj` takes a world vertex to clip space: the camera's `rotation_proj` composed
    /// with the world's eye-relative model matrix ([`crate::camera::eye_relative_matrix`]). A node whose box it cannot
    /// see is skipped with its subtree (`frustum_keeps`), which draws no fewer pixels because
    /// an off-screen slice covers none, and keeps the order of the slices that survive. A node
    /// whose subtree holds disc rim vertices is kept whenever `disc_depth_scale` (the camera's)
    /// is not 1, as [`Self::in_frustum`] keeps a model with them.
    ///
    /// Each base and decal slice comes with its node, so a caller can draw some apart.
    pub(crate) fn collect_world_meshes(
        &self,
        eye: Vec3,
        view: Option<&CameraTransform>,
        view_proj: Mat4,
        disc_depth_scale: f32,
        modern: bool,
        replay_view: Option<[[i16; 3]; 3]>,
    ) -> WorldSlices {
        if let Some(plan) = &self.walk_plan {
            return plan.collect_world(eye, view, view_proj, disc_depth_scale, modern, replay_view);
        }
        VisibleWalk {
            nodes: &self.nodes,
            roots: &self.root_nodes,
            state_mask: 0,
            dist_sq: 0.0,
            eye,
            view,
            view_proj: Some(view_proj),
            disc_depth_scale,
            flattened_by: None,
            verdicts: &[],
            modern,
        }
        .collect_world()
    }

    /// Binds this model's vertex buffers and `indices`, a list of its vertex indices
    /// ([`crate::paint::PaintOrder::append`]), for `draw_indexed` calls on ranges of that list;
    /// false, binding nothing, for a model without buffers.
    pub(crate) fn bind_paint(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        indices: &wgpu::Buffer,
    ) -> bool {
        let Some(buffers) = self.buffers.as_ref() else {
            return false;
        };
        rpass.set_vertex_buffer(0, buffers.vertices.slice(..));
        rpass.set_vertex_buffer(1, buffers.apex.slice(..));
        rpass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        true
    }

    /// Encodes `meshes` into `rpass`; nothing for a model without buffers.
    ///
    /// The pipeline and bind groups must already be set.
    pub(crate) fn draw_slices(&self, rpass: &mut wgpu::RenderPass<'_>, meshes: &[GpuMeshSlice]) {
        let Some(buffers) = self.buffers.as_ref().filter(|_| !meshes.is_empty()) else {
            return;
        };
        rpass.set_vertex_buffer(0, buffers.vertices.slice(..));
        rpass.set_vertex_buffer(1, buffers.apex.slice(..));
        rpass.set_index_buffer(buffers.indices.slice(..), wgpu::IndexFormat::Uint32);
        for mesh in meshes {
            rpass.draw_indexed(
                mesh.index_offset..mesh.index_offset.saturating_add(mesh.index_count),
                0,
                0..1,
            );
        }
    }
}

/// The world's placed props of ours, and how a look outlines them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OurProps<'a> {
    /// The world's prop runs: a shared mesh that is [`PropRun::authored`], and a prop vertex in
    /// an authored run or in none, which is the open island's own scenery, is ours.
    pub runs: &'a [PropRun],
    /// Whether the look keeps our outlines only on thin parts and marks, as the modern look does
    /// (not [`outlines_all`]); it outlines our [`shared_corners`] as one in decals alone, where
    /// the parity look does in every slice.
    ///
    /// [`shared_corners`]: crate::outline::shared_corners
    pub thinned: bool,
}

/// Fills in each slice's outline and returns the model's outline list.
pub(crate) fn plan_edges(
    slices: &mut [Option<GpuMeshSlice>],
    ir: &SodModelIr,
    keep: fn(&SodVertex) -> bool,
    ours: Option<OurProps<'_>>,
) -> Vec<u32> {
    let kept = |i: u32| ir.vertices.get(i as usize).is_some_and(keep);
    let mut edges = Vec::new();
    for slice in slices.iter_mut() {
        let start = slice.map_or(0, |s| s.index_offset as usize);
        let triangles = slice.and_then(|s| {
            let end = start.checked_add(s.index_count as usize)?;
            ir.indices.get(start..end)
        });
        if let (Some(slice), Some(triangles)) = (slice.as_mut(), triangles) {
            let is_ours = |t: &[u32; 3]| {
                let i = t[0];
                ours.is_some_and(|o| {
                    ir.vertices
                        .get(i as usize)
                        .is_some_and(|v| is_our_prop(v, i, o.runs))
                })
            };
            let counted = if ours.is_some_and(|o| !o.thinned || slice.is_decal) {
                crate::outline::shared_corners(&ir.vertices, triangles, is_ours)
            } else {
                triangles.to_vec()
            };
            let mut found = crate::outline::numbered_boundary_edges(triangles, &counted, kept);
            // A decal's mark has no rim to leave unoutlined, only specks.
            if ours.is_some_and(|o| o.thinned) {
                let skip = if slice.is_decal {
                    crate::outline::specks(&ir.vertices, triangles)
                } else {
                    crate::outline::unoutlined(&ir.vertices, triangles)
                };
                found.retain(|&(_, number)| {
                    let Some(t) = triangles.as_chunks::<3>().0.get(number) else {
                        return false;
                    };
                    !(is_ours(t) && skip.get(number) == Some(&true))
                });
            }
            slice.edge_offset = arena_index(edges.len());
            slice.edge_count = u32::try_from(found.len())
                .unwrap_or(u32::MAX)
                .saturating_mul(2);
            edges.extend(found.into_iter().flat_map(|(edge, _)| edge));
        }
    }
    edges
}

/// Whether the world vertex `v`, number `i`, is a prop of ours: a prop vertex in an authored
/// run of `runs`, or in none.
pub(crate) fn is_our_prop(v: &SodVertex, i: u32, runs: &[PropRun]) -> bool {
    v.scenery_class == SCENERY_PROP
        && runs
            .get(runs.partition_point(|run| run.end <= i))
            .filter(|run| run.first <= i)
            .is_none_or(|run| run.authored)
}

/// Gives each `unbaked` node a slice past the end of `ir`'s index arena and of `edges`, in
/// node order, in place of its empty one; returns those slices with each shared mesh's
/// outline, the triangles with a corner `keep` rejects left out. `ours` is [`plan_edges`]': an
/// authored mesh is one of ours.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "the virtual offsets count the indices and outline indices the baked world would hold, far below u32::MAX"
)]
fn plan_unbaked(
    slices: &mut [Option<GpuMeshSlice>],
    ir: &SodModelIr,
    unbaked: &UnbakedProps,
    keep: fn(&SodVertex) -> bool,
    ours: Option<OurProps<'_>>,
    edges: &[u32],
) -> UnbakedSlices {
    let thinned = ours.is_some_and(|o| o.thinned);
    let outline = |mesh: &SharedMesh, decal: bool| -> Vec<u32> {
        let skip = match (thinned && mesh.authored, decal) {
            (true, false) => crate::outline::unoutlined(&mesh.vertices, &mesh.indices),
            (true, true) => crate::outline::specks(&mesh.vertices, &mesh.indices),
            (false, _) => Vec::new(),
        };
        let counted = if ours.is_some() && mesh.authored && (!thinned || decal) {
            crate::outline::shared_corners(&mesh.vertices, &mesh.indices, |_| true)
        } else {
            mesh.indices.clone()
        };
        crate::outline::numbered_boundary_edges(&mesh.indices, &counted, |i| {
            mesh.vertices.get(i as usize).is_some_and(keep)
        })
        .into_iter()
        .filter(|&(_, number)| skip.get(number) != Some(&true))
        .flat_map(|(edge, _)| edge)
        .collect()
    };
    // Where the look thins ours, a decal node's outline is its own.
    let decal_outlines = unbaked
        .nodes
        .iter()
        .filter(|node| {
            thinned
                && slices
                    .get(node.node.0 as usize)
                    .and_then(Option::as_ref)
                    .is_some_and(|slice| slice.is_decal)
        })
        .filter_map(|node| Some((node.mesh, unbaked.meshes.get(node.mesh as usize)?)))
        .filter(|(_, mesh)| mesh.authored)
        .fold(BTreeMap::new(), |mut found, (m, mesh)| {
            found.entry(m).or_insert_with(|| outline(mesh, true));
            found
        });
    let mut planned = UnbakedSlices {
        outlines: unbaked.meshes.iter().map(|m| outline(m, false)).collect(),
        decal_outlines,
        ..UnbakedSlices::default()
    };
    let mut index_at = arena_index(ir.indices.len());
    let mut edge_at = arena_index(edges.len());
    let mut table = Vec::with_capacity(unbaked.nodes.len());
    for (k, node) in (0..).zip(&unbaked.nodes) {
        let m = node.mesh as usize;
        #[expect(
            clippy::expect_used,
            reason = "the bake guarantees the invariant the `expect` message states"
        )]
        let (mesh, slot) = unbaked
            .meshes
            .get(m)
            .zip(
                slices
                    .get_mut(node.node.0 as usize)
                    .and_then(Option::as_mut),
            )
            .expect(
                "an un-baked node is a mesh node of `ir` with an empty, in-range window, over \
                 one of `unbaked`'s meshes, as the bake leaves it",
            );
        let outline = planned
            .outline_of(node.mesh, slot.is_decal)
            .unwrap_or_default();
        *slot = GpuMeshSlice {
            index_offset: index_at,
            index_count: arena_index(mesh.indices.len()),
            is_decal: slot.is_decal,
            edge_offset: edge_at,
            edge_count: arena_index(outline.len()),
        };
        index_at += slot.index_count;
        edge_at += slot.edge_count;
        table.push((*slot, k));
    }
    planned.slices = table;
    planned
}

/// The vertex, apex and index buffers of a [`GpuModel`].
#[derive(Debug)]
pub(crate) struct GpuBuffers {
    /// The vertices.
    pub(crate) vertices: wgpu::Buffer,
    /// The second vertex stream ([`ApexVertex`]: each vertex's apex and prop shape word), in
    /// `vertices`' order.
    pub(crate) apex: wgpu::Buffer,
    /// The 32-bit indices.
    pub(crate) indices: wgpu::Buffer,
}

impl GpuBuffers {
    fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        ir: &SodModelIr,
        apex: &[Apex],
        word: &[u32],
    ) -> Self {
        let vertex_count = ir.vertices.len();
        let vertex_bytes: &[u8] = bytemuck::cast_slice(&ir.vertices);
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(&format!("{}_vertex_buffer", ir.name)),
            size: u64::try_from(vertex_count.max(1))
                .unwrap_or(u64::MAX)
                .saturating_mul(size_of::<SodVertex>() as u64),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !vertex_bytes.is_empty() {
            queue.write_buffer(&vertex_buffer, 0, vertex_bytes);
        }
        // Filled where it is mapped, so the stream is built once, in place.
        let apex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(&format!("{}_apex_buffer", ir.name)),
            size: u64::try_from(vertex_count.max(1))
                .unwrap_or(u64::MAX)
                .saturating_mul(size_of::<ApexVertex>() as u64),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: true,
        });
        {
            #[expect(
                clippy::expect_used,
                reason = "a buffer created mapped maps its whole range"
            )]
            let mut mapped = apex_buffer
                .slice(..)
                .get_mapped_range_mut()
                .expect("a buffer created mapped maps its whole range");
            // A shape has no prop runs: its vertices' shape words are its Gouraud corners'.
            let stream = with_words(apex_vertices(apex, 0..vertex_count, &[]), word);
            let bytes: &[u8] = bytemuck::cast_slice(&stream);
            mapped.slice(..bytes.len()).copy_from_slice(bytes);
        }
        apex_buffer.unmap();

        let index_bytes: &[u8] = bytemuck::cast_slice(&ir.indices);
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(&format!("{}_index_buffer", ir.name)),
            size: (index_bytes.len().max(size_of::<u32>())) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !index_bytes.is_empty() {
            queue.write_buffer(&index_buffer, 0, index_bytes);
        }
        Self {
            vertices: vertex_buffer,
            apex: apex_buffer,
            indices: index_buffer,
        }
    }

    /// Writes `vertices` and their apexes over the uploaded ones, one write each, since each
    /// write allocates a staging buffer (`research/render-perf/lavapipe-render-time.md`).
    fn rewrite_vertices(
        &self,
        queue: &wgpu::Queue,
        vertices: &[SodVertex],
        apex: &[Apex],
        word: &[u32],
    ) {
        let stream = with_words(apex_vertices(apex, 0..vertices.len(), &[]), word);
        if !stream.is_empty() {
            queue.write_buffer(&self.apex, 0, bytemuck::cast_slice(&stream));
        }
        if !vertices.is_empty() {
            queue.write_buffer(&self.vertices, 0, bytemuck::cast_slice(vertices));
        }
    }
}

/// `stream`, each vertex taking its entry of `word` as its shape word, 0 past its end.
fn with_words(stream: impl Iterator<Item = ApexVertex>, word: &[u32]) -> Vec<ApexVertex> {
    stream
        .enumerate()
        .map(|(i, v)| ApexVertex {
            prop_shape: word.get(i).copied().unwrap_or(0),
            ..v
        })
        .collect()
}

/// `apex`'s `range` as [`ApexVertex`]es, each with the shape word of the run in `runs` (in
/// vertex order) that holds its source vertex, 0 when none does; nothing when the range leaves
/// `apex`.
pub(crate) fn apex_vertices<'a>(
    apex: &'a [Apex],
    range: Range<usize>,
    runs: &'a [PropRun],
) -> impl Iterator<Item = ApexVertex> + 'a {
    let window = apex.get(range.clone()).unwrap_or_default();
    shaped(window.iter().copied(), range, runs)
}

/// `apexes`, one per source vertex of `range`, as [`ApexVertex`]es with their runs' shape
/// words, as [`apex_vertices`] gives them.
pub(crate) fn shaped<'a>(
    apexes: impl Iterator<Item = Apex> + 'a,
    range: Range<usize>,
    runs: &'a [PropRun],
) -> impl Iterator<Item = ApexVertex> + 'a {
    let mut run = runs.partition_point(|run| run.end as usize <= range.start);
    apexes.zip(range).map(move |(apex, source)| {
        while runs.get(run).is_some_and(|r| r.end as usize <= source) {
            run = run.saturating_add(1);
        }
        let prop_shape = runs
            .get(run)
            .filter(|r| r.first as usize <= source)
            .map_or(0, |r| u32::from(r.shape).saturating_add(1));
        ApexVertex {
            apex,
            prop_shape,
            terrain: 0,
        }
    })
}

/// One visibility pass over a model's node arena from `roots`, for
/// [`GpuModel::collect_visible_meshes`].
struct VisibleWalk<'a> {
    nodes: &'a [GpuNode],
    roots: &'a [NodeId],
    state_mask: u16,
    dist_sq: f32,
    eye: Vec3,
    view: Option<&'a CameraTransform>,
    /// The matrix the vertex shader takes a vertex of the model to clip space by, for the
    /// world's view-frustum cull; `None` draws every node the gates keep.
    view_proj: Option<Mat4>,
    /// The camera's disc depth scale, which decides whether a node with disc rim vertices can be
    /// culled by its box ([`squeezes_discs`]); read only with `view_proj`.
    disc_depth_scale: f32,
    /// The eye-relative shadow matrix of a shadow draw, which takes a [`VisibilityCondition::FacesEye`]
    /// face to the plane it is flattened on before testing it ([`faces_flattened`]); `None` tests
    /// the face where it is, against `eye`.
    flattened_by: Option<Mat4>,
    /// This draw's [`RegisterTape::replay`](RegisterTape::replay)
    /// verdicts, which decide each facing gate that names one; a gate past its end, or with
    /// none, tests its plane.
    verdicts: &'a [bool],
    /// Whether the draw is in the modern look, which alone keeps [`VisibilityCondition::ModernLook`] nodes.
    modern: bool,
}

/// Whether a face points at the eye once `shadow`, an eye-relative shadow matrix, flattens it.
///
/// `PLAYONE`'s `REJ` computes the face normal `(a - b) x (c - b)` from the vertex registers,
/// which hold the points the draw matrix produced, and tests it against `b` plus the object's
/// origin relative to the eye
/// (`research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis`). In a shadow draw
/// that matrix flattens the shape onto the ground plane (`0x1C0D`), so a face is tested where the
/// shadow puts it: the normal is `shadow`'s linear part's cofactor matrix times the model-space
/// normal, the point is the flattened one, and the eye is the origin.
fn faces_flattened(shadow: &Mat4, point: Vec3, normal: Vec3) -> bool {
    let linear = glam::Mat3::from_mat4(*shadow);
    let cofactor = glam::Mat3::from_cols(
        linear.y_axis.cross(linear.z_axis),
        linear.z_axis.cross(linear.x_axis),
        linear.x_axis.cross(linear.y_axis),
    );
    (cofactor * normal).dot(shadow.transform_point3(point)) < 0.0
}

impl VisibleWalk<'_> {
    /// The visible base slices, last sibling first, and decal slices, in draw order.
    fn collect(&self) -> (Vec<GpuMeshSlice>, Vec<GpuMeshSlice>) {
        let WorldSlices { tagged, .. } = self.split(|_| false);
        let untag = |tagged: Vec<(NodeId, GpuMeshSlice)>| tagged.into_iter().map(|(_, m)| m);
        (untag(tagged.base).collect(), untag(tagged.decals).collect())
    }

    /// The visible ground slices in draw order, then [`Self::collect`]'s base and decal
    /// slices of the other nodes, each with its node.
    fn collect_world(&self) -> WorldSlices {
        self.split(|node| node.name == GROUND_NODE)
    }

    /// The visible slices of the nodes `is_ground` picks, in draw order, then the others'
    /// base slices, last sibling first, and decal slices, in draw order, each with its node.
    fn split(&self, is_ground: impl Fn(&GpuNode) -> bool) -> WorldSlices {
        let mut ground = Vec::new();
        let mut base = Vec::new();
        let mut decals = Vec::new();
        let gates = self.view.map(GateView::new);
        self.walk(false, gates.as_ref(), |node, mesh| {
            if !is_ground(node) && !mesh.is_decal {
                base.push((node.id, mesh));
            }
        });
        self.walk(true, gates.as_ref(), |node, mesh| {
            if is_ground(node) {
                ground.push((node.id, mesh));
            } else if mesh.is_decal {
                decals.push((node.id, mesh));
            }
        });
        WorldSlices {
            ground,
            tagged: TaggedSlices { base, decals },
        }
    }

    /// Calls `emit` with each slice of every visible node and the node, depth first:
    /// siblings in draw order when `forward`, last sibling first otherwise.
    fn walk(
        &self,
        forward: bool,
        gates: Option<&GateView>,
        mut emit: impl FnMut(&GpuNode, GpuMeshSlice),
    ) {
        let mut stack: Vec<NodeId> = Vec::new();
        if forward {
            stack.extend(self.roots.iter().rev());
        } else {
            stack.extend(self.roots);
        }
        while let Some(node_id) = stack.pop() {
            let Some(node) = self.nodes.get(node_id.0 as usize) else {
                continue;
            };
            // Off-screen geometry draws no pixels, and skipping it keeps the survivors' order.
            if let Some(view_proj) = self.view_proj
                && let Some(bounds) = node.bounds
                && !squeezes_discs(node.discs, self.disc_depth_scale)
                && !frustum_keeps(view_proj, bounds)
            {
                continue;
            }
            if !self.is_visible(&node.visibility, gates) {
                continue;
            }
            if let Some(mesh) = node.mesh {
                emit(node, mesh);
            }
            if forward {
                stack.extend(node.children.iter().rev());
            } else {
                stack.extend(&node.children);
            }
        }
    }

    fn is_visible(&self, visibility: &VisibilityCondition, gates: Option<&GateView>) -> bool {
        node_visible(
            visibility,
            self.state_mask,
            self.dist_sq,
            self.eye,
            gates,
            self.flattened_by,
            self.verdicts,
            self.modern,
        )
    }
}

/// Evaluates whether a node's visibility gate keeps it drawn.
#[expect(
    clippy::too_many_arguments,
    reason = "shared visibility gate inputs for both VisibleWalk and WalkPlan"
)]
fn node_visible(
    visibility: &VisibilityCondition,
    state_mask: u16,
    dist_sq: f32,
    eye: Vec3,
    gates: Option<&GateView>,
    flattened_by: Option<Mat4>,
    verdicts: &[bool],
    modern: bool,
) -> bool {
    match *visibility {
        // An angle cone is not tested here, so it defaults to visible.
        VisibilityCondition::Always | VisibilityCondition::AngleCone { .. } => true,
        VisibilityCondition::LodDistanceSq(max_sq) => dist_sq <= max_sq,
        VisibilityCondition::FacesEye {
            point,
            normal,
            replay,
        } => {
            let (point, normal) = (Vec3::from_array(point), Vec3::from_array(normal));
            let replayed = replay.and_then(|at| verdicts.get(usize::from(at)));
            match (flattened_by, replayed) {
                (Some(shadow), _) => faces_flattened(&shadow, point, normal),
                (None, Some(&drawn)) => drawn,
                (None, None) => normal.dot(point - eye) < 0.0,
            }
        }
        VisibilityCondition::ActorState { mask, expected } => (state_mask & mask) == expected,
        VisibilityCondition::LodBranch { near, .. } => gates.map_or(near, |g| g.holds(visibility)),
        VisibilityCondition::BeyondDepth { point, depth } => {
            gates.is_none_or(|g| g.view_depth_exceeds(point, depth))
        }
        VisibilityCondition::ScaleReach { .. } => gates.is_none_or(|g| g.holds(visibility)),
        VisibilityCondition::ModernLook => modern,
    }
}

const NO_MESH: u32 = u32::MAX;
const NO_GATE: u32 = u32::MAX;
const KIND_MASK: u8 = 0b11;
const KIND_BASE: u8 = 1;
const KIND_DECAL: u8 = 2;
const KIND_GROUND: u8 = 3;
const FLAG_DISCS: u8 = 1 << 2;
const FLAG_HAS_BOUNDS: u8 = 1 << 3;

/// One node of a flattened forward-DFS pre-order [`WalkPlan`].
#[derive(Debug, Clone, Copy)]
struct WalkNode {
    /// Index in `WalkPlan::nodes` immediately after this node's subtree.
    skip: u32,
    /// Index into `WalkPlan::meshes`, or [`NO_MESH`].
    mesh: u32,
    /// Index into `WalkPlan::gates`, or [`NO_GATE`] for unconditional nodes.
    gate: u32,
    /// Axis-aligned bounds `[min.x, min.y, min.z, max.x, max.y, max.z]`, valid if `FLAG_HAS_BOUNDS`.
    bounds: [f32; 6],
    /// Kind (`0..=3` in low 2 bits), [`FLAG_DISCS`], and [`FLAG_HAS_BOUNDS`].
    flags: u8,
}

impl WalkNode {
    fn kind(self) -> u8 {
        self.flags & KIND_MASK
    }

    fn discs(self) -> bool {
        self.flags & FLAG_DISCS != 0
    }

    fn bounds(self) -> Option<NodeBounds> {
        (self.flags & FLAG_HAS_BOUNDS != 0).then(|| NodeBounds {
            min: Vec3::new(self.bounds[0], self.bounds[1], self.bounds[2]),
            max: Vec3::new(self.bounds[3], self.bounds[4], self.bounds[5]),
        })
    }
}

/// Flat forward-DFS pre-order walk plan for the static world.
///
/// One forward scan yields `ground` and `decals` in forward pre-order and `base` in backward
/// pre-order (reverse of forward post-order), matching [`VisibleWalk::collect_world`].
#[derive(Debug, Clone)]
pub(crate) struct WalkPlan {
    nodes: Vec<WalkNode>,
    meshes: Vec<(NodeId, GpuMeshSlice)>,
    gates: Vec<VisibilityCondition>,
    /// The node of each gate.
    gate_nodes: Vec<NodeId>,
    /// The register tapes [`Self::gate_replays`] index.
    tapes: Vec<RegisterTape>,
    /// Per gate, the register verdict that decides it under a game view; empty when the plan
    /// replays none.
    gate_replays: Vec<Option<WorldFaceReplay>>,
    /// True when every bounded descendant sits inside every bounded ancestor (explicit `>=`/`<=`).
    inside_safe: bool,
}

impl WalkPlan {
    /// Builds a flat pre-order plan from `nodes` and `roots`.
    pub(crate) fn build(nodes: &[GpuNode], roots: &[NodeId]) -> Self {
        let mut plan = Self {
            nodes: Vec::with_capacity(nodes.len()),
            meshes: Vec::new(),
            gates: Vec::new(),
            gate_nodes: Vec::new(),
            tapes: Vec::new(),
            gate_replays: Vec::new(),
            inside_safe: true,
        };
        for &root in roots {
            plan.push_subtree(nodes, root, None);
        }
        plan
    }

    /// Records, beside each gate of `nodes` that `replays` names, the verdict that decides it.
    pub(crate) fn bind_replays(&mut self, replays: &WorldFaceReplays) {
        let gate_of: HashMap<NodeId, WorldFaceReplay> = replays.nodes.iter().copied().collect();
        self.tapes.clone_from(&replays.tapes);
        self.gate_replays = self
            .gate_nodes
            .iter()
            .map(|id| gate_of.get(id).copied())
            .collect();
    }

    /// The tapes and the per-gate verdicts [`Self::bind_replays`] recorded.
    pub(crate) fn replays(&self) -> (&[RegisterTape], &[Option<WorldFaceReplay>]) {
        (&self.tapes, &self.gate_replays)
    }

    /// Restores what [`Self::replays`] gave, of a plan built over the same nodes.
    pub(crate) fn set_replays(
        &mut self,
        tapes: Vec<RegisterTape>,
        gate_replays: Vec<Option<WorldFaceReplay>>,
    ) {
        self.tapes = tapes;
        self.gate_replays = gate_replays;
    }

    /// The bytes of the plan's tables, allocator overhead aside.
    pub(crate) fn bytes(&self) -> usize {
        size_of_val(&*self.nodes)
            .saturating_add(size_of_val(&*self.meshes))
            .saturating_add(size_of_val(&*self.gates))
            .saturating_add(size_of_val(&*self.gate_nodes))
            .saturating_add(size_of_val(&*self.gate_replays))
            .saturating_add(
                self.tapes
                    .iter()
                    .map(|tape| size_of_val(tape).saturating_add(size_of_val(&*tape.steps)))
                    .sum(),
            )
    }

    fn push_subtree(&mut self, nodes: &[GpuNode], node_id: NodeId, ancestor: Option<NodeBounds>) {
        let Some(node) = nodes.get(node_id.0 as usize) else {
            return;
        };
        let next_ancestor = match (ancestor, node.bounds) {
            (Some(anc), Some(child)) => {
                if !(child.min.x >= anc.min.x
                    && child.max.x <= anc.max.x
                    && child.min.y >= anc.min.y
                    && child.max.y <= anc.max.y
                    && child.min.z >= anc.min.z
                    && child.max.z <= anc.max.z)
                {
                    self.inside_safe = false;
                }
                Some(child)
            }
            (None, Some(child)) => Some(child),
            (anc, None) => anc,
        };
        let mut flags = 0u8;
        let mesh = if let Some(slice) = node.mesh {
            let kind = if node.name == GROUND_NODE {
                KIND_GROUND
            } else if slice.is_decal {
                KIND_DECAL
            } else {
                KIND_BASE
            };
            flags |= kind;
            let idx = arena_index(self.meshes.len());
            self.meshes.push((node.id, slice));
            idx
        } else {
            NO_MESH
        };
        if node.discs {
            flags |= FLAG_DISCS;
        }
        let bounds = if let Some(b) = node.bounds {
            flags |= FLAG_HAS_BOUNDS;
            [b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z]
        } else {
            [0.0; 6]
        };
        let gate = if matches!(
            node.visibility,
            VisibilityCondition::Always | VisibilityCondition::AngleCone { .. }
        ) {
            NO_GATE
        } else {
            let idx = arena_index(self.gates.len());
            self.gates.push(node.visibility);
            self.gate_nodes.push(node.id);
            idx
        };
        let at = self.nodes.len();
        self.nodes.push(WalkNode {
            skip: 0,
            mesh,
            gate,
            bounds,
            flags,
        });
        for &child in &node.children {
            self.push_subtree(nodes, child, next_ancestor);
        }
        let end = arena_index(self.nodes.len());
        if let Some(slot) = self.nodes.get_mut(at) {
            slot.skip = end;
        }
    }

    /// Walks the world once, matching [`VisibleWalk::collect_world`]. With `replay_view`,
    /// the game camera's view matrix, a gate [`Self::bind_replays`] named takes its register
    /// verdict ([`prop_draw_words`]) instead of its plane.
    pub(crate) fn collect_world(
        &self,
        eye: Vec3,
        view: Option<&CameraTransform>,
        view_proj: Mat4,
        disc_depth_scale: f32,
        modern: bool,
        replay_view: Option<[[i16; 3]; 3]>,
    ) -> WorldSlices {
        let mut replayer = replay_view.map(|view| WorldReplayer::new(view, eye));
        let mut ground = Vec::new();
        let mut base = Vec::new();
        let mut decals = Vec::new();
        let mut exit_stack: Vec<(u32, (NodeId, GpuMeshSlice))> = Vec::new();
        let frustum = Frustum::from_view_proj(view_proj);
        let gates = view.map(GateView::new);
        let mut inside_until = 0u32;
        let mut i = 0u32;
        while let Some(&node) = self.nodes.get(i as usize) {
            while let Some(&(end, _)) = exit_stack.last() {
                if i < end {
                    break;
                }
                if let Some((_, entry)) = exit_stack.pop() {
                    base.push(entry);
                }
            }
            if i >= inside_until
                && let Some(bounds) = node.bounds()
            {
                match frustum.classify(bounds) {
                    FrustumHit::Outside if !squeezes_discs(node.discs(), disc_depth_scale) => {
                        i = node.skip;
                        continue;
                    }
                    FrustumHit::Inside if self.inside_safe => {
                        inside_until = node.skip;
                    }
                    _ => {}
                }
            }
            if node.gate != NO_GATE
                && let Some(&cond) = self.gates.get(node.gate as usize)
                && !{
                    let mut cond = cond;
                    let mut verdicts: &[bool] = &[];
                    if let Some(replayer) = &mut replayer
                        && let Some(&Some(face)) = self.gate_replays.get(node.gate as usize)
                        && let VisibilityCondition::FacesEye { replay, .. } = &mut cond
                    {
                        *replay = Some(face.verdict);
                        verdicts = replayer.verdicts(&self.tapes, face);
                    }
                    node_visible(&cond, 0, 0.0, eye, gates.as_ref(), None, verdicts, modern)
                }
            {
                i = node.skip;
                continue;
            }
            if node.mesh != NO_MESH
                && let Some(&entry) = self.meshes.get(node.mesh as usize)
            {
                match node.kind() {
                    KIND_GROUND => ground.push(entry),
                    KIND_DECAL => decals.push(entry),
                    KIND_BASE => {
                        let next = i.saturating_add(1);
                        if node.skip == next {
                            base.push(entry);
                        } else {
                            exit_stack.push((node.skip, entry));
                        }
                    }
                    _ => {}
                }
            }
            i = i.saturating_add(1);
        }
        while let Some((_, entry)) = exit_stack.pop() {
            base.push(entry);
        }
        base.reverse();
        WorldSlices {
            ground,
            tagged: TaggedSlices { base, decals },
        }
    }
}

/// The last world shape replayed on a walk, its verdicts kept for its other gates.
struct WorldReplayer {
    view: [[i16; 3]; 3],
    eye: Vec3,
    scratch: ReplayScratch,
    last: Option<(u16, [u32; 3])>,
    verdicts: Vec<bool>,
}

impl WorldReplayer {
    fn new(view: [[i16; 3]; 3], eye: Vec3) -> Self {
        Self {
            view,
            eye,
            scratch: ReplayScratch::default(),
            last: None,
            verdicts: Vec::new(),
        }
    }

    /// The verdicts of `face`'s shape at its place, empty where the draw has no words, so
    /// that its gates keep their planes.
    fn verdicts(&mut self, tapes: &[RegisterTape], face: WorldFaceReplay) -> &[bool] {
        let key = (face.tape, face.pos.map(f32::to_bits));
        if self.last != Some(key) {
            self.last = Some(key);
            self.verdicts.clear();
            if let Some(tape) = tapes.get(usize::from(face.tape))
                && let Some(words) = prop_draw_words(
                    self.view,
                    self.eye,
                    face.pos,
                    tape.scale_index,
                    tape.ground_y_offset,
                )
            {
                tape.replay_into(&words, &mut self.scratch, &mut self.verdicts);
            }
        }
        &self.verdicts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::contracts::TapeStep;

    /// A stream window from source vertex 2 marks the corners of the patch it holds with
    /// their area and the area across each edge, and leaves every other vertex unmarked.
    #[test]
    fn a_terrain_corner_carries_its_area_and_the_area_across_its_edge() {
        let runs = [TerrainRun {
            first_vertex: 3,
            area: 4,
            across: vec![Some(9), None, Some(0)],
        }];
        let mut stream = vec![ApexVertex::default(); 5];
        mark_terrain(&mut stream, 2..7, &runs);
        let words: Vec<u32> = stream.iter().map(|v| v.terrain).collect();
        assert_eq!(words, [0, 5 | (10 << 16), 5, 5 | (1 << 16), 0]);
    }

    #[test]
    fn a_flattened_face_faces_the_eye_by_its_vertical_normal() {
        // A level plane 0.15 m below the eye, which stands inside the shape.
        let shadow = Mat4::from_cols_array(&[
            1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -0.15, 0.0, 1.0,
        ]);
        let point = Vec3::new(0.1, 0.3, 0.2);
        // A roof faces up and is seen from above once flattened, though the eye is below it.
        assert!(faces_flattened(&shadow, point, Vec3::Y));
        // A floor faces down, and a wall flattens to no area.
        assert!(!faces_flattened(&shadow, point, -Vec3::Y));
        assert!(!faces_flattened(&shadow, point, Vec3::X));
    }

    /// A slice of `index_count` indices from `index_offset`, before its outline is planned.
    fn slice(index_offset: u32, index_count: u32) -> GpuMeshSlice {
        GpuMeshSlice {
            index_offset,
            index_count,
            is_decal: false,
            edge_offset: 0,
            edge_count: 0,
        }
    }

    /// A unit quad of two triangles, as a model with one mesh node.
    fn quad_ir() -> SodModelIr {
        let vertex = |x: f32, y: f32| SodVertex {
            position: [x, y, 0.0],
            normal: [0.0, 0.0, 1.0],
            palette_index: 7,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        let mut ir = SodModelIr::new("QUAD");
        ir.vertices = vec![
            vertex(0.0, 0.0),
            vertex(1.0, 0.0),
            vertex(1.0, 1.0),
            vertex(0.0, 1.0),
        ];
        ir.indices = vec![0, 1, 2, 0, 2, 3];
        ir
    }

    #[test]
    fn a_slice_is_outlined_without_its_diagonal() {
        let ir = quad_ir();
        let mut slices = [Some(slice(0, 6)), None];
        let edges = plan_edges(&mut slices, &ir, |_| true, None);
        assert_eq!(edges, vec![0, 1, 1, 2, 2, 3, 3, 0]);
        let planned = slices[0].expect("a mesh");
        assert_eq!((planned.edge_offset, planned.edge_count), (0, 8));
        assert_eq!(slices[1], None);
        // Rejecting every vertex leaves no outline.
        let edges = plan_edges(&mut slices, &ir, |_| false, None);
        assert!(edges.is_empty());
        assert_eq!(slices[0].map(|s| s.edge_count), Some(0));
    }

    /// Two quads on their own vertices: each slice's outline is its own, and one slice's
    /// outline starts where the one before it ends.
    #[test]
    fn each_slice_is_outlined_after_the_one_before_it() {
        let ir = numbered_ir(8, &[0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
        let mut slices = [Some(slice(0, 6)), Some(slice(6, 6))];
        let edges = plan_edges(&mut slices, &ir, |_| true, None);
        assert_eq!(edges.len(), 16, "four edges a quad");
        assert_eq!(
            slices.map(|slice| slice.map(|s| (s.edge_offset, s.edge_count))),
            [Some((0, 8)), Some((8, 8))]
        );
    }

    /// A model of `n` vertices, each with its number as palette index, over `indices`.
    fn numbered_ir(n: u8, indices: &[u32]) -> SodModelIr {
        let mut ir = SodModelIr::new("NUMBERED");
        ir.vertices = (0..n)
            .map(|i| SodVertex {
                position: [f32::from(i), 0.0, 0.0],
                normal: [0.0, 0.0, 1.0],
                palette_index: i,
                flags: 0,
                scenery_class: 0,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            })
            .collect();
        ir.indices = indices.to_vec();
        ir
    }

    #[test]
    fn an_edge_whose_other_triangle_is_rejected_is_outlined() {
        // Vertex 1 is rejected, so triangle (0,1,2) is skipped and the diagonal 0-2 is used
        // by one triangle only.
        let ir = numbered_ir(4, &[0, 1, 2, 0, 2, 3]);
        let mut slices = [Some(slice(0, 6))];
        let edges = plan_edges(&mut slices, &ir, |v| v.palette_index != 1, None);
        let pairs: std::collections::BTreeSet<(u32, u32)> = edges
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[p, q]| (p.min(q), p.max(q)))
            .collect();
        assert_eq!(pairs, [(0, 2), (0, 3), (2, 3)].into_iter().collect());
    }

    #[test]
    fn a_shapes_apexes_are_taken_in_its_vertex_order() {
        let mut ir = quad_ir();
        ir.allocate_node(
            "BASE",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            stunt_core::contracts::NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 4,
                index_offset: 0,
                index_count: 6,
                is_decal: false,
            },
        );
        let shape = crate::outline::outlined(&ir);
        let packed: Vec<ApexVertex> =
            apex_vertices(&shape.apex, 0..shape.apex.len(), &[]).collect();
        assert_eq!(packed.len(), shape.apex.len());
        let bits = |p: [f32; 4]| p.map(f32::to_bits);
        let point = |p: [f32; 4]| [p[0], p[1], p[2]].map(f32::to_bits);
        assert!(
            packed
                .iter()
                .zip(&shape.apex)
                .all(|(a, b)| bits(a.apex) == bits(*b) && a.prop_shape == 0)
        );
        // An outline corner's apex is not its own position; a filled vertex's is.
        let own = |v: &SodVertex| v.position.map(f32::to_bits);
        assert_ne!(point(packed[4].apex), own(&shape.ir.vertices[4]));
        assert_eq!(point(packed[0].apex), own(&shape.ir.vertices[0]));
        assert_eq!(apex_vertices(&shape.apex, 0..1000, &[]).count(), 0);
    }

    /// Each vertex takes the shape word of the run it lies in, from any window.
    #[test]
    fn apex_vertices_carry_their_runs_shape_words() {
        let run = |first, end, shape| PropRun {
            first,
            end,
            shape,
            authored: false,
        };
        let runs = [run(2, 4, 7), run(4, 6, 9), run(10, 12, 0)];
        let apex = vec![[1.0, 2.0, 3.0, 0.0]; 14];
        let words = |range: Range<usize>| {
            apex_vertices(&apex, range, &runs)
                .map(|v| v.prop_shape)
                .collect::<Vec<_>>()
        };
        let whole = words(0..14);
        assert_eq!(whole, [0, 0, 8, 8, 10, 10, 0, 0, 0, 0, 1, 1, 0, 0]);
        assert_eq!(words(10..14), whole[10..14]);
        assert_eq!(words(3..5), whole[3..5]);
    }

    /// A node `id` holding one slice tagged by `index_offset`.
    fn node(id: u32, children: &[u32], is_decal: bool) -> GpuNode {
        GpuNode {
            id: NodeId(id),
            name: format!("N{id}"),
            children: children.iter().copied().map(NodeId).collect(),
            visibility: VisibilityCondition::Always,
            mesh: Some(GpuMeshSlice {
                is_decal,
                ..slice(id, 3)
            }),
            bounds: None,
            discs: false,
        }
    }

    /// A gate with a bound verdict takes it under a game view, keeps its plane without one,
    /// and keeps its plane where its shape has no words, not another's verdict.
    #[test]
    fn a_world_gate_takes_its_register_verdict_only_under_a_replay_view() {
        let gate = VisibilityCondition::FacesEye {
            point: [0.0; 3],
            normal: [0.0, 1.0, 0.0],
            replay: None,
        };
        let nodes = [0, 1].map(|id| GpuNode {
            visibility: gate,
            ..node(id, &[], false)
        });
        let mut plan = WalkPlan::build(&nodes, &[NodeId(0), NodeId(1)]);
        let face = |x: f32| WorldFaceReplay {
            tape: 0,
            verdict: 0,
            pos: [x, 0.0, -10.0],
        };
        plan.bind_replays(&WorldFaceReplays {
            // Zero registers: the face never points at the eye.
            tapes: vec![RegisterTape {
                steps: vec![TapeStep::Face { corners: [0, 1, 2] }],
                scale_index: 6,
                ground_y_offset: 0,
            }],
            nodes: vec![(NodeId(0), face(0.0)), (NodeId(1), face(1.0e6))],
        });
        let kept = |view| -> Vec<u32> {
            let eye = Vec3::new(0.0, 5.0, 0.0);
            plan.collect_world(eye, None, test_view_proj(), 1.0, false, view)
                .tagged
                .base
                .iter()
                .map(|(id, _)| id.0)
                .collect()
        };
        assert_eq!(kept(None).len(), 2);
        assert_eq!(
            kept(Some([[0x4000, 0, 0], [0, 0x4000, 0], [0, 0, 0x4000]])),
            [1]
        );
    }

    #[test]
    fn base_slices_come_last_sibling_first_and_decals_in_draw_order() {
        // Root 0 draws base 1 then base 2, then group 3 with decals 4 then 5.
        let nodes = [
            node(0, &[1, 2, 3], false),
            node(1, &[], false),
            node(2, &[], false),
            node(3, &[4, 5], false),
            node(4, &[], true),
            node(5, &[], true),
        ];
        let walk = VisibleWalk {
            nodes: &nodes,
            roots: &[NodeId(0)],
            state_mask: 0,
            dist_sq: 0.0,
            eye: Vec3::ZERO,
            view: None,
            view_proj: None,
            disc_depth_scale: 1.0,
            flattened_by: None,
            verdicts: &[],
            modern: false,
        };
        let (base, decal) = walk.collect();
        let order = |slices: &[GpuMeshSlice]| -> Vec<u32> {
            slices.iter().map(|s| s.index_offset).collect()
        };
        // `Greater` keeps the first draw of a tie, so the later sibling must come first.
        assert_eq!(order(&base), vec![0, 3, 2, 1]);
        // `GreaterEqual` keeps the last draw, so decals keep the authored order.
        assert_eq!(order(&decal), vec![4, 5]);
    }

    /// A node behind a `ScaleReach` gate draws while the frame camera keeps it inside its
    /// cut and not past it; with no camera it draws.
    #[test]
    fn a_scale_reach_node_draws_only_inside_its_cut() {
        let camera = CameraTransform {
            eye: [0.0, 0.0, 0.0],
            target: [0.0, 0.0, -1.0],
            ..CameraTransform::default()
        };
        let drawn = |z: f32, view: Option<&CameraTransform>| -> Vec<u32> {
            let mut gated = node(1, &[], false);
            // `scale_index` 14 is cut at 256 m at the default lens.
            gated.visibility = VisibilityCondition::ScaleReach {
                point: [0.0, 0.0, z],
                scale_index: 14,
            };
            let nodes = [node(0, &[1], false), gated];
            let walk = VisibleWalk {
                nodes: &nodes,
                roots: &[NodeId(0)],
                state_mask: 0,
                dist_sq: 0.0,
                eye: Vec3::ZERO,
                view,
                view_proj: None,
                disc_depth_scale: 1.0,
                flattened_by: None,
                verdicts: &[],
                modern: false,
            };
            walk.collect().0.iter().map(|m| m.index_offset).collect()
        };
        assert_eq!(drawn(-255.0, Some(&camera)), vec![0, 1]);
        assert_eq!(drawn(-256.0, Some(&camera)), vec![0]);
        assert_eq!(drawn(-256.0, None), vec![0, 1]);
    }

    /// A facing gate that names a register verdict takes it over its plane; one past the
    /// draw's verdicts, or naming none, tests the plane, and a shadow draw always does.
    #[test]
    fn a_facing_gate_takes_its_register_verdict_over_its_plane() {
        let drawn = |replay: Option<u16>, verdicts: &[bool], shadow: Option<Mat4>| -> Vec<u32> {
            let mut gated = node(1, &[], false);
            // The plane faces away from the eye, on its negative side.
            gated.visibility = VisibilityCondition::FacesEye {
                point: [0.0, 0.0, 0.0],
                normal: [0.0, 0.0, 1.0],
                replay,
            };
            let nodes = [node(0, &[1], false), gated];
            let walk = VisibleWalk {
                nodes: &nodes,
                roots: &[NodeId(0)],
                state_mask: 0,
                dist_sq: 0.0,
                eye: Vec3::new(0.0, 0.0, -5.0),
                view: None,
                view_proj: None,
                disc_depth_scale: 1.0,
                flattened_by: shadow,
                verdicts,
                modern: false,
            };
            walk.collect().0.iter().map(|m| m.index_offset).collect()
        };
        assert_eq!(drawn(None, &[true], None), vec![0]);
        assert_eq!(drawn(Some(0), &[false], None), vec![0]);
        assert_eq!(drawn(Some(1), &[false, true], None), vec![0, 1]);
        assert_eq!(drawn(Some(2), &[false, true], None), vec![0]);
        // A shadow flattening onto y = 0 from above turns the face's normal to the plane's.
        let shadow = Mat4::from_cols_array(&[
            1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -10.0, 0.0, 1.0,
        ]);
        assert_eq!(
            drawn(Some(0), &[true], Some(shadow)),
            drawn(None, &[], Some(shadow))
        );
    }

    /// A root over a near and a far `LodBranch` child draws the near child up close and the far
    /// stand-in at distance, never both.
    #[test]
    fn a_lod_branch_draws_its_near_child_close_and_its_far_child_far() {
        let view_at = |z: f32| CameraTransform {
            eye: [0.0, 0.0, z],
            target: [0.0, 0.0, 0.0],
            ..CameraTransform::default()
        };
        let branch = |near| VisibilityCondition::LodBranch {
            point: [0.0, 0.0, 0.0],
            ext: 400,
            splitdist: 100,
            near,
        };
        let drawn = |z: f32| -> Vec<u32> {
            let mut near = node(1, &[], false);
            near.visibility = branch(true);
            let mut far = node(2, &[], false);
            far.visibility = branch(false);
            let nodes = [node(0, &[1, 2], false), near, far];
            let camera = view_at(z);
            let walk = VisibleWalk {
                nodes: &nodes,
                roots: &[NodeId(0)],
                state_mask: 0,
                dist_sq: 0.0,
                eye: Vec3::ZERO,
                view: Some(&camera),
                view_proj: None,
                disc_depth_scale: 1.0,
                flattened_by: None,
                verdicts: &[],
                modern: false,
            };
            walk.collect().0.iter().map(|m| m.index_offset).collect()
        };
        assert_eq!(drawn(10.0), vec![0, 1]);
        assert_eq!(drawn(100_000.0), vec![0, 2]);
    }

    /// The view-projection matrix the vertex shader multiplies by, from the same
    /// `CameraController` the renderer builds: the eye at the origin looking down -Z through a
    /// 45-degree lens, so at 10 m the frustum is 4.14 m tall and 6.63 m wide either side.
    fn test_view_proj() -> Mat4 {
        let mut controller = crate::camera::CameraController::default();
        controller.set_authored_transform(stunt_core::scene::ViewCamera {
            eye: [0.0, 0.0, 0.0],
            target: [0.0, 0.0, -1.0],
            fov_degrees: 45.0,
            roll_radians: 0.0,
            view_matrix: None,
        });
        // With the eye at the origin the world's eye-relative matrix is the identity.
        Mat4::from_cols_array(&controller.build_uniform().rotation_proj)
    }

    /// A box of half-extent `half` on every axis around `center`.
    fn boxed(center: [f32; 3], half: f32) -> NodeBounds {
        let center = Vec3::from_array(center);
        NodeBounds {
            min: center - Vec3::splat(half),
            max: center + Vec3::splat(half),
        }
    }

    #[test]
    fn a_box_wholly_behind_the_eye_is_culled() {
        assert!(!frustum_keeps(
            test_view_proj(),
            boxed([0.0, 0.0, 10.0], 1.0)
        ));
    }

    #[test]
    fn a_box_wholly_beside_the_frustum_is_culled() {
        // At z = -10 the lens spans x in [-6.63, 6.63] and y in [-4.14, 4.14].
        assert!(!frustum_keeps(
            test_view_proj(),
            boxed([20.0, 0.0, -10.0], 1.0)
        ));
        assert!(!frustum_keeps(
            test_view_proj(),
            boxed([0.0, 20.0, -10.0], 1.0)
        ));
    }

    #[test]
    fn a_box_straddling_a_plane_is_kept() {
        let straddling = NodeBounds {
            min: Vec3::new(-7.5, -1.0, -11.0),
            max: Vec3::new(-6.0, 1.0, -9.0),
        };
        assert!(frustum_keeps(test_view_proj(), straddling));
        assert!(frustum_keeps(
            test_view_proj(),
            boxed([0.0, 0.0, -10.0], 1.0)
        ));
    }

    #[test]
    fn a_box_containing_the_eye_is_kept() {
        assert!(frustum_keeps(test_view_proj(), boxed([0.0, 0.0, 0.0], 1.0)));
    }

    #[test]
    fn a_box_beyond_the_old_far_plane_is_kept() {
        // The perspective is infinite: 100 km ahead is past the old 25 km far plane.
        assert!(frustum_keeps(
            test_view_proj(),
            boxed([0.0, 0.0, -100_000.0], 1.0)
        ));
    }

    #[test]
    fn a_node_culled_with_its_subtree() {
        let view_proj = test_view_proj();
        let mut root = node(0, &[1], false);
        root.bounds = Some(boxed([0.0, 0.0, 10.0], 1.0));
        let mut child = node(1, &[], false);
        child.bounds = Some(boxed([0.0, 0.0, -10.0], 1.0));
        let nodes = [root.clone(), child];
        let walk = VisibleWalk {
            nodes: &nodes,
            roots: &[NodeId(0)],
            state_mask: 0,
            dist_sq: 0.0,
            eye: Vec3::ZERO,
            view: None,
            view_proj: Some(view_proj),
            disc_depth_scale: 1.0,
            flattened_by: None,
            verdicts: &[],
            modern: false,
        };
        let (base, decals) = walk.collect();
        assert!(
            base.is_empty(),
            "the culled root's subtree was walked: {base:?}"
        );
        assert!(decals.is_empty(), "the culled root drew a decal");

        // The same subtree with the root's box in view keeps both slices, parent first.
        let mut seen = root;
        seen.bounds = Some(boxed([0.0, 0.0, -10.0], 1.0));
        let nodes = [seen, nodes[1].clone()];
        let walk = VisibleWalk {
            nodes: &nodes,
            roots: &[NodeId(0)],
            state_mask: 0,
            dist_sq: 0.0,
            eye: Vec3::ZERO,
            view: None,
            view_proj: Some(view_proj),
            disc_depth_scale: 1.0,
            flattened_by: None,
            verdicts: &[],
            modern: false,
        };
        let order: Vec<u32> = walk
            .collect()
            .0
            .iter()
            .map(|mesh| mesh.index_offset)
            .collect();
        assert_eq!(order, vec![0, 1]);
    }

    /// A model of two mesh nodes: a parent at the origin, and a child whose `local_matrix`
    /// translates it by `offset`, which the draw does not apply.
    fn two_node_ir(offset: f32) -> SodModelIr {
        use stunt_core::contracts::NodeKind;

        let vertex = |x: f32, y: f32| SodVertex {
            position: [x, y, 0.0],
            normal: [0.0, 0.0, 1.0],
            palette_index: 7,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        let mut ir = SodModelIr::new("TWO");
        ir.vertices = vec![
            vertex(0.0, 0.0),
            vertex(1.0, 0.0),
            vertex(1.0, 1.0),
            vertex(2.0, 0.0),
            vertex(3.0, 0.0),
            vertex(3.0, 1.0),
        ];
        ir.indices = vec![0, 1, 2, 3, 4, 5];
        let mesh = |vertex_offset, index_offset| NodeKind::Mesh {
            vertex_offset,
            vertex_count: 3,
            index_offset,
            index_count: 3,
            is_decal: false,
        };
        let parent = ir.allocate_node(
            "PARENT",
            None,
            Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            mesh(0, 0),
        );
        ir.allocate_node(
            "CHILD",
            Some(parent),
            Mat4::from_translation(Vec3::new(offset, 0.0, 0.0)).to_cols_array(),
            VisibilityCondition::Always,
            mesh(3, 3),
        );
        ir.root_nodes = vec![parent];
        ir
    }

    /// A game prop's and the terrain's outlines are all planned, and ours too, in an authored
    /// run or in none, a decal slice's among them.
    #[test]
    fn a_decal_slice_of_our_props_keeps_its_world_outline() {
        use stunt_core::contracts::SCENERY_TERRAIN;
        let mut ir = SodModelIr::new("WORLD");
        // Four triangles: a game prop, our prop, a prop in no run and terrain.
        let classes = [SCENERY_PROP, SCENERY_PROP, SCENERY_PROP, SCENERY_TERRAIN];
        for (class, z) in classes.into_iter().zip(0u8..) {
            let first = arena_index(ir.vertices.len());
            ir.vertices.extend((0u8..3).map(|k| SodVertex {
                position: [f32::from(k), f32::from(k % 2), f32::from(z)],
                scenery_class: class,
                ..quad_ir().vertices[0]
            }));
            ir.indices.extend(first..first + 3);
        }
        let run = |first, authored| PropRun {
            first,
            end: first + 3,
            shape: 1,
            authored,
        };
        let runs = [run(0, false), run(3, true)];
        let ends = |is_decal, ours| {
            let mut slices = [Some(GpuMeshSlice {
                index_offset: 0,
                index_count: 12,
                is_decal,
                edge_offset: 0,
                edge_count: 0,
            })];
            let mut edges = plan_edges(&mut slices, &ir, |_| true, ours);
            edges.sort_unstable();
            edges.dedup();
            edges
        };
        let all: Vec<u32> = (0..12).collect();
        let thin = Some(OurProps {
            runs: &runs,
            thinned: true,
        });
        assert_eq!(ends(false, thin), all);
        assert_eq!(ends(true, None), all);
        assert_eq!(ends(true, thin), all);
    }

    /// Our props' corners in one place share their edges where the look outlines every polygon;
    /// the game's and the modern look's do not.
    #[test]
    fn our_props_shared_corners_cancel_a_walls_diagonal() {
        let mut ir = SodModelIr::new("WORLD");
        let corners = [
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0],
        ];
        ir.vertices = corners
            .map(|[x, y]| SodVertex {
                position: [x, y, 0.0],
                scenery_class: SCENERY_PROP,
                ..quad_ir().vertices[0]
            })
            .to_vec();
        ir.indices = (0..6).collect();
        let edges = |authored, thinned| {
            let runs = [PropRun {
                first: 0,
                end: 6,
                shape: 1,
                authored,
            }];
            let mut slices = [Some(slice(0, 6))];
            let ours = Some(OurProps {
                runs: &runs,
                thinned,
            });
            plan_edges(&mut slices, &ir, |_| true, ours).len() / 2
        };
        assert_eq!(edges(true, false), 4);
        assert_eq!(edges(false, false), 6);
        assert_eq!(edges(true, true), 6);
    }

    /// A decal slice of ours in the modern look outlines its boundary alone, where a base
    /// slice keeps its corners apart.
    #[test]
    fn a_thinned_decal_slice_of_our_props_has_no_diagonal_outline() {
        let mut ir = SodModelIr::new("WORLD");
        ir.vertices = split_corners()
            .map(|[x, y]| SodVertex {
                position: [x, y, 0.0],
                scenery_class: SCENERY_PROP,
                ..quad_ir().vertices[0]
            })
            .to_vec();
        ir.indices = (0..6).collect();
        let edges = |is_decal| {
            let mut slices = [Some(GpuMeshSlice {
                is_decal,
                ..slice(0, 6)
            })];
            let ours = Some(OurProps {
                runs: &[],
                thinned: true,
            });
            plan_edges(&mut slices, &ir, |_| true, ours).len() / 2
        };
        assert_eq!((edges(false), edges(true)), (6, 4));
    }

    /// The corners of a unit square's two triangles, each owning its three.
    fn split_corners() -> [[f32; 2]; 6] {
        [
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0],
        ]
    }

    /// Planning the world gives each node its own slice of the absolute index arena, the
    /// outline list `plan_edges` gives for those slices, and no buffer.
    #[test]
    fn plan_outlined_gives_the_slices_and_outline_without_buffers() {
        let ir = two_node_ir(0.0);
        let mut slices = [Some(slice(0, 3)), Some(slice(3, 3))];
        let edges = plan_edges(&mut slices, &ir, |_| true, None);

        let (model, outline, _) =
            GpuModel::plan_outlined(&ir, &UnbakedProps::default(), |_| true, None);
        assert!(model.buffers.is_none());
        assert_eq!(outline, edges);
        assert_eq!(model.nodes.len(), 2);
        for (node, slice) in model.nodes.iter().zip(&slices) {
            assert_eq!(&node.mesh, slice);
        }
        // The child's indices address the whole vertex buffer: it draws vertices 3 to 5.
        let child = model.nodes[1].mesh.expect("a mesh");
        let start = child.index_offset as usize;
        assert_eq!(
            ir.indices[start..start + child.index_count as usize],
            [3, 4, 5]
        );
        assert_eq!(model.vertex_count, 6);
        assert_eq!(model.root_nodes, ir.root_nodes);
    }

    /// Each un-baked node's slice is numbered past the end of the world's index arena and
    /// outline list, back to back in node order, so none names a real index or edge.
    #[test]
    fn unbaked_slices_number_past_the_index_arena_and_the_outline() {
        use stunt_core::contracts::NodeKind;
        use stunt_core::world::{SharedMesh, UnbakedNode};

        let mut ir = two_node_ir(0.0);
        let mut gated = || {
            ir.allocate_node(
                "WORLD_GATED",
                None,
                Mat4::IDENTITY.to_cols_array(),
                VisibilityCondition::Always,
                NodeKind::Mesh {
                    vertex_offset: 6,
                    vertex_count: 0,
                    index_offset: 6,
                    index_count: 0,
                    is_decal: false,
                },
            )
        };
        let (first, second) = (gated(), gated());
        let placed = |node| UnbakedNode {
            node,
            mesh: 0,
            pos: [0.0; 3],
            base_y: 0.0,
            rank_sphere_at: 0,
        };
        let props = UnbakedProps {
            meshes: vec![SharedMesh {
                shape: 0x21,
                authored: false,
                vertices: ir.vertices[..3].to_vec(),
                indices: vec![0, 1, 2],
                rank_sphere: None,
            }],
            nodes: vec![placed(first), placed(second)],
        };

        // A decal node of ours, streamed or instanced, which both read these, is outlined too
        // when the props are thinned.
        let mut decal = ir.clone();
        for node in &mut decal.nodes {
            if let NodeKind::Mesh { is_decal, .. } = &mut node.kind {
                *is_decal = true;
            }
        }
        let mut ours = props.clone();
        ours.meshes[0].authored = true;
        for (ir, props, plain) in [
            (&decal, &ours, None),
            (&decal, &props, Some(&[][..])),
            (&decal, &ours, Some(&[][..])),
            (&ir, &ours, Some(&[][..])),
        ] {
            let ours = plain.map(|runs| OurProps {
                runs,
                thinned: true,
            });
            let (.., unbaked) = GpuModel::plan_outlined(ir, props, |_| true, ours);
            assert!(unbaked.slices.iter().all(|(s, _)| s.edge_count == 6));
        }

        // A mesh of ours under a decal node and a plain one: the decal's outline drops the
        // diagonal the plain one keeps.
        let mut quad = ours.clone();
        quad.meshes[0].vertices = split_corners()
            .map(|[x, y]| SodVertex {
                position: [x, y, 0.0],
                ..quad_ir().vertices[0]
            })
            .to_vec();
        quad.meshes[0].indices = (0..6).collect();
        let mut mixed = ir.clone();
        if let Some(NodeKind::Mesh { is_decal, .. }) = mixed
            .nodes
            .get_mut(first.0 as usize)
            .map(|node| &mut node.kind)
        {
            *is_decal = true;
        }
        let thin = Some(OurProps {
            runs: &[],
            thinned: true,
        });
        let (.., unbaked) = GpuModel::plan_outlined(&mixed, &quad, |_| true, thin);
        let counts: Vec<u32> = unbaked.slices.iter().map(|(s, _)| s.edge_count).collect();
        assert_eq!(counts, [8, 12]);
        assert_eq!(unbaked.outline_of(0, true).map(<[u32]>::len), Some(8));
        assert_eq!(unbaked.outline_of(0, false).map(<[u32]>::len), Some(12));

        let (_, outline, unbaked) = GpuModel::plan_outlined(&ir, &props, |_| true, None);
        // Two triangles' outlines, three edges of two indices each.
        assert_eq!((ir.indices.len(), outline.len()), (6, 12));
        let planned: Vec<_> = unbaked
            .slices
            .iter()
            .map(|(s, k)| {
                (
                    s.index_offset,
                    s.index_count,
                    s.edge_offset,
                    s.edge_count,
                    *k,
                )
            })
            .collect();
        assert_eq!(planned, vec![(6, 3, 12, 6, 0), (9, 3, 18, 6, 1)]);
    }

    /// A meshless model holding only its box and whether it has discs.
    fn boxed_model(bounds: Option<NodeBounds>, discs: bool) -> GpuModel {
        GpuModel {
            buffers: None,
            vertex_count: 0,
            index_count: 0,
            nodes: Vec::new(),
            root_nodes: Vec::new(),
            bounds,
            discs,
            corners: None,
            register_tape: RegisterTape::default(),
            paint: None,
            hide_inside: None,
            authored: false,
            walk_plan: None,
        }
    }

    #[test]
    fn a_model_beside_the_view_is_kept_only_for_its_discs_under_a_zoomed_lens() {
        let beside = Some(boxed([20.0, 0.0, -10.0], 1.0));
        assert!(!boxed_model(beside, false).in_frustum(test_view_proj(), 1.0));
        assert!(!boxed_model(beside, false).in_frustum(test_view_proj(), 2.0));
        assert!(!boxed_model(beside, true).in_frustum(test_view_proj(), 1.0));
        assert!(boxed_model(beside, true).in_frustum(test_view_proj(), 2.0));
        let ahead = Some(boxed([0.0, 0.0, -10.0], 1.0));
        assert!(boxed_model(ahead, false).in_frustum(test_view_proj(), 1.0));
        assert!(!boxed_model(None, true).in_frustum(test_view_proj(), 2.0));
    }

    #[test]
    fn a_model_box_covers_every_root() {
        let bounds = [
            Some(boxed([0.0, 0.0, 0.0], 1.0)),
            Some(boxed([0.0, 0.0, 0.0], 0.5)),
            None,
            Some(boxed([5.0, 0.0, 0.0], 1.0)),
        ];
        // Node 1 is a child, so its box is already in its root's; node 2 has no mesh.
        let roots = [NodeId(0), NodeId(2), NodeId(3)];
        assert_eq!(
            model_bounds(&roots, &bounds),
            Some(NodeBounds {
                min: Vec3::new(-1.0, -1.0, -1.0),
                max: Vec3::new(6.0, 1.0, 1.0),
            })
        );
        assert_eq!(model_bounds(&[NodeId(2)], &bounds), None);
    }

    #[test]
    fn a_node_box_covers_its_descendants_as_drawn() {
        let bounds = node_bounds(&two_node_ir(10.0), &UnbakedProps::default());
        assert_eq!(
            bounds.first().copied().flatten(),
            Some(NodeBounds {
                min: Vec3::new(0.0, 0.0, 0.0),
                max: Vec3::new(3.0, 1.0, 0.0),
            })
        );
        assert_eq!(
            bounds.get(1).copied().flatten(),
            Some(NodeBounds {
                min: Vec3::new(2.0, 0.0, 0.0),
                max: Vec3::new(3.0, 1.0, 0.0),
            })
        );
    }

    /// `two_node_ir` with its child's vertices flagged as a disc rim.
    fn disc_child_ir(offset: f32) -> SodModelIr {
        let mut ir = two_node_ir(offset);
        for vertex in ir.vertices.iter_mut().skip(3) {
            vertex.flags |= VERTEX_FLAG_DISC;
        }
        ir
    }

    #[test]
    fn a_node_with_discs_marks_its_ancestors_but_not_its_children() {
        assert_eq!(
            node_discs(&two_node_ir(10.0), &UnbakedProps::default()),
            vec![false, false]
        );
        // The child's vertices are the disc's: the parent holds them in its subtree.
        assert_eq!(
            node_discs(&disc_child_ir(10.0), &UnbakedProps::default()),
            vec![true, true]
        );
        // The parent's own vertices are the disc's: its child holds none.
        let mut ir = two_node_ir(10.0);
        for vertex in ir.vertices.iter_mut().take(3) {
            vertex.flags |= VERTEX_FLAG_DISC;
        }
        assert_eq!(node_discs(&ir, &UnbakedProps::default()), vec![true, false]);
    }

    /// #644's world cull drops a baked prop whose box lies outside the view, and its disc rim
    /// vertices with it; `squeeze_disc` can bring one into the view under a zoomed lens, so the
    /// walk keeps a node whose subtree holds discs there, and still drops one without.
    #[test]
    fn the_world_walk_keeps_a_disc_node_beside_the_view_under_a_zoomed_lens() {
        let beside = Some(boxed([20.0, 0.0, -10.0], 1.0));
        let walk = |discs: bool, scale: f32| {
            let mut root = node(0, &[], false);
            root.bounds = beside;
            root.discs = discs;
            let nodes = [root];
            VisibleWalk {
                nodes: &nodes,
                roots: &[NodeId(0)],
                state_mask: 0,
                dist_sq: 0.0,
                eye: Vec3::ZERO,
                view: None,
                view_proj: Some(test_view_proj()),
                disc_depth_scale: scale,
                flattened_by: None,
                verdicts: &[],
                modern: false,
            }
            .collect()
            .0
            .len()
        };
        assert_eq!(walk(true, 1.0), 0, "the default lens moves no rim");
        assert_eq!(
            walk(false, 2.0),
            0,
            "a node with no disc is outside the view"
        );
        assert_eq!(walk(true, 2.0), 1, "a zoomed lens can squeeze a rim in");
    }

    /// A disc node's plain child beside the view is dropped by its own box, not kept by its
    /// parent's discs.
    #[test]
    fn a_plain_child_of_a_disc_node_is_still_culled_by_its_own_box() {
        let mut root = node(0, &[1], false);
        root.bounds = Some(boxed([0.0, 0.0, -10.0], 30.0));
        root.discs = true;
        let mut child = node(1, &[], false);
        child.bounds = Some(boxed([20.0, 0.0, -10.0], 1.0));
        let nodes = [root, child];
        let order: Vec<u32> = VisibleWalk {
            nodes: &nodes,
            roots: &[NodeId(0)],
            state_mask: 0,
            dist_sq: 0.0,
            eye: Vec3::ZERO,
            view: None,
            view_proj: Some(test_view_proj()),
            disc_depth_scale: 2.0,
            flattened_by: None,
            verdicts: &[],
            modern: false,
        }
        .collect()
        .0
        .iter()
        .map(|mesh| mesh.index_offset)
        .collect();
        assert_eq!(order, vec![0]);
    }

    /// The gap in #644's world cull, on a synthetic disc: its centre and rim vertex both lie
    /// outside the left plane, so the box around them is culled, yet the vertex shader's
    /// `squeeze_disc` under a zoomed lens moves the rim vertex's clip `w` out and brings it
    /// inside the view.
    #[test]
    fn a_squeezed_rim_vertex_can_enter_the_view_from_a_culled_box() {
        let view_proj = test_view_proj();
        // Clip x grows with the model x at `a` per metre; the centre sits at clip x / w = 1.7
        // (w = 10 m deep) and the rim vertex 5 m behind it at 17 / 15 = 1.13, both beyond the
        // plane at 1.
        let a = view_proj.row(0).x;
        let x = 17.0 / a;
        let centre = Vec3::new(x, 0.0, -10.0);
        let rim = Vec3::new(x, 0.0, -15.0);
        let bounds = NodeBounds {
            min: centre.min(rim),
            max: centre.max(rim),
        };
        assert!(!frustum_keeps(view_proj, bounds), "the box is culled");
        let clip = |point: Vec3| view_proj * point.extend(1.0);
        // The shader's `squeeze_disc`: the rim's clip offset from the centre, depth terms scaled.
        let squeezed = |scale: f32| {
            let offset = clip(rim) - clip(centre);
            clip(centre) + Vec4::new(offset.x, offset.y, offset.z * scale, offset.w * scale)
        };
        let inside = |c: Vec4| c.x.abs() <= c.w;
        assert!(!inside(squeezed(1.0)), "an unzoomed rim stays outside");
        assert!(inside(squeezed(2.0)), "a zoomed rim enters the view");
        // So the walk keeps the disc's node under that lens, as its box alone would not.
        assert!(squeezes_discs(true, 2.0) && !squeezes_discs(true, 1.0));
    }

    #[test]
    fn walk_plan_node_is_40_bytes() {
        assert_eq!(size_of::<WalkNode>(), 40);
    }

    #[test]
    fn frustum_classify_matches_frustum_keeps_and_handles_inside_and_nan() {
        let vp = test_view_proj();
        let frustum = Frustum::from_view_proj(vp);
        let inside = boxed([0.0, 0.0, -10.0], 1.0);
        let straddling = boxed([6.6, 0.0, -10.0], 1.0);
        let outside = boxed([20.0, 0.0, -10.0], 1.0);
        let zero = boxed([0.0, 0.0, -10.0], 0.0);
        let nan_box = NodeBounds {
            min: Vec3::new(f32::NAN, 0.0, -10.0),
            max: Vec3::new(1.0, 1.0, -9.0),
        };
        assert_eq!(frustum.classify(inside), FrustumHit::Inside);
        assert_eq!(frustum.classify(straddling), FrustumHit::Intersecting);
        assert_eq!(frustum.classify(outside), FrustumHit::Outside);
        assert_eq!(frustum.classify(zero), FrustumHit::Inside);
        for b in [inside, straddling, outside, zero, nan_box] {
            assert_eq!(
                frustum.classify(b) != FrustumHit::Outside,
                frustum_keeps(vp, b)
            );
        }
        let nan_vp = Mat4::from_cols_array(&[f32::NAN; 16]);
        let nan_frustum = Frustum::from_view_proj(nan_vp);
        assert_eq!(
            nan_frustum.classify(inside) != FrustumHit::Outside,
            frustum_keeps(nan_vp, inside)
        );
        assert_ne!(nan_frustum.classify(inside), FrustumHit::Inside);
    }

    #[test]
    fn walk_plan_matches_two_pass_split_across_mixed_trees() {
        let camera = CameraTransform {
            eye: [0.0, 0.0, 0.0],
            target: [0.0, 0.0, -1.0],
            ..CameraTransform::default()
        };
        let make = |id: u32,
                    name: &str,
                    children: &[u32],
                    is_decal: bool,
                    vis: VisibilityCondition,
                    bounds: Option<NodeBounds>| {
            let mut n = node(id, children, is_decal);
            n.name = name.to_string();
            n.visibility = vis;
            n.bounds = bounds;
            n
        };
        let b_in = Some(boxed([0.0, 0.0, -10.0], 1.0));
        let b_out = Some(boxed([50.0, 0.0, -10.0], 1.0));
        let b_all = Some(NodeBounds {
            min: Vec3::new(-10.0, -10.0, -300.0),
            max: Vec3::new(60.0, 10.0, 10.0),
        });
        let nodes = [
            make(
                0,
                "root",
                &[1, 2, 3, 4],
                false,
                VisibilityCondition::Always,
                b_all,
            ),
            make(
                1,
                GROUND_NODE,
                &[5, 6],
                true, // ground must win over decal
                VisibilityCondition::Always,
                b_all,
            ),
            make(
                2,
                "branch_near",
                &[7],
                false,
                VisibilityCondition::LodBranch {
                    point: [0.0, 0.0, -10.0],
                    ext: 400,
                    splitdist: 100,
                    near: true,
                },
                b_in,
            ),
            make(
                3,
                "branch_far",
                &[8],
                false,
                VisibilityCondition::LodBranch {
                    point: [0.0, 0.0, -10.0],
                    ext: 400,
                    splitdist: 100,
                    near: false,
                },
                b_in,
            ),
            make(
                4,
                "culled_box",
                &[9],
                false,
                VisibilityCondition::Always,
                b_out,
            ),
            make(
                5,
                "modern_only",
                &[],
                false,
                VisibilityCondition::ModernLook,
                b_in,
            ),
            make(
                6,
                "decal_leaf",
                &[],
                true,
                VisibilityCondition::Always,
                b_in,
            ),
            make(
                7,
                "scale_in",
                &[],
                false,
                VisibilityCondition::ScaleReach {
                    point: [0.0, 0.0, -255.0],
                    scale_index: 14,
                },
                b_in,
            ),
            make(
                8,
                "beyond",
                &[],
                true,
                VisibilityCondition::BeyondDepth {
                    point: [0.0, 0.0, -20.0],
                    depth: 1.0,
                },
                b_in,
            ),
            make(
                9,
                "under_culled",
                &[],
                false,
                VisibilityCondition::Always,
                b_out,
            ),
            make(
                10,
                "root2_face",
                &[11],
                false,
                VisibilityCondition::FacesEye {
                    point: [0.0, 0.0, -10.0],
                    normal: [0.0, 0.0, 1.0],
                    replay: None,
                },
                b_in,
            ),
            make(
                11,
                GROUND_NODE,
                &[],
                false,
                VisibilityCondition::Always,
                b_in,
            ),
        ];
        let roots = [NodeId(0), NodeId(10)];
        let plan = WalkPlan::build(&nodes, &roots);
        let vp = test_view_proj();
        for modern in [false, true] {
            for view in [None, Some(&camera)] {
                let want = VisibleWalk {
                    nodes: &nodes,
                    roots: &roots,
                    state_mask: 0,
                    dist_sq: 0.0,
                    eye: Vec3::ZERO,
                    view,
                    view_proj: Some(vp),
                    disc_depth_scale: 1.0,
                    flattened_by: None,
                    verdicts: &[],
                    modern,
                }
                .collect_world();
                let got = plan.collect_world(Vec3::ZERO, view, vp, 1.0, modern, None);
                assert_eq!(got.ground, want.ground);
                assert_eq!(got.tagged.base, want.tagged.base);
                assert_eq!(got.tagged.decals, want.tagged.decals);
            }
        }
    }

    #[test]
    fn walk_plan_keeps_plain_child_cull_under_disc_root() {
        let mut root = node(0, &[1], false);
        root.bounds = Some(boxed([20.0, 0.0, -10.0], 2.0));
        root.discs = true;
        let mut child = node(1, &[], false);
        child.bounds = Some(boxed([20.0, 0.0, -10.0], 1.0));
        let nodes = [root, child];
        let vp = test_view_proj();
        let plan = WalkPlan::build(&nodes, &[NodeId(0)]);
        let got = plan.collect_world(Vec3::ZERO, None, vp, 2.0, false, None);
        let want = VisibleWalk {
            nodes: &nodes,
            roots: &[NodeId(0)],
            state_mask: 0,
            dist_sq: 0.0,
            eye: Vec3::ZERO,
            view: None,
            view_proj: Some(vp),
            disc_depth_scale: 2.0,
            flattened_by: None,
            verdicts: &[],
            modern: false,
        }
        .collect_world();
        assert_eq!(got.tagged.base, want.tagged.base);
        assert_eq!(got.tagged.base.len(), 1);
    }

    #[test]
    fn walk_plan_disables_inside_shortcut_when_ancestor_box_misses_child() {
        let vp = test_view_proj();
        let inside = Some(boxed([0.0, 0.0, -10.0], 1.0));
        let outside = Some(boxed([50.0, 0.0, -10.0], 1.0));
        // Adjacent case: parent inside, child outside.
        let mut parent = node(0, &[1], false);
        parent.bounds = inside;
        let mut child = node(1, &[], false);
        child.bounds = outside;
        let nodes_adj = [parent, child];
        let got_adj = WalkPlan::build(&nodes_adj, &[NodeId(0)]).collect_world(
            Vec3::ZERO,
            None,
            vp,
            1.0,
            false,
            None,
        );
        assert_eq!(got_adj.tagged.base.len(), 1);
        // Skipped-level case: grandparent inside, parent None, child outside.
        let mut gp = node(0, &[1], false);
        gp.bounds = inside;
        let mut mid = node(1, &[2], false);
        mid.bounds = None;
        let mut leaf = node(2, &[], false);
        leaf.bounds = outside;
        let nodes_skip = [gp, mid, leaf];
        let got_skip = WalkPlan::build(&nodes_skip, &[NodeId(0)]).collect_world(
            Vec3::ZERO,
            None,
            vp,
            1.0,
            false,
            None,
        );
        assert_eq!(got_skip.tagged.base.len(), 2);
    }
}
