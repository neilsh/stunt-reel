//! Flying a film's plane (#2499): the takeover, the world a flight draws in and the way back.

use glam::Vec3;
use stunt_core::contracts::CameraTransform;
use stunt_core::scene::{DetailWorld, FilmScene, FlownActor, FlownBlast, SceneFrame};
use stunt_core::world::World;
use stunt_player::flight::{Phase, Stick};
use stunt_player::takeover::FlightSession;
use stunt_render::PlannedWorld;
use wasm_bindgen::prelude::*;

use super::{Player, js_error};

/// A flight in progress.
#[derive(Debug)]
pub(super) struct Flying {
    session: FlightSession,
    /// The film's own world and plan, set aside while the flight's world is in; `None` while
    /// it flies in the film's world.
    base: Option<(World, Option<PlannedWorld>)>,
}

impl Flying {
    /// Moves the flight on; `film_seconds` is 0 while the film is paused.
    pub(super) fn advance(&mut self, scene: &FilmScene, film_seconds: f32, wall_seconds: f32) {
        self.session.advance(
            film_seconds,
            wall_seconds,
            |p: Vec3| scene.ground_height(p.to_array()),
            |p: Vec3| scene.ground_is_water(p.to_array()),
        );
    }

    /// The chase camera.
    pub(super) fn camera(&self) -> CameraTransform {
        self.session.camera()
    }

    /// The frame at `tick` with the flown plane in it, seen from `camera`.
    pub(super) fn frame(
        &self,
        scene: &FilmScene,
        tick: f32,
        camera: &CameraTransform,
    ) -> SceneFrame {
        let (now, before) = self.session.poses();
        let blast = self.session.blast().map(|(at, age)| FlownBlast { at, age });
        scene.frame_flown(tick, camera, &FlownActor { now, before, blast })
    }

    pub(super) fn drag(&mut self, dx: f32, dy: f32) {
        self.session.drag(dx, dy);
    }

    pub(super) fn zoom(&mut self, factor: f32) {
        self.session.zoom(factor);
    }
}

#[wasm_bindgen]
impl Player {
    /// Hands the viewer the film's plane, from where it is now; `false` when the film shows
    /// none. It flies in a world with scenery all round it, but in the film's own world on the
    /// film's `.ALL`, on open models or game files handed over since the load, or if that
    /// world does not build.
    pub fn take_stick(&mut self) -> bool {
        if self.flight.is_some() {
            return true;
        }
        self.revert_swap();
        self.restore_base();
        let tick = self.clock.tick();
        let Some(scene) = self.scene.as_ref() else {
            return false;
        };
        let Some(session) = FlightSession::take_over(
            scene.timeline(),
            tick,
            |id| scene.shape_extent(id).map(|extent| extent.radius),
            |p: Vec3| scene.ground_height(p.to_array()),
        ) else {
            return false;
        };
        let at = session.poses().0.position_meters;
        let base = self.flight_world(at).and_then(|mut built| {
            let planned = PlannedWorld::take_from(&mut built.world);
            self.swap_in(built, planned)
        });
        self.flight = Some(Flying { session, base });
        true
    }

    /// Ends the flight: the film's world and the chosen camera are back from the next frame.
    pub fn release_stick(&mut self) {
        let Some(flying) = self.flight.take() else {
            return;
        };
        self.revert_swap();
        if let Some((world, plan)) = flying.base {
            self.swap_back(world, plan);
        }
        self.clear_pick();
        self.reseed_camera = true;
        // The camera jumps back to the film's, so a detail window may swap in here.
        self.jumped = true;
    }

    /// Starts the flight again from the takeover.
    pub fn restart_flight(&mut self) {
        if let Some(flying) = self.flight.as_mut() {
            flying.session.restart();
        }
    }

    /// The held controls, each -1 to 1: `pitch` raises the nose, `roll` banks right and
    /// `throttle` opens the throttle.
    pub fn set_stick(&mut self, pitch: f32, roll: f32, throttle: f32) {
        if let Some(flying) = self.flight.as_mut() {
            flying.session.set_stick(Stick {
                pitch,
                roll,
                throttle,
            });
        }
    }

    /// 0 no flight, 1 rolling, 2 flying, 3 crashed on land, 4 crashed in water.
    #[must_use]
    pub fn flight_state(&self) -> u8 {
        self.flight
            .as_ref()
            .map_or(0, |flying| match flying.session.phase() {
                Phase::Rolling => 1,
                Phase::Flying => 2,
                Phase::Crashed { water: false } => 3,
                Phase::Crashed { water: true } => 4,
            })
    }
}

impl Player {
    /// The world a flight from `at` draws; `None` to fly in the film's.
    fn flight_world(&self, at: [f32; 3]) -> Option<DetailWorld> {
        // A scene built from models or files the player no longer holds would disagree with a
        // world built from the new ones. A film with no world has nothing to swap back.
        if self.world_stale || self.scene.as_ref()?.world().is_none() {
            return None;
        }
        let film = self.film.as_ref()?;
        let built = film
            .shapes(self.open_models.as_ref(), &self.game)
            .and_then(|shapes| self.kit.flight_world(&film.flm, shapes, self.look, at));
        built.unwrap_or_else(|error| {
            web_sys::console::error_1(&js_error(format!(
                "the flight's scenery could not build, so it flies in the film's world: {error}"
            )));
            None
        })
    }

    /// Ends a flight whose own world is in; one in the film's world goes on.
    pub(super) fn leave_flight_world(&mut self) {
        if self.flight.as_ref().is_some_and(|f| f.base.is_some()) {
            self.release_stick();
        }
    }
}
