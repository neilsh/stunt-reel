//! The takeover of a film's plane: which plane, its speed, and the flight's session with the
//! chase camera behind it (#2499).

use std::f32::consts::{PI, TAU};
use std::ops::RangeInclusive;

use glam::{Quat, Vec3};
use stunt_core::contracts::{ActorTransform, CameraTransform};
use stunt_core::flm::FilmTimeline;

use crate::flight::{Flight, Phase, STEP, Stick};

/// The ids a film's aircraft have.
pub const AIRCRAFT_SHAPES: RangeInclusive<u16> = 0x7F00..=0x7FFF;
/// Ticks a crash's explosion lasts.
pub const BLAST_TICKS: u32 = 48;

/// Ticks before the takeover that the plane's speed is measured over.
const SPEED_TICKS: f32 = 10.0;
/// A measured speed above this is a cut that moved the plane, in metres a second.
const TOP_SPEED: f32 = 150.0;
/// The radius of a shape that gives none, in metres.
const DEFAULT_RADIUS: f32 = 2.0;
/// The camera's distance in shape radii, and the metres it is kept within.
const DISTANCE_RADII: f32 = 5.0;
const DISTANCE: (f32, f32) = (5.0, 40.0);
/// The camera's height above the plane, as a share of its distance.
const RISE: f32 = 0.3;
/// How far ahead of the nose it looks, as a share of its distance.
const LOOK_AHEAD: f32 = 1.5;
/// The drag, in radians, over which it turns from looking ahead to looking at the plane.
const LOOK_BACK: f32 = 0.5;
/// Seconds the camera takes to close the gap to where it wants to be.
const LAG: f32 = 0.25;
/// Metres it stays above the ground.
const EYE_CLEARANCE: f32 = 0.8;
/// Radians of turn per dragged CSS pixel.
const DRAG_SENSITIVITY: f32 = 0.005;
/// The limits of the drag's pitch, in radians; positive raises the camera.
const DRAG_PITCH: (f32, f32) = (-0.3, 1.2);
/// The limits of the wheel's scale on the distance.
const ZOOM: (f32, f32) = (0.4, 4.0);

/// A flown film plane: its flight, stepped in film ticks, and the chase camera.
#[derive(Clone, Debug)]
pub struct FlightSession {
    /// The film's entry for the plane, as it was at the takeover.
    plane: ActorTransform,
    radius: f32,
    start: Flight,
    /// The last three ticks' states, oldest first.
    states: [Flight; 3],
    /// The share of the next tick that has passed.
    carry: f32,
    /// Ticks since it crashed.
    since_crash: Option<u32>,
    stick: Stick,
    first_eye: Vec3,
    eye: Vec3,
    /// The drag's yaw and pitch, in radians.
    turn: (f32, f32),
    zoom: f32,
}

impl FlightSession {
    /// Takes over the plane at `tick`; `None` when the film shows none there. `radius` gives a
    /// shape's radius and `ground` the surface height nearest a point, both in metres.
    #[must_use]
    pub fn take_over(
        timeline: &FilmTimeline,
        tick: f32,
        radius: impl Fn(u16) -> Option<f32>,
        ground: impl Fn(Vec3) -> f32,
    ) -> Option<Self> {
        let mut plane = timeline
            .sample(tick)?
            .actors
            .into_iter()
            .filter(|actor| AIRCRAFT_SHAPES.contains(&actor.shape_id))
            .min_by_key(|actor| actor.actor_id)?;
        // A plane the film views through is drawn only as a shadow; flown, it is drawn whole.
        plane.view = false;
        let position = Vec3::from(plane.position_meters);
        let attitude = Quat::from_array(plane.rotation_quat).normalize();
        let speed = measured_speed(timeline, tick, &plane);
        let start = Flight::start(position, attitude, speed, ground(position));
        let mut session = Self {
            radius: radius(plane.shape_id).unwrap_or(DEFAULT_RADIUS),
            plane,
            start,
            states: [start; 3],
            carry: 0.0,
            since_crash: None,
            stick: Stick::default(),
            first_eye: position,
            eye: position,
            turn: (0.0, 0.0),
            zoom: 1.0,
        };
        session.first_eye = above(session.wanted_eye(), &ground);
        session.eye = session.first_eye;
        Some(session)
    }

    /// Moves the flight on by `film_seconds` (0 while paused) and the camera by `wall_seconds`.
    /// `water` says whether the surface at a point is water.
    pub fn advance(
        &mut self,
        film_seconds: f32,
        wall_seconds: f32,
        ground: impl Fn(Vec3) -> f32,
        water: impl Fn(Vec3) -> bool,
    ) {
        let from = self.drawn(0).0;
        if film_seconds.is_finite() && film_seconds > 0.0 {
            self.carry += film_seconds / STEP;
            #[expect(
                clippy::while_float,
                reason = "whole ticks of a short frame, the rest carried to the next"
            )]
            while self.carry >= 1.0 {
                self.carry -= 1.0;
                self.tick(&ground, &water);
            }
        }
        // The camera moves with the plane, then closes some of the gap that is left.
        self.eye += self.drawn(0).0 - from;
        if wall_seconds.is_finite() {
            let share = (wall_seconds / LAG).clamp(0.0, 1.0);
            self.eye += (self.wanted_eye() - self.eye) * share;
        }
        self.eye = above(self.eye, &ground);
    }

    /// The held controls.
    pub fn set_stick(&mut self, stick: Stick) {
        self.stick = stick;
    }

    /// Back to the takeover, its camera too.
    pub fn restart(&mut self) {
        self.states = [self.start; 3];
        self.carry = 0.0;
        self.since_crash = None;
        self.eye = self.first_eye;
        self.turn = (0.0, 0.0);
        self.zoom = 1.0;
    }

    /// What the plane is doing.
    #[must_use]
    pub fn phase(&self) -> Phase {
        self.states[2].phase
    }

    /// The plane as drawn now, and one tick before.
    #[must_use]
    pub fn poses(&self) -> (ActorTransform, ActorTransform) {
        (self.pose(0), self.pose(1))
    }

    /// Where it hit and the explosion's age, 0 to 1; `None` before a crash and once it is over.
    #[must_use]
    pub fn blast(&self) -> Option<([f32; 3], f32)> {
        let ticks = self.since_crash.filter(|&ticks| ticks <= BLAST_TICKS)?;
        #[expect(
            clippy::cast_precision_loss,
            reason = "at most `BLAST_TICKS`, exact in f32"
        )]
        let age = ticks as f32 / BLAST_TICKS as f32;
        Some((self.states[2].position.to_array(), age))
    }

    /// The chase camera.
    #[must_use]
    pub fn camera(&self) -> CameraTransform {
        let (position, attitude) = self.drawn(0);
        let (yaw, pitch) = self.turn;
        let ahead = LOOK_AHEAD * self.distance() * (1.0 - yaw.hypot(pitch) / LOOK_BACK).max(0.0);
        CameraTransform {
            eye: self.eye.to_array(),
            target: (position + attitude * Vec3::Z * ahead).to_array(),
            ..CameraTransform::default()
        }
    }

    /// Turns the camera round the plane by a drag of (`dx`, `dy`) CSS pixels.
    pub fn drag(&mut self, dx: f32, dy: f32) {
        if !(dx.is_finite() && dy.is_finite()) {
            return;
        }
        let (yaw, pitch) = self.turn;
        self.turn = (
            (yaw + dx * DRAG_SENSITIVITY + PI).rem_euclid(TAU) - PI,
            (pitch + dy * DRAG_SENSITIVITY).clamp(DRAG_PITCH.0, DRAG_PITCH.1),
        );
    }

    /// Scales the camera's distance by a wheel or pinch `factor`, above 1 moving away.
    pub fn zoom(&mut self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            self.zoom = (self.zoom * factor).clamp(ZOOM.0, ZOOM.1);
        }
    }

    /// One 50 Hz tick.
    fn tick(&mut self, ground: impl Fn(Vec3) -> f32, water: impl Fn(Vec3) -> bool) {
        let [_, previous, current] = self.states;
        let mut next = current;
        next.step(self.stick, ground, water);
        self.states = [previous, current, next];
        if matches!(next.phase, Phase::Crashed { .. }) {
            self.since_crash = Some(self.since_crash.map_or(0, |ticks| ticks.saturating_add(1)));
        }
    }

    /// Position and attitude between two ticks: `back` 0 as drawn now, 1 a tick before.
    fn drawn(&self, back: usize) -> (Vec3, Quat) {
        let [oldest, previous, current] = self.states;
        let (from, to) = if back == 0 {
            (previous, current)
        } else {
            (oldest, previous)
        };
        // Written so two equal states give that state exactly: a wreck lies still.
        let position = from.position + (to.position - from.position) * self.carry;
        let attitude = if from.attitude == to.attitude {
            to.attitude
        } else {
            from.attitude.slerp(to.attitude, self.carry)
        };
        (position, attitude)
    }

    fn pose(&self, back: usize) -> ActorTransform {
        let (position, attitude) = self.drawn(back);
        ActorTransform {
            position_meters: position.to_array(),
            rotation_quat: attitude.to_array(),
            ..self.plane.clone()
        }
    }

    fn distance(&self) -> f32 {
        (DISTANCE_RADII * self.radius).clamp(DISTANCE.0, DISTANCE.1) * self.zoom
    }

    /// Behind and above the plane, turned by the drag. It does not roll with the plane.
    fn wanted_eye(&self) -> Vec3 {
        let (position, attitude) = self.drawn(0);
        let (yaw, pitch) = self.turn;
        let nose = attitude * Vec3::Z;
        let flat = Vec3::new(nose.x, nose.y * 0.6, nose.z).normalize_or(Vec3::Z);
        let turned = Quat::from_rotation_y(yaw) * flat;
        let side = turned.cross(Vec3::Y).normalize_or(Vec3::X);
        let look = Quat::from_axis_angle(side, -pitch) * turned;
        let distance = self.distance();
        position - look * distance + Vec3::Y * (RISE * distance)
    }
}

/// `eye`, raised to stay clear of the ground.
fn above(eye: Vec3, ground: impl Fn(Vec3) -> f32) -> Vec3 {
    Vec3::new(eye.x, eye.y.max(ground(eye) + EYE_CLEARANCE), eye.z)
}

/// The speed of `plane`'s slot over the ten ticks before `tick`, in metres a second; `None`
/// when the film does not say.
fn measured_speed(timeline: &FilmTimeline, tick: f32, plane: &ActorTransform) -> Option<f32> {
    if tick < SPEED_TICKS {
        return None;
    }
    let before = timeline.sample(tick - SPEED_TICKS)?;
    let was = before
        .actors
        .iter()
        .find(|actor| actor.actor_id == plane.actor_id && actor.shape_id == plane.shape_id)?;
    let metres = Vec3::from(plane.position_meters).distance(Vec3::from(was.position_meters));
    let speed = metres / (SPEED_TICKS * STEP);
    (speed <= TOP_SPEED).then_some(speed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;
    use stunt_core::contracts::{BankVariables, PaletteControls, TrajectoryRecord};
    use stunt_core::flm::SliceKeyframe;

    const PLANE: u16 = 0x7F19;
    const CAR: u16 = 0x1234;
    const FLAT: fn(Vec3) -> f32 = |_| 0.0;
    const LAND: fn(Vec3) -> bool = |_| false;

    fn actor(actor_id: u32, shape_id: u16, position: [f32; 3]) -> ActorTransform {
        ActorTransform {
            actor_id,
            model_name: String::new(),
            shape_id,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: position,
            state_mask: 3,
            casts_shadow: true,
            view: true,
            joint_angles_bam: vec![(1, 2)],
        }
    }

    /// One keyframe every ten ticks, each with `actors` at its tick.
    fn timeline(actors: impl Fn(u32) -> Vec<ActorTransform>) -> FilmTimeline {
        let slices = (0..=10)
            .map(|index| {
                let tick = index * 10;
                SliceKeyframe {
                    record: TrajectoryRecord {
                        tick,
                        camera: CameraTransform::default(),
                        actors: actors(tick),
                        audio_cues: Vec::new(),
                        palette: PaletteControls::default(),
                        bank: BankVariables::default(),
                    },
                    tick,
                    tick_duration: 10,
                }
            })
            .collect();
        FilmTimeline::new(slices, Vec::new())
    }

    /// Slot 2 flies +Z at `speed` metres a second, `height` up.
    fn flying(speed: f32, height: f32) -> FilmTimeline {
        timeline(|tick| vec![actor(2, PLANE, [0.0, height, speed * tick as f32 * 0.02])])
    }

    fn take(timeline: &FilmTimeline, tick: f32) -> Option<FlightSession> {
        FlightSession::take_over(timeline, tick, |_| Some(3.0), FLAT)
    }

    fn session(speed: f32, height: f32) -> FlightSession {
        take(&flying(speed, height), 20.0).expect("a plane")
    }

    fn advance(session: &mut FlightSession, seconds: f32) {
        session.advance(seconds, seconds, FLAT, LAND);
    }

    fn position(pose: &ActorTransform) -> Vec3 {
        Vec3::from(pose.position_meters)
    }

    fn now(session: &FlightSession) -> Vec3 {
        position(&session.poses().0)
    }

    fn eye(session: &FlightSession) -> Vec3 {
        Vec3::from(session.camera().eye)
    }

    /// Metres it covers in its first 25 ticks.
    fn covered(mut session: FlightSession) -> f32 {
        let start = now(&session);
        advance(&mut session, 0.5);
        advance(&mut session, 0.02);
        now(&session).distance(start)
    }

    #[test]
    fn takes_the_lowest_aircraft_slot_drawn_whole() {
        let film = timeline(|_| {
            vec![
                actor(0, CAR, [0.0; 3]),
                actor(3, PLANE, [30.0, 100.0, 0.0]),
                actor(1, 0x7F00, [10.0, 100.0, 0.0]),
            ]
        });
        let (plane, before) = take(&film, 20.0).expect("a plane").poses();
        assert_eq!(plane, before);
        assert_eq!(plane.actor_id, 1);
        assert_eq!((plane.shape_id, plane.state_mask), (0x7F00, 3));
        assert_eq!(plane.joint_angles_bam, [(1, 2)]);
        assert!(!plane.view);
    }

    #[test]
    fn no_aircraft_no_flight() {
        let film = timeline(|_| vec![actor(0, CAR, [0.0; 3]), actor(1, 0x8000, [0.0; 3])]);
        assert!(take(&film, 20.0).is_none());
    }

    #[test]
    fn the_speed_is_the_last_ten_ticks() {
        let metres = covered(session(50.0, 300.0));
        assert!((metres - 25.0).abs() < 0.1, "{metres}");
    }

    #[test]
    fn an_unknown_speed_is_thirty() {
        let jump = timeline(|tick| {
            let z = if tick < 20 { 0.0 } else { 1000.0 };
            vec![actor(2, PLANE, [0.0, 300.0, z])]
        });
        let new_shape = timeline(|tick| {
            let shape = if tick < 20 { 0x7F09 } else { PLANE };
            vec![actor(2, shape, [0.0, 300.0, tick as f32])]
        });
        let new_slot = timeline(|tick| {
            if tick < 20 {
                Vec::new()
            } else {
                vec![actor(2, PLANE, [0.0, 300.0, tick as f32])]
            }
        });
        for (film, tick) in [
            (&jump, 20.0),
            (&new_shape, 20.0),
            (&new_slot, 20.0),
            (&flying(50.0, 300.0), 5.0),
        ] {
            let metres = covered(take(film, tick).expect("a plane"));
            assert!((metres - 15.0).abs() < 0.1, "{tick}: {metres}");
        }
    }

    #[test]
    fn the_flight_does_not_depend_on_the_frame_length() {
        let (mut long, mut short) = (session(50.0, 300.0), session(50.0, 300.0));
        for session in [&mut long, &mut short] {
            session.set_stick(Stick {
                pitch: 0.5,
                roll: 1.0,
                throttle: 1.0,
            });
        }
        advance(&mut long, 0.25);
        for _ in 0..25 {
            advance(&mut short, 0.01);
        }
        assert_eq!(long.phase(), short.phase());
        assert!(now(&long).distance(now(&short)) < 1e-3);
    }

    #[test]
    fn with_no_film_time_only_the_camera_moves() {
        let mut session = session(50.0, 300.0);
        let (pose, view) = (session.poses(), eye(&session));
        session.drag(200.0, 0.0);
        assert_eq!(eye(&session), view, "no time has passed");
        session.advance(0.0, 0.1, FLAT, LAND);
        assert_eq!(session.poses(), pose);
        assert!(eye(&session).distance(view) > 1.0);
    }

    #[test]
    fn the_pose_moves_between_ticks() {
        let mut session = session(30.0, 300.0);
        advance(&mut session, 0.04);
        let at_two_ticks = now(&session);
        advance(&mut session, 0.01);
        assert!((now(&session).distance(at_two_ticks) - 0.3).abs() < 1e-3);
        let (current, before) = session.poses();
        assert!((position(&current).distance(position(&before)) - 0.6).abs() < 1e-3);
    }

    /// Dives from 20 m until it hits, in frames of `step` seconds.
    fn crashed(step: f32) -> FlightSession {
        let mut session = session(30.0, 20.0);
        session.set_stick(Stick {
            pitch: -0.1,
            ..Stick::default()
        });
        for _ in 0..3000 {
            advance(&mut session, step);
            if matches!(session.phase(), Phase::Crashed { .. }) {
                return session;
            }
            if session.phase() == Phase::Flying && now(&session).y > 5.0 {
                session.set_stick(Stick {
                    pitch: -1.0,
                    ..Stick::default()
                });
            }
        }
        panic!("never crashed: {session:?}");
    }

    #[test]
    fn a_wreck_comes_to_rest() {
        for step in [0.02, 0.007, 0.11] {
            let mut session = crashed(step);
            advance(&mut session, 0.05);
            let rest = session.poses();
            assert_eq!(rest.0, rest.1);
            for more in [0.013, 0.02, 0.25] {
                advance(&mut session, more);
                assert_eq!(session.poses(), rest);
            }
        }
    }

    #[test]
    fn the_explosion_lasts_its_ticks_and_a_restart_clears_it() {
        let mut session = session(30.0, 20.0);
        let first = (session.poses(), session.camera(), session.phase());
        assert_eq!(session.blast(), None);
        session = crashed(0.02);
        let (at, mut age) = session.blast().expect("just hit");
        assert_eq!(age, 0.0);
        assert_eq!(at[1], 0.0);
        for _ in 0..BLAST_TICKS {
            advance(&mut session, 0.02);
            let (_, older) = session.blast().expect("still going");
            assert!(older > age);
            age = older;
        }
        assert_eq!(age, 1.0);
        advance(&mut session, 0.02);
        assert_eq!(session.blast(), None);

        session.drag(100.0, 20.0);
        session.zoom(2.0);
        session.restart();
        assert_eq!((session.poses(), session.camera(), session.phase()), first);
        assert_eq!(session.blast(), None);
    }

    #[test]
    fn the_camera_follows_behind_and_above() {
        let session = session(50.0, 300.0);
        let offset = eye(&session) - now(&session);
        assert!(
            (offset - Vec3::new(0.0, 4.5, -15.0)).length() < 1e-3,
            "{offset}"
        );
        let ahead = Vec3::from(session.camera().target) - now(&session);
        assert!((ahead - Vec3::Z * 22.5).length() < 1e-3, "{ahead}");
    }

    #[test]
    fn a_drag_turns_the_camera_and_looks_at_the_plane() {
        let mut session = session(50.0, 300.0);
        session.drag(300.0, 0.0);
        session.advance(0.0, 1.0, FLAT, LAND);
        let offset = eye(&session) - now(&session);
        assert!(offset.x < -10.0, "{offset}");
        assert!(Vec3::from(session.camera().target).distance(now(&session)) < 1e-3);
    }

    #[test]
    fn the_wheel_scales_the_distance_within_limits() {
        for (factor, behind) in [(100.0, 60.0), (0.001, 6.0)] {
            let mut session = session(50.0, 300.0);
            session.zoom(factor);
            session.zoom(f32::NAN);
            session.advance(0.0, 1.0, FLAT, LAND);
            let metres = now(&session).z - eye(&session).z;
            assert!((metres - behind).abs() < 1e-3, "{metres}");
        }
    }

    #[test]
    fn an_unknown_radius_counts_as_two_metres() {
        let session =
            FlightSession::take_over(&flying(50.0, 300.0), 20.0, |_| None, FLAT).expect("a plane");
        assert!((now(&session).z - eye(&session).z - 10.0).abs() < 1e-3);
    }

    #[test]
    fn the_camera_stays_above_the_ground() {
        let hill = |p: Vec3| if p.z < 0.0 { 400.0 } else { 0.0 };
        let session = FlightSession::take_over(&flying(50.0, 300.0), 20.0, |_| Some(8.0), hill)
            .expect("a plane");
        assert!(eye(&session).y >= 400.8);

        // Dragged down, the camera would sit level with a plane just over the ground.
        let mut session = self::session(50.0, 300.0);
        session.drag(0.0, -2000.0);
        session.advance(0.02, 1.0, |_| 299.9, LAND);
        assert!(
            (eye(&session).y - 300.7).abs() < 1e-3,
            "{:?}",
            eye(&session)
        );
        let low = take(&flying(0.0, 0.5), 20.0).expect("a plane");
        assert!(eye(&low).y >= 0.8);
    }

    #[test]
    fn the_pose_keeps_the_film_attitude() {
        let turned = Quat::from_rotation_y(1.0);
        let film = timeline(|_| {
            let mut plane = actor(2, PLANE, [0.0, 300.0, 0.0]);
            plane.rotation_quat = turned.to_array();
            vec![plane]
        });
        let session = take(&film, 20.0).expect("a plane");
        let pose = Quat::from_array(session.poses().0.rotation_quat);
        assert!(pose.angle_between(turned) < 1e-3);
    }
}
