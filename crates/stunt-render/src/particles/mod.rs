//! The modern look's particle explosions and smoke: each explosion of a frame ([`BlastDraw`]) as
//! lit, noise-textured 3D spheres of fire and smoke and additive spark streaks, drawn in true
//! depth (`vs_modern_particle` in `mode13h.wgsl`), in place of its cels ([`Explosions`]); and each
//! smoke column ([`SmokeDraw`]) as a steady stream of smoke spheres in place of its cels
//! ([`Smoke`]).
//!
//! Everything is a pure function of the explosion's entry, or the column's and the tick, so a
//! tick renders the same alone or inside a span (`[I4]`): each particle's draws come from a hash
//! of its slot, its sprite's ordinal (a column's slot alone) and its index, and its place is
//! closed-form in the age. The particles start from the
//! anchor lifted off the ground, fly upward from it (downward too from an anchor in the air),
//! and never end inside a
//! solid round the anchor ([`BlastSolid`]) or under the ground ([`stunt_core::scene::BlastGround`]):
//! each sphere stops where its path first meets a solid, is pushed out of the solids and held
//! above the ground, and is then shrunk to its clearance or dropped; a spark ends where its path
//! first meets either. An explosion's sphere then moved behind an actor ([`behind`]) is not
//! settled again. Viewer-only, like the rest of the modern look: never scored or stored
//! (`docs/SPEC.md` `[I3]`).

use std::marker::PhantomData;

use glam::Vec3;
use stunt_core::island_palette::IslandPalette;
use stunt_core::scene::{
    BlastDraw, BlastGround, BlastSolid, DrawSource, SMOKE_CELS, SceneFrame, SmokeDraw, SpriteDraw,
};

use crate::camera::MODERN_NEAR_CLIP;
use crate::pipeline::ParticlePipelines;
use crate::renderer::{Explosions, Smoke, Sparks};

mod dust;
use crate::sprite_light::{
    RankedLight, SPRITE_LIGHT_GAIN, SPRITE_LIGHT_REACH, SpriteLights, pack_lights,
};

impl Explosions {
    /// Whether the spheres use the faceted mesh.
    fn faceted(self) -> bool {
        matches!(self, Self::Faceted | Self::TexturedFacets)
    }

    /// The sphere mesh: 80 faces faceted, else 320 smooth (also for [`Self::Cels`], whose
    /// mesh only a smoke column's spheres take).
    fn mesh(self) -> Vec<SphereVertex> {
        if self.faceted() {
            icosphere(1, true)
        } else {
            icosphere(2, false)
        }
    }
}

/// How many fire spheres, smoke spheres and sparks an explosion has.
const FIRE: u64 = 60;
const SMOKE: u64 = 30;
const SPARKS: u64 = 24;

/// The explosion's reach, as a share of its cel's side: the fire's spread is about this far.
const REACH: f32 = 0.45;

/// The share of #1733's full light a full fireball gives, chosen by eye: at full strength
/// the light washed the ground out to the explosion's whole reach.
const LIGHT_SHARE: f32 = 0.15;

/// The emitter's least height over the ground plane, as a share of the cel's side, for smoke
/// columns.
const LIFT: f32 = 0.25;

/// An explosion emitter's least height over the ground plane, as a share of the cel's side.
///
/// Kept at or below [`stunt_core::scene::BLAST_ENGULF_SHARE`] so the lifted emitter stays outside
/// any non-engulfed actor at rest, while keeping late-age ground blasts rooted to the ground.
const BLAST_LIFT: f32 = 0.08;

/// What a sphere is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Fire,
    Smoke,
}

/// One sphere, in world `[I1]` metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sphere {
    pub(crate) kind: Kind,
    pub(crate) centre: Vec3,
    pub(crate) radius: f32,
    /// Fire: its heat, 1 white-hot to 0 soot. Smoke: its grey's brightness, about 0.45.
    pub(crate) heat: f32,
    /// Its noise texture's seed.
    pub(crate) seed: u32,
    /// Smoke: its palette index, the smoke grey's when `None`.
    pub(crate) colour: Option<u8>,
    /// A disc's opacity scale, 1 for a sphere.
    pub(crate) opacity: f32,
}

/// One spark streak, in world `[I1]` metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spark {
    pub(crate) from: Vec3,
    pub(crate) to: Vec3,
    pub(crate) width: f32,
    pub(crate) alpha: f32,
}

/// One explosion's particles.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Particles {
    pub(crate) spheres: Vec<Sphere>,
    pub(crate) sparks: Vec<Spark>,
}

/// `splitmix64`'s finaliser.
fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A particle's stream of draws in `0..1`.
struct Draws(u64);

impl Draws {
    /// The draws of particle `index` of layer `layer` of the explosion keyed `key`.
    fn new(key: u64, layer: u64, index: u64) -> Self {
        Self(mix(
            key ^ mix(layer.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ mix(index))
        ))
    }

    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        #[expect(clippy::cast_precision_loss, reason = "24 bits of a draw")]
        let unit = (mix(self.0) >> 40) as f32 / (1u64 << 24) as f32;
        unit
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }

    fn seed(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        u32::try_from(mix(self.0) >> 32).unwrap_or(0)
    }
}

/// The key every particle of `blast` hashes: its slot and its sprite's ordinal.
fn key(blast: &BlastDraw) -> u64 {
    mix(source_key(blast.source) ^ (u64::from(blast.ordinal) << 48))
}

/// A slot's part of a particle's key.
fn source_key(source: DrawSource) -> u64 {
    match source {
        DrawSource::Actor(id) => u64::from(id),
        DrawSource::ViewFacing(index) => (1 << 40) | index as u64,
        DrawSource::Origin => 2 << 40,
    }
}

/// `(1 - e^(-k t)) / (1 - e^(-k))`: 0 at 0 and 1 at 1, fast then slowing, as under drag.
fn ease(t: f32, k: f32) -> f32 {
    (1.0 - (-k * t).exp()) / (1.0 - (-k).exp())
}

/// Two unit vectors at right angles to `n` and each other.
fn basis(n: Vec3) -> (Vec3, Vec3) {
    let helper = if n.x.abs() < 0.9 { Vec3::X } else { Vec3::Z };
    let t1 = n.cross(helper).normalize();
    (t1, n.cross(t1))
}

/// The explosion's frame: its emitter, the anchor plane's unit normal and two axes along it.
struct Frame {
    emitter: Vec3,
    up: Vec3,
    across: (Vec3, Vec3),
    /// How far the least share along `up` of a launch drops for an anchor in the air: its
    /// height over the ground in reaches, at most 1.
    below: f32,
    /// Whether the ground and the solids keep the particles out (off only in a test).
    rules: bool,
}

impl Frame {
    fn new(blast: &BlastDraw, rules: bool) -> Self {
        let plane = blast.ground.anchor;
        let up = Vec3::from_array(plane.normal).normalize_or(Vec3::Y);
        let mut emitter = Vec3::from_array(blast.centre);
        let below = ((up.dot(emitter) - plane.offset) / (REACH * blast.size)).clamp(0.0, 1.0);
        if rules {
            let floor = BLAST_LIFT * blast.size;
            let height = up.dot(emitter) - plane.offset;
            if height < floor {
                emitter += up * (floor - height);
            }
        }
        Self {
            emitter,
            up,
            across: basis(up),
            below,
            rules,
        }
    }

    /// A unit direction at azimuth `turn` (0 to 1) whose share along `up` is `rise`.
    fn direction(&self, turn: f32, rise: f32) -> Vec3 {
        let angle = std::f32::consts::TAU * turn;
        let flat = (1.0 - rise * rise).max(0.0).sqrt();
        (self.across.0 * angle.cos() + self.across.1 * angle.sin()) * flat + self.up * rise
    }

    /// The share along `up` of a launch: from `lo` up, or lower for an anchor in the air.
    fn rise(&self, draws: &mut Draws, lo: f32) -> f32 {
        if self.rules {
            draws.range(lo - self.below, 1.0)
        } else {
            draws.range(-1.0, 1.0)
        }
    }
}

/// How many chords a sphere's path is cut into, and a spark's.
const SPHERE_CHORDS: u16 = 4;
const SPARK_CHORDS: u16 = 16;
/// The share of its start's distance a chord may keep from a solid it starts nearer than its
/// radius: under 1, so a chord moving away is not stopped where it starts.
const NEARER: f32 = 0.999;
/// Halvings in [`nearing`]'s searches: a chord's length over 2^20.
const HALVINGS: u16 = 20;

/// Where a sphere of `radius` whose path is `path(0)` (the emitter) to `path(1)` stops: at
/// `path(1)`, or where a chord of the path first comes nearer a solid than `radius`. A chord
/// that starts nearer than that stops only once it comes nearer still, so an emitter beside a
/// wall throws fire away from it and not all of it at the emitter.
fn march(solids: &[BlastSolid], radius: f32, path: impl Fn(f32) -> Vec3) -> Vec3 {
    let mut from = path(0.0);
    for k in 1..=SPHERE_CHORDS {
        let to = path(f32::from(k) / f32::from(SPHERE_CHORDS));
        let hit = solids
            .iter()
            .filter_map(|s| {
                let near = radius.min(s.distance(from.to_array()) * NEARER);
                nearing(s, from, to, near)
            })
            .reduce(f32::min);
        if let Some(t) = hit {
            return from + (to - from) * t;
        }
        from = to;
    }
    from
}

/// The share, 0 to 1, of the way from `from` to `to` at which the segment first comes nearer
/// `solid` than `near`; `None` when it never does. The distance to a box is convex along a
/// segment, so its least is found by ternary search and the crossing before it by bisection.
fn nearing(solid: &BlastSolid, from: Vec3, to: Vec3, near: f32) -> Option<f32> {
    let gap = |t: f32| solid.distance((from + (to - from) * t).to_array());
    if gap(0.0) - from.distance(to) >= near {
        return None;
    }
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..HALVINGS {
        let (a, b) = ((2.0 * lo + hi) / 3.0, (lo + 2.0 * hi) / 3.0);
        if gap(a) <= gap(b) {
            hi = b;
        } else {
            lo = a;
        }
    }
    let least = f32::midpoint(lo, hi);
    if gap(least) >= near {
        return None;
    }
    let (mut out, mut inside) = (0.0f32, least);
    for _ in 0..HALVINGS {
        let mid = f32::midpoint(out, inside);
        if gap(mid) < near {
            inside = mid;
        } else {
            out = mid;
        }
    }
    Some(out)
}

/// What keeps a sphere out: the ground and the solids round its explosion or column.
#[derive(Clone, Copy)]
struct Keep<'a> {
    ground: &'a BlastGround,
    solids: &'a [BlastSolid],
}

impl<'a> Keep<'a> {
    fn of_blast(blast: &'a BlastDraw) -> Self {
        Self {
            ground: &blast.ground,
            solids: &blast.solids,
        }
    }

    fn of_smoke(smoke: &'a SmokeDraw) -> Self {
        Self {
            ground: &smoke.ground,
            solids: &smoke.solids,
        }
    }

    /// `centre` moved out of every solid grown by `radius`, then held `radius` above the
    /// ground; three rounds, so a push out of one solid into another is undone.
    fn settle(self, centre: Vec3, radius: f32) -> Vec3 {
        let mut p = centre.to_array();
        for _ in 0..3 {
            for solid in self.solids {
                p = solid.push_out(p, radius);
            }
            p = self.ground.above(p, radius);
        }
        Vec3::from_array(p)
    }

    /// How far `p` is from the nearest solid and the ground under a footprint of `radius` round
    /// it.
    fn clearance(self, p: Vec3, radius: f32) -> f32 {
        let p = p.to_array();
        self.solids
            .iter()
            .map(|s| s.distance(p))
            .fold(self.ground.height(p, radius), f32::min)
    }

    /// A sphere of `radius` along `path` (0 its start, 1 now): stopped where its path first
    /// comes nearer a solid than `reach` ([`march`]), settled, then shrunk to its clearance;
    /// `None` once that is under `least`.
    fn place(
        self,
        path: &dyn Fn(f32) -> Vec3,
        radius: f32,
        reach: f32,
        least: f32,
    ) -> Option<(Vec3, f32)> {
        let centre = self.settle(march(self.solids, reach, path), radius);
        let radius = radius.min(self.clearance(centre, radius));
        (radius >= least).then_some((centre, radius))
    }
}

/// The particles of `blast` at its age.
#[must_use]
pub(crate) fn particles(blast: &BlastDraw) -> Particles {
    particles_ruled(blast, blast.age, true)
}

/// The particles of `blast` at age `age` (0 to 1), kept out of the ground and the solids when
/// `rules` is set.
fn particles_ruled(blast: &BlastDraw, age: f32, rules: bool) -> Particles {
    let mut out = Particles::default();
    if age.is_nan() || age <= 0.0 || age >= 1.0 || blast.size <= 0.0 {
        return out;
    }
    let a = age;
    let frame = Frame::new(blast, rules);
    let reach = REACH * blast.size;
    let key = key(blast);
    let least = 0.01 * blast.size;
    // A sphere of `radius` along `path` (0 the emitter, 1 now): stopped at the first solid it
    // meets, settled, then shrunk to its clearance, or dropped below `least`.
    let mut sphere = |kind, path: &dyn Fn(f32) -> Vec3, radius: f32, heat, seed| {
        if radius < least {
            return;
        }
        let placed = if rules {
            Keep::of_blast(blast).place(path, radius, radius, least)
        } else {
            Some((path(1.0), radius))
        };
        let Some((centre, radius)) = placed else {
            return;
        };
        out.spheres.push(Sphere {
            kind,
            centre,
            radius,
            heat,
            seed,
            colour: None,
            opacity: 1.0,
        });
    };
    // A burst slowing under drag and rising, swelling, cooling white to soot, and shrinking by
    // the square root of its fade.
    let fade = (a / 0.06).min(1.0) * (1.0 - (a - 0.7) / 0.3).clamp(0.0, 1.0);
    // Past age 0.7 the spheres draw back together as they shrink.
    let gather = (1.0 - (a - 0.7) / 0.3).clamp(0.0, 1.0).sqrt();
    for i in 0..FIRE {
        let mut d = Draws::new(key, 0, i);
        let dir = frame.direction(d.next(), frame.rise(&mut d, 0.0) * 0.75);
        let speed = d.range(0.15, 1.0).powf(0.7);
        let radius = reach * (0.14 + 0.26 * (a * 1.6).min(1.0)) * d.range(0.6, 1.2);
        let heat = (1.45 - 0.85 * a * d.range(0.7, 1.3) - 0.25 * speed).clamp(0.0, 1.0);
        let seed = d.seed();
        let path = |share: f32| {
            let t = a * share;
            let spread = reach * 0.85 * speed * ease((t / 0.6).min(1.0), 4.0) * gather;
            frame.emitter + dir * spread + frame.up * (reach * 0.08 * t * t)
        };
        sphere(Kind::Fire, &path, radius * 0.8 * fade.sqrt(), heat, seed);
    }
    // Born from age 0.25 to 0.6, rising and spreading and growing, then shrinking away from
    // age 0.7; opaque throughout, since overlapping see-through spheres show their seams.
    let out_fade = (1.0 - (a - 0.7) / 0.3).clamp(0.0, 1.0);
    for i in 0..SMOKE {
        let mut d = Draws::new(key, 1, i);
        let birth = d.range(0.25, 0.6);
        let dir = frame.direction(d.next(), frame.rise(&mut d, 0.0) * 0.6);
        let speed = d.range(0.2, 1.0);
        let size = d.range(0.7, 1.2);
        let grey = d.range(0.36, 0.55);
        let seed = d.seed();
        let t = a - birth;
        if t <= 0.0 {
            continue;
        }
        let radius = reach * (0.2 + 0.6 * t) * size * 0.6;
        let grow = (t / 0.1).min(1.0);
        let path = |share: f32| {
            let t = t * share;
            let spread = reach * 0.7 * speed * ease((t / 0.7).min(1.0), 3.0) * gather;
            frame.emitter + dir * spread + frame.up * (reach * (0.05 + 0.25 * t) * t)
        };
        sphere(
            Kind::Smoke,
            &path,
            radius * grow * out_fade.sqrt(),
            grey,
            seed,
        );
    }
    // Ballistic, gone by an age of 0.25 to 0.5, or where the path first meets a solid or the
    // ground.
    for i in 0..SPARKS {
        let mut d = Draws::new(key, 2, i);
        let dir = frame.direction(d.next(), frame.rise(&mut d, 0.2));
        let speed = reach * d.range(1.4, 2.6) * 1.2;
        let life = d.range(0.25, 0.5);
        let alpha = (1.0 - a / life).clamp(0.0, 1.0) * (a / 0.03).min(1.0);
        if alpha <= 0.0 {
            continue;
        }
        let at = |t: f32| frame.emitter + dir * speed * t - frame.up * (reach * 3.2 * t * t);
        if rules && spark_hits(blast, a, &at) {
            continue;
        }
        out.sparks.push(Spark {
            from: at((a - 0.035).max(0.0)),
            to: at(a),
            width: reach * 0.035,
            alpha,
        });
    }
    out
}

/// Moves each of `spheres` that would cover one of the boxes `front` behind it, along the ray
/// from `eye`, scaled by as much, so that its outline does not change and the box's model draws
/// over it. A box is read as the ball round it; a sphere round the eye stays.
fn behind(spheres: &mut [Sphere], front: &[BlastSolid], eye: Vec3) {
    for s in spheres {
        for solid in front {
            let to_box = Vec3::from_array(solid.centre) - eye;
            let reach = Vec3::from_array(solid.half).length();
            let to = s.centre - eye;
            let (near, far) = (to.length(), to_box.length());
            if far <= reach || near <= s.radius * 1.05 {
                continue;
            }
            let apart = to.angle_between(to_box);
            let covers = apart <= (s.radius / near).asin() + (reach / far).asin();
            if !covers || near - s.radius >= far + reach {
                continue;
            }
            let by = (far + reach) / (near - s.radius);
            s.centre = eye + to * by;
            s.radius *= by;
        }
    }
}

/// `smoke`'s discs at film `tick`, each with the distance from `eye` it sorts at. Under the
/// film's camera a disc may step [`ahead`], keeping the distance it had: discs that step in
/// front of one box end the same way off, where sorting would reorder them from tick to tick.
fn column_cards(smoke: &SmokeDraw, tick: f32, eye: Vec3, film_camera: bool) -> Vec<(f32, Sphere)> {
    let mut spheres = smoke_particles(smoke, tick).spheres;
    let was = spheres.clone();
    if film_camera {
        ahead(&mut spheres, smoke, eye, CARD_RADII, 0.0);
    }
    was.iter()
        .map(|s| (s.centre - eye).length())
        .zip(spheres)
        .collect()
}

/// A flat smoke card's half side, in radii: `SMOKE_CARD_SCALE` of `mode13h.wgsl`.
const CARD_RADII: f32 = 1.5;

/// Whether a disc of `radius` at `to` from the eye and the ball round `solid` overlap as seen
/// from the eye; always, for an eye inside that ball.
fn overlaps(to: Vec3, radius: f32, solid: &BlastSolid, eye: Vec3) -> bool {
    let to_box = Vec3::from_array(solid.centre) - eye;
    let reach = Vec3::from_array(solid.half).length();
    let (near, far) = (to.length(), to_box.length());
    far <= reach
        || near <= radius
        || to.angle_between(to_box) <= (radius / near).asin() + (reach / far).asin()
}

/// Moves each of `smoke`'s spheres that would go behind one of its `earlier` boxes in front of
/// it, along the ray from `eye`, scaled by as much, so that the smoke covers that actor as the
/// game's cel does and its own outline does not change.
///
/// `radii` is how far its outline reaches in radii, and `depth` how much of a radius its far
/// side stands past its centre: none for a flat card. A sphere stays where the move would pass
/// the near plane, cross one of the `sight` solids, or come in front of a `later` box that it
/// was behind.
fn ahead(spheres: &mut [Sphere], smoke: &SmokeDraw, eye: Vec3, radii: f32, depth: f32) {
    if smoke.earlier.is_empty() {
        return;
    }
    for s in spheres {
        let to = s.centre - eye;
        let old = to.length();
        let far_side = old + depth * s.radius;
        let target = (smoke.earlier.iter())
            .filter(|b| overlaps(to, radii * s.radius, b, eye))
            .map(|b| b.distance(eye.to_array()))
            .fold(f32::INFINITY, f32::min);
        if target >= far_side {
            continue;
        }
        let by = target / far_side;
        let (moved, radius) = (eye + to * by, s.radius * by);
        let new = old * by;
        let clipped = new - radii * radius <= MODERN_NEAR_CLIP;
        let walled = || {
            (smoke.sight.iter()).any(|w| {
                w.entry(s.centre.to_array(), moved.to_array(), radius)
                    .is_some()
            })
        };
        let passes = || {
            smoke.later.iter().any(|b| {
                let reach = Vec3::from_array(b.half).length();
                let far = (Vec3::from_array(b.centre) - eye).length() + reach;
                overlaps(to, radii * s.radius, b, eye)
                    && old + depth * s.radius > b.distance(eye.to_array())
                    && new - radius < far
            })
        };
        if clipped || walled() || passes() {
            continue;
        }
        s.centre = moved;
        s.radius = radius;
    }
}

/// Whether a spark's path `at(t)` meets a solid or goes under the ground before age `a`.
fn spark_hits(blast: &BlastDraw, a: f32, at: &impl Fn(f32) -> Vec3) -> bool {
    let mut from = at(0.0);
    for k in 1..=SPARK_CHORDS {
        let to = at(a * f32::from(k) / f32::from(SPARK_CHORDS));
        if blast.ground.height(to.to_array(), 0.0) < 0.0
            || blast
                .solids
                .iter()
                .any(|s| s.entry(from.to_array(), to.to_array(), 0.0).is_some())
        {
            return true;
        }
        from = to;
    }
    false
}

/// How many smoke spheres a column's stream has.
const COLUMN_SPHERES: u64 = 40;

/// The ticks a column's smoke sphere takes from the foot to the top.
const COLUMN_LIFE_TICKS: f32 = 200.0;

/// A column's spheres' share of its puffs' half side.
const COLUMN_GIRTH: f32 = 0.8;

/// The smoke of `smoke`'s column at film `tick`: [`COLUMN_SPHERES`] spheres, each rising from
/// the foot through the puffs' centres over [`COLUMN_LIFE_TICKS`], one a fortieth of that apart
/// give or take its draw, slower where the column is thin, the
/// puffs' half side times a drawn share wide where it stands, set off to the side by part of
/// that and turning, swelling in at the foot and shrinking away before the top so no sphere
/// pops in or out as its age wraps; kept out of the ground and the solids as an explosion's are.
#[must_use]
pub(crate) fn smoke_particles(smoke: &SmokeDraw, tick: f32) -> Particles {
    let mut out = Particles::default();
    let Some(column) = Column::new(smoke) else {
        return out;
    };
    if !tick.is_finite() {
        return out;
    }
    let keep = Keep::of_smoke(smoke);
    let key = mix(source_key(smoke.source) ^ (3 << 56));
    let least = 0.01 * smoke.size;
    for i in 0..COLUMN_SPHERES {
        let mut d = Draws::new(key, 3, i);
        #[expect(clippy::cast_precision_loss, reason = "one of COLUMN_SPHERES")]
        let phase = (i as f32 + d.next()) / COLUMN_SPHERES as f32;
        let turn = d.next();
        let twist = d.range(-0.5, 0.5);
        let aside = d.range(0.0, 0.7);
        let girth = d.range(0.55, 1.0);
        let grey = d.range(0.36, 0.55);
        let seed = d.seed();
        let a = (tick / COLUMN_LIFE_TICKS + phase).rem_euclid(1.0);
        let swell = smoothstep(0.0, 0.02, a) * (1.0 - smoothstep(0.85, 1.0, a));
        let at = |age: f32| {
            let (centre, half) = column.at(age);
            let (u, v) = column.across;
            let angle = std::f32::consts::TAU * (turn + twist * age);
            centre + (u * angle.cos() + v * angle.sin()) * (half * aside * age.sqrt())
        };
        let radius = column.at(a).1 * COLUMN_GIRTH * girth * swell;
        if radius < least {
            continue;
        }
        let path = |share: f32| at(a * share);
        // The path stops only where its centre comes within `least` of a solid: a column rises
        // past what stands beside it, thinning there, rather than piling up at its foot.
        let Some((centre, radius)) = keep.place(&path, radius, least, least) else {
            continue;
        };
        out.spheres.push(Sphere {
            kind: Kind::Smoke,
            centre,
            radius,
            heat: grey,
            seed,
            colour: None,
            opacity: 1.0,
        });
    }
    out
}

/// `0` below `lo`, `1` above `hi`, and the smooth Hermite step between.
fn smoothstep(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One puff's place on a [`Column`]'s path.
#[derive(Clone, Copy)]
struct ColumnPoint {
    /// The puff's centre, lifted.
    centre: Vec3,
    /// The puff's half side.
    half: f32,
    /// The climb's time from the foot, in length along the line over half side.
    time: f32,
}

/// A smoke column's path: the line through its puffs' centres from the foot, lifted so the
/// foot stands a [`LIFT`] of its puff's side above the ground under it.
struct Column {
    points: Vec<ColumnPoint>,
    /// Two unit axes at right angles to the line's direction from the foot to its top.
    across: (Vec3, Vec3),
}

impl Column {
    /// `smoke`'s path; `None` without a puff. A single puff, or puffs that share one centre,
    /// rise from it along the ground's normal by its side.
    fn new(smoke: &SmokeDraw) -> Option<Self> {
        let first = smoke.puffs.first()?;
        let plane = smoke.ground.anchor;
        let up = Vec3::from_array(plane.normal).normalize_or(Vec3::Y);
        let foot = Vec3::from_array(smoke.foot);
        let floor = LIFT * first.size;
        let height = up.dot(foot) - plane.offset;
        let lift = up * (floor - height).max(0.0);
        let mut along = 0.0;
        let mut time = 0.0;
        let mut last_half = 0.5 * first.size;
        let mut last = Vec3::from_array(first.centre) + lift;
        let mut points: Vec<ColumnPoint> = smoke
            .puffs
            .iter()
            .map(|p| {
                let centre = Vec3::from_array(p.centre) + lift;
                let stretch = centre.distance(last);
                let half = 0.5 * p.size;
                along += stretch;
                time += stretch / f32::midpoint(last_half, half).max(1e-4);
                last = centre;
                last_half = half;
                ColumnPoint { centre, half, time }
            })
            .collect();
        if along <= 1e-4 {
            let half = 0.5 * first.size;
            points = vec![
                ColumnPoint {
                    centre: foot + lift,
                    half,
                    time: 0.0,
                },
                ColumnPoint {
                    centre: foot + lift + up * first.size,
                    half,
                    time: first.size / half.max(1e-4),
                },
            ];
        }
        let rise = (points.last()?.centre - points.first()?.centre).normalize_or(up);
        Some(Self {
            points,
            across: basis(rise),
        })
    }

    /// The point reached after `share` (0 to 1) of the climb's time, and the half side there,
    /// each the line between its two nearest puffs'.
    fn at(&self, share: f32) -> (Vec3, f32) {
        let total = self.points.last().map_or(0.0, |p| p.time);
        let time = share.clamp(0.0, 1.0) * total;
        let next = self
            .points
            .iter()
            .position(|p| p.time >= time)
            .unwrap_or_else(|| self.points.len().saturating_sub(1));
        let Some(&b) = self.points.get(next) else {
            return (Vec3::ZERO, 0.0);
        };
        let Some(&a) = next.checked_sub(1).and_then(|prev| self.points.get(prev)) else {
            return (b.centre, b.half);
        };
        let t = if b.time > a.time {
            (time - a.time) / (b.time - a.time)
        } else {
            1.0
        };
        (a.centre.lerp(b.centre, t), a.half + (b.half - a.half) * t)
    }
}

/// Fire's colour at heat `h` (0 to 1): dark red, orange, yellow, white (`particle_fire` in
/// `mode13h.wgsl`).
#[must_use]
pub(crate) fn fire_ramp(h: f32) -> [f32; 3] {
    const STOPS: [[f32; 4]; 5] = [
        [0.0, 0.25, 0.05, 0.02],
        [0.35, 0.9, 0.25, 0.04],
        [0.6, 1.0, 0.6, 0.1],
        [0.8, 1.0, 0.88, 0.45],
        [1.0, 1.0, 1.0, 0.95],
    ];
    let h = h.clamp(0.0, 1.0);
    for (&[h0, r0, g0, b0], &[h1, r1, g1, b1]) in STOPS.iter().zip(STOPS.iter().skip(1)) {
        if h <= h1 {
            let t = (h - h0) / (h1 - h0);
            return [r0 + (r1 - r0) * t, g0 + (g1 - g0) * t, b0 + (b1 - b0) * t];
        }
    }
    [1.0, 1.0, 0.95]
}

/// The frame's explosion lights from their fire (#1733's light, moved): one per explosion
/// with any fire, at its fire spheres' centroid weighted by heat and area, as strong as
/// [`SPRITE_LIGHT_GAIN`] times the share of a full fireball its heat and area make, coloured by
/// its mean heat, reaching [`SPRITE_LIGHT_REACH`] times the cel's side; the strongest for their
/// distance from `eye` kept, as `sprite_lights` keeps them. `saturation` (0 to 1) is the
/// film's: at 0 the light is grey.
#[must_use]
pub(crate) fn particle_lights(
    blasts: &[(f32, &Particles)],
    saturation: f32,
    eye: Vec3,
) -> SpriteLights {
    let lit = blasts
        .iter()
        .filter_map(|&(size, particles)| {
            let reach = REACH * size;
            let mut weight = 0.0;
            let mut at = Vec3::ZERO;
            let mut heat = 0.0;
            for s in particles.spheres.iter().filter(|s| s.kind == Kind::Fire) {
                let w = s.heat * s.radius * s.radius;
                weight += w;
                at += s.centre * w;
                heat += s.heat * w;
            }
            if weight <= 0.0 || reach <= 0.0 {
                return None;
            }
            let share = LIGHT_SHARE * (weight / (2.0 * reach * reach)).min(1.0);
            let colour = fire_ramp(heat / weight);
            // As `film_fade` in `mode13h.wgsl` greys a colour.
            let grey = 0.375 * colour[0] + 0.5 * colour[1] + 0.125 * colour[2];
            let colour = colour.map(|c| grey + (c - grey) * saturation);
            let luma = (0.299 * colour[0] + 0.587 * colour[1] + 0.114 * colour[2]).max(1e-4);
            let strength = SPRITE_LIGHT_GAIN * share;
            let at = at / weight - eye;
            Some(RankedLight {
                rank: strength / at.length().max(1.0),
                at,
                reach: SPRITE_LIGHT_REACH * size,
                colour: colour.map(|c| c / luma * strength),
            })
        })
        .collect();
    pack_lights(lit)
}

/// The lights of `a` and `b` together, the strongest for their distance from the eye kept, a tie
/// to `a`'s.
#[must_use]
pub(crate) fn merge_lights(a: &SpriteLights, b: &SpriteLights) -> SpriteLights {
    let all = [a, b]
        .into_iter()
        .flat_map(|lights| lights.as_chunks::<2>().0.iter().copied())
        .filter(|[place, _]| place[3] > 0.0)
        .map(|[[x, y, z, reach], [r, g, b, _]]| {
            let at = Vec3::new(x, y, z);
            RankedLight {
                rank: (r + g + b) / at.length().max(1.0),
                at,
                reach,
                colour: [r, g, b],
            }
        })
        .collect();
    pack_lights(all)
}

/// One mesh vertex of the unit sphere: its position and normal.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct SphereVertex {
    pub(crate) position: [f32; 3],
    pub(crate) normal: [f32; 3],
}

/// One sphere as `vs_modern_particle` reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct SphereInstance {
    /// Its eye-relative centre, then its radius.
    pub(crate) centre_radius: [f32; 4],
    /// x: heat (fire) or grey (smoke); y: opacity; z unused; w: 1 for the textured facets.
    pub(crate) look: [f32; 4],
    /// x: the noise seed; y: 0 fire, 1 smoke; z: the plane's layer id; w: the smoke's palette
    /// index.
    pub(crate) info: [u32; 4],
}

/// One corner of a spinning rotor's blended triangles as `vs_modern_rotor` reads it
/// (`crate::rotors`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct RotorVertex {
    /// Eye-relative position, then its opacity.
    pub(crate) position_alpha: [f32; 4],
    /// Its face's eye-relative normal, then its distance from the axis over the radius (a disc).
    pub(crate) normal_radial: [f32; 4],
    /// x: palette index; y: 0 a blade, 1 a disc; z, w unused.
    pub(crate) info: [u32; 4],
}

/// One spark as `vs_modern_spark` reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct SparkInstance {
    /// Its eye-relative tail, then its width.
    pub(crate) from_width: [f32; 4],
    /// Its eye-relative head, then its opacity.
    pub(crate) to_alpha: [f32; 4],
}

/// The unit icosphere subdivided `levels` times, as a triangle list wound counter-clockwise
/// seen from outside: each corner's normal its own direction (smooth) or its face's (faceted).
#[must_use]
pub(crate) fn icosphere(levels: u32, faceted: bool) -> Vec<SphereVertex> {
    const FACES: [[usize; 3]; 20] = [
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    let t = 1.0f32.midpoint(5.0f32.sqrt());
    let corners = [
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ]
    .map(|c| Vec3::from_array(c).normalize());
    let mut triangles: Vec<[Vec3; 3]> = FACES
        .iter()
        .map(|f| f.map(|i| corners.get(i).copied().unwrap_or(Vec3::Y)))
        .collect();
    for _ in 0..levels {
        triangles = triangles
            .iter()
            .flat_map(|&[a, b, c]| {
                let (ab, bc, ca) = (
                    (a + b).normalize(),
                    (b + c).normalize(),
                    (c + a).normalize(),
                );
                [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]
            })
            .collect();
    }
    triangles
        .iter()
        .flat_map(|&[a, b, c]| {
            // Counter-clockwise from outside: the face normal points away from the centre.
            let face = (b - a).cross(c - a);
            let [a, b, c] = if face.dot(a + b + c) < 0.0 {
                [a, c, b]
            } else {
                [a, b, c]
            };
            let flat = (a + b + c).normalize();
            [a, b, c].map(|p| SphereVertex {
                position: p.to_array(),
                normal: if faceted { flat } else { p }.to_array(),
            })
        })
        .collect()
}

/// A vertex or instance buffer that grows to fit what is written into it.
#[derive(Debug, Default)]
struct GrowBuffer {
    buffer: Option<wgpu::Buffer>,
    capacity: u64,
}

impl GrowBuffer {
    fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, label: &str, bytes: &[u8]) {
        let needed = bytes.len() as u64;
        if needed == 0 {
            return;
        }
        if needed > self.capacity {
            let capacity = needed
                .next_power_of_two()
                .max(self.capacity.saturating_mul(2));
            self.buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: capacity,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.capacity = capacity;
        }
        if let Some(buffer) = &self.buffer {
            queue.write_buffer(buffer, 0, bytes);
        }
    }
}

/// A [`GrowBuffer`] of `T`s and how many of them the last write held.
#[derive(Debug)]
struct InstanceBuffer<T> {
    buf: GrowBuffer,
    count: u32,
    items: PhantomData<T>,
}

impl<T> Default for InstanceBuffer<T> {
    fn default() -> Self {
        Self {
            buf: GrowBuffer::default(),
            count: 0,
            items: PhantomData,
        }
    }
}

impl<T: bytemuck::Pod> InstanceBuffer<T> {
    /// Uploads `items`; past `u32::MAX` of them the count is 0, so nothing is drawn.
    fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, label: &str, items: &[T]) {
        self.buf
            .write(device, queue, label, bytemuck::cast_slice(items));
        self.count = u32::try_from(items.len()).unwrap_or(0);
    }
}

/// The palette grey smoke takes: the entry below 200 with the least chroma and a luma nearest
/// 0.45 under the day palette.
///
/// Entries from 200 are effect colours, night lights and other greys, some of which skip the
/// night darkening, so smoke's fade would not follow the scene's.
fn smoke_grey(day: &[(u8, u8, u8); 256]) -> u8 {
    let measure = |(r, g, b): (u8, u8, u8)| {
        let c = [r, g, b].map(|v| f32::from(v) / 255.0);
        let [r, g, b] = c;
        let chroma = r.max(g).max(b) - r.min(g).min(b);
        (chroma, 0.299 * r + 0.587 * g + 0.114 * b)
    };
    let score = |i: u8| {
        let (chroma, luma) = measure(day.get(usize::from(i)).copied().unwrap_or_default());
        chroma * 4.0 + (luma - 0.45).abs()
    };
    (1..=199u8)
        .min_by(|&a, &b| score(a).total_cmp(&score(b)))
        .unwrap_or(1)
}

/// A scene's particle state on the GPU: the mode, the sphere mesh and each frame's instances.
#[derive(Debug)]
pub(crate) struct ParticleGpu {
    smoke: Smoke,
    mode: Explosions,
    spark_style: Sparks,
    /// Whether ground impacts and explosions on the ground raise dust.
    dust: bool,
    mesh: InstanceBuffer<SphereVertex>,
    spheres: InstanceBuffer<SphereInstance>,
    sparks: InstanceBuffer<SparkInstance>,
    smoke_index: u8,
    /// [`Smoke::Billboards`]' discs, farthest first.
    smoke_cards: InstanceBuffer<SphereInstance>,
    /// The spinning rotors' blended triangles (`crate::rotors`).
    rotors: InstanceBuffer<RotorVertex>,
}

/// What a smoke disc's opacity is scaled by ([`Smoke::Billboards`]), before its rim and its noise.
const SMOKE_CARD_OPACITY: f32 = 0.8;

/// What a disc's opacity is scaled by for its distance from `eye`: a dust disc, one with a colour
/// of its own, is clear within 2 radii and full from 6, so it does not wash the page as the
/// camera passes through it; a smoke column's disc keeps its strength.
fn near_fade(disc: &Sphere, eye: Vec3) -> f32 {
    if disc.colour.is_none() {
        return 1.0;
    }
    let radii = (disc.centre - eye).length() / disc.radius.max(1e-4);
    smoothstep(2.0, 6.0, radii)
}

impl ParticleGpu {
    /// The particles of `smoke` and explosions `mode` with sparks drawn as `spark_style`, its
    /// sphere mesh uploaded.
    #[must_use]
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        smoke: Smoke,
        mode: Explosions,
        spark_style: Sparks,
        dust: bool,
        island: Option<&IslandPalette>,
    ) -> Self {
        let mut mesh = InstanceBuffer::default();
        mesh.write(device, queue, "stunt_particle_sphere_mesh", &mode.mesh());
        let day = stunt_core::contracts::PaletteControls::default().film_palette();
        let day = island.map_or(day, |i| i.apply(&day));
        let smoke_index = smoke_grey(&day);
        Self {
            smoke,
            mode,
            spark_style,
            dust,
            mesh,
            spheres: InstanceBuffer::default(),
            sparks: InstanceBuffer::default(),
            smoke_index,
            smoke_cards: InstanceBuffer::default(),
            rotors: InstanceBuffer::default(),
        }
    }

    /// Whether `sprite`'s cel is an explosion's or a smoke column's that the particles replace.
    #[must_use]
    pub(crate) fn hides(&self, frame: &SceneFrame, sprite: &SpriteDraw) -> bool {
        let blast = self.mode != Explosions::Cels
            && frame.blasts.iter().any(|blast| {
                blast.actor == sprite.actor
                    && blast.image_id == Some(sprite.image_id)
                    && blast.centre.map(f32::to_bits) == sprite.centre.map(f32::to_bits)
            });
        let smoke = self.smoke != Smoke::Cels
            && SMOKE_CELS.contains(&sprite.image_id)
            && frame
                .smoke
                .iter()
                .any(|column| column.actor == sprite.actor);
        blast || smoke
    }

    /// Makes and uploads `frame`'s particles seen from `eye`, and returns the lights of their
    /// fire.
    /// `film_camera` says that `eye` is the film's own, whose paint order the explosions'
    /// `front` comes from.
    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &SceneFrame,
        eye: Vec3,
        film_camera: bool,
    ) -> SpriteLights {
        let mut made: Vec<(usize, f32, Particles)> = frame
            .blasts
            .iter()
            .filter(|_| self.mode != Explosions::Cels)
            .map(|blast| (blast.actor, blast.size, particles(blast)))
            .chain(
                (frame.smoke.iter())
                    .filter(|_| self.smoke == Smoke::Particles)
                    .map(|smoke| (smoke.actor, smoke.size, smoke_particles(smoke, frame.tick))),
            )
            .collect();
        // The lights are of the fire where it burns, before any sphere moves behind an actor.
        let lit: Vec<(f32, &Particles)> = made.iter().map(|(_, size, p)| (*size, p)).collect();
        let [_, _, saturation] = frame.palette.film_tone();
        let lights = particle_lights(&lit, saturation, eye);
        if film_camera && self.mode != Explosions::Cels {
            // `made` begins with the explosions, in the frame's order.
            for (blast, (_, _, p)) in frame.blasts.iter().zip(&mut made) {
                behind(&mut p.spheres, &blast.front, eye);
            }
        }
        if film_camera && self.smoke == Smoke::Particles {
            // `made` ends with the columns, in the frame's order.
            for (smoke, (_, _, p)) in frame.smoke.iter().rev().zip(made.iter_mut().rev()) {
                ahead(&mut p.spheres, smoke, eye, 1.0, 1.0);
            }
        }
        let mut cards: Vec<(f32, Sphere)> = frame
            .smoke
            .iter()
            .filter(|_| self.smoke == Smoke::Billboards)
            .flat_map(|smoke| column_cards(smoke, frame.tick, eye, film_camera))
            .collect();
        let mut chunks: Vec<(usize, Sphere)> = Vec::new();
        if self.dust {
            let bursts = (frame.impacts.iter())
                .map(|impact| (usize::MAX, dust::Burst::of_impact(impact)))
                .chain(frame.blasts.iter().filter_map(|blast| {
                    dust::Burst::of_blast(blast, blast.ground_colour).map(|b| (blast.actor, b))
                }));
            for (actor, burst) in bursts {
                let (discs, bits) = burst.particles();
                cards.extend(discs.into_iter().map(|s| ((s.centre - eye).length(), s)));
                chunks.extend(bits.into_iter().map(|s| (actor, s)));
            }
        }
        let smooth_texture = if self.mode == Explosions::TexturedFacets {
            1.0
        } else {
            0.0
        };
        let spheres: Vec<SphereInstance> = made
            .iter()
            .flat_map(|(actor, _, p)| p.spheres.iter().map(move |s| (*actor, s)))
            .chain(chunks.iter().map(|(actor, s)| (*actor, s)))
            .map(|(actor, s)| {
                let layer = stunt_core::frame::actor_layer(actor);
                let at = s.centre - eye;
                SphereInstance {
                    centre_radius: [at.x, at.y, at.z, s.radius],
                    look: [s.heat, 1.0, 0.0, smooth_texture],
                    info: [
                        s.seed,
                        u32::from(s.kind == Kind::Smoke),
                        layer,
                        u32::from(s.colour.unwrap_or(self.smoke_index)),
                    ],
                }
            })
            .collect();
        let widen = f32::from(self.spark_style.width_percent) / 100.0;
        let mut cards: Vec<(f32, SphereInstance)> = cards
            .iter()
            .map(|(far, s)| {
                let at = s.centre - eye;
                let card = SphereInstance {
                    centre_radius: [at.x, at.y, at.z, s.radius],
                    look: [
                        s.heat,
                        SMOKE_CARD_OPACITY * s.opacity * near_fade(s, eye),
                        0.0,
                        0.0,
                    ],
                    info: [
                        s.seed,
                        1,
                        0,
                        u32::from(s.colour.unwrap_or(self.smoke_index)),
                    ],
                };
                (*far, card)
            })
            .collect();
        cards.sort_by(|a, b| b.0.total_cmp(&a.0));
        let cards: Vec<SphereInstance> = cards.into_iter().map(|(_, card)| card).collect();
        self.smoke_cards
            .write(device, queue, "stunt_particle_smoke_cards", &cards);
        let sparks: Vec<SparkInstance> = made
            .iter()
            .flat_map(|(_, _, p)| &p.sparks)
            .map(|s| {
                let (from, to) = (s.from - eye, s.to - eye);
                SparkInstance {
                    from_width: [from.x, from.y, from.z, s.width * widen],
                    to_alpha: [to.x, to.y, to.z, s.alpha],
                }
            })
            .collect();
        self.spheres
            .write(device, queue, "stunt_particle_spheres", &spheres);
        self.sparks
            .write(device, queue, "stunt_particle_sparks", &sparks);
        lights
    }

    /// Encodes the frame's spheres through `pipelines`; the pass has the camera and palette
    /// groups bound.
    pub(crate) fn draw_spheres(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &ParticlePipelines,
    ) {
        if let (Some(mesh), Some(spheres)) = (&self.mesh.buf.buffer, &self.spheres.buf.buffer)
            && self.spheres.count > 0
        {
            rpass.set_pipeline(&pipelines.spheres);
            rpass.set_vertex_buffer(0, mesh.slice(..));
            rpass.set_vertex_buffer(1, spheres.slice(..));
            rpass.draw(0..self.mesh.count, 0..self.spheres.count);
        }
    }

    /// Encodes the frame's smoke discs through `pipeline`, the discs' colour or cover pipeline,
    /// farthest first; the pass has the camera and palette groups bound.
    pub(crate) fn draw_smoke_cards(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipeline: Option<&wgpu::RenderPipeline>,
    ) {
        if let Some(cards) = &self.smoke_cards.buf.buffer
            && let Some(pipeline) = pipeline
            && self.smoke_cards.count > 0
        {
            rpass.set_pipeline(pipeline);
            rpass.set_vertex_buffer(0, cards.slice(..));
            rpass.draw(0..4, 0..self.smoke_cards.count);
        }
    }

    /// Uploads the frame's rotor triangles, three corners each.
    pub(crate) fn set_rotors(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        corners: &[RotorVertex],
    ) {
        self.rotors
            .write(device, queue, "stunt_particle_rotors", corners);
    }

    /// Encodes the frame's rotor triangles; the pass has the camera and palette groups bound.
    pub(crate) fn draw_rotors(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &ParticlePipelines,
    ) {
        if let Some(rotors) = &self.rotors.buf.buffer
            && self.rotors.count > 0
        {
            rpass.set_pipeline(&pipelines.rotors);
            rpass.set_vertex_buffer(0, rotors.slice(..));
            rpass.draw(0..self.rotors.count, 0..1);
        }
    }

    /// Whether the sparks are drawn before the scenery walk's sprites ([`Sparks::under_sprites`]).
    #[must_use]
    pub(crate) fn sparks_under_sprites(&self) -> bool {
        self.spark_style.under_sprites
    }

    /// Encodes the frame's sparks through `pipelines` in their blend, a halo's first; the pass
    /// has the camera and palette groups bound.
    pub(crate) fn draw_sparks(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &ParticlePipelines,
    ) {
        if let Some(sparks) = &self.sparks.buf.buffer
            && self.sparks.count > 0
        {
            rpass.set_vertex_buffer(0, sparks.slice(..));
            for pipeline in &pipelines.sparks {
                rpass.set_pipeline(pipeline);
                rpass.draw(0..4, 0..self.sparks.count);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::contracts::PaletteControls;
    use stunt_core::scene::{BlastGround, SmokePuff};
    use stunt_core::world::GroundPlane;

    #[test]
    fn smoke_grey_is_a_scene_entry_in_the_island_palette() {
        let island = IslandPalette::new(&[(81, 85, 102)]).expect("one anchor");
        let day = island.apply(&PaletteControls::default().film_palette());
        // Entries from 200 up hold effect colours and night lights, which night need not darken.
        let index = smoke_grey(&day);
        assert!(index < 200, "index {index}");
    }

    fn blast(solids: Vec<BlastSolid>) -> BlastDraw {
        BlastDraw {
            source: DrawSource::Actor(11),
            ordinal: 0,
            actor: 1,
            centre: [10.0, 0.3, -5.0],
            size: 8.0,
            word: 30000,
            age: 0.5,
            image_id: None,
            ground: BlastGround::level(GroundPlane::LEVEL_ZERO),
            solids,
            front: Vec::new(),
            ground_colour: None,
        }
    }

    fn at(mut blast: BlastDraw, age: f32) -> Particles {
        blast.age = age;
        particles(&blast)
    }

    const AGES: [f32; 12] = [
        0.02, 0.05, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.97,
    ];

    /// Every sphere is its radius clear of every solid and the ground, and every spark's
    /// drawn streak is outside every solid and above the ground.
    fn assert_kept_out(blast: &BlastDraw, p: &Particles, what: &str) {
        for s in &p.spheres {
            let room = Keep::of_blast(blast).clearance(s.centre, s.radius);
            assert!(room >= s.radius - 1e-3, "{what}: {s:?} has {room}");
        }
        for s in &p.sparks {
            for end in [s.from, s.to] {
                assert!(
                    blast.ground.height(end.to_array(), 0.0) >= -1e-4,
                    "{what}: {s:?}"
                );
            }
            for solid in &blast.solids {
                assert!(
                    solid
                        .entry(s.from.to_array(), s.to.to_array(), 0.0)
                        .is_none(),
                    "{what}: {s:?} in {solid:?}"
                );
            }
        }
    }

    #[test]
    fn the_same_explosion_gives_the_same_particles_and_another_slot_others() {
        let a = at(blast(Vec::new()), 0.4);
        assert_eq!(a, at(blast(Vec::new()), 0.4));
        let mut other = blast(Vec::new());
        other.source = DrawSource::Actor(12);
        assert_ne!(a, at(other, 0.4));
        assert!(!a.spheres.is_empty() && !a.sparks.is_empty());
    }

    /// The lowest sphere centre and spark end of `blast`, anchored `height` over level ground,
    /// relative to the anchor, over the ages.
    fn lowest(height: f32) -> f32 {
        let mut b = blast(Vec::new());
        b.centre = [10.0, height, -5.0];
        AGES.iter()
            .flat_map(|&age| {
                let p = at(b.clone(), age);
                let spheres = p.spheres.iter().map(|s| s.centre.y);
                let sparks = p.sparks.iter().map(|s| s.to.y);
                spheres.chain(sparks).collect::<Vec<_>>()
            })
            .fold(f32::INFINITY, f32::min)
            - height
    }

    #[test]
    fn a_late_explosion_keeps_its_fire_and_draws_together() {
        let b = blast(Vec::new());
        let widest = |age: f32| {
            at(b.clone(), age)
                .spheres
                .iter()
                .map(|s| Vec3::new(s.centre.x - 10.0, 0.0, s.centre.z + 5.0).length())
                .fold(0.0, f32::max)
        };
        let late = at(b.clone(), 0.96);
        assert!(late.spheres.iter().any(|s| s.kind == Kind::Fire));
        assert!(
            widest(0.96) < 0.6 * widest(0.7),
            "{} after {}",
            widest(0.96),
            widest(0.7)
        );
    }

    #[test]
    fn an_anchor_in_the_air_bursts_downward_and_one_on_the_ground_does_not() {
        let mut ground = blast(Vec::new());
        ground.centre = [10.0, 0.0, -5.0];
        // Sparks fall, so the launch itself is read at the first age.
        let start = Frame::new(&ground, true).emitter.y;
        for s in &at(ground, 0.02).spheres {
            assert!(s.centre.y >= start - 1e-3, "{s:?}");
        }
        assert!(lowest(4.0) < -1.0, "{}", lowest(4.0));
        // The ground still stops it.
        assert!(lowest(4.0) >= -4.0, "{}", lowest(4.0));
    }

    #[test]
    fn spheres_and_sparks_stay_above_the_ground_and_out_of_the_solids() {
        // A wall beside the anchor and a box over it, as INTRO's nearby actors are.
        let solids = vec![
            BlastSolid::aligned([12.0, 0.0, -10.0], [13.0, 6.0, 0.0]),
            BlastSolid::aligned([6.0, 0.0, -7.0], [8.0, 2.0, -3.0]),
        ];
        for age in AGES {
            let b = blast(solids.clone());
            let p = at(b.clone(), age);
            assert_kept_out(&b, &p, &format!("age {age}"));
        }
        // Without the rules some sphere sinks into the ground.
        let p = particles_ruled(&blast(solids), 0.4, false);
        assert!(p.spheres.iter().any(|s| s.centre.y < s.radius));
    }

    /// A seeded draw in `lo..hi`.
    fn draw(state: &mut u64, lo: f32, hi: f32) -> f32 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        #[expect(clippy::cast_precision_loss, reason = "24 bits of a draw")]
        let unit = (mix(*state) >> 40) as f32 / (1u64 << 24) as f32;
        lo + (hi - lo) * unit
    }

    #[test]
    fn no_sphere_or_spark_ends_in_a_solid_or_under_sloped_ground_in_random_scenes() {
        for seed in 0..48u64 {
            let mut state = mix(seed);
            let [cx, cy, cz] = [10.0f32, 0.3, -5.0];
            let mut solids = Vec::new();
            for _ in 0..=(seed % 7) {
                let centre = [
                    cx + draw(&mut state, -9.0, 9.0),
                    draw(&mut state, -1.0, 8.0),
                    cz + draw(&mut state, -9.0, 9.0),
                ];
                let half = [0; 3].map(|_| draw(&mut state, 0.05, 3.0));
                let turn = draw(&mut state, 0.0, std::f32::consts::TAU);
                let (sin, cos) = turn.sin_cos();
                let matrix = [
                    cos, 0.0, -sin, 0.0, 0.0, 1.0, 0.0, 0.0, sin, 0.0, cos, 0.0, centre[0],
                    centre[1], centre[2], 1.0,
                ];
                solids.push(BlastSolid::transformed(half.map(|h| -h), half, &matrix));
            }
            // A thin wall 2.5 m off, and a slab over the anchor, every other scene.
            if seed % 2 == 0 {
                solids.push(BlastSolid::aligned(
                    [cx + 2.5, -1.0, cz - 20.0],
                    [cx + 2.6, 12.0, cz + 20.0],
                ));
                solids.push(BlastSolid::aligned(
                    [cx - 3.0, cy + 4.0, cz - 3.0],
                    [cx + 3.0, cy + 4.5, cz + 3.0],
                ));
            }
            let tilt = [draw(&mut state, -0.4, 0.4), draw(&mut state, -0.4, 0.4)];
            let mut b = blast(solids);
            b.ground = BlastGround::sampled(b.centre, b.size, |x, z| {
                // A ridged slope: each cell's own plane.
                let ridge = ((x * 0.7).sin() + (z * 0.5).cos()) * 0.3;
                let normal = Vec3::new(-tilt[0] - ridge * 0.2, 1.0, -tilt[1]).normalize();
                let height = tilt[0] * (x - cx) + tilt[1] * (z - cz) + ridge;
                GroundPlane {
                    normal: normal.to_array(),
                    offset: normal.dot(Vec3::new(x, height, z)),
                }
            });
            for age in AGES {
                let p = at(b.clone(), age);
                assert_kept_out(&b, &p, &format!("seed {seed} age {age}"));
            }
        }
    }

    #[test]
    fn nothing_passes_through_a_thin_wall() {
        let [cx, _, cz] = blast(Vec::new()).centre;
        let wall = BlastSolid::aligned([cx + 2.5, -1.0, cz - 50.0], [cx + 2.55, 50.0, cz + 50.0]);
        for age in AGES {
            let p = at(blast(vec![wall]), age);
            for s in &p.spheres {
                assert!(s.centre.x + s.radius <= cx + 2.5 + 1e-3, "{age}: {s:?}");
            }
            for s in &p.sparks {
                assert!(s.from.x <= cx + 2.5 && s.to.x <= cx + 2.5, "{age}: {s:?}");
            }
        }
        // Without the wall the fire reaches past it.
        let p = at(blast(Vec::new()), 0.5);
        assert!(p.spheres.iter().any(|s| s.centre.x + s.radius > cx + 2.6));
    }

    #[test]
    fn fire_beside_a_pillar_spreads_away_from_it() {
        // CTRY 868's anchor stands 0.6 m off a 2 m pillar, nearer it than a sphere's radius.
        let [cx, _, cz] = blast(Vec::new()).centre;
        let pillar = BlastSolid::aligned([cx + 0.6, -1.0, cz - 1.0], [cx + 2.6, 6.0, cz + 1.0]);
        for age in [0.2, 0.4, 0.6] {
            let b = blast(vec![pillar]);
            let p = at(b.clone(), age);
            assert_kept_out(&b, &p, &format!("age {age}"));
            let emitter = Frame::new(&b, true).emitter;
            let spread = |p: &Particles| {
                (p.spheres.iter())
                    .filter(|s| s.kind == Kind::Fire && s.centre.distance(emitter) > 1.5)
                    .count()
            };
            let open = spread(&at(blast(Vec::new()), age));
            assert!(
                spread(&p) * 3 >= open,
                "age {age}: {} of {open}",
                spread(&p)
            );
        }
    }

    #[test]
    fn nothing_is_drawn_before_or_after_the_explosion() {
        assert_eq!(at(blast(Vec::new()), 0.0), Particles::default());
        assert_eq!(at(blast(Vec::new()), 1.0), Particles::default());
    }

    #[test]
    fn late_age_ground_blast_stays_near_the_ground() {
        const {
            assert!(BLAST_LIFT <= stunt_core::scene::BLAST_ENGULF_SHARE);
        }
        let mut b = blast(Vec::new());
        b.centre = [10.0, 0.0, -5.0];
        for age in [0.8, 0.85, 0.9, 0.95] {
            let p = at(b.clone(), age);
            assert!(!p.spheres.is_empty(), "age {age}: expected spheres");
            let lowest_bottom = p
                .spheres
                .iter()
                .map(|s| s.centre.y - s.radius)
                .fold(f32::INFINITY, f32::min);
            let highest_centre = p
                .spheres
                .iter()
                .map(|s| s.centre.y)
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(
                lowest_bottom <= 0.08 * b.size,
                "age {age}: lowest bottom {lowest_bottom} detached above ground (size {})",
                b.size
            );
            assert!(
                highest_centre <= 0.45 * b.size,
                "age {age}: highest centre {highest_centre} floated too high (size {})",
                b.size
            );
        }
    }

    #[test]
    fn the_icospheres_are_closed_and_wound_outward() {
        for (mode, count) in [
            (Explosions::Spheres, 320),
            (Explosions::Faceted, 80),
            (Explosions::TexturedFacets, 80),
        ] {
            let mesh = mode.mesh();
            assert_eq!(mesh.len(), 3 * count);
            for tri in mesh.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(tri[i].position));
                assert!((b - a).cross(c - a).dot(a + b + c) > 0.0);
                for v in tri {
                    assert!((Vec3::from_array(v.position).length() - 1.0).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn the_light_sits_in_the_fire_and_fades_with_it() {
        let early = at(blast(Vec::new()), 0.3);
        let late = at(blast(Vec::new()), 0.92);
        let strength = |p: &Particles| {
            let lights = particle_lights(&[(8.0, p)], 1.0, Vec3::ZERO);
            let [r, g, b, _] = lights[1];
            (
                Vec3::from_array([lights[0][0], lights[0][1], lights[0][2]]),
                r + g + b,
            )
        };
        let (place, early_strength) = strength(&early);
        assert!(
            (place - Vec3::new(10.0, 0.3, -5.0)).length() < 8.0,
            "{place}"
        );
        assert!(early_strength > strength(&late).1);
    }

    /// `SMOKE.BIN`'s column standing on level ground at `foot`: its eleven puffs' heights and
    /// sides as the shape's words give them (`SMOKE.SOD`), in metres.
    fn column(solids: Vec<BlastSolid>) -> SmokeDraw {
        const RISE: [f32; 11] = [
            0.0, 200.0, 500.0, 1200.0, 1800.0, 3000.0, 4000.0, 5100.0, 5500.0, 5800.0, 6100.0,
        ];
        const SIDE: [f32; 11] = [
            600.0, 900.0, 1300.0, 2100.0, 2900.0, 3600.0, 2900.0, 2100.0, 1300.0, 900.0, 600.0,
        ];
        let foot = [10.0, 0.0, -5.0];
        let puffs: Vec<SmokePuff> = (0u16..)
            .zip(RISE.iter().zip(SIDE))
            .map(|(ordinal, (&rise, side))| SmokePuff {
                ordinal,
                centre: [foot[0], rise * 0.001_726_6, foot[2]],
                size: side / 1024.0,
            })
            .collect();
        SmokeDraw {
            source: DrawSource::Actor(4),
            actor: 2,
            puffs,
            foot,
            size: 10.53,
            ground: BlastGround::level(GroundPlane::LEVEL_ZERO),
            solids,
            earlier: Vec::new(),
            later: Vec::new(),
            sight: Vec::new(),
        }
    }

    /// Every sphere is its radius clear of every solid and the ground.
    fn assert_column_kept_out(smoke: &SmokeDraw, p: &Particles, what: &str) {
        for s in &p.spheres {
            let room = Keep::of_smoke(smoke).clearance(s.centre, s.radius);
            assert!(room >= s.radius - 1e-3, "{what}: {s:?} has {room}");
        }
    }

    #[test]
    fn a_column_draws_the_same_at_a_tick_and_another_slot_draws_another() {
        let a = smoke_particles(&column(Vec::new()), 731.25);
        assert_eq!(a, smoke_particles(&column(Vec::new()), 731.25));
        let mut other = column(Vec::new());
        other.source = DrawSource::Actor(5);
        assert_ne!(a, smoke_particles(&other, 731.25));
        assert!(a.sparks.is_empty());
        assert!(a.spheres.iter().all(|s| s.kind == Kind::Smoke));
    }

    #[test]
    fn a_column_streams_steadily_from_its_foot_to_its_top() {
        let smoke = column(Vec::new());
        let volume = |p: &Particles| p.spheres.iter().map(|s| s.radius.powi(3)).sum::<f32>();
        let frames: Vec<Particles> = (0..800u16)
            .map(|k| smoke_particles(&smoke, 100.0 + f32::from(k) * 0.5))
            .collect();
        let counts: Vec<usize> = frames.iter().map(|p| p.spheres.len()).collect();
        let (least, most) = (counts.iter().min(), counts.iter().max());
        assert!(
            least.is_some_and(|&l| l >= 30) && most.is_some_and(|&m| m <= 40),
            "{least:?} to {most:?}"
        );
        // No sphere pops in or out as its age wraps: the stream's volume moves little a step.
        let mean = frames.iter().map(volume).sum::<f32>() / 800.0;
        for (k, pair) in frames.windows(2).enumerate() {
            let step = (volume(&pair[1]) - volume(&pair[0])).abs();
            assert!(step < 0.05 * mean, "step {k}: {step} of {mean}");
        }
        // Over a life the stream fills the column from its foot to near its top.
        let heights: Vec<f32> = frames
            .iter()
            .flat_map(|p| p.spheres.iter().map(|s| s.centre.y))
            .collect();
        let low = heights.iter().copied().fold(f32::INFINITY, f32::min);
        let high = heights.iter().copied().fold(0.0, f32::max);
        assert!(low < 1.0 && high > 9.5, "{low} to {high}");
    }

    #[test]
    fn column_spheres_stay_above_the_ground_and_out_of_the_solids_in_random_scenes() {
        for seed in 0..48u64 {
            let mut state = mix(seed ^ 0x5A0E);
            let [cx, _, cz] = column(Vec::new()).foot;
            let mut solids = Vec::new();
            for _ in 0..=(seed % 7) {
                let centre = [
                    cx + draw(&mut state, -6.0, 6.0),
                    draw(&mut state, -1.0, 12.0),
                    cz + draw(&mut state, -6.0, 6.0),
                ];
                let half = [0; 3].map(|_| draw(&mut state, 0.05, 2.5));
                solids.push(BlastSolid::aligned(
                    [0, 1, 2].map(|i| centre[i] - half[i]),
                    [0, 1, 2].map(|i| centre[i] + half[i]),
                ));
            }
            // A pillar beside the foot and a roof over the column, every other scene.
            if seed % 2 == 0 {
                solids.push(BlastSolid::aligned(
                    [cx + 0.9, 0.0, cz - 1.0],
                    [cx + 2.9, 5.6, cz + 1.0],
                ));
                solids.push(BlastSolid::aligned(
                    [cx - 4.0, 7.0, cz - 4.0],
                    [cx + 4.0, 7.4, cz + 4.0],
                ));
            }
            let tilt = [draw(&mut state, -0.3, 0.3), draw(&mut state, -0.3, 0.3)];
            let mut smoke = column(solids);
            smoke.ground = BlastGround::sampled(smoke.foot, smoke.size, |x, z| {
                let normal = Vec3::new(-tilt[0], 1.0, -tilt[1]).normalize();
                let height = tilt[0] * (x - cx) + tilt[1] * (z - cz);
                GroundPlane {
                    normal: normal.to_array(),
                    offset: normal.dot(Vec3::new(x, height, z)),
                }
            });
            for tick in [0.0, 37.5, 90.0, 155.0, 199.0, 1234.5] {
                let p = smoke_particles(&smoke, tick);
                assert_column_kept_out(&smoke, &p, &format!("seed {seed} tick {tick}"));
            }
        }
    }

    #[test]
    fn nothing_rises_through_a_roof_over_the_column() {
        let [cx, _, cz] = column(Vec::new()).foot;
        let roof = BlastSolid::aligned([cx - 6.0, 5.0, cz - 6.0], [cx + 6.0, 5.2, cz + 6.0]);
        for k in 0..40u16 {
            let p = smoke_particles(&column(vec![roof]), f32::from(k) * 5.0);
            for s in &p.spheres {
                assert!(s.centre.y + s.radius <= 5.0 + 1e-3, "{k}: {s:?}");
            }
        }
    }

    #[test]
    fn a_column_with_a_narrow_foot_has_a_sphere_in_each_tenth_of_its_height() {
        let mut smoke = column(Vec::new());
        let [x, _, z] = smoke.foot;
        smoke.puffs = [(0.0, 2.0), (10.0, 2.0), (30.0, 16.0)]
            .into_iter()
            .zip(0u16..)
            .map(|((y, size), ordinal)| SmokePuff {
                ordinal,
                centre: [x, y, z],
                size,
            })
            .collect();
        smoke.size = 30.0;
        // Every tick of the loop; the top tenth is where the spheres shrink away.
        for tick in 0..200u16 {
            let p = smoke_particles(&smoke, f32::from(tick));
            for tenth in 0..9u8 {
                let (low, high) = (3.0 * f32::from(tenth), 3.0 * f32::from(tenth) + 3.0);
                assert!(
                    p.spheres
                        .iter()
                        .any(|s| s.centre.y >= low && s.centre.y < high + 0.25),
                    "tick {tick}: nothing from {low} to {high}"
                );
            }
        }
    }

    #[test]
    fn a_sphere_over_a_front_actor_goes_behind_it_and_looks_the_same() {
        let eye = Vec3::new(0.0, 0.0, 10.0);
        let front = [BlastSolid::aligned([-1.0, -1.0, -1.0], [1.0, 1.0, 1.0])];
        let reach = 3.0f32.sqrt();
        let sphere = |x: f32, z: f32, radius: f32| Sphere {
            kind: Kind::Fire,
            centre: Vec3::new(x, 0.0, z),
            radius,
            heat: 1.0,
            seed: 0,
            colour: None,
            opacity: 1.0,
        };
        // Over the box, beside it, already behind it and round the eye.
        let was = [
            sphere(0.0, 3.0, 2.0),
            sphere(9.0, 3.0, 2.0),
            sphere(0.0, -8.0, 2.0),
            sphere(0.0, 10.0, 2.0),
        ];
        let mut spheres = was;
        behind(&mut spheres, &front, eye);
        assert_eq!(spheres[1..], was[1..]);
        let (now, before) = (spheres[0], was[0]);
        let distance = |s: Sphere| (s.centre - eye).length();
        assert!(distance(now) - now.radius >= 10.0 + reach - 1e-3, "{now:?}");
        let angle = |s: Sphere| s.radius / distance(s);
        assert!((angle(now) - angle(before)).abs() < 1e-5, "{now:?}");
        let toward = |s: Sphere| (s.centre - eye).normalize();
        assert!(toward(now).distance(toward(before)) < 1e-5, "{now:?}");
    }

    /// A smoke sphere of radius 2 at `(x, 0, z)`.
    fn puff_at(x: f32, z: f32) -> Sphere {
        Sphere {
            kind: Kind::Smoke,
            centre: Vec3::new(x, 0.0, z),
            radius: 2.0,
            heat: 0.5,
            seed: 0,
            colour: None,
            opacity: 1.0,
        }
    }

    /// The box of an actor 2 m across round `(0, 0, z)`.
    fn box_at(z: f32) -> BlastSolid {
        BlastSolid::aligned([-1.0, -1.0, z - 1.0], [1.0, 1.0, z + 1.0])
    }

    #[test]
    fn smoke_over_an_earlier_actor_comes_in_front_of_it_and_looks_the_same() {
        let eye = Vec3::new(0.0, 0.0, 30.0);
        let mut smoke = column(Vec::new());
        smoke.earlier = vec![box_at(0.0)];
        // Behind the box, beside it and already in front of it.
        let was = [puff_at(0.0, -8.0), puff_at(20.0, -8.0), puff_at(0.0, 10.0)];
        for (radii, depth) in [(CARD_RADII, 0.0), (1.0, 1.0)] {
            let mut spheres = was;
            ahead(&mut spheres, &smoke, eye, radii, depth);
            assert_eq!(spheres[1..], was[1..]);
            let (now, before) = (spheres[0], was[0]);
            let distance = |s: Sphere| (s.centre - eye).length();
            // The box's near face is 29 m from the eye.
            assert!(
                (distance(now) + depth * now.radius - 29.0).abs() < 1e-3,
                "{now:?}"
            );
            let angle = |s: Sphere| s.radius / distance(s);
            assert!((angle(now) - angle(before)).abs() < 1e-5, "{now:?}");
            let toward = |s: Sphere| (s.centre - eye).normalize();
            assert!(toward(now).distance(toward(before)) < 1e-5, "{now:?}");
        }
    }

    #[test]
    fn smoke_stays_where_a_wall_a_later_actor_or_the_near_plane_says() {
        let eye = Vec3::new(0.0, 0.0, 30.0);
        let stays = |earlier: f32, later: Vec<BlastSolid>, sight: Vec<BlastSolid>| {
            let mut smoke = column(Vec::new());
            smoke.earlier = vec![box_at(earlier)];
            smoke.later = later;
            smoke.sight = sight;
            let mut spheres = [puff_at(0.0, -8.0)];
            ahead(&mut spheres, &smoke, eye, CARD_RADII, 0.0);
            spheres == [puff_at(0.0, -8.0)]
        };
        assert!(!stays(0.0, Vec::new(), Vec::new()));
        // A wall across the move; one behind the smoke does not count.
        assert!(stays(0.0, Vec::new(), vec![box_at(-4.0)]));
        assert!(!stays(0.0, Vec::new(), vec![box_at(-20.0)]));
        // A later actor the smoke is behind, and would come in front of.
        assert!(stays(0.0, vec![box_at(-4.0)], Vec::new()));
        // One nearer than the earlier actor keeps the smoke behind both.
        assert!(stays(0.0, vec![box_at(4.0)], Vec::new()));
        // A later actor the smoke already stands in front of.
        assert!(!stays(0.0, vec![box_at(-20.0)], Vec::new()));
        // An earlier actor whose near side is at the near plane.
        assert!(stays(29.0, Vec::new(), Vec::new()));
        // No earlier actor, as when the walk paints no actor for the column.
        let mut spheres = [puff_at(0.0, -8.0)];
        ahead(&mut spheres, &column(Vec::new()), eye, CARD_RADII, 0.0);
        assert_eq!(spheres, [puff_at(0.0, -8.0)]);
    }

    #[test]
    fn a_disc_that_steps_forward_keeps_its_place_in_the_draw_order() {
        let eye = Vec3::new(10.0, 2.0, 30.0);
        let mut smoke = column(Vec::new());
        let was = column_cards(&smoke, 40.0, eye, true);
        smoke.earlier = vec![BlastSolid::aligned([9.0, 0.0, -2.0], [11.0, 4.0, 0.0])];
        let now = column_cards(&smoke, 40.0, eye, true);
        let moved = |((_, a), (_, b)): &(&(f32, Sphere), &(f32, Sphere))| a != b;
        assert!(was.iter().zip(&now).filter(moved).count() > 1);
        assert!(
            was.iter()
                .zip(&now)
                .all(|(a, b)| a.0.to_bits() == b.0.to_bits())
        );
        // A free camera moves none.
        assert_eq!(column_cards(&smoke, 40.0, eye, false), was);
    }

    #[test]
    fn a_dust_disc_near_the_eye_fades_and_a_smoke_disc_does_not() {
        let disc = |radii: f32, colour: Option<u8>| Sphere {
            kind: Kind::Smoke,
            centre: Vec3::new(0.0, 0.0, -2.0 * radii),
            radius: 2.0,
            heat: 0.5,
            seed: 0,
            colour,
            opacity: 1.0,
        };
        let fade = |radii, colour| near_fade(&disc(radii, colour), Vec3::ZERO);
        assert!(fade(2.0, Some(91)) < 1e-6);
        assert!((fade(6.0, Some(91)) - 1.0).abs() < 1e-6);
        assert!((fade(2.0, None) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_column_without_puffs_draws_nothing() {
        let mut smoke = column(Vec::new());
        smoke.puffs.clear();
        assert_eq!(smoke_particles(&smoke, 50.0), Particles::default());
        assert_eq!(
            smoke_particles(&column(Vec::new()), f32::NAN),
            Particles::default()
        );
    }
}
