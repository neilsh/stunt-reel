//! What was meant by a scene's positions and angles: paths, riders, wingmen and aims.
//!
//! Items are fitted longest-lived first and each against the fitted pose of those before it,
//! which is what a build computes, so errors do not add up and nothing hangs on itself.
#![expect(
    clippy::indexing_slicing,
    reason = "samples and ticks are within the scene's own lists"
)]

use std::collections::BTreeMap;

use glam::DVec3;

use super::fit::{Sample, fit, round, seconds, unwrapped, value};
use super::scenes::{Film, Life, View, ViewId};
use super::states::wrap;
use crate::check::LIMIT;
use crate::curve::Curve;
use crate::model::{Actor, Camera, PathRow};
use crate::pose::{Angles, Place, Pose, Rig, Turn, angles, frame, pose};
use crate::time::{Heading, Time, Value};

/// How far a rider or a wingman may be from the actor it hangs on, as a median.
const NEAR: f64 = 60.0;
/// Degrees a rider's angles to its actor may vary.
const RIDER: f64 = 3.0;
const CAMERA_RIDER: f64 = 1.5;
/// Degrees an aim may be off its actor.
const AIM: f64 = 1.6;
/// A camera pitched past this is not aimed.
const STEEP: f64 = 80.0;
/// Degrees a heading may be off the direction of travel and be left out.
const ALONG: f64 = 4.0;
const ACTOR_ANGLE: f64 = 2.0;

/// An actor of one scene: its name, its life, and its ticks from the scene's start.
#[derive(Clone, Debug)]
pub(super) struct Cast {
    pub name: String,
    pub life: usize,
    pub enter: i64,
    pub leave: i64,
}

/// A camera of one scene: its name, what it looked through and the shots it has.
#[derive(Clone, Debug)]
pub(super) struct Lens {
    pub name: String,
    pub id: ViewId,
    /// Ticks from the scene's start, each shot from its start to before its end.
    pub shots: Vec<(i64, i64)>,
}

/// One scene's cameras and actors, with positions from the middle of the island.
#[derive(Debug, Default)]
pub(super) struct Items {
    pub cameras: BTreeMap<String, Camera>,
    pub actors: BTreeMap<String, Actor>,
    /// Positions that had to be brought within a film's range.
    pub clamped: usize,
}

#[derive(Clone, Copy)]
struct Seen {
    tick: i64,
    at: DVec3,
    angles: [f64; 3],
    allow: f64,
}

fn clamp_range(at: DVec3, clamped: &mut bool) -> DVec3 {
    let within = at.clamp(DVec3::splat(-LIMIT), DVec3::splat(LIMIT));
    *clamped |= within != at;
    within
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(0.0)
}

fn path_rows(samples: &[Seen]) -> Vec<(f64, [f64; 3])> {
    let points: Vec<Sample<3>> = samples
        .iter()
        .map(|s| Sample {
            tick: s.tick,
            value: s.at.to_array(),
            allow: s.allow,
        })
        .collect();
    fit(&points)
}

fn path(rows: &[(f64, [f64; 3])]) -> Vec<PathRow> {
    rows.iter()
        .map(|&(t, at)| PathRow {
            t: Time::Seconds(t),
            at,
        })
        .collect()
}

fn angle_samples(samples: &[Seen], axis: usize, allow: impl Fn(&Seen) -> f64) -> Vec<Sample<1>> {
    unwrapped(samples.iter().map(|s| s.angles[axis]))
        .into_iter()
        .zip(samples)
        .map(|(v, s)| Sample {
            tick: s.tick,
            value: [v],
            allow: allow(s),
        })
        .collect()
}

/// A value as the curve a build reads from it.
fn curve(v: &Value) -> Curve<1> {
    match v {
        Value::Constant(v) => Curve::new(&[(0.0, [*v])]),
        Value::Rows(rows) => Curve::new(
            &rows
                .iter()
                .map(|(t, v)| {
                    let t = match t {
                        Time::Seconds(t) => *t,
                        Time::Mark(_) => 0.0,
                    };
                    (t, [*v])
                })
                .collect::<Vec<_>>(),
        ),
    }
}

/// An item's placement and angles, as both the script and a build have them.
struct Fitted<'n> {
    rig: Rig<'n>,
    at: Option<[f64; 3]>,
    path: Option<Vec<PathRow>>,
    on: Option<&'n str>,
    follow: Option<&'n str>,
    offset: [Option<f64>; 3],
    heading: Option<Value>,
    pitch: Option<Value>,
    bank: Option<Value>,
}

impl<'n> Fitted<'n> {
    fn new(place: Place<'n>) -> Self {
        Self {
            rig: Rig {
                place,
                heading: Turn::Own,
                pitch: None,
                bank: None,
                watch: None,
                inside: false,
                leave: f64::INFINITY,
            },
            at: None,
            path: None,
            on: None,
            follow: None,
            offset: [None; 3],
            heading: None,
            pitch: None,
            bank: None,
        }
    }

    fn turn(&mut self, heading: Option<Value>, pitch: Option<Value>, bank: Option<Value>) {
        self.rig.heading = heading
            .as_ref()
            .map_or(Turn::Own, |v| Turn::Curve(curve(v)));
        self.rig.pitch = pitch.as_ref().map(curve);
        self.rig.bank = bank.as_ref().map(curve);
        self.heading = heading;
        self.pitch = pitch;
        self.bank = bank;
    }

    /// The position of `samples`, standing still or along a path.
    fn placed(samples: &[Seen]) -> Self {
        let rows = path_rows(samples);
        if let [(_, at)] = rows.as_slice() {
            let mut fitted = Self::new(Place::Fixed(DVec3::from_array(*at)));
            fitted.at = Some(*at);
            fitted
        } else {
            let mut fitted = Self::new(Place::Path(Curve::new(&rows)));
            fitted.path = Some(path(&rows));
            fitted
        }
    }
}

/// An actor already fitted, which later items may hang on or watch.
struct Parent<'n> {
    name: &'n str,
    enter: i64,
    leave: i64,
    moving: bool,
}

/// How an item hangs on an actor.
struct Hung<'n> {
    name: &'n str,
    follow: bool,
    offset: DVec3,
    /// A rider's angles to its actor.
    relative: [f64; 3],
}

/// The actor `samples` ride on or keep station with, the nearest first.
fn hung<'n>(
    samples: &[Seen],
    parents: &[&Parent<'n>],
    rigs: &BTreeMap<&str, Rig<'_>>,
    within: f64,
) -> Option<Hung<'n>> {
    let mut near: Vec<(f64, &str, Vec<Pose>)> = parents
        .iter()
        .filter(|p| p.moving)
        .filter_map(|p| {
            let rig = rigs.get(p.name)?;
            let poses: Vec<Pose> = samples
                .iter()
                .map(|s| pose(rig, seconds(s.tick).min(rig.leave), rigs))
                .collect();
            let distance = median(
                samples
                    .iter()
                    .zip(&poses)
                    .map(|(s, p)| s.at.distance(p.at))
                    .collect(),
            );
            (distance <= NEAR).then_some((distance, p.name, poses))
        })
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let steady = |parent: &[Pose], full: bool| -> Option<DVec3> {
        let offsets: Vec<DVec3> = samples
            .iter()
            .zip(parent)
            .map(|(s, p)| {
                let turned = if full {
                    p.angles
                } else {
                    Angles {
                        heading: p.angles.heading,
                        ..Angles::default()
                    }
                };
                frame(turned).transpose() * (s.at - p.at)
            })
            .collect();
        let middle = DVec3::from_array(
            [0, 1, 2].map(|k| round(median(offsets.iter().map(|o| o[k]).collect()))),
        );
        samples
            .iter()
            .zip(&offsets)
            .all(|(s, o)| o.distance(middle) <= s.allow.max(0.15))
            .then_some(middle)
    };
    // A rider first: its angles hold to its actor's too.
    for (_, name, parent) in &near {
        let Some(offset) = steady(parent, true) else {
            continue;
        };
        let turned: Vec<[f64; 3]> = samples
            .iter()
            .zip(parent)
            .map(|(s, p)| {
                let [heading, pitch, bank] = s.angles;
                let own = frame(Angles {
                    heading,
                    pitch,
                    bank,
                });
                let a = angles(frame(p.angles).transpose() * own);
                [a.heading, a.pitch, a.bank]
            })
            .collect();
        let relative = [0, 1, 2].map(|k| {
            let all = unwrapped(turned.iter().map(|t| t[k]));
            round(wrap(median(all)))
        });
        if turned
            .iter()
            .all(|t| (0..3).all(|k| wrap(t[k] - relative[k]).abs() <= within))
        {
            let name = parents.iter().find(|p| p.name == *name)?.name;
            return Some(Hung {
                name,
                follow: false,
                offset,
                relative,
            });
        }
    }
    near.iter().find_map(|(_, name, parent)| {
        let offset = steady(parent, false)?;
        let name = parents.iter().find(|p| p.name == *name)?.name;
        Some(Hung {
            name,
            follow: true,
            offset,
            relative: [0.0; 3],
        })
    })
}

/// Fits one moving item that hangs on an actor. `allow` is the tolerance of its own angles.
fn hang<'n>(
    fitted: &mut Fitted<'n>,
    to: &Hung<'n>,
    samples: &[Seen],
    rigs: &BTreeMap<&str, Rig<'_>>,
    allow: impl Fn(&Seen) -> f64 + Copy,
) {
    fitted.path = None;
    fitted.offset = to.offset.to_array().map(|v| (v != 0.0).then_some(v));
    if !to.follow {
        fitted.rig.place = Place::On(to.name, to.offset);
        fitted.on = Some(to.name);
        let [heading, pitch, bank] = to
            .relative
            .map(|v| (v.abs() > 0.5).then_some(Value::Constant(v)));
        fitted.turn(heading, pitch, bank);
        return;
    }
    fitted.rig.place = Place::Follow(to.name, to.offset);
    fitted.follow = Some(to.name);
    let Some(parent) = rigs.get(to.name) else {
        return;
    };
    let alongside = samples.iter().all(|s| {
        let p = pose(parent, seconds(s.tick).min(parent.leave), rigs);
        wrap(s.angles[0] - p.angles.heading).abs() <= RIDER
    });
    let heading = if alongside {
        None
    } else {
        value(&angle_samples(samples, 0, allow), f64::INFINITY)
    };
    let pitch = value(&angle_samples(samples, 1, allow), 0.0);
    let bank = value(&angle_samples(samples, 2, allow), 0.0);
    fitted.turn(heading, pitch, bank);
}

/// Fits the angles of an item that stands or moves by itself.
fn turn(
    fitted: &mut Fitted<'_>,
    samples: &[Seen],
    rigs: &BTreeMap<&str, Rig<'_>>,
    allow: impl Fn(&Seen) -> f64 + Copy,
) {
    let along = matches!(fitted.rig.place, Place::Path(_))
        && samples.iter().all(|s| {
            let p = pose(&fitted.rig, seconds(s.tick), rigs);
            wrap(s.angles[0] - p.angles.heading).abs() <= ALONG
        });
    let heading = if along {
        None
    } else {
        // Without a path, a missing heading is 0; with one it is the way of travel.
        let default = if fitted.path.is_some() {
            f64::INFINITY
        } else {
            0.0
        };
        value(&angle_samples(samples, 0, allow), default)
    };
    let pitch = value(&angle_samples(samples, 1, allow), 0.0);
    let bank = value(&angle_samples(samples, 2, allow), 0.0);
    fitted.turn(heading, pitch, bank);
}

/// An actor's samples, with how far a path may be from each as the camera sees it.
fn actor_samples(film: &Film, start: i64, cast: &Cast, clamped: &mut bool) -> Vec<Seen> {
    let life: &Life = &film.lives[cast.life];
    (cast.enter..=cast.leave)
        .map(|tick| {
            let (at, angles) = life.sample(start + tick);
            let view = view_at(film, start + tick);
            let distance = at.distance(view.at);
            Seen {
                tick,
                at: clamp_range(at, clamped),
                angles,
                allow: (0.012 * distance / view.zoom.max(0.05)).clamp(0.12, 20.0),
            }
        })
        .collect()
}

fn view_at(film: &Film, t: i64) -> View {
    let i = usize::try_from(t).unwrap_or(0).min(film.views.len() - 1);
    film.views[i]
}

/// A camera's samples: the ticks of its shots.
fn camera_samples(
    film: &Film,
    start: i64,
    lens: &Lens,
    actors: &[(Vec<Seen>, &Cast)],
    clamped: &mut bool,
) -> Vec<(Seen, f64)> {
    let mut out = Vec::new();
    for &(from, to) in &lens.shots {
        for tick in from..to {
            let view = view_at(film, start + tick);
            let nearest = actors
                .iter()
                .filter(|(_, c)| (c.enter..=c.leave).contains(&tick))
                .filter_map(|(samples, c)| {
                    let i = usize::try_from(tick - c.enter).ok()?;
                    Some(samples.get(i)?.at.distance(view.at))
                })
                .fold(30.0f64, f64::min);
            out.push((
                Seen {
                    tick,
                    at: clamp_range(view.at, clamped),
                    angles: view.angles,
                    allow: (0.012 * nearest / view.zoom.max(0.05)).clamp(0.06, 2.0),
                },
                view.zoom,
            ));
        }
    }
    out.sort_by_key(|s| s.0.tick);
    out
}

/// The actor the camera keeps looking at, if there is one.
fn aimed<'n>(
    samples: &[Seen],
    cam: &Rig<'_>,
    parents: &[&Parent<'n>],
    rigs: &BTreeMap<&str, Rig<'_>>,
) -> Option<&'n str> {
    if samples.iter().any(|s| wrap(s.angles[1]).abs() > STEEP) {
        return None;
    }
    let looks: Vec<(DVec3, DVec3, f64)> = samples
        .iter()
        .map(|s| {
            let [heading, pitch, bank] = s.angles;
            let ahead = frame(Angles {
                heading,
                pitch,
                bank,
            })
            .y_axis;
            let t = seconds(s.tick);
            (pose(cam, t, rigs).at, ahead, t)
        })
        .collect();
    parents
        .iter()
        .filter_map(|p| {
            let rig = rigs.get(p.name)?;
            let mut worst = 0.0f64;
            for &(eye, ahead, t) in &looks {
                let to = pose(rig, t.min(rig.leave), rigs).at - eye;
                if to.length() < 1e-3 {
                    return None;
                }
                worst = worst.max(ahead.angle_between(to).to_degrees());
                if worst > AIM {
                    return None;
                }
            }
            Some((worst, p.name))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, name)| name)
}

fn zoom_value(samples: &[(Seen, f64)], clamped: &mut bool) -> Option<Value> {
    let samples: Vec<Sample<1>> = samples
        .iter()
        .map(|(s, zoom)| {
            let within = zoom.clamp(0.05, 7.99);
            *clamped |= (within - zoom).abs() > 1e-9;
            Sample {
                tick: s.tick,
                value: [within],
                allow: 0.03 * within,
            }
        })
        .collect();
    value(&samples, 1.0)
}

/// The cameras and actors of the scene that starts at film tick `start`. `zooms` counts
/// cameras whose zoom was brought within range.
pub(super) fn relate(
    film: &Film,
    start: i64,
    cast: &[Cast],
    lenses: &[Lens],
    zooms: &mut usize,
) -> Items {
    let mut items = Items::default();
    let mut order: Vec<&Cast> = cast.iter().collect();
    order.sort_by(|a, b| {
        (b.leave - b.enter)
            .cmp(&(a.leave - a.enter))
            .then_with(|| a.name.cmp(&b.name))
    });

    let mut rigs: BTreeMap<&str, Rig<'_>> = BTreeMap::new();
    let mut parents: Vec<Parent<'_>> = Vec::new();
    let mut seen: Vec<(Vec<Seen>, &Cast)> = Vec::new();
    for c in order {
        let mut clamped = false;
        let samples = actor_samples(film, start, c, &mut clamped);
        items.clamped += usize::from(clamped);
        let mut fitted = Fitted::placed(&samples);
        let cover: Vec<&Parent<'_>> = parents
            .iter()
            .filter(|p| p.enter <= c.enter && p.leave >= c.leave)
            .collect();
        let to = fitted
            .path
            .is_some()
            .then(|| hung(&samples, &cover, &rigs, RIDER))
            .flatten();
        let moving = fitted.path.is_some();
        match to {
            Some(to) => hang(&mut fitted, &to, &samples, &rigs, |_| ACTOR_ANGLE),
            None => turn(&mut fitted, &samples, &rigs, |_| ACTOR_ANGLE),
        }
        items.actors.insert(
            c.name.clone(),
            Actor {
                at: fitted.at,
                path: fitted.path.take(),
                on: fitted.on.map(str::to_owned),
                follow: fitted.follow.map(str::to_owned),
                right: fitted.offset[0],
                ahead: fitted.offset[1],
                up: fitted.offset[2],
                origin: None,
                heading: fitted.heading.take().map(Heading::Value),
                pitch: fitted.pitch.take(),
                bank: fitted.bank.take(),
                enter: (c.enter > 0).then(|| Time::Seconds(seconds(c.enter))),
                leave: None,
            },
        );
        fitted.rig.leave = seconds(c.leave);
        rigs.insert(&c.name, fitted.rig);
        parents.push(Parent {
            name: &c.name,
            enter: c.enter,
            leave: c.leave,
            moving,
        });
        seen.push((samples, c));
    }

    for lens in lenses {
        let mut clamped = false;
        let samples = camera_samples(film, start, lens, &seen, &mut clamped);
        items.clamped += usize::from(clamped);
        let mut zoomed = false;
        let zoom = zoom_value(&samples, &mut zoomed);
        *zooms += usize::from(zoomed);
        // An actor is there for a camera when it is there for all its shots.
        let cover: Vec<&Parent<'_>> = parents
            .iter()
            .filter(|p| {
                lens.shots
                    .iter()
                    .all(|&(from, to)| p.enter <= from && p.leave >= to)
            })
            .collect();
        if let ViewId::Inside(life) = lens.id
            && let Some(rider) = seen.iter().find(|(_, c)| c.life == life)
            && cover.iter().any(|p| p.name == rider.1.name)
        {
            items.cameras.insert(
                lens.name.clone(),
                Camera {
                    on: Some(rider.1.name.clone()),
                    inside: Some(true),
                    zoom,
                    ..Camera::default()
                },
            );
            continue;
        }
        let samples: Vec<Seen> = samples.into_iter().map(|s| s.0).collect();
        let mut fitted = Fitted::placed(&samples);
        let allow = |s: &Seen| {
            let zoom = view_at(film, start + s.tick).zoom;
            0.7 / zoom.max(1.0).sqrt()
        };
        let to = fitted
            .path
            .is_some()
            .then(|| hung(&samples, &cover, &rigs, CAMERA_RIDER))
            .flatten();
        match to {
            Some(to) => hang(&mut fitted, &to, &samples, &rigs, allow),
            None => turn(&mut fitted, &samples, &rigs, allow),
        }
        // A rider turns with its actor, so it is not also aimed.
        let watch = if fitted.on.is_none() {
            aimed(&samples, &fitted.rig, &cover, &rigs)
        } else {
            None
        };
        if watch.is_some() {
            fitted.heading = None;
            fitted.pitch = None;
        }
        items.cameras.insert(
            lens.name.clone(),
            Camera {
                at: fitted.at,
                path: fitted.path.take(),
                on: fitted.on.map(str::to_owned),
                follow: fitted.follow.map(str::to_owned),
                right: fitted.offset[0],
                ahead: fitted.offset[1],
                up: fitted.offset[2],
                origin: None,
                heading: fitted.heading.take().map(Heading::Value),
                pitch: fitted.pitch.take(),
                bank: fitted.bank.take(),
                watch: watch.map(str::to_owned),
                zoom,
                inside: None,
            },
        );
    }
    items
}
