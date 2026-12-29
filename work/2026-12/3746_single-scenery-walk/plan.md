# Single-Pass Scenery Walk and Unchanged-Frame Reuse Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Walk the static world's scenery tree once per frame using a flat pre-order `WalkPlan` and hoisted frustum classification, reuse the last frame's world walk, cuts, instanced batches, and GPU stream when nothing affecting the world changed, verify unchanged draw order and stills, and record before/after timings for moving and unchanged frames.

**Architecture:** Keep `GpuModel::nodes` and the `WindowBytes` wire format unchanged so `WorldPlacements`, tests, and actor shapes are unaffected.
Add an optional `walk_plan: Option<WalkPlan>` on `GpuModel` (built only for the static world, in `GpuModel::plan_outlined` and `WindowDecode::step`) containing a flat forward-DFS pre-order array of compact 40-byte `WalkNode`s (no `Vec<NodeId>` heap chasing, no `String` compare for `GROUND_NODE`, `Always` nodes skip gate storage), and walk it once to emit `ground` and `decals` in forward pre-order and `base` in reverse of forward post-order (provably identical to backward pre-order).
Store a single-entry `CachedWorldStream` on `StreamedWorld` keyed by every bit-exact input to the world walk, `place_sprites` cut, instancing partition/caster cull, and `EyeClip`, skipping `collect_world_meshes`, `take_ground`, `placements.split`, `instanced.partition`, `overtake`, `stream.restage`, and `buffers.write` whenever the key matches.

**Tech Stack:** Rust (`stunt-render`, `stunt-core`), `wgpu` GPU tests, `mise run icount` / `mise run ab` / `STUNT_NOOP` scratch timers.

**Issue:** [#3746](https://github.com/neilsh/stunt-reel/issues/3746) (at `origin/main` `a9eb5af`).

**Baseline Evidence:** [`research/render-perf/modern-cpu-frame.md`](../../../research/render-perf/modern-cpu-frame.md) and [`work/2026-12/3739_modern-cpu-frame-prep/native-rounds.csv`](../3739_modern-cpu-frame-prep/native-rounds.csv) (recomputed medians for Standard quality; forward shares are `fwd / (back + fwd)` over the two separate pass medians):
- `police_std`: backward `2.601 ms`, forward `1.782 ms` (40.7% of `back + fwd`; 21,789 visited, 419 frustum-rejected, 8,255 LOD-rejected, 0 other-rejected).
- `loc1300_std`: backward `7.577 ms`, forward `5.103 ms` (40.2% of `back + fwd`; 53,059 visited, 445 frustum-rejected, 16,433 LOD-rejected, 0 other-rejected).
- `loc2350_std`: backward `4.024 ms`, forward `3.258 ms` (44.7% of `back + fwd`; 27,846 visited, 606 frustum-rejected, 9,374 LOD-rejected, 0 other-rejected).
- `sz5500_std`: backward `4.131 ms`, forward `3.081 ms` (42.7% of `back + fwd`; 28,003 visited, 305 frustum-rejected, 8,652 LOD-rejected, 0 other-rejected).
- `sz6180_std`: backward `0.480 ms`, forward `0.252 ms` (34.4% of `back + fwd`; 3,492 visited, 361 frustum-rejected, 1,000 LOD-rejected, 0 other-rejected).
- `sz400_std`: backward `5.474 ms`, forward `3.809 ms` (41.0% of `back + fwd`; 42,599 visited, 695 frustum-rejected, 16,660 LOD-rejected, 0 other-rejected).
- Unchanged frame (`STUNT_HOLD`, one tick drawn 30 times): `5.9–26.9 ms` of `prepare` with 0 bytes written across five of the six spans (`SZ3 6180` was not held).

## Global Constraints

- Draw order must not change: `ground` and `decals` remain in forward DFS pre-order, and `base` remains in backward DFS pre-order (last sibling first).
- Zero change to rendered pixels or frame store hashes (`mise run icount` checks all four store hashes match the baseline).
- Keep `[I1]`–`[I8]` intact; no seam contract under `crates/stunt-core/src/contracts/` changes.
- Keep `GpuNode`, `GpuModel::nodes`, and the `WindowBytes` wire format (`crates/stunt-render/src/window_wire.rs`) unchanged.
- Never commit proprietary assets, executables, or scratch probe patches; remove any temporary timing patch before committing code.
- Markdown starts each sentence on its own line (`docs/development.md#markdown-line-breaks`).
- Keep `outcome: ""` in `work/2026-12/3746_single-scenery-walk/README.md` until the finishing commit passes review (`check-work-frozen`).
- Run `mise run check` with no warnings before committing; stage changed paths by name, never `git add -A` or `git commit -a`.

## Design Decisions

1. **Single PR, three tasks:** The changes are tightly scoped to `crates/stunt-render/src/mesh.rs`, `crates/stunt-render/src/window_wire.rs`, `crates/stunt-render/src/world_instances.rs`, and `crates/stunt-render/src/scene_renderer.rs` (plus tests and `research/render-perf/modern-cpu-frame.md`).
   No multi-PR split is warranted.
2. **Flat pre-order `WalkPlan` built only for the static world:** Only `GpuModel::plan_outlined` (`crates/stunt-render/src/mesh.rs:589`) and `WindowDecode::step` (`crates/stunt-render/src/window_wire.rs:145`) construct the static world, and `SceneRenderer::prepare_view` (`crates/stunt-render/src/scene_renderer.rs:1356`) is the sole caller of `collect_world_meshes`.
   Actor shapes keep `walk_plan: None` and pay zero extra memory or upload time.
   If a test calls `collect_world_meshes` on a `GpuModel` with `walk_plan: None`, it falls back to `VisibleWalk::collect_world`.
3. **Backward pre-order via reverse of forward post-order:** For any node `u` with children `c_1, ..., c_k`, `reverse(forward_post(u)) == [u] + reverse(forward_post(c_k)) + ... + reverse(forward_post(c_1)) == backward_pre(u)`.
   Because culling prunes `u` and its entire subtree in both passes, the identity holds under arbitrary frustum and visibility pruning.
   In the flat forward-DFS array (`skip` = index right after the node's subtree), maintain `exit_stack: Vec<(u32, (NodeId, GpuMeshSlice))>` for non-leaf `base` mesh nodes, pop entries with `i >= end` into `base`, push leaf `base` nodes (`skip == i + 1`) directly to `base`, drain `exit_stack` at loop end, and call `base.reverse()`.
   Note: `ground` (`is_ground`) takes precedence over `is_decal`, matching `VisibleWalk::split` (`crates/stunt-render/src/mesh.rs:1235-1244`).
4. **Compact `WalkNode` layout (no heap chasing, no `String` compare, `Always` fast-path):**
   - `WalkNode` stores `skip: u32`, `mesh: u32` (`NO_MESH = u32::MAX`), `gate: u32` (`NO_GATE = u32::MAX` for `VisibilityCondition::Always`), `bounds: [f32; 6]` (min xyz, max xyz), and `flags: u8` (`kind: 2`, `discs: 1`, `has_bounds: 1`).
   - Cold data lives in parallel vectors on `WalkPlan`: `meshes: Vec<(NodeId, GpuMeshSlice)>` (only mesh nodes) and `gates: Vec<VisibilityCondition>` (only non-`Always` nodes).
   - Size per `WalkNode` is 40 bytes (vs `GpuNode`'s ~136 bytes on x86_64 plus separate `String` and `Vec<NodeId>` heap allocations), scanning sequentially with `i += 1` when entered and `i = node.skip` when culled.
   - DAG/shared-child unrolling during `WalkPlan::build` matches `VisibleWalk::walk` (which has no cycle guard).
5. **Hoisted `Frustum` with hierarchical `Inside` short-circuit:** Compute the six clip planes `[w + x, w - x, w + y, w - y, z, w - z]` once per walk in `Frustum::from_view_proj(view_proj)` rather than per node (`crates/stunt-render/src/mesh.rs:265-272`).
   `Frustum::classify(bounds)` tests the exact same positive corner as `frustum_keeps` for `Outside`, and the opposite corner for `Inside`.
   During `WalkPlan::build`, pass `nearest_bounded_ancestor: Option<NodeBounds>` down the traversal and check containment using explicit `>=` / `<=` comparisons (never `!(<)` / `!(>)`, so `NaN` sets `inside_safe = false`) whenever both `child.bounds` and `nearest_bounded_ancestor` are `Some`.
   This catches `Some(grandparent) -> None(parent) -> Some(child)` as well as adjacent pairs, and by transitivity guarantees every bounded descendant sits inside every bounded ancestor when `inside_safe` is true.
   When `plan.inside_safe` is true and `classify` returns `Inside`, set `inside_until = node.skip` to skip frustum checks for the entire subtree.
   When `classify` returns `Outside` and `squeezes_discs(node.discs, disc_depth_scale)` is true, keep the node and leave `inside_until` unchanged so plain children are still tested and culled by their own boxes.
6. **Two-stage unchanged-frame world cache on `StreamedWorld`:**
   - `WorldWalkKey` holds bit-exact inputs to `collect_world_meshes`: `world_gen: u64`, `eye: [u32; 3]`, `lod_eye: [u32; 3]`, `lod_target: [u32; 3]`, `lens: u16`, `view_proj: [u32; 16]`, `disc_depth_scale: u32`, `modern: bool`.
   - `WorldStreamKey` adds every input to `take_ground`, `place_sprites`, `instanced.partition`/`cull_casters`, and `EyeClip`: `hidden: Option<usize>`, `eye_clip: Option<EyeClipKey>`, `sun_clips: Option<[[u32; 16]; SUN_CASCADES]>`, `outline_cut: Option<OutlineCutKey>`, and `placed_after: Vec<Vec<u32>>`.
   - `OutlineCut`'s fields (`eye`, `reach`) are private in `crates/stunt-render/src/world_instances.rs:57-61`, so add a `pub(crate) fn key(&self) -> ([u32; 3], u32)` accessor (or `OutlineCutKey` helper) there.
   - Stage 1 (at line 1349, before `collect_world_meshes`): compute `walk_key`, `eye_clip`, `sun_clips`, `outline_cut`, and `need_drawn = (candidates && self.labels.is_some()) || hidden.is_some()`.
     If `frame.world` and `cached_stream` matches the prefix key and `(!need_drawn || cached.drawn.is_some())`, skip the walk, `placements.drawn`, and `take_ground`, push a placeholder `Target::World` draw, restore **both** `self.stand_in_at = cached.stand_in_at` and `hidden_shown = cached.hidden_shown` (so line 1397 keeps drawing a placement override's stand-in `view_facing` prop), and reuse `cached.drawn` for labels (`scene_renderer.rs:1702-1719`).
   - Stage 2 (after sorting `placed`): compare `placed.iter().map(|s| s.after)` against `cached.key.placed_after` with zero allocation.
     If it matches, copy the cached post-stream `world.{ground, base, decals}` into `self.prepared[at]`, take `step.props.target` from the current frame's `self.prepared[at].target` (its fresh `uniform` handle, never cached), run the actor/painted-actor step placement loop using `cached.step_props[i]` for each step's `props.{base, decals}`, and skip `placements.split`, `instanced.partition`/`cull_casters`/`upload_instances`, `overtake`, `stream.restage`, and `buffers.write`.
     If `placed_after` differs (rare: identical camera/world while a sprite's `after` list changed), run the single-pass walk, apply `take_ground` if `hidden_shown`, write `ground`, `base`, and `decals` directly into `self.prepared[at]` (so even when `placed.is_empty() && hidden.is_none()` and `place_sprites` returns early at line 1954, the world draw is populated), pass `world_slices` to `place_sprites`, run `stream_world`, and refresh `cached_stream` (keeping `cached.drawn` if already computed for this `walk_key`).
7. **Invalidation, `cut == None` guard, and `frame.world == false`:** Increment `world_gen` and clear `cached_stream` on `swap_world`.
   Clear `cached_stream` on `set_override`, on `restage` error (`Err(SliceOutsideSource)`), and whenever `!frame.world` (letting `stream_world` still clear `instanced` and empty the stream buffers).
   Skip populating `cached_stream` if `place_sprites` took the `cut == None` fallback (`self.steps.len() != placed.len()`), because caching `step_props = []` alongside a non-empty `placed_after` would silently drop all placed sprites on frame 2.
   In `a_cut_stream_is_written_whole_each_frame` (`crates/stunt-render/tests/gpu/scene_renderer.rs:2103`), shift the camera slightly on frame 2 so it still exercises the `!fits` path, and assert an identical third frame hits the cache with 0 extra bytes streamed/written.
8. **Scope boundary:** Do not cache `actors`, `view_facing`, or `sprites` in this issue — #3746 specifically targets the scenery walk and world stream reuse on unchanged frames.
   `GateView::holds` stays bit-exact; moving-frame `LodBranch` pair/depth caching is a documented contingency in Task 3 if single-pass + flat `WalkPlan` + `Frustum::classify` does not halve the moving-frame walk on #3739's spans.

## Review Focus

- **Malformed/synthetic `GpuNode` trees where a parent or grandparent `bounds` does not contain a descendant's (including `Some(grandparent) -> None(parent) -> Some(child)` or `NaN` bounds/matrix):** `WalkPlan::build` checks containment against `nearest_bounded_ancestor` with explicit `>=` / `<=`, disabling `inside_until` when violated — tested in Task 1.
- **`GROUND_NODE` with `is_decal == true` or non-empty children:** `kind` prioritizes `Ground` over `Decal` and still pushes/walks children, matching `VisibleWalk::split` — tested in Task 1.
- **Plain child inside a `discs: true` root under zoomed lens (`disc_depth_scale != 1.0`):** `Outside` + `squeezes_discs` keeps the root without setting `inside_until`, so the plain child is still culled by its own box — tested in Task 1.
- **Unchanged frame under an active placement override, or where a sprite's `after` list changes (including non-empty -> empty), or `place_sprites` hits `cut == None`, or `enable_labels` is enabled between frames:** Stage 1 restores `hidden_shown` and checks `need_drawn`, Stage 2 populates `world.{ground, base, decals}` on miss even when `placed` is empty, and `place_sprites` `cut == None` skips caching — all tested in Task 2.
- **`frame.world` toggled `true -> false -> true`, `set_override`, or `swap_world` between identical camera frames:** `cached_stream` is cleared and `instanced` is cleared on `!frame.world`, preventing stale world draws or stale `stand_in_at` / `hidden_shown` — tested in Task 2.

---

## File Structure

- Modify: `crates/stunt-render/src/mesh.rs` — add `Frustum`, `FrustumHit`, `WalkNode`, `WalkPlan`, `GpuModel::walk_plan`, single-pass `WalkPlan::collect_world`, wire into `GpuModel::plan_outlined`, `GpuModel::upload`, `GpuModel::collect_world_meshes`, and `boxed_model` (`mesh.rs:2133-2134`), and add equivalence + edge-case tests.
- Modify: `crates/stunt-render/src/window_wire.rs` — build `walk_plan: Some(WalkPlan::build(&nodes, &root_nodes))` in `WindowDecode::step` (no change to serialized `WindowBytes`), and add a decode test asserting `walk_plan.is_some()`.
- Modify: `crates/stunt-render/src/world_instances.rs` — expose `OutlineCut::key(&self) -> ([u32; 3], u32)` for bit-exact cache keying.
- Modify: `crates/stunt-render/src/scene_renderer.rs` — add `world_gen`, `WorldWalkKey`, `WorldStreamKey`, `EyeClipKey`, `OutlineCutKey`, and `CachedWorldStream` on `StreamedWorld`; wire the two-stage cache check into `prepare_view`, `place_sprites`, and `stream_world`; clear on `swap_world`, `set_override`, `!frame.world`, and `restage` error.
- Modify: `crates/stunt-render/tests/gpu/scene_renderer.rs` — update `a_cut_stream_is_written_whole_each_frame` so its second draw still exercises the `!fits` path, and add GPU tests verifying unchanged-frame cache reuse, pixel equivalence, placement override stand-in persistence, and every invalidation trigger.
- Modify (Task 3, after measurement): `research/render-perf/modern-cpu-frame.md`, `work/2026-12/3746_single-scenery-walk/journal.md`, and `work/2026-12/3746_single-scenery-walk/README.md`.

---

### Task 1: Flat pre-order `WalkPlan`, hoisted `Frustum`, and single-pass world walk

**Files:**
- Modify: `crates/stunt-render/src/mesh.rs:265-310`, `crates/stunt-render/src/mesh.rs:394-608`, `crates/stunt-render/src/mesh.rs:790-812`, `crates/stunt-render/src/mesh.rs:1213-1323`, `crates/stunt-render/src/mesh.rs:2133-2145`
- Modify: `crates/stunt-render/src/window_wire.rs:166-180`
- Test: `crates/stunt-render/src/mesh.rs` (`mod tests`), `crates/stunt-render/src/window_wire.rs` (`mod tests`)

**Interfaces:**
- Produces:
  - `pub(crate) struct Frustum { planes: [glam::Vec4; 6] }` with `pub(crate) fn from_view_proj(view_proj: Mat4) -> Self` and `pub(crate) fn classify(&self, bounds: NodeBounds) -> FrustumHit` (`Outside`, `Intersecting`, `Inside`).
  - `pub(crate) struct WalkPlan` with `pub(crate) fn build(nodes: &[GpuNode], roots: &[NodeId]) -> Self`, `pub(crate) fn collect_world(&self, eye: Vec3, view: Option<&CameraTransform>, view_proj: Mat4, disc_depth_scale: f32, modern: bool) -> WorldSlices`, and `pub(crate) fn bytes(&self) -> usize`.
  - Field `pub(crate) walk_plan: Option<WalkPlan>` on `GpuModel` (populated in `GpuModel::plan_outlined` and `WindowDecode::step`; `None` in `GpuModel::upload` and `boxed_model`).

- [ ] **Step 1: Write failing unit tests in `crates/stunt-render/src/mesh.rs` and `crates/stunt-render/src/window_wire.rs`**

Add tests covering:
- `walk_plan_matches_two_pass_split_across_mixed_trees`: compares `WalkPlan::collect_world` against `VisibleWalk::collect_world` for deep nested trees with `Base`, `Decal`, and `GROUND_NODE` nodes (including a `GROUND_NODE` with `is_decal: true` and children), multiple roots, leaf vs internal `base` nodes, `LodBranch` near/far, `ScaleReach`, `BeyondDepth`, `FacesEye`, and `ModernLook` (`modern = false` and `true`).
  Asserts exact equality of `ground`, `tagged.base`, and `tagged.decals`.
- `frustum_classify_matches_frustum_keeps_and_handles_inside_and_nan`: asserts `frustum.classify(b) != FrustumHit::Outside` equals `frustum_keeps(vp, b)` for inside, straddling, outside, zero-extent, NaN `bounds`, and NaN `view_proj`, and asserts `Inside` for a small box strictly inside the frustum and `Intersecting` for a straddling box.
- `walk_plan_keeps_plain_child_cull_under_disc_root`: asserts that under `disc_depth_scale = 2.0`, a `discs: true` root whose box is `Outside` is kept without setting `inside_until`, so its plain child whose box is `Outside` is still culled.
- `walk_plan_disables_inside_shortcut_when_ancestor_box_misses_child`: tests both adjacent (`Some(parent) -> Some(child outside)`) and skipped-level (`Some(grandparent) -> None(parent) -> Some(child outside grandparent)`) malformed trees where the ancestor's `bounds` is strictly `Inside` while the child's is `Outside`; asserts `WalkPlan::collect_world` still culls the child (matching `VisibleWalk::collect_world`).
- In `window_wire.rs`: assert `WindowDecode::step` returns a `PlannedWorld` with `model.walk_plan.is_some()` and matching `collect_world` output to the pre-wire model.

- [ ] **Step 2: Run the new tests to verify they fail**

Run: `mise exec -- cargo test -p stunt-render walk_plan frustum_classify`
Expected: FAIL with missing `WalkPlan` / `Frustum` / `walk_plan`.

- [ ] **Step 3: Implement `Frustum`, `FrustumHit`, `WalkNode`, and `WalkPlan` in `crates/stunt-render/src/mesh.rs`**

- Extract `Frustum::from_view_proj` from `frustum_keeps` (`mesh.rs:265-272`); keep `frustum_keeps` delegating to `Frustum` with zero behavior change.
- Define `WalkNode` (40 bytes: `skip: u32`, `mesh: u32`, `gate: u32`, `bounds: [f32; 6]`, `flags: u8`) with `NO_MESH = u32::MAX`, `NO_GATE = u32::MAX`, kind bits (`None = 0`, `Base = 1`, `Decal = 2`, `Ground = 3`), `discs` bit, and `has_bounds` bit.
- Implement `WalkPlan::build(nodes, roots)`:
  - Flatten `roots` and each node's `children` in forward DFS pre-order, recording each node's `skip` index (index past its subtree), mapping `node.name == GROUND_NODE` to `Kind::Ground` (taking precedence over `is_decal`), pushing mesh nodes to `meshes: Vec<(NodeId, GpuMeshSlice)>`, and pushing non-`Always` conditions to `gates: Vec<VisibilityCondition>`.
  - Guard against out-of-range `NodeId`s.
  - Track `nearest_bounded_ancestor: Option<NodeBounds>` through the build walk; whenever a node and its `nearest_bounded_ancestor` both have `Some(bounds)`, check `child.min.x >= anc.min.x && child.max.x <= anc.max.x` (and y, z) using explicit `>=` / `<=` so `NaN` sets `inside_safe = false`.
- Share `node_visible(visibility, state_mask, dist_sq, eye, gates, flattened_by, verdicts, modern) -> bool` between `VisibleWalk::is_visible` and `WalkPlan::collect_world` so gate logic has one source of truth.
- Implement `WalkPlan::collect_world`:
  - Single loop `while i < self.nodes.len()`:
    - Pop `exit_stack` while `exit_stack.last().is_some_and(|&(end, _)| i >= end)`, pushing popped entries into `base`.
    - If `i >= inside_until` and `node` has bounds:
      - `match frustum.classify(bounds)`:
        - `Outside if !squeezes_discs(node.discs(), disc_depth_scale)` -> `i = node.skip; continue;`
        - `Inside if self.inside_safe` -> `inside_until = node.skip;`
        - `_` -> keep testing descendants.
    - If `node.gate != NO_GATE` and `!node_visible(&self.gates[node.gate as usize], 0, 0.0, eye, gates_view.as_ref(), None, &[], modern)` -> `i = node.skip; continue;`.
    - If `node.mesh != NO_MESH`, read `(id, slice) = self.meshes[node.mesh as usize]`:
      - `Kind::Ground` -> `ground.push((id, slice))`.
      - `Kind::Decal` -> `decals.push((id, slice))`.
      - `Kind::Base` -> if `node.skip == i + 1`, `base.push((id, slice))`, else `exit_stack.push((node.skip, (id, slice)))`.
    - `i += 1`.
  - After the loop, pop all remaining `exit_stack` items into `base` (LIFO), then `base.reverse()`.
- Populate `walk_plan: Some(WalkPlan::build(&nodes, &root_nodes))` in `GpuModel::plan_outlined` (after `nodes` is constructed) and `walk_plan: None` in `GpuModel::upload` and `boxed_model` (`mesh.rs:2133-2134`).
- Update `GpuModel::collect_world_meshes` to use `walk_plan` when `Some`, falling back to `VisibleWalk::collect_world` when `None`.
- Update `WindowDecode::step` (`crates/stunt-render/src/window_wire.rs:167`) to set `walk_plan: Some(WalkPlan::build(&nodes, &root_nodes))` (keeping `WindowBytes` unchanged).
- Add a unit assertion `assert_eq!(size_of::<WalkNode>(), 40)`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `mise exec -- cargo test -p stunt-render --lib`
Expected: PASS (all unit tests including `mesh::tests` and `window_wire::tests`).

- [ ] **Step 5: Commit**

```bash
git add crates/stunt-render/src/mesh.rs crates/stunt-render/src/window_wire.rs
git commit -m "perf(stunt-render): walk the world scenery tree once with a flat pre-order plan"
```

---

### Task 2: Reuse the world walk, cuts, instancing, and stream when nothing moved

**Files:**
- Modify: `crates/stunt-render/src/world_instances.rs:57-75`
- Modify: `crates/stunt-render/src/scene_renderer.rs:138-166`, `crates/stunt-render/src/scene_renderer.rs:1057-1136`, `crates/stunt-render/src/scene_renderer.rs:1324-1391`, `crates/stunt-render/src/scene_renderer.rs:1702-1719`, `crates/stunt-render/src/scene_renderer.rs:1798-2057`
- Test: `crates/stunt-render/tests/gpu/scene_renderer.rs`

**Interfaces:**
- Consumes: `GpuModel::collect_world_meshes` (now backed by `WalkPlan` from Task 1).
- Produces:
  - `pub(crate) fn key(&self) -> ([u32; 3], u32)` on `OutlineCut` in `crates/stunt-render/src/world_instances.rs`.
  - `WorldWalkKey`, `EyeClipKey`, `OutlineCutKey`, `WorldStreamKey`, and `CachedWorldStream` (private to `scene_renderer.rs`) held as `cached_stream: Option<CachedWorldStream>` plus `world_gen: u64` on `StreamedWorld`.
  - Helper `StreamedWorld::invalidate_cache(&mut self)` clearing `cached_stream` (called on `swap_world`, `set_override`, `!frame.world`, and `restage` error).

- [ ] **Step 1: Write failing GPU tests in `crates/stunt-render/tests/gpu/scene_renderer.rs`**

Add tests covering:
- `an_unchanged_second_frame_reuses_the_world_stream`: renders `scene.frame(0.0)` twice on a world with ground, base, and decal slices; records `first = stream_bytes()` and `second = stream_bytes()`; asserts `first.streamed > 0`, `second == first` (0 bytes streamed and 0 written on frame 2), and frame 2's rendered page equals frame 1's byte-for-byte.
- `world_stream_cache_invalidates_on_camera_world_override_and_labels`:
  - Moves camera -> `stream_bytes().streamed` increases and output matches a fresh renderer.
  - Toggles `frame.world` `true -> false -> true` with the same camera -> `frame.world == false` draws no world and clears `instanced`; returning to `true` restores the world.
  - Enables labels (`enable_labels`) after an unlabelled cached frame -> `label_candidates()` is non-empty for the visible placement.
  - Calls `set_override` on a placement -> rendered output changes immediately and matches a fresh renderer, AND a second unchanged frame under that active override keeps `hidden_shown == true` (still draws the stand-in `view_facing` prop with 0 extra bytes streamed/written).
  - Calls `swap_world` -> rendered output reflects the new world immediately.
- `world_stream_cache_misses_when_placed_sprite_after_list_changes`: renders frames with identical camera and world where a sprite's `after` list changes between frames, including transitioning from non-empty `placed` back to empty `placed`; asserts `stream_bytes().streamed` increases, world geometry stays drawn when `placed` becomes empty, and draw order reflects the new sprite placement.
- Update `a_cut_stream_is_written_whole_each_frame` (`crates/stunt-render/tests/gpu/scene_renderer.rs:2103`): shift the camera slightly on frame 2 so it still exercises the `!fits` path, and assert an identical third frame reuses the cache with 0 extra bytes streamed/written.

- [ ] **Step 2: Run the new GPU tests to verify they fail**

Run: `mise run test-gpu -- an_unchanged_second_frame_reuses_the_world_stream world_stream_cache_`
Expected: FAIL because frame 2 still increments `stream_bytes().streamed`.

- [ ] **Step 3: Implement `OutlineCut::key`, `WorldStreamKey`, and the two-stage cache**

- Add `pub(crate) fn key(&self) -> ([u32; 3], u32)` on `OutlineCut` (`self.eye.to_array().map(f32::to_bits), self.reach.to_bits()`).
- Add `world_gen: u64` and `cached_stream: Option<CachedWorldStream>` to `StreamedWorld`; initialize `world_gen: 0, cached_stream: None` in `StreamedWorld::new`.
- Define bit-exact keys:
  - `WorldWalkKey { world_gen: u64, eye: [u32; 3], lod_eye: [u32; 3], lod_target: [u32; 3], lens: u16, view_proj: [u32; 16], disc_depth_scale: u32, modern: bool }`.
  - `EyeClipKey` (all `[f64; N]` / `f64` fields of `EyeClip` via `to_bits`).
  - `OutlineCutKey { eye: [u32; 3], reach: u32 }`.
  - `WorldStreamKey { walk: WorldWalkKey, hidden: Option<usize>, eye_clip: Option<EyeClipKey>, sun_clips: Option<[[u32; 16]; SUN_CASCADES]>, outline_cut: Option<OutlineCutKey>, placed_after: Vec<Vec<u32>> }`.
- Move `eye_clip`, `sun_clips`, and `outline_cut` computation above the world walk in `prepare_view` (currently `scene_renderer.rs:1814-1836`; they depend only on `camera_resources`, `controller`, `eye`, and `rotation_proj`, computed by line 1322).
- **Stage 1 (at line 1349):**
  - If `!frame.world`: call `invalidate_cache()` on `self.world` and leave `cache_hit_at = None`.
  - Else compute `walk_key`, `need_drawn = (candidates && self.labels.is_some()) || hidden.is_some()`.
  - Check whether `streamed.cached_stream` matches `(walk_key, hidden, eye_clip_key, sun_clips_key, outline_cut_key)` and `(!need_drawn || cached.drawn.is_some())`.
  - If hit: skip `world.collect_world_meshes`, `placements.drawn`, and `take_ground`; restore `self.stand_in_at = cached.stand_in_at` AND `hidden_shown = cached.hidden_shown`; copy `cached.drawn` into `drawn` if `candidates && self.labels.is_some()`; push placeholder `Target::World { uniform }` with empty slices and record `cache_hit_at = Some(self.prepared.len() - 1)`.
  - If miss: run `world.collect_world_meshes`, `placements.drawn`, `take_ground` exactly as today, and push the world draw with `world_slices = Some((at, TaggedSlices { base, decals }))`.
- **Stage 2 (after sorting `placed`, replacing `place_sprites` + `stream_world` on a hit):**
  - Check `placed_matches(&placed, &cached.key.placed_after)` (compares lengths and each `s.after == a.as_slice()`, zero allocation).
  - If hit:
    - Write `cached.world_ground`, `cached.world_base`, `cached.world_decals` into `self.prepared[at]`.
    - Read `target = self.prepared[at].target` from the **current** frame's draw (fresh `uniform` handle).
    - Run the actor/painted-actor step placement loop (shared helper extracted from `place_sprites`) using `target` and `cached.step_props[i]` for each step's `props.{base, decals}`.
    - Return without calling `placements.split`, `instanced.partition`, `overtake`, `stream.restage`, or `buffers.write`.
  - If `cache_hit_at` was `Some(at)` but `placed_after` did NOT match:
    - Re-run `world.collect_world_meshes`, apply `take_ground` if `hidden_shown` (and set `self.stand_in_at`), write `ground`, `base`, and `decals` directly into `self.prepared[at]`, pass `world_slices = Some((at, TaggedSlices { base, decals }))` to `place_sprites` (note: placement label candidates at lines 1702-1719 already used the exact `drawn` from `cached.drawn`, so keep it for the refreshed cache entry), run `stream_world`, and refresh `cached_stream`.
    - Because `ground`, `base`, and `decals` are written into `self.prepared[at]` before calling `place_sprites`, the early return at `scene_renderer.rs:1954` when `placed.is_empty() && hidden.is_none()` still draws the full world.
  - Whenever `stream_world` runs:
    - On `Ok(())`, when `frame.world` is true AND `cut_succeeded` (i.e. `placed.len() == self.steps.len()`, avoiding caching the `cut == None` fallback at `scene_renderer.rs:1983-1994`): store `CachedWorldStream` with clones of the post-stream `world.{ground, base, decals}`, each `step.props.{base, decals}`, `self.stand_in_at`, `hidden_shown`, `drawn`, and the full `WorldStreamKey`.
    - On `Err(SliceOutsideSource)`, `!frame.world`, or `!cut_succeeded`: call `invalidate_cache()`.
- In `swap_world`: increment `world_gen` (wrapping) and call `invalidate_cache()`.
- In `set_override`: call `invalidate_cache()` if `self.world` is `Some`.

- [ ] **Step 4: Run GPU tests and unit tests**

Run: `mise run test-gpu -- scene_renderer` and `mise exec -- cargo test -p stunt-render --lib`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/stunt-render/src/world_instances.rs crates/stunt-render/src/scene_renderer.rs crates/stunt-render/tests/gpu/scene_renderer.rs
git commit -m "perf(stunt-render): reuse the world walk and stream on unchanged frames"
```

---

### Task 3: Measure before/after, check the moving-frame contingency, and update docs

**Files:**
- Modify: `research/render-perf/modern-cpu-frame.md`
- Modify: `work/2026-12/3746_single-scenery-walk/journal.md` (create)
- Modify: `work/2026-12/3746_single-scenery-walk/README.md` (keep `outcome: ""` until final review passes)

- [ ] **Step 1: Run `mise run icount -- --suite` against `a9eb5af`**

Build the baseline binary from `a9eb5af` (in a separate worktree or detached build directory) and the new binary from this branch, then run:
```bash
mise run icount -- --suite --out work/2026-12/3746_single-scenery-walk --baseline <old> --new <new>
```
Expected: All three spans (`location-3680`, `intro-2500`, `intro-1350`) report matching store hashes (exit code 0), and world-heavy spans (`location-3680`, `intro-2500`) report `moved down` outside the allocator (note `intro-1350` is actor-churn-heavy and may fall inside the threshold).

- [ ] **Step 2: Time moving and unchanged frames before and after**

Using a temporary scratch timer patch (not committed) matching [`work/2026-12/3739_modern-cpu-frame-prep/probe.patch`](../3739_modern-cpu-frame-prep/probe.patch) (`STUNT_NOOP=1`, release build, 1280x960, open models, Standard quality, five interleaved rounds):
- Measure moving frames across `POLICE 0:500:10`, `LOCATION 1300:1400:4`, `LOCATION 2350:2450:4`, `SZ3 5500:5600:4`, `SZ3 6180:6280:4`, and `SZ3 400:500:4`.
- Measure unchanged frames (`STUNT_HOLD=<tick>`, 30 repeated draws, first dropped) on the same spans measured in #3739 (plus `SZ3 6180` if desired).
- Save raw CSVs into `work/2026-12/3746_single-scenery-walk/`.
- Remove the scratch timer patch before committing.

- [ ] **Step 3: Evaluate moving-frame contingency**

Compare each span's median moving-frame walk time against #3739's baseline (`research/render-perf/modern-cpu-frame.md` § 2):
- If every dense span (`POLICE`, `LOC 1300`, `LOC 2350`, `SZ3 5500`, `SZ3 400`) is roughly halved or better, stop here and record the results.
- If the moving-frame walk is still above ~50% of baseline because `GateView::holds` dominates the remaining time:
  - Inspect whether consecutive `LodBranch` siblings share `(point, ext, splitdist)` in the flattened `WalkPlan` (if so, cache the last `LodBranch` evaluation in a single local `(key, bool)` slot inside `WalkPlan::collect_world`, zero memory overhead).
  - Re-measure and commit as a follow-up commit only if it clearly lowers both `icount` and wall time without changing draw order or store hashes.

- [ ] **Step 4: Record findings and verify the gate**

- Write a dated journal entry in `work/2026-12/3746_single-scenery-walk/journal.md` with exact commands, commits, CSV links, moving-frame and unchanged-frame medians, and store-hash confirmation.
- Update `research/render-perf/modern-cpu-frame.md` (keeping existing baseline sections clearly attributed and adding the #3746 outcome and `_Source:` link).
- Verify stills are unchanged (note: on `cloud-antigravity`, `expected/lavapipe.toml` parity runs require the synced captures archive — verify via `mise run icount` store hashes, GPU tests, and `mise run check`).
- Run `mise run check` with no warnings.

- [ ] **Step 5: Fresh-context review and final commit**

Dispatch a fresh reviewer on the branch diff and cited notes (`AGENTS.md` § 3.5), fix any issue reported, set `outcome:` in `work/2026-12/3746_single-scenery-walk/README.md`, and commit with a Conventional Commit message (recording `Fresh-review:` if modifying `plan.md`).

---

## Self-Review

1. **Issue coverage:** Single traversal yielding both orders (Task 1), cheaper/cached per-node tests via flat pre-order `WalkPlan`, `Always` fast-path, hoisted `Frustum` with hierarchical `Inside` short-circuit, and `LodBranch` contingency (Tasks 1 and 3), reuse of lists and stream on unchanged frames (Task 2), moving + unchanged before/after timing and unchanged stills (Task 3).
2. **Type consistency:** `WalkPlan`, `WalkNode`, `Frustum`, `FrustumHit`, `node_visible`, `OutlineCut::key`, `WorldWalkKey`, `EyeClipKey`, `OutlineCutKey`, `WorldStreamKey`, `CachedWorldStream`, and `StreamedWorld::invalidate_cache` match across tasks and file paths/line numbers checked against `a9eb5af`.
3. **Fresh-review fixes folded:** Restored `hidden_shown` on Stage 1 hit, guarded caching on `placed.len() == self.steps.len()` (`cut == None` fallback), ensured Stage 2 miss populates `world.{ground, base, decals}` before `place_sprites` early return, sourced `step.props.target` from the fresh frame draw, checked `inside_safe` against `nearest_bounded_ancestor` with explicit `>=` / `<=`, exposed `OutlineCut::key`, included `boxed_model` (`mesh.rs:2133-2134`), unified `node_visible`, and clarified `back + fwd` denominator and `intro-1350` `icount` expectation.
