//! A film as a script (`docs/film-script.md`, "Exporting").
//!
//! A film holds positions, so what was meant is worked out: scenes and shots, which objects
//! are one actor, paths through few rows, and what rides, follows or watches what.
#![expect(
    clippy::indexing_slicing,
    reason = "states, lives and ticks are looked up by numbers the walk made"
)]

mod fit;
mod names;
mod relate;
mod scenes;
mod states;

use std::collections::{BTreeMap, BTreeSet};

use glam::DVec3;
use stunt_core::flm::FlmDocument;

use self::fit::{Sample, round, seconds, value};
use self::names::{CastNames, Places, SoundNames, marks};
use self::relate::{Cast, Lens, relate};
use self::scenes::{BULLET, EXPLOSIONS, Film, Life, SMOKE, sets_unknown, walk};
use self::states::{State, VAR_BRIGHTNESS, VAR_COLOUR, VAR_GEAR, VAR_SPIN, VAR_SUN, read};
use crate::build::{BULLET_LIFE, EXPLOSION_LIFE, ticks};
use crate::check::{LIMIT, Names};
use crate::load::FORMAT_VERSION;
use crate::model::{Caption, Explosion, Gun, PathRow, Scene, Script};
use crate::time::{Time, Value};

/// Metres a bullet is first seen within of the actor that fired it.
const MUZZLE: f64 = 6.0;
/// Ticks between bullets of one burst, at most.
const BURST: i64 = 40;
/// Things at once a build finds slots for, with a few to spare for cameras inside actors.
const AT_ONCE: usize = 60;

/// A film as a script.
#[derive(Clone, Debug)]
pub struct Export {
    /// The script, which [`crate::check`] has no error for.
    pub script: Script,
    /// Comment lines for each scene, by its name.
    pub notes: BTreeMap<String, Vec<String>>,
    /// What the script could not hold, one line each, such as "12 smoke columns".
    pub dropped: Vec<String>,
}

/// Why a film did not export.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ExportError {
    /// Nothing in the film happens.
    #[error("the film has no slices")]
    NoSlices,
    /// Longer than a build writes.
    #[error("the film is over an hour long")]
    TooLong,
}

/// The longest film a build writes, an hour, in ticks.
const LONGEST_TICKS: i64 = 180_000;

/// What could not be held, counted.
#[derive(Default)]
struct Dropped {
    counts: BTreeMap<(u8, &'static str, &'static str), usize>,
}

impl Dropped {
    fn add(&mut self, order: u8, one: &'static str, many: &'static str, n: usize) {
        if n > 0 {
            *self.counts.entry((order, one, many)).or_default() += n;
        }
    }

    fn lines(&self) -> Vec<String> {
        self.counts
            .iter()
            .map(|(&(_, one, many), &n)| format!("{n} {}", if n == 1 { one } else { many }))
            .collect()
    }
}

/// Everything the scenes add to as they are written.
#[derive(Default)]
struct Writer {
    cast: CastNames,
    sounds: SoundNames,
    places: Places,
    dropped: Dropped,
    /// The caption showing at the scene being written.
    caption: Option<Vec<String>>,
}

/// The state that holds at film tick `t`, and the next with how far towards it `t` is.
fn states_at(states: &[State], t: i64) -> (&State, &State, f64) {
    let next = states.partition_point(|s| s.tick <= t);
    let here = &states[next.saturating_sub(1)];
    let after = states.get(next).unwrap_or(here);
    #[expect(
        clippy::cast_precision_loss,
        reason = "a slice lasts at most 127 ticks"
    )]
    let s = if after.tick > here.tick {
        (t - here.tick).max(0) as f64 / (after.tick - here.tick) as f64
    } else {
        0.0
    };
    (here, after, s)
}

/// Variable `var` at every tick of the scene, blended as the player blends it.
fn variable(states: &[State], start: i64, length: i64, var: usize) -> Vec<f64> {
    (0..=length)
        .map(|t| {
            let (here, after, s) = states_at(states, start + t);
            let (a, b) = (f64::from(here.vars[var]), f64::from(after.vars[var]));
            a + (b - a) * s
        })
        .collect()
}

fn samples(values: &[f64], allow: impl Fn(f64) -> f64) -> Vec<Sample<1>> {
    (0..)
        .zip(values)
        .map(|(tick, &v)| Sample {
            tick,
            value: [v],
            allow: allow(v),
        })
        .collect()
}

/// Brings `values` within `low..=high`, counting the value when any was outside.
fn within(values: &mut [f64], low: f64, high: f64, dropped: &mut Dropped) {
    let mut outside = false;
    for v in values {
        outside |= *v < low - 0.005 || *v > high + 0.005;
        *v = v.clamp(low, high);
    }
    dropped.add(
        8,
        "value brought within its range",
        "values brought within their ranges",
        usize::from(outside),
    );
}

/// The sun's angle, unwrapped by the nearest turn at each instant, and shifted to fit.
fn sun(states: &[State], start: i64, length: i64, dropped: &mut Dropped) -> Option<Value> {
    let mut shift = 0.0;
    let mut values: Vec<f64> = Vec::new();
    let mut previous: Option<f64> = None;
    for (t, raw) in (0..).zip(variable(states, start, length, VAR_SUN)) {
        let degrees = raw * 360.0 / 65536.0;
        let instant = states_at(states, start + t).0.instant;
        if let Some(before) = previous
            && instant
        {
            shift += ((before - degrees - shift) / 360.0).round() * 360.0;
        }
        previous = Some(degrees + shift);
        values.push(degrees + shift);
    }
    // Whole turns that keep it in range and start it nearest 0.
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let first = values.first().copied().unwrap_or(0.0);
    let turns = [-2.0, -1.0, 0.0, 1.0, 2.0, 3.0, -3.0]
        .map(|k: f64| k * 360.0 - (first / 360.0).round() * 360.0)
        .into_iter()
        .filter(|o| low + o >= -360.0 && high + o <= 360.0)
        .min_by(|a, b| (first + a).abs().total_cmp(&(first + b).abs()));
    let offset = turns.unwrap_or_else(|| -(first / 360.0).round() * 360.0);
    for v in &mut values {
        *v += offset;
    }
    within(&mut values, -360.0, 360.0, dropped);
    value(&samples(&values, |_| 7.2), 0.0)
}

/// The propeller's angle, never falling; `None` when it turns at the default rate.
fn spin(states: &[State], start: i64, length: i64, dropped: &mut Dropped) -> Option<Value> {
    let raw = variable(states, start, length, VAR_SPIN);
    let mut turned = raw.first().copied().unwrap_or(0.0).rem_euclid(256.0);
    let mut units = vec![turned];
    let mut clamped = false;
    for pair in raw.windows(2) {
        let [a, b] = pair else { continue };
        let mut step = b - a;
        if step < 0.0 {
            step = step.rem_euclid(256.0);
        }
        // 36,000 degrees a second is 512 of the variable's 256ths a tick; one less leaves
        // room for the rows' rounding.
        clamped |= step > 511.0;
        turned += step.min(511.0);
        units.push(turned);
    }
    dropped.add(
        8,
        "value brought within its range",
        "values brought within their ranges",
        usize::from(clamped),
    );
    let degrees: Vec<f64> = units.iter().map(|u| u * 360.0 / 256.0).collect();
    let first = degrees.first().copied().unwrap_or(0.0);
    #[expect(clippy::cast_precision_loss, reason = "a scene's ticks are small")]
    let default = degrees
        .iter()
        .enumerate()
        .all(|(t, d)| (d - first - 33.75 * t as f64).abs() <= 18.0);
    if default {
        return None;
    }
    value(&samples(&degrees, |_| 18.0), f64::INFINITY)
}

/// A scene's brightness, colour, sun, gear and spin.
fn values(states: &[State], start: i64, length: i64, scene: &mut Scene, dropped: &mut Dropped) {
    for (var, slot) in [
        (VAR_BRIGHTNESS, &mut scene.brightness),
        (VAR_COLOUR, &mut scene.colour),
    ] {
        let mut v: Vec<f64> = variable(states, start, length, var)
            .into_iter()
            .map(|v| v / 32_768.0)
            .collect();
        within(&mut v, 0.0, 1.0, dropped);
        *slot = value(&samples(&v, |_| 0.02), 1.0);
    }
    scene.sun = sun(states, start, length, dropped);
    let gear: Vec<f64> = variable(states, start, length, VAR_GEAR)
        .into_iter()
        .map(|v| (v * 360.0 / 65536.0).min(359.99))
        .collect();
    scene.gear = value(&samples(&gear, |_| 7.2), 0.0);
    scene.spin = spin(states, start, length, dropped);
}

/// A scene's sounds and captions.
fn events(
    writer: &mut Writer,
    names: &Names,
    states: &[State],
    (start, end): (i64, i64),
    last: bool,
    scene: &mut Scene,
) {
    let length = end - start;
    let mut sounds: BTreeMap<(i64, bool), String> = BTreeMap::new();
    let mut captions: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    if let Some(showing) = &writer.caption {
        captions.insert(0, showing.clone());
    }
    let (mut lost, mut crowded) = (0, 0);
    let mine = states
        .iter()
        .filter(|s| s.tick >= start && (s.tick < end || last));
    for state in mine {
        // What happens at the film's last tick happens a tick before it.
        let t = (state.tick - start).min(length - 1);
        for &(flags, sample) in &state.sounds {
            if sample != 0 {
                let name = writer.sounds.name(names, flags, sample);
                let before = sounds.insert((t, flags & 0x10 != 0), name.clone());
                crowded += usize::from(before.is_some_and(|b| b != name));
            }
        }
        for change in &state.captions {
            writer.caption = change.as_ref().map(|lines| {
                let mut lines: Vec<String> = lines
                    .iter()
                    .map(|line| {
                        line.iter()
                            .filter_map(|&b| {
                                let printable = (b' '..=b'~').contains(&b);
                                lost += usize::from(!printable);
                                printable.then_some(char::from(b))
                            })
                            .collect()
                    })
                    .collect();
                if lines.last().is_some_and(String::is_empty) {
                    lines.pop();
                }
                lines
            });
            captions.insert(t, writer.caption.clone().unwrap_or_default());
        }
    }
    writer.dropped.add(
        6,
        "caption character outside ASCII",
        "caption characters outside ASCII",
        lost,
    );
    writer.dropped.add(
        7,
        "sound that shared a tick and channel",
        "sounds that shared a tick and channel",
        crowded,
    );
    scene.sounds = sounds
        .into_iter()
        .map(|((t, _), name)| (Time::Seconds(seconds(t)), name))
        .collect();
    // A clear with nothing showing says nothing.
    let mut showing = false;
    scene.captions = captions
        .into_iter()
        .filter_map(|(t, lines)| {
            let says = showing || !lines.is_empty();
            showing = !lines.is_empty();
            says.then(|| Caption {
                t: Time::Seconds(seconds(t)),
                lines,
            })
        })
        .collect();
}

fn within_range(at: DVec3) -> [f64; 3] {
    at.to_array().map(|v| round(v.clamp(-LIMIT, LIMIT)))
}

/// A scene's explosions, from the lives that start in it.
fn explosions(film: &Film, (start, end): (i64, i64), scene: &mut Scene) {
    scene.explosions = film
        .lives
        .iter()
        .filter(|l| EXPLOSIONS.contains(&l.shape) && !l.continued)
        .filter(|l| (start..end).contains(&l.start))
        .map(|l| Explosion {
            t: Time::Seconds(seconds(l.start - start)),
            size: i64::from(l.shape - *EXPLOSIONS.start()) + 1,
            at: Some(within_range(l.sample(l.start).0)),
            on: None,
            origin: None,
        })
        .collect();
}

/// Leaves out the explosions a film has no slot for: a build gives each one 32 ticks, which
/// a film may not have.
fn fit_slots(length: i64, cast: &[Cast], scene: &mut Scene, dropped: &mut Dropped) {
    let size = usize::try_from(length).unwrap_or(0) + 1;
    let mut load = vec![0usize; size];
    let span = |from: i64, ticks: i64| {
        let at = |t: i64| usize::try_from(t).unwrap_or(0).min(size - 1);
        at(from)..at(from + ticks)
    };
    for c in cast {
        for n in &mut load[span(c.enter, c.leave - c.enter)] {
            *n += 1;
        }
    }
    for gun in &scene.guns {
        let (Time::Seconds(start), Time::Seconds(stop)) = (&gun.start, &gun.stop) else {
            continue;
        };
        for k in 0u32.. {
            let t = start + f64::from(k) / gun.per_second;
            if t > stop + 1e-9 {
                break;
            }
            for n in &mut load[span(ticks(t), BULLET_LIFE)] {
                *n += 1;
            }
        }
    }
    let before = scene.explosions.len();
    scene.explosions.retain(|e| {
        let Time::Seconds(t) = e.t else {
            return true;
        };
        let held = &mut load[span(ticks(t), EXPLOSION_LIFE)];
        let room = held.iter().all(|&n| n < AT_ONCE);
        if room {
            for n in held {
                *n += 1;
            }
        }
        room
    });
    dropped.add(
        10,
        "explosion past what a film holds at once",
        "explosions past what a film holds at once",
        before - scene.explosions.len(),
    );
}

/// A scene's guns: each burst of bullets first seen at an actor's nose.
fn guns(film: &Film, (start, end): (i64, i64), cast: &[Cast], dropped: &mut Dropped) -> Vec<Gun> {
    let mut shots: BTreeMap<usize, Vec<i64>> = BTreeMap::new();
    let bullets = film
        .lives
        .iter()
        .filter(|l| l.shape == BULLET && !l.continued && (start..end).contains(&l.start));
    for bullet in bullets {
        let t = bullet.start - start;
        let at = bullet.sample(bullet.start).0;
        let gunner = cast
            .iter()
            .enumerate()
            .filter(|(_, c)| c.enter <= t && t <= c.leave)
            .map(|(i, c)| (film.lives[c.life].sample(bullet.start).0.distance(at), i))
            .filter(|&(away, _)| away <= MUZZLE)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match gunner {
            Some((_, i)) => shots.entry(i).or_default().push(t),
            None => dropped.add(3, "bullet with no gun", "bullets with no gun", 1),
        }
    }
    let mut guns = Vec::new();
    for (i, mut times) in shots {
        times.sort_unstable();
        let all = times.len();
        times.dedup();
        dropped.add(
            4,
            "bullet at a time its gun already fires",
            "bullets at times their guns already fire",
            all - times.len(),
        );
        let Some(cast) = cast.get(i) else { continue };
        for burst in times.chunk_by(|a, b| b - a < BURST) {
            let (Some(&first), Some(&last)) = (burst.first(), burst.last()) else {
                continue;
            };
            #[expect(clippy::cast_precision_loss, reason = "a burst is short")]
            let rate = if burst.len() > 1 {
                // Rounded up, so the last bullet is not past the stop.
                ((burst.len() - 1) as f64 * 50.0 / (last - first) as f64 * 100.0).ceil() / 100.0
            } else {
                1.0
            };
            if rate > 20.0 {
                dropped.add(
                    5,
                    "burst too fast for a gun",
                    "bursts too fast for a gun",
                    1,
                );
            }
            guns.push(Gun {
                from: cast.name.clone(),
                start: Time::Seconds(seconds(first)),
                stop: Time::Seconds(seconds(last)),
                per_second: rate.min(20.0),
            });
        }
    }
    guns
}

/// The actors of the scene from `start` to `end`, named.
fn cast_of(writer: &mut Writer, names: &Names, film: &Film, (start, end): (i64, i64)) -> Vec<Cast> {
    let mut here: Vec<(usize, &Life)> = film
        .lives
        .iter()
        .enumerate()
        .filter(|(_, l)| l.is_actor() && l.start >= start && l.start < end && l.end > l.start)
        .collect();
    here.sort_by_key(|(_, l)| (l.slot, l.start));
    let mut used = BTreeSet::new();
    here.into_iter()
        .map(|(life, l)| Cast {
            name: writer.cast.name(names, l.slot, l.shape, &mut used),
            life,
            enter: l.start - start,
            leave: l.end.min(end) - start,
        })
        .collect()
}

/// The shots of the scene from `start` to `end`, its cameras and its cuts.
fn shots(film: &Film, (start, end): (i64, i64)) -> (Vec<Lens>, Vec<(Time, String)>) {
    let starts: Vec<i64> = film
        .shots
        .iter()
        .copied()
        .filter(|t| (start..end).contains(t))
        .collect();
    let mut lenses: Vec<Lens> = Vec::new();
    let mut cuts: Vec<(Time, String)> = Vec::new();
    for (k, &from) in starts.iter().enumerate() {
        let to = starts.get(k + 1).copied().unwrap_or(end);
        let view = film.views[usize::try_from(from).unwrap_or(0)];
        let found = lenses.iter().position(|l| l.id == view.id);
        let i = found.unwrap_or_else(|| {
            lenses.push(Lens {
                name: format!("cam{}", lenses.len() + 1),
                id: view.id,
                shots: Vec::new(),
            });
            lenses.len() - 1
        });
        let lens = &mut lenses[i];
        lens.shots.push((from - start, to - start));
        if cuts.last().is_none_or(|(_, name)| *name != lens.name) {
            cuts.push((Time::Seconds(seconds(from - start)), lens.name.clone()));
        }
    }
    (lenses, cuts)
}

/// Measures a position from `origin`, or from a place of its own when that is well away.
fn measure(
    places: &mut Places,
    origin: &str,
    at: Option<&mut [f64; 3]>,
    path: Option<&mut Vec<PathRow>>,
) -> Option<String> {
    let first = at
        .as_deref()
        .copied()
        .or_else(|| path.as_ref()?.first().map(|r| r.at))?;
    let own = places.near(DVec3::from_array(first));
    let [east, north, _] = places.from(origin, first);
    let from = if east.hypot(north) > 1500.0 {
        own
    } else {
        origin.to_owned()
    };
    if let Some(at) = at {
        *at = places.from(&from, *at);
    }
    for row in path.into_iter().flatten() {
        row.at = places.from(&from, row.at);
    }
    (from != origin).then_some(from)
}

/// Gives the scene its origin and measures each position from it.
fn place(places: &mut Places, film: &Film, start: i64, scene: &mut Scene) {
    let view = film.views[usize::try_from(start).unwrap_or(0)];
    let origin = places.near(view.at);
    for c in scene.cameras.values_mut() {
        c.origin = measure(places, &origin, c.at.as_mut(), c.path.as_mut());
    }
    for a in scene.actors.values_mut() {
        a.origin = measure(places, &origin, a.at.as_mut(), a.path.as_mut());
    }
    for e in &mut scene.explosions {
        e.origin = measure(places, &origin, e.at.as_mut(), None);
    }
    scene.origin = Some(origin);
}

/// What the comment over a scene says.
fn note(script: &Script, scene: &Scene, (start, end): (i64, i64)) -> Vec<String> {
    let mut models: Vec<&str> = scene
        .actors
        .keys()
        .filter_map(|name| script.cast.get(name))
        .map(|m| m.rsplit_once(" 0x").map_or(m.as_str(), |(m, _)| m))
        .collect();
    models.sort_unstable();
    models.dedup();
    let plural = |n: usize, word: &str| format!("{n} {word}{}", if n == 1 { "" } else { "s" });
    let mut lines = vec![format!(
        "{} s to {} s of the original, {} s, {}",
        crate::write::number(seconds(start)),
        crate::write::number(seconds(end)),
        crate::write::number(seconds(end - start)),
        plural(scene.cuts.len(), "shot"),
    )];
    if !models.is_empty() {
        lines.push(format!("models: {}", models.join(", ")));
    }
    let mut effects = Vec::new();
    if !scene.explosions.is_empty() {
        effects.push(plural(scene.explosions.len(), "explosion"));
    }
    if !scene.guns.is_empty() {
        effects.push(plural(scene.guns.len(), "gun burst"));
    }
    if !effects.is_empty() {
        lines.push(format!("effects: {}", effects.join(", ")));
    }
    lines
}

/// The dropped things that are counted over the whole film.
fn count(film: &Film, states: &[State], befores: usize, dropped: &mut Dropped) {
    let lives = film.lives.iter().filter(|l| !l.continued);
    let props = lives
        .clone()
        .filter(|l| l.animates && !EXPLOSIONS.contains(&l.shape) && l.shape != BULLET);
    let smoke = props.clone().filter(|l| l.shape == SMOKE).count();
    dropped.add(0, "smoke column", "smoke columns", smoke);
    dropped.add(1, "animated prop", "animated props", props.count() - smoke);
    dropped.add(
        2,
        "actor with no shadow, which will cast one",
        "actors with no shadow, which will cast one",
        lives.filter(|l| l.is_actor() && !l.shadow).count(),
    );
    dropped.add(
        7,
        "setting of variable 11",
        "setting of variable 11",
        usize::from(sets_unknown(states)),
    );
    dropped.add(9, "before record", "before records", befores);
}

/// `film` as a script called `title`, naming models and sounds by `names`.
///
/// # Errors
/// [`ExportError::NoSlices`] for a film in which nothing happens, [`ExportError::TooLong`]
/// for one over an hour.
pub fn export(film: &FlmDocument, names: &Names, title: &str) -> Result<Export, ExportError> {
    let read = read(film);
    let states = read.states.as_slice();
    if states.is_empty() {
        return Err(ExportError::NoSlices);
    }
    if states.last().is_some_and(|s| s.tick > LONGEST_TICKS) {
        return Err(ExportError::TooLong);
    }
    let film = walk(states);
    let mut writer = Writer::default();
    let mut script = Script {
        format_version: FORMAT_VERSION,
        title: title.to_owned(),
        order: Vec::new(),
        places: BTreeMap::new(),
        cast: BTreeMap::new(),
        sounds: BTreeMap::new(),
        scenes: BTreeMap::new(),
    };
    let unseen = film
        .lives
        .iter()
        .filter(|l| l.is_actor() && l.start >= film.total)
        .count();
    writer.dropped.add(
        8,
        "actor first drawn on the last tick",
        "actors first drawn on the last tick",
        unseen,
    );
    let mut spans = Vec::new();
    let (mut zooms, mut clamped) = (0, 0);
    for (n, &start) in film.scenes.iter().enumerate() {
        let next = film.scenes.get(n + 1).copied();
        let end = next.unwrap_or(film.total);
        let span = (start, end);
        let mut scene = Scene {
            length: seconds(end - start),
            origin: None,
            marks: BTreeMap::new(),
            cuts: Vec::new(),
            cameras: BTreeMap::new(),
            actors: BTreeMap::new(),
            guns: Vec::new(),
            explosions: Vec::new(),
            sounds: Vec::new(),
            captions: Vec::new(),
            brightness: None,
            colour: None,
            sun: None,
            gear: None,
            spin: None,
        };
        let (lenses, cuts) = shots(&film, span);
        scene.cuts = cuts;
        let cast = cast_of(&mut writer, names, &film, span);
        let mut items = relate(&film, start, &cast, &lenses, &mut zooms);
        clamped += items.clamped;
        for c in &cast {
            if let Some(actor) = items.actors.get_mut(&c.name) {
                actor.leave = (c.leave < end - start).then(|| Time::Seconds(seconds(c.leave)));
            }
        }
        scene.guns = guns(&film, span, &cast, &mut writer.dropped);
        explosions(&film, span, &mut scene);
        fit_slots(end - start, &cast, &mut scene, &mut writer.dropped);
        events(&mut writer, names, states, span, next.is_none(), &mut scene);
        values(states, start, end - start, &mut scene, &mut writer.dropped);
        scene.cameras = items.cameras;
        scene.actors = items.actors;
        place(&mut writer.places, &film, start, &mut scene);
        let name = format!("scene{}", n + 1);
        script.order.push(name.clone());
        spans.push((name.clone(), span));
        script.scenes.insert(name, scene);
    }
    script.cast = writer.cast.into_cast();
    script.sounds = writer.sounds.into_sounds();
    script.places = writer.places.places;

    let mut notes = BTreeMap::new();
    for (name, span) in spans {
        if let Some(scene) = script.scenes.get(&name) {
            notes.insert(name.clone(), note(&script, scene, span));
        }
        if let Some(scene) = script.scenes.get_mut(&name) {
            marks(scene);
        }
    }

    let mut dropped = writer.dropped;
    count(&film, states, read.befores, &mut dropped);
    dropped.add(
        8,
        "zoom brought within its range",
        "zooms brought within their ranges",
        zooms,
    );
    dropped.add(
        8,
        "position brought within range",
        "positions brought within range",
        clamped,
    );
    Ok(Export {
        script,
        notes,
        dropped: dropped.lines(),
    })
}
