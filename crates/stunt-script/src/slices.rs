//! The slices of a planned film: what each holds, and the variables it sets.

#![expect(
    clippy::indexing_slicing,
    reason = "objects, shots and rigs are looked up by indices and names the plan made"
)]

use std::collections::BTreeSet;

use stunt_core::flm::{
    Create, FlmError, Interp, Op, SIF_ANIMATES, SIF_DRAW, SIF_EXISTS, SIF_MOVES, SIF_ROTATES,
    SIF_SHADOW, Slice,
};

use crate::build::{Film, Thing, curve, seconds, ticks, written};
use crate::curve::Curve;
use crate::model::{Scene, Script, trailing_id};
use crate::pose::{Angles, Pose, binary_angle, pose, to_fixed, to_words, word};
use crate::slots::Slots;
use crate::time::{Time, Value};

/// Ticks between slices where nothing starts or stops.
const STEP: i64 = 5;
const EXPLOSION_RATE: i64 = 2048;
const MAX_OBJ: u8 = 64;
/// The most the propeller's variable may hold before whole turns are taken off.
const SPIN_WRAP: i64 = 65_280;
/// The propeller's default turn, in 256ths a tick.
const SPIN_RATE: i64 = 24;
const TURN: i64 = 65_536;
const VAR_SPIN: u8 = 10;
const VAR_GEAR: u8 = 12;
const VAR_SUN: u8 = 13;
const VAR_BRIGHTNESS: u8 = 14;
const VAR_COLOUR: u8 = 15;
const CAMERA_FLAGS: u8 = SIF_EXISTS | SIF_MOVES | SIF_ROTATES;
const MOVING_FLAGS: u8 = SIF_EXISTS | SIF_DRAW | SIF_SHADOW | SIF_MOVES | SIF_ROTATES;
const STILL_FLAGS: u8 = SIF_EXISTS | SIF_DRAW | SIF_SHADOW;
const EXPLOSION_FLAGS: u8 = SIF_EXISTS | SIF_DRAW | SIF_ANIMATES;
const BULLET_SHAPE: u16 = 0x101;

/// The values of a scene, as its variables hold them.
struct Values {
    brightness: Option<Curve<1>>,
    colour: Option<Curve<1>>,
    gear: Option<Curve<1>>,
    /// The sun's binary angle at each tick, before the modulo.
    sun: Vec<i64>,
    /// The propeller's angle in 256ths at each tick.
    spin: Vec<i64>,
    /// Ticks at which whole turns come off the propeller's word, and what is off after each.
    wraps: Vec<(i64, i64)>,
}

fn at_tick(values: &[i64], t: i64) -> i64 {
    let i = usize::try_from(t)
        .unwrap_or(0)
        .min(values.len().saturating_sub(1));
    values.get(i).copied().unwrap_or(0)
}

/// `value` as a variable's word, clamped to the word's range.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to the word's range"
)]
fn clamped(value: f64) -> u16 {
    value.round().clamp(0.0, 65_535.0) as u16
}

/// Whether the sun's word starts or stops something at `t`: it reaches, leaves or passes a
/// multiple of a turn.
fn sun_event(sun: &[i64], t: i64) -> bool {
    let here = at_tick(sun, t);
    let before = at_tick(sun, t - 1);
    if here % TURN == 0 {
        return before != here || at_tick(sun, t + 1) != here;
    }
    before % TURN != 0 && before.div_euclid(TURN) != here.div_euclid(TURN)
}

impl Values {
    fn new(scene: &Scene, length: i64) -> Self {
        let of = |value: &Option<Value>| value.as_ref().map(|v| curve(scene, v));
        let sun = of(&scene.sun);
        let spin = of(&scene.spin);
        let sun: Vec<i64> = (0..=length)
            .map(|t| {
                sun.as_ref()
                    .map_or(0, |c| binary_angle(c.at(seconds(t))[0]))
            })
            .collect();
        let spin: Vec<i64> = (0..=length)
            .map(|t| {
                spin.as_ref().map_or(SPIN_RATE * t, |c| {
                    binary_angle(c.at(seconds(t))[0]).div_euclid(256)
                })
            })
            .collect();
        let turns = |raw: i64| raw.div_euclid(256) * 256;
        let mut base = turns(at_tick(&spin, 0));
        let mut wraps = vec![(0, base)];
        for t in 0..length {
            if at_tick(&spin, t + 1) - base > SPIN_WRAP {
                base = turns(at_tick(&spin, t));
                wraps.push((t, base));
            }
        }
        Self {
            brightness: of(&scene.brightness),
            colour: of(&scene.colour),
            gear: of(&scene.gear),
            sun,
            spin,
            wraps,
        }
    }

    /// Whole turns off the propeller's word at `t`, before or after any wrap there.
    fn base(&self, t: i64, after: bool) -> i64 {
        self.wraps
            .iter()
            .rev()
            .find(|&&(at, _)| at == 0 || at < t || (after && at == t))
            .map_or(0, |&(_, base)| base)
    }

    fn spin_word(&self, t: i64, after: bool) -> u16 {
        u16::try_from(at_tick(&self.spin, t) - self.base(t, after)).unwrap_or(0)
    }

    /// The sun's word at `t`. On a multiple of a turn, or between two, the player's unsigned
    /// blend needs the end of the side the neighbouring tick is on.
    fn sun_word(&self, t: i64, side: Side) -> u16 {
        let here = at_tick(&self.sun, t);
        let next = match side {
            Side::Closing => t - 1,
            Side::Opening => t + 1,
            Side::Between => t,
        };
        let beside = at_tick(&self.sun, next);
        if here % TURN == 0 {
            return if beside < here { u16::MAX } else { 0 };
        }
        if side == Side::Closing
            && beside % TURN != 0
            && beside.div_euclid(TURN) != here.div_euclid(TURN)
        {
            return if beside < here { u16::MAX } else { 0 };
        }
        word(here)
    }
}

/// Which way a slice faces at its tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// The state just before a boundary.
    Closing,
    /// The state just after it.
    Opening,
    /// A slice where nothing starts or stops.
    Between,
}

struct Writer<'f, 'a> {
    film: &'f mut Film<'a>,
    slots: Slots,
    slices: Vec<Slice>,
    /// The film tick of the last slice.
    previous: i64,
    /// Whether a caption is showing.
    caption: bool,
    /// The number of the next shot.
    view: usize,
}

impl Writer<'_, '_> {
    fn run(&mut self) -> Result<(), FlmError> {
        let mut ending: Vec<usize> = Vec::new();
        for n in 0..self.film.scenes.len() {
            ending = self.scene(n, ending)?;
        }
        Ok(())
    }

    /// Writes scene `n`, from the opening slice at its start to the closing slice at its end.
    /// `ended` holds what the scene before left, for the first slice to destroy; the same is
    /// returned for this one.
    fn scene(&mut self, n: usize, mut ended: Vec<usize>) -> Result<Vec<usize>, FlmError> {
        let plan = &self.film.scenes[n];
        let (start, length, scene) = (plan.start, plan.length, plan.scene);
        let first_view = self.view;
        self.view += plan.shots.len();
        let values = Values::new(scene, length);

        let mine: Vec<usize> = {
            let mut mine: Vec<usize> = (0..self.film.objects.len())
                .filter(|&i| {
                    let o = &self.film.objects[i];
                    (start..start + length).contains(&o.start)
                })
                .collect();
            mine.sort_by_key(|&i| self.film.objects[i].start);
            mine
        };

        let mut boundaries: BTreeSet<i64> = BTreeSet::from([0, length]);
        for &i in &mine {
            let o = &self.film.objects[i];
            boundaries.extend([o.start - start, o.end - start]);
        }
        boundaries.extend(plan.shots.iter().map(|s| s.start - start));
        let event = |t: &Time| ticks(written(scene, t));
        boundaries.extend(scene.sounds.iter().map(|(t, _)| event(t)));
        boundaries.extend(scene.captions.iter().map(|c| event(&c.t)));
        boundaries.extend(values.wraps.iter().skip(1).map(|w| w.0));
        boundaries.extend((0..=length).filter(|&t| sun_event(&values.sun, t)));

        let mut all = boundaries.clone();
        all.extend((0..length).step_by(usize::try_from(STEP).unwrap_or(1)));
        let rows = [
            &scene.brightness,
            &scene.colour,
            &scene.sun,
            &scene.gear,
            &scene.spin,
        ]
        .into_iter()
        .flatten()
        .chain(scene.cameras.values().filter_map(|c| c.zoom.as_ref()));
        for value in rows {
            if let Value::Rows(rows) = value {
                all.extend(
                    rows.iter()
                        .map(|(t, _)| event(t))
                        .filter(|t| (0..=length).contains(t)),
                );
            }
        }

        let mut live: Vec<usize> = Vec::new();
        let mut entering = mine.iter().copied().peekable();
        for &t in &all {
            let at = start + t;
            let boundary = boundaries.contains(&t);
            if t > 0 {
                let side = if boundary {
                    Side::Closing
                } else {
                    Side::Between
                };
                let mut ops = Vec::new();
                self.states(n, t, &live, &mut ops);
                self.variables(n, first_view, t, side, &values, &mut ops);
                self.push(at, ops)?;
            }
            if !boundary || t == length {
                continue;
            }

            let mut ops = Vec::new();
            if self.slices.is_empty() {
                ops.push(Op::MaxObj(MAX_OBJ));
            }
            ended.extend(
                live.iter()
                    .copied()
                    .filter(|&i| self.film.objects[i].end == at),
            );
            live.retain(|&i| self.film.objects[i].end != at);
            for i in ended.drain(..) {
                let slot = self.slots.lives[i];
                if matches!(self.film.objects[i].thing, Thing::Explosion { .. }) {
                    // A create leaves the animate word, which the next thing here would show.
                    ops.push(Op::Interp(Interp {
                        slot,
                        position: None,
                        rotation: None,
                        animate: Some(0),
                    }));
                }
                ops.push(Op::Create(Create::new(slot, 0)));
            }
            while let Some(i) = entering.next_if(|&i| self.film.objects[i].start == at) {
                ops.push(Op::Create(self.create(n, t, i)));
                live.push(i);
            }
            self.states(n, t, &live, &mut ops);
            self.events(n, first_view, t, &mut ops);
            self.variables(n, first_view, t, Side::Opening, &values, &mut ops);
            self.push(at, ops)?;
        }
        Ok(live)
    }

    fn push(&mut self, at: i64, ops: Vec<Op>) -> Result<(), FlmError> {
        let mut slice = Slice::new(u8::try_from(at - self.previous).unwrap_or(u8::MAX))?;
        *slice.ops_mut() = ops;
        self.previous = at;
        self.slices.push(slice);
        Ok(())
    }

    /// Where thing `i` of scene `n` is at the scene's tick `t`.
    fn place(&mut self, n: usize, t: i64, i: usize) -> Pose {
        let plan = &self.film.scenes[n];
        let object = &self.film.objects[i];
        let now = seconds(t);
        let (found, what): (Pose, Option<(&str, &str)>) = match object.thing {
            Thing::Actor { name, .. } => (
                pose(&plan.actors[name], now, &plan.actors),
                Some(("actor", name)),
            ),
            Thing::Camera(name) => (
                pose(&plan.cameras[name], now, &plan.actors),
                Some(("camera", name)),
            ),
            Thing::Bullet {
                from,
                velocity,
                angles,
            } => (
                Pose {
                    at: from + velocity * seconds(plan.start + t - object.start),
                    angles,
                },
                None,
            ),
            Thing::Explosion { at, .. } => (
                Pose {
                    at,
                    angles: Angles::default(),
                },
                None,
            ),
        };
        let scene = plan.name;
        self.film.in_range(found.at, || match what {
            Some((kind, name)) => format!("scene {scene}, {kind} {name}"),
            None => format!("scene {scene}, guns"),
        });
        found
    }

    fn create(&mut self, n: usize, t: i64, i: usize) -> Create {
        let (flags, shape) = match self.film.objects[i].thing {
            Thing::Actor { shape, still, .. } => {
                (if still { STILL_FLAGS } else { MOVING_FLAGS }, shape)
            }
            Thing::Camera(_) => (CAMERA_FLAGS, 0),
            Thing::Bullet { .. } => (MOVING_FLAGS, BULLET_SHAPE),
            Thing::Explosion { shape, .. } => (EXPLOSION_FLAGS, shape),
        };
        let mut create = Create::new(self.slots.lives[i], flags);
        if let Some(id) = &mut create.shape_id {
            *id = shape;
        }
        if create.position.is_some() || create.rotation.is_some() {
            let found = self.place(n, t, i);
            if let Some(position) = &mut create.position {
                *position = to_fixed(found.at);
            }
            // An explosion's words stay zero.
            if let Some(rotation) = &mut create.rotation
                && !matches!(self.film.objects[i].thing, Thing::Explosion { .. })
            {
                *rotation = to_words(found.angles);
            }
        }
        create
    }

    /// An `interp` for each thing in `live` that has a channel to drive.
    fn states(&mut self, n: usize, t: i64, live: &[usize], ops: &mut Vec<Op>) {
        for &i in live {
            let slot = self.slots.lives[i];
            let interp = match self.film.objects[i].thing {
                Thing::Actor { still: true, .. } => continue,
                Thing::Explosion { .. } => {
                    let age = self.film.scenes[n].start + t - self.film.objects[i].start;
                    let word = (age * EXPLOSION_RATE).clamp(0, i64::from(u16::MAX));
                    Interp {
                        slot,
                        position: None,
                        rotation: None,
                        animate: u16::try_from(word).ok(),
                    }
                }
                _ => {
                    let found = self.place(n, t, i);
                    Interp {
                        slot,
                        position: Some(to_fixed(found.at)),
                        rotation: Some(to_words(found.angles)),
                        animate: None,
                    }
                }
            };
            ops.push(Op::Interp(interp));
        }
    }

    /// The view, captions and sounds that change at tick `t` of scene `n`.
    fn events(&mut self, n: usize, first_view: usize, t: i64, ops: &mut Vec<Op>) {
        let plan = &self.film.scenes[n];
        let scene = plan.scene;
        for (k, shot) in plan.shots.iter().enumerate() {
            if shot.start == plan.start + t {
                ops.push(Op::ViewObj(self.slots.views[first_view + k]));
            }
        }
        if t == 0 && self.caption {
            ops.push(Op::CreditsClear);
            self.caption = false;
        }
        sounds(plan.script, scene, t, ops);
        for caption in &scene.captions {
            if ticks(written(scene, &caption.t)) != t {
                continue;
            }
            let line = |i: usize| {
                caption
                    .lines
                    .get(i)
                    .map_or_else(Vec::new, |l| l.clone().into_bytes())
            };
            self.caption = !caption.lines.is_empty();
            ops.push(if self.caption {
                Op::CreditsSet {
                    line1: line(0),
                    line2: line(1),
                }
            } else {
                Op::CreditsClear
            });
        }
    }

    fn variables(
        &mut self,
        n: usize,
        first_view: usize,
        t: i64,
        side: Side,
        values: &Values,
        ops: &mut Vec<Op>,
    ) {
        let plan = &self.film.scenes[n];
        let now = seconds(t);
        let value = |curve: &Option<Curve<1>>, otherwise: f64| {
            curve.as_ref().map_or(otherwise, |c| c.at(now)[0])
        };
        let mut set = |var: u8, value: u16| ops.push(Op::VarSet { var, value });
        set(VAR_SPIN, values.spin_word(t, side == Side::Opening));
        let gear = binary_angle(value(&values.gear, 0.0));
        set(VAR_GEAR, word(gear));
        set(VAR_SUN, values.sun_word(t, side));
        set(
            VAR_BRIGHTNESS,
            clamped(32_768.0 * value(&values.brightness, 1.0)),
        );
        set(VAR_COLOUR, clamped(32_768.0 * value(&values.colour, 1.0)));
        // The shot the slice belongs to: at a cut, the closing slice is still the old one's.
        let at = plan.start + t;
        let shot = plan.shots.iter().enumerate().find(|(_, s)| {
            if side == Side::Closing {
                s.start < at && at <= s.end
            } else {
                s.start <= at && at < s.end
            }
        });
        if let Some((k, shot)) = shot {
            let zoom = plan.zoom[shot.camera].at(now)[0];
            set(self.slots.views[first_view + k], clamped(8192.0 * zoom));
        }
    }
}

/// The sounds that start at tick `t` of `scene`.
fn sounds(script: &Script, scene: &Scene, t: i64, ops: &mut Vec<Op>) {
    for (time, name) in &scene.sounds {
        if ticks(written(scene, time)) != t {
            continue;
        }
        let Some(sound) = script.sounds.get(name) else {
            continue;
        };
        let gain = sound.gain.unwrap_or(1.0);
        let step: u8 = [0.22, 0.36, 0.6]
            .iter()
            .position(|g| (g - gain).abs() < 1e-9)
            .and_then(|i| u8::try_from(i).ok())
            .unwrap_or(3);
        let channel = if sound.channel == Some(1) { 0x10 } else { 0 };
        let looping = if sound.looping == Some(true) { 0x80 } else { 0 };
        ops.push(Op::Sound {
            arg1: (step << 2) | channel | looping,
            arg2: trailing_id(&sound.sample).unwrap_or(0),
        });
    }
}

/// The slices of `film`, whose things and shots have their `slots`.
pub(crate) fn slices(film: &mut Film<'_>, slots: Slots) -> Result<Vec<Slice>, FlmError> {
    let mut writer = Writer {
        film,
        slots,
        slices: Vec::new(),
        previous: 0,
        caption: false,
        view: 0,
    };
    writer.run()?;
    Ok(writer.slices)
}
