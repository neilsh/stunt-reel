# Per-tick actor light Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Recompute each actor's `ShadeLight` per tick from the sampled film variable 13 (`record.palette.sky`) instead of reusing the film's opening-slice light, verify the parity impact and `LOCATION` tick `7712` fix on canonical lavapipe, repin `expected/lavapipe.toml` in its own commit, and record the findings in evergreen docs and `work/`.

**Architecture:** Keep two distinct lights without changing `RelitShapes`.
`RelitShapes::light()` stays the **decode light** (first slice's variable 13, matching the meshes baked into `self.shapes` and `WorldMesh`), so `scene_renderer.rs:1508` keeps comparing `actor.light != self.relit.light()` to decide when to reuse the load-time mesh, `scene_renderer.rs:2223` and `rotors.rs:88` keep using it as a fixed key, and `crates/stunt-player-wasm/src/alternate.rs:99` keeps decoding swapped shapes under it.
`FilmScene::frame_with` computes a **per-tick world light** `let world_light = ShadeLight::world(record.palette.sky);` and uses it for `frame.actors` (`world_light` for `faces_view` actors, `world_light.for_actor(a.rotation_quat)` otherwise) and for `origin_shape` (for consistency; single-model films keep no relit stream and draw identically).
View-facing props (`frame.rs:464`) and swapped placements (`shape_override.rs:216`) stay on `self.relit.light()`, because the renderer draws them from load-time `self.shapes` and never reads their `light`.

**Tech Stack:** Rust (`stunt-core`, `stunt-render`), `wgpu` GPU tests (canonical Ubuntu 24.04 lavapipe `llvmpipe (LLVM 20.1.2, 256 bits)`), `mise` parity/judge/repin tasks.

**Issue:** [#3706](https://github.com/neilsh/stunt-reel/issues/3706) (combined from the local plan and the approved `status:ready-for-agent` plan comment of `2026-12-27T18:21:32Z`, at `origin/main` `cb40dea`).

## Global Constraints

- Never commit proprietary assets, executables, or scratch files (`NOTICE.md`); all tests run offline on synthetic fixtures/streams.
- Any committed comparison image follows `NOTICE.md`: one 320x200 screen per panel (capture left, before middle, after right), labelled, cited once from `journal.md`.
- Keep `RelitShapes::light()` as the opening-slice decode light so load-time mesh reuse (`crates/stunt-render/src/scene_renderer.rs:1508`), the wheel rest key (`crates/stunt-render/src/scene_renderer.rs:2223`), `Rotors::posed` (`crates/stunt-render/src/rotors.rs:88`), and `crates/stunt-player-wasm/src/alternate.rs:99` stay unchanged.
- Follow `[I1]`–`[I8]`; no seam contract under `crates/stunt-core/src/contracts/` changes.
- Markdown starts each sentence on its own line (`docs/development.md#markdown-line-breaks`).
- Keep evidentiary tiers honest: `0x196C` has only been observed live with variable 13 constant (`CTRY.FLM` `0x002D`, `BALLOON.FLM` `0xF02D`); `LOCATION` is `[Supported Inference]` from scored pages improving, not a live DOSBox-X read.
- Commit `research/parity/expected/lavapipe.toml` alone after `mise run parity` on a clean `crates/` tree, so the maintainer can revert the pin commit independently if desired (issue #3706 Decision 1).
- Never touch `research/parity/expected/gpu.toml`.
- Keep `outcome: ""` in `work/2026-12/3706_per-tick-actor-light/README.md` until the final commit after whole-branch review passes (`check-work-frozen`).
- Run `mise run check` with no warnings before committing the finishing work.
- Stage changed paths by name; never `git add -A` or `git commit -a`.

## Design Decisions

1. **Two lights (no new `SceneFrame` field):** Compute `let world_light = ShadeLight::world(record.palette.sky);` locally in `FilmScene::frame_with`.
   No caller outside `frame_with` needs a separate `world_light` field on `SceneFrame`, because `ActorDraw::light` carries each draw's effective light and `SceneFrame::palette.sky` already carries variable 13.
2. **Scope of `world_light` vs `self.relit.light()`:**
   - `frame.actors` (`frame.rs:377`, `frame.rs:379`) and `origin_shape` (`frame.rs:483`) use `world_light`.
   - `origin_shape` is only set by `FilmScene::with_single_model` (`film.rs:535`), which attaches no `RelitShapes` streams, so `self.relight` returns `false` and rendered draws stay unchanged (`ActorDraw::light` follows `world_light` for consistency).
   - `view_facing` (`frame.rs:464`) and `placement_draw` (`shape_override.rs:216`, appended at `frame.rs:521`) stay on `self.relit.light()` because `film.rs:815` retains only `actor_shapes` streams and `scene_renderer.rs:1389-1469` draws view-facing props from load-time `self.shapes` without reading `prop.light`.
3. **Scenery out of scope (issue #3706 Decision 2):**
   - No follow-up issue is filed for scenery or view-facing props on `LOCATION`: the issue's trial reported decoding `LOCATION` scenery (view-facing props included) under eleven other lights with no scored figure moving, and a trace of `LOCATION.ALL` found shapes `1015`, `1402`, and `15959` running `OP_SHADES`.
   - This does not generalize to `RES` or community films that change the time of day; record that limit in `attribution.md`.
4. **Repin included in its own revertible commit (issue #3706 Decision 1):**
   - The project coordinator called for repinning `research/parity/expected/lavapipe.toml` in this PR as its own commit (pending maintainer confirmation).
   - Commit the `crates/` change cleanly first, run `mise run parity -- --software-only --workers 2` on that clean tree, run `mise run parity-repin -- --class lavapipe`, and commit `expected/lavapipe.toml` alone.
5. **Decode cache cost (#2171):**
   - `DECODE_CACHE_MAX` is already capped at `64` (`scene_renderer.rs:701`) and `rotors.rs`'s `CACHE_MAX` is also `64` (`rotors.rs:37`).
   - `ShadeLight::world` drops variable 13's low four bits (`>> 4`), so the light changes at most once per 16 units.
   - Constant-`var-13` films keep byte-identical frame stores and cache keys because `ShadeLight::world` stays equal to `self.relit.light()`; under `0x002D`, non-`faces_view` actors already entered `self.relight` (`[98, 32764, -18] != [99, 32766, -17]`), hitting cache for repeated poses rather than re-decoding every frame.

## Review Focus

- **Existing tests passing `PaletteControls::default()` (`sky: 0`) alongside `ShadeLight::WORLD_0X2D`:** `ShadeLight::world(0)` is `[0, 32766, 0]`, not `[99, 32766, -17]`.
  Three test sites (`frame.rs:1154`, `frame.rs:1272`, `tests/gpu/scene_renderer.rs:1524`) expect `WORLD_0X2D`-derived lights and must set `sky: 0x002D` without loosening assertions; `eye_clip.rs` and `modern_rotor.rs` must also be verified green.
- **Interpolated ticks between keyframes:** `FilmTimeline::sample(tick)` interpolates `record.palette.sky` via `lerp_variable` (`crates/stunt-core/src/flm/interpolate/mod.rs:392`).
  Task 1 asserts a midpoint tick between `0x002D` and `13835`, not just keyframe ticks.
- **Round-trip restoration when variable 13 returns:** Task 2's GPU test drives `0x002D -> 13835 -> 0x002D` on an unmoving actor and verifies the drawn palette index changes at `13835` and returns to the opening index at `0x002D`.
- **Clean `crates/` hash coupling on repin:** Any edit under `crates/` after Task 3 invalidates `research/parity/expected/lavapipe.toml`'s `crates` hash, so Task 3 runs after Tasks 1–2 pass review and any later `crates/` fix requires re-running parity and repin.
- **Provenance and overclaiming in docs:** Every figure quoted in `research/` must first be recorded and measured in `work/2026-12/3706_per-tick-actor-light/journal.md` (with linked `judge-evidence.txt` or measured trace output), and claims from `LOCATION` must not be broadened to all films.

---

### Task 1: Per-tick world light for actors in `stunt-core`

**Files:**
- Modify: `crates/stunt-core/src/scene/frame.rs` (`:88-92`, `:357-380`, `:483`, `:1154`, `:1272`, plus new unit test)
- Modify: `crates/stunt-core/src/scene/film.rs` (`:648-650`)
- Modify: `crates/stunt-core/src/scene/shapes.rs` (`:148`)

**Interfaces:**
- Consumes: `ShadeLight::world(u16) -> ShadeLight` (`crates/stunt-core/src/sod/light.rs:36`), `ShadeLight::for_actor(self, [f32; 4]) -> ShadeLight` (`crates/stunt-core/src/sod/light.rs:81`), `record.palette.sky: u16`.
- Produces: `ActorDraw::light` equals `ShadeLight::world(record.palette.sky)` for `faces_view` actors and `origin_shape`, `ShadeLight::world(record.palette.sky).for_actor(a.rotation_quat)` for other actors, and `self.relit.light()` for `view_facing` props and `placement_draw`.
  `FilmScene::relit_shapes().light()` remains the opening-slice decode light.

- [ ] **Step 1: Write the failing unit test `actors_follow_variable_13_across_ticks` in `crates/stunt-core/src/scene/frame.rs`**

Place it beside `a_rotated_actor_is_lit_by_its_own_rotation` (`frame.rs:1243`).
Build a two-keyframe `FilmTimeline`:
- Slice 0: `tick: 0`, `tick_duration: 10`, `palette: PaletteControls { sky: 0x002D, ..PaletteControls::default() }`.
- Slice 1: `tick: 10`, `tick_duration: 10`, `palette: PaletteControls { sky: 13835, ..PaletteControls::default() }`.
- Two actors on both slices:
  - `actor_id: 0`, non-`faces_view` box shape (`OP_ID`/`OP_IPG`/`OP_POLYZ`/`OP_RETURN`), `rotation_quat: pitched = [FRAC_1_SQRT_2, 0.0, 0.0, FRAC_1_SQRT_2]`.
  - `actor_id: 1`, `faces_view` shape (using the same header flag setup as `view_facing_shapes_turn_with_the_camera_heading`), `rotation_quat: [0.0, 0.0, 0.0, 1.0]`.
- Attach `RelitShapes::new(streams, ShadeLight::WORLD_0X2D)`.

Assert:
- `scene.relit_shapes().light() == ShadeLight::WORLD_0X2D`.
- At tick `0.0`: `turned_0.light == ShadeLight::world(0x002D).for_actor(pitched)` and `facing_0.light == ShadeLight::WORLD_0X2D`.
- At tick `5.0`: `let mid_sky = frame_mid.palette.sky;`, `mid_sky != 0x002D && mid_sky != 13835`, `turned_mid.light == ShadeLight::world(mid_sky).for_actor(pitched)`, and `facing_mid.light == ShadeLight::world(mid_sky)`.
- At tick `10.0`: `turned_10.light == ShadeLight::world(13835).for_actor(pitched)`, `facing_10.light == ShadeLight::world(13835)`, `turned_10.light != turned_0.light`, and `facing_10.light != ShadeLight::WORLD_0X2D`.

- [ ] **Step 2: Run the new test to verify it fails (RED)**

Run: `cargo test -p stunt-core --lib actors_follow_variable_13_across_ticks`
Expected: FAIL because `frame_with` reuses `self.relit.light()` at tick `5.0` and tick `10.0`.

- [ ] **Step 3: Implement per-tick `world_light`, update comments, and fix the two existing test palettes**

In `crates/stunt-core/src/scene/frame.rs`:
- Right before `let cull = ActorCull::new(camera);` (`:357`), add `let world_light = ShadeLight::world(record.palette.sky);`.
- Replace `self.relit.light()` with `world_light` at `:377` (`faces` actor), `:379` (`world_light.for_actor(a.rotation_quat)`), and `:483` (`origin_shape`).
- Leave `:464` (`view_facing`) and `shape_override.rs:216` (`placement_draw`) on `self.relit.light()`.
- Update `ActorDraw::light` doc comment (`frame.rs:88-92`) to state that actors use the current tick's `ShadeLight::world(record.palette.sky)` (turned by `ShadeLight::for_actor` unless view-facing), `origin_shape` uses the tick's world light, and `view_facing` props and swapped placements keep the decode light (`RelitShapes::light`).
- Update `crates/stunt-core/src/scene/film.rs:648-650` to clarify that slice 0's variable 13 sets the decode light stored in `RelitShapes` for shapes and scenery, while each frame computes each actor's light from the current tick's variable 13.
- Update `crates/stunt-core/src/scene/shapes.rs:148` (`RelitShapes::light`) to clarify it returns the opening-slice decode light that the scene's load-time shapes were decoded under, not the per-tick light.
- Set `palette: PaletteControls { sky: 0x002D, ..PaletteControls::default() }` in `view_facing_shapes_turn_with_the_camera_heading` (`frame.rs:1154`) and `a_rotated_actor_is_lit_by_its_own_rotation` (`frame.rs:1272`) without loosening assertions.

- [ ] **Step 4: Run `stunt-core` tests to verify pass (GREEN)**

Run: `cargo test -p stunt-core`
Expected: PASS with zero warnings.

- [ ] **Step 5: Commit Task 1**

```bash
git add crates/stunt-core/src/scene/frame.rs crates/stunt-core/src/scene/film.rs crates/stunt-core/src/scene/shapes.rs
git commit -m "fix(scene): compute each actor's light from the current tick's variable 13 (#3706)"
```

---

### Task 2: GPU test updates and per-tick relighting regression test in `stunt-render`

**Files:**
- Modify: `crates/stunt-render/tests/gpu/scene_renderer.rs` (`:1524`, plus new test beside `:1501`)
- Verify green (modify only if assertions fail due to `sky: 0`): `crates/stunt-render/tests/gpu/eye_clip.rs`, `crates/stunt-render/tests/gpu/modern_rotor.rs`

**Interfaces:**
- Consumes: Task 1's per-tick `ActorDraw::light`, `shaded_triangle_stream()` (`tests/gpu/scene_renderer.rs:1488`), and `timeline_with_palette` (`tests/gpu/scene_renderer.rs:88`).
- Produces: GPU regression proof that an unmoving actor re-decodes and redraws when `palette.sky` changes and returns to its original palette index when `palette.sky` returns.

- [ ] **Step 1: Confirm RED on the existing GPU test**

Run: `mise run test-gpu -- scene_renderer::a_rotated_actor_draws_in_the_colours_of_its_own_light`
Expected: FAIL because `timeline()` uses `PaletteControls::default()` (`sky: 0`) rather than `0x002D`.

- [ ] **Step 2: Add `an_actor_relights_when_variable_13_changes` and fix `a_rotated_actor_draws_in_the_colours_of_its_own_light`**

In `crates/stunt-render/tests/gpu/scene_renderer.rs`:
- At `:1524` inside `a_rotated_actor_draws_in_the_colours_of_its_own_light`, replace `timeline(vec![actor])` with `timeline_with_palette(vec![actor], PaletteControls { sky: 0x002D, ..PaletteControls::default() })`.
  Do not loosen assertions.
- Immediately after `a_rotated_actor_draws_in_the_colours_of_its_own_light`, add `an_actor_relights_when_variable_13_changes`:
  - Uses `shaded_triangle_stream()` and an unmoving, unrotated actor `actor_at(0.0, 0)` (rotation `[0.0, 0.0, 0.0, 1.0]`).
  - Three keyframes at ticks `0`, `10`, `20` (each `tick_duration: 10`) with `palette.sky` values `[0x002D, 13835, 0x002D]`, cloned from `timeline_with_palette(vec![actor], PaletteControls { sky, ..PaletteControls::default() }).slices()[0]`.
  - Decodes initial `shapes` under `world = ShadeLight::WORLD_0X2D`; attaches `RelitShapes::new(streams, world)`.
  - For each keyframe `(n, sky)`:
    - Assert `actor.light == ShadeLight::world(sky).for_actor([0.0, 0.0, 0.0, 1.0])`.
    - Compute `expected = decode(actor.light).vertices[0].palette_index`.
    - Draw the frame via `test.draw(&frame)`, collect `LAYER_FIRST_ACTOR` pixel indices, assert `drawn.len() > 50`, and assert all pixels equal `expected`.
  - Assert `seen[1] != seen[0]` and `seen[2] == seen[0]`.

- [ ] **Step 3: Run GPU tests and Rust checks**

Run: `mise run test-gpu -- scene_renderer eye_clip modern_rotor`
Run: `mise run check-rust`
Expected: Both exit `0` with zero warnings.
(If `eye_clip` or `modern_rotor` failed strictly because of `sky: 0`, update its test palette to `sky: 0x002D` without loosening assertions and re-run.)

- [ ] **Step 4: Commit Task 2**

```bash
git add crates/stunt-render/tests/gpu/scene_renderer.rs
git commit -m "test(render): verify actor relighting when film variable 13 changes (#3706)"
```

*(Include `eye_clip.rs` or `modern_rotor.rs` only if Step 3 updated them.)*

---

### Task 3: Parity verification (main vs branch), `LOCATION` tick `7712` + scenery/var-13 checks, and lavapipe repin

**Precondition:** Tasks 1 and 2 have passed review and `git status -- crates/` is clean.

**Files:**
- Modify & commit alone: `research/parity/expected/lavapipe.toml`
- Produce untracked artifacts in `build/scratch/3706/` for Task 4:
  - `judge-evidence.txt` (exact stdout and stderr of `mise run judge`)
  - `parity-summary.txt` (before/after parity output, adapter, 6-film frame-store SHA-256 comparison, tick `7712` window index and mismatched actor pixel counts, modern-look comparison, `LOCATION.FLM` variable-13 keyframes, `LOCATION.ALL` `OP_SHADES` shape trace and whether any placed scenery uses those shapes)
  - `location-7712-per-tick-light.png` (single tick `7712` screen: capture left, `main` before middle, branch after right, labelled, per `NOTICE.md` and `.agents/skills/improving-render-parity/pr-evidence.md`)

- [ ] **Step 1: Run baseline parity and stills on `origin/main` (`cb40dea`) in the clean primary checkout**

In `/home/antigravity/neilsh/stunt-reel` (confirm `HEAD` is `cb40dea` and working tree is clean):
```bash
mise run parity -- --software-only --workers 2
mise run frame -- --no-build --software-only --film location --ticks 7712 --look both
```
Copy the tick `7712` outputs from `build/scratch/frame/location/` to `$WORKTREE/build/scratch/3706/before/` **before** running the next `mise run frame`, because each run replaces `build/scratch/frame/<film>/`.
Then run:
```bash
mise run frame -- --no-build --software-only --film location --ticks 6500,7154,7300,7712,7713,8000 --look modern
```
Copy the six modern-look outputs to `$WORKTREE/build/scratch/3706/modern-before/`.
Confirm `adapter` is `"llvmpipe (LLVM 20.1.2, 256 bits)"` and `location` prints `0.9536031`.

- [ ] **Step 2: Run branch parity, judge, frame checks, and 6-film identity check in the worktree**

Confirm `git status -- crates/` is empty, then in `$WORKTREE`:
```bash
mise run parity -- --software-only --workers 2
```
Control check: `location` MUST rise from `0.9536031` to about `0.9552` (+0.0016).
If it still reads `0.9536`, stop immediately (stale binary).
Confirm `adapter` is `"llvmpipe (LLVM 20.1.2, 256 bits)"`.

Then:
- Run `mise run judge -- /home/antigravity/neilsh/stunt-reel/build/parity/report build/parity/report --track evidence` and save stdout and stderr to `build/scratch/3706/judge-evidence.txt`.
  Confirm stdout prints `winner: candidate adopts (evidence, film means)`.
  Separately verify from stderr and per-frame `report.json` scores that no scored frame fell (since `--track evidence` does not fail on individual frame falls).
- Compare the other six reference films (`ctry`, `intro`, `land`, `balloon`, `traintnl`, `bomb`) frame-by-frame between `$PRIMARY/build/parity/ours/<film>_current` and `$WORKTREE/build/parity/ours/<film>_current` (resolving exact layout via `stunt_reel.parity_layout`) and record SHA-256 digests proving byte identity.
- Run:
  ```bash
  mise run frame -- --no-build --software-only --film location --ticks 7712 --look both
  ```
  Copy tick `7712` outputs to `build/scratch/3706/after/` **before** running the next `mise run frame`.
  Then run:
  ```bash
  mise run frame -- --no-build --software-only --film location --ticks 6500,7154,7300,7712,7713,8000 --look modern
  ```
  Copy the six modern frames to `build/scratch/3706/modern-after/`.
- Verify the six modern frames are pixel-identical to `modern-before/`.
- Verify `location` tick `7712` against the capture in `$STUNT_DATA_ROOT/captures/vault-location/frames`: confirm the helicopter side window changes from palette index `224` `(8, 104, 164)` to `238` `(174, 138, 174)`, and count mismatched actor pixels before vs after (expected ~2758 -> ~604).
- Compose `build/scratch/3706/location-7712-per-tick-light.png` as one labelled 3-panel single-screen image for tick `7712`: Capture (left), Before `cb40dea` (middle), After `<branch crates commit>` (right).

- [ ] **Step 3: Independently verify `LOCATION.FLM` variable 13 and `LOCATION.ALL` `OP_SHADES` shapes**

Write a scratch script under `build/scratch/3706/check_location.py` (never committed) using the repository's tools/parsers against `$STUNT_DATA_ROOT`:
- Print `LOCATION.FLM`'s full variable-13 keyframe transitions (covering `0x002D`, `1415..1780`, `1780..6166`, `6166..7154`, and `7154` onward).
- Scan every shape in `LOCATION.ALL` for `OP_SHADES` (verifying `1015`, `1402`, `15959`) and check which of them are actors vs placed scenery in `LOCATION`.
- Record exact outputs in `build/scratch/3706/parity-summary.txt`.
- Also record a quick timing comparison of ticks `6900..=7900` if cheap, or note cost from the parity run without guessing unmeasured numbers.

- [ ] **Step 4: Repin `research/parity/expected/lavapipe.toml` alone**

Verify `git status -- crates/` is clean, then run:
```bash
mise run parity-repin -- --class lavapipe
```
Inspect `git diff research/parity/expected/lavapipe.toml`: verify `crates` equals `git rev-parse HEAD:crates`, `location` scores and losses updated, and the other six films' scores and losses are unchanged.
Stage ONLY `research/parity/expected/lavapipe.toml` and commit:
```bash
git add research/parity/expected/lavapipe.toml
git commit -m "chore(parity): repin lavapipe expected scores for per-tick actor light (#3706)"
```

---

### Task 4: Record findings in evergreen docs, `docs/modern-look-finishes.md`, and work folder

**Files:**
- Create: `work/2026-12/3706_per-tick-actor-light/journal.md`
- Create: `work/2026-12/3706_per-tick-actor-light/judge-evidence.txt`
- Create: `work/2026-12/3706_per-tick-actor-light/images/location-7712-per-tick-light.png`
- Modify: `research/playone-exe/light.md`
- Modify: `research/parity/surveys/attribution.md`
- Modify: `research/parity/drawing/render-model.md`
- Modify: `docs/modern-look-finishes.md`

**Interfaces:**
- Consumes: Tasks 1–3 commits and the verified artifacts in `build/scratch/3706/`.
- Produces: Evergreen research notes and `docs/modern-look-finishes.md` matching code and measured evidence, with provenance links to `journal.md`.

- [ ] **Step 1: Copy evidence files and write `work/2026-12/3706_per-tick-actor-light/journal.md`**

Copy `build/scratch/3706/judge-evidence.txt` to `work/2026-12/3706_per-tick-actor-light/judge-evidence.txt` and `build/scratch/3706/location-7712-per-tick-light.png` to `work/2026-12/3706_per-tick-actor-light/images/location-7712-per-tick-light.png`.
Write `journal.md` with heading `## 2026-12-27: Actors follow variable 13 per tick` containing:
- **Question**: whether actors keeping slice 0's variable 13 explains `LOCATION` tick `7712` and dusk mismatches, and whether `LOCATION` scenery responds to variable 13.
- **Method**: baseline (`cb40dea`) and branch `crates/` commit SHAs, exact commands, and adapter `"llvmpipe (LLVM 20.1.2, 256 bits)"`.
- **Result**: exact measured figures from `judge-evidence.txt` and `parity-summary.txt` (before/after `location` SSIM, IoU, index agreement, better/equal/worse counts, `actors` loss, tick `7712` window index `224 -> 238` and actor pixel mismatch counts, byte-identical SHA-256 verification for the other six films, modern-look six-tick pixel-identity check, `LOCATION.FLM` variable-13 transitions, `LOCATION.ALL` `OP_SHADES` shape list and actor-vs-scenery check).
  Link `[judge-evidence.txt](judge-evidence.txt)` and cite `![LOCATION tick 7712: capture, before, after](images/location-7712-per-tick-light.png)` once, naming the commit for each panel left to right.
- **Verdict**: `adopted` (`winner: candidate adopts (evidence, film means)`).
- **Lives in**: `research/playone-exe/light.md`, `research/parity/surveys/attribution.md`, `research/parity/drawing/render-model.md`, `docs/modern-look-finishes.md`.

Leave `README.md`'s `outcome: ""` empty until Finalization.

- [ ] **Step 2: Update the four evergreen files**

- `research/playone-exe/light.md` (§ 1.2 line 66, and keep line 10 *Evidence tier* consistent): state that the renderer decodes load-time shapes under slice 0's variable 13 (`RelitShapes::light`) and recomputes each actor's world light per tick from `record.palette.sky` (`FilmScene::frame_with`).
  Add `LOCATION` as `[Supported Inference]` evidence that `PLAYONE`'s actor light follows a changing variable 13 (from scored pages improving, quoting exact figures from `journal.md`, not a live DOSBox-X read), with inline `_Source:` pointing to `../../work/2026-12/3706_per-tick-actor-light/journal.md#2026-12-27-actors-follow-variable-13-per-tick`.
  Preserve the `[Bounded Observation]` qualifier on `0x196C` live traces (constant variable 13 on `CTRY.FLM` and `BALLOON.FLM`), `summary:`, `## Ruled out`, and `## Open questions`.
- `research/parity/surveys/attribution.md` (beside `* **Props loss is not the SHADES light**` around line 107): add a concise `[Bounded Observation]` bullet recording what our `LOCATION.ALL` `OP_SHADES` trace found (explicitly scoped to `LOCATION.ALL`, not `RES` or other films) and whether any of those shapes are placed scenery in `LOCATION`, with its limit that this says little about scenery in other time-of-day films, citing `journal.md` inline via `_Source:`.
  Only state figures measured in `journal.md` (if citing the issue #3706 eleven-light override trial, attribute it explicitly to the issue comment rather than presenting it as re-measured here).
- `research/parity/drawing/render-model.md` (line 56, Flat shading row): replace `"The world light (99, 32766, -17) from var 13 in the raw model frame for every shape"` with wording stating that scenery and load-time reuse keep slice 0's variable-13 light while actors use the current tick's variable-13 light (turned by `R · L` for non-view-facing actors, `FilmScene::frame_with`, #3706).
- `docs/modern-look-finishes.md` (line 148): correct the sentence saying `LOCATION.FLM` variable 13 is only `0x002D` or `0` and scope the zenith-glint rationale to `CTRY.FLM`, `INTRO.FLM`, and `LOCATION.FLM` before variable 13 rises; state the exact variable-13 transitions printed by `check_location.py`, keeping the edit concise.

- [ ] **Step 3: Check `site/guides/` backlinks and run doc/quality checks**

Check `site/guides/drawing.md` and `site/guides/reconstruction.md` for any claim made false or stale by these edits.
Run:
```bash
mise run verify-docs && mise run check
```
Expected: exit `0` with no warnings.

- [ ] **Step 4: Commit Task 4**

```bash
git add work/2026-12/3706_per-tick-actor-light/journal.md work/2026-12/3706_per-tick-actor-light/judge-evidence.txt work/2026-12/3706_per-tick-actor-light/images/location-7712-per-tick-light.png research/playone-exe/light.md research/parity/surveys/attribution.md research/parity/drawing/render-model.md docs/modern-look-finishes.md
git commit -m "docs(research): record per-tick actor lighting and LOCATION var-13 findings (#3706)"
```
