//! The per-frame side of a film scene: what [`FilmScene`] draws at one tick.

use super::bank::{PREVIOUS_FRAME_TICKS, RotorArm, angle_bank};
use super::blast::{
    BLAST_FIRST_AGE, BLAST_REST_METRES, BLAST_SMALL_SHARE, BlastDraw, BlastGround, BlastSite,
    BlastWords, beside, blast_solids, is_blast, painted_solids, placement_bounds,
};
use super::film::FilmScene;
use super::flown::{
    FLOWN_BLAST_SIZE, FlownActor, FlownBlast, blast_cel, replace_slot, water_index,
};
use super::impact::{IMPACT_DUST_SIZE, Impact, ImpactDraw, last_painted};
use super::projection::{
    GateView, IDENTITY_MATRIX, OpenGates, ViewCamera, camera_heading, distance, facing_matrix,
    lifted, transform_point,
};
use super::shadow::{GiantShadow, ground_shadow, is_giant_shadow_caster, shadow_height};
use super::shape_override::OverrideTarget;
use super::smoke::{SmokeColumn, SmokeDraw, SmokePuff, is_smoke, smoke_column};
use super::spinner::SpinClock;
use super::sprite::{cel_blend, sprite_gate_open};
use crate::contracts::trajectory::DEFAULT_CAMERA_LENS;
use crate::contracts::{
    ActorTransform, BankVariables, CameraTransform, PaletteControls, ShapeExtent, SodModelIr,
    palette::PALETTE_CONTROL_FULL,
};
use crate::credits::CreditLines;
use crate::flm::{SIF_MOVES, SIF_SHADOW};
use crate::sod::{AngleBank, ROLL_OPERAND, ShadeLight, faces_view};
use crate::world::{
    ActorCull, ActorWalk, Buckets, GroundPlane, PlacementRecord, ProbeActor, Probed, SlotEntry,
    WalkEntry,
};
use std::collections::BTreeMap;

/// Film ticks between the frame drawn and the drawn frame whose slot position the shadow
/// probe sweeps from (slot `+0x24..+0x2F`, `research/playone-exe/film-load.md` section 5).
///
/// One tick, the commonest spacing of a frame that draws a new tick under the capture harness;
/// 2-tick frames also occur and larger gaps are not ruled out
/// (`research/playone-exe/angle-bank.md` section 2). A frame redrawing the same tick has no
/// motion to sweep. Separate from [`PREVIOUS_FRAME_TICKS`], whose 0 suits the angle bank only.
const SHADOW_PROBE_PREVIOUS_TICKS: f32 = 1.0;

/// `[I1]` metres in the DOS axes the scenery tree and `PLAYONE`'s walks use; the map is its
/// own inverse.
fn dos_axes(p: [f32; 3]) -> [f32; 3] {
    [-p[0], -p[1], p[2]]
}

/// What an [`ActorDraw`] draws for: an identity that stays the same from tick to tick, while a
/// draw's index in [`SceneFrame::actors`] does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DrawSource {
    /// A film slot, by [`ActorTransform::actor_id`].
    Actor(u32),
    /// A view-facing prop, by its index into [`World::view_facing`](crate::world::World::view_facing).
    ViewFacing(usize),
    /// The loose model a scene bound with no actors draws at the origin.
    Origin,
}

/// One drawable actor in a [`SceneFrame`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActorDraw {
    /// The slot, prop or loose model this draw belongs to.
    pub source: DrawSource,
    /// Key of the shape to draw, as accepted by [`FilmScene::shape`].
    pub shape_id: u16,
    /// Column-major model-to-world matrix in `[I1]`.
    pub world_matrix: [f32; 16],
    /// The slot's own `[I1]` rotation, from which `PLAYONE` builds the actor's integer draw
    /// matrix ([`crate::sod::draw_matrix`]); `None` for a draw no slot turns, such as a
    /// view-facing one.
    pub rotation: Option<[f32; 4]>,
    /// The slot's position in world `[I1]` metres, where `PLAYONE` queues the actor's
    /// pending-list entry (image `0x1A90`); [`Self::world_matrix`]'s origin lies off it by
    /// the shape's ground offset.
    pub position: [f32; 3],
    /// Visibility state mask of the actor at this tick.
    pub state_mask: u16,
    /// Distance in metres from the camera eye to the actor position.
    pub distance: f32,
    /// Model-to-world matrix of the actor's ground shadow, when its slot casts one
    /// (`SIF_SHADOW`): the actor flattened straight down onto the ground plane under its
    /// origin and lifted by the `[I5]` decal displacement. The shadow is the same shape
    /// drawn again through this matrix in palette index 0 (`research/playone-exe/actor-shadow.md`).
    pub shadow_matrix: Option<[f32; 16]>,
    /// The matrix the parity look draws that shadow through instead, for a slot that does not
    /// move: level at `y = 0` (`actor-shadow.md` § 3). `None` for a moving or a flown slot.
    pub still_shadow_matrix: Option<[f32; 16]>,
    /// True for the view slot's draw: PLAYONE draws its shadow but not the actor (image
    /// `0x1E26`), so a renderer draws only [`Self::shadow_matrix`] and no sprite.
    pub shadow_only: bool,
    /// True when `PLAYONE`'s cull from the frame's camera queues no draw of the actor
    /// ([`ActorCull`], image `0x1B0C`): the game shows neither its body nor its sprites, only
    /// its shadow, which has its own cull. False for a camera no slot drives and for a shape
    /// with no header.
    pub culled: bool,
    /// The light `OP_SHADES` shades the shape's normals against for this draw: for actors,
    /// the current tick's [`ShadeLight::world`] from film variable 13, turned by the actor's
    /// rotation ([`ShadeLight::for_actor`]) unless view-facing; for the origin shape, the
    /// current tick's world light; for view-facing props and swapped placements, the opening
    /// decode light ([`RelitShapes::light`](super::RelitShapes::light)).
    /// A renderer decodes the shape again under it ([`FilmScene::relit_shapes`]) when it
    /// differs from the light the scene decoded under.
    pub light: ShadeLight,
    /// The angle-bank words the shape's `OP_ROTX`, `OP_ROTY` and `OP_ROTZ` read at this tick,
    /// every other word 0 ([`AngleBank::only`]). A renderer decodes the shape again in this
    /// pose ([`FilmScene::relit_shapes`]) unless it is [`AngleBank::REST`], the pose the scene
    /// decoded.
    pub bank: AngleBank,
}

/// One image an actor's shape draws in screen space (`OP_ANIMATE`) in a [`SceneFrame`].
///
/// `PLAYONE` blits it as a square `size` across at the anchor's projected point, palette
/// index 0 transparent, with no depth test of its own (`research/playone-exe/sod-animate.md`),
/// at its slot's place in the scenery walk ([`Self::after`]).
#[derive(Debug, Clone, PartialEq)]
pub struct SpriteDraw {
    /// Image resource of the frame, a key of [`FilmScene::image`].
    pub image_id: u16,
    /// Centre of the square in world `[I1]` metres.
    pub centre: [f32; 3],
    /// Side of the square in metres.
    pub size: f32,
    /// Index into [`SceneFrame::actors`] of the actor whose shape draws it, or of the flown
    /// plane whose explosion it is (`usize::MAX` when that plane is not drawn).
    pub actor: usize,
    /// The world's placements the scenery walk draws after this sprite's slot, as ascending
    /// indices into [`World::placements`](crate::world::World::placements)' records, only those the world draws
    /// ([`crate::world::PlacementRecords::slot_order`]; `research/playone-exe/scene-walk-actors.md`).
    /// `None` when the walk gives the slot no place: no world, no header or open-model sprite
    /// extent for the slot's extent, or a node on its path that drops it; and for a flown
    /// plane's explosion.
    pub after: Option<Vec<u32>>,
    /// The neighbouring frame the modern look fades this one with, by how far the bank word
    /// has gone through it; `None` for no fade. The other looks draw [`Self::image_id`] alone.
    pub blend: Option<CelBlend>,
}

/// The frame a [`SpriteDraw`] fades with, and its share.
///
/// Near a frame switch the sprite shows both frames, the drawn one at least half, so the cels
/// cross-fade instead of stepping; the share is a function of the tick's bank word, so a tick
/// fades the same every time (`[I4]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CelBlend {
    /// Image resource of the neighbouring frame, a key of [`FilmScene::image`].
    pub image_id: u16,
    /// The neighbouring frame's share, in `(0, 0.5]`; the drawn frame takes the rest.
    pub weight: f32,
}

/// Everything to draw at one tick.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneFrame {
    /// Sampled film tick (50 Hz, fractional for sub-tick interpolation `[I4]`).
    pub tick: f32,
    /// Lens-zoomed camera at this tick.
    pub view: ViewCamera,
    /// The view camera's lens word at this tick, which also scales the scenery's
    /// level-of-detail switch ([`CameraTransform::lod_keeps_subtree`]).
    pub lens: u16,
    /// True when [`FilmScene::world`] should be drawn with an identity transform.
    pub world: bool,
    /// One draw per actor whose shape is in the table, the view slot's a shadow alone
    /// ([`ActorDraw::shadow_only`]). Actors sharing a shape each get their own draw; there is
    /// no de-duplication.
    pub actors: Vec<ActorDraw>,
    /// Indices into [`Self::actors`] in the order `PLAYONE` paints them from the frame's
    /// camera, each over the last ([`crate::world::ActorWalk`]); an actor it queues no draw
    /// of is left out. Empty for a camera no slot drives.
    pub paint_order: Vec<u32>,
    /// The giant ground shadows the scenery walk gives a place, in actor order. Empty for a
    /// camera no slot drives.
    pub giant_shadows: Vec<GiantShadow>,
    /// The images the actors' shapes draw at this tick, and a flown plane's explosion, in
    /// actor order.
    pub sprites: Vec<SpriteDraw>,
    /// The explosions among the actors' `OP_ANIMATE`s whose gate is open, drawn cel or not
    /// ([`BlastDraw`], #1719 spike), and a flown plane's, in actor order.
    pub blasts: Vec<BlastDraw>,
    /// The smoke columns among the actors' `OP_ANIMATE`s whose gate is open, drawn cel or not
    /// ([`SmokeDraw`]), in actor order.
    pub smoke: Vec<SmokeDraw>,
    /// The ground impacts whose dust is up at this tick ([`ImpactDraw`]), in tick order.
    pub impacts: Vec<ImpactDraw>,
    /// One draw per [`World::view_facing`](crate::world::World::view_facing) prop whose shape is in the table, turned with
    /// this tick's camera heading; drawn as props, never with a shadow.
    pub view_facing: Vec<ActorDraw>,
    /// Film variables the palette is built from at this tick.
    pub palette: PaletteControls,
    /// Credits text on screen at this tick (`0x99` until `0x98`), drawn over the scene.
    pub credits: Option<CreditLines>,
    /// Each terrain patch's place in the order the scenery walk from this tick's eye paints
    /// them, by [`World::terrain_runs`](crate::world::World::terrain_runs)' areas ([`crate::world::GroundOrder::ranks`]); empty without a world.
    pub terrain_ranks: Vec<u16>,
    /// Film var 10 and its rate, which turn the actors' rotors and propellers.
    pub spin: SpinClock,
}

/// An explosion [`FilmScene::sprite_draws`] found, before [`FilmScene::blasts`] places it.
#[derive(Debug, Clone, Copy)]
struct FoundBlast {
    slot: super::blast::BlastSlot,
    actor: usize,
    ordinal: u16,
    centre: [f32; 3],
    size: f32,
    word: u16,
    image_id: Option<u16>,
    /// The age when the caller knows it; `None` reads it from the film's words.
    age: Option<f32>,
}

/// A smoke puff [`FilmScene::sprite_draws`] found, before [`FilmScene::smoke`] gathers it into
/// its column: the slot's actor id, its draw's index and the puff.
type FoundPuff = (u32, usize, SmokePuff);

/// Ticks over which [`SpinClock::step`] averages var 10's change: a film's slices hold var 10
/// still for a few ticks at times, which a one-tick change would read as a stopped rotor.
const SPIN_WINDOW_TICKS: u16 = 16;

/// What a scene's explosions read every frame: each slot's ages and each shape's extent.
#[derive(Debug, Clone)]
pub(super) struct BlastCache {
    words: BlastWords,
    extents: BTreeMap<u16, ShapeExtent>,
    /// The world's [`placement_bounds`]; empty without a world.
    bounds: Vec<[f32; 4]>,
}

/// The film variables one frame's angle banks are filled from, and the arm it draws.
#[derive(Debug, Clone, Copy)]
struct FrameBanks {
    /// Film variables 10 and 12 at the frame drawn.
    now: BankVariables,
    /// At the `PLAYONE` frame before it.
    previous: BankVariables,
    /// At the frame word `0x12` measures var 10's change from.
    change_from: BankVariables,
    /// The arm that replaces word `0x12`, if one is named.
    arm: Option<RotorArm>,
}

impl FrameBanks {
    /// The angle bank of an actor whose `.FLM` animate value is `animate` at film tick `tick`:
    /// [`angle_bank`], with word `0x12` [`RotorArm::word`] when an arm is named.
    fn at(self, tick: f32, animate: u16) -> AngleBank {
        let bank = angle_bank(tick, animate, self.now, self.previous, self.change_from);
        self.arm
            .map_or(bank, |arm| bank.with(RotorArm::OPERAND, arm.word()))
    }
}

impl FilmScene {
    /// Samples the scene at an authored 50 Hz `tick`: [`Self::frame_spanned`] at bank span 0
    /// with no arm.
    ///
    /// An empty timeline yields the default camera and no actors.
    #[must_use]
    pub fn frame(&self, tick: f32) -> SceneFrame {
        self.frame_spanned(tick, 0, None)
    }

    /// Samples the scene at `tick` as seen from `camera`: the view, lens, terrain order,
    /// actor distances, view-facing shapes, sprites and gates follow it. Everything else is as
    /// [`Self::frame`] draws it.
    #[must_use]
    pub fn frame_from(&self, tick: f32, camera: &CameraTransform) -> SceneFrame {
        self.frame_with(tick, 0, None, Some(camera), None)
    }

    /// Samples the scene at `tick` with word `0x12` taking var 10's change over the
    /// `bank_span` ticks before it (clamped to tick 0), or [`RotorArm::word`] when `arm` names
    /// one; every other word is as [`Self::frame`] draws it
    /// (`research/playone-exe/angle-bank.md` section 4.1).
    #[must_use]
    pub fn frame_spanned(&self, tick: f32, bank_span: u32, arm: Option<RotorArm>) -> SceneFrame {
        self.frame_with(tick, bank_span, arm, None, None)
    }

    /// [`Self::frame_from`] with `flown` in place of its slot, or beside the others where the
    /// film has dropped it.
    ///
    /// The film's impact dust for that slot is left out, the film's fade is ignored (its day or
    /// night kept), and a crash adds its explosion.
    #[must_use]
    pub fn frame_flown(
        &self,
        tick: f32,
        camera: &CameraTransform,
        flown: &FlownActor,
    ) -> SceneFrame {
        self.frame_with(tick, 0, None, Some(camera), Some(flown))
    }

    /// The height of the terrain at `p`'s `x` and `z`, of the surfaces there the one nearest
    /// its height; 0 off the map and without a world.
    #[must_use]
    pub fn ground_height(&self, p: [f32; 3]) -> f32 {
        let [x, y, z] = p;
        self.world
            .as_ref()
            .map_or(0.0, |w| w.ground_plane(x, z, y).height_at(x, z))
    }

    /// Whether the surface at `p` is water: no terrain there, or a water colour painted there.
    /// `false` without a world.
    ///
    /// Slower than [`Self::ground_height`], which it need not be asked with: ask at a touch.
    #[must_use]
    pub fn ground_is_water(&self, p: [f32; 3]) -> bool {
        let Some(world) = &self.world else {
            return false;
        };
        let [x, y, z] = p;
        world.ground_colours(x, z, y).is_empty() || {
            let ranks = world.ground_order.ranks(dos_axes(p));
            self.ground_colour(p, &ranks).is_some_and(water_index)
        }
    }

    fn frame_with(
        &self,
        tick: f32,
        bank_span: u32,
        arm: Option<RotorArm>,
        camera: Option<&CameraTransform>,
        flown: Option<&FlownActor>,
    ) -> SceneFrame {
        let world = self.world.is_some();
        let Some(mut record) = self.timeline.sample(tick) else {
            return SceneFrame {
                tick,
                view: ViewCamera::default(),
                lens: DEFAULT_CAMERA_LENS,
                world,
                actors: Vec::new(),
                sprites: Vec::new(),
                blasts: Vec::new(),
                smoke: Vec::new(),
                impacts: Vec::new(),
                view_facing: Vec::new(),
                palette: PaletteControls::default(),
                credits: None,
                terrain_ranks: Vec::new(),
                paint_order: Vec::new(),
                giant_shadows: Vec::new(),
                spin: SpinClock::default(),
            };
        };
        if let Some(flown) = flown {
            replace_slot(&mut record.actors, &flown.now);
        }
        let camera = camera.unwrap_or(&record.camera);
        let eye = camera.eye;
        let heading = camera_heading(camera);
        let previous = self.previous_bank(tick, record.bank);
        let banks = FrameBanks {
            now: record.bank,
            previous,
            change_from: self.bank_ticks_back(tick, bank_span, previous),
            arm,
        };
        let previous_actors = self
            .timeline
            .sample((tick - SHADOW_PROBE_PREVIOUS_TICKS).max(0.0))
            .map(|record| {
                let mut actors = record.actors;
                if let Some(flown) = flown {
                    replace_slot(&mut actors, &flown.before);
                }
                actors
            });
        let world_light = ShadeLight::world(record.palette.sky);
        let cull = ActorCull::new(camera);
        let mut queued = Vec::new();
        let mut giant_shadows = Vec::new();
        let mut actors: Vec<ActorDraw> = record
            .actors
            .iter()
            .filter(|a| self.shapes.contains_key(&a.shape_id))
            .filter_map(|a| {
                let shape_id = self.drawn_shape(OverrideTarget::Actor(a.actor_id), a.shape_id);
                Some((a, shape_id, self.shapes.get(&shape_id)?))
            })
            .zip(0u32..)
            .map(|((a, shape_id, shape), index)| {
                let own = a.compute_world_matrix();
                let faces = faces_view(shape);
                let world_matrix = if faces {
                    lifted(facing_matrix(heading, a.position_meters), shape)
                } else {
                    lifted(own, shape)
                };
                let light = if faces {
                    world_light
                } else {
                    world_light.for_actor(a.rotation_quat)
                };
                // Only a moving slot records buckets; the viewer flies its slot.
                let moves = a.state_mask & u16::from(SIF_MOVES) != 0
                    || flown.is_some_and(|f| f.now.actor_id == a.actor_id);
                let probed = (a.casts_shadow || moves).then(|| {
                    let before = previous_actors
                        .iter()
                        .flatten()
                        .find(|p| p.actor_id == a.actor_id)
                        .map_or(a.position_meters, |p| p.position_meters);
                    self.probe(shape, before, a.position_meters)
                });
                let buckets = probed
                    .filter(|_| moves)
                    .map_or_else(Buckets::default, |p| p.buckets);
                // The height a code-8 box gives the shadow, for a slot that casts one.
                let top = probed.filter(|_| a.casts_shadow).map(|p| p.top);
                // A slot that does not move is never probed, so the game's plane stays
                // the level one (actor-shadow.md § 3). The viewer flies its slot.
                let still = a.casts_shadow
                    && a.state_mask & u16::from(SIF_SHADOW) != 0
                    && a.state_mask & u16::from(SIF_MOVES) == 0
                    && flown.is_none_or(|f| f.now.actor_id != a.actor_id);
                if let (Some(top), Some(cull)) = (top, &cull)
                    && is_giant_shadow_caster(shape)
                {
                    let height = if still {
                        0.0
                    } else {
                        shadow_height(self.world.as_ref(), a.position_meters, top)
                    };
                    giant_shadows.extend(self.giant_shadow(camera, cull, index, a, shape, height));
                }
                ActorDraw {
                    source: DrawSource::Actor(a.actor_id),
                    shape_id,
                    world_matrix,
                    rotation: (!faces).then_some(a.rotation_quat),
                    position: a.position_meters,
                    state_mask: a.state_mask,
                    distance: distance(eye, a.position_meters),
                    // The shadow entry `0x1C0D` builds its matrix from the slot's own angles
                    // whatever the header says (research/playone-exe/actor-shadow.md).
                    shadow_matrix: top
                        .map(|top| self.shadow_matrix(a.position_meters, top, &lifted(own, shape))),
                    still_shadow_matrix: still
                        .then(|| ground_shadow(None, a.position_meters, None, &lifted(own, shape))),
                    shadow_only: a.view,
                    culled: match cull {
                        Some(cull) => {
                            let entry = self.walk_entry(&cull, index, a, shape_id, shape);
                            // The view slot is queued no draw of its own (image `0x1E26`).
                            queued
                                .extend(entry.filter(|_| !a.view).map(|e| e.with_buckets(buckets)));
                            entry.is_none()
                        }
                        None => false,
                    },
                    light,
                    bank: match shape.decode() {
                        Some(decode) => banks.at(tick, a.animate()).only(&decode.bank_operands),
                        None if shape.joint_turns().next().is_some() => {
                            let operands = shape.bank_operands();
                            let mut bank = banks.at(tick, a.animate());
                            // A flown slot's path is not the film's, so its wheels stay still.
                            if operands.contains(&ROLL_OPERAND)
                                && flown.is_none_or(|f| f.now.actor_id != a.actor_id)
                            {
                                bank = bank
                                    .with(ROLL_OPERAND, self.wheel_rolls().word(a.actor_id, tick));
                            }
                            bank.only(&operands)
                        }
                        None => AngleBank::REST,
                    },
                }
            })
            .collect();
        let paint_order = cull.map_or_else(Vec::new, |cull| match &self.world {
            Some(world) => world.placements.walk.paint_order(camera, &cull, &queued),
            None => ActorWalk::default().paint_order(camera, &cull, &queued),
        });
        let gate_view = GateView::new(camera);
        let open = self.world.as_ref().map_or_else(OpenGates::default, |w| {
            OpenGates::new(&gate_view, &w.gate_nodes)
        });
        let view_facing: Vec<ActorDraw> = self
            .world
            .iter()
            .flat_map(|w| {
                self.facing
                    .iter()
                    .filter_map(|&index| w.view_facing.get(index).map(|p| (index, p)))
            })
            .filter(|(_, p)| {
                open.is_open(p.node) && p.reach.as_ref().is_none_or(|reach| gate_view.holds(reach))
            })
            .map(|(index, p)| {
                let shape_id = self.drawn_shape(OverrideTarget::ViewFacing(index), p.shape);
                ActorDraw {
                    source: DrawSource::ViewFacing(index),
                    shape_id,
                    world_matrix: if shape_id == p.shape {
                        facing_matrix(heading, p.position)
                    } else {
                        self.override_matrix(heading, p.position)
                    },
                    rotation: None,
                    position: p.position,
                    state_mask: 0,
                    distance: distance(eye, p.position),
                    shadow_matrix: None,
                    still_shadow_matrix: None,
                    shadow_only: false,
                    culled: false,
                    light: self.relit.light(),
                    bank: AngleBank::REST,
                }
            })
            .collect();
        if let Some(shape_id) = self
            .origin_shape
            .filter(|_| record.actors.iter().all(|a| a.view))
        {
            actors.push(ActorDraw {
                source: DrawSource::Origin,
                shape_id,
                world_matrix: IDENTITY_MATRIX,
                rotation: None,
                position: [0.0; 3],
                state_mask: 0,
                distance: distance(eye, [0.0; 3]),
                shadow_matrix: None,
                still_shadow_matrix: None,
                shadow_only: false,
                culled: false,
                light: world_light,
                bank: AngleBank::REST,
            });
        }
        let (mut sprites, mut found, puffs) =
            self.sprite_draws(tick, camera, &record.actors, &actors, banks);
        if let Some(flown) = flown
            && let Some(blast) = flown.blast
        {
            let slot = (flown.now.actor_id, flown.now.shape_id);
            self.add_flown_blast(slot, blast, &actors, &mut sprites, &mut found);
        }
        let moving = if found.is_empty() && puffs.is_empty() {
            Vec::new()
        } else {
            moving_draws(&actors, previous_actors.as_deref())
        };
        let terrain_ranks = self
            .world
            .as_ref()
            .map_or_default(|w| w.ground_order.ranks(dos_axes(camera.eye)));
        let blasts = self.blasts(
            tick,
            &found,
            (&actors, &paint_order),
            &view_facing,
            &moving,
            &terrain_ranks,
        );
        let smoke = self.smoke(&puffs, (&actors, &paint_order), &view_facing, eye);
        let mut impacts = self.impact_draws(
            tick,
            &actors,
            &view_facing,
            previous_actors.as_deref(),
            &terrain_ranks,
        );
        let mut palette = record.palette;
        if let Some(flown) = flown {
            impacts.retain(|draw| draw.impact.slot != flown.now.actor_id);
            palette.brightness = PALETTE_CONTROL_FULL;
            palette.saturation = PALETTE_CONTROL_FULL;
        }
        // After the particles, whose solids already hold the placement it stands for.
        let mut view_facing = view_facing;
        view_facing.extend(self.placement_draw(eye, heading));
        self.place_facing(&view_facing, &mut giant_shadows);
        SceneFrame {
            tick,
            view: ViewCamera::from_authored(camera),
            lens: camera.lens,
            world,
            actors,
            paint_order,
            giant_shadows,
            sprites,
            blasts,
            smoke,
            impacts,
            view_facing,
            palette,
            credits: self.timeline.credits_at(tick).cloned(),
            terrain_ranks,
            spin: SpinClock {
                var10: record.bank.var10,
                step: self
                    .timeline
                    .sample((tick - f32::from(SPIN_WINDOW_TICKS)).max(0.0))
                    .map_or(0, |before| {
                        let change = record.bank.var10.wrapping_sub(before.bank.var10);
                        change
                            .cast_signed()
                            .checked_div(SPIN_WINDOW_TICKS.cast_signed())
                            .unwrap_or(0)
                    }),
            },
        }
    }

    /// Adds the explosion of a flown plane, film slot `slot`: its cel to `sprites` when the
    /// scene holds one, and, with [`Self::with_blasts`], itself to `found`; both kept in
    /// actor order.
    fn add_flown_blast(
        &self,
        slot: super::blast::BlastSlot,
        blast: FlownBlast,
        draws: &[ActorDraw],
        sprites: &mut Vec<SpriteDraw>,
        found: &mut Vec<FoundBlast>,
    ) {
        let source = DrawSource::Actor(slot.0);
        // A plane whose shape the scene lacks is not drawn; its explosion still is.
        let actor = draws
            .iter()
            .position(|d| d.source == source)
            .unwrap_or(usize::MAX);
        let image_id = blast_cel(&self.images, blast.age);
        if self.blasts {
            let at = found.partition_point(|b| b.actor <= actor);
            found.insert(
                at,
                FoundBlast {
                    slot,
                    actor,
                    // No shape holds this sprite, so no ordinal of one clashes with it.
                    ordinal: u16::MAX,
                    centre: blast.at,
                    size: FLOWN_BLAST_SIZE,
                    word: 0,
                    image_id,
                    age: Some(blast.age),
                },
            );
        }
        if let Some(image_id) = image_id {
            let at = sprites.partition_point(|s| s.actor <= actor);
            sprites.insert(
                at,
                SpriteDraw {
                    image_id,
                    centre: blast.at,
                    size: FLOWN_BLAST_SIZE,
                    actor,
                    after: None,
                    blend: None,
                },
            );
        }
    }

    /// The sprite draws of `draws`, the actor draws [`Self::frame`] made from `actors` in
    /// order, at `tick`, seen by `camera`, and, with [`Self::with_blasts`] and
    /// [`Self::with_smoke`], the explosions ([`is_blast`]) and smoke puffs ([`is_smoke`]) among
    /// them, drawn cel or not.
    ///
    /// Each sprite's frame comes from its bank word ([`FrameBanks::at`]). Only an `Always` or a
    /// matching `ActorState` gate is evaluated; a sprite under another gate is drawn, since none has
    /// been seen in a stock shape. A frame whose image the scene lacks is not drawn, and a
    /// neighbouring frame whose image it lacks gives no fade ([`SpriteDraw::blend`]).
    fn sprite_draws(
        &self,
        tick: f32,
        camera: &CameraTransform,
        actors: &[ActorTransform],
        draws: &[ActorDraw],
        banks: FrameBanks,
    ) -> (Vec<SpriteDraw>, Vec<FoundBlast>, Vec<FoundPuff>) {
        let drawn = actors
            .iter()
            .filter(|a| self.shapes.contains_key(&a.shape_id));
        let mut out = Vec::new();
        let mut blasts = Vec::new();
        let mut puffs = Vec::new();
        for (index, (actor, draw)) in drawn.zip(draws).enumerate() {
            let Some(shape) = self.shapes.get(&draw.shape_id) else {
                continue;
            };
            let mut after = None;
            for (ordinal, sprite) in (0u16..).zip(&shape.sprites) {
                if draw.shadow_only || !sprite_gate_open(sprite, draw.state_mask) {
                    continue;
                }
                let phase = banks.at(tick, actor.animate()).word(sprite.selector);
                let image_id = sprite
                    .frame(phase)
                    .filter(|id| self.images.contains_key(id));
                let centre = transform_point(&draw.world_matrix, sprite.anchor);
                if self.blasts && is_blast(sprite) {
                    blasts.push(FoundBlast {
                        slot: (actor.actor_id, actor.shape_id),
                        actor: index,
                        ordinal,
                        centre,
                        size: sprite.size,
                        word: phase,
                        image_id,
                        age: None,
                    });
                }
                if self.smoke && is_smoke(sprite) {
                    puffs.push((
                        actor.actor_id,
                        index,
                        SmokePuff {
                            ordinal,
                            centre,
                            size: sprite.size,
                        },
                    ));
                }
                let Some(image_id) = image_id else {
                    continue;
                };
                let blend =
                    cel_blend(sprite, phase).filter(|b| self.images.contains_key(&b.image_id));
                // Every sprite of a slot shares its one entry in the walk.
                let after = after
                    .get_or_insert_with(|| {
                        self.drawn_after(camera, actor.position_meters, actor.shape_id, shape)
                    })
                    .clone();
                out.push(SpriteDraw {
                    image_id,
                    centre,
                    size: sprite.size,
                    actor: index,
                    after,
                    blend,
                });
            }
        }
        (out, blasts, puffs)
    }

    /// The [`BlastDraw`]s of the explosions `found` at `tick` among the frame's actor draws
    /// `draws` and view-facing props `facing`, `moving` whether each draw moved over the tick
    /// before ([`moving_draws`]).
    fn blasts(
        &self,
        tick: f32,
        found: &[FoundBlast],
        (draws, order): (&[ActorDraw], &[u32]),
        facing: &[ActorDraw],
        moving: &[bool],
        ranks: &[u16],
    ) -> Vec<BlastDraw> {
        if found.is_empty() {
            return Vec::new();
        }
        let cache = self.blast_cache.get_or_init(|| self.blast_cache());
        found
            .iter()
            .map(|blast| {
                let site = BlastSite {
                    centre: blast.centre,
                    size: blast.size,
                    own: Some(blast.actor),
                    actors: draws,
                    moving,
                    small_share: BLAST_SMALL_SHARE,
                    toward: None,
                };
                BlastDraw {
                    source: DrawSource::Actor(blast.slot.0),
                    ordinal: blast.ordinal,
                    actor: blast.actor,
                    centre: blast.centre,
                    size: blast.size,
                    word: blast.word,
                    age: blast
                        .age
                        .or_else(|| cache.words.age(blast.slot, tick))
                        .unwrap_or(0.0)
                        .max(BLAST_FIRST_AGE),
                    image_id: blast.image_id,
                    ground_colour: self.ground_colour(blast.centre, ranks),
                    ground: self.ground_round(blast.centre, blast.size),
                    solids: blast_solids(
                        &site,
                        |id| cache.extents.get(&id).copied(),
                        self.world.as_ref().map(|w| (&w.placements, &*cache.bounds)),
                        facing,
                    ),
                    front: painted_solids(order, blast.actor, draws, |id| {
                        cache.extents.get(&id).copied()
                    })
                    .1
                    .into_iter()
                    .filter(|solid| beside(solid, blast.centre, blast.size))
                    .collect(),
                }
            })
            .collect()
    }

    /// The [`SmokeDraw`]s of the smoke `puffs` found among the frame's actor draws, one a slot
    /// in actor order. A column's solids are an explosion's at its foot, its side the column's
    /// ([`smoke_column`]), among the placements and view-facing props `facing`: no actor stops
    /// smoke. Its `earlier` and `later` actors come from the walk's `order` of `draws`, and
    /// what it could cross on the way to them from the film camera's `eye`.
    fn smoke(
        &self,
        puffs: &[FoundPuff],
        (draws, order): (&[ActorDraw], &[u32]),
        facing: &[ActorDraw],
        eye: [f32; 3],
    ) -> Vec<SmokeDraw> {
        if puffs.is_empty() {
            return Vec::new();
        }
        let cache = self.blast_cache.get_or_init(|| self.blast_cache());
        let mut columns: BTreeMap<usize, (u32, Vec<SmokePuff>)> = BTreeMap::new();
        for &(id, actor, puff) in puffs {
            columns
                .entry(actor)
                .or_insert((id, Vec::new()))
                .1
                .push(puff);
        }
        columns
            .into_iter()
            .filter_map(|(actor, (id, puffs))| {
                let SmokeColumn { puffs, foot, size } = smoke_column(puffs)?;
                let site = BlastSite {
                    centre: foot,
                    size,
                    own: None,
                    actors: &[],
                    moving: &[],
                    small_share: 0.0,
                    toward: None,
                };
                let solids = |site: &BlastSite<'_>| {
                    blast_solids(
                        site,
                        |id| cache.extents.get(&id).copied(),
                        self.world.as_ref().map(|w| (&w.placements, &*cache.bounds)),
                        facing,
                    )
                };
                let (mut earlier, later) =
                    painted_solids(order, actor, draws, |id| cache.extents.get(&id).copied());
                earlier.retain(|solid| beside(solid, foot, size));
                let sight = if earlier.is_empty() {
                    Vec::new()
                } else {
                    solids(&BlastSite {
                        toward: Some(eye),
                        ..site
                    })
                };
                Some(SmokeDraw {
                    source: DrawSource::Actor(id),
                    actor,
                    puffs,
                    foot,
                    size,
                    ground: self.ground_round(foot, size),
                    solids: solids(&site),
                    earlier,
                    later,
                    sight,
                })
            })
            .collect()
    }

    /// The [`ImpactDraw`]s of the impacts whose dust is up at `tick`, among the frame's actor
    /// draws `draws` and view-facing props `facing`; `previous` the actors a tick before, as
    /// for [`Self::blasts`]. Empty unless [`Self::with_impacts`].
    fn impact_draws(
        &self,
        tick: f32,
        draws: &[ActorDraw],
        facing: &[ActorDraw],
        previous: Option<&[ActorTransform]>,
        ranks: &[u16],
    ) -> Vec<ImpactDraw> {
        if !self.impacts {
            return Vec::new();
        }
        let live: Vec<Impact> = self.impacts().live(tick).copied().collect();
        if live.is_empty() {
            return Vec::new();
        }
        let cache = self.blast_cache.get_or_init(|| self.blast_cache());
        let moving = moving_draws(draws, previous);
        live.into_iter()
            .map(|impact| {
                let own = draws
                    .iter()
                    .position(|d| d.source == DrawSource::Actor(impact.slot));
                let site = BlastSite {
                    centre: impact.at,
                    size: IMPACT_DUST_SIZE,
                    own,
                    actors: draws,
                    moving: &moving,
                    small_share: 0.0,
                    toward: None,
                };
                let [x, y, z] = impact.at;
                #[expect(clippy::cast_precision_loss, reason = "film ticks are far below 2^24")]
                let age = tick - impact.tick as f32;
                ImpactDraw {
                    source: DrawSource::Actor(impact.slot),
                    impact,
                    age,
                    ground: self.ground_round(impact.at, IMPACT_DUST_SIZE),
                    solids: blast_solids(
                        &site,
                        |id| cache.extents.get(&id).copied(),
                        self.world.as_ref().map(|w| (&w.placements, &*cache.bounds)),
                        facing,
                    ),
                    colour: self.ground_colour([x, y, z], ranks),
                }
            })
            .collect()
    }

    /// The palette index of the ground drawn under `p`: a prop lying on the terrain there (a
    /// field, sand, a road), else of the terrain patches level under it the one the walk paints
    /// last by `ranks` ([`SceneFrame::terrain_ranks`]); `None` off the map or without a world.
    fn ground_colour(&self, p: [f32; 3], ranks: &[u16]) -> Option<u8> {
        let [x, y, z] = p;
        let world = self.world.as_ref()?;
        let plane = world.ground_plane(x, z, y);
        let [nx, ny, nz] = plane.normal;
        let y = if ny.abs() > 1e-4 {
            (plane.offset - nx * x - nz * z) / ny
        } else {
            y
        };
        if let Some(colour) = world.cover_colour(x, z, y) {
            return Some(colour);
        }
        last_painted(&world.ground_colours(x, z, y), ranks)
    }

    /// The ground round `centre` for a blast or column `size` across ([`BlastGround::sampled`]),
    /// level at 0 without a world.
    fn ground_round(&self, centre: [f32; 3], size: f32) -> BlastGround {
        let [_, y, _] = centre;
        self.world.as_ref().map_or_else(
            || BlastGround::level(GroundPlane::LEVEL_ZERO),
            |w| BlastGround::sampled(centre, size, |x, z| w.ground_plane(x, z, y)),
        )
    }

    /// The scene's [`BlastCache`]: the ages of every slot whose shape has an explosion, and the
    /// extent of every shape the scene draws or its world places.
    pub(super) fn blast_cache(&self) -> BlastCache {
        let blasts = |id: u16| {
            self.shapes
                .get(&id)
                .is_some_and(|shape| shape.sprites.iter().any(is_blast))
        };
        // Ordered, not hashed: a blast frame looks up every nearby record's shape.
        let mut extents: BTreeMap<u16, ShapeExtent> = (self.placed_extents.iter())
            .map(|(&id, &extent)| (id, extent))
            .collect();
        #[expect(
            clippy::iter_over_hash_type,
            reason = "filling a map; the order does not matter"
        )]
        for (&id, shape) in &self.shapes {
            if let Some(extent) = shape.extent() {
                extents.insert(id, extent);
            }
        }
        let bounds = self.world.as_ref().map_or_else(Vec::new, |w| {
            placement_bounds(&w.placements, |id| extents.get(&id).copied())
        });
        BlastCache {
            words: BlastWords::new(&self.timeline, blasts),
            extents,
            bounds,
        }
    }

    /// The walk's entry for the actor `index` draws as `shape_id`, or `None` when `cull`
    /// drops it; a shape with no header is never culled.
    fn walk_entry(
        &self,
        cull: &ActorCull,
        index: u32,
        actor: &ActorTransform,
        shape_id: u16,
        shape: &SodModelIr,
    ) -> Option<WalkEntry> {
        let position = actor.position_meters;
        let (queued, extent) = match shape.decode() {
            Some(decode) => {
                let header = decode.header;
                (
                    cull.queue(position, header.bounding_size, header.scale_index)?,
                    SlotEntry::extent_of(header.bounding_size, header.scale_index),
                )
            }
            None => (
                cull.entry_unculled(position),
                self.sprite_extents.get(&shape_id).copied().unwrap_or(1),
            ),
        };
        Some(WalkEntry::new(index, position, extent, queued))
    }

    /// The walk's place for the giant shadow of the actor `index` draws as `shape`, queued at
    /// the point `height` metres up at the actor's `x` and `z` (image `0x19FC`); `None` when
    /// `cull` drops it there or the walk gives it none. [`Self::place_facing`] fills in its
    /// view-facing props.
    fn giant_shadow(
        &self,
        camera: &CameraTransform,
        cull: &ActorCull,
        index: u32,
        actor: &ActorTransform,
        shape: &SodModelIr,
        height: f32,
    ) -> Option<GiantShadow> {
        let [x, _, z] = actor.position_meters;
        let at = [x, height, z];
        if let Some(decode) = shape.decode() {
            let header = decode.header;
            cull.queue(at, header.bounding_size, header.scale_index)?;
        }
        let entry = self.slot_entry(at, actor.shape_id, shape)?;
        let (eye, target) = (dos_axes(camera.eye), dos_axes(camera.target));
        let order = &self.world.as_ref()?.ground_order;
        Some(GiantShadow {
            actor: index as usize,
            after: self.drawn_after(camera, at, actor.shape_id, shape)?,
            facing_after: Vec::new(),
            terrain_after: order.painted_after(eye, target, entry),
        })
    }

    /// Fills in which of `facing`, the frame's view-facing draws, each of `shadows` is walked
    /// before, from the placement each stands for.
    fn place_facing(&self, facing: &[ActorDraw], shadows: &mut [GiantShadow]) {
        let Some(world) = self.world.as_ref().filter(|_| !shadows.is_empty()) else {
            return;
        };
        // Both lists are in walk order, so each prop's record lies past the one before.
        let mut records = (0u32..).zip(&world.placements.records);
        let props: Vec<Option<u32>> = world
            .view_facing
            .iter()
            .map(|prop| {
                let same = |r: &PlacementRecord| {
                    r.drawn
                        && r.shape == prop.shape
                        && r.position.map(f32::to_bits) == prop.position.map(f32::to_bits)
                };
                let mut ahead = records.clone();
                let (index, _) = ahead.find(|(_, r)| same(r))?;
                records = ahead;
                Some(index)
            })
            .collect();
        let swapped = self.active_override().and_then(|o| match o.target {
            OverrideTarget::Placement(record) => u32::try_from(record).ok(),
            _ => None,
        });
        for (index, draw) in (0u32..).zip(facing) {
            let record = match draw.source {
                DrawSource::ViewFacing(prop) => props.get(prop).copied().flatten(),
                _ => swapped,
            };
            let Some(record) = record else { continue };
            for shadow in &mut *shadows {
                if shadow.after.binary_search(&record).is_ok() {
                    shadow.facing_after.push(index);
                }
            }
        }
    }

    /// The pending-list entry of a slot at `position` drawing `shape`; `None` for a shape with no
    /// header and no game extent.
    fn slot_entry(
        &self,
        position: [f32; 3],
        shape_id: u16,
        shape: &SodModelIr,
    ) -> Option<SlotEntry> {
        // An authored open-model sprite shape has no header; it takes the game shape's extent.
        let extent = match shape.decode() {
            Some(record) => {
                SlotEntry::extent_of(record.header.bounding_size, record.header.scale_index)
            }
            None => *self.sprite_extents.get(&shape_id)?,
        };
        Some(SlotEntry {
            position: dos_axes(position),
            extent,
        })
    }

    /// The drawn world placements the scenery walk from `camera` draws after the entry at
    /// `position` of a slot whose own shape is `shape_id`, drawn as `shape`
    /// ([`SpriteDraw::after`]).
    fn drawn_after(
        &self,
        camera: &CameraTransform,
        position: [f32; 3],
        shape_id: u16,
        shape: &SodModelIr,
    ) -> Option<Vec<u32>> {
        let records = &self.world.as_ref()?.placements;
        let entry = self.slot_entry(position, shape_id, shape)?;
        let after = records.slot_order(dos_axes(camera.eye), dos_axes(camera.target), entry)?;
        Some(
            (0u32..)
                .zip(after.iter().zip(&records.records))
                .filter(|&(_, (&after, record))| after && record.drawn)
                .map(|(index, _)| index)
                .collect(),
        )
    }

    /// Film variables 10 and 12 at the `PLAYONE` frame before the one at `tick`
    /// ([`PREVIOUS_FRAME_TICKS`] earlier, clamped to tick 0), or `now` when the timeline has
    /// no record there.
    fn previous_bank(&self, tick: f32, now: BankVariables) -> BankVariables {
        self.timeline
            .sample((tick - PREVIOUS_FRAME_TICKS).max(0.0))
            .map_or(now, |record| record.bank)
    }

    /// Film variables 10 and 12 `bank_span` ticks before `tick` (clamped to tick 0), or
    /// `previous` at span 0 or when the timeline has no record there.
    fn bank_ticks_back(&self, tick: f32, bank_span: u32, previous: BankVariables) -> BankVariables {
        if bank_span == 0 {
            return previous;
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "a span is a few ticks, exact in an f32"
        )]
        let back = bank_span as f32;
        self.timeline
            .sample((tick - back).max(0.0))
            .map_or(previous, |record| record.bank)
    }

    /// `ground_shadow` against this scene's world, at `top` when a collision box set one.
    fn shadow_matrix(
        &self,
        position: [f32; 3],
        top: Option<f32>,
        world_matrix: &[f32; 16],
    ) -> [f32; 16] {
        ground_shadow(self.world.as_ref(), position, top, world_matrix)
    }

    /// What the probe of the collision boxes `shape`'s slot overlaps between `previous` and
    /// `current` leaves in it ([`PlacementRecords::probe`](crate::world::PlacementRecords::probe)).
    fn probe(&self, shape: &SodModelIr, previous: [f32; 3], current: [f32; 3]) -> Probed {
        let (Some(world), Some(decode)) = (self.world.as_ref(), shape.decode()) else {
            return Probed::default();
        };
        world.placements.probe(&ProbeActor {
            previous,
            current,
            extent: f32::from(decode.header.bounding_size) * decode.header.scale_factor,
            has_own_list: !decode.collision.lists.is_empty(),
        })
    }
}

/// Whether each of `draws` moved more than [`BLAST_REST_METRES`] since `previous`, the slots a
/// tick before; a draw that is not a slot's never moved.
fn moving_draws(draws: &[ActorDraw], previous: Option<&[ActorTransform]>) -> Vec<bool> {
    draws
        .iter()
        .map(|draw| {
            let DrawSource::Actor(id) = draw.source else {
                return false;
            };
            previous
                .into_iter()
                .flatten()
                .find(|p| p.actor_id == id)
                .is_some_and(|p| distance(p.position_meters, draw.position) > BLAST_REST_METRES)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::film::tests::code_8_box_scene;
    use super::*;
    use crate::contracts::VisibilityCondition;
    use crate::flm::FilmTimeline;
    use crate::scene::RelitShapes;
    use crate::sod::DecodeMode;
    use crate::world::World;
    use crate::world::{PlacementRecords, UnbakedProps};
    use std::collections::HashMap;

    /// A headerless stand-in sprite shape takes its slot extent from `sprite_extents`; a
    /// headerless shape with no such extent has no slot (#1956).
    #[test]
    fn drawn_after_takes_an_authored_sprite_shape_from_its_game_extent() {
        let mut scene = code_8_box_scene(&[(0, -5.0)]);
        let sprite_id = 42u16;
        scene.sprite_extents.insert(sprite_id, 100);
        let shape = SodModelIr::new("SPRITE");
        assert!(shape.decode().is_none(), "a stand-in shape has no header");
        let camera = CameraTransform {
            eye: [0.0, 10.0, 40.0],
            target: [0.0, 0.0, 0.0],
            ..CameraTransform::default()
        };
        let after = |id| scene.drawn_after(&camera, [-5.0, 6.5, 5.0], id, &shape);
        assert!(after(sprite_id).is_some());
        assert!(after(99).is_none());
    }

    /// The `y` of the one actor's shadow in `scene` at `tick`.
    fn shadow_y(scene: &FilmScene, tick: f32) -> f32 {
        let frame = scene.frame(tick);
        let [drawn] = frame.actors.as_slice() else {
            panic!("one actor draw");
        };
        drawn.shadow_matrix.expect("the actor casts a shadow")[13]
    }

    /// A shadowed actor over a placed object's code-8 collision box casts its shadow at the
    /// box top; one beside the box keeps the ground (`research/playone-exe/actor-shadow.md`
    /// § 3).
    #[test]
    fn a_shadow_over_a_code_8_box_lies_at_its_top() {
        let lift = crate::sod::EPSILON_DISPLACEMENT;
        let over = code_8_box_scene(&[(0, -5.0)]);
        assert!(
            (shadow_y(&over, 0.0) - (6.0 + lift)).abs() < 1e-5,
            "over the box"
        );
        let beside = code_8_box_scene(&[(0, -30.0)]);
        assert!(
            (shadow_y(&beside, 0.0) - lift).abs() < 1e-5,
            "beside the box"
        );
    }

    /// An actor that crosses the whole box between two drawn frames, from beyond its `-x`
    /// face to beyond its `+x` face, overlaps it on the crossing frame: the probe sweeps from
    /// where the actor stood at the previous drawn frame
    /// (`research/playone-exe/film-load.md` section 5).
    #[test]
    fn a_shadow_crossing_a_code_8_box_between_frames_lies_at_its_top() {
        let lift = crate::sod::EPSILON_DISPLACEMENT;
        let scene = code_8_box_scene(&[(0, -30.0), (1, 20.0), (2, 70.0)]);
        assert!(
            (shadow_y(&scene, 0.0) - lift).abs() < 1e-5,
            "before the box"
        );
        let crossing = shadow_y(&scene, 1.0);
        assert!(
            (crossing - (6.0 + lift)).abs() < 1e-5,
            "on the crossing frame: {crossing}"
        );
        assert!((shadow_y(&scene, 2.0) - lift).abs() < 1e-5, "past the box");
    }

    /// A shape of a level square `half` metres either side of its origin, whose header holds
    /// `bounding_size` in metres.
    fn level_square(half: i16, bounding_size: u16) -> SodModelIr {
        use crate::sod::{OP_COLOR, OP_ID, OP_POLYZ, OP_RETURN, OP_VECTORS, decode_sod};
        let mut words = vec![OP_ID, bounding_size, 0, 0, 0, OP_VECTORS, 4, 0];
        let near = half.wrapping_neg();
        for (x, z) in [(near, near), (near, half), (half, half), (half, near)] {
            words.extend([x.cast_unsigned(), 0, z.cast_unsigned()]);
        }
        words.extend([OP_COLOR, 31, OP_POLYZ, 4, 0, 12, 24, 36, OP_RETURN]);
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        decode_sod(&bytes, "SQUARE", None, DecodeMode::Strict).expect("the square decodes")
    }

    /// The giant shadows of one actor 500 m up at `z = 50`, casting a square's shadow `half`
    /// metres either side, seen from 100 m up looking down 45 degrees at a world of `records` at
    /// ground level at the given `z`s. A prop is after the shadow's point when its `z` is less
    /// than the point's `z` less its height. `change` has the last word on the world and the
    /// actor's state mask.
    fn giant_shadows(
        half: i16,
        records: &[f32],
        change: impl FnOnce(&mut World, &mut ActorTransform),
    ) -> SceneFrame {
        let mut scene = code_8_box_scene(&[(0, -5.0)]);
        let mut world = scene.world.take().expect("the scene has a world");
        let template = world.placements.records.remove(0);
        world.placements.records = records
            .iter()
            .map(|&z| PlacementRecord {
                position: [0.0, 0.0, z],
                #[expect(clippy::cast_possible_truncation, reason = "whole test metres")]
                raw: [0, 0, z as i32],
                collision: None,
                ..template
            })
            .collect();
        let mut record = scene.timeline.sample(0.0).expect("a keyframe");
        record.camera.eye = [0.0, 100.0, 0.0];
        record.camera.target = [0.0, 0.0, 100.0];
        record.camera.view_bam = Some([0; 3]);
        record.actors[0].position_meters = [-5.0, 500.0, 50.0];
        change(&mut world, &mut record.actors[0]);
        let slice = crate::flm::SliceKeyframe {
            record,
            tick: 0,
            tick_duration: 1,
        };
        let shapes = HashMap::from([(9, level_square(half, 1_000)), (5, level_square(1, 2))]);
        let timeline = FilmTimeline::new(vec![slice], Vec::new());
        FilmScene::new(timeline, shapes, Some(world)).frame(0.0)
    }

    /// A giant caster's shadow lists the placements walked after its ground point, however high
    /// the actor; a small one's is not listed.
    #[test]
    fn a_giant_shadow_lists_what_the_walk_draws_after_its_ground_point() {
        let frame = giant_shadows(1_000, &[60.0, 47.0, 20.0], |_, _| ());
        let [shadow] = frame.giant_shadows.as_slice() else {
            panic!("one giant shadow, got {:?}", frame.giant_shadows);
        };
        assert_eq!((shadow.actor, shadow.after.as_slice()), (0, &[1, 2][..]));
        assert!(frame.actors[0].shadow_matrix.is_some());
        let small = giant_shadows(700, &[60.0, 47.0, 20.0], |_, _| ());
        assert!(small.actors[0].shadow_matrix.is_some());
        assert_eq!(small.giant_shadows, []);
    }

    /// A camera no slot drives has no walk to place a shadow in.
    #[test]
    fn a_free_camera_has_no_giant_shadows() {
        let mut scene = code_8_box_scene(&[(0, 60.0)]);
        scene.shapes.insert(9, level_square(1_000, 1_000));
        let frame = scene.frame(0.0);
        assert!(frame.actors[0].shadow_matrix.is_some());
        assert_eq!(frame.giant_shadows, []);
    }

    /// The shadow is queued on the box top or the ground plane under the slot, and at height 0
    /// for a slot that does not move (image `0x19FC`).
    #[test]
    fn a_giant_shadows_place_is_that_of_its_height() {
        use crate::flm::{SIF_DRAW, SIF_EXISTS, SIF_MOVES, SIF_SHADOW};
        let after = |change: &dyn Fn(&mut World, &mut ActorTransform)| {
            let frame = giant_shadows(1_000, &[47.0], |world, actor| change(world, actor));
            frame.giant_shadows[0].after.clone()
        };
        // The box's top is 6 m up, so the prop at 47 m is farther than the point.
        let boxed = |world: &mut World| world.placements.records[0].collision = Some(0);
        let still = u16::from(SIF_EXISTS | SIF_DRAW | SIF_SHADOW);
        let moves = still | u16::from(SIF_MOVES);
        assert_eq!(
            after(&|_, actor| actor.state_mask = moves),
            [0],
            "level ground"
        );
        let empty: [u32; 0] = [];
        let over_box = |world: &mut World, actor: &mut ActorTransform| {
            boxed(world);
            actor.state_mask = moves;
        };
        assert_eq!(after(&over_box), empty, "a box top");
        let still_over_box = |world: &mut World, actor: &mut ActorTransform| {
            boxed(world);
            actor.state_mask = still;
        };
        assert_eq!(after(&still_over_box), [0], "a still slot");
        let on_slope = |world: &mut World, actor: &mut ActorTransform| {
            world.terrain = crate::world::TerrainSurface::sloped();
            actor.position_meters[0] = 60.0;
            actor.state_mask = moves;
        };
        assert_eq!(after(&on_slope), empty, "raised ground");
    }

    /// Each view-facing draw follows the shadow its own placement follows, whether or not others
    /// of its shape do.
    #[test]
    fn a_giant_shadow_lists_the_view_facing_draws_after_it() {
        use crate::world::{FacingProp, GateNode};
        let frame = giant_shadows(1_000, &[20.0, 60.0, 30.0, 40.0], |world, _| {
            // The third is too small to draw, so no view-facing prop stands for it.
            world.placements.records[2].drawn = false;
            world.view_facing = [20.0, 60.0, 40.0]
                .map(|z| FacingProp {
                    shape: 5,
                    position: [0.0, 0.0, z],
                    node: GateNode::ROOT,
                    reach: None,
                })
                .to_vec();
        });
        assert_eq!(frame.view_facing.len(), 3);
        assert_eq!(frame.giant_shadows[0].after, [0, 3]);
        assert_eq!(frame.giant_shadows[0].facing_after, [0, 2]);
    }

    /// The `y` of the shadow of an actor in `state_mask` standing over ground 10.6 m up.
    fn shadow_y_on_a_slope(state_mask: u16, flown: bool) -> (f32, Option<f32>) {
        let mut scene = code_8_box_scene(&[(0, 60.0)]);
        let world = scene.world.as_mut().expect("the scene has a world");
        world.terrain = crate::world::TerrainSurface::sloped();
        let mut record = scene.timeline.sample(0.0).expect("a keyframe");
        record.actors[0].state_mask = state_mask;
        record.actors[0].position_meters = [60.0, 30.0, 20.0];
        scene.timeline = FilmTimeline::new(
            vec![crate::flm::SliceKeyframe {
                record,
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        let frame = if flown {
            let now = scene.timeline.sample(0.0).expect("a record").actors[0].clone();
            let flown = FlownActor {
                before: now.clone(),
                now,
                blast: None,
            };
            scene.frame_flown(0.0, &CameraTransform::default(), &flown)
        } else {
            scene.frame(0.0)
        };
        let actor = &frame.actors[0];
        let y = |matrix: [f32; 16]| matrix[13];
        (
            y(actor.shadow_matrix.expect("a shadow")),
            actor.still_shadow_matrix.map(y),
        )
    }

    /// A slot without `SIF_MOVES` is never probed (`0x240A`), so the parity look's shadow lies
    /// level at `y = 0`. A moving slot, a mask carrying no `SIF` flags and a slot the viewer
    /// flies have no such plane, and every slot keeps the ground's for the other looks
    /// (`research/playone-exe/actor-shadow.md` § 3).
    #[test]
    fn a_slot_that_does_not_move_casts_its_shadow_level_at_0() {
        use crate::flm::{SIF_DRAW, SIF_EXISTS, SIF_MOVES, SIF_SHADOW};
        let lift = crate::sod::EPSILON_DISPLACEMENT;
        let still = u16::from(SIF_EXISTS | SIF_DRAW | SIF_SHADOW);
        let on_ground = |y: f32| (y - (10.6 + lift)).abs() < 1e-3;
        let (ground, level) = shadow_y_on_a_slope(still, false);
        assert!(on_ground(ground), "the other looks: {ground}");
        assert!((level.expect("a level plane") - lift).abs() < 1e-5);
        for (mask, flown) in [
            (still | u16::from(SIF_MOVES), false),
            (0, false),
            (1, false),
            (still, true),
        ] {
            let (ground, level) = shadow_y_on_a_slope(mask, flown);
            assert!(on_ground(ground), "mask {mask}: {ground}");
            assert_eq!(level, None, "mask {mask}, flown {flown}");
        }
    }

    /// A view-facing actor drops its own rotation for the camera's heading, while its
    /// shadow keeps the slot's rotation; the world's view-facing props are drawn the same
    /// way, at their own positions.
    #[test]
    fn view_facing_shapes_turn_with_the_camera_heading() {
        use crate::contracts::{ActorTransform, TrajectoryRecord};
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, decode_sod};
        use crate::world::{FacingProp, GateNode, TerrainSurface};

        let words = [
            OP_ID, 100, 0, 0x0100, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24,
        ];
        let bytes: Vec<u8> = words
            .iter()
            .chain(&[OP_RETURN])
            .flat_map(|w| w.to_le_bytes())
            .collect();
        let tree = decode_sod(&bytes, "TREE", None, DecodeMode::Strict).expect("decode tree");
        // A quarter turn about +X, which the facing draw must discard.
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let actor = ActorTransform {
            actor_id: 0,
            model_name: "TREE".to_string(),
            shape_id: 9,
            rotation_quat: [half, 0.0, 0.0, half],
            position_meters: [4.0, 0.0, 0.0],
            state_mask: 0,
            casts_shadow: true,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        let record = TrajectoryRecord {
            tick: 0,
            camera: CameraTransform {
                eye: [0.0, 0.0, 8.0],
                target: [0.0, 0.0, 0.0],
                ..CameraTransform::default()
            },
            actors: vec![actor.clone()],
            audio_cues: Vec::new(),
            palette: PaletteControls {
                sky: 0x002D,
                ..PaletteControls::default()
            },
            bank: BankVariables::default(),
        };
        let timeline = FilmTimeline::new(
            vec![SliceKeyframe {
                record,
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        let world = World {
            face_replays: crate::world::WorldFaceReplays::default(),
            unbaked: UnbakedProps::default(),
            terrain_runs: Vec::new(),
            ground_order: crate::world::GroundOrder::default(),
            ir: SodModelIr::new("WORLD"),
            terrain_patches: 0,
            props_placed: 1,
            bounds: ShapeExtent {
                min: [0.0; 3],
                max: [0.0; 3],
                radius: 0.0,
            },
            scenery_stop: None,
            terrain: TerrainSurface::default(),
            tap_failures: Vec::new(),
            placements: PlacementRecords::default(),
            view_facing: vec![
                FacingProp {
                    shape: 9,
                    position: [-2.0, 1.0, 5.0],
                    node: GateNode::ROOT,
                    reach: None,
                },
                // Behind the stand-in branch of a node at the eye: the near test holds there,
                // so this prop is not drawn.
                FacingProp {
                    shape: 9,
                    position: [7.0, 0.0, 0.0],
                    node: 0,
                    reach: None,
                },
            ],
            gate_nodes: vec![GateNode {
                gate: VisibilityCondition::LodBranch {
                    point: [0.0, 0.0, 8.0],
                    ext: 400,
                    splitdist: 600,
                    near: false,
                },
                parent: GateNode::ROOT,
            }],
            prop_runs: Vec::new(),
        };
        let scene = FilmScene::new(timeline, HashMap::from([(9, tree)]), Some(world));
        let frame = scene.frame(0.0);

        // The camera looks along -Z, so the heading is a half turn about +Y.
        let turned = |x: f32, y: f32, z: f32| {
            [
                -1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, x, y, z, 1.0,
            ]
        };
        let near =
            |a: &[f32; 16], b: &[f32; 16]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6);
        let [drawn] = frame.actors.as_slice() else {
            panic!("one actor draw, got {}", frame.actors.len());
        };
        assert!(near(&drawn.world_matrix, &turned(4.0, 0.0, 0.0)));
        let own = actor.compute_world_matrix();
        let shadow = drawn.shadow_matrix.expect("the actor casts a shadow");
        assert!(near(
            &shadow,
            &scene.shadow_matrix([4.0, 0.0, 0.0], None, &own)
        ));
        let [prop] = frame.view_facing.as_slice() else {
            panic!("one view-facing draw, got {}", frame.view_facing.len());
        };
        assert_eq!(prop.shape_id, 9);
        assert!(near(&prop.world_matrix, &turned(-2.0, 1.0, 5.0)));
        assert_eq!(prop.shadow_matrix, None);
        // A view-facing draw keeps the world light whatever the slot's rotation.
        assert_eq!(drawn.light, ShadeLight::WORLD_0X2D);
        assert_eq!(prop.light, ShadeLight::WORLD_0X2D);
    }

    /// Each actor is lit by its rotation times the world light, at rest too, and its kept
    /// stream decodes under the world light to the scene's shape.
    #[test]
    fn a_rotated_actor_is_lit_by_its_own_rotation() {
        use crate::contracts::{ActorTransform, TrajectoryRecord};
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, decode_sod};

        let words = [
            OP_ID, 100, 0, 0, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN,
        ];
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let shape = decode_sod(&bytes, "BOX", None, DecodeMode::Strict).expect("decode box");
        assert!(!faces_view(&shape));
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let actor = |actor_id, rotation_quat| ActorTransform {
            actor_id,
            model_name: "BOX".to_string(),
            shape_id: 9,
            rotation_quat,
            position_meters: [0.0; 3],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        let pitched = [half, 0.0, 0.0, half];
        let record = TrajectoryRecord {
            tick: 0,
            camera: CameraTransform::default(),
            actors: vec![actor(0, pitched), actor(1, [0.0, 0.0, 0.0, 1.0])],
            audio_cues: Vec::new(),
            palette: PaletteControls {
                sky: 0x002D,
                ..PaletteControls::default()
            },
            bank: BankVariables::default(),
        };
        let timeline = FilmTimeline::new(
            vec![SliceKeyframe {
                record,
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        let streams = HashMap::from([(9, ("BOX".to_string(), bytes))]);
        let scene = FilmScene::new(timeline, HashMap::from([(9, shape.clone())]), None)
            .with_relit_shapes(RelitShapes::new(streams, ShadeLight::WORLD_0X2D));
        let frame = scene.frame(0.0);

        let [turned, level] = frame.actors.as_slice() else {
            panic!("two actor draws, got {}", frame.actors.len());
        };
        assert_eq!(turned.light, ShadeLight::WORLD_0X2D.for_actor(pitched));
        assert_ne!(turned.light, ShadeLight::WORLD_0X2D);
        assert_eq!(level.light, ShadeLight([98, 32764, -18]));
        let relit = scene.relit_shapes();
        assert_eq!(
            relit.decode(9, ShadeLight::WORLD_0X2D, AngleBank::REST),
            Some(shape)
        );
        assert_eq!(
            relit.decode(10, ShadeLight::WORLD_0X2D, AngleBank::REST),
            None
        );
    }

    /// Actors follow the current tick's film variable 13 across keyframes and mid-slice samples,
    /// while `RelitShapes::light()` stays the opening-slice decode light.
    #[test]
    fn actors_follow_variable_13_across_ticks() {
        use crate::contracts::{ActorTransform, TrajectoryRecord};
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, decode_sod};

        let box_words = [
            OP_ID, 100, 0, 0, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN,
        ];
        let box_bytes: Vec<u8> = box_words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let box_shape =
            decode_sod(&box_bytes, "BOX", None, DecodeMode::Strict).expect("decode box");
        assert!(!faces_view(&box_shape));

        let tree_words = [
            OP_ID, 100, 0, 0x0100, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN,
        ];
        let tree_bytes: Vec<u8> = tree_words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let tree_shape =
            decode_sod(&tree_bytes, "TREE", None, DecodeMode::Strict).expect("decode tree");
        assert!(faces_view(&tree_shape));

        let half = std::f32::consts::FRAC_1_SQRT_2;
        let pitched = [half, 0.0, 0.0, half];
        let actors = vec![
            ActorTransform {
                actor_id: 0,
                model_name: "BOX".to_string(),
                shape_id: 9,
                rotation_quat: pitched,
                position_meters: [0.0; 3],
                state_mask: 0,
                casts_shadow: false,
                view: false,
                joint_angles_bam: Vec::new(),
            },
            ActorTransform {
                actor_id: 1,
                model_name: "TREE".to_string(),
                shape_id: 10,
                rotation_quat: [0.0, 0.0, 0.0, 1.0],
                position_meters: [2.0, 0.0, 0.0],
                state_mask: 0,
                casts_shadow: false,
                view: false,
                joint_angles_bam: Vec::new(),
            },
        ];
        let slice = |tick, sky| SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform::default(),
                actors: actors.clone(),
                audio_cues: Vec::new(),
                palette: PaletteControls {
                    sky,
                    ..PaletteControls::default()
                },
                bank: BankVariables::default(),
            },
            tick,
            tick_duration: 10,
        };
        let timeline = FilmTimeline::new(vec![slice(0, 0x002D), slice(10, 13835)], Vec::new());
        let shapes = HashMap::from([(9, box_shape), (10, tree_shape)]);
        let streams = HashMap::from([
            (9, ("BOX".to_string(), box_bytes)),
            (10, ("TREE".to_string(), tree_bytes)),
        ]);
        let scene = FilmScene::new(timeline, shapes, None)
            .with_relit_shapes(RelitShapes::new(streams, ShadeLight::WORLD_0X2D));

        assert_eq!(scene.relit_shapes().light(), ShadeLight::WORLD_0X2D);

        let frame_0 = scene.frame(0.0);
        let [turned_0, facing_0] = frame_0.actors.as_slice() else {
            panic!("two actor draws at tick 0, got {}", frame_0.actors.len());
        };
        assert_eq!(turned_0.light, ShadeLight::world(0x002D).for_actor(pitched));
        assert_eq!(facing_0.light, ShadeLight::WORLD_0X2D);

        let frame_mid = scene.frame(5.0);
        let mid_sky = frame_mid.palette.sky;
        assert!(mid_sky != 0x002D && mid_sky != 13835);
        let [turned_mid, facing_mid] = frame_mid.actors.as_slice() else {
            panic!("two actor draws at tick 5, got {}", frame_mid.actors.len());
        };
        assert_eq!(
            turned_mid.light,
            ShadeLight::world(mid_sky).for_actor(pitched)
        );
        assert_eq!(facing_mid.light, ShadeLight::world(mid_sky));

        let frame_10 = scene.frame(10.0);
        let [turned_10, facing_10] = frame_10.actors.as_slice() else {
            panic!("two actor draws at tick 10, got {}", frame_10.actors.len());
        };
        assert_eq!(turned_10.light, ShadeLight::world(13835).for_actor(pitched));
        assert_eq!(facing_10.light, ShadeLight::world(13835));
        assert_ne!(turned_10.light, turned_0.light);
        assert_ne!(facing_10.light, ShadeLight::WORLD_0X2D);
    }

    /// An actor's draw carries the bank words its shape's `ROT*` read, from film variable 10
    /// at the previous frame, and a shape with no `ROT*` draws at rest.
    #[test]
    fn an_actor_draw_carries_the_bank_words_its_shape_reads() {
        use crate::contracts::{ActorTransform, TrajectoryRecord};
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, OP_ROTZ, decode_sod};

        let shape_of = |words: &[u16]| {
            let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
            decode_sod(&bytes, "PART", None, DecodeMode::Strict).expect("decode")
        };
        let quad = [OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN];
        let plain = shape_of(&[[OP_ID, 100, 0, 0, 0].as_slice(), &quad].concat());
        let turning = shape_of(&[[OP_ID, 100, 0, 0, 0, OP_ROTZ, 0x14].as_slice(), &quad].concat());
        let actor = |actor_id, shape_id| ActorTransform {
            actor_id,
            model_name: String::new(),
            shape_id,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0; 3],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        let slice = |tick: u32, var10: u16| SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform::default(),
                actors: vec![actor(0, 1), actor(1, 2)],
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables { var10, var12: 9 },
            },
            tick,
            tick_duration: 10,
        };
        let timeline = FilmTimeline::new(vec![slice(0, 0x0100), slice(10, 0x0200)], Vec::new());
        let scene = FilmScene::new(timeline, HashMap::from([(1, plain), (2, turning)]), None);
        // Var 10 climbs 25.6 a tick; with no lag word 0x14 takes it at tick 8, 0x0100 + 204.
        let frame = scene.frame(8.0);
        let [still, turned] = frame.actors.as_slice() else {
            panic!("two actor draws, got {}", frame.actors.len());
        };
        assert_eq!(still.bank, AngleBank::REST);
        assert_eq!(turned.bank, AngleBank::new([0, 0, 0xCC00, 0, 0, 0]));
    }

    /// An authored wheel's draw carries how far it has rolled, unless a viewer flies the slot;
    /// a game shape that names the same word reads 0.
    #[test]
    fn a_driving_actor_turns_an_authored_wheel_but_no_game_shape() {
        use crate::contracts::{
            ActorTransform, JointTurn, NodeKind, TrajectoryRecord, VisibilityCondition,
        };
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, OP_ROTX, ROLL_OPERAND, decode_sod};

        let words = [
            OP_ID,
            100,
            0,
            0,
            0,
            OP_ROTX,
            ROLL_OPERAND,
            OP_IPG,
            8,
            100,
            50,
            0,
            OP_POLYZ,
            3,
            0,
            12,
            24,
            OP_RETURN,
        ];
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let game = decode_sod(&bytes, "PART", None, DecodeMode::Strict).expect("decode");
        let mut car = SodModelIr::new("CAR");
        car.vertices = game.vertices.clone();
        let height = car.extent().expect("vertices").min[1] + 1.0;
        car.allocate_node(
            "WHEEL",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::ArticulatedJoint {
                joint_tag: String::new(),
                rest_matrix: [0.0; 16],
                turn: Some(JointTurn {
                    operand: ROLL_OPERAND,
                    pivot: [0.0, height, 0.0],
                    axis: [1.0, 0.0, 0.0],
                    vertex_offset: 0,
                    vertex_count: 1,
                }),
            },
        );
        let actor = |actor_id, shape_id, z| ActorTransform {
            actor_id,
            model_name: String::new(),
            shape_id,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0, 0.0, z],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        let slice = |tick: u32, z: f32| SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform::default(),
                actors: vec![actor(0, 1, z), actor(1, 2, z)],
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables::default(),
            },
            tick,
            tick_duration: 50,
        };
        // A quarter of the unit wheel's circumference in a second.
        let timeline = FilmTimeline::new(
            vec![slice(0, 0.0), slice(50, std::f32::consts::FRAC_PI_2)],
            Vec::new(),
        );
        let scene = FilmScene::new(timeline, HashMap::from([(1, car), (2, game)]), None);
        let frame = scene.frame(50.0);
        let [car, game] = frame.actors.as_slice() else {
            panic!("two actor draws, got {}", frame.actors.len());
        };
        assert_eq!(car.bank, AngleBank::REST.with(ROLL_OPERAND, 0x4000));
        assert_eq!(game.bank, AngleBank::REST);

        let flown = scene.timeline().sample(50.0).expect("a record").actors[0].clone();
        let flown = FlownActor {
            before: flown.clone(),
            now: flown,
            blast: None,
        };
        let frame = scene.frame_flown(50.0, &CameraTransform::default(), &flown);
        assert_eq!(frame.actors[0].bank, AngleBank::REST);
    }

    /// A frame drawn at bank span 1 takes word `0x12` from the change of film variable 10 over
    /// the tick before; at span 0, the default [`FilmScene::frame`] draws, it is 0; a named
    /// [`RotorArm`] replaces it at either span.
    #[test]
    fn a_frame_at_bank_span_one_reads_var_10_one_tick_back_in_word_0x12() {
        use crate::contracts::{ActorTransform, TrajectoryRecord};
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, OP_ROTZ, decode_sod};

        let quad = [OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN];
        let words = [[OP_ID, 100, 0, 0, 0, OP_ROTZ, 0x12].as_slice(), &quad].concat();
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let rotor = decode_sod(&bytes, "ROTOR", None, DecodeMode::Strict).expect("decode");
        let slice = |tick: u32, var10: u16| SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform::default(),
                actors: vec![ActorTransform {
                    actor_id: 0,
                    model_name: String::new(),
                    shape_id: 1,
                    rotation_quat: [0.0, 0.0, 0.0, 1.0],
                    position_meters: [0.0; 3],
                    state_mask: 0,
                    casts_shadow: false,
                    view: false,
                    joint_angles_bam: Vec::new(),
                }],
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables { var10, var12: 0 },
            },
            tick,
            tick_duration: 10,
        };
        let timeline = FilmTimeline::new(vec![slice(0, 0x0100), slice(10, 0x0200)], Vec::new());
        let var10 = |tick: f32| timeline.sample(tick).expect("a record").bank.var10;
        let change = var10(8.0).wrapping_sub(var10(7.0));
        let scene = FilmScene::new(timeline, HashMap::from([(1, rotor)]), None);
        assert_eq!(scene.frame_spanned(8.0, 0, None), scene.frame(8.0));
        assert_eq!(scene.frame(8.0).actors[0].bank.word(0x12), 0);
        let spanned = scene.frame_spanned(8.0, 1, None);
        assert_eq!(spanned.actors[0].bank.word(0x12), change << 8);
        // The spin clock averages var 10's change over the 16 ticks before (one slice, 256).
        assert_eq!(
            scene.frame(10.0).spin,
            SpinClock {
                var10: 0x0200,
                step: 16
            }
        );
        // Word 0x14 keeps the span-0 frame's value.
        assert_eq!(
            spanned.actors[0].bank.word(0x14),
            scene.frame(8.0).actors[0].bank.word(0x14)
        );
        // A named arm replaces word 0x12 at either span and leaves the others.
        for span in [0, 1] {
            for arm in [RotorArm::Solid, RotorArm::Line] {
                let armed = scene.frame_spanned(8.0, span, Some(arm));
                assert_eq!(armed.actors[0].bank.word(0x12), arm.word());
                assert_eq!(
                    armed.actors[0].bank.with(0x12, 0),
                    scene.frame_spanned(8.0, span, None).actors[0]
                        .bank
                        .with(0x12, 0)
                );
            }
        }
    }

    /// A view-facing prop whose shape the scene lacks draws nothing, with or without
    /// [`FilmScene::drawn_only`], and the props with shapes keep their order.
    #[test]
    fn a_view_facing_prop_without_a_shape_is_not_drawn() {
        use crate::contracts::TrajectoryRecord;
        use crate::flm::SliceKeyframe;
        use crate::world::{FacingProp, GateNode, TerrainSurface};

        let timeline = FilmTimeline::new(
            vec![SliceKeyframe {
                record: TrajectoryRecord {
                    tick: 0,
                    camera: CameraTransform::default(),
                    actors: Vec::new(),
                    audio_cues: Vec::new(),
                    palette: PaletteControls::default(),
                    bank: BankVariables::default(),
                },
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        let prop = |shape: u16, x: f32| FacingProp {
            shape,
            position: [x, 0.0, 0.0],
            node: GateNode::ROOT,
            reach: None,
        };
        let world = World {
            face_replays: crate::world::WorldFaceReplays::default(),
            unbaked: UnbakedProps::default(),
            terrain_runs: Vec::new(),
            ground_order: crate::world::GroundOrder::default(),
            ir: SodModelIr::new("WORLD"),
            terrain_patches: 0,
            props_placed: 3,
            bounds: ShapeExtent {
                min: [0.0; 3],
                max: [0.0; 3],
                radius: 0.0,
            },
            scenery_stop: None,
            terrain: TerrainSurface::default(),
            tap_failures: Vec::new(),
            placements: PlacementRecords::default(),
            view_facing: vec![prop(9, 1.0), prop(5, 2.0), prop(9, 3.0)],
            gate_nodes: Vec::new(),
            prop_runs: Vec::new(),
        };
        let scene = FilmScene::new(
            timeline,
            HashMap::from([(9, SodModelIr::new("TREE"))]),
            Some(world),
        );
        let drawn = |scene: &FilmScene| -> Vec<(u16, f32)> {
            scene
                .frame(0.0)
                .view_facing
                .iter()
                .map(|d| (d.shape_id, d.world_matrix[12]))
                .collect()
        };
        let expected = vec![(9, 1.0), (9, 3.0)];
        assert_eq!(drawn(&scene), expected);
        assert_eq!(drawn(&scene.drawn_only()), expected);
    }

    /// Props under a closed branch are dropped whatever their inner branches hold, props under
    /// an open one go through their own distance gate, and the draws keep the props' order.
    #[test]
    fn view_facing_props_follow_the_gate_tree_and_their_own_reach() {
        use crate::contracts::TrajectoryRecord;
        use crate::flm::SliceKeyframe;
        use crate::world::{FacingProp, GateNode, TerrainSurface};

        let camera = CameraTransform::default();
        let timeline = FilmTimeline::new(
            vec![SliceKeyframe {
                record: TrajectoryRecord {
                    tick: 0,
                    camera,
                    actors: Vec::new(),
                    audio_cues: Vec::new(),
                    palette: PaletteControls::default(),
                    bank: BankVariables::default(),
                },
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        // A branch at the eye keeps its subtree, so only its `near` flag decides it.
        let branch = |near, parent| GateNode {
            gate: VisibilityCondition::LodBranch {
                point: camera.eye,
                ext: 400,
                splitdist: 600,
                near,
            },
            parent,
        };
        // Node 0 is closed, 1 holds under it, 2 is open under the root.
        let gate_nodes = vec![
            branch(false, GateNode::ROOT),
            branch(true, 0),
            branch(true, GateNode::ROOT),
        ];
        // Scale index 14 cuts at 256 m at the default lens.
        let reach = |distance: f32| {
            Some(VisibilityCondition::ScaleReach {
                point: [camera.eye[0], camera.eye[1], camera.eye[2] + distance],
                scale_index: 14,
            })
        };
        let prop = |x: f32, node, reach| FacingProp {
            shape: 9,
            position: [x, 0.0, 0.0],
            node,
            reach,
        };
        let world = World {
            face_replays: crate::world::WorldFaceReplays::default(),
            unbaked: UnbakedProps::default(),
            terrain_runs: Vec::new(),
            ground_order: crate::world::GroundOrder::default(),
            ir: SodModelIr::new("WORLD"),
            terrain_patches: 0,
            props_placed: 7,
            bounds: ShapeExtent {
                min: [0.0; 3],
                max: [0.0; 3],
                radius: 0.0,
            },
            scenery_stop: None,
            terrain: TerrainSurface::default(),
            tap_failures: Vec::new(),
            placements: PlacementRecords::default(),
            view_facing: vec![
                prop(1.0, 1, None),
                prop(2.0, 1, reach(0.0)),
                prop(3.0, 0, None),
                prop(4.0, 2, None),
                prop(5.0, 2, reach(300.0)),
                prop(6.0, GateNode::ROOT, reach(300.0)),
                prop(7.0, 2, reach(0.0)),
            ],
            gate_nodes,
            prop_runs: Vec::new(),
        };
        let scene = FilmScene::new(
            timeline,
            HashMap::from([(9, SodModelIr::new("TREE"))]),
            Some(world),
        );
        let drawn: Vec<f32> = scene
            .frame(0.0)
            .view_facing
            .iter()
            .map(|d| d.world_matrix[12])
            .collect();
        assert_eq!(drawn, [4.0, 7.0]);
    }
}
