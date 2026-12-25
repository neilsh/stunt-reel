//! The arcade flight model of a flown film plane (ADR 0079): pure, one 50 Hz tick a step.
//!
//! Its equations and numbers are our own, tuned on scripted flights; none comes from the game.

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

/// The held controls, each -1 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stick {
    /// Raises the nose.
    pub pitch: f32,
    /// Banks right.
    pub roll: f32,
    /// Opens the throttle.
    pub throttle: f32,
}

/// What the plane is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// On the ground.
    Rolling,
    /// In the air.
    Flying,
    /// Stopped where it hit the land or the water, until the flight is started again.
    Crashed {
        /// It hit water.
        water: bool,
    },
}

/// A plane in flight; local +Z is its nose, +Y up and +X its left wing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[expect(
    clippy::partial_pub_fields,
    reason = "the pose is read and placed from outside; the rest is the model's own"
)]
pub struct Flight {
    /// Metres, +Y up.
    pub position: Vec3,
    /// From its local axes to the world's.
    pub attitude: Quat,
    /// Metres a second along the nose.
    pub speed: f32,
    /// 0 shut to 1 full.
    pub throttle: f32,
    /// On the ground, in the air or crashed.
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
    pub fn start(position: Vec3, attitude: Quat, speed: Option<f32>, ground: f32) -> Self {
        let above = position.y - ground;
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

    /// Advances one tick. `ground` gives the surface height nearest a point, above or below
    /// it; `water` says whether that surface is water, and is asked only at a roll or a touch.
    pub fn step(
        &mut self,
        stick: Stick,
        ground: impl Fn(Vec3) -> f32,
        water: impl Fn(Vec3) -> bool,
    ) {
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
        let floor = ground(self.position) + self.clearance;
        let gap = self.position.y - floor;
        if rolling {
            let lifts = self.speed >= stall && self.nose().y > 0.02;
            let wall = floor - from.y > (0.5 * self.speed * STEP).max(0.05);
            let wet = (wall || self.flown) && water(self.position);
            if wall || wet {
                self.phase = Phase::Crashed { water: wet };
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
            let wet = water(self.position);
            self.phase = if gentle && !wet {
                Phase::Rolling
            } else {
                Phase::Crashed { water: wet }
            };
            self.sink = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAND: fn(Vec3) -> bool = |_| false;
    const SEA: fn(Vec3) -> bool = |_| true;
    const FLAT: fn(Vec3) -> f32 = |_| 0.0;

    fn hands_off() -> Stick {
        Stick::default()
    }

    fn pitched(pitch: f32) -> Stick {
        Stick {
            pitch,
            ..Stick::default()
        }
    }

    fn airborne() -> Flight {
        Flight::start(Vec3::Y * 300.0, Quat::IDENTITY, Some(30.0), 0.0)
    }

    fn fly(flight: &mut Flight, stick: Stick, ticks: u32) {
        for _ in 0..ticks {
            flight.step(stick, FLAT, LAND);
        }
    }

    fn heading(flight: &Flight) -> f32 {
        flight.nose().x.atan2(flight.nose().z)
    }

    fn up(flight: &Flight) -> f32 {
        (flight.attitude * Vec3::Y).y
    }

    /// 0.5 m above flat ground: standing, or rolling at `speed`.
    fn on_the_ground(speed: f32) -> Flight {
        Flight::start(Vec3::Y * 0.5, Quat::IDENTITY, Some(speed), 0.0)
    }

    /// Full throttle, the stick pulled once above the stall, until it leaves the ground.
    fn take_off(flight: &mut Flight, water: fn(Vec3) -> bool) {
        for _ in 0..1000 {
            let pitch = if flight.speed > flight.stall() {
                0.3
            } else {
                0.0
            };
            let stick = Stick {
                pitch,
                roll: 0.0,
                throttle: 1.0,
            };
            flight.step(stick, FLAT, water);
            if flight.phase == Phase::Flying {
                return;
            }
        }
        panic!("never left the ground: {flight:?}");
    }

    #[test]
    fn level_flight_holds_height_and_speed() {
        let mut flight = airborne();
        fly(&mut flight, hands_off(), 500);
        assert!((flight.position.y - 300.0).abs() < 0.5, "{flight:?}");
        assert!((flight.speed - 30.0).abs() < 0.1, "{flight:?}");
        assert!((flight.position.z - 300.0).abs() < 1.0, "{flight:?}");
    }

    #[test]
    fn a_bank_turns_toward_the_low_wing() {
        for roll in [0.4, -0.4] {
            let mut flight = airborne();
            let stick = Stick {
                roll,
                ..Stick::default()
            };
            fly(&mut flight, stick, 100);
            assert!(heading(&flight) * roll.signum() < -0.1, "{flight:?}");
            fly(&mut flight, hands_off(), 250);
            assert!(up(&flight) > 0.98, "{flight:?}");
        }
    }

    #[test]
    fn climbing_costs_speed() {
        let mut flight = airborne();
        fly(&mut flight, pitched(0.3), 100);
        assert!(flight.position.y > 305.0, "{flight:?}");
        assert!(flight.speed < 30.0, "{flight:?}");
    }

    #[test]
    fn a_held_stick_loops() {
        let mut flight = airborne();
        let stick = Stick {
            pitch: 1.0,
            roll: 0.0,
            throttle: 1.0,
        };
        let (mut inverted, mut upright_again) = (false, false);
        for _ in 0..500 {
            flight.step(stick, FLAT, LAND);
            inverted |= up(&flight) < -0.9;
            upright_again |= inverted && up(&flight) > 0.9;
        }
        assert!(inverted && upright_again);
    }

    #[test]
    fn throttle_shut_stalls_and_sinks() {
        let mut flight = airborne();
        let shut = |pitch| Stick {
            pitch,
            roll: 0.0,
            throttle: -1.0,
        };
        let mut slowest = flight.speed;
        for tick in 0..500 {
            flight.step(shut(if tick < 150 { 0.5 } else { 0.0 }), FLAT, LAND);
            slowest = slowest.min(flight.speed);
        }
        assert!(slowest < flight.stall(), "{slowest}");
        let height = flight.position.y;
        fly(&mut flight, shut(0.0), 250);
        assert!(flight.position.y < height, "{flight:?}");
    }

    fn dive(water: fn(Vec3) -> bool) -> Flight {
        let nose_down = Quat::from_rotation_x(30f32.to_radians());
        let mut flight = Flight::start(Vec3::Y * 60.0, nose_down, Some(30.0), 0.0);
        for _ in 0..1000 {
            flight.step(pitched(-0.1), FLAT, water);
        }
        flight
    }

    #[test]
    fn a_dive_crashes_on_the_surface_and_stays_there() {
        for (water, wet) in [(SEA, true), (LAND, false)] {
            let mut flight = dive(water);
            assert_eq!(flight.phase, Phase::Crashed { water: wet });
            assert_eq!(flight.position.y, 0.0);
            let crashed = flight;
            fly(&mut flight, pitched(1.0), 10);
            assert_eq!(flight, crashed);
        }
    }

    #[test]
    fn a_gentle_touch_rolls_and_stops() {
        let nose_down = Quat::from_rotation_x(3f32.to_radians());
        let mut flight = Flight::start(Vec3::Y * 5.0, nose_down, Some(30.0), 0.0);
        let stick = Stick {
            pitch: -0.01,
            roll: 0.0,
            throttle: -1.0,
        };
        for _ in 0..3000 {
            flight.step(stick, FLAT, LAND);
        }
        assert_eq!(flight.phase, Phase::Rolling);
        assert!(flight.speed < 0.1, "{flight:?}");
        assert_eq!(flight.position.y, 0.0);
    }

    #[test]
    fn a_standing_plane_takes_off() {
        let mut flight = on_the_ground(0.0);
        assert_eq!(flight.phase, Phase::Rolling);
        assert_eq!((flight.speed, flight.throttle), (0.0, 0.0));
        take_off(&mut flight, LAND);
        fly(&mut flight, pitched(0.3), 100);
        assert_eq!(flight.phase, Phase::Flying);
        assert!(flight.position.y > 10.0, "{flight:?}");
    }

    #[test]
    fn rolling_into_a_steep_hill_crashes() {
        let hill = |p: Vec3| (p.z - 5.0).max(0.0);
        let mut flight = on_the_ground(10.0);
        assert_eq!(flight.phase, Phase::Rolling);
        for _ in 0..100 {
            flight.step(hands_off(), hill, LAND);
        }
        assert_eq!(flight.phase, Phase::Crashed { water: false });
    }

    #[test]
    fn a_plane_off_the_terrain_does_not_crash_at_the_takeover() {
        for speed in [0.0, 10.0] {
            let mut flight = Flight::start(Vec3::Y, Quat::IDENTITY, Some(speed), 0.0);
            assert_eq!(flight.phase, Phase::Rolling);
            flight.step(hands_off(), FLAT, SEA);
            assert_eq!(flight.phase, Phase::Rolling);
        }

        let mut flight = Flight::start(Vec3::Y, Quat::IDENTITY, Some(0.0), 0.0);
        for _ in 0..500 {
            flight.step(hands_off(), FLAT, SEA);
        }
        assert_eq!(flight.phase, Phase::Rolling);
        assert_eq!(flight.position, Vec3::Y);

        take_off(&mut flight, SEA);
        flight.position.y = 1.1;
        flight.attitude = Quat::from_rotation_x(3f32.to_radians());
        for _ in 0..100 {
            flight.step(hands_off(), FLAT, SEA);
        }
        assert_eq!(flight.phase, Phase::Crashed { water: true });
    }

    #[test]
    fn water_is_asked_only_at_a_touch_or_a_roll() {
        let mut flight = airborne();
        for _ in 0..100 {
            flight.step(hands_off(), FLAT, |_| panic!("asked in the air"));
        }
    }

    #[test]
    fn the_same_inputs_give_the_same_flight() {
        let script = |tick: u32| Stick {
            pitch: [0.0, 0.6, 0.0, -0.3][(tick / 97 % 4) as usize],
            roll: [0.0, 1.0, -0.5][(tick / 131 % 3) as usize],
            throttle: [1.0, 0.0, -1.0][(tick / 211 % 3) as usize],
        };
        let run = || {
            let mut flight = airborne();
            for tick in 0..2000 {
                flight.step(script(tick), FLAT, LAND);
            }
            flight
        };
        assert_eq!(run(), run());
    }
}
