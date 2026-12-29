//! The modern look's dust and debris: where an actor hits the ground ([`ImpactDraw`]) or
//! an explosion goes off on it ([`BlastDraw`]), a ring of soft ground-coloured discs rolling
//! outward and small chunks thrown on arcs, drawn by the smoke discs' and the spheres' passes.
//!
//! As with the explosions, everything is a pure function of the impact and its age (`[I4]`): each
//! particle's draws come from a hash of the slot, the trigger and its index, its place is
//! closed-form in the age, and the ground and the solids round the impact keep it out
//! ([`Keep`]).

use glam::Vec3;
use stunt_core::scene::{BlastDraw, BlastGround, BlastSolid, IMPACT_LIFE_TICKS, ImpactDraw};

use super::{Draws, Keep, Kind, Sphere, basis, ease, mix, smoothstep, source_key};

/// How many discs a ring of full strength has.
const RING_DISCS: u64 = 16;

/// How many chunks a burst of full strength throws.
const CHUNKS: u64 = 16;

/// `full` scaled by `strength` (0.3 to 1) from half: a weak impact raises fewer.
fn scaled_count(full: u64, strength: f32) -> u64 {
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a handful, clamped"
    )]
    let count = (full as f32 * (0.5 + 0.5 * strength.clamp(0.0, 1.0))).round() as u64;
    count
}

/// How long the dust discs last, in ticks: the chunks last [`IMPACT_LIFE_TICKS`].
const DISC_LIFE_TICKS: f32 = 75.0;

/// Gravity on the chunks, in metres a second squared.
const GRAVITY: f32 = 9.8;

/// The share of a chunk's speed left after its one bounce.
const BOUNCE: f32 = 0.3;

/// A disc's brightness against its ground colour: lighter than the ground.
const DISC_LIGHTEN: f32 = 1.1;

/// A chunk's brightness against its ground colour: darker than the ground.
const CHUNK_DARKEN: f32 = 0.55;

/// The share of a disc's radius kept clear of the ground and the solids: its soft rim may
/// touch them, its core may not.
pub(crate) const DISC_CORE: f32 = 0.5;

/// The least radius drawn, in metres.
const LEAST: f32 = 0.01;

/// `centre` settled `share` of `radius` clear of the ground and the solids ([`Keep::settle`]),
/// and `radius` shrunk so that share of it is clear; `None` once it is under [`LEAST`].
fn fit(keep: Keep<'_>, centre: Vec3, radius: f32, share: f32) -> Option<(Vec3, f32)> {
    let centre = keep.settle(centre, radius * share);
    let radius = radius.min(keep.clearance(centre, radius * share) / share);
    (radius >= LEAST).then_some((centre, radius))
}

/// One source of dust in a frame.
pub(crate) struct Burst<'a> {
    /// The hash every particle of it starts from.
    key: u64,
    /// Where on the ground it starts, in `[I1]` metres.
    at: Vec3,
    /// Its scale in metres: about the ring's radius at its start.
    scale: f32,
    /// Its strength, 0.3 to 1: how many particles it raises ([`scaled_count`]).
    strength: f32,
    /// Its age as a share of its discs' life (0 to 1), and of its chunks'.
    disc_age: f32,
    chunk_age: f32,
    /// The ground's palette index under it.
    colour: Option<u8>,
    ground: &'a BlastGround,
    solids: &'a [BlastSolid],
}

impl<'a> Burst<'a> {
    /// The dust of a ground impact: scaled by its shape's radius and its strength.
    pub(crate) fn of_impact(impact: &'a ImpactDraw) -> Self {
        let i = &impact.impact;
        let strength = i.strength();
        let scale = (0.35 * i.radius).clamp(0.2, 2.0) * strength.sqrt();
        #[expect(clippy::cast_precision_loss, reason = "a small constant")]
        let life = IMPACT_LIFE_TICKS as f32;
        Self {
            key: mix(source_key(impact.source) ^ (u64::from(i.tick) << 32) ^ (5 << 56)),
            at: Vec3::from_array(i.at),
            scale,
            strength,
            disc_age: impact.age / DISC_LIFE_TICKS,
            chunk_age: impact.age / life,
            colour: impact.colour,
            ground: &impact.ground,
            solids: &impact.solids,
        }
    }

    /// The dust of an explosion whose anchor is within a quarter of its cel's side of the ground, over the
    /// explosion's own life; `None` for one higher up.
    pub(crate) fn of_blast(blast: &'a BlastDraw, colour: Option<u8>) -> Option<Self> {
        let plane = blast.ground.anchor;
        let up = Vec3::from_array(plane.normal).normalize_or(Vec3::Y);
        let centre = Vec3::from_array(blast.centre);
        let height = up.dot(centre) - plane.offset;
        if height > 0.25 * blast.size || blast.age <= 0.0 || blast.age >= 1.0 {
            return None;
        }
        Some(Self {
            key: mix(source_key(blast.source) ^ (u64::from(blast.ordinal) << 48) ^ (6 << 56)),
            at: centre - up * height,
            scale: 0.2 * blast.size,
            strength: 1.0,
            disc_age: blast.age,
            chunk_age: blast.age,
            colour,
            ground: &blast.ground,
            solids: &blast.solids,
        })
    }

    fn keep(&self) -> Keep<'a> {
        Keep {
            ground: self.ground,
            solids: self.solids,
        }
    }

    /// Its discs (`Kind::Smoke` spheres the smoke disc pass draws) and chunks (spheres);
    /// nothing outside its life.
    pub(crate) fn particles(&self) -> (Vec<Sphere>, Vec<Sphere>) {
        (self.ring(), self.chunks())
    }

    /// [`RING_DISCS`] discs at full strength born on the ground round the spot, rolling outward and a little up,
    /// swelling and fading.
    fn ring(&self) -> Vec<Sphere> {
        let u = self.disc_age;
        if !(0.0..1.0).contains(&u) {
            return Vec::new();
        }
        let up = Vec3::from_array(self.ground.anchor.normal).normalize_or(Vec3::Y);
        let (a, b) = basis(up);
        let keep = self.keep();
        let s = self.scale;
        let fade = smoothstep(0.0, 0.04, u) * (1.0 - u).powf(1.5);
        let mut out = Vec::new();
        let count = scaled_count(RING_DISCS, self.strength);
        #[expect(clippy::cast_precision_loss, reason = "a handful of discs")]
        let n = count as f32;
        for i in 0..count {
            let mut d = Draws::new(self.key, 1, i);
            #[expect(clippy::cast_precision_loss, reason = "a handful of discs")]
            let turn = (i as f32 + d.range(-0.35, 0.35)) / n;
            let reach = d.range(1.8, 2.8);
            let lift = d.range(0.2, 0.6);
            let girth = d.range(0.5, 0.85);
            let shade = d.range(0.9, 1.1);
            let seed = d.seed();
            let angle = std::f32::consts::TAU * turn;
            let out_dir = a * angle.cos() + b * angle.sin();
            let e = ease(u, 4.0);
            let radius = s * girth * (0.35 + 0.75 * e);
            let centre =
                self.at + out_dir * (s * (0.3 + reach * e)) + up * (radius * 0.6 + s * lift * e);
            if let Some((centre, radius)) = fit(keep, centre, radius, DISC_CORE) {
                out.push(self.disc(centre, radius, fade, shade, seed));
            }
        }
        out
    }

    fn disc(&self, centre: Vec3, radius: f32, opacity: f32, shade: f32, seed: u32) -> Sphere {
        Sphere {
            kind: Kind::Smoke,
            centre,
            radius,
            heat: 0.45 * DISC_LIGHTEN * shade,
            seed,
            colour: self.colour,
            opacity,
        }
    }

    /// [`CHUNKS`] at full strength, small chunks on ballistic arcs every way that bounce once, rest, and shrink
    /// away, half ground-coloured and darkened, half the smoke grey.
    fn chunks(&self) -> Vec<Sphere> {
        let u = self.chunk_age;
        if !(0.0..1.0).contains(&u) {
            return Vec::new();
        }
        #[expect(clippy::cast_precision_loss, reason = "a small constant")]
        let t = u * IMPACT_LIFE_TICKS as f32 / 50.0;
        let up = Vec3::from_array(self.ground.anchor.normal).normalize_or(Vec3::Y);
        let (a, b) = basis(up);
        let keep = self.keep();
        let s = self.scale;
        let speed = s.sqrt();
        let mut out = Vec::new();
        for i in 0..scaled_count(CHUNKS, self.strength) {
            let mut d = Draws::new(self.key, 4, i);
            let angle = std::f32::consts::TAU * d.next();
            let flat = a * angle.cos() + b * angle.sin();
            let vh = speed * d.range(1.5, 4.0);
            let vy = speed * d.range(2.5, 5.5);
            let size = s * d.range(0.05, 0.11);
            let seed = d.seed();
            let grey = i % 2 == 1;
            let first = 2.0 * vy / GRAVITY;
            let second = BOUNCE * first;
            let (along, height) = if t < first {
                (vh * t, vy * t - 0.5 * GRAVITY * t * t)
            } else if t < first + second {
                let k = t - first;
                let vy2 = BOUNCE * vy;
                (vh * first + 0.5 * vh * k, vy2 * k - 0.5 * GRAVITY * k * k)
            } else {
                (vh * first + 0.5 * vh * second, 0.0)
            };
            let shrink = 1.0 - smoothstep(0.75, 1.0, u);
            let radius = size * shrink;
            let centre = self.at + flat * along + up * (height.max(0.0) + radius);
            let Some((centre, radius)) = fit(keep, centre, radius, 1.0) else {
                continue;
            };
            out.push(Sphere {
                kind: Kind::Smoke,
                centre,
                radius,
                heat: if grey { 0.3 } else { 0.45 * CHUNK_DARKEN },
                seed,
                colour: if grey { None } else { self.colour },
                opacity: 1.0,
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use stunt_core::scene::{DrawSource, IMPACT_DUST_SIZE, Impact};
    use stunt_core::world::GroundPlane;

    use super::*;

    fn impact(solids: Vec<BlastSolid>, age: f32) -> ImpactDraw {
        ImpactDraw {
            source: DrawSource::Actor(7),
            impact: Impact {
                slot: 7,
                shape: 1,
                radius: 3.0,
                clearance: 0.0,
                tick: 100,
                at: [10.0, 0.0, -5.0],
                before: [12.0, -10.0, 0.0],
                after: [6.0, 0.0, 0.0],
            },
            age,
            ground: BlastGround::level(GroundPlane::LEVEL_ZERO),
            solids,
            colour: Some(91),
        }
    }

    /// Every disc's core and every chunk is clear of the ground and the solids.
    fn assert_kept_out(draw: &ImpactDraw) {
        let burst = Burst::of_impact(draw);
        let keep = burst.keep();
        let (discs, chunks) = burst.particles();
        for (s, share) in discs
            .iter()
            .map(|s| (s, DISC_CORE))
            .chain(chunks.iter().map(|s| (s, 1.0)))
        {
            let room = keep.clearance(s.centre, s.radius * share);
            assert!(
                room >= s.radius * share - 1e-3,
                "at {}: {s:?} has {room}",
                draw.age
            );
        }
    }

    #[test]
    fn dust_stays_above_the_ground_and_out_of_the_solids() {
        // A wall in the ring's way and a car parked on the spot's edge.
        let solids = vec![
            BlastSolid::aligned([13.0, 0.0, -10.0], [13.5, 5.0, 0.0]),
            BlastSolid::aligned([7.0, 0.0, -8.0], [9.0, 1.5, -6.5]),
        ];
        for age in [0.5, 2.0, 5.0, 10.0, 20.0, 40.0, 70.0, 100.0, 140.0] {
            assert_kept_out(&impact(solids.clone(), age));
        }
    }

    #[test]
    fn nothing_is_drawn_before_or_after_the_dust() {
        #[expect(clippy::cast_precision_loss, reason = "a small constant")]
        let life = IMPACT_LIFE_TICKS as f32;
        for age in [-1.0, life, life + 10.0] {
            let (discs, chunks) = Burst::of_impact(&impact(Vec::new(), age)).particles();
            assert!(discs.is_empty() && chunks.is_empty(), "at {age}");
        }
        let (discs, chunks) = Burst::of_impact(&impact(Vec::new(), 10.0)).particles();
        assert!(!discs.is_empty() && !chunks.is_empty(), "drawn while up");
        assert!(
            discs.iter().all(|d| d.colour == Some(91)),
            "ground-coloured"
        );
    }

    #[test]
    fn dust_stays_above_sloped_ground() {
        // A hillside rising 0.6 m a metre east of the spot, and a valley dipping either way.
        let hill = |x: f32, _: f32| {
            GroundPlane::through(
                [x, 0.6 * (x - 10.0).max(0.0), 0.0],
                [x + 1.0, 0.6 * (x + 1.0 - 10.0).max(0.0), 0.0],
                [x, 0.6 * (x - 10.0).max(0.0), 1.0],
            )
            .unwrap_or(GroundPlane::LEVEL_ZERO)
        };
        let valley = |x: f32, _: f32| {
            let slope = if x < 10.0 { -0.4 } else { 0.4 };
            GroundPlane::through(
                [x, slope * (x - 10.0), 0.0],
                [x + 1.0, slope * (x + 1.0 - 10.0), 0.0],
                [x, slope * (x - 10.0), 1.0],
            )
            .unwrap_or(GroundPlane::LEVEL_ZERO)
        };
        for sample in [hill, valley] {
            for age in [2.0, 10.0, 30.0, 70.0, 120.0] {
                let mut draw = impact(Vec::new(), age);
                draw.ground = BlastGround::sampled(draw.impact.at, IMPACT_DUST_SIZE, sample);
                assert_kept_out(&draw);
            }
        }
    }

    #[test]
    fn a_weak_impact_raises_fewer_particles() {
        let strong = impact(Vec::new(), 10.0);
        let mut weak = strong.clone();
        weak.impact.after = [11.0, -5.5, 0.0];
        let (a, b) = (Burst::of_impact(&strong), Burst::of_impact(&weak));
        assert!(b.strength < a.strength);
        let (count_a, count_b) = (a.particles(), b.particles());
        assert!(count_b.0.len() < count_a.0.len() && count_b.1.len() < count_a.1.len());
    }

    fn blast(height: f32, age: f32) -> BlastDraw {
        BlastDraw {
            source: DrawSource::Actor(3),
            ordinal: 0,
            actor: 0,
            centre: [0.0, height, 0.0],
            size: 8.0,
            word: 0,
            age,
            image_id: None,
            ground: BlastGround::level(GroundPlane::LEVEL_ZERO),
            solids: Vec::new(),
            front: Vec::new(),
            ground_colour: Some(91),
        }
    }

    #[test]
    fn only_an_explosion_near_the_ground_raises_dust_and_only_while_it_burns() {
        let low = blast(1.0, 0.3);
        let burst =
            Burst::of_blast(&low, low.ground_colour).expect("a quarter side up raises dust");
        assert!((burst.at.y).abs() < 1e-5, "born on the ground");
        assert!(!burst.particles().0.is_empty());
        let high = blast(2.5, 0.3);
        assert!(
            Burst::of_blast(&high, None).is_none(),
            "higher than a quarter of its side"
        );
        for age in [0.0, 1.0] {
            assert!(
                Burst::of_blast(&blast(1.0, age), None).is_none(),
                "age {age}"
            );
        }
    }

    #[test]
    fn the_same_impact_gives_the_same_dust() {
        let a = Burst::of_impact(&impact(Vec::new(), 12.5)).particles();
        let b = Burst::of_impact(&impact(Vec::new(), 12.5)).particles();
        assert_eq!(a, b);
    }
}
