//! Every rule of `docs/film-script.md` that a loaded script can still break.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{Actor, Camera, PathRow, Scene, Script, trailing_id};
use crate::problem::{Problem, Severity};
use crate::time::{Heading, Time, Value};

/// Ids a writer can use, and what to call them.
#[derive(Clone, Debug, Default)]
pub struct Names {
    /// Model ids of the open models.
    pub models: BTreeMap<u16, String>,
    /// Sample ids of the sound table.
    pub sounds: BTreeMap<u16, String>,
}

/// The film's ticks a second.
pub(crate) const RATE: f64 = 50.0;
/// The farthest a position may be from the middle of the island on each axis, in metres.
pub(crate) const LIMIT: f64 = 32_767.0;

/// Reports every problem in `script`: the top-level ones, then each scene's by name.
#[must_use]
pub fn check(script: &Script, names: &Names) -> Vec<Problem> {
    let mut report = Report::default();
    top_level(script, names, &mut report);
    for (name, scene) in &script.scenes {
        SceneCheck::new(script, name, scene).run(&mut report);
    }
    report.problems
}

#[derive(Default)]
struct Report {
    problems: Vec<Problem>,
    seen: BTreeSet<(bool, String, String)>,
}

impl Report {
    fn push(&mut self, severity: Severity, place: impl Into<String>, text: impl Into<String>) {
        let problem = Problem {
            severity,
            place: place.into(),
            text: text.into(),
        };
        let key = (
            severity == Severity::Error,
            problem.place.clone(),
            problem.text.clone(),
        );
        if self.seen.insert(key) {
            self.problems.push(problem);
        }
    }

    fn error(&mut self, place: impl Into<String>, text: impl Into<String>) {
        self.push(Severity::Error, place, text);
    }

    fn warning(&mut self, place: impl Into<String>, text: impl Into<String>) {
        self.push(Severity::Warning, place, text);
    }

    /// Whether `v` is finite, reporting it when not.
    fn finite(&mut self, place: &str, v: f64) -> bool {
        if !v.is_finite() {
            self.error(
                place,
                format!("{} is not a number a film can hold", number(v)),
            );
        }
        v.is_finite()
    }

    /// Reports a position coordinate a film cannot hold.
    fn coordinate(&mut self, place: &str, v: f64) {
        if self.finite(place, v) && v.abs() > LIMIT {
            self.error(
                place,
                format!(
                    "{} m is past the {} m a film can hold",
                    number(v),
                    number(LIMIT)
                ),
            );
        }
    }
}

/// `v` without trailing zeros, as TOML spells it.
pub(crate) fn number(v: f64) -> String {
    if v.is_nan() {
        "nan".to_owned()
    } else {
        v.to_string()
    }
}

/// The film tick `seconds` rounds to.
pub(crate) fn tick(seconds: f64) -> f64 {
    // Adding 0 makes -0, which a time just before 0 rounds to, equal to 0.
    (seconds * RATE).round() + 0.0
}

fn top_level(script: &Script, names: &Names, report: &mut Report) {
    if script.order.is_empty() {
        report.error("order", "names no scene");
    }
    for name in &script.order {
        if !script.scenes.contains_key(name) {
            report.error("order", format!("no scene called \"{name}\""));
        }
    }
    for name in script.scenes.keys() {
        if !script.order.contains(name) {
            report.warning(format!("scenes, {name}"), "not in order, so it never plays");
        }
    }
    for (name, point) in &script.places {
        for &v in point {
            report.coordinate(&format!("places, {name}"), v);
        }
    }
    for (name, model) in &script.cast {
        let place = format!("cast, {name}");
        match trailing_id(model) {
            None => report.error(
                place,
                format!("no id such as 0x7F19 at the end of \"{model}\""),
            ),
            Some(id) if !names.models.contains_key(&id) => report.warning(
                place,
                format!("no model 0x{id:04X} in the open models; it draws as a box"),
            ),
            Some(_) => {}
        }
    }
    for (name, sound) in &script.sounds {
        let place = format!("sounds, {name}");
        match trailing_id(&sound.sample) {
            None => report.error(
                format!("{place}, sample"),
                format!("no id such as 0xC319 at the end of \"{}\"", sound.sample),
            ),
            Some(id) if !names.sounds.contains_key(&id) => report.warning(
                format!("{place}, sample"),
                format!("no sample 0x{id:04X} in the sound table"),
            ),
            Some(_) => {}
        }
        if let Some(gain) = sound.gain
            && ![0.22, 0.36, 0.6, 1.0]
                .iter()
                .any(|g| (g - gain).abs() < 1e-9)
        {
            report.error(
                format!("{place}, gain"),
                format!("{} is not 0.22, 0.36, 0.6 or 1.0", number(gain)),
            );
        }
        if let Some(channel) = sound.channel
            && !(0..=1).contains(&channel)
        {
            report.error(
                format!("{place}, channel"),
                format!("{channel} is not 0 or 1"),
            );
        }
    }
}

/// A moment of a scene: its seconds, and how a message spells it.
#[derive(Clone)]
struct Moment {
    seconds: f64,
    spelled: String,
}

impl Moment {
    fn tick(&self) -> f64 {
        tick(self.seconds)
    }
}

fn seconds(v: f64) -> Moment {
    Moment {
        seconds: v,
        spelled: format!("{} s", number(v)),
    }
}

/// What a camera and an actor share.
struct Item<'a> {
    at: Option<[f64; 3]>,
    path: Option<&'a [PathRow]>,
    on: Option<&'a str>,
    follow: Option<&'a str>,
    offsets: [(&'static str, Option<f64>); 3],
    origin: Option<&'a str>,
    heading: Option<&'a Heading>,
    pitch: Option<&'a Value>,
    bank: Option<&'a Value>,
}

impl<'a> Item<'a> {
    fn camera(c: &'a Camera) -> Self {
        Self {
            at: c.at,
            path: c.path.as_deref(),
            on: c.on.as_deref(),
            follow: c.follow.as_deref(),
            offsets: [("right", c.right), ("ahead", c.ahead), ("up", c.up)],
            origin: c.origin.as_deref(),
            heading: c.heading.as_ref(),
            pitch: c.pitch.as_ref(),
            bank: c.bank.as_ref(),
        }
    }

    fn actor(a: &'a Actor) -> Self {
        Self {
            at: a.at,
            path: a.path.as_deref(),
            on: a.on.as_deref(),
            follow: a.follow.as_deref(),
            offsets: [("right", a.right), ("ahead", a.ahead), ("up", a.up)],
            origin: a.origin.as_deref(),
            heading: a.heading.as_ref(),
            pitch: a.pitch.as_ref(),
            bank: a.bank.as_ref(),
        }
    }
}

/// When an actor is there, in seconds.
struct Span {
    enter: Moment,
    leave: Moment,
}

/// One shot: the camera from a cut to the next.
struct Shot<'a> {
    camera: &'a str,
    from: Moment,
    to: Moment,
}

struct SceneCheck<'a> {
    script: &'a Script,
    name: &'a str,
    scene: &'a Scene,
    end: Moment,
}

impl<'a> SceneCheck<'a> {
    fn new(script: &'a Script, name: &'a str, scene: &'a Scene) -> Self {
        let mut check = Self {
            script,
            name,
            scene,
            end: seconds(scene.length),
        };
        // With no usable length, no time is past the end.
        if !check.timed() {
            check.end = seconds(f64::INFINITY);
        }
        check
    }

    /// Whether the scene's length is one a film can have.
    fn timed(&self) -> bool {
        self.scene.length.is_finite() && self.scene.length >= 1.0 / RATE
    }

    fn place(&self, item: &str) -> String {
        format!("scene {}, {item}", self.name)
    }

    fn run(&self, report: &mut Report) {
        let length = self.scene.length;
        let place = self.place("length");
        if report.finite(&place, length) && !self.timed() {
            report.error(
                place,
                format!("{} s is shorter than one tick (0.02 s)", number(length)),
            );
        }
        self.origin(self.scene.origin.as_deref(), &self.place("origin"), report);
        for (mark, &at) in &self.scene.marks {
            let place = self.place(&format!("marks, {mark}"));
            if report.finite(&place, at) {
                self.written(&seconds(at), &place, report);
            }
        }
        let shots = self.cuts(report);
        let spans = self.actors(report);
        self.cameras(&spans, &shots, report);
        self.hanging(report);
        self.guns(&spans, report);
        self.explosions(report);
        self.sounds(report);
        self.captions(report);
        self.values(report);
    }

    /// `time` in seconds, reporting a mark that does not exist. A mark with a bad value is
    /// reported where it is defined and skipped here.
    fn moment(&self, time: &Time, place: &str, report: &mut Report) -> Option<Moment> {
        match time {
            Time::Seconds(v) => report.finite(place, *v).then(|| seconds(*v)),
            Time::Mark(mark) => {
                let Some(&v) = self.scene.marks.get(mark) else {
                    report.error(place, format!("no mark called \"{mark}\""));
                    return None;
                };
                (v.is_finite() && v >= 0.0 && v <= self.end.seconds).then(|| Moment {
                    seconds: v,
                    spelled: format!("{mark} ({} s)", number(v)),
                })
            }
        }
    }

    /// Whether `at`, as written, is from the scene's start to its end: the rule for marks and
    /// the rows of curves, which use the times as written.
    fn written(&self, at: &Moment, place: &str, report: &mut Report) -> bool {
        if at.seconds < 0.0 {
            report.error(place, format!("{} is before the scene's start", at.spelled));
        } else if at.seconds > self.end.seconds {
            report.error(
                place,
                format!(
                    "{} is after the scene's end at {}",
                    at.spelled, self.end.spelled
                ),
            );
        } else {
            return true;
        }
        false
    }

    /// Whether `at`'s tick is from the scene's start to its end, both included.
    fn within(&self, at: &Moment, place: &str, report: &mut Report) -> bool {
        if at.tick() < 0.0 {
            report.error(place, format!("{} is before the scene's start", at.spelled));
        } else if at.tick() > self.end.tick() {
            report.error(
                place,
                format!(
                    "{} is after the scene's end at {}",
                    at.spelled, self.end.spelled
                ),
            );
        } else {
            return true;
        }
        false
    }

    /// An event's time, which lies before the scene's end.
    fn event(&self, time: &Time, place: &str, report: &mut Report) -> Option<Moment> {
        let at = self.moment(time, place, report)?;
        if at.tick() >= 0.0 && at.tick() >= self.end.tick() {
            report.error(
                place,
                format!(
                    "{} is not before the scene's end at {}",
                    at.spelled, self.end.spelled
                ),
            );
            return None;
        }
        self.within(&at, place, report).then_some(at)
    }

    /// A `leave` or a gun's `stop`, which may be the scene's end.
    fn last(&self, time: &Time, place: &str, report: &mut Report) -> Option<Moment> {
        let at = self.moment(time, place, report)?;
        self.within(&at, place, report).then_some(at)
    }

    /// The time of a path's or a value's row.
    fn row(&self, time: &Time, place: &str, report: &mut Report) -> Option<Moment> {
        let at = self.moment(time, place, report)?;
        self.written(&at, place, report).then_some(at)
    }

    /// Reports a row that is not later than `before`, comparing with `later`.
    fn order(before: Option<&Moment>, at: &Moment, later: bool, place: &str, report: &mut Report) {
        if !later && let Some(before) = before {
            report.error(
                place,
                format!(
                    "the row at {} comes after the row at {} but is not later",
                    at.spelled, before.spelled
                ),
            );
        }
    }

    fn origin(&self, origin: Option<&str>, place: &str, report: &mut Report) {
        if let Some(origin) = origin
            && !self.script.places.contains_key(origin)
        {
            report.error(place, format!("no place called \"{origin}\""));
        }
    }

    /// Where positions with `own` as their origin are measured from; `None` when it names no
    /// place, which is reported elsewhere.
    fn offset(&self, own: Option<&str>) -> Option<[f64; 2]> {
        match own.or(self.scene.origin.as_deref()) {
            None => Some([0.0, 0.0]),
            Some(name) => self
                .script
                .places
                .get(name)
                .copied()
                .filter(|p| p.iter().all(|v| v.is_finite() && v.abs() <= LIMIT)),
        }
    }

    fn position(&self, at: [f64; 3], own: Option<&str>, place: &str, report: &mut Report) {
        let Some([east, north]) = self.offset(own) else {
            // The origin's own error stands; where the point falls cannot be told.
            let [east, north, up] = at;
            report.finite(place, east);
            report.finite(place, north);
            // No origin moves a height.
            report.coordinate(place, up);
            return;
        };
        for (v, from) in at.into_iter().zip([east, north, 0.0]) {
            report.coordinate(place, v + from);
        }
    }

    fn actor_exists(&self, actor: &str, place: &str, report: &mut Report) -> bool {
        let there = self.scene.actors.contains_key(actor);
        if !there {
            report.error(place, format!("no actor called \"{actor}\""));
        }
        there
    }

    fn cuts(&self, report: &mut Report) -> Vec<Shot<'a>> {
        let place = self.place("cuts");
        if self.scene.cuts.is_empty() {
            report.error(place, "has no rows");
            return Vec::new();
        }
        let mut starts: Vec<(Moment, &'a str)> = Vec::new();
        let mut previous: Option<Moment> = None;
        for (i, (time, camera)) in self.scene.cuts.iter().enumerate() {
            if !self.scene.cameras.contains_key(camera) {
                report.error(&place, format!("no camera called \"{camera}\""));
            }
            let Some(at) = self.event(time, &place, report) else {
                continue;
            };
            if i == 0 && at.tick() > 0.0 {
                report.error(&place, format!("the first cut is at {}, not 0", at.spelled));
            }
            let before = previous.replace(at.clone());
            if before
                .as_ref()
                .is_some_and(|b| b.tick().total_cmp(&at.tick()).is_eq())
            {
                report.error(&place, format!("two cuts at {}", at.spelled));
                continue;
            }
            let later = before.as_ref().is_none_or(|b| b.tick() < at.tick());
            Self::order(before.as_ref(), &at, later, &place, report);
            // A shot list only moves forwards.
            if starts.last().is_none_or(|(m, _)| m.tick() < at.tick()) {
                starts.push((at, camera));
            }
        }
        let ends = starts
            .iter()
            .skip(1)
            .map(|(m, _)| m.clone())
            .chain([self.end.clone()])
            .collect::<Vec<_>>();
        starts
            .into_iter()
            .zip(ends)
            .map(|((from, camera), to)| Shot { camera, from, to })
            .collect()
    }

    fn actors(&self, report: &mut Report) -> BTreeMap<&'a str, Span> {
        let mut spans = BTreeMap::new();
        for (name, actor) in &self.scene.actors {
            let place = self.place(&format!("actor {name}"));
            if !self.script.cast.contains_key(name) {
                report.error(&place, "not in the cast");
            }
            self.item(&Item::actor(actor), &place, report);
            let enter = match &actor.enter {
                None => Some(seconds(0.0)),
                Some(t) => self.event(t, &format!("{place}, enter"), report),
            };
            let leave = match &actor.leave {
                None => Some(self.end.clone()),
                Some(t) => self.last(t, &format!("{place}, leave"), report),
            };
            let (Some(enter), Some(leave)) = (enter, leave) else {
                continue;
            };
            if enter.tick() >= leave.tick() {
                report.error(
                    &place,
                    format!(
                        "enters at {}, {} it leaves at {}",
                        enter.spelled,
                        if enter.tick() > leave.tick() {
                            "after"
                        } else {
                            "as"
                        },
                        leave.spelled
                    ),
                );
                continue;
            }
            spans.insert(name.as_str(), Span { enter, leave });
        }
        spans
    }

    /// The rules cameras and actors share.
    fn item(&self, item: &Item<'_>, place: &str, report: &mut Report) {
        let given: Vec<&str> = [
            ("at", item.at.is_some()),
            ("path", item.path.is_some()),
            ("on", item.on.is_some()),
            ("follow", item.follow.is_some()),
        ]
        .into_iter()
        .filter_map(|(word, is)| is.then_some(word))
        .collect();
        match given.as_slice() {
            [] => report.error(place, "needs one of at, path, on or follow"),
            [_] => {}
            [a, b, ..] => report.error(place, format!("has both {a} and {b}")),
        }
        let hangs = item.on.is_some() || item.follow.is_some();
        for (word, offset) in item.offsets {
            if let Some(v) = offset {
                if !hangs {
                    report.error(place, format!("{word} is only for on and follow"));
                }
                report.coordinate(&format!("{place}, {word}"), v);
            }
        }
        for (field, actor) in [("on", item.on), ("follow", item.follow)] {
            if let Some(actor) = actor {
                self.actor_exists(actor, &format!("{place}, {field}"), report);
            }
        }
        if item.origin.is_some() && item.at.is_none() && item.path.is_none() {
            report.error(place, "origin is only for at and path");
        }
        self.origin(item.origin, &format!("{place}, origin"), report);
        if let Some(at) = item.at {
            self.position(at, item.origin, &format!("{place}, at"), report);
        }
        if let Some(path) = item.path {
            self.path(path, item.origin, &format!("{place}, path"), report);
        }
        if item.heading == Some(&Heading::Path) && item.path.is_none() {
            report.error(format!("{place}, heading"), "\"path\" needs a path");
        }
        if let Some(Heading::Value(v)) = item.heading {
            self.value(v, &format!("{place}, heading"), report);
        }
        for (field, value) in [("pitch", item.pitch), ("bank", item.bank)] {
            if let Some(value) = value {
                self.value(value, &format!("{place}, {field}"), report);
            }
        }
    }

    fn path(&self, rows: &[PathRow], own: Option<&str>, place: &str, report: &mut Report) {
        if rows.is_empty() {
            report.error(place, "has no rows");
        }
        let mut before: Option<Moment> = None;
        for row in rows {
            self.position(row.at, own, place, report);
            let Some(at) = self.row(&row.t, place, report) else {
                continue;
            };
            let later = before.as_ref().is_none_or(|b| b.seconds < at.seconds);
            Self::order(before.as_ref(), &at, later, place, report);
            before = Some(at);
        }
    }

    /// Checks a number or rows, returning the rows that stand as `(seconds, value)`.
    fn value(&self, value: &Value, place: &str, report: &mut Report) -> Vec<(f64, f64)> {
        match value {
            Value::Constant(v) => {
                if report.finite(place, *v) {
                    vec![(0.0, *v)]
                } else {
                    Vec::new()
                }
            }
            Value::Rows(rows) => {
                if rows.is_empty() {
                    report.error(place, "has no rows");
                }
                let mut before: Option<Moment> = None;
                let mut stand = Vec::new();
                for (time, v) in rows {
                    let finite = report.finite(place, *v);
                    let Some(at) = self.row(time, place, report) else {
                        continue;
                    };
                    let later = before.as_ref().is_none_or(|b| b.seconds < at.seconds);
                    Self::order(before.as_ref(), &at, later, place, report);
                    if finite {
                        stand.push((at.seconds, *v));
                    }
                    before = Some(at);
                }
                stand
            }
        }
    }

    fn cameras(&self, spans: &BTreeMap<&str, Span>, shots: &[Shot<'_>], report: &mut Report) {
        for (name, camera) in &self.scene.cameras {
            let place = self.place(&format!("camera {name}"));
            self.item(&Item::camera(camera), &place, report);
            if let Some(watch) = &camera.watch {
                self.actor_exists(watch, &format!("{place}, watch"), report);
                for (word, given) in [
                    ("heading", camera.heading.is_some()),
                    ("pitch", camera.pitch.is_some()),
                ] {
                    if given {
                        report.error(
                            &place,
                            format!("watch aims the camera, so it takes no {word}"),
                        );
                    }
                }
            }
            if let Some(zoom) = &camera.zoom {
                let place = format!("{place}, zoom");
                for (_, v) in self.value(zoom, &place, report) {
                    if !(0.05..=7.99).contains(&v) {
                        report.error(&place, format!("{} is outside 0.05 to 7.99", number(v)));
                    }
                }
            }
            let inside = camera.inside == Some(true);
            if inside {
                if camera.on.is_none() {
                    report.error(&place, "inside needs on");
                }
                let extra = camera.right.is_some()
                    || camera.ahead.is_some()
                    || camera.up.is_some()
                    || camera.heading.is_some()
                    || camera.pitch.is_some()
                    || camera.bank.is_some()
                    || camera.watch.is_some();
                if extra {
                    report.error(&place, "inside takes no offsets, angles or watch");
                }
            }
            for shot in shots.iter().filter(|s| s.camera == name && self.timed()) {
                Self::shot(camera, shot, inside, spans, &place, report);
            }
        }
    }

    /// Reports each actor `camera` needs that is not there for the whole of `shot`.
    fn shot(
        camera: &Camera,
        shot: &Shot<'_>,
        inside: bool,
        spans: &BTreeMap<&str, Span>,
        place: &str,
        report: &mut Report,
    ) {
        let needed: BTreeSet<&str> = [&camera.watch, &camera.follow, &camera.on]
            .into_iter()
            .filter_map(|a| a.as_deref())
            .collect();
        for actor in needed {
            let Some(span) = spans.get(actor) else {
                continue;
            };
            let late = span.enter.tick() > shot.from.tick();
            let early = span.leave.tick() < shot.to.tick();
            if !late && !early {
                continue;
            }
            // The first stretch of the shot without the actor.
            let (from, to) = if late {
                let to = if span.enter.tick() < shot.to.tick() {
                    &span.enter
                } else {
                    &shot.to
                };
                (&shot.from, to)
            } else if span.leave.tick() > shot.from.tick() {
                (&span.leave, &shot.to)
            } else {
                (&shot.from, &shot.to)
            };
            let text = format!(
                "{actor} is not there from {} to {} of its shot",
                from.spelled, to.spelled
            );
            if inside && camera.on.as_deref() == Some(actor) {
                report.error(place, text);
            } else {
                report.warning(place, text);
            }
        }
    }

    /// Reports each loop of items hanging on one another, once, at its first actor by name.
    fn hanging(&self, report: &mut Report) {
        let parent = |name: &str| {
            let actor = self.scene.actors.get(name)?;
            actor.on.as_deref().or(actor.follow.as_deref())
        };
        let mut done: BTreeSet<&str> = BTreeSet::new();
        for start in self.scene.actors.keys() {
            // The walk up from `start`, and where each name sits in it.
            let mut walk: Vec<&str> = Vec::new();
            let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
            let mut at = Some(start.as_str());
            while let Some(name) = at.filter(|name| !done.contains(name)) {
                if let Some(&first) = seen.get(name) {
                    let mut ring = walk.split_off(first);
                    let least = ring
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, n)| **n)
                        .map_or(0, |(i, _)| i);
                    ring.rotate_left(least);
                    if let Some((head, rest)) = ring.split_first() {
                        let through = if rest.is_empty() {
                            String::new()
                        } else {
                            format!(" through {}", rest.join(", "))
                        };
                        report.error(
                            self.place(&format!("actor {head}")),
                            format!("hangs on itself{through}"),
                        );
                    }
                    walk.extend(ring);
                    break;
                }
                seen.insert(name, walk.len());
                walk.push(name);
                at = parent(name);
            }
            done.extend(walk);
        }
    }

    fn guns(&self, spans: &BTreeMap<&str, Span>, report: &mut Report) {
        let place = self.place("guns");
        for gun in &self.scene.guns {
            let exists = self.actor_exists(&gun.from, &place, report);
            let rate = gun.per_second;
            if report.finite(&place, rate) && !(rate > 0.0 && rate <= 20.0) {
                report.error(
                    &place,
                    format!("per_second {} is not above 0 and at most 20", number(rate)),
                );
            }
            let start = self.event(&gun.start, &place, report);
            let stop = self.last(&gun.stop, &place, report);
            let (Some(start), Some(stop)) = (start, stop) else {
                continue;
            };
            if start.tick() > stop.tick() {
                report.error(
                    &place,
                    format!(
                        "starts at {}, after it stops at {}",
                        start.spelled, stop.spelled
                    ),
                );
                continue;
            }
            if let Some(span) = spans.get(gun.from.as_str()).filter(|_| exists)
                && (span.enter.tick() > start.tick() || span.leave.tick() < stop.tick())
            {
                report.error(
                    &place,
                    format!(
                        "{} is not there from {} to {}",
                        gun.from, start.spelled, stop.spelled
                    ),
                );
            }
        }
    }

    fn explosions(&self, report: &mut Report) {
        let place = self.place("explosions");
        for explosion in &self.scene.explosions {
            self.event(&explosion.t, &place, report);
            if !(1..=8).contains(&explosion.size) {
                report.error(&place, format!("size {} is not 1 to 8", explosion.size));
            }
            match (explosion.at, &explosion.on) {
                (Some(at), None) => {
                    self.position(at, explosion.origin.as_deref(), &place, report);
                }
                (None, Some(actor)) => {
                    self.actor_exists(actor, &place, report);
                    if explosion.origin.is_some() {
                        report.error(&place, "origin is only for at");
                    }
                }
                (None, None) => report.error(&place, "needs one of at or on"),
                (Some(_), Some(_)) => report.error(&place, "has both at and on"),
            }
            self.origin(explosion.origin.as_deref(), &place, report);
        }
    }

    fn sounds(&self, report: &mut Report) {
        let place = self.place("sounds");
        let mut before: Option<Moment> = None;
        // Ticks as bits.
        let mut taken: BTreeSet<(u64, i64)> = BTreeSet::new();
        for (time, name) in &self.scene.sounds {
            let sound = self.script.sounds.get(name);
            if sound.is_none() {
                report.error(&place, format!("no sound called \"{name}\""));
            }
            let Some(at) = self.event(time, &place, report) else {
                continue;
            };
            if let Some(b) = before.as_ref().filter(|b| b.tick() > at.tick()) {
                report.error(
                    &place,
                    format!(
                        "the row at {} comes after the row at {} but is earlier",
                        at.spelled, b.spelled
                    ),
                );
            }
            if let Some(sound) = sound {
                let channel = sound.channel.unwrap_or(0);
                if !taken.insert((at.tick().to_bits(), channel)) {
                    report.error(
                        &place,
                        format!("two sounds on channel {channel} at {}", at.spelled),
                    );
                }
            }
            before = Some(at);
        }
    }

    fn captions(&self, report: &mut Report) {
        let place = self.place("captions");
        let mut before: Option<Moment> = None;
        for caption in &self.scene.captions {
            for line in &caption.lines {
                if let Some(c) = line.chars().find(|c| !matches!(c, ' '..='~')) {
                    report.error(
                        &place,
                        format!(
                            "{c:?} in \"{}\" is not printable ASCII",
                            line.escape_debug()
                        ),
                    );
                }
            }
            let Some(at) = self.event(&caption.t, &place, report) else {
                continue;
            };
            let later = before.as_ref().is_none_or(|b| b.tick() < at.tick());
            Self::order(before.as_ref(), &at, later, &place, report);
            before = Some(at);
        }
    }

    fn values(&self, report: &mut Report) {
        let scene = self.scene;
        for (field, value, range) in [
            ("brightness", &scene.brightness, "0 to 1"),
            ("colour", &scene.colour, "0 to 1"),
            ("sun", &scene.sun, "-360 to 360"),
            ("gear", &scene.gear, "from 0 to below 360"),
            ("spin", &scene.spin, "0 or more"),
        ] {
            let Some(value) = value else {
                continue;
            };
            let place = self.place(field);
            let rows = self.value(value, &place, report);
            for &(_, v) in &rows {
                let holds = match field {
                    "sun" => (-360.0..=360.0).contains(&v),
                    "gear" => (0.0..360.0).contains(&v),
                    "spin" => v >= 0.0,
                    _ => (0.0..=1.0).contains(&v),
                };
                if !holds {
                    report.error(&place, format!("{} is not {range}", number(v)));
                }
            }
            if field != "spin" {
                continue;
            }
            for (&(t0, a), &(t1, b)) in rows.iter().zip(rows.iter().skip(1)) {
                if t1 <= t0 {
                    continue;
                }
                if b < a {
                    report.error(&place, format!("falls from {} to {}", number(a), number(b)));
                // The margin keeps rows at exactly the limit, whose times do not subtract exactly.
                } else if b - a > 36_000.0 * (t1 - t0) + 1e-6 {
                    report.error(&place, "rises faster than 36000 degrees a second");
                }
            }
        }
    }
}
