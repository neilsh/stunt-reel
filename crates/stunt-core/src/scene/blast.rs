//! Explosions as a renderer's particle effects see them (#1719 spike): each `OP_ANIMATE` that
//! sweeps a multi-frame table by the animate word (selector `0x16`,
//! `research/playone-exe/sod-animate.md` § 2), with its age held moving forward, the ground
//! plane under it and the solids round it.
//!
//! Everything here is a pure function of the film tick (`[I4]`): the age is read back and
//! forward through [`crate::flm::FilmTimeline::sample`], never carried between frames.

use crate::contracts::{BoxCode, CollisionRecord, ShapeSprite, SodModelIr};
use crate::world::{GroundPlane, PlacementRecords};

use super::film::{ActorDraw, DrawSource};

/// The bank word a multi-frame explosion's frame follows: the slot's animate word.
pub const BLAST_SELECTOR: u16 = 0x16;

/// How far back and forward [`blast_age`] samples the slot's word, in ticks.
pub const BLAST_AGE_TICKS: u32 = 64;

/// How far from the anchor a solid may reach to count, as a multiple of the sprite's side.
pub const BLAST_SOLID_REACH: f32 = 1.5;

/// An actor whose slot stands within this many metres of the anchor is what blows up: the
/// blast engulfs it rather than pushing out of it.
pub const BLAST_OWN_ACTOR_METRES: f32 = 0.5;

/// One explosion of a [`super::SceneFrame`].
#[derive(Debug, Clone, PartialEq)]
pub struct BlastDraw {
    /// The slot whose shape draws it.
    pub source: DrawSource,
    /// The sprite's index among its shape's [`SodModelIr::sprites`].
    pub ordinal: u16,
    /// Index into [`super::SceneFrame::actors`] of that slot's draw.
    pub actor: usize,
    /// The anchor in world `[I1]` metres (the cel's centre).
    pub centre: [f32; 3],
    /// The cel's side in metres.
    pub size: f32,
    /// The animate word at this tick.
    pub word: u16,
    /// The age, 0 to 1: the word over 65536 while it rises; once it falls, rising on at the
    /// last rising rate, and at least fast enough to reach 1 one tick past the fall's last.
    pub age: f32,
    /// The cel `PLAYONE` draws, when the archive holds it.
    pub image_id: Option<u16>,
    /// The ground plane under the anchor (`World::ground_plane`; `y = 0` without a world).
    pub ground: GroundPlane,
    /// The solids within [`BLAST_SOLID_REACH`] sizes of the anchor, the slot's own actor and
    /// any actor at the anchor left out.
    pub solids: Vec<BlastSolid>,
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
/// the age keeps rising from the peak's at the last rising step's rate, or at the rate that
/// reaches 1 one tick past the fall's last tick, whichever is faster, so the blast never
/// rewinds and has faded when the slot goes.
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
    let step = word(peak.saturating_sub(1)).map_or(0.0, |w| unit(top) - unit(w));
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
    let rate = step.max((1.0 - unit(top)) / span);
    (unit(top) + rate * since).min(1.0)
}

/// The solids round `centre` that a blast `size` across stays out of, within
/// [`BLAST_SOLID_REACH`] sizes.
///
/// They are every leaf box and cube of the placements' collision lists and every other actor's
/// extent box through its matrix; `own`, the slot's own draw, any actor standing within
/// [`BLAST_OWN_ACTOR_METRES`] of `centre`, and view slots are left out.
#[must_use]
pub fn blast_solids<'s>(
    centre: [f32; 3],
    size: f32,
    own: usize,
    actors: &[ActorDraw],
    shape: impl Fn(u16) -> Option<&'s SodModelIr>,
    placements: Option<&PlacementRecords>,
) -> Vec<BlastSolid> {
    let reach = BLAST_SOLID_REACH * size;
    let mut solids = Vec::new();
    if let Some(records) = placements {
        for &index in records.collision_bearing() {
            let Some(record) = records.records.get(index as usize) else {
                continue;
            };
            let (Some(collision), Some(&scale)) = (
                records.collision(record),
                record
                    .collision
                    .and_then(|i| records.collision_scales.get(i as usize)),
            ) else {
                continue;
            };
            let at = record.position;
            for list in &collision.lists {
                for entry in &list.records {
                    let (min, max) = match entry {
                        CollisionRecord::Box(b) if !matches!(b.code, BoxCode::Nested(_)) => {
                            b.bounds(scale)
                        }
                        CollisionRecord::Cube(c) if c.nested.is_none() => {
                            let [cx, cy, cz] = c.centre.map(|v| f32::from(v) * scale);
                            let h = f32::from(c.half_size) * scale;
                            ([-cx - h, -cy - h, cz - h], [-cx + h, -cy + h, cz + h])
                        }
                        _ => continue,
                    };
                    let solid = BlastSolid::aligned(add(min, at), add(max, at));
                    if solid.distance(centre) <= reach {
                        solids.push(solid);
                    }
                }
            }
        }
    }
    for (index, actor) in actors.iter().enumerate() {
        if index == own
            || actor.shadow_only
            || length(sub(actor.position, centre)) < BLAST_OWN_ACTOR_METRES
        {
            continue;
        }
        let Some(extent) = shape(actor.shape_id).and_then(SodModelIr::extent) else {
            continue;
        };
        let solid = BlastSolid::transformed(extent.min, extent.max, &actor.world_matrix);
        if solid.distance(centre) <= reach {
            solids.push(solid);
        }
    }
    solids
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
mod tests {
    use super::*;

    /// CTRY's slot 11 from 851 to 884, as traced (`/mnt/project-files/1719-particle-brainstorm/
    /// CTRY-words.txt`): rising to 47104 at 874, then falling, gone after.
    const CTRY: [u16; 34] = [
        0, 2047, 4095, 6144, 8191, 10239, 12288, 14335, 16383, 18432, 20479, 22527, 24576, 26623,
        28671, 30719, 32767, 34815, 36863, 38911, 40959, 43007, 45055, 47104, 43194, 39284, 35374,
        31464, 27554, 23645, 19735, 15825, 11915, 8005,
    ];

    /// CTRY's word `k` ticks from 868.
    fn ctry(k: i32) -> Option<u16> {
        let index = usize::try_from(k.checked_add(868 - 851)?).ok()?;
        CTRY.get(index).copied()
    }

    #[test]
    fn the_age_is_the_word_while_it_rises() {
        let age = blast_age(ctry);
        assert!((age - 34815.0 / 65536.0).abs() < 1e-6, "{age}");
    }

    #[test]
    fn the_age_rises_on_after_the_word_falls_and_ends_by_the_last_tick() {
        let at = |offset: i32| blast_age(|k| ctry(offset.checked_add(k)?));
        let mut previous = at(874 - 868);
        for tick in 875..=884 {
            let age = at(tick - 868);
            assert!(
                age > previous || age >= 1.0,
                "{tick}: {age} after {previous}"
            );
            previous = age;
        }
        assert!(previous >= 1.0 - 1e-6, "{previous}");
    }

    #[test]
    fn a_point_inside_a_box_is_pushed_out_by_the_nearest_face() {
        let solid = BlastSolid::aligned([0.0, 0.0, 0.0], [10.0, 4.0, 10.0]);
        let p = solid.push_out([5.0, 3.5, 5.0], 1.0);
        assert_eq!(p, [5.0, 5.0, 5.0]);
        assert!(solid.distance(p) >= 1.0 - 1e-6);
        assert_eq!(solid.push_out([20.0, 1.0, 1.0], 1.0), [20.0, 1.0, 1.0]);
    }

    #[test]
    fn a_turned_box_keeps_its_size() {
        // A quarter turn about y, scaled 2.
        let m = [
            0.0, 0.0, -2.0, 0.0, 0.0, 2.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0,
        ];
        let solid = BlastSolid::transformed([-1.0, 0.0, -2.0], [1.0, 1.0, 2.0], &m);
        assert_eq!(solid.half, [2.0, 1.0, 4.0]);
        assert_eq!(solid.centre, [1.0, 1.0, 0.0]);
        assert_eq!(solid.distance([1.0, 1.0, 0.0]), 0.0);
        // Its long local z axis now lies along world x.
        assert_eq!(solid.distance([1.0 + 3.9, 1.0, 0.0]), 0.0);
        assert!(solid.distance([1.0, 1.0, 3.9]) > 0.0);
    }
}
