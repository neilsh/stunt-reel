//! The record the world keeps of each placement (GLOSSARY.md: **Placement record**): the shape
//! and where it stands, the `SCENERY.scn` node that places it with the partition nodes above
//! that node, and the shape's collision lists. The ground and collision probe and the
//! partition-ordered draw of `OP_ANIMATE` sprites read it beside the baked world mesh.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::contracts::{ShapeCollision, SodModelIr};

use super::actor_walk::ActorWalk;
use super::scenery::{PartitionStep, Placement, ScnNode};

/// One placement the scenery walk and dedup leave, sub-pixel ones included.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlacementRecord {
    /// Resource ID of the shape.
    pub shape: u16,
    /// Where the shape's origin stands, in `[I1]` metres.
    pub position: [f32; 3],
    /// The same position as the scenery walk accumulates it, in raw island units and DOS
    /// axes, which `PLAYONE`'s walks compare.
    pub raw: [i32; 3],
    /// The node that places the shape: its `SP_LEAF`, or for a stand-in its `SP_1NODE`.
    pub node: ScnNode,
    /// True when [`Self::node`] is an `SP_1NODE` drawing its stand-in.
    pub stand_in: bool,
    /// Index into [`PlacementRecords::steps`] of the last partition node above
    /// [`Self::node`]; `None` when none lies above it. [`PlacementRecords::path`] reads it.
    pub path: Option<u32>,
    /// Index into [`PlacementRecords::collisions`] of the shape's collision lists; `None`
    /// when the shape has none.
    pub collision: Option<u32>,
    /// Whether the world draws it: false when the sub-pixel cull drops it.
    pub drawn: bool,
    /// Where the world mesh ([`super::World::ir`]) holds its geometry; `None` for a
    /// placement the mesh leaves out, culled or facing the view.
    pub mesh: Option<MeshSpans>,
}

/// The run `start..end` of one of a model's arenas (`[I2]`): indices or nodes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ArenaSpan {
    /// The first entry of the run.
    pub start: u32,
    /// One past its last entry; equal to `start` for an empty run.
    pub end: u32,
}

impl ArenaSpan {
    /// True when the run holds nothing.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.end <= self.start
    }
}

/// Where one placement's geometry lies in the world mesh, for a renderer that draws a
/// placement apart from the rest.
///
/// The bake appends each placement's triangles on fresh vertices, in index order, so no
/// triangle shares a vertex with another placement's: the outline of a run of the mesh cut at
/// a span end is the run's own, and a renderer can recover it from the run's vertices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MeshSpans {
    /// Its triangles in the `WORLD_BASE` node's mesh, as a run of the model's indices.
    pub base: ArenaSpan,
    /// Its triangles in the `WORLD_DECAL` node's mesh (`[I5]`), as a run of indices.
    pub decal: ArenaSpan,
    /// The nodes made for it alone, as a run of node ids: its flat-ground runs
    /// ([`super::GROUND_NODE`]) and its gated meshes. The `SP_1NODE` groups it hangs under
    /// are shared, so they lie outside the run.
    pub nodes: ArenaSpan,
}

/// Every [`PlacementRecord`] of a world in walk order, with the arenas they index (`[I2]`).
///
/// A placement under an `SP_1NODE` the walk prunes as far from every camera eye is absent,
/// its stand-in standing for it, as in the world mesh.
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlacementRecords {
    /// The records, in walk order.
    pub records: Vec<PlacementRecord>,
    /// The partition steps the records' paths are made of, each shared prefix once.
    pub steps: Vec<PartitionStep>,
    /// The collision lists of each shape placed that has any, once a shape.
    pub collisions: Vec<ShapeCollision>,
    /// `[I1]` metres a model unit of each entry of [`Self::collisions`], which the lists'
    /// words are in.
    pub collision_scales: Vec<f32>,
    /// The tree the records were walked from, as the actor walk reads it.
    pub walk: ActorWalk,
    /// [`Self::collision_bearing`], built on first use; set it with `..Default::default()`.
    /// A cache: `==` ignores it, and a clone keeps it.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub collision_index: OnceLock<Vec<u32>>,
}

/// Equal when the records and the arenas they index are; the cached
/// [`PlacementRecords::collision_index`] is not compared.
impl PartialEq for PlacementRecords {
    fn eq(&self, other: &Self) -> bool {
        self.records == other.records
            && self.steps == other.steps
            && self.collisions == other.collisions
            && self.collision_scales == other.collision_scales
            && self.walk == other.walk
    }
}

impl PlacementRecords {
    /// Records for `props`, the scenery walk's placements with its `steps`, whose `drawn[i]`
    /// says whether the world draws `props[i]` and `mesh[i]` where the world mesh holds it. A
    /// shape missing from `shapes`, or one with no decode record or an empty collision list,
    /// gets no collision index.
    pub(crate) fn new(
        props: &[Placement],
        steps: Vec<PartitionStep>,
        shapes: &HashMap<u16, SodModelIr>,
        drawn: &[bool],
        mesh: &[Option<MeshSpans>],
    ) -> Self {
        let mut collisions = Vec::new();
        let mut collision_scales = Vec::new();
        let mut indices: HashMap<u16, Option<u32>> = HashMap::new();
        let records = props
            .iter()
            .zip(drawn)
            .zip(mesh.iter().copied().chain(std::iter::repeat(None)))
            .map(|((p, &drawn), mesh)| {
                let collision = *indices.entry(p.shape).or_insert_with(|| {
                    let lists = shapes
                        .get(&p.shape)
                        .and_then(SodModelIr::collision)
                        .filter(|c| !c.lists.is_empty())?;
                    collisions.push(lists.clone());
                    let scale = shapes
                        .get(&p.shape)
                        .and_then(SodModelIr::decode)
                        .map_or(1.0, |d| d.header.scale_factor);
                    collision_scales.push(scale);
                    u32::try_from(collisions.len().saturating_sub(1)).ok()
                });
                PlacementRecord {
                    shape: p.shape,
                    position: p.position,
                    raw: p.raw,
                    node: p.node,
                    stand_in: p.stand_in,
                    path: p.path,
                    collision,
                    drawn,
                    mesh,
                }
            })
            .collect();
        Self {
            records,
            steps,
            collisions,
            collision_scales,
            walk: ActorWalk::default(),
            collision_index: OnceLock::new(),
        }
    }

    /// The indices into [`Self::records`], in record order, of the records the ground and
    /// collision probe tests: not a stand-in, with collision lists and their scale. Built
    /// once, so [`Self::shadow_top`] skips the rest. It reads each record's `stand_in` and
    /// `collision`, `collisions` and `collision_scales`: none of `records`, `collisions` or
    /// `collision_scales` may change after it is first read, and a clone keeps the index.
    #[must_use]
    pub fn collision_bearing(&self) -> &[u32] {
        self.collision_index.get_or_init(|| {
            let bearing = |r: &PlacementRecord| {
                !r.stand_in
                    && self.collision(r).is_some()
                    && r.collision
                        .is_some_and(|i| self.collision_scales.get(i as usize).is_some())
            };
            (self.records.iter().enumerate())
                .filter(|(_, r)| bearing(r))
                .filter_map(|(i, _)| u32::try_from(i).ok())
                .collect()
        })
    }

    /// The partition steps from the tree's root down to `record`'s node, root first.
    #[must_use]
    pub fn path(&self, record: &PlacementRecord) -> Vec<&PartitionStep> {
        let mut path = Vec::new();
        let mut next = record.path;
        while let Some(step) = next.and_then(|i| self.steps.get(i as usize)) {
            path.push(step);
            // A parent always comes before its child, so this ends.
            next = step
                .parent
                .filter(|&parent| next.is_some_and(|i| parent < i));
        }
        path.reverse();
        path
    }

    /// `record`'s shape's collision lists; `None` when it has none.
    #[must_use]
    pub fn collision(&self, record: &PlacementRecord) -> Option<&ShapeCollision> {
        self.collisions.get(record.collision? as usize)
    }
}
