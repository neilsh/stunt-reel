//! One occurrence of a shape drawn from another version of it (#2280): the `?debug`
//! inspector's swap between the game's shape and the open model.
//!
//! The scene holds at most one override. It draws the other version under a spare shape id no
//! shape, actor or placement names, so a renderer's per-shape state (upload, relight, pose)
//! works on it unchanged and every other occurrence of the shape keeps its own.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use crate::contracts::{NodeId, NodeKind, SodModelIr, VisibilityCondition, arena_index};
use crate::sod::{AngleBank, faces_view};
use crate::world::{GROUND_NODE, as_placed_prop, face_lies_flat, on_plane};

use super::film::FilmScene;
use super::frame::{ActorDraw, DrawSource};
use super::projection::{IDENTITY_MATRIX, distance, facing_matrix};

/// The first spare id handed out; later ones count down from it.
pub(super) const FIRST_SPARE_ID: u16 = 0xFFFE;

/// Which occurrence an override replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverrideTarget {
    /// A film slot, by [`crate::contracts::ActorTransform::actor_id`].
    Actor(u32),
    /// A view-facing prop, by its index into [`crate::world::World::view_facing`].
    ViewFacing(usize),
    /// A world placement, by its index into [`crate::world::PlacementRecords::records`].
    Placement(usize),
}

/// The other version of one occurrence's shape, for [`FilmScene::set_override`].
#[derive(Debug, Clone)]
pub struct ShapeOverride {
    /// The occurrence replaced.
    pub target: OverrideTarget,
    /// The shape id the occurrence draws without the override.
    pub shape: u16,
    /// The version drawn in its place, its materials still its own.
    pub ir: SodModelIr,
    /// A game shape's chunk name and stream, to relight and pose it; `None` for an open model.
    pub stream: Option<(String, Vec<u8>)>,
}

/// The override a scene holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveOverride {
    /// The occurrence replaced.
    pub target: OverrideTarget,
    /// The shape id it draws without the override.
    pub shape: u16,
    /// The spare id its draw names, a key of [`FilmScene::shape`].
    pub drawn: u16,
}

impl FilmScene {
    /// Draws one occurrence from `to`'s version, replacing any override before it; `None`
    /// restores the scene as loaded.
    ///
    /// No other occurrence of the shape changes, and the clock and camera are not the
    /// scene's to change. A [`OverrideTarget::ViewFacing`] or [`OverrideTarget::Placement`]
    /// the world does not hold with `to.shape` sets nothing. A slot's override applies only
    /// while the slot's shape is `to.shape`.
    ///
    /// The faces on the ground plane of a placement's or a view-facing prop's replacement go to
    /// [`GROUND_NODE`] nodes, their corners put on the plane, so a renderer paints them in its
    /// ground walk: a placement's where the world painted its original's, a view-facing prop's
    /// after all the world's.
    /// A placement's replacement takes the vertex class and keeps no true colour, smooth normal
    /// or Gouraud shading, as the world build bakes the placement it stands for.
    /// A material the scene does not already hold does not glow, since a renderer uploads the
    /// material table once.
    pub fn set_override(&mut self, to: Option<ShapeOverride>) {
        if let Some(old) = self.overridden.take() {
            self.shapes.remove(&old.drawn);
            self.relit.remove(old.drawn);
            self.forget_shape_extents();
        }
        let Some(ShapeOverride {
            target,
            shape,
            mut ir,
            stream,
        }) = to
        else {
            return;
        };
        // The height a prop stands at, which tells its flat faces; `None` for an actor's.
        let height = match target {
            OverrideTarget::Actor(_) => None,
            OverrideTarget::ViewFacing(index) => {
                let Some(prop) = self
                    .world()
                    .and_then(|w| w.view_facing.get(index))
                    .filter(|p| p.shape == shape)
                else {
                    return;
                };
                Some(prop.position[1])
            }
            OverrideTarget::Placement(index) => {
                let Some(record) = self
                    .world()
                    .and_then(|w| w.placements.records.get(index))
                    .filter(|r| r.shape == shape)
                else {
                    return;
                };
                Some(record.position[1])
            }
        };
        let Some(drawn) = self.spare_id() else { return };
        let known = self.materials.slots().count();
        let mut materials = self.materials.clone();
        materials.adopt(&mut ir);
        for v in &mut ir.vertices {
            if usize::from(v.surface()) >= known {
                v.set_surface(0);
            }
        }
        if matches!(target, OverrideTarget::Placement(_)) {
            for v in &mut ir.vertices {
                *v = as_placed_prop(*v);
            }
            ir.gouraud.clear();
        }
        if let Some(height) = height {
            move_flat_to_ground(&mut ir, height);
        }
        self.relit.insert(drawn, stream, &ir);
        self.shapes.insert(drawn, ir);
        self.forget_shape_extents();
        self.overridden = Some(ActiveOverride {
            target,
            shape,
            drawn,
        });
    }

    /// The override in force, if any.
    #[must_use]
    pub fn active_override(&self) -> Option<ActiveOverride> {
        self.overridden
    }

    /// The next spare id down that no shape, actor or placement of the scene names.
    fn spare_id(&mut self) -> Option<u16> {
        let actors = self
            .timeline()
            .slices()
            .iter()
            .flat_map(|slice| &slice.record.actors)
            .map(|actor| actor.shape_id);
        let placed = self.world().into_iter().flat_map(|w| {
            let records = w.placements.records.iter().map(|r| r.shape);
            records.chain(w.view_facing.iter().map(|p| p.shape))
        });
        let used: HashSet<u16> = actors
            .chain(placed)
            .chain(self.shapes.keys().copied())
            .collect();
        let mut next = self.next_spare;
        for _ in 0..FIRST_SPARE_ID {
            let id = next;
            next = id
                .checked_sub(1)
                .filter(|&n| n > 0)
                .unwrap_or(FIRST_SPARE_ID);
            if !used.contains(&id) {
                self.next_spare = next;
                return Some(id);
            }
        }
        None
    }

    /// The shape id the draw at `target`, which draws `shape`, names.
    pub(super) fn drawn_shape(&self, target: OverrideTarget, shape: u16) -> u16 {
        match self.overridden {
            Some(o) if o.target == target && o.shape == shape => o.drawn,
            _ => shape,
        }
    }

    /// The model matrix of the overriding shape standing at `position`, turned by `heading`
    /// when it faces the view.
    pub(super) fn override_matrix(&self, heading: f32, position: [f32; 3]) -> [f32; 16] {
        let shape = self.overridden.and_then(|o| self.shapes.get(&o.drawn));
        if shape.is_some_and(faces_view) {
            return facing_matrix(heading, position);
        }
        let mut matrix = IDENTITY_MATRIX;
        matrix[12..15].copy_from_slice(&position);
        matrix
    }

    /// The draw that stands in for an overridden placement, whose own triangles a renderer
    /// takes out of the world's draw.
    pub(super) fn placement_draw(&self, eye: [f32; 3], heading: f32) -> Option<ActorDraw> {
        let ActiveOverride { target, drawn, .. } = self.active_override()?;
        let OverrideTarget::Placement(index) = target else {
            return None;
        };
        let position = self.world()?.placements.records.get(index)?.position;
        Some(ActorDraw {
            source: DrawSource::Origin,
            shape_id: drawn,
            world_matrix: self.override_matrix(heading, position),
            rotation: None,
            position,
            state_mask: 0,
            distance: distance(eye, position),
            shadow_matrix: None,
            still_shadow_matrix: None,
            shadow_only: false,
            culled: false,
            light: self.relit.light(),
            bank: AngleBank::REST,
        })
    }
}

/// Whether the triangle of `ir`'s vertices `corners` lies on the ground plane with the shape
/// standing `height` up ([`face_lies_flat`]).
fn lies_flat(ir: &SodModelIr, corners: &[u32; 3], height: f32) -> bool {
    let corners = corners.map(|i| ir.vertex(i));
    corners.iter().all(Option::is_some)
        && face_lies_flat(
            corners
                .iter()
                .flatten()
                .map(|&v| (v, v.position[1] + height)),
        )
}

/// Moves `ir`'s triangles that lie on the ground plane, the shape standing `height` up, to
/// [`GROUND_NODE`] nodes, and puts their corners on the plane.
///
/// A mesh node with both kinds keeps its raised triangles, in order, and hands the flat ones,
/// in order, to a ground child walked before its other children, so the ground is painted in
/// the shape's own order.
fn move_flat_to_ground(ir: &mut SodModelIr, height: f32) {
    // The ground nodes made, each with its run of `ir.indices`.
    let mut ground: Vec<(NodeId, Range<usize>)> = Vec::new();
    for at in 0..ir.nodes.len() {
        let Some(node) = ir.nodes.get(at) else {
            continue;
        };
        let NodeKind::Mesh {
            vertex_offset,
            vertex_count,
            index_offset,
            index_count,
            is_decal,
        } = node.kind
        else {
            continue;
        };
        let id = node.id;
        let start = index_offset as usize;
        let Some(window) = start
            .checked_add(index_count as usize)
            .and_then(|end| ir.indices.get(start..end))
        else {
            continue;
        };
        let (triangles, rest) = window.as_chunks::<3>();
        if !rest.is_empty() {
            continue;
        }
        let flat: Vec<bool> = triangles.iter().map(|t| lies_flat(ir, t, height)).collect();
        let flats = flat.iter().filter(|&&f| f).count();
        if flats == 0 {
            continue;
        }
        let raised = flat.len().saturating_sub(flats);
        if raised > 0 {
            raise_first(ir, start / 3, &flat);
        }
        let flat_run = start.saturating_add(raised.saturating_mul(3))
            ..start.saturating_add(index_count as usize);
        let kind = |index_offset, triangles: usize, is_decal| NodeKind::Mesh {
            vertex_offset,
            vertex_count,
            index_offset,
            index_count: arena_index(triangles.saturating_mul(3)),
            is_decal,
        };
        if let Some(node) = ir.nodes.get_mut(at) {
            if raised == 0 {
                GROUND_NODE.clone_into(&mut node.name);
                node.kind = kind(index_offset, flats, false);
                ground.push((id, flat_run.clone()));
            } else {
                node.kind = kind(index_offset, raised, is_decal);
            }
        }
        if raised > 0 {
            let offset = index_offset.saturating_add(arena_index(raised.saturating_mul(3)));
            let child = add_first_child(ir, id, kind(offset, flats, false));
            ground.push((child, flat_run));
        }
    }
    put_on_plane(ir, &ground, height);
}

/// Puts each corner of the `ground` nodes' triangles on the ground plane, the shape standing
/// `height` up. A corner a raised triangle shares stays where it is, and the flat triangles
/// take a copy of it, which their Gouraud fans follow.
fn put_on_plane(ir: &mut SodModelIr, ground: &[(NodeId, Range<usize>)], height: f32) {
    let mut flat = vec![false; ir.indices.len()];
    for (_, run) in ground {
        if let Some(slots) = flat.get_mut(run.clone()) {
            slots.fill(true);
        }
    }
    let raised: HashSet<u32> = ir
        .indices
        .iter()
        .zip(&flat)
        .filter(|&(_, &flat)| !flat)
        .map(|(&corner, _)| corner)
        .collect();
    let before = arena_index(ir.vertices.len());
    // Each flat corner, and the vertex on the plane its flat triangles take.
    let mut moved: HashMap<u32, u32> = HashMap::new();
    for (corner, _) in ir.indices.iter_mut().zip(&flat).filter(|&(_, &flat)| flat) {
        *corner = *moved.entry(*corner).or_insert_with(|| {
            let Some(&old) = ir.vertices.get(*corner as usize) else {
                return *corner;
            };
            let mut vertex = old;
            vertex.position = on_plane(old.position, -height);
            if raised.contains(corner) {
                ir.vertices.push(vertex);
                return arena_index(ir.vertices.len().saturating_sub(1));
            }
            if let Some(slot) = ir.vertices.get_mut(*corner as usize) {
                *slot = vertex;
            }
            *corner
        });
    }
    for polygon in &mut ir.gouraud {
        if flat.get(polygon.indices.start as usize) == Some(&true) {
            for corner in &mut polygon.corners {
                *corner = moved.get(corner).copied().unwrap_or(*corner);
            }
        }
    }
    let after = arena_index(ir.vertices.len());
    if after == before {
        return;
    }
    // The copies lie past the shape's vertices, so a flat node's window and a rank sphere over
    // all of them stretch to hold them.
    for &(id, _) in ground {
        if let Some(NodeKind::Mesh {
            vertex_offset,
            vertex_count,
            ..
        }) = ir.nodes.get_mut(id.0 as usize).map(|node| &mut node.kind)
        {
            *vertex_offset = 0;
            *vertex_count = after;
        }
    }
    for sphere in &mut ir.rank_spheres {
        if sphere.vertices.end == before {
            sphere.vertices.end = after;
        }
    }
}

/// Adds a mesh node of `kind` as `parent`'s first child.
fn add_first_child(ir: &mut SodModelIr, parent: NodeId, kind: NodeKind) -> NodeId {
    let child = ir.allocate_node(
        GROUND_NODE,
        Some(parent),
        IDENTITY_MATRIX,
        VisibilityCondition::Always,
        kind,
    );
    if let Some(node) = ir.nodes.get_mut(parent.0 as usize)
        && !node.children.is_empty()
    {
        node.children.rotate_right(1);
    }
    child
}

/// Reorders the `flat.len()` triangles of `ir` from triangle `first` so those `flat` does not
/// mark come first, each kind in its order, with what names a triangle by its place following:
/// the painted places and the Gouraud fans. A fan with both kinds is dropped, its polygon
/// drawn in its flat colour.
fn raise_first(ir: &mut SodModelIr, first: usize, flat: &[bool]) {
    let count = flat.len();
    // The old triangle at each new place.
    let order: Vec<usize> = (0..count)
        .filter(|&t| flat.get(t) == Some(&false))
        .chain((0..count).filter(|&t| flat.get(t) == Some(&true)))
        .collect();
    let mut moved = vec![0; count];
    for (new, &old) in order.iter().enumerate() {
        if let Some(slot) = moved.get_mut(old) {
            *slot = new;
        }
    }
    let span = first.saturating_mul(3)..first.saturating_add(count).saturating_mul(3);
    if let Some(window) = ir.indices.get_mut(span) {
        let (triangles, _) = window.as_chunks_mut::<3>();
        let before = triangles.to_vec();
        for (slot, &old) in triangles.iter_mut().zip(&order) {
            if let Some(&triangle) = before.get(old) {
                *slot = triangle;
            }
        }
    }
    if let Some(paint) = &mut ir.paint
        && let Some(places) = paint.places.get_mut(first..first.saturating_add(count))
    {
        let before = places.to_vec();
        for (slot, &old) in places.iter_mut().zip(&order) {
            if let Some(&place) = before.get(old) {
                *slot = place;
            }
        }
    }
    ir.gouraud.retain_mut(|polygon| {
        let (from, to) = (polygon.indices.start / 3, polygon.indices.end / 3);
        let Some(local) = (from as usize).checked_sub(first) else {
            return true;
        };
        let length = to.saturating_sub(from) as usize;
        if local >= count || length == 0 {
            return true;
        }
        let kinds = flat.get(local..local.saturating_add(length));
        if !kinds.is_some_and(|k| k.windows(2).all(|w| w.first() == w.last())) {
            return false;
        }
        let Some(&new) = moved.get(local) else {
            return false;
        };
        let start = arena_index(first.saturating_add(new).saturating_mul(3));
        let width = polygon.indices.end.saturating_sub(polygon.indices.start);
        polygon.indices = start..start.saturating_add(width);
        true
    });
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::contracts::{
        ActorTransform, BankVariables, CameraTransform, EmissiveMaterial, GouraudPolygon,
        PaletteControls, RankSphere, SCENERY_PROP, ShapeExtent, SodVertex, TrajectoryRecord,
    };
    use crate::flm::{FilmTimeline, SliceKeyframe};
    use crate::scene::SceneFrame;
    use crate::world::{
        FacingProp, GateNode, GroundOrder, PlacementRecord, PlacementRecords, ScnNode,
        TerrainSurface, UnbakedProps, World,
    };

    const SHAPE: u16 = 9;
    const OTHER: u16 = 10;

    fn vertex(position: [f32; 3]) -> SodVertex {
        SodVertex {
            position,
            normal: [0.0, 1.0, 0.0],
            palette_index: 7,
            flags: 4,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        }
    }

    /// One mesh node of one triangle per `[x0, y, z0]` corner triple of `triangles`.
    fn model(triangles: &[[[f32; 3]; 3]]) -> SodModelIr {
        let mut ir = SodModelIr::new("MODEL");
        ir.vertices = triangles.iter().flatten().copied().map(vertex).collect();
        ir.indices = (0..arena_index(ir.vertices.len())).collect();
        let count = arena_index(ir.vertices.len());
        ir.allocate_node(
            "M",
            None,
            IDENTITY_MATRIX,
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: count,
                index_offset: 0,
                index_count: count,
                is_decal: false,
            },
        );
        ir
    }

    /// An upright triangle at height `y`.
    fn upright(y: f32) -> [[f32; 3]; 3] {
        [[0.0, y, 0.0], [0.0, y + 2.0, 0.0], [2.0, y, 0.0]]
    }

    /// A level triangle at height `y`, `x` along.
    fn level(x: f32, y: f32) -> [[f32; 3]; 3] {
        [[x, y, 0.0], [x, y, 1.0], [x + 1.0, y, 0.0]]
    }

    fn actor(actor_id: u32, shape_id: u16, x: f32) -> ActorTransform {
        ActorTransform {
            actor_id,
            model_name: String::new(),
            shape_id,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [x, 0.0, 0.0],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        }
    }

    /// A film whose slice at tick 0 holds `first` and at tick 10 holds `later`.
    fn timeline(first: Vec<ActorTransform>, later: Vec<ActorTransform>) -> FilmTimeline {
        let slice = |tick, actors| SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform {
                    eye: [0.0, 4.0, 30.0],
                    target: [0.0; 3],
                    ..CameraTransform::default()
                },
                actors,
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables::default(),
            },
            tick,
            tick_duration: 10,
        };
        FilmTimeline::new(vec![slice(0, first), slice(10, later)], Vec::new())
    }

    fn record(shape: u16, x: f32) -> PlacementRecord {
        PlacementRecord {
            shape,
            position: [x, 0.0, 5.0],
            raw: [0; 3],
            node: ScnNode(1),
            stand_in: false,
            path: None,
            collision: None,
            drawn: true,
            mesh: None,
        }
    }

    fn prop(shape: u16, x: f32) -> FacingProp {
        FacingProp {
            shape,
            position: [x, 0.0, -5.0],
            node: GateNode::ROOT,
            reach: None,
        }
    }

    fn world(records: Vec<PlacementRecord>, view_facing: Vec<FacingProp>) -> World {
        World {
            face_replays: crate::world::WorldFaceReplays::default(),
            unbaked: UnbakedProps::default(),
            terrain_runs: Vec::new(),
            ground_order: GroundOrder::default(),
            ir: SodModelIr::new("WORLD"),
            terrain_patches: 0,
            props_placed: 0,
            bounds: ShapeExtent {
                min: [0.0; 3],
                max: [0.0; 3],
                radius: 0.0,
            },
            scenery_stop: None,
            terrain: TerrainSurface::default(),
            tap_failures: Vec::new(),
            placements: PlacementRecords {
                records,
                ..PlacementRecords::default()
            },
            view_facing,
            gate_nodes: Vec::new(),
            prop_runs: Vec::new(),
        }
    }

    /// Two slots, two view-facing props and two placements of [`SHAPE`]; slot 1 turns into
    /// [`OTHER`] at tick 10.
    fn scene() -> FilmScene {
        let timeline = timeline(
            vec![actor(1, SHAPE, -4.0), actor(2, SHAPE, 4.0)],
            vec![actor(1, OTHER, -4.0), actor(2, SHAPE, 4.0)],
        );
        let shapes = HashMap::from([
            (SHAPE, model(&[upright(0.0)])),
            (OTHER, model(&[upright(1.0)])),
        ]);
        let world = world(
            vec![record(SHAPE, -3.0), record(SHAPE, 3.0)],
            vec![prop(SHAPE, -3.0), prop(SHAPE, 3.0)],
        );
        FilmScene::new(timeline, shapes, Some(world))
    }

    fn swap(target: OverrideTarget) -> ShapeOverride {
        ShapeOverride {
            target,
            shape: SHAPE,
            ir: model(&[upright(0.0), upright(3.0)]),
            stream: None,
        }
    }

    /// Where `after` differs from `before`: the actors and view-facing draws by index.
    fn changed(before: &SceneFrame, after: &SceneFrame) -> (Vec<usize>, Vec<usize>) {
        let differs = |a: &[ActorDraw], b: &[ActorDraw]| {
            (0..a.len().max(b.len()))
                .filter(|&i| a.get(i) != b.get(i))
                .collect()
        };
        (
            differs(&before.actors, &after.actors),
            differs(&before.view_facing, &after.view_facing),
        )
    }

    #[test]
    fn one_of_two_slots_on_a_shape_changes_and_the_other_draw_is_equal() {
        let mut scene = scene();
        let before = scene.frame(0.0);
        scene.set_override(Some(swap(OverrideTarget::Actor(2))));
        let after = scene.frame(0.0);
        let drawn = scene.active_override().expect("the override is set").drawn;
        assert_eq!(changed(&before, &after), (vec![1], vec![]));
        assert_eq!(after.actors[1].shape_id, drawn);
        assert_eq!(after.actors[1].source, DrawSource::Actor(2));
        assert_eq!(scene.shape(drawn).map(|s| s.indices.len()), Some(6));
        scene.set_override(None);
        assert_eq!(scene.frame(0.0), before, "revert restores the frame");
        assert_eq!(scene.active_override(), None);
        assert!(scene.shape(drawn).is_none(), "the spare shape is gone");
    }

    /// A slot that loads another shape draws it, not the replacement of the one picked.
    #[test]
    fn a_slot_that_changes_shape_leaves_the_override() {
        let mut scene = scene();
        let later = scene.frame(10.0);
        scene.set_override(Some(swap(OverrideTarget::Actor(1))));
        assert_ne!(scene.frame(0.0).actors[0].shape_id, SHAPE);
        assert_eq!(scene.frame(10.0), later);
    }

    #[test]
    fn one_of_two_view_facing_props_changes() {
        let mut scene = scene();
        let before = scene.frame(0.0);
        scene.set_override(Some(swap(OverrideTarget::ViewFacing(1))));
        let after = scene.frame(0.0);
        let drawn = scene.active_override().expect("set").drawn;
        assert_eq!(changed(&before, &after), (vec![], vec![1]));
        assert_eq!(after.view_facing[1].shape_id, drawn);
        // The replacement's header turns nothing to the view, so it stands as placed.
        assert_eq!(after.view_facing[1].world_matrix[0], 1.0);
        assert_eq!(after.view_facing[1].world_matrix[12..15], [3.0, 0.0, -5.0]);
        scene.set_override(None);
        assert_eq!(scene.frame(0.0), before);
    }

    #[test]
    fn a_placement_adds_one_draw_at_its_position() {
        let mut scene = scene();
        let before = scene.frame(0.0);
        scene.set_override(Some(swap(OverrideTarget::Placement(1))));
        let after = scene.frame(0.0);
        let drawn = scene.active_override().expect("set").drawn;
        assert_eq!(changed(&before, &after), (vec![], vec![2]));
        let added = after.view_facing[2];
        assert_eq!(added.shape_id, drawn);
        assert_eq!(added.position, [3.0, 0.0, 5.0]);
        assert_eq!(added.source, DrawSource::Origin);
        assert_eq!(added.world_matrix[12..15], [3.0, 0.0, 5.0]);
        scene.set_override(None);
        assert_eq!(scene.frame(0.0), before);
    }

    /// A prop's or a placement's index names an occurrence of one world only; a slot is the
    /// film's.
    #[test]
    fn swapping_the_world_drops_a_world_override_and_keeps_a_slots() {
        let mut scene = scene();
        let world = scene.world().expect("a world").clone();
        for target in [OverrideTarget::ViewFacing(1), OverrideTarget::Placement(1)] {
            scene.set_override(Some(swap(target)));
            let drawn = scene.active_override().expect("set").drawn;
            scene.swap_world(world.clone());
            assert_eq!(scene.active_override(), None, "{target:?}");
            assert!(scene.shape(drawn).is_none(), "{target:?}");
        }
        scene.set_override(Some(swap(OverrideTarget::Actor(2))));
        let held = scene.active_override();
        let frame = scene.frame(0.0);
        scene.swap_world(world);
        assert_eq!(scene.active_override(), held);
        assert_eq!(scene.frame(0.0), frame);
    }

    #[test]
    fn an_occurrence_the_world_does_not_hold_sets_nothing() {
        let mut scene = scene();
        let before = scene.frame(0.0);
        for target in [OverrideTarget::Placement(7), OverrideTarget::ViewFacing(7)] {
            scene.set_override(Some(swap(target)));
            assert_eq!(scene.active_override(), None);
        }
        let mut wrong = swap(OverrideTarget::Placement(0));
        wrong.shape = OTHER;
        scene.set_override(Some(wrong));
        assert_eq!(scene.active_override(), None);
        assert_eq!(scene.frame(0.0), before);
    }

    /// Every swap takes a new id, past any a shape, actor or placement names.
    #[test]
    fn spare_ids_are_new_each_time_and_name_nothing_else() {
        let timeline = timeline(vec![actor(1, FIRST_SPARE_ID, 0.0)], Vec::new());
        let shapes = HashMap::from([
            (FIRST_SPARE_ID, model(&[upright(0.0)])),
            (SHAPE, model(&[upright(0.0)])),
        ]);
        let world = world(
            vec![record(FIRST_SPARE_ID - 1, 0.0)],
            vec![prop(SHAPE, 0.0)],
        );
        let mut scene = FilmScene::new(timeline, shapes, Some(world));
        let mut ids = Vec::new();
        for _ in 0..3 {
            scene.set_override(Some(swap(OverrideTarget::ViewFacing(0))));
            ids.push(scene.active_override().expect("set").drawn);
        }
        assert_eq!(
            ids,
            [FIRST_SPARE_ID - 2, FIRST_SPARE_ID - 3, FIRST_SPARE_ID - 4]
        );
    }

    /// The replacement keeps only the materials the scene already holds.
    #[test]
    fn a_material_the_scene_lacks_does_not_glow() {
        let glow = |r| EmissiveMaterial::night([r, 0, 0]);
        let with_material = |material| {
            let mut ir = model(&[upright(0.0)]);
            let slot = ir.materials.intern(material).expect("room");
            for v in &mut ir.vertices {
                v.set_surface(slot);
            }
            ir
        };
        let shapes = HashMap::from([(SHAPE, with_material(glow(200)))]);
        let mut scene = FilmScene::new(
            timeline(vec![actor(1, SHAPE, 0.0)], Vec::new()),
            shapes,
            None,
        );
        let surface_of = |scene: &mut FilmScene, material| {
            scene.set_override(Some(ShapeOverride {
                target: OverrideTarget::Actor(1),
                shape: SHAPE,
                ir: with_material(material),
                stream: None,
            }));
            let drawn = scene.active_override().expect("set").drawn;
            scene.shape(drawn).expect("uploaded").vertices[0].surface()
        };
        assert_eq!(surface_of(&mut scene, glow(100)), 0, "a new material");
        let held = surface_of(&mut scene, glow(200));
        assert_eq!(
            scene.materials().slots().nth(usize::from(held)),
            Some(&glow(200))
        );
    }

    /// What a mesh node draws as: ground, base or decal.
    #[derive(Debug, PartialEq)]
    enum As {
        Ground,
        Base,
        Decal,
    }

    /// The triangles of each mesh node, in the order the nodes are walked: depth first.
    fn drawn_order(ir: &SodModelIr) -> Vec<(As, Vec<[u32; 3]>)> {
        let mut stack: Vec<NodeId> = ir.root_nodes.iter().rev().copied().collect();
        let mut out = Vec::new();
        while let Some(node) = stack.pop().and_then(|id| ir.node(id)) {
            if let NodeKind::Mesh {
                index_offset,
                index_count,
                is_decal,
                ..
            } = node.kind
            {
                let start = index_offset as usize;
                let window = &ir.indices[start..][..index_count as usize];
                let drawn_as = match (node.name == GROUND_NODE, is_decal) {
                    (true, _) => As::Ground,
                    (false, false) => As::Base,
                    (false, true) => As::Decal,
                };
                out.push((drawn_as, window.as_chunks::<3>().0.to_vec()));
            }
            stack.extend(node.children.iter().rev());
        }
        out
    }

    /// Flat faces leave their node, a decal node's too, for a ground child walked before the
    /// node's other children, no triangle is lost, and a Gouraud fan follows its triangles.
    #[test]
    fn flat_faces_move_to_ground_nodes_in_the_shapes_order() {
        // Raised, flat, raised, flat, the flat two metres down, under a prop standing at 2.
        let mut ir = model(&[
            upright(0.0),
            level(0.0, -2.0),
            upright(1.0),
            level(3.0, -2.0),
        ]);
        ir.vertices.extend(level(0.0, -2.0).map(vertex));
        ir.vertices.extend(upright(2.0).map(vertex));
        ir.indices.extend(12..18);
        ir.allocate_node(
            "D",
            Some(NodeId(0)),
            IDENTITY_MATRIX,
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 12,
                vertex_count: 6,
                index_offset: 12,
                index_count: 6,
                is_decal: true,
            },
        );
        let fan = |start| GouraudPolygon {
            corners: Vec::new(),
            values: Vec::new(),
            normals: Vec::new(),
            flat: None,
            indices: start..start + 3,
        };
        ir.gouraud = vec![fan(6), fan(9)];
        move_flat_to_ground(&mut ir, 2.0);
        assert_eq!(
            drawn_order(&ir),
            [
                (As::Base, vec![[0, 1, 2], [6, 7, 8]]),
                (As::Ground, vec![[3, 4, 5], [9, 10, 11]]),
                (As::Decal, vec![[15, 16, 17]]),
                (As::Ground, vec![[12, 13, 14]]),
            ]
        );
        let fans: Vec<_> = ir.gouraud.iter().map(|p| p.indices.clone()).collect();
        assert_eq!(fans, [3..6, 9..12]);
    }

    #[test]
    fn a_wholly_flat_node_becomes_ground_and_a_raised_one_is_untouched() {
        let mut flat = model(&[level(0.0, 0.0), level(2.0, 0.05)]);
        move_flat_to_ground(&mut flat, 0.0);
        assert_eq!(
            drawn_order(&flat),
            [(As::Ground, vec![[0, 1, 2], [3, 4, 5]])]
        );
        let raised = model(&[upright(0.0), level(0.0, 3.0)]);
        let mut unchanged = raised.clone();
        move_flat_to_ground(&mut unchanged, 0.0);
        assert_eq!(unchanged, raised);
    }

    /// A prop's flat faces are painted with the ground, as the world paints a placement's.
    #[test]
    fn a_props_flat_faces_move_to_the_ground_and_an_actors_do_not() {
        let mut scene = scene();
        let flat = |target| {
            Some(ShapeOverride {
                target,
                shape: SHAPE,
                ir: model(&[level(0.0, 0.0)]),
                stream: None,
            })
        };
        let names = |scene: &FilmScene| {
            let drawn = scene.active_override().expect("set").drawn;
            let ir = scene.shape(drawn).expect("uploaded");
            ir.meshes().map(|m| m.node.name.clone()).collect::<Vec<_>>()
        };
        for target in [OverrideTarget::Placement(0), OverrideTarget::ViewFacing(0)] {
            scene.set_override(flat(target));
            assert_eq!(names(&scene), [GROUND_NODE], "{target:?}");
        }
        scene.set_override(flat(OverrideTarget::Actor(1)));
        assert_eq!(names(&scene), ["M"]);
    }

    /// A face near the plane paints as ground from exactly on it, as the world build puts it,
    /// and a corner it shares with a raised face stays for that face.
    #[test]
    fn flat_corners_go_to_the_plane_and_a_shared_one_is_copied() {
        // A wall from 5 cm up, its two low corners shared with a flat triangle 5 cm up too,
        // under a prop standing a metre up.
        let mut ir = model(&[[[0.0, -0.95, 0.0], [0.0, 1.0, 0.0], [2.0, -0.95, 0.0]]]);
        ir.vertices.push(vertex([1.0, -0.95, 1.0]));
        ir.indices.extend([0, 3, 2]);
        ir.nodes[0].kind = NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 4,
            index_offset: 0,
            index_count: 6,
            is_decal: false,
        };
        ir.rank_spheres.push(RankSphere {
            vertices: 0..4,
            centre: [0.0; 3],
            radius: 1.0,
        });
        ir.gouraud = vec![GouraudPolygon {
            corners: vec![0, 3, 2],
            values: Vec::new(),
            normals: Vec::new(),
            flat: None,
            indices: 3..6,
        }];
        move_flat_to_ground(&mut ir, 1.0);
        let heights = |corners: &[u32]| -> Vec<f32> {
            corners
                .iter()
                .map(|&i| ir.vertices[i as usize].position[1])
                .collect()
        };
        assert_eq!(
            drawn_order(&ir),
            [(As::Base, vec![[0, 1, 2]]), (As::Ground, vec![[4, 3, 5]])]
        );
        assert_eq!(heights(&[0, 1, 2]), [-0.95, 1.0, -0.95], "the wall");
        assert_eq!(heights(&[4, 3, 5]), [-1.0; 3], "the flat face");
        assert_eq!(ir.gouraud[0].corners, [4, 3, 5]);
        assert_eq!(ir.rank_spheres[0].vertices, 0..6);
        assert_eq!(ir.meshes().map(|m| m.indices.len()).sum::<usize>(), 6);
        for mesh in ir.meshes() {
            let window = mesh.vertex_offset..mesh.vertex_offset + arena_index(mesh.vertices.len());
            assert!(mesh.indices.iter().all(|i| window.contains(i)));
        }
    }

    /// The world bakes a placement without true colour, smooth normal or Gouraud shading, so
    /// its replacement has none either; an actor and a view-facing prop keep theirs.
    #[test]
    fn a_placements_replacement_is_shaded_as_the_world_bakes_it() {
        let mut scene = scene();
        let mut coloured = model(&[upright(0.0)]);
        for v in &mut coloured.vertices {
            v.true_colour = [200, 100, 50, 255];
            v.smooth_normal = [1, 2, 3, 0];
        }
        coloured.gouraud = vec![GouraudPolygon {
            corners: vec![0, 1, 2],
            values: vec![0; 3],
            normals: Vec::new(),
            flat: None,
            indices: 0..3,
        }];
        for (target, kept) in [
            (OverrideTarget::Placement(0), false),
            (OverrideTarget::ViewFacing(0), true),
            (OverrideTarget::Actor(1), true),
        ] {
            scene.set_override(Some(ShapeOverride {
                target,
                shape: SHAPE,
                ir: coloured.clone(),
                stream: None,
            }));
            let drawn = scene.active_override().expect("set").drawn;
            let ir = scene.shape(drawn).expect("uploaded");
            let want = if kept {
                ([200, 100, 50, 255], [1, 2, 3, 0])
            } else {
                ([0; 4], [0; 4])
            };
            let v = ir.vertices[0];
            assert_eq!((v.true_colour, v.smooth_normal), want, "{target:?}");
            let class = if kept { 0 } else { SCENERY_PROP };
            assert_eq!(v.scenery_class, class, "{target:?}");
            assert_eq!(ir.gouraud.is_empty(), !kept, "{target:?}");
        }
    }
}
