//! Shots, scenes and lives: what the film shows at each tick.
#![expect(
    clippy::indexing_slicing,
    reason = "slots, ticks and lives are looked up by numbers this module made"
)]

use glam::DVec3;

use super::states::{State, VAR_UNKNOWN, wrap};

/// The shape of a bullet.
pub(super) const BULLET: u16 = 0x101;
/// The shapes of the eight explosions.
pub(super) const EXPLOSIONS: std::ops::RangeInclusive<u16> = 0x105..=0x10C;
pub(super) const SMOKE: u16 = 0x10D;

/// A camera moving this far in an instant starts a shot.
const SHOT_JUMP: f64 = 5.0;
/// A drawn object moving this far in an instant is another one.
const JUMP: f64 = 0.5;

/// The pose of a view slot the player has nothing in (`FlmPlayer::evaluate_slice`).
const FALLBACK: View = View {
    at: DVec3::new(0.0, -50.0, 10.0),
    angles: [0.0, -11.31, 0.0],
    zoom: 1.0,
    id: ViewId::Held,
};

/// One slot drawing one shape without a break.
#[derive(Clone, Debug)]
pub(super) struct Life {
    pub slot: usize,
    pub shape: u16,
    /// Film ticks; the last sample is at `end`.
    pub start: i64,
    pub end: i64,
    pub shadow: bool,
    pub animates: bool,
    /// Whether only a scene's start ended the life before it.
    pub continued: bool,
    /// A position and `[heading, pitch, bank]` for each tick from `start`.
    pub samples: Vec<(DVec3, [f64; 3])>,
}

impl Life {
    pub(super) fn is_actor(&self) -> bool {
        self.shape != BULLET && !EXPLOSIONS.contains(&self.shape) && !self.animates
    }

    /// The sample at film tick `t`, held before the start and after the end.
    pub(super) fn sample(&self, t: i64) -> (DVec3, [f64; 3]) {
        let i = usize::try_from(t - self.start).unwrap_or(0);
        self.samples[i.min(self.samples.len() - 1)]
    }
}

/// Which camera a tick looks through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum ViewId {
    /// A view slot and which of its unbroken poses.
    Slot(usize, u32),
    /// A view slot that holds a drawn object, by the index of its life.
    Inside(usize),
    /// Nothing to look through: the camera before holds.
    Held,
}

/// The camera of one tick.
#[derive(Clone, Copy, Debug)]
pub(super) struct View {
    pub at: DVec3,
    pub angles: [f64; 3],
    pub zoom: f64,
    pub id: ViewId,
}

/// The film tick by tick.
#[derive(Debug, Default)]
pub(super) struct Film {
    /// Film ticks in all.
    pub total: i64,
    /// Each scene's first tick.
    pub scenes: Vec<i64>,
    /// Ticks a shot starts at.
    pub shots: Vec<i64>,
    pub views: Vec<View>,
    pub lives: Vec<Life>,
}

fn moved(a: &State, b: &State, slot: usize) -> f64 {
    a.slots[slot].at().distance(b.slots[slot].at())
}

/// Whether the view slot starts another shot with `b`.
fn new_shot(a: &State, b: &State) -> bool {
    a.view != b.view || (b.instant && b.slots[b.view].live && moved(a, b, b.view) > SHOT_JUMP)
}

/// Whether something in the picture is elsewhere in `b`, at once.
fn new_scene(a: &State, b: &State) -> bool {
    b.instant
        && (0..b.slots.len()).any(|i| {
            let (from, to) = (&a.slots[i], &b.slots[i]);
            from.drawn
                && to.drawn
                && from.shape == to.shape
                && to.shape != BULLET
                && moved(a, b, i) > JUMP
        })
}

/// `a` to `b` by the shorter way round.
fn blend_angles(a: [f64; 3], b: [f64; 3], s: f64) -> [f64; 3] {
    [0, 1, 2].map(|k| a[k] + wrap(b[k] - a[k]) * s)
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a film's ticks and slice lengths are small"
)]
fn fraction(t: i64, from: i64, to: i64) -> f64 {
    if to > from {
        (t - from) as f64 / (to - from) as f64
    } else {
        1.0
    }
}

/// The lens of view slot `view`, as a zoom.
fn zoom(state: &State) -> f64 {
    match state.vars[state.view] {
        // A lens nothing set is drawn at the base field of view.
        0 => 1.0,
        word => f64::from(word) / 8192.0,
    }
}

struct Builder {
    film: Film,
    /// The life each slot is living.
    living: Vec<Option<usize>>,
    /// Which unbroken pose each slot is in.
    pose: Vec<u32>,
}

impl Builder {
    fn begin(&mut self, state: &State, slot: usize, continued: bool) {
        let s = &state.slots[slot];
        self.living[slot] = Some(self.film.lives.len());
        self.film.lives.push(Life {
            slot,
            shape: s.shape,
            start: state.tick,
            end: state.tick,
            shadow: s.shadow,
            animates: s.animates,
            continued,
            samples: vec![(s.at(), s.angles())],
        });
    }

    /// Carries each slot's life from state `a` to state `b`.
    fn lives(&mut self, a: &State, b: &State, scene_start: bool) {
        for slot in 0..b.slots.len() {
            let (from, to) = (&a.slots[slot], &b.slots[slot]);
            // Films make a running object again with a `create` in every slice, so only one
            // that moves it, or an explosion starting over, makes another object.
            let elsewhere = to.live && from.live && moved(a, b, slot) > JUMP;
            let restarted = EXPLOSIONS.contains(&to.shape) && to.animate < from.animate;
            let broken = (elsewhere && (b.instant || from.creates != to.creates)) || restarted;
            if broken {
                self.pose[slot] += 1;
            }
            let same = to.drawn && to.shape == from.shape && !broken;
            let Some(i) = self.living[slot] else {
                if to.drawn {
                    self.begin(b, slot, false);
                }
                continue;
            };
            let life = &mut self.film.lives[i];
            let carries = same && !scene_start;
            // Fill the ticks up to `b`: blended while the object goes on, held when it ends.
            let last = life.samples[life.samples.len() - 1];
            for t in a.tick + 1..=b.tick {
                let s = if same && !b.instant {
                    let s = fraction(t, a.tick, b.tick);
                    (
                        from.at().lerp(to.at(), s),
                        blend_angles(from.angles(), to.angles(), s),
                    )
                } else {
                    last
                };
                life.samples.push(s);
            }
            life.end = b.tick;
            if carries {
                if let Some(last) = life.samples.last_mut() {
                    *last = (to.at(), to.angles());
                }
            } else {
                self.living[slot] = None;
                if to.drawn {
                    self.begin(b, slot, same);
                }
            }
        }
    }

    /// The camera state `b` looks through at its own tick.
    fn view(&self, b: &State) -> View {
        let slot = &b.slots[b.view];
        if !slot.live {
            return View {
                id: ViewId::Held,
                ..FALLBACK
            };
        }
        let id = match self.living[b.view] {
            Some(life) => ViewId::Inside(life),
            None => ViewId::Slot(b.view, self.pose[b.view]),
        };
        View {
            at: slot.at(),
            angles: slot.angles(),
            zoom: zoom(b),
            id,
        }
    }

    fn set_view(&mut self, tick: i64, view: View) {
        let i = usize::try_from(tick).unwrap_or(0);
        let held = self.film.views.get(i.wrapping_sub(1)).copied();
        while self.film.views.len() <= i {
            let fill = self.film.views.last().copied().unwrap_or(FALLBACK);
            self.film.views.push(fill);
        }
        // Nothing to look through: the pose before holds.
        self.film.views[i] = match (view.id, held) {
            (ViewId::Held, Some(before)) => before,
            _ => view,
        };
    }

    /// The ticks between `a` and `b`, through `a`'s view unless the shot changes.
    fn views_between(&mut self, a: &State, b: &State) {
        let Some(&from) = self.film.views.get(usize::try_from(a.tick).unwrap_or(0)) else {
            return;
        };
        let cut = new_shot(a, b);
        let slot = &b.slots[a.view];
        for t in a.tick + 1..b.tick {
            let view = if cut || !slot.live || !a.slots[a.view].live {
                from
            } else {
                let s = fraction(t, a.tick, b.tick);
                View {
                    at: from.at.lerp(slot.at(), s),
                    angles: blend_angles(from.angles, slot.angles(), s),
                    zoom: from.zoom + (f64::from(b.vars[a.view]) / 8192.0 - from.zoom) * s,
                    id: from.id,
                }
            };
            self.set_view(t, view);
        }
    }
}

/// The shots, scenes, cameras and lives of `states`, which is not empty.
pub(super) fn walk(states: &[State]) -> Film {
    let total = states.last().map_or(0, |s| s.tick).max(1);
    let slots = states.first().map_or(0, |s| s.slots.len());
    let mut builder = Builder {
        film: Film {
            total,
            scenes: vec![0],
            shots: vec![0],
            ..Film::default()
        },
        living: vec![None; slots],
        pose: vec![0; slots],
    };
    let Some(first) = states.first() else {
        return builder.film;
    };
    for slot in 0..slots {
        if first.slots[slot].drawn {
            builder.begin(first, slot, false);
            // What the first slice shows has been there from the start.
            if let Some(life) = builder.film.lives.last_mut() {
                let sample = life.samples[0];
                life.start = 0;
                life.samples = vec![sample; usize::try_from(first.tick).unwrap_or(0) + 1];
            }
        }
    }
    let view = builder.view(first);
    for t in 0..=first.tick {
        builder.set_view(t, view);
    }
    for pair in states.windows(2) {
        let [a, b] = pair else { continue };
        let shot = new_shot(a, b);
        let scene = shot && new_scene(a, b) && b.tick > 0 && b.tick < total;
        if shot && b.tick > 0 && b.tick < total && builder.film.shots.last() != Some(&b.tick) {
            builder.film.shots.push(b.tick);
        }
        let new_scene = scene && builder.film.scenes.last() != Some(&b.tick);
        if new_scene {
            builder.film.scenes.push(b.tick);
        }
        builder.views_between(a, b);
        builder.lives(a, b, new_scene);
        let view = builder.view(b);
        builder.set_view(b.tick, view);
    }
    let view = builder.film.views.last().copied().unwrap_or(FALLBACK);
    builder
        .film
        .views
        .resize(usize::try_from(total).unwrap_or(0) + 1, view);
    builder.film
}

/// Whether the film ever sets the variable a script cannot hold.
pub(super) fn sets_unknown(states: &[State]) -> bool {
    states.iter().any(|s| s.vars[VAR_UNKNOWN] != 0)
}
