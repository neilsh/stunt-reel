//! Static island world: ocean, terrain, and placed scenery props, built without a GPU.
//!
//! The world is the part of a film scene that never moves (GLOSSARY.md: **World**). It is
//! assembled from three byte inputs that the caller locates and reads:
//!
//! - the anchor table (`ANCHORPT.DAT`, parsed by [`crate::anchor::parse_anchor_table`]), the same
//!   records `OP_TAP` resolves against (ADR-0001);
//! - `MAP.BIN`, whose 30-byte patches index that table to form terrain polygons;
//! - `SCENERY.scn`, a BSP tree of prop placements referencing shapes by resource ID.
//!
//! [`build_world`] merges them with the decoded shapes of the film's archive into one
//! [`crate::contracts::SodModelIr`] that is drawn with an identity transform. This module never touches the
//! filesystem: where those files live is the caller's concern.
//!
//! Where the props stand is the `scenery` module's question (GLOSSARY.md: **Placement**,
//! **Scenery walk**); this module builds the meshes around its answer.
//!
//! Anchor records are raw island coordinates mapped to `[I1]` by
//! [`crate::anchor::AnchorPoint::register_position`]; placements apply the same `(-x, -y, z)`
//! mapping. Mesh output follows `[I2]` (flat arena), `[I3]` (palette indices), and `[I5]`
//! (props' coplanar decals go into a separate batch so renderers can depth-bias them).

mod actor_cull;
mod actor_walk;
mod assemble;
mod ground_order;
mod ground_split;
mod map_bin;
mod mesh;
mod open_hill;
mod open_model;
mod open_model_gen;
mod open_model_masses;
mod open_model_person;
mod open_model_plane;
mod open_model_sprites;
mod placed;
mod probe;
mod scenery;
mod slot_order;
mod stand_in;
mod tap_props;
mod terrain;
mod unbaked;

pub use actor_cull::{ActorCull, QueuedActor};
pub use actor_walk::{ActorWalk, WalkEntry};
pub(crate) use assemble::build_world_placed;
pub use assemble::{
    FacingProp, GateNode, World, WorldInputs, WorldMesh, build_world, build_world_as,
};
pub use ground_order::GroundOrder;
pub use mesh::{Bake, GROUND_NODE, PropRun};
pub(crate) use mesh::{as_placed_prop, face_lies_flat, on_plane};
pub use open_hill::OpenHill;
pub use open_model::{
    Axis, CityGrid, Coast, District, IslandFeatures, LAMP_ENTRIES, LAND_COLOUR, LOT_COLOUR,
    MeshJoint, NIGHT_FACE_ENTRIES, OpenModelBox, OpenModelMesh, OpenModelStandIns, PropClass,
    PropOpenModel, RAIL_COLOUR, ROAD_COLOUR, RUNWAY_COLOUR, Rail, RoadKit, Runway, SEA_COLOUR,
    Scatter, SmoothTriangle, box_faces, build_open_model_world, class_colour, drop_town_roads,
    grid_streets, grounded_open_shape, is_night_face, open_model_shape, strip_quad,
};
pub use open_model_gen::{GENERATORS, GLYPHS, Glyph, LETTER_NAMES, generator_mesh};
pub use open_model_masses::{Masses, building_masses};
pub use open_model_person::{PERSON_COLOURS, PERSON_POSES};
pub use open_model_plane::{
    Canopy, CanopyKind, Code, CodeError, Dome, Engine, EngineKind, EngineOn, EnginePart, Fuselage,
    GEAR_MIRROR_OPERAND, GEAR_OPERAND, Gear, Hull, Insignia, InsigniaKind, InsigniaOn, Markings,
    Nose, PROPELLER_OPERAND, PanelLines, Pilot, PlaneKind, PlaneSpec, Pose, Profile, Ramp, Rider,
    Tail, TailKind, Wing, WingPattern,
};
// The `plane` recipe trial (#3505) builds from the same placed parts.
pub use open_model_plane::{
    PROP_LEGS, PROP_WHEELS, Panel, Placed, PlacedCanopy, PlacedDome, PlacedEngine, PlacedRider,
    PlacedTail, PlacedWing, RING_SIDES, Ring, WHEEL_RADIUS, fuselage_rings, place, stroke_quads,
    text_width, wing_panels,
};
pub use open_model_sprites::{
    EXPLOSION_CELS, EXPLOSION_SHAPES, SMOKE_SHAPES, open_model_sprite_extent,
    open_model_sprite_shape, open_model_sprites,
};
pub use placed::{ArenaSpan, MeshSpans, PlacementRecord, PlacementRecords};
pub use probe::ProbeActor;
pub use scenery::{
    LodSpan, MODERN_DETAIL_REACH, PartitionStep, SceneryShapes, SceneryTree, ScnNode, ScnStop,
    ScnStopReason, Split, scenery_shape_ids,
};
pub(crate) use scenery::{Placements, place_props_among, place_props_within};
pub use slot_order::SlotEntry;
pub use stand_in::{HillModel, ShapeStandIns};
pub use tap_props::{TapFailure, TapFailureReason};
pub use terrain::{GroundPlane, TerrainRun, TerrainSurface};
pub use unbaked::{SharedMesh, UnbakedNode, UnbakedProps, placed_position};

#[cfg(test)]
mod test_support;
