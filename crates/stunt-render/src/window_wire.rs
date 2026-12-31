//! A [`PlannedWorld`] and its world as arrays and `postcard` bytes, for the web player's worker
//! to hand a detail window to the page. Both ends are the same build, so the bytes are never
//! stored and carry no version.

use serde::{Deserialize, Serialize};
use stunt_core::contracts::{NodeId, RankSphere, RegisterTape, SodVertex};
use stunt_core::world::{PropRun, TerrainRun, UnbakedProps, World, WorldFaceReplay};

use crate::mesh::{GpuModel, GpuNode, NodeBounds, UnbakedSlices, WalkPlan};
use crate::scene_renderer::{PlannedWorld, WorldPlacements};
use crate::world_stream::StreamSource;

/// A planned world in the form it crosses a worker boundary: the three large arrays as 32-bit
/// words, which move without being encoded, and everything else in `meta`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowBytes {
    /// The `postcard` bytes of the world, less its mesh, and of the plan's tables.
    pub meta: Vec<u8>,
    /// The plan's vertices, as words.
    pub vertices: Vec<u32>,
    /// The plan's index arena.
    pub indices: Vec<u32>,
    /// The plan's outline indices.
    pub edges: Vec<u32>,
}

/// The planned `GpuModel`'s fields; a planned model holds no device buffer.
#[derive(Serialize, Deserialize)]
struct Model {
    vertex_count: u32,
    index_count: u32,
    nodes: Vec<GpuNode>,
    root_nodes: Vec<NodeId>,
    bounds: Option<NodeBounds>,
    discs: bool,
}

/// [`World`] then [`Tables`] as they are written, which `postcard` lays end to end; the fields
/// after `world` must stay in step with [`Tables`].
#[derive(Serialize)]
struct MetaRef<'a> {
    world: &'a World,
    model: Model,
    prop_runs: Vec<PropRun>,
    terrain: Vec<TerrainRun>,
    rank_spheres: Vec<RankSphere>,
    unbaked: UnbakedProps,
    unbaked_slices: UnbakedSlices,
    placements: WorldPlacements,
    tapes: &'a [RegisterTape],
    gate_replays: &'a [Option<WorldFaceReplay>],
}

#[derive(Deserialize)]
struct Tables {
    model: Model,
    prop_runs: Vec<PropRun>,
    terrain: Vec<TerrainRun>,
    rank_spheres: Vec<RankSphere>,
    unbaked: UnbakedProps,
    unbaked_slices: UnbakedSlices,
    placements: WorldPlacements,
    tapes: Vec<RegisterTape>,
    gate_replays: Vec<Option<WorldFaceReplay>>,
}

/// `vertices` as words, in the same allocation where its size allows.
fn words(vertices: Vec<SodVertex>) -> Vec<u32> {
    bytemuck::try_cast_vec(vertices)
        .unwrap_or_else(|(_, vertices)| bytemuck::pod_collect_to_vec(&vertices))
}

impl PlannedWorld {
    /// This plan and `world`, the world it was taken from, as [`Self::from_window`] reads
    /// them; the world's mesh, which [`Self::take_from`] moved into the plan, does not cross.
    ///
    /// # Errors
    /// [`postcard::Error`] if a value cannot be encoded.
    pub fn into_window(self, world: &World) -> Result<WindowBytes, postcard::Error> {
        let Self {
            model,
            source,
            placements,
        } = self;
        debug_assert!(
            model.buffers.is_none() && model.corners.is_none() && model.paint.is_none(),
            "a planned world holds no device buffer"
        );
        let (tapes, gate_replays) = model
            .walk_plan
            .as_ref()
            .map_or((&[][..], &[][..]), WalkPlan::replays);
        let meta = postcard::to_allocvec(&MetaRef {
            world,
            model: Model {
                vertex_count: model.vertex_count,
                index_count: model.index_count,
                nodes: model.nodes,
                root_nodes: model.root_nodes,
                bounds: model.bounds,
                discs: model.discs,
            },
            prop_runs: source.prop_runs,
            terrain: source.terrain,
            rank_spheres: source.rank_spheres,
            unbaked: source.unbaked,
            unbaked_slices: source.unbaked_slices,
            placements,
            tapes,
            gate_replays,
        })?;
        Ok(WindowBytes {
            meta,
            vertices: words(source.vertices),
            indices: source.indices,
            edges: source.edges,
        })
    }

    /// The world and plan [`Self::into_window`] wrote, the world with an empty mesh, read in
    /// one go ([`WindowDecode`] reads it in parts).
    ///
    /// # Errors
    /// [`postcard::Error`] when `bytes` are not a window from the same build.
    pub fn from_window(bytes: WindowBytes) -> Result<(World, Self), postcard::Error> {
        let mut decode = WindowDecode::new(bytes);
        loop {
            if let Some(read) = decode.step()? {
                return Ok(read);
            }
        }
    }
}

/// A window's bytes being read a part at a time, so that a page can draw between the parts.
#[derive(Debug)]
pub struct WindowDecode {
    bytes: WindowBytes,
    /// The world, once read, and where its bytes end in [`WindowBytes::meta`].
    world: Option<(World, usize)>,
}

impl WindowDecode {
    /// `bytes`, as [`PlannedWorld::into_window`] wrote them, none of them read yet.
    #[must_use]
    pub const fn new(bytes: WindowBytes) -> Self {
        Self { bytes, world: None }
    }

    /// Reads the next part: the world first, giving `None`, then the plan, giving both. Call
    /// no more once it has given them or failed.
    ///
    /// # Errors
    /// [`postcard::Error`] when the bytes are not a window from the same build.
    pub fn step(&mut self) -> Result<Option<(World, PlannedWorld)>, postcard::Error> {
        let Some((world, read)) = self.world.take() else {
            let (world, rest) = postcard::take_from_bytes::<World>(&self.bytes.meta)?;
            let read = self.bytes.meta.len().saturating_sub(rest.len());
            self.world = Some((world, read));
            return Ok(None);
        };
        let bytes = std::mem::take(&mut self.bytes.meta);
        let tables: Tables = postcard::from_bytes(bytes.get(read..).unwrap_or_default())?;
        let words = std::mem::take(&mut self.bytes.vertices);
        let vertices = bytemuck::try_cast_vec(words)
            .or_else(|(_, words)| bytemuck::try_cast_slice(&words).map(<[SodVertex]>::to_vec))
            .map_err(|_| postcard::Error::DeserializeBadEncoding)?;
        let Model {
            vertex_count,
            index_count,
            nodes,
            root_nodes,
            bounds,
            discs,
        } = tables.model;
        let mut walk_plan = WalkPlan::build(&nodes, &root_nodes);
        walk_plan.set_replays(tables.tapes, tables.gate_replays);
        let walk_plan = Some(walk_plan);
        let planned = PlannedWorld {
            model: GpuModel {
                authored: false,
                buffers: None,
                vertex_count,
                index_count,
                nodes,
                root_nodes,
                bounds,
                discs,
                corners: None,
                register_tape: RegisterTape::default(),
                paint: None,
                hide_inside: None,
                walk_plan,
            },
            source: StreamSource {
                vertices,
                indices: std::mem::take(&mut self.bytes.indices),
                edges: std::mem::take(&mut self.bytes.edges),
                prop_runs: tables.prop_runs,
                terrain: tables.terrain,
                rank_spheres: tables.rank_spheres,
                unbaked: tables.unbaked,
                unbaked_slices: tables.unbaked_slices,
            },
            placements: tables.placements,
        };
        Ok(Some((world, planned)))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use glam::Mat4;
    use stunt_core::contracts::{
        NodeKind, SCENERY_PROP, SodModelIr, TapeStep, VisibilityCondition,
    };
    use stunt_core::sod::ShadeLight;
    use stunt_core::world::{LodSpan, WorldInputs, build_world};

    use super::*;

    /// A world with one prop behind an `SP_1NODE`, so the build keeps it un-baked, and one
    /// beside it in the mesh.
    fn world() -> World {
        const SHAPE: u16 = 0x0105;
        let vertex = |position| SodVertex {
            position,
            normal: [0.0, 1.0, 0.0],
            palette_index: 7,
            flags: 0,
            scenery_class: SCENERY_PROP,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        let mut shape = SodModelIr::new("PROP");
        shape.vertices = vec![
            vertex([0.0, 1.0, 0.0]),
            vertex([1.0, 1.0, 0.0]),
            vertex([0.0, 2.0, 1.0]),
        ];
        shape.indices = vec![0, 1, 2];
        shape.allocate_node(
            "PROP",
            None,
            Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 3,
                index_offset: 0,
                index_count: 3,
                is_decal: false,
            },
        );
        // Word 1: SP_POS. Word 6: SP_1NODE (stand-in 0x0999, ext 10, splitdist 105), its
        // subtree -> word 11. Word 11: SP_LEAF of the shape.
        let words = [
            0,
            0,
            0,
            -20,
            30,
            12,
            2,
            0x0999,
            10,
            105,
            22,
            10,
            i32::from(SHAPE),
        ];
        let scenery: Vec<u8> = words.iter().flat_map(|w: &i32| w.to_le_bytes()).collect();
        let eyes = [[0.0, -20.0, 40.0], [0.0, -20.0, 3000.0]];
        let inputs = WorldInputs {
            anchors: &[],
            map: None,
            scenery: Some(scenery.as_slice().into()),
            view_eyes: &eyes,
            max_zoom: 1.0,
            lod_spans: &LodSpan::path(&eyes, 1, 0.804),
            scenery_detail: 1,
            anchored_shapes: &HashMap::new(),
            stand_ins: None,
            light: ShadeLight::default(),
        };
        build_world(&inputs, &HashMap::from([(SHAPE, shape)])).expect("world")
    }

    #[test]
    fn a_freed_mesh_copy_comes_back_from_the_plan() {
        let mut world = world();
        world.ir.rank_spheres.push(RankSphere {
            vertices: 0..3,
            centre: [1.0, 2.0, 3.0],
            radius: 4.0,
        });
        let planned = PlannedWorld::take_from(&mut world.clone(), crate::renderer::Look::Modern);
        assert!(!world.unbaked.nodes.is_empty(), "a prop is un-baked");
        assert!(!world.ir.vertices.is_empty(), "a prop is in the mesh");
        let mut freed = world.clone();
        planned.free_mesh_copy(&mut freed);
        assert!(freed.ir.vertices.is_empty() && freed.ir.indices.is_empty());
        assert!(freed.ir.rank_spheres.is_empty() && freed.unbaked.nodes.is_empty());
        assert_eq!(freed.ir.nodes.len(), world.ir.nodes.len());
        planned.source.copy_mesh_to(&mut freed);
        assert_eq!(format!("{freed:?}"), format!("{world:?}"));
    }

    #[test]
    fn a_window_reads_back_as_the_world_and_plan_written() {
        let mut world = world();
        let mut planned = PlannedWorld::take_from(&mut world, crate::renderer::Look::Mode13h);
        // The build has neither; a dropped field must still show.
        planned.source.terrain.push(TerrainRun {
            first_vertex: 1,
            area: 2,
            across: vec![Some(3), None],
        });
        planned.source.rank_spheres.push(RankSphere {
            vertices: 0..3,
            centre: [1.0, 2.0, 3.0],
            radius: 4.0,
        });
        assert!(
            !planned.source.unbaked.nodes.is_empty(),
            "a prop is un-baked"
        );
        assert!(!planned.source.vertices.is_empty(), "a prop is in the mesh");
        planned.source.unbaked_slices.push_ranks.push(2);
        planned.source.unbaked_slices.overtakes.push((1, 0));
        planned
            .model
            .walk_plan
            .as_mut()
            .expect("a walk plan")
            .set_replays(
                vec![RegisterTape {
                    steps: vec![TapeStep::GroundQuad {
                        reg: 0,
                        dx: 1,
                        dz: 2,
                    }],
                    scale_index: 6,
                    ground_y_offset: -1,
                }],
                vec![Some(WorldFaceReplay {
                    tape: 0,
                    verdict: 0,
                    pos: [1.0, 2.0, 3.0],
                })],
            );
        // The mesh's name stays behind with it.
        world.ir = SodModelIr::new("");
        let expected = format!("{world:?}{planned:?}");
        let bytes = planned.into_window(&world).expect("encodes");
        let mut decode = WindowDecode::new(bytes.clone());
        assert!(
            decode.step().expect("the world").is_none(),
            "read in two parts"
        );
        let (read, plan) = decode.step().expect("decodes").expect("both");
        assert!(
            plan.model.walk_plan.is_some(),
            "decoded world has a walk plan"
        );
        assert_eq!(format!("{read:?}{plan:?}"), expected);
        assert_eq!(plan.into_window(&read).expect("encodes"), bytes);
    }

    #[test]
    fn other_bytes_are_an_error() {
        let bytes = WindowBytes {
            meta: vec![0xff; 4],
            vertices: Vec::new(),
            indices: Vec::new(),
            edges: Vec::new(),
        };
        PlannedWorld::from_window(bytes).unwrap_err();
    }
}
