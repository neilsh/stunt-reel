//! A [`PlannedWorld`] and its world as arrays and `postcard` bytes, for the web player's worker
//! to hand a detail window to the page. Both ends are the same build, so the bytes are never
//! stored and carry no version.

use serde::{Deserialize, Serialize};
use stunt_core::contracts::{NodeId, RankSphere, RegisterTape, SodVertex};
use stunt_core::world::{PropRun, TerrainRun, UnbakedProps, World};

use crate::mesh::{GpuModel, GpuNode, NodeBounds, UnbakedSlices};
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

/// [`Meta`] as it is written; the fields must stay in step with it.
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
}

#[derive(Deserialize)]
struct Meta {
    world: World,
    model: Model,
    prop_runs: Vec<PropRun>,
    terrain: Vec<TerrainRun>,
    rank_spheres: Vec<RankSphere>,
    unbaked: UnbakedProps,
    unbaked_slices: UnbakedSlices,
    placements: WorldPlacements,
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
        })?;
        Ok(WindowBytes {
            meta,
            vertices: words(source.vertices),
            indices: source.indices,
            edges: source.edges,
        })
    }

    /// The world and plan [`Self::into_window`] wrote, the world with an empty mesh.
    ///
    /// # Errors
    /// [`postcard::Error`] when `bytes` are not a window from the same build.
    pub fn from_window(bytes: WindowBytes) -> Result<(World, Self), postcard::Error> {
        let meta: Meta = postcard::from_bytes(&bytes.meta)?;
        let vertices = bytemuck::try_cast_vec(bytes.vertices)
            .or_else(|(_, words)| bytemuck::try_cast_slice(&words).map(<[SodVertex]>::to_vec))
            .map_err(|_| postcard::Error::DeserializeBadEncoding)?;
        let Model {
            vertex_count,
            index_count,
            nodes,
            root_nodes,
            bounds,
            discs,
        } = meta.model;
        let planned = Self {
            model: GpuModel {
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
            },
            source: StreamSource {
                vertices,
                indices: bytes.indices,
                edges: bytes.edges,
                prop_runs: meta.prop_runs,
                terrain: meta.terrain,
                rank_spheres: meta.rank_spheres,
                unbaked: meta.unbaked,
                unbaked_slices: meta.unbaked_slices,
            },
            placements: meta.placements,
        };
        Ok((meta.world, planned))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use glam::Mat4;
    use stunt_core::contracts::{NodeKind, SCENERY_PROP, SodModelIr, VisibilityCondition};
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
            open_hills: &[],
            light: ShadeLight::default(),
        };
        build_world(&inputs, &HashMap::from([(SHAPE, shape)])).expect("world")
    }

    #[test]
    fn a_window_reads_back_as_the_world_and_plan_written() {
        let mut world = world();
        let mut planned = PlannedWorld::take_from(&mut world);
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
        // The mesh's name stays behind with it.
        world.ir = SodModelIr::new("");
        let expected = format!("{world:?}{planned:?}");
        let bytes = planned.into_window(&world).expect("encodes");
        let (read, plan) = PlannedWorld::from_window(bytes.clone()).expect("decodes");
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
