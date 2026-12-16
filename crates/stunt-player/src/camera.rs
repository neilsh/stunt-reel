//! The player's camera: the film's own, an orbit round the hero, or a free fly.
//!
//! [`PlayerCamera`] owns the [`CameraController`] the renderer draws through. Input arrives as
//! plain numbers (drag pixels, a zoom factor, move axes), so the page only forwards events.

use std::fmt;
use std::str::FromStr;

use glam::Vec3;
use stunt_core::contracts::TrajectoryRecord;
use stunt_core::flm::{FILM_CAMERA_SLOTS, FilmTimeline};
use stunt_core::scene::ViewCamera;
use stunt_render::{CameraController, CameraMode};

/// Orbit distance limits from the hero, in metres.
pub const ORBIT_DISTANCE: (f32, f32) = (5.0, 2000.0);
/// Orbit elevation limits (camera above the hero's horizon, positive up), in radians.
pub const ORBIT_ELEVATION: (f32, f32) = (-0.15, 1.5);
/// Radians of orbit turn per dragged CSS pixel.
pub const ORBIT_SENSITIVITY: f32 = 0.005;
/// Radians of free-look turn per dragged CSS pixel.
pub const FREE_SENSITIVITY: f32 = 0.003;
/// Free-fly speed in metres per second.
pub const FREE_SPEED: f32 = 30.0;
/// Multiplier on [`FREE_SPEED`] while fast is held.
pub const FREE_FAST: f32 = 4.0;
/// Metres a wheel notch or pinch moves the free camera when the zoom factor is 0 (see
/// [`PlayerCamera::zoom`]).
pub const FREE_ZOOM_METRES: f32 = 20.0;

/// Which camera draws the film.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraChoice {
    /// The film's own cameras and cuts.
    Film,
    /// A circle round the hero.
    Orbit,
    /// A detached fly camera.
    Free,
    /// One of the film's own cameras, by slot (0 is the handbook's camera 1), whether the
    /// film has cut to it or not.
    Slot(u8),
}

impl FromStr for CameraChoice {
    type Err = String;

    /// The choice named `film`, `orbit`, `free` or `camera-N`, N being 1 to
    /// [`FILM_CAMERA_SLOTS`].
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "film" => Ok(Self::Film),
            "orbit" => Ok(Self::Orbit),
            "free" => Ok(Self::Free),
            _ => name
                .strip_prefix("camera-")
                .and_then(|number| number.parse::<u8>().ok())
                .filter(|number| (1..=FILM_CAMERA_SLOTS).contains(number))
                .map_or_else(
                    || Err(format!("unknown camera {name:?}")),
                    |number| Ok(Self::Slot(number - 1)),
                ),
        }
    }
}

impl fmt::Display for CameraChoice {
    /// The name [`FromStr`] reads.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Film => f.write_str("film"),
            Self::Orbit => f.write_str("orbit"),
            Self::Free => f.write_str("free"),
            Self::Slot(slot) => write!(f, "camera-{}", u16::from(*slot) + 1),
        }
    }
}

impl CameraChoice {
    /// One `Slot` choice per camera the film views through, in slot order.
    #[must_use]
    pub fn film_cameras(timeline: &FilmTimeline) -> Vec<Self> {
        timeline
            .camera_slots()
            .into_iter()
            .map(Self::Slot)
            .collect()
    }
}

/// An orbit: the camera sits `distance` from the hero along `-forward(yaw, elevation)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbitState {
    /// Yaw of the view direction, as [`stunt_render::FreeCamState::yaw`].
    pub yaw: f32,
    /// Camera elevation above the hero's horizon in radians; positive looks down on the hero.
    pub elevation: f32,
    /// Metres from the hero.
    pub distance: f32,
}

/// The camera the player draws through.
#[derive(Debug, Clone)]
pub struct PlayerCamera {
    choice: CameraChoice,
    controller: CameraController,
    orbit: OrbitState,
    /// Move axes `[forward, right, up]`, each -1 to 1, and whether fast is held.
    movement: ([f32; 3], bool),
}

impl Default for PlayerCamera {
    fn default() -> Self {
        Self {
            choice: CameraChoice::Film,
            controller: CameraController::default(),
            orbit: OrbitState {
                yaw: 0.0,
                elevation: 0.1,
                distance: 60.0,
            },
            movement: ([0.0; 3], false),
        }
    }
}

/// The hero the orbit circles: actor 0's position (the handbook's stunt aircraft), or the
/// film camera's eye when the record has no actor 0 (a cockpit view hides it).
#[must_use]
pub fn hero_position(record: &TrajectoryRecord) -> [f32; 3] {
    record
        .actors
        .iter()
        .find(|actor| actor.actor_id == 0)
        .map_or(record.camera.eye, |actor| actor.position_meters)
}

impl PlayerCamera {
    /// The active choice.
    #[must_use]
    pub fn choice(&self) -> CameraChoice {
        self.choice
    }

    /// The orbit's current state.
    #[must_use]
    pub fn orbit(&self) -> OrbitState {
        self.orbit
    }

    /// The controller to draw through.
    #[must_use]
    pub fn controller(&self) -> &CameraController {
        &self.controller
    }

    /// Switches to `choice`. Orbit and Free start where the film camera is, so the picture does
    /// not jump (an orbit distance beyond its limits is clamped).
    pub fn choose(&mut self, choice: CameraChoice, film: &ViewCamera, hero: [f32; 3]) {
        self.choice = choice;
        self.movement = ([0.0; 3], false);
        self.controller.set_authored_transform(*film);
        match choice {
            CameraChoice::Film | CameraChoice::Slot(_) => {
                self.controller.mode = CameraMode::Authored;
            }
            CameraChoice::Free => {
                // The controller seeds the fly camera from the authored camera.
                self.controller.mode = CameraMode::Authored;
                self.controller.toggle_mode();
                self.controller.free_cam.move_speed = FREE_SPEED;
                self.controller.free_cam.look_sensitivity = FREE_SENSITIVITY;
            }
            CameraChoice::Orbit => {
                let offset = Vec3::from(film.eye) - Vec3::from(hero);
                let distance = offset.length();
                if distance > 1e-3 {
                    let direction = offset / distance;
                    self.orbit.yaw = (-direction.x).atan2(direction.z);
                    self.orbit.elevation = direction.y.asin();
                    self.orbit.distance = distance;
                }
                self.clamp_orbit();
                self.controller.mode = CameraMode::FreeCam;
                self.place_orbit(hero);
            }
        }
    }

    /// The authored view the choice draws at `tick`: the chosen slot's camera, or `film` (the
    /// film's own camera) for every other choice and while that slot holds no live object.
    #[must_use]
    pub fn authored_view(
        &self,
        timeline: &FilmTimeline,
        tick: f32,
        film: ViewCamera,
    ) -> ViewCamera {
        match self.choice {
            CameraChoice::Slot(slot) => timeline
                .slot_camera(slot, tick)
                .map_or(film, |camera| ViewCamera::from_authored(&camera)),
            _ => film,
        }
    }

    /// Turns the view by a drag of (`dx`, `dy`) CSS pixels: round the hero in Orbit, in place in
    /// Free. Does nothing in Film.
    pub fn drag(&mut self, dx: f32, dy: f32) {
        match self.choice {
            CameraChoice::Film | CameraChoice::Slot(_) => {}
            CameraChoice::Orbit => {
                self.orbit.yaw -= dx * ORBIT_SENSITIVITY;
                self.orbit.elevation += dy * ORBIT_SENSITIVITY;
                self.clamp_orbit();
            }
            CameraChoice::Free => {
                let sens = self.controller.free_cam.look_sensitivity;
                self.controller.free_cam.rotate(dx * sens, -dy * sens);
            }
        }
    }

    /// A wheel or pinch step: `factor` above 1 moves away (Orbit) or back (Free), below 1 moves
    /// closer or forward. Free moves `(1 - factor) * FREE_ZOOM_METRES` along the view.
    pub fn zoom(&mut self, factor: f32) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        match self.choice {
            CameraChoice::Film | CameraChoice::Slot(_) => {}
            CameraChoice::Orbit => {
                self.orbit.distance *= factor;
                self.clamp_orbit();
            }
            CameraChoice::Free => {
                self.controller
                    .free_cam
                    .move_forward((1.0 - factor) * FREE_ZOOM_METRES);
            }
        }
    }

    /// Sets the held move axes `[forward, right, up]` (each -1 to 1) and whether fast is held.
    /// Only Free moves.
    pub fn set_move(&mut self, axes: [f32; 3], fast: bool) {
        self.movement = (axes.map(|axis| axis.clamp(-1.0, 1.0)), fast);
    }

    /// Advances `seconds` of wall-clock time (so the camera moves while the film is paused),
    /// given the film camera and the hero at the film's current tick.
    pub fn update(&mut self, seconds: f32, film: ViewCamera, hero: [f32; 3]) {
        self.controller.set_authored_transform(film);
        match self.choice {
            CameraChoice::Film | CameraChoice::Slot(_) => {}
            CameraChoice::Orbit => self.place_orbit(hero),
            CameraChoice::Free => {
                let ([forward, right, up], fast) = self.movement;
                let step = FREE_SPEED * seconds * if fast { FREE_FAST } else { 1.0 };
                let cam = &mut self.controller.free_cam;
                cam.move_forward(forward * step);
                cam.move_right(right * step);
                cam.move_up(up * step);
            }
        }
    }

    fn clamp_orbit(&mut self) {
        self.orbit.distance = self
            .orbit
            .distance
            .clamp(ORBIT_DISTANCE.0, ORBIT_DISTANCE.1);
        self.orbit.elevation = self
            .orbit
            .elevation
            .clamp(ORBIT_ELEVATION.0, ORBIT_ELEVATION.1);
    }

    /// Puts the fly camera on the orbit sphere, facing the hero.
    fn place_orbit(&mut self, hero: [f32; 3]) {
        let OrbitState {
            yaw,
            elevation,
            distance,
        } = self.orbit;
        let cam = &mut self.controller.free_cam;
        cam.yaw = yaw;
        cam.pitch = -elevation;
        cam.position = Vec3::from(hero) - cam.forward() * distance;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::contracts::{ActorTransform, BankVariables, CameraTransform, PaletteControls};

    fn film() -> ViewCamera {
        ViewCamera {
            eye: [100.0, 40.0, 200.0],
            target: [100.0, 40.0, 100.0],
            fov_degrees: 50.0,
            roll_radians: 0.0,
            view_matrix: None,
        }
    }

    const HERO: [f32; 3] = [100.0, 40.0, 100.0];

    fn eye(camera: &PlayerCamera) -> Vec3 {
        camera.controller().free_cam.position
    }

    #[test]
    fn orbit_eye_stays_at_distance_and_faces_the_hero() {
        let mut camera = PlayerCamera::default();
        camera.choose(CameraChoice::Orbit, &film(), HERO);
        for (dx, dy) in [(0.0, 0.0), (120.0, -30.0), (-400.0, 90.0)] {
            camera.drag(dx, dy);
            camera.update(0.02, film(), HERO);
            let free = &camera.controller().free_cam;
            let to_hero = Vec3::from(HERO) - free.position;
            assert!(
                (to_hero.length() - camera.orbit().distance).abs() < 1e-3,
                "eye is at the orbit distance"
            );
            assert!(
                free.forward().dot(to_hero.normalize()) > 0.9999,
                "forward points at the hero"
            );
        }
    }

    #[test]
    fn orbit_keeps_the_film_eye_when_in_range() {
        let mut camera = PlayerCamera::default();
        camera.choose(CameraChoice::Orbit, &film(), HERO);
        assert!(
            (eye(&camera) - Vec3::from(film().eye)).length() < 1e-3,
            "no jump"
        );
        assert!((camera.orbit().distance - 100.0).abs() < 1e-3);
    }

    #[test]
    fn orbit_follows_a_moving_hero() {
        let mut camera = PlayerCamera::default();
        camera.choose(CameraChoice::Orbit, &film(), HERO);
        let before = eye(&camera) - Vec3::from(HERO);
        let moved = [HERO[0] + 50.0, HERO[1], HERO[2] - 20.0];
        camera.update(0.02, film(), moved);
        let after = eye(&camera) - Vec3::from(moved);
        assert!(
            (before - after).length() < 1e-3,
            "same offset round the new position"
        );
    }

    #[test]
    fn drag_turns_the_orbit_and_clamps_its_pitch() {
        let mut camera = PlayerCamera::default();
        camera.choose(CameraChoice::Orbit, &film(), HERO);
        let yaw = camera.orbit().yaw;
        camera.drag(100.0, 0.0);
        assert!((camera.orbit().yaw - (yaw - 0.5)).abs() < 1e-5, "yaw turns");
        camera.drag(0.0, 100_000.0);
        assert!((camera.orbit().elevation - ORBIT_ELEVATION.1).abs() < 1e-6);
        camera.drag(0.0, -200_000.0);
        assert!((camera.orbit().elevation - ORBIT_ELEVATION.0).abs() < 1e-6);
    }

    #[test]
    fn zoom_clamps_the_orbit_distance() {
        let mut camera = PlayerCamera::default();
        camera.choose(CameraChoice::Orbit, &film(), HERO);
        camera.zoom(1e6);
        assert!((camera.orbit().distance - ORBIT_DISTANCE.1).abs() < 1e-3);
        camera.zoom(1e-9);
        assert!((camera.orbit().distance - ORBIT_DISTANCE.0).abs() < 1e-3);
        camera.zoom(f32::NAN);
        assert!(
            (camera.orbit().distance - ORBIT_DISTANCE.0).abs() < 1e-3,
            "NaN ignored"
        );
    }

    #[test]
    fn orbit_from_a_far_film_eye_clamps_the_distance() {
        let mut far = film();
        far.eye = [100.0, 40.0, 5000.0];
        let mut camera = PlayerCamera::default();
        camera.choose(CameraChoice::Orbit, &far, HERO);
        assert!((camera.orbit().distance - ORBIT_DISTANCE.1).abs() < 1e-3);
    }

    #[test]
    fn free_starts_at_the_film_eye_facing_the_target() {
        let mut camera = PlayerCamera::default();
        camera.choose(CameraChoice::Free, &film(), HERO);
        assert_eq!(camera.controller().mode, CameraMode::FreeCam);
        assert!((eye(&camera) - Vec3::from(film().eye)).length() < 1e-4);
        let to_target = (Vec3::from(film().target) - Vec3::from(film().eye)).normalize();
        assert!(camera.controller().free_cam.forward().dot(to_target) > 0.9999);
    }

    #[test]
    fn free_forward_for_a_second_moves_by_the_speed() {
        let mut camera = PlayerCamera::default();
        camera.choose(CameraChoice::Free, &film(), HERO);
        let start = eye(&camera);
        camera.set_move([1.0, 0.0, 0.0], false);
        camera.update(1.0, film(), HERO);
        assert!(((eye(&camera) - start).length() - FREE_SPEED).abs() < 1e-3);
        let start = eye(&camera);
        camera.set_move([1.0, 0.0, 0.0], true);
        camera.update(1.0, film(), HERO);
        assert!(((eye(&camera) - start).length() - FREE_SPEED * FREE_FAST).abs() < 1e-2);
    }

    #[test]
    fn free_zoom_moves_along_the_view() {
        let mut camera = PlayerCamera::default();
        camera.choose(CameraChoice::Free, &film(), HERO);
        let start = eye(&camera);
        camera.zoom(0.5);
        let moved = eye(&camera) - start;
        assert!((moved.length() - 10.0).abs() < 1e-3);
        assert!(
            moved
                .normalize()
                .dot(camera.controller().free_cam.forward())
                > 0.9999
        );
    }

    #[test]
    fn film_choice_is_authored_and_ignores_input() {
        let mut camera = PlayerCamera::default();
        camera.choose(CameraChoice::Free, &film(), HERO);
        camera.choose(CameraChoice::Film, &film(), HERO);
        assert_eq!(camera.controller().mode, CameraMode::Authored);
        camera.drag(50.0, 50.0);
        camera.zoom(2.0);
        camera.set_move([1.0, 1.0, 1.0], true);
        camera.update(1.0, film(), HERO);
        assert_eq!(camera.controller().mode, CameraMode::Authored);
        assert_eq!(camera.controller().authored, film());
    }

    #[test]
    fn hero_is_actor_zero_or_the_film_eye() {
        let camera = CameraTransform {
            eye: [1.0, 2.0, 3.0],
            ..CameraTransform::default()
        };
        let mut record = TrajectoryRecord {
            tick: 0,
            camera,
            actors: Vec::new(),
            audio_cues: Vec::new(),
            palette: PaletteControls::default(),
            bank: BankVariables::default(),
        };
        assert_eq!(
            hero_position(&record),
            [1.0, 2.0, 3.0],
            "no actors: the eye"
        );
        let actor = |actor_id, x| ActorTransform {
            actor_id,
            model_name: String::new(),
            shape_id: 0,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [x, 0.0, 0.0],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        record.actors = vec![actor(1, 9.0)];
        assert_eq!(
            hero_position(&record),
            [1.0, 2.0, 3.0],
            "no actor 0: the eye"
        );
        record.actors = vec![actor(1, 9.0), actor(0, 7.0)];
        assert_eq!(hero_position(&record), [7.0, 0.0, 0.0]);
    }

    #[test]
    fn parse_names() {
        assert_eq!("orbit".parse(), Ok(CameraChoice::Orbit));
        assert_eq!("film".parse(), Ok(CameraChoice::Film));
        assert_eq!("free".parse(), Ok(CameraChoice::Free));
        assert_eq!("camera-1".parse(), Ok(CameraChoice::Slot(0)));
        assert_eq!("camera-8".parse(), Ok(CameraChoice::Slot(7)));
        for bad in [
            "", "x", "Orbit", "camera-0", "camera-9", "camera-", "camera-x",
        ] {
            assert_eq!(
                bad.parse::<CameraChoice>(),
                Err(format!("unknown camera {bad:?}")),
                "{bad}"
            );
        }
        for choice in [
            CameraChoice::Film,
            CameraChoice::Orbit,
            CameraChoice::Free,
            CameraChoice::Slot(3),
        ] {
            assert_eq!(choice.to_string().parse(), Ok(choice));
        }
        assert_eq!(CameraChoice::Film.to_string(), "film");
        assert_eq!(CameraChoice::Orbit.to_string(), "orbit");
        assert_eq!(CameraChoice::Free.to_string(), "free");
        assert_eq!(CameraChoice::Slot(0).to_string(), "camera-1");
        assert_eq!(CameraChoice::Slot(7).to_string(), "camera-8");
    }

    fn view_timeline() -> FilmTimeline {
        let film = include_bytes!("../../../tests/fixtures/synthetic_timeline.flm");
        FilmTimeline::from_bytes(film).expect("timeline")
    }

    #[test]
    fn a_film_camera_draws_its_slot_whatever_the_film_views() {
        let timeline = view_timeline();
        assert_eq!(
            CameraChoice::film_cameras(&timeline),
            [CameraChoice::Slot(0), CameraChoice::Slot(1)]
        );
        let mut camera = PlayerCamera::default();
        camera.choose(CameraChoice::Slot(1), &film(), HERO);
        assert_eq!(camera.controller().mode, CameraMode::Authored);
        // At tick 1 the film views through slot 0; camera 2 shows slot 1.
        let view = camera.authored_view(&timeline, 1.0, film());
        let slot = timeline.slot_camera(1, 1.0).expect("slot 1 is live");
        assert_eq!(view, ViewCamera::from_authored(&slot));
        camera.drag(50.0, 50.0);
        camera.update(1.0, view, HERO);
        assert_eq!(camera.controller().authored, view, "input leaves it alone");
        camera.choose(CameraChoice::Slot(5), &film(), HERO);
        assert_eq!(
            camera.authored_view(&timeline, 1.0, film()),
            film(),
            "an empty slot falls back to the film camera"
        );
    }
}
