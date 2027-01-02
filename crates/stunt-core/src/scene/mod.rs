//! Film scene: a [`crate::flm::FilmTimeline`] bound to the shapes and world it plays in, without a GPU.
//!
//! A film scene is the data a renderer needs to draw any moment of a film (GLOSSARY.md:
//! **Film scene**, **Scene frame**). [`FilmScene::frame`] samples the timeline and pairs each
//! actor with the shape its `shape_id` names, producing a [`SceneFrame`] of plain data in
//! `[I1]` metres. Nothing here touches the filesystem or a graphics API: callers locate the
//! files and hand over their bytes ([`SceneInputs`]) or pre-built parts ([`FilmScene::new`]).
//!
//! Shapes come from a film's `.ALL` archive or straight from the game's `RES` files
//! ([`ShapeSource`]); a stock archive chunk is a copy of a `RES` item, so both give the same
//! shape for an id (`research/makeone-exe/linking.md` § 2 and `superset.md` § 1). Archive chunk names follow
//! `# [FMT-ALL-CHUNKS]` (`MODEL_%04X.SOD`, `[I8]`): the hex in the name is the resource ID that
//! `ActorTransform::shape_id` carries. Chunks that stop at an
//! opcode outside the decoded table keep the geometry parsed so far and carry the stop in
//! their decode record, so a partial shape is still a value with provenance. The anchor
//! table follows ADR-0001.

mod bank;
mod blast;
mod detail;
mod film;
mod flown;
mod frame;
mod impact;
mod labels;
mod projection;
mod shadow;
mod shape_override;
mod shapes;
mod smoke;
mod spinner;
mod sprite;
mod wheel_roll;

pub use self::bank::{PREVIOUS_FRAME_TICKS, RotorArm, angle_bank};
pub use self::blast::{
    BLAST_AGE_TICKS, BLAST_ENGULF_SHARE, BLAST_FIRST_AGE, BLAST_GROUND_CELLS,
    BLAST_OWN_ACTOR_METRES, BLAST_REST_METRES, BLAST_SELECTOR, BLAST_SMALL_SHARE,
    BLAST_SOLID_REACH, BlastDraw, BlastGround, BlastSite, BlastSlot, BlastSolid, BlastWords,
    beside, blast_age, blast_solids, collision_solids, is_blast, painted_solids, placement_bounds,
};
pub use self::detail::{DetailSource, DetailWindow, DetailWorld, detail_windows, window_at};
pub use self::film::{
    FilmScene, PlacedIsland, SceneError, SceneInputs, SceneReport, WorldFrom, WorldSource,
    WorldStats,
};
pub use self::flown::{FLOWN_BLAST_SIZE, FlownActor, FlownBlast};
pub use self::frame::{ActorDraw, CelBlend, DrawSource, SceneFrame, SpriteDraw};
pub use self::impact::{
    IMPACT_CHANGE_MPS, IMPACT_DUST_SIZE, IMPACT_FALL_MPS, IMPACT_JUMP_MPS, IMPACT_LIFE_TICKS,
    IMPACT_NEAR_METRES, IMPACT_REST_TICKS, IMPACT_SWAP_FALL_METRES, Impact, ImpactDraw, Impacts,
};
pub use self::labels::{ShapeNames, label_lines};
pub use self::projection::{GateView, ViewCamera, film_prop_count};
pub use self::shadow::{GIANT_SHADOW_LENGTH, GiantShadow, is_giant_shadow_caster};
pub use self::shape_override::{ActiveOverride, OverrideTarget, ShapeOverride};
pub use self::shapes::{
    ArchiveShapes, RelitShapes, ShapeSource, SkippedChunk, decode_archive_shapes,
    decode_archive_shapes_painted, decode_res_shapes, decode_res_shapes_among,
};
pub use self::smoke::{
    SMOKE_CELS, SMOKE_SELECTOR, SmokeColumn, SmokeDraw, SmokePuff, is_smoke, smoke_column,
};
pub use self::spinner::{
    SPIN_OPERAND, SPIN_PROBE, SPIN_STEPS, SpinClock, Spinner, axis_distance, find_spinners,
    pose_spinners, turn_about,
};
