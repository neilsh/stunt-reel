//! Angles, the film's words for them and for positions, and where each camera and actor is.
//!
//! Positions are `(east, north, up)` metres. A film holds DOS axes, `(-east, -up, -north)`
//! in 16.16 fixed point, and angle words `[rz, rx, ry]` = `[bank, pitch, 180 - heading]`.

#![expect(
    clippy::indexing_slicing,
    reason = "a path's times and values have one length, and segments are within it"
)]

use std::collections::BTreeMap;

use glam::{DMat3, DVec3};

use crate::curve::Curve;

/// Degrees: heading 0 is north and 90 east, a positive pitch is nose up and a positive bank
/// is right wing down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Angles {
    pub heading: f64,
    pub pitch: f64,
    pub bank: f64,
}

/// The frame `a` turns to: columns right, ahead and up.
pub(crate) fn frame(a: Angles) -> DMat3 {
    let (h, p, b) = (
        a.heading.to_radians(),
        a.pitch.to_radians(),
        a.bank.to_radians(),
    );
    let ahead = DVec3::new(h.sin() * p.cos(), h.cos() * p.cos(), p.sin());
    let level_right = DVec3::new(h.cos(), -h.sin(), 0.0);
    let level_up = level_right.cross(ahead);
    DMat3::from_cols(
        level_right * b.cos() - level_up * b.sin(),
        ahead,
        level_up * b.cos() + level_right * b.sin(),
    )
}

/// The angles of a frame. Straight up or down, the bank is taken as zero.
pub(crate) fn angles(m: DMat3) -> Angles {
    let (right, ahead) = (m.x_axis, m.y_axis);
    let level = ahead.x.hypot(ahead.y);
    let heading = if level > 1e-9 {
        ahead.x.atan2(ahead.y)
    } else {
        (-right.y).atan2(right.x)
    };
    let level_right = DVec3::new(heading.cos(), -heading.sin(), 0.0);
    let level_up = level_right.cross(ahead);
    Angles {
        heading: heading.to_degrees(),
        pitch: ahead.z.atan2(level).to_degrees(),
        bank: (-right.dot(level_up))
            .atan2(right.dot(level_right))
            .to_degrees(),
    }
}

/// `degrees` in the film's binary angle, 65,536 to the turn, before the modulo.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a script's angles are within a few turns; a wild one saturates"
)]
pub(crate) fn binary_angle(degrees: f64) -> i64 {
    (degrees * 65536.0 / 360.0).round() as i64
}

/// The low word of a binary angle.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the remainder is in 0..65536"
)]
pub(crate) fn word(binary: i64) -> u16 {
    binary.rem_euclid(65536) as u16
}

/// The film's words `[rz, rx, ry]` for `a`.
pub(crate) fn to_words(a: Angles) -> [u16; 3] {
    [a.bank, a.pitch, 180.0 - a.heading].map(|d| word(binary_angle(d)))
}

/// `p` in the film's axes and fixed point. `p` is within the film's range, which the caller
/// checks.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a position within 32,767 m fits 16.16"
)]
pub(crate) fn to_fixed(p: DVec3) -> [i32; 3] {
    [-p.x, -p.z, -p.y].map(|v| (v * 65536.0).round() as i32)
}

/// Where a camera or actor is, and which way it is turned.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    pub at: DVec3,
    pub angles: Angles,
}

/// How an item is placed.
#[derive(Clone, Debug)]
pub(crate) enum Place<'a> {
    Fixed(DVec3),
    Path(Curve<3>),
    /// Turned by all of an actor's angles.
    On(&'a str, DVec3),
    /// Turned by an actor's heading.
    Follow(&'a str, DVec3),
}

/// A heading that may follow the direction of travel.
#[derive(Clone, Debug)]
pub(crate) enum Turn {
    Curve(Curve<1>),
    /// No heading: the direction of travel, the actor's, or zero, by how the item is placed.
    Own,
}

/// A camera or actor of one scene, ready to be asked where it is.
#[derive(Clone, Debug)]
pub(crate) struct Rig<'a> {
    pub place: Place<'a>,
    pub heading: Turn,
    pub pitch: Option<Curve<1>>,
    pub bank: Option<Curve<1>>,
    /// The actor a camera aims at.
    pub watch: Option<&'a str>,
    /// Looks out of the actor it is on.
    pub inside: bool,
    /// Seconds after which others see it where it was then.
    pub leave: f64,
}

fn degrees(curve: Option<&Curve<1>>, t: f64) -> f64 {
    curve.map_or(0.0, |c| c.at(t)[0])
}

/// The heading a path travels at `t`; standing still, that of the nearest movement in time.
fn travel(path: &Curve<3>, t: f64) -> f64 {
    let heading = |d: [f64; 3]| (d[0].hypot(d[1]) > 1e-9).then(|| d[0].atan2(d[1]).to_degrees());
    if let Some(h) = heading(path.slope_at(t)) {
        return h;
    }
    let (times, values) = (path.times(), path.values());
    let chord = |k: usize| {
        let (from, to) = (values[k], values[k + 1]);
        [to[0] - from[0], to[1] - from[1], 0.0]
    };
    let moves = |&k: &usize| chord(k)[0].hypot(chord(k)[1]) > 0.0;
    let away = |k: usize| (times[k] - t).max(t - times[k + 1]).max(0.0);
    let Some(k) = (0..times.len().saturating_sub(1))
        .filter(moves)
        .min_by(|&a, &b| away(a).total_cmp(&away(b)))
    else {
        return 0.0;
    };
    // Just inside the segment: a flat end has no direction of its own.
    let inset = (times[k + 1] - times[k]) * 1e-3;
    let near = t.clamp(times[k] + inset, times[k + 1] - inset);
    heading(path.slope_at(near))
        .or_else(|| heading(chord(k)))
        .unwrap_or(0.0)
}

/// Where `rig` is `t` seconds into its scene. `actors` holds the rigs it may hang on or watch;
/// loops among them have been refused.
pub(crate) fn pose(rig: &Rig<'_>, t: f64, actors: &BTreeMap<&str, Rig<'_>>) -> Pose {
    let other = |name: &str| {
        actors.get(name).map_or_else(
            || Pose {
                at: DVec3::ZERO,
                angles: Angles::default(),
            },
            |a| pose(a, t.min(a.leave), actors),
        )
    };
    let own_heading = |otherwise: f64| match &rig.heading {
        Turn::Curve(c) => c.at(t)[0],
        Turn::Own => otherwise,
    };
    let pitch = degrees(rig.pitch.as_ref(), t);
    let bank = degrees(rig.bank.as_ref(), t);
    let mut placed = match &rig.place {
        Place::Fixed(at) => Pose {
            at: *at,
            angles: Angles {
                heading: own_heading(0.0),
                pitch,
                bank,
            },
        },
        Place::Path(path) => Pose {
            at: DVec3::from_array(path.at(t)),
            angles: Angles {
                heading: match &rig.heading {
                    Turn::Curve(c) => c.at(t)[0],
                    Turn::Own => travel(path, t),
                },
                pitch,
                bank,
            },
        },
        Place::On(name, offset) => {
            let parent = other(name);
            let turned = frame(parent.angles);
            if rig.inside {
                return parent;
            }
            let relative = Angles {
                heading: own_heading(0.0),
                pitch,
                bank,
            };
            Pose {
                at: parent.at + turned * *offset,
                angles: angles(turned * frame(relative)),
            }
        }
        Place::Follow(name, offset) => {
            let parent = other(name);
            let level = frame(Angles {
                heading: parent.angles.heading,
                ..Angles::default()
            });
            Pose {
                at: parent.at + level * *offset,
                angles: Angles {
                    heading: own_heading(parent.angles.heading),
                    pitch,
                    bank,
                },
            }
        }
    };
    if let Some(watch) = rig.watch {
        let to = other(watch).at - placed.at;
        let level = to.x.hypot(to.y);
        if level > 1e-9 {
            placed.angles.heading = to.x.atan2(to.y).to_degrees();
        }
        placed.angles.pitch = to.z.atan2(level).to_degrees();
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::{Angles, angles, frame, to_fixed, to_words};
    use glam::DVec3;

    fn turned(heading: f64, pitch: f64, bank: f64) -> Angles {
        Angles {
            heading,
            pitch,
            bank,
        }
    }

    #[test]
    fn angles_come_back_from_their_frame() {
        for h in [-170.0, -90.0, -1.0, 0.0, 45.0, 90.0, 179.0] {
            for p in [-88.0, -45.0, 0.0, 30.0, 88.0] {
                for b in [-179.0, -90.0, 0.0, 15.0, 135.0] {
                    let a = angles(frame(turned(h, p, b)));
                    assert!(
                        (a.heading - h).abs() < 1e-6
                            && (a.pitch - p).abs() < 1e-6
                            && (a.bank - b).abs() < 1e-6,
                        "{h} {p} {b} gave {a:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_positive_bank_puts_the_right_wing_down_and_pitch_the_nose_up() {
        let level = frame(turned(0.0, 0.0, 0.0));
        assert!(level.x_axis.abs_diff_eq(DVec3::X, 1e-12), "right is east");
        assert!(level.y_axis.abs_diff_eq(DVec3::Y, 1e-12), "ahead is north");
        assert!(frame(turned(0.0, 0.0, 30.0)).x_axis.z < -0.4);
        assert!(frame(turned(0.0, 30.0, 0.0)).y_axis.z > 0.4);
        assert!(
            frame(turned(90.0, 0.0, 0.0))
                .y_axis
                .abs_diff_eq(DVec3::X, 1e-12)
        );
    }

    #[test]
    fn straight_up_keeps_a_frame() {
        let up = frame(turned(70.0, 90.0, 0.0));
        assert!(frame(angles(up)).abs_diff_eq(up, 1e-9));
    }

    #[test]
    fn words_and_positions_use_the_films_axes() {
        assert_eq!(to_words(turned(180.0, 0.0, 0.0)), [0, 0, 0]);
        assert_eq!(
            to_words(turned(90.0, 90.0, -90.0)),
            [0xC000, 0x4000, 0x4000]
        );
        assert_eq!(
            to_fixed(DVec3::new(1.0, 2.0, 3.0)),
            [-65_536, -3 * 65_536, -2 * 65_536]
        );
    }
}
