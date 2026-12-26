# Split `open_model.rs` Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Split `crates/stunt-core/src/world/open_model.rs` (4,283 lines at `b1e33fb`, 48 unit tests: 45 default + 3 `#[cfg(feature = "serde")]`) into a four-file module directory `crates/stunt-core/src/world/open_model/` (`mod.rs`, `island.rs`, `shape.rs`, `fit.rs`) as a pure move with no behaviour change.

**Architecture:** Replace `world/open_model.rs` with `world/open_model/mod.rs` and three submodules matching issue #3568's seams: `island.rs` (features, roads, districts, coast, `build_open_model_world`), `shape.rs` (prop types, `open_model_shape`, scatter, dressing, grounding, `OpenModelStandIns`), and `fit.rs` (`OpenModelMesh`, framed/fitted mesh emission, normals, `crease_normals`).
Keep `world/mod.rs`, sibling `open_model_*.rs` files, `open_model_gen/`, and all 33 public re-exports unchanged; move each test into the submodule whose code it exercises.

**Tech Stack:** Rust (`stunt-core`, `cargo test -p stunt-core`), Python (`pytest`, `open_model_audit.py`), `mise run check`.

**Spec:** [Issue #3568](https://github.com/neilsh/stunt-reel/issues/3568) (`open_model.rs mixes island building, prop shapes and mesh fitting`).

## Global Constraints

- Pure move within `crates/stunt-core/` with zero behaviour change.
- Do not wait for [#3348](https://github.com/neilsh/stunt-reel/issues/3348) and do not move `open_model_paint.rs`, `open_model_person.rs`, `open_model_sprites.rs`, or `open_model_gen/`.
- Confirm no open PR touches `crates/stunt-core/src/world/open_model.rs` before starting (verified clean at planning time on `b1e33fb`; re-check right before branching).
- Public paths stay identical: all 33 `pub` items re-exported from `crates/stunt-core/src/world/open_model/mod.rs`, and `pub(super) use fit::crease_normals;` preserved for `world::open_model_gen`.
- Every existing `#[expect(...)]` attribute and doc comment moves verbatim with its item; zero compiler or Clippy warnings.
- Every one of the 48 unit tests moves to the submodule it tests (12 in `island`, 17 in `shape`, 19 in `fit`, of which 3 are `#[cfg(feature = "serde")]`); default features run 45 tests and `--features serde` runs 48.
- Naming choice (`fit.rs` instead of `mesh.rs`): avoids colliding with sibling `crates/stunt-core/src/world/mesh.rs`.
- `mise run check` must pass before finishing.
- Markdown follows one sentence per line; before pushing changes to `research/` or `docs/*.md`, run the fresh-review check required by `AGENTS.md`.
- Note on `python/scripts/open_model_audit.py`: line 56 sets `GENERATOR_CODE = "crates/stunt-core/src/world/open_model"` and line 58 sets `GENERATOR_ONLY = f"{GENERATOR_CODE}_gen/"`, so every file under `crates/stunt-core/src/world/open_model/` continues to match `GENERATOR_CODE` and `OUT_OF_SCOPE` (`crates/stunt-core/`) and not `GENERATOR_ONLY`.
  No edit to `open_model_audit.py` is needed.
- Note on `python/stunt_reel/doc_anchors.py`: verified zero references to `open_model` or `world/` at `b1e33fb`; no edit needed.

## Review Focus

- **Public/internal re-export completeness:** All 33 `pub` items currently listed in `crates/stunt-core/src/world/mod.rs:55-61` plus `pub(super) crease_normals` must stay reachable at their exact prior paths (`stunt_core::world::*`, `super::open_model::*`, `super::super::open_model::OpenModelMesh`), including under `--features serde`.
- **No lost or duplicated tests:** Splitting 48 inline tests across three modules (45 default + 3 `serde`-gated) can accidentally drop or double-count a `#[test]`; Task 2 verifies the exact count (48 under `--features serde`) and names.
- **No unintended behaviour change in float/normal math:** `fitted_normal` (FMA length) vs `emitted_normal` (separate multiply-add length) and `push_framed_mesh` winding reversal `[0, 2, 1]` must move verbatim without edits.
- **Broken cross-repo file links and references:** Four Markdown docs/notes reference `open_model.rs` (including `docs/adr/0069`, which fails link checking if left stale), and `tests/test_open_model_audit.py:491` names the old path.
- **Open-model audit scoping:** Verify `crates/stunt-core/src/world/open_model/*.rs` still triggers both `source` (via `GENERATOR_CODE`) and `out_of_scope` (via `crates/stunt-core/`) in `open_model_audit.py`.

## File Structure

- Delete: `crates/stunt-core/src/world/open_model.rs`
- Create: `crates/stunt-core/src/world/open_model/mod.rs` — module doc comment, `mod fit; mod island; mod shape;`, `pub use` re-exports of all 33 public items, `pub(super) use fit::crease_normals;`, and `#[cfg(test)] pub(super) mod test_helpers` (`prop_with`, `close3`, `half_lit`, `decalled_mesh`).
- Create: `crates/stunt-core/src/world/open_model/island.rs` — island feature types, constants, road/district/coast/box builders, `drop_town_roads`, `build_open_model_world`, and 12 inline tests (`colour_kit` helper included).
- Create: `crates/stunt-core/src/world/open_model/shape.rs` — prop/scatter/lamp/night-face types and constants, `class_colour`, `open_model_shape`, `push_scatter`, `push_dressing`, `push_quad`, `push_vertex`, `push_lamp`, `push_flat_top`, `push_icosahedron`, `grounded_open_shape`, `lowest_point`, `OpenModelStandIns`, and 17 inline tests (`material_prop`, `decoded_dot`, `drawn` helpers included).
- Create: `crates/stunt-core/src/world/open_model/fit.rs` — `OpenModelMesh`, `SmoothTriangle`, `MeshJoint`, `Built`, `quarter_turn`, `bounds`, `push_fitted_mesh`, `flat_in_y`, `box_fit`, `scale_normal`, `fitted_normal`, `emitted_normal`, `impl OpenModelMesh`, `push_framed_mesh`, `face_normal`, `triangle_normal`, `TriInfo`, `crease_normals`, and 19 inline tests (`z_long`, `quad` helpers included).
- Modify: `docs/ARCHITECTURE.md:33` — point at `crates/stunt-core/src/world/open_model/mod.rs`.
- Modify: `docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md:19` — point link at `crates/stunt-core/src/world/open_model/shape.rs` (`open_model_shape`).
- Modify: `research/formats/shape-groups.md:64` — point link at `crates/stunt-core/src/world/open_model/shape.rs` (`PropClass`).
- Modify: `research/playone-exe/sod-vm-lines.md:106` — update `world/open_model.rs` to `world/open_model/shape.rs` (`LAMP_ENTRIES`).
- Modify: `tests/test_open_model_audit.py:491` — update synthetic `assembly` path to `crates/stunt-core/src/world/open_model/shape.rs`.

## Exact Item & Visibility Map

Line numbers refer to `crates/stunt-core/src/world/open_model.rs` at commit `b1e33fb`.

### `mod.rs`
- Re-exports from `island`: `Axis`, `CityGrid`, `Coast`, `District`, `IslandFeatures`, `LAND_COLOUR`, `LOT_COLOUR`, `OpenModelBox`, `RAIL_COLOUR`, `ROAD_COLOUR`, `RUNWAY_COLOUR`, `Rail`, `RoadKit`, `Runway`, `SEA_COLOUR`, `box_faces`, `build_open_model_world`, `drop_town_roads`, `grid_streets`, `strip_quad` (20 items).
- Re-exports from `shape`: `LAMP_ENTRIES`, `NIGHT_FACE_ENTRIES`, `OpenModelStandIns`, `PropClass`, `PropOpenModel`, `Scatter`, `class_colour`, `grounded_open_shape`, `is_night_face`, `open_model_shape` (10 items).
- Re-exports from `fit`: `MeshJoint`, `OpenModelMesh`, `SmoothTriangle` (3 items), plus `pub(super) use fit::crease_normals;`.
- `#[cfg(test)] pub(super) mod test_helpers`: `prop_with` (L3496), `close3` (L3514), `half_lit` (L3822), `decalled_mesh` (L4193).

### `island.rs`
- Production: `SEA_COLOUR`, `LAND_COLOUR`, `ROAD_COLOUR`, `LOT_COLOUR`, `RUNWAY_COLOUR`, `RAIL_COLOUR` (L23–33); `COAST_SEGMENTS` (L54); `IslandFeatures`..`Axis` (L82–231); `strip_quad` (L240); `grid_streets` (L259); `LOT_CLEARANCE` (L303, now private); `lot_hash` (L306); `push_district` (L320); `ROAD_DECK` (L406); `ROAD_LIFT` (L409); `Arms` (L412); `road_piece` (L416); `push_road_tile` (L434); `push_road_straight` (L481); `push_grid_roads` (L502); `box_faces` (L585); `tube_faces` (L639); `on_grid` (L703); `drop_town_roads` (L716); `build_open_model_world` (L756); `world_quad` (L1499); `push_ground_quad` (L1509); `push_coast` (L1529); `pub(super) fn push_box_shape` (L1567).
- Cross-module imports: `super::fit::{OpenModelMesh, face_normal, push_fitted_mesh}`; `super::shape::{FLAGS_TWO_SIDED, PropClass, PropOpenModel, push_quad, push_vertex}`; `super::super::mesh::{FLAGS_UNSHADED, IDENTITY_MATRIX, UP, WORLD_EXTENT, push_mesh_node}`; `super::super::{GROUND_NODE, GroundOrder, PlacementRecords, TerrainSurface, UnbakedProps, World}`.
- Tests (12) + helper `colour_kit` (L2402):
  1. `grid_streets_follow_the_block_and_offset` (L2363)
  2. `a_two_by_two_grid_lays_bends_junctions_a_crossroad_and_straights` (L2418)
  3. `a_turned_grid_turns_every_piece_with_it` (L2449)
  4. `a_free_road_piece_runs_along_its_segment` (L2497)
  5. `a_road_piece_turns_its_open_edges_onto_the_arms` (L2516)
  6. `a_free_road_lays_a_straight_along_each_long_enough_segment` (L2530)
  7. `strip_quad_is_centred_and_winds_up` (L2552)
  8. `box_faces_leave_out_the_open_axis` (L2570)
  9. `build_open_model_world_has_a_base_and_ground` (L2613)
  10. `a_road_drops_its_segments_on_a_town_grid_and_keeps_the_rest` (L2673)
  11. `a_lot_is_drawn_across_its_strip` (L2719)
  12. `a_district_fills_its_lots_and_leaves_a_clear_point_s_lot_empty` (L3368)

### `shape.rs`
- Production: `NIGHT_FACE_ENTRIES` (L39); `LAMP_ENTRIES` (L43); `is_night_face` (L47); `pub(super) const FLAGS_TWO_SIDED` (L52); `ICOSAHEDRON_FACES` (L56); `PropClass` (L908); `class_colour` (L931); `PropOpenModel` (L952); `Scatter` (L988); `open_model_shape` (L1095); `SCATTER_MIN_NORMAL_Y`..`SCATTER_SINK` (L1200–1206); `ScatterRng` (L1209); `push_scatter` (L1239); `triangle_area` (L1389); `DRESS_WIDTH` (L1397); `DRESS_DEPTH` (L1400); `push_dressing` (L1414); `pub(super) fn push_quad` (L1581); `pub(super) fn push_vertex` (L1598); `pub(super) fn push_lamp` (L1622); `MAX_GROUND_GAP`..`GROUNDING_TOLERANCE` (L1631–1635); `grounded_open_shape` (L1644); `lowest_point` (L1675); `OpenModelStandIns` (L1696) + `impl ShapeStandIns for OpenModelStandIns` (L1706); `push_flat_top` (L2122); `push_icosahedron` (L2145).
- Cross-module imports: `super::fit::{OpenModelMesh, bounds, push_fitted_mesh, push_framed_mesh, triangle_normal}`; `super::island::{Axis, OpenModelBox, push_box_shape}`; `super::super::mesh::{IDENTITY_MATRIX, UP}`; `super::super::open_hill::OpenHill`; `super::super::open_model_gen::generator_mesh`; `super::super::open_model_sprites::open_model_sprite_extent` (and update the inline call at L1096 to `super::super::open_model_sprites::open_model_sprite_shape(p.id)`, or import it and drop the qualifier); `super::super::stand_in::{HillModel, ShapeStandIns}`.
- Tests (17) + helpers `material_prop` (L3802), `decoded_dot` (L3992), `drawn` (L4230):
  1. `a_crisp_material_marks_its_face_for_no_outline` (L2754)
  2. `jointed_meshes_turn_their_rotors_on_word_0x14` (L2793)
  3. `corner_colours_and_normals_follow_their_corners` (L2854)
  4. `a_dressing_stands_on_the_open_face_in_a_modern_look_node` (L2893)
  5. `a_dressing_keeps_its_normals_square_to_its_faces` (L2952)
  6. `a_scatter_stands_on_the_flanks_in_a_modern_look_node` (L3000)
  7. `a_half_turned_dressing_stands_on_the_opposite_face` (L3116)
  8. `corner_normals_need_no_corner_colours` (L3203)
  9. `open_model_shape_geometry_follows_the_flags` (L3302)
  10. `class_colours_are_distinct` (L3343)
  11. `a_flat_lamp_stays_off_the_ground_plane` (L3697)
  12. `every_placing_path_keeps_each_triangles_material` (L3839)
  13. `a_night_face_keeps_no_true_colour` (L3940)
  14. `a_lamp_draws_as_an_op_dot_does` (L4024)
  15. `night_face_indices_are_213_and_214` (L4135)
  16. `the_lowest_point_turns_each_vertex_by_its_pose` (L4145)
  17. `a_meshs_decals_draw_in_the_decal_pass` (L4241)

### `fit.rs`
- Production: `OpenModelMesh` (L1006); `SmoothTriangle` (L1058); `MeshJoint` (L1071); `pub(super) struct Built` (L1085, fields `pub(super) turns`, `pub(super) decals`); `quarter_turn` (L1763); `pub(super) fn bounds` (L1768); `pub(super) fn push_fitted_mesh` (L1784); `flat_in_y` (L1796); `box_fit` (L1813); `scale_normal` (L1843); `fitted_normal` (L1857); `emitted_normal` (L1866); `impl OpenModelMesh` (L1873–1975); `pub(super) fn push_framed_mesh` (L1983); `pub(super) fn face_normal` (L2200); `pub(super) fn triangle_normal` (L2205); `TriInfo` (L2222); `pub(super) fn crease_normals` (L2242).
- Cross-module imports: `super::shape::{PropOpenModel, is_night_face, push_lamp, push_vertex}`; `super::super::mesh::UP`; `super::super::open_model_paint::{Paint, shade_8_8}`.
- Test-only imports inside `fit::tests`: `use super::super::shape::{PropClass, open_model_shape};` (seven tests call `open_model_shape`, and `a_flat_mesh_keeps_its_lamps_height_in_metres` uses `PropClass::Building`).
- Tests (19: 16 default + 3 `#[cfg(feature = "serde")]`) + helpers `z_long` (L3153), `quad` (L3231):
  1. `fit_turns_matches_the_turns_fitted_applies` (L3163)
  2. `a_kept_orientation_mesh_is_not_turned_in_a_square_box` (L3176)
  3. `a_kept_orientation_mesh_is_not_turned_in_a_crosswise_box` (L3185)
  4. `crease_normals_keep_a_cube_hard` (L3237)
  5. `crease_normals_round_a_cylinder` (L3278)
  6. `fitted_moves_a_lamp_with_the_box` (L3407)
  7. `a_flat_mesh_keeps_its_lamps_height_in_metres` (L3427)
  8. `a_flat_mesh_keeps_its_decals_height_in_metres` (L3469)
  9. `exact_bounds_keeps_its_local_shape_at_the_box_floor_centre` (L3521)
  10. `exact_bounds_odd_yaw_swaps_horizontal_extents` (L3558)
  11. `normalisers_handle_collapsed_y_and_small_positive_scales` (L3579)
  12. `normal_rounding_stays_with_its_caller` (L3610)
  13. `a_flat_prop_stretches_tilted_normals_the_same_through_both_paths` (L3641)
  14. `flat_meshes_keep_finite_corner_normals` (L3674)
  15. `jointed_meshes_place_rigidly_and_at_uniform_scale` (L3728)
  16. `materials_roundtrip_and_default_to_none` (L3876, `#[cfg(feature = "serde")]`)
  17. `lamps_roundtrip_and_default_to_none` (L3900, `#[cfg(feature = "serde")]`)
  18. `exact_bounds_roundtrips_and_defaults_to_false` (L3919, `#[cfg(feature = "serde")]`)
  19. `fitted_keeps_a_meshs_decals` (L4277)

---

### Task 1: Check for concurrent PRs and create the branch

**Files:**
- None modified.

- [ ] **Step 1: Verify no open PR touches `open_model.rs`**

Run: `gh pr list --state open --limit 50 --json number,title,files --jq '.[] | select(.files[].path | test("world/open_model\\.rs$")) | {number, title}'`
Expected: empty output.
If any PR touches `open_model.rs`, stop and comment/release claim per issue #3568 ("Do this while no open PR is changing the file").

- [ ] **Step 2: Record the baseline `open_model` test count and create a feature branch**

Run: `cargo test -p stunt-core --lib world::open_model:: -- --list && cargo test -p stunt-core --lib --features serde world::open_model:: -- --list`
Expected: 45 tests listed with default features, 48 tests listed with `--features serde`.

Run: `git checkout -b refactor/3568-split-open-model`
Expected: switched to new branch `refactor/3568-split-open-model`.

---

### Task 2: Split `open_model.rs` into `open_model/{mod,island,shape,fit}.rs`

**Files:**
- Delete: `crates/stunt-core/src/world/open_model.rs`
- Create: `crates/stunt-core/src/world/open_model/mod.rs`
- Create: `crates/stunt-core/src/world/open_model/island.rs`
- Create: `crates/stunt-core/src/world/open_model/shape.rs`
- Create: `crates/stunt-core/src/world/open_model/fit.rs`

**Interfaces:**
- Consumes: `crates/stunt-core/src/world/open_model.rs` at `b1e33fb`.
- Produces: Identical module API from `crates/stunt-core/src/world/open_model/mod.rs` (all 33 `pub` items plus `pub(super) use fit::crease_normals;`) so `world/mod.rs`, `open_hill.rs`, `open_model_person.rs`, `open_model_gen/`, and downstream crates need zero edits.

- [ ] **Step 1: Create `island.rs`, `shape.rs`, `fit.rs`, and `mod.rs` following the Exact Item & Visibility Map**

Move each production item, `#[expect(...)]`, doc comment, helper, and test verbatim from `open_model.rs` into its target file, adjusting only module-depth paths (`super::` → `super::super::` for sibling `world/` modules and the inline call at L1096, plus each submodule's `use` blocks).
Keep `#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]` on every type that has it today and `#[cfg(feature = "serde")]` on the three round-trip tests in `fit.rs`.
Add only the minimal `pub(super)` markers listed in the Exact Item & Visibility Map (and narrow `LOT_CLEARANCE` to private inside `island.rs`).
Keep only the imports each submodule actually uses so Clippy reports zero unused imports.
Put `prop_with`, `close3`, `half_lit`, and `decalled_mesh` inside `#[cfg(test)] pub(super) mod test_helpers` in `mod.rs` (imported via `use super::super::test_helpers::*;` inside `shape::tests` and `fit::tests`).
Remove `crates/stunt-core/src/world/open_model.rs` with `git rm` (or `rm`).

- [ ] **Step 2: Verify compilation and tests under default and `serde` features, and workspace build**

Run: `cargo test -p stunt-core --lib world::open_model:: && cargo test -p stunt-core --lib --features serde world::open_model:: && cargo check -p stunt-core --all-features && cargo check --workspace`
Expected: PASS, 45 tests with default features and 48 tests with `--features serde` (`island::tests` 12 + `shape::tests` 17 + `fit::tests` 19), 0 warnings.

- [ ] **Step 3: Verify exact public-export and test-name parity against `origin/main`**

Run a one-shot script comparing `cargo test -p stunt-core --lib --features serde world::open_model:: -- --list` bare test names against `git show origin/main:crates/stunt-core/src/world/open_model.rs` (all 48 names match 1-to-1) and confirming `world/mod.rs` is untouched (`git diff --stat crates/stunt-core/src/world/mod.rs` is empty).
Expected: empty diff on test-name set (48 == 48) and empty diff on `world/mod.rs`.

- [ ] **Step 4: Commit the pure move**

Run:
```bash
git add crates/stunt-core/src/world/open_model.rs crates/stunt-core/src/world/open_model/
git commit -m "refactor(core): split open_model.rs into island, shape and fit modules (#3568)"
```
Expected: commit succeeds (or wait to run `mise run check` after Task 3 before pushing).

---

### Task 3: Update documentation links and audit test path

**Files:**
- Modify: `docs/ARCHITECTURE.md:33`
- Modify: `docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md:19`
- Modify: `research/formats/shape-groups.md:64`
- Modify: `research/playone-exe/sod-vm-lines.md:106`
- Modify: `tests/test_open_model_audit.py:491`

**Interfaces:**
- Consumes: Final paths created in Task 2 (`crates/stunt-core/src/world/open_model/{mod,shape}.rs`).
- Produces: Zero stale `open_model.rs` links or path strings outside frozen `work/` records.

- [ ] **Step 1: Update the five `open_model.rs` references**

- `docs/ARCHITECTURE.md:33`: replace `crates/stunt-core/src/world/open_model.rs` and its relative link target with `crates/stunt-core/src/world/open_model/mod.rs`.
- `docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md:19`: update only the link target/label `open_model.rs` -> `open_model/shape.rs` (`../../crates/stunt-core/src/world/open_model/shape.rs`) where it cites `open_model_shape` (link fix only; preserve ADR prose).
- `research/formats/shape-groups.md:64`: update `open_model.rs` -> `open_model/shape.rs` (`../../crates/stunt-core/src/world/open_model/shape.rs`) where it cites `PropClass`.
- `research/playone-exe/sod-vm-lines.md:106`: update `world/open_model.rs` -> `world/open_model/shape.rs` where it cites `LAMP_ENTRIES`.
- `tests/test_open_model_audit.py:491`: change `assembly = "crates/stunt-core/src/world/open_model.rs"` to `assembly = "crates/stunt-core/src/world/open_model/shape.rs"`.

- [ ] **Step 2: Confirm no stray `open_model.rs` references remain outside `work/`**

Run: `git grep -n 'open_model\.rs' -- ':!work/**'`
Expected: exit code 1 (no matches).

- [ ] **Step 3: Run scoped audit test and Rust check**

Run: `mise run test-py -- tests/test_open_model_audit.py && mise run check-rust`
Expected: PASS with zero warnings.

- [ ] **Step 4: Commit the link and test updates**

Run:
```bash
git add docs/ARCHITECTURE.md docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md research/formats/shape-groups.md research/playone-exe/sod-vm-lines.md tests/test_open_model_audit.py
git commit -m "docs: repoint open_model.rs references to open_model modules (#3568)"
```

---

### Task 4: Full gate, fresh review, and PR

**Files:**
- None modified unless a check flags something.

- [ ] **Step 1: Run `mise run check`**

Run: `mise run check`
Expected: PASS with no warnings.

- [ ] **Step 2: Run the fresh-reviewer pass required by `AGENTS.md` § Committing rule 5**

Because Task 3 edits `research/` and `docs/ARCHITECTURE.md`, dispatch a fresh reviewer subagent on `git diff origin/main...HEAD` to verify:
- all moved items, visibility markers, and `#[expect]`/`cfg` attributes are faithful;
- every link/path updated in `docs/` and `research/` points to the exact file defining the cited symbol (`open_model_shape`, `PropClass`, `LAMP_ENTRIES`);
- any `site/guides/` guide naming `open_model` (`rg -l 'open_model' site/guides/`) is unaffected.

- [ ] **Step 3: Push and open the PR**

Push `refactor/3568-split-open-model` and open a PR closing `#3568` (never arm auto-merge per `AGENTS.md` § Committing rule 6, since it touches `crates/` and `tests/`).
Update `work/2026-12/3568_split-open-model/README.md` with `outcome` only in the finishing PR.
