//! Ground impacts as the modern look's dust sees them: an actor that hits the ground hard,
//! guessed from its motion alone, since a film records no crash event.
//!
//! A slot hits the ground at a whole tick when the lowest corner of its shape's extent box is
//! within [`IMPACT_NEAR_METRES`] of the terrain under its origin, it fell at [`IMPACT_FALL_MPS`] or more over the tick before, its fall
//! is at least halved over the tick after, and its velocity changes by [`IMPACT_CHANGE_MPS`] or
//! more across the tick; a slot faster than [`IMPACT_JUMP_MPS`] either side jumped (a cut or a
//! reused slot) rather than moved. A slot that draws another shape than the tick before did not
//! hit unless it also fell [`IMPACT_SWAP_FALL_METRES`]. Everything is a pure
//! function of the timeline sampled once a whole tick (`[I4]`), the shapes' extents and the
//! ground: the part without the ground is built once a scene, the rest once a world.

use std::collections::{BTreeMap, HashMap};

use crate::contracts::ActorTransform;
use crate::flm::{FilmTimeline, TIMELINE_HZ};

/// The most an impacting slot's lowest corner stands above the ground, in metres.
pub const IMPACT_NEAR_METRES: f32 = 1.5;

/// The least downward speed over the tick before an impact, in metres a second.
pub const IMPACT_FALL_MPS: f32 = 3.0;

/// The least change of velocity across an impact's tick, in metres a second.
pub const IMPACT_CHANGE_MPS: f32 = 4.0;

/// A slot faster than this, in metres a second, over the tick before or after jumped.
pub const IMPACT_JUMP_MPS: f32 = 120.0;

/// A slot's impacts closer than this many ticks after its last are one impact.
pub const IMPACT_REST_TICKS: u32 = 50;

/// How long an impact's dust lasts, in ticks.
pub const IMPACT_LIFE_TICKS: u32 = 150;

/// The least fall over the tick before, in metres, at which a slot that draws another shape in
/// that tick (an aircraft swapped for its wreck) can still be an impact.
pub const IMPACT_SWAP_FALL_METRES: f32 = 0.5;

/// One ground impact.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Impact {
    /// The slot's actor id.
    pub slot: u32,
    /// The slot's shape at the impact.
    pub shape: u16,
    /// That shape's radius in metres ([`crate::contracts::ShapeExtent::radius`]).
    pub radius: f32,
    /// How far its lowest corner stands above the ground at the impact, in metres.
    pub clearance: f32,
    /// The whole tick it hits.
    pub tick: u32,
    /// Where on the ground it hits, in `[I1]` metres: the origin dropped onto the terrain.
    pub at: [f32; 3],
    /// Its velocity over the tick before, in metres a second.
    pub before: [f32; 3],
    /// Its velocity over the tick after, in metres a second.
    pub after: [f32; 3],
}

impl Impact {
    /// How much its velocity changes across the tick, in metres a second.
    #[must_use]
    pub fn change(&self) -> f32 {
        length(sub(self.after, self.before))
    }

    /// Its strength, 0.3 to 1: the velocity change over 15 m/s.
    #[must_use]
    pub fn strength(&self) -> f32 {
        (self.change() / 15.0).clamp(0.3, 1.0)
    }
}

/// A scene's ground impacts, in tick order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Impacts {
    list: Vec<Impact>,
}

impl Impacts {
    /// The impacts of `timeline`, `ground(p)` the terrain's height under `p` nearest its height
    /// (`None` where nothing hits), `body(actor)` the height of the actor's lowest corner and
    /// its shape's radius (`None` for a shape without geometry, which never hits).
    #[must_use]
    pub fn new(
        timeline: &FilmTimeline,
        ground: impl Fn([f32; 3]) -> Option<f32>,
        body: impl Fn(&ActorTransform) -> Option<(f32, f32)>,
    ) -> Self {
        ImpactMotions::new(timeline, body).over(ground)
    }

    /// Every impact, in tick order.
    #[must_use]
    pub fn all(&self) -> &[Impact] {
        &self.list
    }

    /// The impacts whose dust is up at `tick`: hit at or before it, within
    /// [`IMPACT_LIFE_TICKS`].
    pub fn live(&self, tick: f32) -> impl Iterator<Item = &Impact> {
        self.list.iter().filter(move |i| {
            #[expect(clippy::cast_precision_loss, reason = "film ticks are far below 2^24")]
            let age = tick - i.tick as f32;
            #[expect(clippy::cast_precision_loss, reason = "a small constant")]
            let life = IMPACT_LIFE_TICKS as f32;
            (0.0..life).contains(&age)
        })
    }
}

/// The motions of a timeline that are impacts wherever ground lies near under them: the part of
/// [`Impacts::new`] no terrain enters, so it outlives a world swap.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct ImpactMotions {
    /// In tick then slot order.
    list: Vec<Motion>,
}

/// One such motion: an [`Impact`] before the ground under `p` is known.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Motion {
    slot: u32,
    shape: u16,
    radius: f32,
    /// The height of the shape's lowest corner.
    lowest: f32,
    tick: u32,
    /// The slot's origin at `tick`.
    p: [f32; 3],
    before: [f32; 3],
    after: [f32; 3],
}

impl ImpactMotions {
    /// The motions of `timeline`, `body` as in [`Impacts::new`].
    pub(super) fn new(
        timeline: &FilmTimeline,
        body: impl Fn(&ActorTransform) -> Option<(f32, f32)>,
    ) -> Self {
        type Slots = HashMap<u32, ([f32; 3], u16, Option<(f32, f32)>)>;
        let slots_at = |tick: u32| -> Slots {
            #[expect(clippy::cast_precision_loss, reason = "film ticks are far below 2^24")]
            let record = timeline.sample(tick as f32);
            record.map_or_default(|r| {
                (r.actors.iter())
                    .filter(|a| !a.view && a.shape_id != 0)
                    .map(|a| (a.actor_id, (a.position_meters, a.shape_id, body(a))))
                    .collect()
            })
        };
        let total = timeline.total_ticks();
        let mut list = Vec::new();
        if total < 2 {
            return Self { list };
        }
        let mut window = [slots_at(0), slots_at(1), Slots::new()];
        for tick in 1..total {
            window[2] = slots_at(tick.saturating_add(1));
            let [before, now, after] = &window;
            let mut found: Vec<Motion> = now
                .iter()
                .filter_map(|(&slot, &(p, shape, body))| {
                    let (a, was, _) = before.get(&slot)?;
                    let (c, ..) = after.get(&slot)?;
                    let (lowest, radius) = body.filter(|&(_, r)| r > 0.0)?;
                    let v0 = scale(sub(p, *a), TIMELINE_HZ);
                    let v1 = scale(sub(*c, p), TIMELINE_HZ);
                    let swapped = *was != shape && a[1] - p[1] < IMPACT_SWAP_FALL_METRES;
                    let moved = !swapped
                        && -v0[1] >= IMPACT_FALL_MPS
                        && -v1[1] <= -0.5 * v0[1]
                        && length(sub(v1, v0)) >= IMPACT_CHANGE_MPS
                        && length(v0) <= IMPACT_JUMP_MPS
                        && length(v1) <= IMPACT_JUMP_MPS;
                    moved.then_some(Motion {
                        slot,
                        shape,
                        radius,
                        lowest,
                        tick,
                        p,
                        before: v0,
                        after: v1,
                    })
                })
                .collect();
            found.sort_by_key(|m| m.slot);
            list.append(&mut found);
            window.rotate_left(1);
        }
        Self { list }
    }

    /// The impacts of these motions over `ground`, as in [`Impacts::new`].
    pub(super) fn over(&self, ground: impl Fn([f32; 3]) -> Option<f32>) -> Impacts {
        let mut list = Vec::new();
        let mut last: BTreeMap<u32, u32> = BTreeMap::new();
        for m in &self.list {
            let Some(height) = ground(m.p) else {
                continue;
            };
            let clearance = m.lowest - height;
            if clearance > IMPACT_NEAR_METRES {
                continue;
            }
            let rested = last
                .get(&m.slot)
                .is_none_or(|&t| m.tick.saturating_sub(t) >= IMPACT_REST_TICKS);
            last.insert(m.slot, m.tick);
            if rested {
                list.push(Impact {
                    slot: m.slot,
                    shape: m.shape,
                    radius: m.radius,
                    clearance,
                    tick: m.tick,
                    at: [m.p[0], height, m.p[2]],
                    before: m.before,
                    after: m.after,
                });
            }
        }
        Impacts { list }
    }
}

/// The colour of the patch among `patches` (each its area and palette index) that the walk
/// paints last by `ranks`, one rank an area ([`super::SceneFrame::terrain_ranks`]); the first
/// of those ranked alike, and `None` without a patch.
pub(super) fn last_painted(patches: &[(u16, u8)], ranks: &[u16]) -> Option<u8> {
    patches
        .iter()
        .rev()
        .max_by_key(|(area, _)| ranks.get(usize::from(*area)).copied().unwrap_or(0))
        .map(|&(_, colour)| colour)
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn length(a: [f32; 3]) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn scale(a: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// The span a ground impact's dust reaches, in metres, as an explosion's cel side: its ground
/// grid and solids are gathered this far round it ([`super::BlastGround::sampled`]).
pub const IMPACT_DUST_SIZE: f32 = 6.0;

/// One ground impact whose dust is up in a [`super::SceneFrame`].
#[derive(Debug, Clone, PartialEq)]
pub struct ImpactDraw {
    /// The slot that hit.
    pub source: super::DrawSource,
    /// The impact.
    pub impact: Impact,
    /// Ticks since it hit, from 0 up to but not including [`IMPACT_LIFE_TICKS`].
    pub age: f32,
    /// The ground round it.
    pub ground: super::BlastGround,
    /// The solids the dust stays out of ([`super::blast_solids`]).
    pub solids: Vec<super::BlastSolid>,
    /// The palette index of the ground drawn under it (`FilmScene`'s `ground_colour`); `None`
    /// off the map or without a world.
    pub colour: Option<u8>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{BankVariables, CameraTransform, PaletteControls, TrajectoryRecord};
    use crate::flm::SliceKeyframe;

    /// A film one slice a tick over `ticks`, slot 7 drawing shape 1 where `at(tick)` puts it.
    fn film(ticks: std::ops::RangeInclusive<u32>, at: impl Fn(u32) -> [f32; 3]) -> FilmTimeline {
        let slices = ticks
            .map(|tick| SliceKeyframe {
                record: TrajectoryRecord {
                    tick,
                    camera: CameraTransform::default(),
                    actors: vec![ActorTransform {
                        actor_id: 7,
                        model_name: String::new(),
                        shape_id: 1,
                        rotation_quat: [0.0, 0.0, 0.0, 1.0],
                        position_meters: at(tick),
                        state_mask: 0,
                        casts_shadow: false,
                        view: false,
                        joint_angles_bam: Vec::new(),
                    }],
                    audio_cues: Vec::new(),
                    palette: PaletteControls::default(),
                    bank: BankVariables::default(),
                },
                tick,
                tick_duration: 1,
            })
            .collect();
        FilmTimeline::new(slices, Vec::new())
    }

    /// The impacts over level ground at 0 of a body whose lowest point is its origin.
    fn impacts(timeline: &FilmTimeline) -> Impacts {
        Impacts::new(
            timeline,
            |_| Some(0.0),
            |a| Some((a.position_meters[1], 1.0)),
        )
    }

    #[test]
    fn a_short_fall_as_the_shape_changes_is_no_impact() {
        // 0.3 m a tick (15 m/s) onto the ground at tick 50, drawing `after` from then on.
        let landing = |step: f32, after: u16| {
            #[expect(clippy::cast_precision_loss, reason = "small ticks")]
            let at = |t: u32| [0.0, step * 50u32.saturating_sub(t) as f32, 0.0];
            let mut slices = film(0..=100, at).slices().to_vec();
            for slice in &mut slices[50..] {
                slice.record.actors[0].shape_id = after;
            }
            impacts(&FilmTimeline::new(slices, Vec::new())).all().len()
        };
        assert_eq!(landing(0.3, 1), 1, "its shape kept");
        assert_eq!(landing(0.3, 2), 0, "swapped as it landed");
        assert_eq!(landing(0.6, 2), 1, "swapped, but it fell hard");
    }

    /// Falls from 20 m at 0.2 m a tick (10 m/s) and stops on the ground at tick 100.
    fn drop(tick: u32) -> [f32; 3] {
        #[expect(clippy::cast_precision_loss, reason = "small ticks")]
        let y = (20.0 - 0.2 * tick as f32).max(0.0);
        [5.0, y, -3.0]
    }

    #[test]
    fn a_drop_onto_level_ground_hits_once_where_it_lands() {
        let found = impacts(&film(0..=200, drop));
        let [hit] = found.all() else {
            panic!("one impact, got {:?}", found.all());
        };
        assert_eq!((hit.slot, hit.tick), (7, 100));
        assert_eq!(hit.at, [5.0, 0.0, -3.0]);
        assert!((hit.change() - 10.0).abs() < 0.01, "{}", hit.change());
        assert_eq!(
            found,
            impacts(&film(0..=200, drop)),
            "the same film, the same impacts"
        );
    }

    #[test]
    fn driving_level_or_landing_gently_hits_nothing() {
        #[expect(clippy::cast_precision_loss, reason = "small ticks")]
        let drive = |t: u32| [0.4 * t as f32, 0.0, 0.0];
        assert!(impacts(&film(0..=200, drive)).all().is_empty());
        // A plane sinking at 1.5 m/s onto a runway at 60 m/s.
        #[expect(clippy::cast_precision_loss, reason = "small ticks")]
        let land = |t: u32| [1.2 * t as f32, (3.0 - 0.03 * t as f32).max(0.0), 0.0];
        assert!(impacts(&film(0..=200, land)).all().is_empty());
    }

    #[test]
    fn a_jump_or_a_drop_high_above_the_ground_hits_nothing() {
        // A slot moved 500 m in a tick (a cut), then still.
        let cut = |t: u32| {
            if t < 50 {
                [0.0, 30.0, 0.0]
            } else {
                [0.0, 0.0, 500.0]
            }
        };
        assert!(impacts(&film(0..=100, cut)).all().is_empty());
        // The same drop stopping 10 m up (on a roof the terrain does not know).
        let roof = |t: u32| {
            let [x, y, z] = drop(t);
            [x, y.max(10.0), z]
        };
        assert!(impacts(&film(0..=200, roof)).all().is_empty());
    }

    #[test]
    fn motions_read_once_give_each_ground_its_own_impacts() {
        let motions =
            ImpactMotions::new(&film(0..=200, drop), |a| Some((a.position_meters[1], 1.0)));
        assert_eq!(
            motions.over(|_| Some(0.0)),
            impacts(&film(0..=200, drop)),
            "level ground at 0"
        );
        assert!(motions.over(|_| Some(-10.0)).all().is_empty(), "far below");
        assert!(motions.over(|_| None).all().is_empty(), "off the map");
    }

    #[test]
    fn the_patch_painted_last_gives_the_colour() {
        let patches = [(0, 195), (3, 91)];
        assert_eq!(last_painted(&patches, &[5, 0, 0, 9]), Some(91));
        assert_eq!(last_painted(&patches, &[9, 0, 0, 5]), Some(195));
        assert_eq!(
            last_painted(&patches, &[]),
            Some(195),
            "unranked: the first"
        );
        assert_eq!(last_painted(&[], &[1]), None);
    }

    #[test]
    fn dust_is_up_for_its_life_from_the_tick_it_hits() {
        let found = impacts(&film(0..=400, drop));
        assert_eq!(found.live(99.5).count(), 0);
        assert_eq!(found.live(100.0).count(), 1);
        #[expect(clippy::cast_precision_loss, reason = "a small constant")]
        let end = 100.0 + IMPACT_LIFE_TICKS as f32;
        assert_eq!(found.live(end - 0.5).count(), 1);
        assert_eq!(found.live(end).count(), 0);
    }
}
