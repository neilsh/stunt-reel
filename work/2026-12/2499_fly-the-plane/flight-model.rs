//! The arcade flight model of the first phase of #2499.
//!
//! Reference for PR 1 of `plan.md`: it moves to `crates/stunt-player/src/flight.rs`. It is
//! rewritten from the trial's rough one and checked by numbers alone, not yet flown in the
//! player. Its constants are our own choices, tuned on scripted flights; none comes from the
//! game.

use glam::{Quat, Vec3};

/// Seconds a step takes: one 50 Hz film tick.
pub const STEP: f32 = 0.02;
/// The speed a plane is given when its film does not say, in metres a second.
const DEFAULT_SPEED: f32 = 30.0;
/// Below this speed a plane near the ground is standing.
const STANDING_SPEED: f32 = 3.0;
/// How far above the ground a standing plane's origin may be, in metres.
const STANDING_HEIGHT: f32 = 1.5;
const G: f32 = 9.81;

/// The held controls, each -1 to 1: `pitch` above 0 raises the nose, `roll` above 0 banks
/// right and `throttle` above 0 opens it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stick {
    pub pitch: f32,
    pub roll: f32,
    pub throttle: f32,
}

/// What the plane is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// On the ground.
    Rolling,
    /// In the air.
    Flying,
    /// Stopped where it hit the land or the water, until the flight is started again.
    Crashed { water: bool },
}

/// The surface under a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub height: f32,
    pub water: bool,
}

/// A plane in flight; local +Z is its nose, +Y up and +X its left wing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub position: Vec3,
    pub attitude: Quat,
    pub speed: f32,
    pub throttle: f32,
    pub phase: Phase,
    /// The speed half throttle holds in level flight; the other speeds scale with it.
    cruise: f32,
    /// How fast a stall makes it fall, on top of where its nose points.
    sink: f32,
    /// The stick after easing.
    eased: Stick,
    /// The height of its origin above the ground when its wheels touch.
    clearance: f32,
    /// It has flown, so rolling onto water now crashes it.
    flown: bool,
}

impl Flight {
    /// A flight from a film pose, `speed` as measured from the film or `None`.
    ///
    /// A plane standing within 1.5 m of the ground, or moving level there, starts rolling, on
    /// whatever it is on (a ship's deck is no ground of ours, so there may be water under it).
    #[must_use]
    pub fn start(position: Vec3, attitude: Quat, speed: Option<f32>, ground: Ground) -> Self {
        let above = position.y - ground.height;
        let slow = speed.is_some_and(|v| v < STANDING_SPEED);
        let nose = (attitude * Vec3::Z).y;
        let level = (attitude * Vec3::Y).y > 0.94 && nose.abs() < 0.1;
        let low = above < STANDING_HEIGHT;
        let standing = slow && low;
        let rolling = standing || (low && level);
        let cruise = speed.filter(|_| !slow).unwrap_or(DEFAULT_SPEED);
        Self {
            position,
            attitude,
            speed: if standing { 0.0 } else { cruise },
            throttle: if standing { 0.0 } else { 0.5 },
            phase: if rolling {
                Phase::Rolling
            } else {
                Phase::Flying
            },
            cruise: cruise.clamp(20.0, 80.0),
            sink: 0.0,
            eased: Stick::default(),
            clearance: if rolling { above.max(0.0) } else { 0.0 },
            flown: !rolling,
        }
    }

    /// The speed below which it sinks.
    #[must_use]
    pub fn stall(&self) -> f32 {
        0.45 * self.cruise
    }

    /// The way its nose points.
    #[must_use]
    pub fn nose(&self) -> Vec3 {
        self.attitude * Vec3::Z
    }

    /// Advances one tick; `ground` gives the surface nearest a point, above or below it.
    pub fn step(&mut self, stick: Stick, ground: impl Fn(Vec3) -> Ground) {
        let rolling = match self.phase {
            Phase::Crashed { .. } => return,
            Phase::Rolling => true,
            Phase::Flying => false,
        };
        let stall = self.stall();
        self.throttle = (self.throttle + stick.throttle * 0.6 * STEP).clamp(0.0, 1.0);
        let ease = STEP / 0.12;
        self.eased.pitch += (stick.pitch - self.eased.pitch) * ease;
        self.eased.roll += (stick.roll - self.eased.roll) * ease;

        // Speed settles where the throttle asks; a climb costs it and a dive gains it.
        let wanted = self.cruise
            * if rolling {
                1.6 * self.throttle
            } else {
                0.4 + 1.2 * self.throttle
            };
        let gain = (wanted - self.speed) * 0.35 - 0.6 * G * self.nose().y;
        self.speed = (self.speed + gain * STEP).clamp(0.0, 2.0 * self.cruise);
        let grip = (self.speed / stall).min(1.0);

        // The stick, in the plane's own axes: +X is the left wing, so +roll lifts it.
        let local = |axis, angle: f32| Quat::from_axis_angle(axis, angle * STEP);
        let steer = if rolling {
            Quat::from_rotation_y(-self.eased.roll * 0.6 * (self.speed / 5.0).min(1.0) * STEP)
        } else {
            Quat::IDENTITY
        };
        let bank = if rolling {
            0.0
        } else {
            self.eased.roll * 1.5 * grip
        };
        self.attitude =
            steer * self.attitude * local(Vec3::X, -self.eased.pitch * grip) * local(Vec3::Z, bank);

        // Banked, it turns towards the low wing.
        let left_wing = (self.attitude * Vec3::X).y;
        let turn = (G / self.speed.max(0.6 * stall) * left_wing).clamp(-1.4, 1.4);
        if !rolling {
            self.attitude = Quat::from_rotation_y(-turn * STEP) * self.attitude;
        }

        // Let go, the wings and then the nose come level, unless it is upside down.
        let upright = (self.attitude * Vec3::Y).y > 0.0;
        if upright && (rolling || stick.roll == 0.0) {
            let rate = if rolling { 4.0 } else { 1.2 };
            self.attitude *= local(Vec3::Z, -left_wing * rate);
        }
        let nose = self.nose().y;
        if upright && ((rolling && (nose < 0.0 || self.speed < stall)) || stick.pitch == 0.0) {
            self.attitude *= local(Vec3::X, nose * if rolling { 4.0 } else { 0.8 });
        }

        // Too slow to fly, it sinks and the nose drops.
        if !rolling && self.speed < stall {
            let short = 1.0 - self.speed / stall;
            self.sink = (self.sink + G * short * STEP).min(15.0);
            let axis = self.nose().cross(Vec3::NEG_Y);
            if axis.length() > 1e-3 {
                self.attitude =
                    Quat::from_axis_angle(axis.normalize(), short * STEP) * self.attitude;
            }
        } else {
            self.sink = (self.sink - 20.0 * STEP).max(0.0);
        }
        self.attitude = self.attitude.normalize();

        let velocity = self.nose() * self.speed - Vec3::Y * self.sink;
        let from = self.position;
        self.position += velocity * STEP;
        let under = ground(self.position);
        let floor = under.height + self.clearance;
        let gap = self.position.y - floor;
        if rolling {
            let lifts = self.speed >= stall && self.nose().y > 0.02;
            let wall = floor - from.y > (0.5 * self.speed * STEP).max(0.05);
            if wall || (under.water && self.flown) {
                self.phase = Phase::Crashed { water: under.water };
                self.position.y = floor;
            } else if gap > 1.0 || (lifts && gap > 0.3) {
                self.phase = Phase::Flying;
                self.flown = true;
            } else if !lifts || gap < 0.0 {
                self.position.y = floor;
            }
        } else if gap <= 0.0 {
            self.position.y = floor;
            let gentle =
                velocity.y > -3.0 && self.nose().y > -0.1 && (self.attitude * Vec3::Y).y > 0.94;
            self.phase = if gentle && !under.water {
                Phase::Rolling
            } else {
                Phase::Crashed { water: under.water }
            };
            self.sink = 0.0;
        }
    }
}
