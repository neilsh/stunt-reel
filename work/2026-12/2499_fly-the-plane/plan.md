# Fly a film's plane: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task.

**Goal:** a viewer of any film with an aircraft takes it over in the web player, flies it, crashes it, starts again and goes back to the film.

**Architecture:** the flight, its takeover and its chase camera are pure Rust in `stunt-player` (PR 1). `stunt-core` learns to draw one actor at a given pose, to say what surface lies under a point and to build a world for a flight (PR 2). The browser binding and the page join them (PR 3).

**Tech stack:** Rust, glam, wasm-bindgen, plain TypeScript and HTML. No new dependency.

**Spec:** [`spec.md`](spec.md). Base `379710b`; line numbers below are its.

## Global constraints

- Nothing from `STUNT.EXE` or its data: no code, constant, table or art (ADR 0079).
- The model reads no clock and does no input or output; one step is one 50 Hz tick (`[I4]`).
- `FilmTimeline` is never written to. `FilmScene::frame`, `frame_from` and `frame_spanned` give the same frames as before.
- Tests use synthetic fixtures only; no film, archive or game picture is committed.
- Page controls are plain HTML.
- PRs 1 and 2 do not depend on each other. PR 3 needs both merged.

## Review focus

- **A film that loses or changes the flown slot** (INTRO does at each shot): the plane keeps its shape and place. Test in PR 2.
- **Models or files replaced without a reload** before a takeover: the flight uses the film's own world. Check in PR 3.
- **A film reload while flying** (look, quality, shapes, another film, new open models, game folder): the flight ends first and the film's world is back before anything reuses it. Check in PR 3.
- **A key held as the page loses focus**: the stick centres. Check in PR 3.
- **A long frame** (a background tab): the flight steps only for the seconds the page passes, at most 0.25 s times the speed. Test in PR 1.
- **A plane standing or moving where there is no terrain** (a ship, a pier): the takeover does not crash it. Test in PR 1.

---

## PR 1: the flight (`stunt-player`, medium)

`feat(web-player): add the flight model for a film's plane`

**Files**
- Create `crates/stunt-player/src/flight.rs`: the model, moved from [`flight-model.rs`](flight-model.rs).
- Create `crates/stunt-player/src/takeover.rs`: which plane, its speed, and the session.
- Modify `crates/stunt-player/src/lib.rs` (two `pub mod`), `docs/ARCHITECTURE.md` line 45 (add "flight" to the crate's list).

It stays in `stunt-player` because that crate is already pure and tested natively, and the page is its only user. A crate of its own can wait for a second one.

**Produces**

```rust
// flight.rs, as in flight-model.rs
pub struct Stick { pub pitch: f32, pub roll: f32, pub throttle: f32 }
pub enum Phase { Rolling, Flying, Crashed { water: bool } }
pub struct Flight { /* position, attitude, speed, throttle, phase public */ }

// takeover.rs
/// The ids a film's aircraft have.
pub const AIRCRAFT_SHAPES: RangeInclusive<u16> = 0x7F00..=0x7FFF;
/// Ticks a crash's explosion lasts.
pub const BLAST_TICKS: u32 = 48;

pub struct FlightSession { /* private */ }
impl FlightSession {
    /// Takes over the plane at `tick`; `None` when the film shows none there.
    pub fn take_over(timeline: &FilmTimeline, tick: f32, radius: impl Fn(u16) -> Option<f32>, ground: impl Fn(Vec3) -> f32) -> Option<Self>;
    /// Moves the flight on by `film_seconds` (0 while paused) and the camera by `wall_seconds`.
    pub fn advance(&mut self, film_seconds: f32, wall_seconds: f32, ground: impl Fn(Vec3) -> f32, water: impl Fn(Vec3) -> bool);
    pub fn set_stick(&mut self, stick: Stick);
    /// Back to the takeover, its camera too.
    pub fn restart(&mut self);
    pub fn phase(&self) -> Phase;
    /// The plane as drawn now, and one tick before.
    pub fn poses(&self) -> (ActorTransform, ActorTransform);
    /// Where it hit and the explosion's age, 0 to 1; `None` before a crash and once it is over.
    pub fn blast(&self) -> Option<([f32; 3], f32)>;
    pub fn camera(&self) -> CameraTransform;
    pub fn drag(&mut self, dx: f32, dy: f32);
    pub fn zoom(&mut self, factor: f32);
}
```

**Decided**
- `take_over` picks the lowest `actor_id` whose `shape_id` is in `AIRCRAFT_SHAPES`, clones that `ActorTransform` and sets `view = false`.
- The speed compares with `timeline.sample(tick - 10.0)`; it is `None` when `tick < 10`, the slot is missing there, its shape differs, or the result is not finite or is over 150 m/s.
- `advance` adds `film_seconds * 50` to a carry and steps once for each whole tick, keeping the flight before the last step. `poses` interpolates between the two by the carry (position linear, attitude slerp); the pose "before" is the same one tick earlier, that is the older of the two states moved by the same share from the state before it, so the session keeps three states. A restart sets all three to the takeover.
- After a crash ticks still pass: `step` does nothing, the three states go on shifting so the wreck comes to rest within two ticks, and the explosion's tick count rises.
- Camera: spec § Chase camera. With `d = clamp(5 * radius, 5, 40) * zoom` and `flat` the nose with its height times 0.6, normalised, the eye wants `p - flat_turned * d + up * 0.3 * d`, where `flat_turned` is `flat` turned by the drag's yaw and pitch (0.005 rad a pixel, pitch within -0.3 to 1.2). It moves with the plane and closes the rest of the gap by `min(1, wall_seconds / 0.25)`, so drag and wheel work while paused. The target is `p + nose * 1.5 * d` with no drag, moving to `p` over the first 0.5 rad of drag, so the plane stays in view when looked at from the side. The first eye is the wanted one. `radius` unknown counts as 2 m. Other `CameraTransform` fields are the default's.
- Whether ground is water costs more to find than its height, and only a touch or a roll needs it. So replace `flight-model.rs`'s `Ground`: `Flight::step` takes `ground: impl Fn(Vec3) -> f32` and `water: impl Fn(Vec3) -> bool`, and calls `water` only when `rolling` or when `gap <= 0.0`; `Flight::start` takes the height. The camera uses the height alone.

**Steps**
- [ ] Move `flight-model.rs` in, with the lints the crate asks for, and write its tests first against a stub `step`:
  - `level_flight_holds_height_and_speed`: from 300 m at 30 m/s, 500 ticks hands off: height within 0.5 m, speed within 0.1, 300 m covered within 1.
  - `a_bank_turns_toward_the_low_wing`: 100 ticks of `roll: 0.4`: heading `atan2(nose.x, nose.z)` below -0.1; mirrored with `roll: -0.4`; 250 ticks after release `up.y > 0.98`.
  - `climbing_costs_speed`: 100 ticks of `pitch: 0.3`: above 305 m and under 30 m/s.
  - `a_held_stick_loops`: `pitch: 1.0, throttle: 1.0` for 500 ticks passes `up.y < -0.9` and later `up.y > 0.9`.
  - `throttle_shut_stalls_and_sinks`: shut throttle with `pitch: 0.5` for the first 150 ticks: speed falls below `stall()`, and the plane is lower at tick 750 than at tick 500.
  - `a_dive_into_water_crashes` and the same into land, started 60 m up at 30 m/s with the nose 30° down and `pitch: -0.1` held (a held full push flies an outside loop and may never land): phase `Crashed` with the right `water`, position on the surface, and no change over 10 more steps.
  - `a_gentle_touch_rolls_and_stops`, `a_standing_plane_takes_off`, `rolling_into_a_steep_hill_crashes`.
  - `a_plane_off_the_terrain_does_not_crash_at_the_takeover`: standing, or level at 10 m/s, 1 m over water it starts `Rolling` and is still `Rolling` after a tick; standing, 500 ticks hands off leave it `Rolling` where it was; after it flies, gentle contact with water crashes it.
  - `the_same_inputs_give_the_same_flight`: 2,000 ticks of a scripted stick twice, equal by `==`.
- [ ] Write `takeover.rs` and its tests, on a synthetic `FilmTimeline` as `camera.rs`'s tests build one:
  - picks the lowest aircraft slot, skips a car in slot 0, and gives `None` with no aircraft;
  - speed from ten ticks; a jump of 1,000 m in ten ticks gives 30 m/s;
  - (film and wall seconds equal unless said) one `advance` of 0.25 s equals 25 of 0.01 s in phase and, within 1 mm, in place; with no film time no plane moves, and a drag then moves the camera once wall time passes;
  - `poses` moves by half a tick's distance between 0.04 s and 0.05 s;
  - `poses` is constant from two ticks after a crash, whatever the step sizes;
  - the camera eye never goes under the ground plus 0.8 m;
  - `blast` runs 0 to 1 over 48 ticks and then is `None`; `restart` gives the first poses, camera and phase again.
- [ ] `mise run check-rust`, then `mise run check`; PR.

---

## PR 2: drawing a flown plane (`stunt-core`, medium)

`feat(core): draw a flown aircraft in place of its film slot`

**Files**
- Create `crates/stunt-core/src/scene/flown.rs` for the types, the constant, `replace_slot` and the cel choice. The `FilmScene` methods go in `scene/film.rs`, whose fields and `frame_with` are private to it.
- Modify `scene/mod.rs`, `world/terrain.rs` or `contracts/palette/` for the water test, `crates/stunt-player-wasm/src/film.rs` (`Kit::flight_world`).
- Tests in `crates/stunt-core/tests/it/scene_flown_test.rs` (new, listed in `main.rs`) on the synthetic film and world `scene_detail_test.rs` uses.

**Produces**

```rust
/// An aircraft drawn where a viewer flies it, in place of its film slot.
pub struct FlownActor { pub now: ActorTransform, pub before: ActorTransform, pub blast: Option<FlownBlast> }
pub struct FlownBlast { pub at: [f32; 3], pub age: f32 }
/// The side of a flown plane's explosion, in metres.
pub const FLOWN_BLAST_SIZE: f32 = 8.0;

impl FilmScene {
    /// [`Self::frame_from`] with `flown` in place of its slot.
    pub fn frame_flown(&self, tick: f32, camera: &CameraTransform, flown: &FlownActor) -> SceneFrame;
    /// The height of the terrain at `p` nearest height `p[1]`; 0 off the map.
    pub fn ground_height(&self, p: [f32; 3]) -> f32;
    /// Whether the surface there is water. Slower than [`Self::ground_height`]: ask at a touch.
    pub fn ground_is_water(&self, p: [f32; 3]) -> bool;
    /// The scene's world, with what another scene of the same film lacks to draw it.
    pub fn into_detail_world(self) -> Option<DetailWorld>;
}

pub enum WorldFrom { /* … */
    /// The load builds it, seen also from these cameras.
    Around(Vec<CameraTransform>),
}

// stunt-player-wasm, film.rs
impl Kit { pub fn flight_world(&self, flm: &[u8], shapes: FilmShapes<'_>, look: PlayerLook, at: [f32; 3]) -> Result<Option<DetailWorld>, PlayerError>; }
```

**Decided**
- `frame_with` (line 1295) gains `flown: Option<&FlownActor>`. A helper `replace_slot(actors, actor)` swaps the entry of the same `actor_id`, or inserts it in `actor_id` order. It runs on `record.actors` with `now` and on `previous_actors` with `before`, straight after each is sampled.
- With `flown`: `impact_draws` drops impacts of that slot, and the frame's `palette` is the record's with `brightness` and `saturation` at `PALETTE_CONTROL_FULL`.
- The explosion joins what `sprite_draws` returns. The cel is the one the scene has an image of nearest to index `min(11, floor(age * 12))` in `EXPLOSION_CELS`, the earlier of two equally near: a `SpriteDraw` with `after: None`, `blend: None`, or nothing when it has none; and with `blasts` on a `BlastDraw`. `found` and `blasts()` take the age from the film's words, so give `FoundBlast` an `age: Option<f32>` that wins over `cache.words.age`. Ordinal is `u16::MAX`; the word is 0. The Modern renderer already leaves out a cel its blast replaces; check that it does for this ordinal.
- `ground_height` is `World::ground_plane(x, z, y).height_at(x, z)`. `ground_is_water` is true when `World::ground_colours` is empty there, which it is only off the terrain, or when `ground_colour` (line 1727), with ranks from an eye at `p`, gives a water colour. Without a world: 0 and false. They are two methods because the second scans every cover triangle and sorts the ground.
- The water colour test is the shader's `water_index` (`mode13h.wgsl` line 2266) on `MODE_13H_PALETTE`: entries 136 to 143, or an entry from 200 whose blue is over its red by more than 0.08 and not under its green. Name the shader function in the doc comment.
- `WorldFrom::Around(extra)`: `load_building` appends `extra` to the slice cameras before `CameraPath::new` (line 981) and builds as `Build` does (line 1056 must treat it so). The appended cameras do not reach `BuiltFrom::cameras`. The features island ignores it.
- `into_detail_world` returns the world with the shapes of its view-facing props and the placed extents, as `DetailSource::complete` does.
- `flight_world` calls `build_scene` with `windowed` true and `WorldFrom::Around`, in the loaded look. For `Around`, `build_scene` uses 1 for both the scenery detail and `source_detail`; left at Modern's 32, `Game` shapes would walk the whole grid at 32 first. The grid: cameras every 500 m on x and z within 6 km of `at` and within 9 km of the island's origin on each axis, 100 m up, looking level, `cut_from_previous: true`, otherwise default. It returns `None` for `FilmShapes::Archive`.

**Steps**
- [ ] Tests, then code, for `frame_flown`:
  - `an_unflown_frame_is_unchanged`: with `now` and `before` the film's own actors at `tick` and `tick - 1`, on a film at full brightness, `frame_flown` equals `frame_from`;
  - `the_flown_pose_moves_matrix_shadow_and_position`;
  - `a_slot_the_film_dropped_is_still_drawn` and `a_slot_whose_shape_changed_keeps_the_flown_shape`;
  - `a_view_slot_is_drawn_whole`;
  - `the_films_dust_for_the_flown_slot_is_left_out`, others kept;
  - `a_faded_film_flies_at_full_brightness`, sky word kept;
  - `an_explosion_draws_its_cel_by_age` at 0, 0.5 and 1, the nearest cel when the scene has only the 2nd, 6th and 7th, and none without the images; in the blast scene one `BlastDraw` with that age.
- [ ] Tests, then code, for `ground_height` and `ground_is_water`: a hill's height, no terrain is water at 0, each colour rule.
- [ ] Tests, then code, for `WorldFrom::Around`: a prop beyond the film's reach is placed only with a camera beside it; with no extra camera the world equals `Build`'s; the `RES` path decodes a shape only the extra camera reaches.
- [ ] `flight_world` tests in `film.rs` beside `window_world`'s: a world on open models, `None` for `Archive`, and equal placements in Classic and Modern.
- [ ] `mise run test-gpu -- <the scene swap tests>` alone, not beside another build (it was killed for memory in a cloud thread), then `mise run check`; PR. It moves no pixel of a film: say so, with the `mise run parity` line for CTRY.

---

## PR 3: the page (`stunt-player-wasm` and `site`, medium)

`feat(web-player): fly a film's plane`

**Files**
- Create `crates/stunt-player-wasm/src/web/flight.rs`; modify `web.rs`, `web/detail.rs`.
- Create `site/src/player/flight.ts` and `flight.test.ts` (keys to stick, messages; no DOM); modify `main.ts`, `site/src/pages/player.astro`, `README.md` (the "Planned" row becomes "Web player", with flying in it).

**Produces**

```rust
#[wasm_bindgen]
impl Player {
    /// Hands the viewer the plane; false when the film shows none now.
    pub fn take_stick(&mut self) -> Result<bool, JsValue>;
    pub fn release_stick(&mut self);
    pub fn restart_flight(&mut self);
    pub fn set_stick(&mut self, pitch: f32, roll: f32, throttle: f32);
    /// 0 no flight, 1 rolling, 2 flying, 3 crashed on land, 4 crashed in water.
    pub fn flight_state(&self) -> u8;
}
```

```ts
/** The stick for the held keys, by event.code: +pitch raises the nose, +roll banks right. */
export function stickFrom(held: ReadonlySet<string>): { pitch: number; roll: number; throttle: number };
/** What the page says when the flight's state changes from `from` to `to`; null for nothing. */
export function flightMessage(from: number, to: number): string | null;
```

**Decided**
- `Player` gains `world_stale: bool`, set by `retire_world` (which `set_open_models` calls) and cleared by a `load` that succeeds. While it is set the scene was built from models or files the player no longer holds, so a flight's world could disagree with its materials: `take_stick` then flies in the film's world. (`DetailDev::reusable` guards the same thing, but only with the detail hooks on.)
- `Player` gains `flight: Option<Flying>`, with the `FlightSession` and the film's own `(World, Option<PlannedWorld>)` while the flight's world is in.
- `take_stick`: drop any inspector swap, `restore_base()`, take the session (stop here with `false` if there is none), build `Kit::flight_world` at the plane, and swap it in. Split the swap out of `install_window` (`web/detail.rs`) and use it for both; it must work with `self.detail` `None`, and the plan comes from `PlannedWorld::take_from`, as in `dev_install_window`. If the world fails to build, fly in the film's world and log it.
- `release_stick`: swap the film's world back, `reseed_camera = true`, clear the pick. `camera_choice` never changed.
- `load` and `reusable_world` call `release_stick` first, so no path reuses or drops the flight's world as the film's. `stop_stream`, `set_open_models` and `retire_world` do so only while the flight's own world is in; a flight in the film's world goes on, since the page hands the open models over some seconds after it opens.
- `frame`: with a flight, skip `stream_detail`; keep the clock, `playback.frame` and the credits as they are; advance the session by film time `seconds * speed` (0 when paused) and wall time `seconds`; build the frame with `frame_flown` from the session's camera and draw it with no camera override. Previews use `frame_flown` with the slot's camera. `drag` and `zoom` go to the session.
- The film's sound goes on; there is no engine or crash sound.
- The button sits beside Play: `<button id="fly" type="button" aria-pressed="false" aria-keyshortcuts="t" disabled>Fly the plane</button>`, reading "Back to the film" while flying. It is enabled with a film loaded. A second one, `<button id="fly-again" hidden>Start again</button>`, shows after a crash.
- Taking over starts a paused film, and moves focus from the button to the picture (`#frame` gets `tabindex="-1"`) so Space does not press it. It also sends `set_move(0, 0, 0, false)`, or a key held in Free stays held.
- While flying, the arrow keys and WASD, E, Q and R are the stick's: `wireSeekKeys` leaves the arrows alone, and the Free camera's keys are off. `,`, `.`, `f`, `g` and the seek bar keep working. Keys are read by `event.code`, with `preventDefault` on the arrows, and are let go on blur, on Meta and on release. T and R ignore `event.repeat`.
- `steerable()` is true while flying. `#frame`'s `steerable` class, set in `changeCamera` today, is also set at takeover and set back at release, when `pointers` is cleared.
- The page looks at `flight_state()` after each frame and speaks once per change, through `say`:
  - from 0, 3 or 4 to 1 or 2: "You have the plane. W and S or ↑ and ↓ pitch, A and D or ← and → bank, E and Q change the throttle. T goes back to the film."
  - to 3: "Crashed. Press R to start again or T to go back to the film."
  - to 4: "Crashed into the water. Press R to start again or T to go back to the film."
  - to 0, said when T, the button or a handover of models or files ended the flight; a load that ended it has its own message: "Back to the film."
  - `take_stick` false: "There is no plane to fly at this point in the film."
- `window.playerStats.flight = { state, takeOverMs }`.
- One paragraph on flying goes in the page's footer help, with the keys in `<kbd>`, saying that the handling is ours and not the game's.

**Steps**
- [ ] `flight.test.ts`: `stickFrom` for each key and its twin, opposite keys cancel, both twins held give 1, an empty set gives zeros; `flightMessage` for each change to 1, 2, 3 or 4, and null for everything else, 1 to 2 and 2 to 1 among them.
- [ ] The binding, then the page.
- [ ] A headless Chromium script in the work folder (`fly.cjs`, after `work/2026-12/2129_web-player/browser-bench/detail-stream.cjs`) on the built site, with these checks:
  - CTRY at tick 300, open models, Classic: press `t`, hold keys, `flight_state()` is 2, the picture differs from the film's;
  - shut the throttle and hold the nose down for 0.3 s of every second until state 3 or 4 (within 60 s; holding it all the time flies an outside loop), a still of the explosion, `r` gives 2 again, `t` gives 0 and the picture at that tick equals an untouched player's;
  - while flying, in turn: change look, quality and shapes, load INTRO, reorder a pack. Each ends the flight, with no console error, and the next film frame equals an untouched player's;
  - `?detail=stream` in Modern with CTRY's `.FLM` alone given as the visitor's file, as `detail-stream.cjs` does (a film with its `.ALL` does not stream): take over, release, and windows install again;
  - a film on open models whose models are handed over again without a reload (the script calls `set_open_models` through a test hook, or the pull request says how it checked by hand): take over, and it flies in the film's world;
  - hold a key, blur the window: the stick is centred;
  - INTRO on its runway: throttle up, then hold the nose up until state 2.
- [ ] Stills of Classic and Modern on open models, in the project thread.
- [ ] `mise run test-site` and `mise run site` for the page, then `mise run check`; PR.

---

## After: a minute on the owner's GPU (`env:local-only`, light)

On Legion's RTX 4070, in Chrome with `--force_high_performance_gpu`, at the site's own canvas size: take over CTRY at tick 300 and fly for 60 s in Classic and in Modern at Standard quality.
Record on the issue the takeover time (bar 1.5 s), the mean and worst frame over the minute, and the same film's own figures.
The bar for a steady rate is a 95th-percentile frame within 16.7 ms.
If the takeover misses its bar, the next step is to build the world in the page's worker, as the detail windows are; if the frame does, a smaller grid.
#2499 stays open until this is recorded; the change that records it writes the work folder's `outcome`.
