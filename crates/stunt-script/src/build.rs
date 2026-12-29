//! A checked script as a film.
#![expect(
    clippy::indexing_slicing,
    reason = "objects, shots and rigs are looked up by indices and names this module made"
)]

use std::collections::{BTreeMap, BTreeSet};

use glam::DVec3;
use stunt_core::flm::{Epilogue, FlmDocument, FlmError};

use crate::check::{LIMIT, Names, RATE, check, number, tick};
use crate::curve::Curve;
use crate::model::{Actor, Camera, Explosion, Scene, Script, trailing_id};
use crate::pose::{Angles, Place, Pose, Rig, Turn, frame, pose};
use crate::problem::{Problem, Severity};
use crate::slices::slices;
use crate::slots::{Life, Slots, View, allocate};
use crate::time::{Heading, Time, Value};

/// The longest film a script can ask for, in seconds.
const LONGEST: f64 = 3600.0;
/// Metres a second.
const BULLET_SPEED: f64 = 92.8;
/// Ticks a bullet lives at most.
pub(crate) const BULLET_LIFE: i64 = 100;
/// The shape before the first of the eight explosions.
const EXPLOSION_SHAPE: u16 = 0x104;
pub(crate) const EXPLOSION_LIFE: i64 = 32;

/// Why a script did not build.
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    /// The errors the script has, among them what only a build can tell.
    #[error("the script has {} errors", .0.len())]
    Problems(Vec<Problem>),
    /// The film could not be written.
    #[error(transparent)]
    Film(#[from] FlmError),
}

fn error(place: String, text: String) -> Problem {
    Problem {
        severity: Severity::Error,
        place,
        text,
    }
}

/// Builds `script` into a film.
///
/// # Errors
/// [`BuildError::Problems`] when the script has an error, needs more slots than a film has,
/// is over an hour, or puts something past a film's range.
pub fn build(script: &Script) -> Result<FlmDocument, BuildError> {
    let errors: Vec<Problem> = check(script, &Names::default())
        .into_iter()
        .filter(|p| p.severity == Severity::Error)
        .collect();
    if !errors.is_empty() {
        return Err(BuildError::Problems(errors));
    }
    let scenes: Vec<(&str, &Scene)> = script
        .order
        .iter()
        .filter_map(|name| Some((name.as_str(), script.scenes.get(name)?)))
        .collect();
    let total: f64 = scenes.iter().map(|(_, s)| s.length).sum();
    if total > LONGEST {
        return Err(BuildError::Problems(vec![error(
            "order".to_owned(),
            format!(
                "the film is {} s long; stuntreel builds at most {} s",
                number(total),
                number(LONGEST)
            ),
        )]));
    }

    let mut film = Film::default();
    let mut start = 0;
    for &(name, scene) in &scenes {
        let plan = film.plan(script, name, scene, start);
        start += plan.length;
        film.scenes.push(plan);
    }
    film.write()
}

/// The film tick a script's `time` rounds to.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a checked time is within the hour a film may last"
)]
pub(crate) fn ticks(seconds: f64) -> i64 {
    tick(seconds) as i64
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a film's ticks are within an hour"
)]
pub(crate) fn seconds(ticks: i64) -> f64 {
    ticks as f64 / RATE
}

/// A time of `scene` in seconds, as written. The check has refused unknown marks.
pub(crate) fn written(scene: &Scene, time: &Time) -> f64 {
    match time {
        Time::Seconds(v) => *v,
        Time::Mark(mark) => scene.marks.get(mark).copied().unwrap_or(0.0),
    }
}

pub(crate) fn curve(scene: &Scene, value: &Value) -> Curve<1> {
    match value {
        Value::Constant(v) => Curve::new(&[(0.0, [*v])]),
        Value::Rows(rows) => Curve::new(
            &rows
                .iter()
                .map(|(t, v)| (written(scene, t), [*v]))
                .collect::<Vec<_>>(),
        ),
    }
}

/// A camera or an actor, field for field.
struct Item<'a> {
    at: Option<[f64; 3]>,
    path: Option<&'a [crate::model::PathRow]>,
    on: Option<&'a str>,
    follow: Option<&'a str>,
    offset: DVec3,
    origin: Option<&'a str>,
    heading: Option<&'a Heading>,
    pitch: Option<&'a Value>,
    bank: Option<&'a Value>,
}

fn origin(script: &Script, scene: &Scene, own: Option<&str>) -> DVec3 {
    own.or(scene.origin.as_deref())
        .and_then(|name| script.places.get(name))
        .map_or(DVec3::ZERO, |&[east, north]| DVec3::new(east, north, 0.0))
}

fn rig<'a>(script: &Script, scene: &Scene, item: &Item<'a>) -> Rig<'a> {
    let from = origin(script, scene, item.origin);
    let place = if let Some(on) = item.on {
        Place::On(on, item.offset)
    } else if let Some(follow) = item.follow {
        Place::Follow(follow, item.offset)
    } else if let Some(path) = item.path {
        Place::Path(Curve::new(
            &path
                .iter()
                .map(|row| {
                    (
                        written(scene, &row.t),
                        (DVec3::from_array(row.at) + from).to_array(),
                    )
                })
                .collect::<Vec<_>>(),
        ))
    } else {
        Place::Fixed(item.at.map_or(DVec3::ZERO, DVec3::from_array) + from)
    };
    Rig {
        place,
        heading: match item.heading {
            Some(Heading::Value(v)) => Turn::Curve(curve(scene, v)),
            Some(Heading::Path) | None => Turn::Own,
        },
        pitch: item.pitch.map(|v| curve(scene, v)),
        bank: item.bank.map(|v| curve(scene, v)),
        watch: None,
        inside: false,
        leave: f64::INFINITY,
    }
}

fn offset(right: Option<f64>, ahead: Option<f64>, up: Option<f64>) -> DVec3 {
    DVec3::new(
        right.unwrap_or(0.0),
        ahead.unwrap_or(0.0),
        up.unwrap_or(0.0),
    )
}

fn actor_rig<'a>(script: &Script, scene: &Scene, a: &'a Actor) -> Rig<'a> {
    let item = Item {
        at: a.at,
        path: a.path.as_deref(),
        on: a.on.as_deref(),
        follow: a.follow.as_deref(),
        offset: offset(a.right, a.ahead, a.up),
        origin: a.origin.as_deref(),
        heading: a.heading.as_ref(),
        pitch: a.pitch.as_ref(),
        bank: a.bank.as_ref(),
    };
    let mut rig = rig(script, scene, &item);
    if let Some(leave) = &a.leave {
        rig.leave = seconds(ticks(written(scene, leave)));
    }
    rig
}

fn camera_rig<'a>(script: &Script, scene: &Scene, c: &'a Camera) -> Rig<'a> {
    let item = Item {
        at: c.at,
        path: c.path.as_deref(),
        on: c.on.as_deref(),
        follow: c.follow.as_deref(),
        offset: offset(c.right, c.ahead, c.up),
        origin: c.origin.as_deref(),
        heading: c.heading.as_ref(),
        pitch: c.pitch.as_ref(),
        bank: c.bank.as_ref(),
    };
    let mut rig = rig(script, scene, &item);
    rig.watch = c.watch.as_deref();
    rig.inside = c.inside == Some(true);
    rig
}

/// Whether a value changes nothing.
fn constant(value: Option<&Value>) -> bool {
    !matches!(value, Some(Value::Rows(_)))
}

/// A thing that takes a slot.
pub(crate) enum Thing<'a> {
    Actor {
        name: &'a str,
        shape: u16,
        still: bool,
    },
    Camera(&'a str),
    Bullet {
        from: DVec3,
        velocity: DVec3,
        angles: Angles,
    },
    Explosion {
        shape: u16,
        at: DVec3,
    },
}

/// A thing and the film ticks it is there for.
pub(crate) struct Object<'a> {
    pub(crate) thing: Thing<'a>,
    pub(crate) start: i64,
    pub(crate) end: i64,
}

pub(crate) struct Shot<'a> {
    pub(crate) camera: &'a str,
    pub(crate) start: i64,
    pub(crate) end: i64,
    /// The thing viewed through: a camera of the shot's own, or an actor.
    pub(crate) object: usize,
}

/// One scene as it plays, in film ticks but for its curves, which use its own seconds.
pub(crate) struct Plan<'a> {
    pub(crate) script: &'a Script,
    pub(crate) name: &'a str,
    pub(crate) scene: &'a Scene,
    pub(crate) start: i64,
    pub(crate) length: i64,
    pub(crate) actors: BTreeMap<&'a str, Rig<'a>>,
    pub(crate) cameras: BTreeMap<&'a str, Rig<'a>>,
    pub(crate) zoom: BTreeMap<&'a str, Curve<1>>,
    pub(crate) shots: Vec<Shot<'a>>,
}

#[derive(Default)]
pub(crate) struct Film<'a> {
    pub(crate) scenes: Vec<Plan<'a>>,
    pub(crate) objects: Vec<Object<'a>>,
    pub(crate) lives: Vec<Life>,
    pub(crate) problems: Vec<Problem>,
    pub(crate) seen: BTreeSet<String>,
}

impl<'a> Film<'a> {
    fn add(&mut self, thing: Thing<'a>, start: i64, end: i64, rank: u8, name: &str) -> usize {
        self.objects.push(Object { thing, start, end });
        self.lives.push(Life {
            start,
            end,
            rank,
            name: name.to_owned(),
        });
        self.objects.len() - 1
    }

    /// Reports `at` when a film cannot hold it, once for each place.
    pub(crate) fn in_range(&mut self, at: DVec3, place: impl Fn() -> String) {
        if let Some(v) = at
            .to_array()
            .into_iter()
            .find(|v| v.abs() > LIMIT || v.is_nan())
        {
            let place = place();
            if self.seen.insert(place.clone()) {
                self.problems.push(error(
                    place,
                    format!(
                        "{} m is past the {} m a film can hold",
                        number((v * 10.0).round() / 10.0),
                        number(LIMIT)
                    ),
                ));
            }
        }
    }

    fn plan(
        &mut self,
        script: &'a Script,
        name: &'a str,
        scene: &'a Scene,
        start: i64,
    ) -> Plan<'a> {
        let length = ticks(scene.length);
        let actors: BTreeMap<&str, Rig<'a>> = scene
            .actors
            .iter()
            .map(|(n, a)| (n.as_str(), actor_rig(script, scene, a)))
            .collect();
        let cameras: BTreeMap<&str, Rig<'a>> = scene
            .cameras
            .iter()
            .map(|(n, c)| (n.as_str(), camera_rig(script, scene, c)))
            .collect();
        let zoom = scene
            .cameras
            .iter()
            .map(|(n, c)| {
                let zoom = c
                    .zoom
                    .as_ref()
                    .map_or_else(|| Curve::new(&[(0.0, [1.0])]), |v| curve(scene, v));
                (n.as_str(), zoom)
            })
            .collect();

        // Actors first, so shots from inside and explosions can find them.
        let mut lives: BTreeMap<&str, usize> = BTreeMap::new();
        for (n, a) in &scene.actors {
            let enter = a.enter.as_ref().map_or(0, |t| ticks(written(scene, t)));
            let leave = a
                .leave
                .as_ref()
                .map_or(length, |t| ticks(written(scene, t)));
            let thing = Thing::Actor {
                name: n,
                shape: script.cast.get(n).and_then(|m| trailing_id(m)).unwrap_or(0),
                still: a.at.is_some()
                    && constant(match &a.heading {
                        Some(Heading::Value(v)) => Some(v),
                        _ => None,
                    })
                    && constant(a.pitch.as_ref())
                    && constant(a.bank.as_ref()),
            };
            let index = self.add(thing, start + enter, start + leave, 0, n);
            lives.insert(n, index);
        }

        let cuts: Vec<(i64, &str)> = scene
            .cuts
            .iter()
            .map(|(t, c)| (ticks(written(scene, t)), c.as_str()))
            .collect();
        let mut shots = Vec::with_capacity(cuts.len());
        for (i, &(from, camera)) in cuts.iter().enumerate() {
            let to = cuts.get(i + 1).map_or(length, |&(t, _)| t);
            let inside = cameras
                .get(camera)
                .filter(|rig| rig.inside)
                .and_then(|rig| match rig.place {
                    Place::On(actor, _) => lives.get(actor).copied(),
                    _ => None,
                });
            let object = inside.unwrap_or_else(|| {
                self.add(Thing::Camera(camera), start + from, start + to, 0, "")
            });
            shots.push(Shot {
                camera,
                start: start + from,
                end: start + to,
                object,
            });
        }

        let plan = Plan {
            script,
            name,
            scene,
            start,
            length,
            actors,
            cameras,
            zoom,
            shots,
        };
        self.guns(&plan);
        for explosion in &scene.explosions {
            self.explosion(script, &plan, explosion);
        }
        plan
    }

    fn guns(&mut self, plan: &Plan<'a>) {
        let scene = plan.scene;
        for gun in &scene.guns {
            let Some(rig) = plan.actors.get(gun.from.as_str()) else {
                continue;
            };
            // Event times are rounded to a tick first.
            let first = seconds(ticks(written(scene, &gun.start)));
            let stop = ticks(written(scene, &gun.stop));
            for k in 0u32.. {
                let at = ticks(first + f64::from(k) / gun.per_second);
                if at > stop || at >= plan.length {
                    break;
                }
                let Pose { at: from, angles } = pose(rig, seconds(at), &plan.actors);
                if from.z <= 0.0 {
                    continue;
                }
                let velocity = frame(angles).y_axis * BULLET_SPEED;
                let mut life = BULLET_LIFE;
                if velocity.z < 0.0 {
                    #[expect(
                        clippy::cast_possible_truncation,
                        reason = "a slow fall from high up saturates, and the life caps it"
                    )]
                    let to_sea = (from.z / -velocity.z * RATE).ceil() as i64;
                    life = life.min(to_sea.max(1));
                }
                let thing = Thing::Bullet {
                    from,
                    velocity,
                    angles,
                };
                let start = plan.start + at;
                let end = start + life.min(plan.length - at);
                self.add(thing, start, end, 1, "");
            }
        }
    }

    fn explosion(&mut self, script: &Script, plan: &Plan<'a>, explosion: &Explosion) {
        let scene = plan.scene;
        let t = ticks(written(scene, &explosion.t));
        let at = match (&explosion.on, explosion.at) {
            (Some(actor), _) => plan
                .actors
                .get(actor.as_str())
                .map(|rig| pose(rig, seconds(t).min(rig.leave), &plan.actors).at),
            (None, at) => at.map(|at| {
                DVec3::from_array(at) + origin(script, scene, explosion.origin.as_deref())
            }),
        };
        let Some(at) = at else {
            return;
        };
        self.in_range(at, || format!("scene {}, explosions", plan.name));
        let thing = Thing::Explosion {
            shape: EXPLOSION_SHAPE + u16::try_from(explosion.size).unwrap_or(1),
            at,
        };
        let start = plan.start + t;
        let end = plan.start + (t + EXPLOSION_LIFE).min(plan.length);
        self.add(thing, start, end, 2, "");
    }

    fn slots(&mut self) -> Result<Slots, BuildError> {
        let shots: Vec<View> = self
            .scenes
            .iter()
            .flat_map(|plan| &plan.shots)
            .map(|shot| match self.objects[shot.object].thing {
                Thing::Camera(_) => View::Camera(shot.object),
                _ => View::Inside(shot.object),
            })
            .collect();
        allocate(&self.lives, &shots).map_err(|full| {
            let start = self.lives[full.life].start;
            let (name, at) = self
                .scenes
                .iter()
                .rev()
                .find(|p| p.start <= start)
                .map_or(("", 0), |p| (p.name, start - p.start));
            let text = if full.inside {
                "too many actors with a camera inside at once (a film holds 6, or fewer when \
                 shots go from one to another)"
            } else {
                "too many things at once (a film holds 62 beside its cameras, or fewer when an \
                 actor with a camera inside enters late)"
            };
            BuildError::Problems(vec![error(
                format!("scene {name}, {} s", number(seconds(at))),
                text.to_owned(),
            )])
        })
    }

    fn write(mut self) -> Result<FlmDocument, BuildError> {
        let slots = self.slots()?;
        let slices = slices(&mut self, slots)?;
        if !self.problems.is_empty() {
            return Err(BuildError::Problems(self.problems));
        }
        let mut film = FlmDocument::default();
        *film.slices_mut() = slices;
        *film.epilogue_mut() = Some(Epilogue::new());
        film.validate()?;
        Ok(film)
    }
}

#[cfg(test)]
mod tests {
    use stunt_core::flm::FilmTimeline;

    use super::{build, curve};
    use crate::load;

    #[test]
    fn the_sun_crosses_noon_the_short_way() {
        for (length, rows) in [
            (8, "[[0, -10], [8, 10]]"),
            (8, "[[0, 10], [8, -10]]"),
            (8, "[[0, 0], [8, -30]]"),
            (8, "[[0, 350], [8, 360]]"),
            (8, "[[0, 10], [4, 0], [8, 10]]"),
            (8, "[[0, -10], [4, 0], [8, -10]]"),
            (70, "[[0, -30], [60, 0], [70, 0]]"),
            (8, "[[0, -10], [1.05, 0], [8, 0]]"),
        ] {
            let script = load(&format!(
                "format_version = 1\ntitle = \"t\"\norder = [\"a\"]\n[scenes.a]\n\
                 length = {length}\ncuts = [[0, \"c\"]]\nsun = {rows}\n\
                 [scenes.a.cameras.c]\nat = [0, 0, 1]\n"
            ))
            .expect("loads");
            let scene = &script.scenes["a"];
            let sun = curve(scene, scene.sun.as_ref().expect("a sun"));
            let bytes = build(&script).expect("builds").to_bytes().expect("encodes");
            let film = FilmTimeline::from_bytes(&bytes).expect("a film");
            for t in 0..=film.total_ticks() {
                #[expect(clippy::cast_precision_loss, reason = "a few thousand ticks")]
                let sky = film.sample(t as f32).expect("a record").palette.sky;
                let found = f64::from(sky) * 360.0 / 65536.0;
                let wanted = sun.at(f64::from(t) / 50.0)[0];
                let off = (found - wanted + 180.0).rem_euclid(360.0) - 180.0;
                assert!(off.abs() <= 0.1, "{rows} tick {t}: {found}, not {wanted}");
            }
        }
    }
}
