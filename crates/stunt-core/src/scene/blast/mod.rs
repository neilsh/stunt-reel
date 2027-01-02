//! Explosions as the modern look's particle effects see them: each `OP_ANIMATE` that sweeps a
//! multi-frame table by the animate word (selector `0x16`, a rule exact for the stock explosion
//! shapes: `research/playone-exe/sod-animate.md` § 2), with its age held moving forward, the
//! ground under it and the solids round it.
//!
//! Everything here is a pure function of the film tick (`[I4]`): the age is read back and
//! forward through the slot's animate word ([`BlastWords`]), never carried between frames.
//! `docs/modern-look-particles.md` describes the rules.

use std::collections::{BTreeMap, BTreeSet};

use crate::contracts::{
    CollisionListId, CollisionRecord, ShapeCollision, ShapeExtent, ShapeSprite,
};
use crate::flm::FilmTimeline;
use crate::world::{GroundPlane, PlacementRecords};

use super::frame::{ActorDraw, DrawSource};

/// The bank word a multi-frame explosion's frame follows: the slot's animate word.
pub const BLAST_SELECTOR: u16 = 0x16;

/// How far back and forward [`blast_age`] reads the slot's word, in ticks.
pub const BLAST_AGE_TICKS: u32 = 64;

/// How far from the anchor a solid may reach to count, as a multiple of the sprite's side.
pub const BLAST_SOLID_REACH: f32 = 1.5;

/// An actor whose slot stands within this many metres of the anchor is what blows up: the
/// blast engulfs it rather than pushing out of it.
pub const BLAST_OWN_ACTOR_METRES: f32 = 0.5;

/// The share of the sprite's side an actor's box at rest is grown by to engulf the anchor.
///
/// Such an actor is what blows up, or lies where it did: the blast engulfs it. The share is
/// no less than the emitter's lift, so the fireball's start is never inside such a box.
pub const BLAST_ENGULF_SHARE: f32 = 0.25;

/// An actor that moved less than this many metres over the tick before is at rest.
pub const BLAST_REST_METRES: f32 = 0.001;

/// The least age an explosion is drawn at, so it shows on its first tick, when the word is 0.
pub const BLAST_FIRST_AGE: f32 = 0.03;

/// An explosion passes through a solid whose longest side is under this share of the cel's.
pub const BLAST_SMALL_SHARE: f32 = 0.25;

/// A level box lower than this many metres is flat.
const FLAT_HEIGHT: f32 = 0.05;

/// The share of the side over the anchor up to which a flat box's top is ground.
const FLAT_REACH: f32 = 0.25;

/// The cells along each side of a blast's ground grid ([`BlastGround`]).
pub const BLAST_GROUND_CELLS: usize = 9;

/// One explosion of a [`super::SceneFrame`].
#[derive(Debug, Clone, PartialEq)]
pub struct BlastDraw {
    /// The slot whose shape draws it, or the flown plane's.
    pub source: DrawSource,
    /// The sprite's index among its shape's [`crate::contracts::shape::SodModelIr::sprites`];
    /// `u16::MAX` for a flown plane's explosion, which no shape holds.
    pub ordinal: u16,
    /// Index into [`super::SceneFrame::actors`] of that slot's draw; `usize::MAX` for a flown
    /// plane whose shape the scene lacks.
    pub actor: usize,
    /// The anchor in world `[I1]` metres (the cel's centre).
    pub centre: [f32; 3],
    /// The cel's side in metres.
    pub size: f32,
    /// The animate word at this tick; 0 for a flown plane's explosion.
    pub word: u16,
    /// The age, 0 to 1 ([`blast_age`]), from the scene's [`BlastWords`], or from the flight
    /// for a flown plane's. A scene raises it to at least [`BLAST_FIRST_AGE`].
    pub age: f32,
    /// The cel `PLAYONE` draws, when the archive holds it; for a flown plane's explosion, the
    /// one nearest its age among those the scene holds.
    pub image_id: Option<u16>,
    /// The ground round the anchor.
    pub ground: BlastGround,
    /// The solids the explosion stays out of ([`blast_solids`]).
    pub solids: Vec<BlastSolid>,
    /// The actors round the explosion that the game paints over it ([`painted_solids`], [`beside`]).
    pub front: Vec<BlastSolid>,
    /// The palette index of the ground drawn under the anchor (`FilmScene`'s
    /// `ground_colour`); `None` off the map or without a world.
    pub ground_colour: Option<u8>,
}

/// The ground round a blast: the plane under the anchor, and the terrain's plane at each cell
/// of a grid [`BLAST_GROUND_CELLS`] on a side, [`BLAST_SOLID_REACH`] sizes either way of it.
#[derive(Debug, Clone, PartialEq)]
pub struct BlastGround {
    /// The plane under the anchor.
    pub anchor: GroundPlane,
    /// The grid's least `x` and `z` corner, in `[I1]` metres.
    pub corner: [f32; 2],
    /// A cell's side in metres.
    pub cell: f32,
    /// Each cell's plane, `z` rows of `x` cells; empty for the anchor's plane everywhere.
    pub planes: Vec<GroundPlane>,
}

impl BlastGround {
    /// `plane` everywhere.
    #[must_use]
    pub fn level(plane: GroundPlane) -> Self {
        Self {
            anchor: plane,
            corner: [0.0; 2],
            cell: 1.0,
            planes: Vec::new(),
        }
    }

    /// The grid round `centre` for a blast `size` across, each cell's plane `sample(x, z)` at
    /// its middle, the anchor's `sample` at `centre`.
    #[must_use]
    pub fn sampled(centre: [f32; 3], size: f32, sample: impl Fn(f32, f32) -> GroundPlane) -> Self {
        let [x, _, z] = centre;
        let span = 2.0 * BLAST_SOLID_REACH * size;
        #[expect(clippy::cast_precision_loss, reason = "a handful of cells")]
        let cell = span / BLAST_GROUND_CELLS as f32;
        let corner = [x - 0.5 * span, z - 0.5 * span];
        let mut planes = Vec::with_capacity(BLAST_GROUND_CELLS * BLAST_GROUND_CELLS);
        for row in 0..BLAST_GROUND_CELLS {
            for column in 0..BLAST_GROUND_CELLS {
                #[expect(clippy::cast_precision_loss, reason = "a handful of cells")]
                let (cx, cz) = (
                    corner[0] + (column as f32 + 0.5) * cell,
                    corner[1] + (row as f32 + 0.5) * cell,
                );
                planes.push(sample(cx, cz));
            }
        }
        Self {
            anchor: sample(x, z),
            corner,
            cell,
            planes,
        }
    }

    /// The planes of the cells a footprint of `radius` round `(x, z)` overlaps (the edge
    /// cells beyond the grid), or the anchor's plane alone without a grid.
    pub fn under(&self, x: f32, z: f32, radius: f32) -> impl Iterator<Item = &GroundPlane> {
        let last = BLAST_GROUND_CELLS.saturating_sub(1);
        let index = |v: f32, corner: f32| {
            let cell = ((v - corner) / self.cell).floor();
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped to the grid first"
            )]
            let cell = cell.clamp(0.0, last as f32) as usize;
            cell
        };
        let r = radius.max(0.0);
        let (x0, x1) = (index(x - r, self.corner[0]), index(x + r, self.corner[0]));
        let (z0, z1) = (index(z - r, self.corner[1]), index(z + r, self.corner[1]));
        let grid = !self.planes.is_empty();
        let cells = (z0..=z1)
            .flat_map(move |row| (x0..=x1).map(move |column| (row, column)))
            .filter(move |_| grid)
            .filter_map(|(row, column)| {
                self.planes.get(
                    row.saturating_mul(BLAST_GROUND_CELLS)
                        .saturating_add(column),
                )
            });
        std::iter::once(&self.anchor)
            .filter(move |_| !grid)
            .chain(cells)
    }

    /// The height of `p` above the ground under a footprint of `radius` round it: the least over
    /// [`Self::under`]'s planes.
    #[must_use]
    pub fn height(&self, p: [f32; 3], radius: f32) -> f32 {
        let [x, _, z] = p;
        self.under(x, z, radius)
            .map(|plane| dot(plane.normal, p) - plane.offset)
            .fold(f32::INFINITY, f32::min)
    }

    /// `p` lifted until it stands at least `radius` above every plane under it, each plane
    /// lifting it along its own normal.
    #[must_use]
    pub fn above(&self, p: [f32; 3], radius: f32) -> [f32; 3] {
        let [x, _, z] = p;
        let mut out = p;
        for plane in self.under(x, z, radius) {
            let height = dot(plane.normal, out) - plane.offset;
            if height < radius {
                out = add(out, plane.normal.map(|n| n * (radius - height)));
            }
        }
        out
    }
}

/// A box a blast's particles stay out of, in world `[I1]` metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlastSolid {
    /// Its centre.
    pub centre: [f32; 3],
    /// Its unit axes.
    pub axes: [[f32; 3]; 3],
    /// Its half-sizes along [`Self::axes`].
    pub half: [f32; 3],
}

impl BlastSolid {
    /// An axis-aligned box from `min` to `max`.
    #[must_use]
    pub fn aligned(min: [f32; 3], max: [f32; 3]) -> Self {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        Self {
            centre: [x0.midpoint(x1), y0.midpoint(y1), z0.midpoint(z1)],
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            half: [x1 - x0, y1 - y0, z1 - z0].map(|d| 0.5 * d.abs()),
        }
    }

    /// The box from `min` to `max` in a model whose column-major model-to-world matrix is
    /// `matrix` (rotation and uniform scale).
    #[must_use]
    pub fn transformed(min: [f32; 3], max: [f32; 3], matrix: &[f32; 16]) -> Self {
        let local = Self::aligned(min, max);
        let [a0, a1, a2, _, b0, b1, b2, _, c0, c1, c2, _, ..] = *matrix;
        let mut axes = [[a0, a1, a2], [b0, b1, b2], [c0, c1, c2]];
        let mut half = local.half;
        for (axis, half) in axes.iter_mut().zip(&mut half) {
            let len = length(*axis);
            if len > 0.0 {
                *axis = axis.map(|v| v / len);
            }
            *half *= len;
        }
        Self {
            centre: transform(matrix, local.centre),
            axes,
            half,
        }
    }

    /// The same box grown by `by` along each axis.
    #[must_use]
    pub fn grown(&self, by: f32) -> Self {
        Self {
            half: self.half.map(|h| h + by),
            ..*self
        }
    }

    /// The distance from `p` to the box, 0 inside it.
    #[must_use]
    pub fn distance(&self, p: [f32; 3]) -> f32 {
        let d = sub(p, self.centre);
        let mut sum = 0.0;
        for (axis, half) in self.axes.iter().zip(self.half) {
            let out = (dot(d, *axis).abs() - half).max(0.0);
            sum += out * out;
        }
        sum.sqrt()
    }

    /// Whether `p` lies in the box, its faces included.
    #[must_use]
    pub fn holds(&self, p: [f32; 3]) -> bool {
        self.distance(p) <= 0.0
    }

    /// `p` moved out of the box grown by `radius` along the axis it is nearest leaving by;
    /// `p` itself when it lies outside.
    #[must_use]
    pub fn push_out(&self, p: [f32; 3], radius: f32) -> [f32; 3] {
        let d = sub(p, self.centre);
        let mut best: Option<(f32, [f32; 3])> = None;
        for (axis, half) in self.axes.iter().zip(self.half) {
            let along = dot(d, *axis);
            let depth = half + radius - along.abs();
            if depth <= 0.0 {
                return p;
            }
            if best.is_none_or(|(b, _)| depth < b) {
                let sign = if along < 0.0 { -1.0 } else { 1.0 };
                best = Some((depth, axis.map(|v| v * depth * sign)));
            }
        }
        best.map_or(p, |(_, step)| add(p, step))
    }

    /// The share, 0 to 1, of the way from `from` to `to` at which the segment first enters the
    /// box grown by `radius` (0 when `from` lies in it); `None` when it never does.
    #[must_use]
    pub fn entry(&self, from: [f32; 3], to: [f32; 3], radius: f32) -> Option<f32> {
        let start = sub(from, self.centre);
        let along = sub(to, from);
        let (mut enter, mut leave) = (0.0f32, 1.0f32);
        for (axis, half) in self.axes.iter().zip(self.half) {
            let half = half + radius;
            let (s, v) = (dot(start, *axis), dot(along, *axis));
            if v.abs() < 1e-12 {
                if s.abs() > half {
                    return None;
                }
                continue;
            }
            let (t0, t1) = ((-half - s) / v, (half - s) / v);
            enter = enter.max(t0.min(t1));
            leave = leave.min(t0.max(t1));
            if enter > leave {
                return None;
            }
        }
        Some(enter)
    }
}

/// Whether `sprite` is an explosion: a table of more than one frame swept by the animate word.
#[must_use]
pub fn is_blast(sprite: &ShapeSprite) -> bool {
    sprite.selector == BLAST_SELECTOR && sprite.frames.len() > 1
}

/// The held age at `tick` of a slot whose animate word at tick `tick + k` is `word(k)`
/// (`None` when the slot is gone then), for `k` within [`BLAST_AGE_TICKS`] either way.
///
/// While the word rises (or the slot is new) the age is the word over 65536. Once it falls,
/// the age keeps rising from the peak's at the rate that reaches 1 one tick past the fall's
/// last tick, so the blast never rewinds and has nearly faded when the slot goes.
#[must_use]
pub fn blast_age(word: impl Fn(i32) -> Option<u16>) -> f32 {
    let unit = |w: u16| f32::from(w) / 65536.0;
    let Some(now) = word(0) else {
        return 0.0;
    };
    let reach = i32::try_from(BLAST_AGE_TICKS).unwrap_or(i32::MAX);
    let rising = |k: i32| match (word(k.saturating_sub(1)), word(k)) {
        (Some(before), Some(at)) => at >= before,
        _ => true,
    };
    if rising(0) {
        return unit(now);
    }
    // The peak: the last tick before this one at which the word rose.
    let Some(peak) = (1..=reach).map(i32::saturating_neg).find(|&k| rising(k)) else {
        return unit(now);
    };
    let Some(top) = word(peak) else {
        return unit(now);
    };
    // The fall's last tick: the word goes on falling until the slot goes or rises again.
    let last = (1..=reach)
        .find(|&k| word(k).is_none() || rising(k))
        .map_or(reach, |k| k.saturating_sub(1));
    #[expect(
        clippy::cast_precision_loss,
        reason = "tick offsets within BLAST_AGE_TICKS"
    )]
    let (since, span) = (
        peak.saturating_neg() as f32,
        last.saturating_sub(peak).saturating_add(1) as f32,
    );
    let rate = (1.0 - unit(top)) / span;
    (unit(top) + rate * since).min(1.0)
}

/// A slot drawing an explosion: its actor id and its shape.
pub type BlastSlot = (u32, u16);

/// Every explosion slot's held age ([`blast_age`]) at each whole tick it is present, built
/// once a scene from the timeline sampled once a tick, so a frame reads its age without
/// sampling.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlastWords {
    /// Each slot's first tick with an age, then its ages from that tick on.
    ages: BTreeMap<BlastSlot, (u32, Vec<Option<f32>>)>,
}

impl BlastWords {
    /// The tracks of every slot of `timeline` whose shape `blasts` says draws an explosion.
    #[must_use]
    pub fn new(timeline: &FilmTimeline, blasts: impl Fn(u16) -> bool) -> Self {
        let slices = timeline.slices();
        let mut slots = BTreeSet::new();
        let mut span: Option<(u32, u32)> = None;
        for (index, slice) in slices.iter().enumerate() {
            let here: Vec<BlastSlot> = (slice.record.actors.iter())
                .filter(|a| blasts(a.shape_id))
                .map(|a| (a.actor_id, a.shape_id))
                .collect();
            if here.is_empty() {
                continue;
            }
            slots.extend(here);
            // The slot can show from the slice before, the frames between interpolated.
            let from = index
                .checked_sub(1)
                .and_then(|i| slices.get(i))
                .map_or(slice.tick, |s| s.tick);
            let to = slices
                .get(index.saturating_add(1))
                .map_or(slice.tick, |s| s.tick);
            span = Some(span.map_or((from, to), |(a, b)| (a.min(from), b.max(to))));
        }
        let Some((from, to)) = span else {
            return Self::default();
        };
        let lo = from.saturating_sub(BLAST_AGE_TICKS);
        let hi = to.saturating_add(BLAST_AGE_TICKS);
        let mut words: BTreeMap<BlastSlot, Vec<Option<u16>>> =
            slots.iter().map(|&slot| (slot, Vec::new())).collect();
        for tick in lo..=hi {
            #[expect(clippy::cast_precision_loss, reason = "film ticks are far below 2^24")]
            let record = timeline.sample(tick as f32);
            for (&(actor, shape), track) in &mut words {
                track.push(record.as_ref().and_then(|r| {
                    r.actors
                        .iter()
                        .find(|a| a.actor_id == actor && a.shape_id == shape)
                        .map(crate::contracts::ActorTransform::animate)
                }));
            }
        }
        let ages = words
            .into_iter()
            .map(|(slot, track)| {
                let at = |i: usize, k: i32| {
                    let j = i64::try_from(i).ok()?.checked_add(i64::from(k))?;
                    track.get(usize::try_from(j).ok()?).copied().flatten()
                };
                let ages = (0..track.len())
                    .map(|i| at(i, 0).map(|_| blast_age(|k| at(i, k))))
                    .collect();
                (slot, (lo, ages))
            })
            .collect();
        Self { ages }
    }

    /// `slot`'s age at `tick`: between whole ticks, the line between theirs (the earlier
    /// one's alone where the later has none); `None` where the slot has no age.
    #[must_use]
    pub fn age(&self, slot: BlastSlot, tick: f32) -> Option<f32> {
        let (first, ages) = self.ages.get(&slot)?;
        #[expect(clippy::cast_precision_loss, reason = "film ticks are far below 2^24")]
        let at = tick - *first as f32;
        if !at.is_finite() || at < 0.0 {
            return None;
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a non-negative film tick"
        )]
        let whole = at.floor() as usize;
        let now = ages.get(whole).copied().flatten()?;
        let next = ages.get(whole.saturating_add(1)).copied().flatten();
        Some(next.map_or(now, |next| now + (next - now) * at.fract()))
    }
}

/// Where a blast stands among the frame's actors, for [`blast_solids`].
#[derive(Debug, Clone, Copy)]
pub struct BlastSite<'a> {
    /// The anchor in world `[I1]` metres.
    pub centre: [f32; 3],
    /// The cel's side in metres.
    pub size: f32,
    /// Index into `actors` of the slot's own draw; `None` when it draws none.
    pub own: Option<usize>,
    /// The frame's actor draws.
    pub actors: &'a [ActorDraw],
    /// Whether each of `actors` moved more than [`BLAST_REST_METRES`] over the tick before.
    pub moving: &'a [bool],
    /// Solids whose longest side is under this share of [`Self::size`] are passed through:
    /// [`BLAST_SMALL_SHARE`] for an explosion, whose dust shares its solids; 0 for smoke and
    /// impact dust.
    pub small_share: f32,
    /// A second point: solids within reach of any of the line from [`Self::centre`] to it
    /// count too. `None` for the anchor alone.
    pub toward: Option<[f32; 3]>,
}

impl BlastSite<'_> {
    /// Whether `actors[index]`, whose extent box is `solid`, is what blows up: the slot's own
    /// draw, an actor within [`BLAST_OWN_ACTOR_METRES`] of the anchor, or an actor at rest whose
    /// box grown by [`BLAST_ENGULF_SHARE`] of the side holds the anchor. A moving actor farther
    /// than that is never what blows up.
    #[must_use]
    pub fn engulfs(&self, index: usize, solid: Option<&BlastSolid>) -> bool {
        let Some(actor) = self.actors.get(index) else {
            return false;
        };
        if self.own == Some(index)
            || length(sub(actor.position, self.centre)) < BLAST_OWN_ACTOR_METRES
        {
            return true;
        }
        let moving = self.moving.get(index).copied().unwrap_or(false);
        !moving && solid.is_some_and(|s| s.grown(BLAST_ENGULF_SHARE * self.size).holds(self.centre))
    }

    /// Whether a ball of `radius` round `p` lies wholly past the reach of the anchor and of
    /// the line to [`Self::toward`].
    fn past(&self, p: [f32; 3], radius: f32) -> bool {
        let reach = BLAST_SOLID_REACH * self.size + radius;
        let to = sub(p, self.centre);
        let line = self.toward.map_or([0.0; 3], |t| sub(t, self.centre));
        let squared = dot(line, line);
        let share = if squared > 0.0 {
            (dot(to, line) / squared).clamp(0.0, 1.0)
        } else {
            0.0
        };
        // Only a distance known to be too great counts, so that one that is not a number is
        // still looked at.
        length(sub(to, line.map(|v| v * share))) > reach
    }

    /// Whether [`blast_solids`] keeps `solid`: within reach, not holding the anchor, not flat
    /// ground, and no smaller than [`Self::small_share`] allows.
    fn stops(&self, solid: &BlastSolid) -> bool {
        let [.., up, _] = solid.axes[1];
        let [_, height, _] = solid.half;
        let [_, y, _] = solid.centre;
        let [_, anchor, _] = self.centre;
        let ground = up.abs() > 0.99
            && 2.0 * height < FLAT_HEIGHT
            && y + height <= FLAT_REACH.mul_add(self.size, anchor);
        let longest = 2.0 * solid.half.into_iter().fold(0.0, f32::max);
        let distance = solid.distance(self.centre);
        let reach = BLAST_SOLID_REACH * self.size;
        distance > 0.0
            && (distance <= reach
                || self
                    .toward
                    .is_some_and(|t| solid.entry(self.centre, t, reach).is_some()))
            && !ground
            && longest >= self.small_share * self.size
    }
}

/// What [`blast_solids`] reads of each placement before the record itself.
///
/// `[x, y, z, bound]` in record order: the bound is how far past a blast's reach the record may
/// stand and still give a solid, `-inf` for a stand-in, which gives none, and `inf` for a
/// shape without an extent.
#[must_use]
pub fn placement_bounds(
    records: &PlacementRecords,
    extent: impl Fn(u16) -> Option<ShapeExtent>,
) -> Vec<[f32; 4]> {
    records
        .records
        .iter()
        .map(|record| {
            let [x, y, z] = record.position;
            // A shape's collision boxes lie about its vertices.
            let bound = if record.stand_in {
                f32::NEG_INFINITY
            } else {
                extent(record.shape).map_or(f32::INFINITY, |e| 2.0f32.mul_add(e.radius, 1.0))
            };
            [x, y, z, bound]
        })
        .collect()
}

/// The solids round `site` that a blast stays out of, within [`BLAST_SOLID_REACH`] sizes.
///
/// In a fixed order: the placements' collision solids ([`collision_solids`]) in record order, then
/// for each placement none of whose lists gives a solid its shape's extent box (`extent`), then
/// each view-facing prop's extent box, then each actor's extent box through its matrix, what
/// blows up ([`BlastSite::engulfs`]) and view slots left out. Left out too: a box that holds the
/// anchor, a level box under 0.05 m tall whose top is no higher than a quarter of the side over
/// the anchor (ground), and one under [`BlastSite::small_share`]. `placements` comes with its
/// [`placement_bounds`] under `extent`.
#[must_use]
pub fn blast_solids(
    site: &BlastSite<'_>,
    extent: impl Fn(u16) -> Option<ShapeExtent>,
    placements: Option<(&PlacementRecords, &[[f32; 4]])>,
    facing: &[ActorDraw],
) -> Vec<BlastSolid> {
    let stops = |solid: &BlastSolid| site.stops(solid);
    let mut solids = Vec::new();
    if let Some((records, bounds)) = placements {
        // Gathered before any is read: the scan over the bounds alone is the cheap part.
        let within: Vec<_> = (records.records.iter().zip(bounds))
            .filter(|&(_, &[x, y, z, bound])| {
                bound != f32::NEG_INFINITY && !site.past([x, y, z], bound)
            })
            .map(|(record, _)| record)
            .collect();
        for record in within {
            let at = record.position;
            let listed = records.collision(record).zip(
                record
                    .collision
                    .and_then(|i| records.collision_scales.get(i as usize)),
            );
            let listed = listed.map_or_else(Vec::new, |(collision, &scale)| {
                collision_solids(collision, scale)
            });
            if !listed.is_empty() {
                solids.extend(
                    (listed.into_iter())
                        .map(|(min, max)| BlastSolid::aligned(add(min, at), add(max, at)))
                        .filter(stops),
                );
                continue;
            }
            let Some(box_) =
                extent(record.shape).map(|e| BlastSolid::aligned(add(e.min, at), add(e.max, at)))
            else {
                continue;
            };
            if stops(&box_) {
                solids.push(box_);
            }
        }
    }
    for prop in facing {
        let Some(e) = extent(prop.shape_id) else {
            continue;
        };
        if out_of_reach(site, &prop.world_matrix, e.radius) {
            continue;
        }
        let box_ = BlastSolid::transformed(e.min, e.max, &prop.world_matrix);
        if stops(&box_) {
            solids.push(box_);
        }
    }
    for (index, actor) in site.actors.iter().enumerate() {
        if actor.shadow_only {
            continue;
        }
        let solid = extent(actor.shape_id)
            .map(|e| BlastSolid::transformed(e.min, e.max, &actor.world_matrix));
        if site.engulfs(index, solid.as_ref()) {
            continue;
        }
        if let Some(solid) = solid.filter(stops) {
            solids.push(solid);
        }
    }
    solids
}

/// The extent boxes of the actors the walk paints before and after `actors[own]` in `order`,
/// in paint order, shadow-only actors left out; both empty when `order` lacks `own`.
///
/// The game draws `own`'s flat cel over the first and under the second.
#[must_use]
pub fn painted_solids(
    order: &[u32],
    own: usize,
    actors: &[ActorDraw],
    extent: impl Fn(u16) -> Option<ShapeExtent>,
) -> (Vec<BlastSolid>, Vec<BlastSolid>) {
    let Some(at) = order.iter().position(|&i| i as usize == own) else {
        return (Vec::new(), Vec::new());
    };
    let boxes = |part: &[u32]| {
        part.iter()
            .filter_map(|&i| actors.get(i as usize).filter(|a| !a.shadow_only))
            .filter_map(|actor| {
                let e = extent(actor.shape_id)?;
                Some(BlastSolid::transformed(e.min, e.max, &actor.world_matrix))
            })
            .collect()
    };
    let (before, after) = order.split_at(at);
    (boxes(before), boxes(after.get(1..).unwrap_or_default()))
}

/// Whether `solid` is near enough a cel at `centre`, `size` across, for the two to share a
/// place: within `size` of it, with no half side of twice `size` or more.
#[must_use]
pub fn beside(solid: &BlastSolid, centre: [f32; 3], size: f32) -> bool {
    solid.half.iter().all(|&h| h < 2.0 * size) && solid.distance(centre) <= size
}

/// Whether a shape of vertex `radius`, placed by `matrix`, lies wholly farther than `reach`
/// from `site`'s anchor: the cheap test before a box is transformed.
fn out_of_reach(site: &BlastSite<'_>, matrix: &[f32; 16], radius: f32) -> bool {
    let [a0, a1, a2, _, b0, b1, b2, _, c0, c1, c2, _, x, y, z, _] = *matrix;
    let scale = length([a0, a1, a2])
        .max(length([b0, b1, b2]))
        .max(length([c0, c1, c2]));
    site.past([x, y, z], radius * scale)
}

/// The solid boxes of a shape's collision lists whose words are `scale` metres a unit.
///
/// Least and greatest corners in the shape's `[I1]` metres: every box and cube of every list, a
/// leaf as it is and one that leads to a nested list only when that list, or one it leads to,
/// holds a plane (whose solid side is not known, so the box bounding it stands for it). A plane
/// in the header's list bounds nothing and is skipped.
#[must_use]
pub fn collision_solids(collision: &ShapeCollision, scale: f32) -> Vec<([f32; 3], [f32; 3])> {
    let mut out = Vec::new();
    for record in collision.records() {
        let leads_to_plane = record
            .nested()
            .is_some_and(|id| reaches_plane(collision, id));
        if record.nested().is_some() && !leads_to_plane {
            continue;
        }
        match record {
            CollisionRecord::Box(b) => out.push(b.bounds(scale)),
            CollisionRecord::Cube(c) => {
                let [cx, cy, cz] = c.centre.map(|v| f32::from(v) * scale);
                let h = f32::from(c.half_size) * scale;
                out.push(([-cx - h, -cy - h, cz - h], [-cx + h, -cy + h, cz + h]));
            }
            CollisionRecord::Plane(_) => {}
        }
    }
    out
}

/// Whether the list `id`, or a list it leads to, holds a plane; each list visited once.
fn reaches_plane(collision: &ShapeCollision, id: CollisionListId) -> bool {
    let mut seen = BTreeSet::new();
    let mut next = vec![id];
    while let Some(id) = next.pop() {
        if !seen.insert(id) {
            continue;
        }
        let Some(list) = collision.list(id) else {
            continue;
        };
        for record in &list.records {
            if matches!(record, CollisionRecord::Plane(_)) {
                return true;
            }
            next.extend(record.nested());
        }
    }
    false
}

fn transform(m: &[f32; 16], [x, y, z]: [f32; 3]) -> [f32; 3] {
    let [a0, a1, a2, _, b0, b1, b2, _, c0, c1, c2, _, d0, d1, d2, _] = *m;
    [
        a0 * x + b0 * y + c0 * z + d0,
        a1 * x + b1 * y + c1 * z + d1,
        a2 * x + b2 * y + c2 * z + d2,
    ]
}

fn add([a, b, c]: [f32; 3], [x, y, z]: [f32; 3]) -> [f32; 3] {
    [a + x, b + y, c + z]
}

fn sub([a, b, c]: [f32; 3], [x, y, z]: [f32; 3]) -> [f32; 3] {
    [a - x, b - y, c - z]
}

fn dot([a, b, c]: [f32; 3], [x, y, z]: [f32; 3]) -> f32 {
    a * x + b * y + c * z
}

fn length(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}

#[cfg(test)]
mod tests;
