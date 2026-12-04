//! The modern look's particle explosions (#1719 spike): each explosion of a frame
//! ([`BlastDraw`]) as lit, noise-textured 3D spheres of fire and smoke and additive spark
//! streaks, drawn in true depth (`vs_modern_particle` in `mode13h.wgsl`).
//!
//! Everything is a pure function of the explosion's entry, so a tick renders the same alone or
//! inside a span (`[I4]`): each particle's draws come from a hash of its slot, its sprite's
//! ordinal and its index, and its place is closed-form in the age. The particles start from the
//! anchor lifted off the ground plane, fly only into the half-space above it, are held their
//! radius above it, and are pushed out of the solids round the anchor ([`BlastSolid`]), the
//! object that blows up excepted. Viewer-only, like the rest of the modern look: never scored or
//! stored (`docs/SPEC.md` `[I3]`).
//!
//! A spike: the variants are `DBG_` environment switches ([`Settings::from_env`]).

use glam::Vec3;
use stunt_core::scene::{BlastDraw, BlastSolid, DrawSource, SceneFrame, SpriteDraw};

use crate::pipeline::ParticlePipelines;

use crate::sprite_light::{SPRITE_LIGHT_GAIN, SPRITE_LIGHT_REACH, SPRITE_LIGHTS, SpriteLights};

/// What the spike draws (`DBG_PARTICLES`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// `off`: no particles, the cels as `main` draws them.
    Off,
    /// `spheres` (the default): smooth spheres, the explosion cels hidden.
    Spheres,
    /// `faceted`: faceted spheres, the cels hidden.
    Faceted,
    /// `spheres-over`: smooth spheres over the cels.
    SpheresOver,
    /// `only-fire`, `only-smoke`, `only-sparks`: one layer alone, the cels hidden.
    OnlyFire,
    OnlySmoke,
    OnlySparks,
}

/// The spike's switches, read once a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    pub(crate) mode: Mode,
    /// `DBG_PARTICLE_SOLIDS=off` clears it: no ground hold, lift or push-out.
    pub(crate) solids: bool,
    /// `DBG_PARTICLE_AGE=word` sets it: the age is the word, falling with it.
    pub(crate) age_word: bool,
    /// `DBG_PARTICLE_LIGHT=cel` sets it: the light is #1733's, keyed on the drawn cel.
    pub(crate) light_cel: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Spheres,
            solids: true,
            age_word: false,
            light_cel: false,
        }
    }
}

impl Settings {
    /// The switches from the environment.
    #[must_use]
    pub(crate) fn from_env() -> Self {
        let var = |name: &str| std::env::var(name).unwrap_or_default();
        let mode = match var("DBG_PARTICLES").as_str() {
            "off" => Mode::Off,
            "faceted" => Mode::Faceted,
            "spheres-over" => Mode::SpheresOver,
            "only-fire" => Mode::OnlyFire,
            "only-smoke" => Mode::OnlySmoke,
            "only-sparks" => Mode::OnlySparks,
            _ => Mode::Spheres,
        };
        Self {
            mode,
            solids: var("DBG_PARTICLE_SOLIDS") != "off",
            age_word: var("DBG_PARTICLE_AGE") == "word",
            light_cel: var("DBG_PARTICLE_LIGHT") == "cel" || mode == Mode::Off,
        }
    }

    /// Whether any particle is drawn.
    pub(crate) fn draws(self) -> bool {
        self.mode != Mode::Off
    }

    /// Whether the explosions' cels are hidden.
    pub(crate) fn hides_cels(self) -> bool {
        !matches!(self.mode, Mode::Off | Mode::SpheresOver)
    }

    /// Whether the spheres are faceted.
    pub(crate) fn faceted(self) -> bool {
        self.mode == Mode::Faceted
    }

    fn fire(self) -> bool {
        !matches!(self.mode, Mode::OnlySmoke | Mode::OnlySparks)
    }

    fn smoke(self) -> bool {
        !matches!(self.mode, Mode::OnlyFire | Mode::OnlySparks)
    }

    fn sparks(self) -> bool {
        !matches!(self.mode, Mode::OnlyFire | Mode::OnlySmoke)
    }
}

/// How many fire spheres, smoke spheres and sparks an explosion has.
const FIRE: u64 = 60;
const SMOKE: u64 = 30;
const SPARKS: u64 = 24;

/// The explosion's reach, as a share of its cel's side: the fire's spread is about this far.
const REACH: f32 = 0.45;

/// The share of #1733's full light a full fireball gives: the cels' explosion texels cover
/// about this share of their square.
const LIGHT_SHARE: f32 = 0.15;

/// The emitter's least height over the ground plane, as a share of the cel's side.
const LIFT: f32 = 0.25;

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
    /// Its opacity.
    pub(crate) alpha: f32,
    /// Its noise texture's seed.
    pub(crate) seed: u32,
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
    let source = match blast.source {
        DrawSource::Actor(id) => u64::from(id),
        DrawSource::ViewFacing(index) => (1 << 40) | index as u64,
        DrawSource::Origin => 2 << 40,
    };
    mix(source ^ (u64::from(blast.ordinal) << 48))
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

/// The explosion's frame: its emitter, the ground's unit normal, two axes along the ground and
/// its offset (`n . p` on the plane).
struct Frame {
    emitter: Vec3,
    up: Vec3,
    across: (Vec3, Vec3),
    offset: f32,
    solids: bool,
}

impl Frame {
    fn new(blast: &BlastDraw, solids: bool) -> Self {
        let up = Vec3::from_array(blast.ground.normal).normalize_or(Vec3::Y);
        let offset = blast.ground.offset;
        let mut emitter = Vec3::from_array(blast.centre);
        if solids {
            let floor = LIFT * blast.size;
            let height = up.dot(emitter) - offset;
            if height < floor {
                emitter += up * (floor - height);
            }
        }
        Self {
            emitter,
            up,
            across: basis(up),
            offset,
            solids,
        }
    }

    /// A unit direction at azimuth `turn` (0 to 1) whose share along `up` is `rise`.
    fn direction(&self, turn: f32, rise: f32) -> Vec3 {
        let angle = std::f32::consts::TAU * turn;
        let flat = (1.0 - rise * rise).max(0.0).sqrt();
        (self.across.0 * angle.cos() + self.across.1 * angle.sin()) * flat + self.up * rise
    }

    /// The share along `up` of a launch: into the half-space above the ground with the solid
    /// rules on, anywhere without them.
    fn rise(&self, draws: &mut Draws, lo: f32) -> f32 {
        if self.solids {
            draws.range(lo, 1.0)
        } else {
            draws.range(-1.0, 1.0)
        }
    }

    /// `p` held at least `radius` above the ground.
    fn above(&self, p: Vec3, radius: f32) -> Vec3 {
        let height = self.up.dot(p) - self.offset;
        if height < radius {
            p + self.up * (radius - height)
        } else {
            p
        }
    }
}

/// `centre` moved out of every solid grown by `radius`, then held `radius` above the ground;
/// three rounds, so a push out of one solid into another is undone.
fn settle(frame: &Frame, solids: &[BlastSolid], centre: Vec3, radius: f32) -> Vec3 {
    let mut p = centre;
    for _ in 0..3 {
        for solid in solids {
            p = Vec3::from_array(solid.push_out(p.to_array(), radius));
        }
        p = frame.above(p, radius);
    }
    p
}

/// The particles of `blast` at age `age` (0 to 1) under `settings`.
#[must_use]
pub(crate) fn particles(blast: &BlastDraw, age: f32, settings: Settings) -> Particles {
    let mut out = Particles::default();
    if age.is_nan() || age <= 0.0 || age >= 1.0 || blast.size <= 0.0 {
        return out;
    }
    let a = age;
    let frame = Frame::new(blast, settings.solids);
    let solids: &[BlastSolid] = if settings.solids { &blast.solids } else { &[] };
    let reach = REACH * blast.size;
    let key = key(blast);
    let least = 0.01 * blast.size;
    let mut sphere = |kind, centre: Vec3, radius: f32, heat, alpha, seed| {
        if radius < least || alpha <= 0.0 {
            return;
        }
        out.spheres.push(Sphere {
            kind,
            centre: if settings.solids {
                settle(&frame, solids, centre, radius)
            } else {
                centre
            },
            radius,
            heat,
            alpha,
            seed,
        });
    };
    if settings.fire() {
        // A burst slowing under drag and rising, swelling, cooling white to soot, and shrinking
        // by the square root of its fade.
        let fade = (a / 0.06).min(1.0) * (1.0 - ((a - 0.5) / 0.45).max(0.0)).max(0.0);
        for i in 0..FIRE {
            let mut d = Draws::new(key, 0, i);
            let dir = frame.direction(d.next(), frame.rise(&mut d, 0.05) * 0.75);
            let speed = d.range(0.15, 1.0).powf(0.7);
            let spread = reach * 0.85 * speed * ease((a / 0.6).min(1.0), 4.0);
            let lift = reach * 0.35 * a * a;
            let radius = reach * (0.14 + 0.26 * (a * 1.6).min(1.0)) * d.range(0.6, 1.2);
            let heat = (1.45 - 0.85 * a * d.range(0.7, 1.3) - 0.25 * speed).clamp(0.0, 1.0);
            let seed = d.seed();
            sphere(
                Kind::Fire,
                frame.emitter + dir * spread + frame.up * lift,
                radius * 0.8 * fade.sqrt(),
                heat,
                1.0,
                seed,
            );
        }
    }
    if settings.smoke() {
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
            let spread = reach * 0.7 * speed * ease((t / 0.7).min(1.0), 3.0);
            let lift = reach * (0.2 + 1.1 * t) * t;
            let radius = reach * (0.2 + 0.6 * t) * size * 0.6;
            let grow = (t / 0.1).min(1.0);
            sphere(
                Kind::Smoke,
                frame.emitter + dir * spread + frame.up * lift,
                radius * grow * out_fade.sqrt(),
                grey,
                1.0,
                seed,
            );
        }
    }
    if settings.sparks() {
        // Ballistic, gone by an age of 0.25 to 0.5.
        for i in 0..SPARKS {
            let mut d = Draws::new(key, 2, i);
            let dir = frame.direction(d.next(), frame.rise(&mut d, 0.2));
            let speed = reach * d.range(1.4, 2.6) * 1.2;
            let life = d.range(0.25, 0.5);
            let alpha = (1.0 - a / life).clamp(0.0, 1.0) * (a / 0.03).min(1.0);
            if alpha <= 0.0 {
                continue;
            }
            let at = |t: f32| {
                let p = frame.emitter + dir * speed * t - frame.up * (reach * 3.2 * t * t);
                if frame.solids { frame.above(p, 0.0) } else { p }
            };
            out.sparks.push(Spark {
                from: at((a - 0.035).max(0.0)),
                to: at(a),
                width: reach * 0.035,
                alpha,
            });
        }
    }
    out
}

/// The age `blast` is drawn at under `settings`.
#[must_use]
pub(crate) fn age(blast: &BlastDraw, settings: Settings) -> f32 {
    if settings.age_word {
        f32::from(blast.word) / 65536.0
    } else {
        blast.age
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
/// distance from `eye` kept, as `sprite_lights` keeps them.
#[must_use]
pub(crate) fn particle_lights(blasts: &[(f32, &Particles)], eye: Vec3) -> SpriteLights {
    let mut lit: Vec<(f32, Vec3, f32, [f32; 3])> = blasts
        .iter()
        .filter_map(|&(size, particles)| {
            let reach = REACH * size;
            let mut weight = 0.0;
            let mut at = Vec3::ZERO;
            let mut heat = 0.0;
            for s in particles.spheres.iter().filter(|s| s.kind == Kind::Fire) {
                let w = s.heat * s.alpha * s.radius * s.radius;
                weight += w;
                at += s.centre * w;
                heat += s.heat * w;
            }
            if weight <= 0.0 || reach <= 0.0 {
                return None;
            }
            let share = LIGHT_SHARE * (weight / (2.0 * reach * reach)).min(1.0);
            let colour = fire_ramp(heat / weight);
            let luma = (0.299 * colour[0] + 0.587 * colour[1] + 0.114 * colour[2]).max(1e-4);
            let strength = SPRITE_LIGHT_GAIN * share;
            let at = at / weight - eye;
            let rank = strength / at.length().max(1.0);
            Some((
                rank,
                at,
                SPRITE_LIGHT_REACH * size,
                colour.map(|c| c / luma * strength),
            ))
        })
        .collect();
    lit.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut lights = [[0.0; 4]; 2 * SPRITE_LIGHTS];
    for ([place, colour], (_, at, reach, [r, g, b])) in
        lights.as_chunks_mut::<2>().0.iter_mut().zip(lit)
    {
        *place = [at.x, at.y, at.z, reach];
        *colour = [r, g, b, 0.0];
    }
    lights
}

/// The lights of `a` and `b` together, the strongest for their distance from the eye kept, a tie
/// to `a`'s.
#[must_use]
pub(crate) fn merge_lights(a: &SpriteLights, b: &SpriteLights) -> SpriteLights {
    let mut all: Vec<(f32, [[f32; 4]; 2])> = [a, b]
        .into_iter()
        .flat_map(|lights| lights.as_chunks::<2>().0.iter().copied())
        .filter(|[place, _]| place[3] > 0.0)
        .map(|[place, colour]| {
            let distance = Vec3::new(place[0], place[1], place[2]).length().max(1.0);
            (
                (colour[0] + colour[1] + colour[2]) / distance,
                [place, colour],
            )
        })
        .collect();
    all.sort_by(|x, y| y.0.total_cmp(&x.0));
    let mut lights = [[0.0; 4]; 2 * SPRITE_LIGHTS];
    for (slot, (_, light)) in lights.as_chunks_mut::<2>().0.iter_mut().zip(all) {
        *slot = light;
    }
    lights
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
    /// x: heat (fire) or grey (smoke); y: opacity; z: the palette's fade; w unused.
    pub(crate) look: [f32; 4],
    /// x: the noise seed; y: 0 fire, 1 smoke; z: the plane's layer id; w: the smoke's palette
    /// index.
    pub(crate) info: [u32; 4],
}

/// One spark as `vs_modern_spark` reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct SparkInstance {
    /// Its eye-relative tail, then its width.
    pub(crate) from_width: [f32; 4],
    /// Its eye-relative head, then its opacity times the palette's fade.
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
            let capacity = needed.next_power_of_two().max(self.capacity * 2);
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

/// The palette grey smoke takes: the entry outside the sky's with the least chroma and a luma
/// nearest 0.45 under the day palette, and that luma.
fn smoke_grey(day: &[(u8, u8, u8); 256]) -> (u8, f32) {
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
    let index = (1..=223u8)
        .min_by(|&a, &b| score(a).total_cmp(&score(b)))
        .unwrap_or(1);
    let colour = day.get(usize::from(index)).copied().unwrap_or_default();
    (index, measure(colour).1)
}

/// A scene's particle state on the GPU: the switches, the sphere mesh and each frame's
/// instances.
#[derive(Debug)]
pub(crate) struct ParticleGpu {
    settings: Settings,
    mesh: GrowBuffer,
    mesh_count: u32,
    spheres: GrowBuffer,
    sphere_count: u32,
    sparks: GrowBuffer,
    spark_count: u32,
    smoke_index: u8,
    day_luma: f32,
}

impl ParticleGpu {
    /// The switches from the environment and the sphere mesh they pick, uploaded.
    #[must_use]
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let settings = Settings::from_env();
        let mesh = if settings.faceted() {
            icosphere(1, true)
        } else {
            icosphere(2, false)
        };
        let mut buffer = GrowBuffer::default();
        buffer.write(
            device,
            queue,
            "stunt_particle_sphere_mesh",
            bytemuck::cast_slice(&mesh),
        );
        let day = stunt_core::contracts::PaletteControls::default().film_palette();
        let (smoke_index, day_luma) = smoke_grey(&day);
        Self {
            settings,
            mesh: buffer,
            mesh_count: u32::try_from(mesh.len()).unwrap_or(0),
            spheres: GrowBuffer::default(),
            sphere_count: 0,
            sparks: GrowBuffer::default(),
            spark_count: 0,
            smoke_index,
            day_luma,
        }
    }

    /// Whether `sprite`'s cel is an explosion's that the particles replace.
    #[must_use]
    pub(crate) fn hides(&self, frame: &SceneFrame, sprite: &SpriteDraw) -> bool {
        self.settings.hides_cels()
            && frame.blasts.iter().any(|blast| {
                blast.actor == sprite.actor
                    && blast.image_id == Some(sprite.image_id)
                    && blast.centre.map(f32::to_bits) == sprite.centre.map(f32::to_bits)
            })
    }

    /// Makes and uploads `frame`'s particles seen from `eye`, and returns their lights unless
    /// the cels keep theirs (`DBG_PARTICLE_LIGHT=cel`, or no particles).
    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &SceneFrame,
        eye: Vec3,
    ) -> Option<SpriteLights> {
        self.sphere_count = 0;
        self.spark_count = 0;
        if !self.settings.draws() {
            return None;
        }
        let made: Vec<(&BlastDraw, Particles)> = frame
            .blasts
            .iter()
            .map(|blast| {
                (
                    blast,
                    particles(blast, age(blast, self.settings), self.settings),
                )
            })
            .collect();
        let palette = frame.palette.film_palette();
        let (r, g, b) = palette
            .get(usize::from(self.smoke_index))
            .copied()
            .unwrap_or_default();
        let luma = 0.299 * f32::from(r) / 255.0
            + 0.587 * f32::from(g) / 255.0
            + 0.114 * f32::from(b) / 255.0;
        let fade = if self.day_luma > 0.0 {
            (luma / self.day_luma).clamp(0.0, 1.5)
        } else {
            1.0
        };
        // Far to near, so a fading sphere covers the ones behind it.
        let mut spheres: Vec<(f32, SphereInstance)> = made
            .iter()
            .flat_map(|(blast, p)| {
                let layer = crate::pipeline::LAYER_FIRST_ACTOR
                    + u32::try_from(blast.actor).unwrap_or(u32::MAX - 16);
                p.spheres.iter().map(move |s| (layer, s))
            })
            .map(|(layer, s)| {
                let at = s.centre - eye;
                (
                    at.length(),
                    SphereInstance {
                        centre_radius: [at.x, at.y, at.z, s.radius],
                        look: [s.heat, s.alpha, fade, 0.0],
                        info: [
                            s.seed,
                            u32::from(s.kind == Kind::Smoke),
                            layer,
                            u32::from(self.smoke_index),
                        ],
                    },
                )
            })
            .collect();
        spheres.sort_by(|a, b| b.0.total_cmp(&a.0));
        let spheres: Vec<SphereInstance> = spheres.into_iter().map(|(_, s)| s).collect();
        let sparks: Vec<SparkInstance> = made
            .iter()
            .flat_map(|(_, p)| &p.sparks)
            .map(|s| {
                let (from, to) = (s.from - eye, s.to - eye);
                SparkInstance {
                    from_width: [from.x, from.y, from.z, s.width],
                    to_alpha: [to.x, to.y, to.z, s.alpha * fade.min(1.0)],
                }
            })
            .collect();
        self.spheres.write(
            device,
            queue,
            "stunt_particle_spheres",
            bytemuck::cast_slice(&spheres),
        );
        self.sparks.write(
            device,
            queue,
            "stunt_particle_sparks",
            bytemuck::cast_slice(&sparks),
        );
        self.sphere_count = u32::try_from(spheres.len()).unwrap_or(0);
        self.spark_count = u32::try_from(sparks.len()).unwrap_or(0);
        (!self.settings.light_cel).then(|| {
            let lit: Vec<(f32, &Particles)> =
                made.iter().map(|(blast, p)| (blast.size, p)).collect();
            particle_lights(&lit, eye)
        })
    }

    /// Encodes the frame's spheres, then its sparks, through `pipelines`; the pass has the
    /// camera and palette groups bound.
    pub(crate) fn draw(&self, rpass: &mut wgpu::RenderPass<'_>, pipelines: &ParticlePipelines) {
        if let (Some(mesh), Some(spheres)) = (&self.mesh.buffer, &self.spheres.buffer)
            && self.sphere_count > 0
        {
            rpass.set_pipeline(&pipelines.spheres);
            rpass.set_vertex_buffer(0, mesh.slice(..));
            rpass.set_vertex_buffer(1, spheres.slice(..));
            rpass.draw(0..self.mesh_count, 0..self.sphere_count);
        }
        if let Some(sparks) = &self.sparks.buffer
            && self.spark_count > 0
        {
            rpass.set_pipeline(&pipelines.sparks);
            rpass.set_vertex_buffer(0, sparks.slice(..));
            rpass.draw(0..4, 0..self.spark_count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::world::GroundPlane;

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
            ground: GroundPlane::LEVEL_ZERO,
            solids,
        }
    }

    #[test]
    fn the_same_explosion_gives_the_same_particles_and_another_slot_others() {
        let settings = Settings::default();
        let a = particles(&blast(Vec::new()), 0.4, settings);
        assert_eq!(a, particles(&blast(Vec::new()), 0.4, settings));
        let mut other = blast(Vec::new());
        other.source = DrawSource::Actor(12);
        assert_ne!(a, particles(&other, 0.4, settings));
        assert!(!a.spheres.is_empty() && !a.sparks.is_empty());
    }

    #[test]
    fn spheres_stay_above_the_ground_and_out_of_the_solids() {
        // A wall beside the anchor and a box over it, as INTRO's nearby actors are.
        let solids = vec![
            BlastSolid::aligned([12.0, 0.0, -10.0], [13.0, 6.0, 0.0]),
            BlastSolid::aligned([6.0, 0.0, -7.0], [8.0, 2.0, -3.0]),
        ];
        let settings = Settings::default();
        for age in [0.05, 0.2, 0.4, 0.6, 0.8, 0.95] {
            let p = particles(&blast(solids.clone()), age, settings);
            for s in &p.spheres {
                assert!(
                    s.centre.y >= s.radius - 1e-4,
                    "{age}: {s:?} under the ground"
                );
                for solid in &solids {
                    assert!(
                        solid.distance(s.centre.to_array()) >= s.radius - 1e-3,
                        "{age}: {s:?} in {solid:?}"
                    );
                }
            }
            for s in &p.sparks {
                assert!(s.to.y >= -1e-4 && s.from.y >= -1e-4, "{age}: {s:?}");
            }
        }
        // Without the rules some sphere sinks into the ground.
        let off = Settings {
            solids: false,
            ..settings
        };
        let p = particles(&blast(solids), 0.4, off);
        assert!(p.spheres.iter().any(|s| s.centre.y < s.radius));
    }

    #[test]
    fn nothing_is_drawn_before_or_after_the_explosion() {
        let settings = Settings::default();
        assert_eq!(
            particles(&blast(Vec::new()), 0.0, settings),
            Particles::default()
        );
        assert_eq!(
            particles(&blast(Vec::new()), 1.0, settings),
            Particles::default()
        );
    }

    #[test]
    fn the_icospheres_are_closed_and_wound_outward() {
        for (levels, faceted, count) in [(2, false, 320), (1, true, 80)] {
            let mesh = icosphere(levels, faceted);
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
        let settings = Settings::default();
        let early = particles(&blast(Vec::new()), 0.3, settings);
        let late = particles(&blast(Vec::new()), 0.92, settings);
        let strength = |p: &Particles| {
            let lights = particle_lights(&[(8.0, p)], Vec3::ZERO);
            let [r, g, b, _] = lights[1];
            (
                Vec3::from_array([lights[0][0], lights[0][1], lights[0][2]]),
                r + g + b,
            )
        };
        let (at, early_strength) = strength(&early);
        assert!((at - Vec3::new(10.0, 0.3, -5.0)).length() < 8.0, "{at}");
        assert!(early_strength > strength(&late).1);
    }
}
