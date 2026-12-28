# Films as text Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `stuntreel script` checks a TOML film script, builds it into a playable `.FLM`, and exports an existing film as a script.

**Architecture:** A new file-free crate, `crates/stunt-script`, holds the script types, the checks, the compiler to `stunt_core::flm::FlmDocument` and the exporter from it.
`crates/stunt-cli/src/script.rs` reads and writes the files and supplies the names of models and sounds.

**Tech Stack:** Rust; `toml`, `serde`, `thiserror`, `glam` (`f64` types), `clap`; `schemars` in task 5.

**Spec:** [`spec.md`](spec.md)

## Global Constraints

- One pull request per task, in order; each has its own sub-issue of [#3752](https://github.com/neilsh/stunt-reel/issues/3752).
- Every rule in the spec's tables has one test that accepts it and one that pins its message.
- No script or film from the game or the community is committed; fixtures are ours.
- `stunt-script` reads no file, environment or clock, and builds for `wasm32-unknown-unknown`.
- Every new dependency gets its `dependencies.toml` entry, citing the task 1 decision record.
- No seam contract under `crates/stunt-core/src/contracts/` changes, and playback of existing films does not change.
- Output is deterministic: maps are `BTreeMap`, and the same script gives the same bytes.
- `mise run check` passes with no warnings before each commit.

## Review Focus

- **Numbers TOML accepts and a film cannot hold** (`nan`, `inf`, positions past 32,767 m): an error naming the item, never a saturated cast. Task 2, and task 3 for computed positions.
- **Two things swapping at one cut**: the new object must not slide in from the old one's place. Task 3.
- **A film longer than 55 s**: propellers keep turning forward past variable 10's wrap. Task 3.
- **A script with an error over an existing output file**: the old film stays. Task 3.
- **A film cut short or with filler after its end** (`flm.md` § 2.3): export says what is wrong or reads up to the epilogue, without a panic. Task 4.
- **An actor taking an explosion's slot**: it does not inherit the explosion's animate word. Task 3.

---

### Task 1: Decision record and format reference

**Files:**
- Create: `docs/adr/<next free number>-films-can-be-written-as-toml-scripts.md`
- Create: `docs/film-script.md`
- Modify: `docs/SPEC.md` § 2.1, `GLOSSARY.md`, `work/2026-12/3752_film-script/README.md`

**Interfaces:**
- Produces: `docs/film-script.md`, the current rules of format version 1, which tasks 2 to 5 cite and keep true.

- [ ] **Step 1: Write the decision record.**
  Status: accepted 2026-12-27, Neil's choice, #3752.
  Decision: `stuntreel` may write films from a TOML script and export films to one; the crate is file-free; editors, timelines and `.ALL` archives stay out; no script exported from a game or community film is committed or hosted; the crate may take `serde`, `toml`, `thiserror`, `glam` and `schemars`.
  Considered options: the spec's three approaches, and JSON and KDL.
- [ ] **Step 2: Amend `docs/SPEC.md` § 2.1.**
  Under "No Authoring GUI Systems & Timeline Scrubbing", add one sentence that a film may be written as a text script, linking the record.
- [ ] **Step 3: Write `docs/film-script.md`.**
  The example, then the spec's "The script, version 1" tables and rules as current fact.
  Say at the top which commands exist so far; each later task updates that line.
- [ ] **Step 4: Add `Script`, `Scene`, `Mark` and `Place` to `GLOSSARY.md`,** checking first that `Scene` does not clash with the film scene defined there; if it does, use "Script scene".
- [ ] **Step 5: Run `mise run check`,** have a fresh reviewer read the diff (AGENTS.md, Committing rule 5), and commit `docs: let films be written as TOML scripts`.

---

### Task 2: Script types, loading, checks, `script check` and `script list`

**Files:**
- Create: `crates/stunt-script/Cargo.toml`, `clippy.toml` (the bans of `crates/stunt-scene/clippy.toml`), `src/lib.rs`, `src/model.rs` (types), `src/time.rs` (`Time`, rows), `src/load.rs`, `src/check.rs`, `src/problem.rs`
- Create: `crates/stunt-scene/src/model_names.rs`; `crates/stunt-cli/src/script.rs`
- Create: `tests/fixtures/film_script_barn_run.toml` (the spec's example), with its line in `tests/fixtures/README.md`
- Modify: `crates/stunt-cli/src/main.rs` (dispatch beside `set`, and the main help), `crates/stunt-cli/Cargo.toml`, `dependencies.toml`, `mise-tasks/gate.toml` (`check-wasm` gains `-p stunt-script`), `docs/tasks.md`, `docs/development.md`, `docs/ARCHITECTURE.md`, `docs/film-script.md`
- Test: `crates/stunt-script/tests/it/{main,load_test,check_test}.rs`, `crates/stunt-cli/tests/it/script_test.rs`

**Interfaces:**
- Produces, in `stunt_script`:

```rust
pub const FORMAT_VERSION: u32 = 1;
pub fn load(text: &str) -> Result<Script, LoadError>;
pub fn check(script: &Script, names: &Names) -> Vec<Problem>;

/// Ids a writer can use, and what to call them.
pub struct Names { pub models: BTreeMap<u16, String>, pub sounds: BTreeMap<u16, String> }
pub enum Severity { Error, Warning }
pub struct Problem { pub severity: Severity, pub place: String, pub text: String }
// Display: "error: <place>: <text>"

/// Seconds or a mark's name.
pub enum Time { Seconds(f64), Mark(String) }
/// A number, or rows of a time and a value.
pub enum Value { Constant(f64), Rows(Vec<(Time, f64)>) }
/// `heading` only: a `Value`, or `"path"`.
pub enum Heading { Path, Value(Value) }
/// The id at the end of a cast or sample text.
pub fn trailing_id(text: &str) -> Option<u16>;
```

  `Script`, `Scene`, `Camera`, `Actor`, `Gun`, `Explosion` and `Sound` are `serde` structs with the spec's field names, `#[serde(deny_unknown_fields)]`, `Option` for each optional field, and `BTreeMap` for each named table.
- Produces, in `stunt_scene::model_names`: `pub struct ModelInfo { pub id: u16, pub name: String, pub size: [f32; 3] }` and `pub fn model_list(assets: &OpenAssets<'_>) -> Result<Vec<ModelInfo>, LoadError>`, sorted by id.

- [ ] **Step 1: Write the failing load tests.**

```rust
#[test] fn the_example_loads()            // fixture loads; order == ["attack"], cameras chase and wide
#[test] fn a_missing_version_is_refused() // "no format_version; add \"format_version = 1\" at the top"
#[test] fn another_version_is_refused()   // "this script is format_version 2, but this stuntreel reads version 1",
                                          // also when the file holds a field version 1 does not know
#[test] fn an_unknown_field_names_its_line() // `pth = ...` in a camera: message holds "pth" and its line number
#[test] fn an_actor_written_twice_is_refused()
#[test] fn a_wrong_time_says_what_it_takes() // `cuts = [[true, "a"]]`: "a time is seconds or a mark's name"
#[test] fn whole_numbers_and_decimals_both_load() // length = 8 and length = 8.0 give equal scripts
```

- [ ] **Step 2: Run `mise run test-rust -- -p stunt-script` and see them fail;** then implement `load`.
  Read `format_version` from a `toml::Table` first, then deserialize the text itself so errors keep their line.
  `Time`, `Value`, `Heading` and the rows have hand-written `Deserialize` visitors, because an untagged enum's error says only that no variant matched.
- [ ] **Step 3: Write the failing check tests,** as a table of (edit to the example, expected line).
  It holds at least:

```text
scene attack, camera wide, watch: no actor called "cammel"
scene attack, cuts: no camera called "wide2"
scene attack, cuts: the first cut is at 3 s, not 0
scene attack, sounds: no sound called "bong"
scene attack, explosions: no mark called "hitt"
scene attack, origin: no place called "feild"
order: no scene called "atack"
scene attack, actor biplane: not in the cast
scene attack, actor camel, path: the row at 5 s comes after the row at 6 s but is not later
scene attack, actor camel, path: 9 s is after the scene's end at 8 s
scene attack, actor camel: needs one of at, path, on or follow
scene attack, actor camel: has both at and path
scene attack, actor a: hangs on itself through b
scene attack, camera wide, zoom: 9 is outside 0.05 to 7.99
scene attack, actor camel, path: nan is not a number a film can hold
scene attack, actor camel, path: 40000 m is past the 32767 m a film can hold
sounds, bang, gain: 0.5 is not 0.22, 0.36, 0.6 or 1.0
cast, camel: no id such as 0x7F19 at the end of "Sopwith Camel"
scene attack, actor truck: enters at 6 s, after it leaves at hit (5.5 s)
scene attack, sounds: 7.995 s is not before the scene's end at 8 s
scene attack, cuts: two cuts at 3 s
scene attack, sounds: the row at 5 s comes after the row at 6 s but is earlier
scene attack, sounds: two sounds on channel 0 at 5.5 s
warning: cast, camel: no model 0x7FFF in the open models; it draws as a box
warning: scene attack, camera wide: truck is not there from hit (5.5 s) to 8 s of its shot
warning: scenes, spare: not in order, so it never plays
```

  The truck warning is the example's own, and its only one.
  Add one accepting and one refusing row for each remaining spec rule: gun rate, explosion size and place, captions, `brightness` to `spin` ranges, offsets without `on` or `follow`, `heading = "path"` with `at`, `watch` beside `heading`, and `inside`.
  One test asserts that a script with three separate mistakes reports all three.
- [ ] **Step 4: Implement `check`.**
  Position limits apply to the point after its place is added; numbers in messages print without trailing zeros; a mark in a message is followed by its seconds.
  A name that does not resolve is reported once, and later rules skip that item.
- [ ] **Step 5: Implement `model_list` with a test on an in-memory `AssetSource`.**
  Name, first that applies: the `stunt-gen` recipe row's `paint` (when text) followed by its `aircraft`, `kind`, `species` or the recipe's name; the `props/` row's `class`; its file's `group`; `model`.
  Underscores become spaces.
  Size is the row's `min`/`max`, else the `shapes.csv` box, as width, height, length.
  On the committed data `0x7F19` is `Sopwith Camel`; that assertion goes in a test that reads `data/open`.
- [ ] **Step 6: Implement `script check` and `script list`.**
  Follow `set_cmd.rs` for clap and errors, and `model_sizes/mod.rs` for the open-model folder and its `--open-models` flag.
  Sound names come from `include_str!` of `research/formats/audio/sounds.csv`, columns `chunk_id` and `name`.
  `list models` prints `0x7F19  Sopwith Camel  2.8 x 0.9 x 2 m`; each command's test runs the binary and checks exit status, stdout and stderr.
- [ ] **Step 7: Run `mise run check`, commit `feat(cli): check film scripts and list models and sounds`.**

---

### Task 3: Compiler and `script build`

**Files:**
- Create: `crates/stunt-script/src/{curve,pose,build,slots}.rs`
- Modify: `crates/stunt-script/src/lib.rs`, `crates/stunt-cli/src/script.rs`, `docs/film-script.md`, `research/formats/flm.md`, `research/formats/flm_slice.ksy`
- Test: `crates/stunt-script/tests/it/{build_test,build_props}.rs`, unit tests in `curve.rs`, `pose.rs` and `slots.rs`, `crates/stunt-cli/tests/it/script_test.rs`

**Interfaces:**
- Consumes: task 2's `Script`, `check`, `Problem`; `stunt_core::flm::{FlmDocument, Slice, Epilogue, Op, Create, Interp, FilmTimeline}`.
- Produces:

```rust
pub enum BuildError { Problems(Vec<Problem>), Film(FlmError) }
pub fn build(script: &Script) -> Result<FlmDocument, BuildError>;

// crate-private, used again by task 4
pub(crate) struct Curve<const N: usize> { /* times, values, slopes */ }
impl<const N: usize> Curve<N> {
    pub(crate) fn new(rows: &[(f64, [f64; N])]) -> Self;
    pub(crate) fn at(&self, t: f64) -> [f64; N];
}
pub(crate) struct Angles { pub heading: f64, pub pitch: f64, pub bank: f64 } // degrees
pub(crate) fn frame(a: Angles) -> DMat3;        // columns: right, ahead, up
pub(crate) fn angles(m: DMat3) -> Angles;
pub(crate) fn to_words(a: Angles) -> [u16; 3];  // [rz, rx, ry]
pub(crate) fn from_words(w: [u16; 3]) -> Angles;
pub(crate) fn to_fixed(p: DVec3) -> [i32; 3];
pub(crate) fn from_fixed(p: [i32; 3]) -> DVec3;
```

  `build` runs `check` with empty `Names`, returns `Problems` when any is an error, and reports a slot overflow or a computed position past 32,767 m as a `Problem`.

- [ ] **Step 1: Curve, test first.**
  Rows (0, 0), (1, 10), (2, 10), (3, 0): the curve passes through each row, never leaves 0 to 10, is flat from 1 to 2, and holds outside 0 to 3.
  One row is constant and two rows are a straight line.
  A property test: between two rows a value never leaves the range of the two.
  Interior slopes are the Fritsch–Carlson weighted harmonic mean, 0 where neighbouring slopes differ in sign; an end slope is the three-point estimate, set to 0 against its secant's sign and capped at three times it.
- [ ] **Step 2: Pose, test first.**
  With `F` the direction `(sin h cos p, cos h cos p, sin p)`, `R0 = (cos h, -sin h, 0)` and `U0 = R0 × F`, the frame's right is `R0 cos b - U0 sin b` and its up is `U0 cos b + R0 sin b`.
  Tests: `angles(frame(a))` gives `a` back for pitches under 89 degrees; each axis's conversion agrees with `FilmTimeline` (build a one-actor film heading 90, and `rotate` the evaluated record's quaternion); and each spec rule for a missing or relative angle has a case, among them `on` turning with bank while `follow` does not.
- [ ] **Step 3: Write the failing film tests.**
  Each builds a small script, encodes it, and reads it back with `FilmTimeline::from_bytes`, which must have no `warnings()` and no `stop_reason()`.

```rust
#[test] fn the_example_builds()          // total_ticks 400; at tick 100 the camel is within 1 cm of its curve,
                                         // axes as in crates/stunt-core/tests/it/flm_axes_test.rs
#[test] fn a_cut_cuts_once()             // cut_from_previous only at tick 150
#[test] fn the_camera_aims_at_what_it_watches() // a target crossing the frame, within 0.15 degrees
                                         // at every slice: the player drops each word's low 4 bits
#[test] fn props_swapped_at_a_cut_do_not_slide() // 40 actors leave as 40 others enter 100 m away:
                                         // it builds, and tick by tick no actor is between the two places
#[test] fn slot_63_is_drawn()            // 62 actors at once: 62 actors in the record
#[test] fn too_many_things_name_the_scene_and_time() // 63 actors: "scene a, 0 s: too many things at once (a film holds 62 beside its cameras, or fewer when an actor with a camera inside enters late)"
#[test] fn late_riders_still_find_a_low_slot() // 60 actors at 0 s; at 1 s ten leave and three with cameras inside enter
                                         // the three sort after all the others by name
#[test] fn a_shot_from_one_actor_to_another_cuts() // b, seen from inside, enters at the tick a, seen from inside, leaves
#[test] fn a_new_scene_from_inside_an_actor_still_cuts() // both scenes end and start inside an actor
#[test] fn an_explosions_slot_is_handed_on_clean() // the next actor there has no joint_angles_bam
#[test] fn the_sun_passes_midnight()     // rows 170 to 190: variable 13 stays within 10.1 degrees of 180
#[test] fn the_propeller_never_turns_back() // 120 s with no spin: var 10 never falls but at a zero-length slice
#[test] fn the_sun_crosses_noon_the_short_way() // over 8 s, -10 to 10, 10 to -10, 0 to -30, 350 to 360, and 10 to 0 to 10;
                                         // also [[0, -30], [60, 0], [70, 0]] and [[0, -10], [1.05, 0], [8, 0]]:
                                         // at every tick variable 13 is within 0.1 degrees of the script, round the circle
#[test] fn a_still_actor_takes_no_interp()
#[test] fn sounds_keep_their_flags()     // cue_gain, channel and looped equal the script's
#[test] fn a_caption_ends_with_its_scene() // two scenes, with and without a caption at the second's start
#[test] fn explosions_last_32_ticks()
#[test] fn bullets_stop_at_sea_level()
#[test] fn no_bullet_leaves_at_the_scenes_end() // stop equal to length
#[test] fn moving_a_mark_moves_everything_on_it() // hit 5.5 -> 6.5 shifts explosion, sound, last bullet and truck by 50 ticks
#[test] fn the_same_script_gives_the_same_bytes()
```

- [ ] **Step 4: Implement `slots.rs` and `build.rs`** as the spec's Building section says.
  Gather every object as `{ start, end, shape, flags, slot }`, take the union of boundaries, assign slots in the spec's order, then write the slices.
  A `Slice` holds at most 127 ticks and the step is 5, so none overflows.
- [ ] **Step 5: Settle `flm.md`'s word order.**
  Check `interp`'s three angle words on a corpus film (a banking plane) against the player, then correct `flm.md` §§ 3.3 and 3.4 and `flm_slice.ksy`, or stop and report if the player is the one that is wrong.
- [ ] **Step 6: Add a property test** that any script from a small generator (1 to 3 scenes, 1 to 5 actors, random valid paths and cuts, every number to two decimals) builds, reads back without warnings and has the summed length.
- [ ] **Step 7: Implement `script build`.**
  Load, check with the real names, build, encode, read back with `FilmTimeline`, and only then write to a temporary file beside the output and rename it.
  CLI tests: the example builds; a script with an error exits 1 and leaves an existing output unchanged; a warning alone exits 0.
  Make `script check` call `build` too when it finds no error, so it reports a slot overflow.
- [ ] **Step 8: Look at it.**
  `mise run public-assets -- fetch`, build the example, and render `--open-models --look modern --at-ticks 20,140,250,268,285`; the stills must show the chase, the truck, the bullets and the explosion.
  Attach them to the project thread.
  Then drop the built film on the web player and say in the PR that it played.
- [ ] **Step 9: Run `mise run check`, commit `feat(cli): build films from scripts`.**

---

### Task 4: `script export`

**Files:**
- Create: `crates/stunt-script/src/export/{mod,states,scenes,fit,relate,names}.rs`, `crates/stunt-script/src/write.rs`
- Modify: `crates/stunt-cli/src/script.rs`, `mise-tasks/test.toml` (`test-corpus` gains `-p stunt-script`), `docs/film-script.md`
- Test: `crates/stunt-script/tests/it/{export_test,write_test,export_corpus_test}.rs`, `crates/stunt-cli/tests/it/script_test.rs`

**Interfaces:**
- Consumes: task 2's types and `Names`; task 3's `build`, `Curve`, `frame`, `angles`, `from_words`, `from_fixed`.
- Produces:

```rust
pub struct Export {
    pub script: Script,
    /// Comment lines for each scene, by its name.
    pub notes: BTreeMap<String, Vec<String>>,
    /// What the script could not hold, one line each, such as "12 smoke columns".
    pub dropped: Vec<String>,
}
pub enum ExportError { NoSlices }
pub fn export(film: &FlmDocument, names: &Names, title: &str) -> Result<Export, ExportError>;
pub fn to_toml(script: &Script, notes: &BTreeMap<String, Vec<String>>) -> String;
```

- [ ] **Step 1: `to_toml`, test first.**
  `load(&to_toml(&s, &notes))` equals `s` for the example and for the generator of task 3 step 6.
  Scenes are written in `order`; rows go one to a line when they pass 100 characters; actors and cameras under 130 characters are inline; numbers are written with at most two decimals, and no trailing zeros.
- [ ] **Step 2: Write the failing export tests,** each on a film `build` makes from a script of ours:

```rust
#[test] fn a_path_comes_back_within_tolerance()
#[test] fn a_still_actor_comes_back_as_at()
#[test] fn a_camera_that_watches_comes_back_as_watch()
#[test] fn a_rider_comes_back_as_on_and_a_wingman_as_follow() // the leader banks, so the two differ
#[test] fn a_heading_along_the_path_is_left_out()
#[test] fn a_cut_with_no_jump_stays_in_one_scene()
#[test] fn a_cut_with_a_jump_starts_a_scene()
#[test] fn guns_and_explosions_come_back()
#[test] fn a_shared_time_becomes_a_mark()
#[test] fn smoke_is_counted_as_dropped()       // a film holding shape 0x010D, written with FlmDocument
#[test] fn a_padded_film_exports()             // tests/fixtures/synthetic_epilogue_filler.flm
#[test] fn an_empty_film_is_refused()          // synthetic_empty.flm: "the film has no slices"
#[test] fn an_actor_that_jumps_inside_a_shot_becomes_two() // also two of one model swapping slots mid-shot
#[test] fn a_view_slot_with_nothing_in_it_holds_the_last_camera()
#[test] fn a_sun_that_crosses_noon_comes_back() // -10 to 10 and 10 to -10, within the fit's tolerance
#[test] fn a_still_actors_heading_comes_back() // the fixed angles of a `create`
```

- [ ] **Step 3: Implement the spec's Exporting steps 1 to 10,** one file to a group: `states` (slice states), `scenes` (1, 2), `fit` (3, 4, 7, 9), `relate` (5, 6, 8), `names` (10).
  Every exported script must pass `check` with no error; where a film breaks a rule (a zoom of 0 or past 7.99, more than 20 bullets a second), the exporter clamps the value and adds a `dropped` line.
- [ ] **Step 4: Corpus round trip,** `#[ignore]`d and run by `mise run test-corpus`.
  For each film under the data root: export, `check`, `build`, read back; compare every actor at each original slice, and the camera at each whose view slot holds a live object.
  It fails when a film does not build, when total ticks differ, or when any vault film's median on-screen position error passes 2.5 pixels of 320.
  It prints the films that fail and the slowest.
  `SR71FLM.FLM`, which is cut short, is an expected refusal; list any other in the test with its reason.
  Post the table on the sub-issue, not the scripts.
- [ ] **Step 5: Implement `script export`.**
  The title is the file's stem; `dropped` lines go to stderr as warnings; a damaged film exits 1 with the `FlmError` text and writes nothing.
- [ ] **Step 6: Edit by text.**
  Export `INTRO.FLM`, move one crash two seconds later, build, and watch the stills either side of it.
  Record the result in `work/2026-12/3752_film-script/journal.md`, with no script text from the film.
- [ ] **Step 7: Run `mise run check`, commit `feat(cli): export films as scripts`.**

---

### Task 5: Schema and how-to guide

**Files:**
- Create: `crates/stunt-script/schema/film-script.schema.json`, `crates/stunt-script/tests/it/schema_test.rs`, `docs/howto/write-a-film-script.md`
- Modify: `crates/stunt-script/Cargo.toml` and `src/{model,time}.rs` (derive `JsonSchema`, by hand for `Time`, `Value`, `Heading` and rows), `dependencies.toml`, `docs/development.md` (the how-to list), `docs/film-script.md`, `work/2026-12/3752_film-script/README.md` (`outcome`)

**Interfaces:**
- Consumes: task 2's types.
- Produces: the committed schema, kept equal to the derive as `crates/stunt-parity/tests/it/schema_test.rs` does.

- [ ] **Step 1: Write `schema_test.rs`** after that file's `check`, with the same `STUNT_UPDATE_SCHEMA` switch, and see it fail.
- [ ] **Step 2: Add `schemars` as `stunt-parity` does and derive,** then generate the schema.
  A second test asserts that the schema names every field of the spec's tables and sets `additionalProperties` to false on each item.
- [ ] **Step 3: Write the guide:** describe a film, find models and sounds with `script list`, write the script, check, build, look at stills, change one mark.
  It says how big a plane is, that exported scripts of other people's films are not to be published, and how an editor picks up the schema (`#:schema <path>` on the first line).
  Run every command in it.
- [ ] **Step 4: Fresh review of the guide,** `mise run check`, write the README's `outcome`, commit `docs(howto): write a film script`, and close #3752 once the last sub-issue closes.
