//! What the exporter calls models, sounds, places and shared times.

use std::collections::{BTreeMap, BTreeSet};

use glam::DVec3;

use super::fit::round;
use crate::check::Names;
use crate::model::{Scene, Sound};
use crate::time::Time;

/// How far apart two places are at least, in metres.
const APART: f64 = 1000.0;
/// Within this of the middle of the island a place is the middle.
const MIDDLE: f64 = 2500.0;

/// `text` as a name: lower case, its words joined by `_`.
fn slug(text: &str) -> String {
    let words: Vec<String> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    words.join("_")
}

/// `base`, or `base_2` and on, whichever `taken` does not hold.
fn free(base: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(base) {
        return base.to_owned();
    }
    let mut n = 2u32;
    loop {
        let name = format!("{base}_{n}");
        if !taken(&name) {
            return name;
        }
        n += 1;
    }
}

/// The cast as scenes fill it.
#[derive(Default)]
pub(super) struct CastNames {
    cast: BTreeMap<String, String>,
    /// The name each slot's shape had last.
    last: BTreeMap<(usize, u16), String>,
}

impl CastNames {
    /// The script's `[cast]`.
    pub(super) fn into_cast(self) -> BTreeMap<String, String> {
        self.cast
    }

    /// The name of the actor drawing `shape` in `slot`, none of those in `used`: the one the
    /// slot had before, or the model's first free one.
    pub(super) fn name(
        &mut self,
        names: &Names,
        slot: usize,
        shape: u16,
        used: &mut BTreeSet<String>,
    ) -> String {
        let model = names.models.get(&shape);
        let base = model
            .map(|m| slug(m))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("shape_{shape:04x}"));
        let text = model.map_or_else(|| "shape".to_owned(), Clone::clone);
        let text = format!("{text} 0x{shape:04X}");
        let name = match self.last.get(&(slot, shape)) {
            Some(before) if !used.contains(before) => before.clone(),
            _ => {
                // A name another slot had before is left to it.
                let held: BTreeSet<&String> = self.last.values().collect();
                // And one standing for another model is never taken over.
                free(&base, |n| {
                    used.contains(n)
                        || self
                            .cast
                            .get(n)
                            .is_some_and(|t| *t != text || held.contains(&n.to_owned()))
                })
            }
        };
        self.last.insert((slot, shape), name.clone());
        used.insert(name.clone());
        self.cast.insert(name.clone(), text);
        name
    }
}

/// The sounds as scenes play them.
#[derive(Default)]
pub(super) struct SoundNames {
    sounds: BTreeMap<String, Sound>,
    seen: BTreeMap<(u8, u16), String>,
}

impl SoundNames {
    /// The script's `[sounds]`.
    pub(super) fn into_sounds(self) -> BTreeMap<String, Sound> {
        self.sounds
    }

    /// The name of the sound a slice plays as `flags` and `sample`.
    pub(super) fn name(&mut self, names: &Names, flags: u8, sample: u16) -> String {
        if let Some(name) = self.seen.get(&(flags, sample)) {
            return name.clone();
        }
        let called = names.sounds.get(&sample);
        let base = called
            .map(|n| slug(n))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("sound_{sample:04x}"));
        let name = free(&base, |n| self.sounds.contains_key(n));
        let gain = [0.22, 0.36, 0.6, 1.0]
            .get(usize::from((flags >> 2) & 3))
            .copied()
            .filter(|&g| g < 1.0);
        let text = called.map_or_else(|| "sample".to_owned(), Clone::clone);
        self.sounds.insert(
            name.clone(),
            Sound {
                sample: format!("{text} 0x{sample:04X}"),
                gain,
                channel: (flags & 0x10 != 0).then_some(1),
                looping: (flags & 0x80 != 0).then_some(true),
            },
        );
        self.seen.insert((flags, sample), name.clone());
        name
    }
}

/// The places positions are measured from.
#[derive(Default)]
pub(super) struct Places {
    pub places: BTreeMap<String, [f64; 2]>,
}

fn compass(at: [f64; 2]) -> &'static str {
    let [east, north] = at;
    if east.hypot(north) < MIDDLE {
        return "middle";
    }
    let turn = east.atan2(north).to_degrees().rem_euclid(360.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "0..8 after the remainder"
    )]
    let sector = (((turn + 22.5) / 45.0) as usize) % 8;
    [
        "north",
        "north_east",
        "east",
        "south_east",
        "south",
        "south_west",
        "west",
        "north_west",
    ]
    .get(sector)
    .copied()
    .unwrap_or("middle")
}

impl Places {
    /// The place within [`APART`] of `at`, the nearest one, made there when there is none.
    pub(super) fn near(&mut self, at: DVec3) -> String {
        let away = |p: &[f64; 2]| (p[0] - at.x).hypot(p[1] - at.y);
        let nearest = self
            .places
            .iter()
            .min_by(|a, b| away(a.1).total_cmp(&away(b.1)));
        if let Some((name, p)) = nearest
            && away(p) < APART
        {
            return name.clone();
        }
        let point =
            [at.x, at.y].map(|v| round((v / 10.0).round() * 10.0).clamp(-32_760.0, 32_760.0));
        let name = free(compass(point), |n| self.places.contains_key(n));
        self.places.insert(name.clone(), point);
        name
    }

    /// `at`, from the middle of the island, as measured from the place `name`.
    pub(super) fn from(&self, name: &str, at: [f64; 3]) -> [f64; 3] {
        let [east, north] = self.places.get(name).copied().unwrap_or_default();
        let [e, n, u] = at;
        [round(e - east), round(n - north), u]
    }
}

/// The times of a scene's events, each with the word a mark of it is named by.
fn events(scene: &mut Scene) -> Vec<(&mut Time, &'static str)> {
    let mut out: Vec<(&mut Time, &'static str)> = Vec::new();
    out.extend(scene.explosions.iter_mut().map(|e| (&mut e.t, "boom")));
    out.extend(scene.cuts.iter_mut().map(|c| (&mut c.0, "cut")));
    for gun in &mut scene.guns {
        out.push((&mut gun.start, "fire"));
        out.push((&mut gun.stop, "hold"));
    }
    for actor in scene.actors.values_mut() {
        out.extend(actor.enter.as_mut().map(|t| (t, "enter")));
        out.extend(actor.leave.as_mut().map(|t| (t, "leave")));
    }
    out.extend(scene.sounds.iter_mut().map(|s| (&mut s.0, "sound")));
    out.extend(scene.captions.iter_mut().map(|c| (&mut c.t, "caption")));
    out
}

/// Names each time that two or more of the scene's events share.
pub(super) fn marks(scene: &mut Scene) {
    let length = scene.length;
    let mut marks: BTreeMap<String, f64> = BTreeMap::new();
    let mut shared: BTreeMap<u64, (usize, &'static str)> = BTreeMap::new();
    let mut times = events(scene);
    for (time, word) in &times {
        if let Time::Seconds(t) = **time
            && t > 0.0
            && t < length
        {
            // The first word seen is the one that names it.
            shared.entry(t.to_bits()).or_insert((0, word)).0 += 1;
        }
    }
    let mut named: BTreeMap<u64, String> = BTreeMap::new();
    for (time, _) in &mut times {
        let Time::Seconds(t) = **time else {
            continue;
        };
        let Some(&(count, word)) = shared.get(&t.to_bits()) else {
            continue;
        };
        if count < 2 {
            continue;
        }
        let name = named.entry(t.to_bits()).or_insert_with(|| {
            let name = free(word, |n| marks.contains_key(n));
            marks.insert(name.clone(), t);
            name
        });
        **time = Time::Mark(name.clone());
    }
    scene.marks = marks;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_never_changes_its_model() {
        let mut names = Names::default();
        names.models.insert(1, "Car".to_owned());
        names.models.insert(2, "Car".to_owned());
        let mut cast = CastNames::default();
        let mut first = BTreeSet::new();
        assert_eq!(cast.name(&names, 7, 1, &mut first), "car");
        assert_eq!(cast.name(&names, 7, 1, &mut first), "car_2");
        let second = cast.name(&names, 8, 2, &mut BTreeSet::new());
        let cast = cast.into_cast();
        assert_eq!(cast["car"], "Car 0x0001");
        assert_eq!(cast[&second], "Car 0x0002");
    }
}
