# Plan: adopt the per-actor list-order painter in the parity look (#1751)

> **For agentic workers:** use `superpowers:executing-plans` (or `superpowers:subagent-driven-development`) and work through the tasks in order.
> Steps use checkbox (`- [ ]`) syntax.

**Issue:** [#1751](https://github.com/neilsh/stunt-reel/issues/1751).
**Decision (owner, 2026-12-04, [comment](https://github.com/neilsh/stunt-reel/issues/1751#issuecomment-7419647137)):** adopt #1736's painter (`DBG_ACTOR_PAINT=3`) now, in the parity look only, with no GPU timing gate first.
The Modern and Diagnostic looks keep the depth buffer, and their decals keep the `[I5]` bias.
That decision is settled and this plan does not reopen it.
**Spec of the code change:** [`work/2026-12/1736_actor-painter/switches/DBG_ACTOR_PAINT.diff`](../1736_actor-painter/switches/DBG_ACTOR_PAINT.diff) (the prototype, on `main` at `b8ca02b`).
On `main` at `8590c8e` it still applies with `git apply --check` (line offsets only).
**Evidence the production change must reproduce:** [`sweeps/actor-painter-decal-bias.toml`](../1736_actor-painter/sweeps/actor-painter-decal-bias.toml), variant `DBG_ACTOR_PAINT=3`, and the [journal](../1736_actor-painter/journal.md).

## What gets built

The form stays exactly as the prototype scored it (variant 3).
It applies only to an actor's body draw in the parity look (`Look::Mode13h`) under a perspective camera.
Shadows, per-frame props, the world, orthographic views and ADR 0056's sphere shapes keep their current paths.

1. Per draw, the actor's visible triangles are drawn in list-place order.
   Each polygon's outline comes after its fill, and each `OP_SORT`'s two branch ranges are swapped where its facing flag is clear.
   The flag is the draw's register verdict where the tape models the face, and otherwise the face is tested at the eye.
2. These triangles go through a pipeline that tests `Greater` against the depth drawn so far and writes no depth.
3. Decal runs go through the `[I5]` biased decal pipeline (`GreaterEqual`, bias `2, 2.0`, no depth write).
4. Then the actor's base and decal slices are drawn again, depth only.

The production form differs from the prototype in five ways.

- **No env switch or thread-local.**
  A decode is painted on request (`decode_sod_painted`).
  `FilmSceneInputs::paint_actors` decides which shapes get it: the actor shapes, and only when the CLI renders the parity look.
- **No list rank on the vertices.**
  `SodModelIr::paint` carries each triangle's list place and each `OP_SORT`'s branches.
  So nothing has to strip ranks from the world build or zero `list_rank` at upload.
  Painted shapes still never weld vertices across polygons, as the prototype's rank-keyed weld did.
- **No per-draw sort.**
  The order is built once, when the shape is uploaded.
  Each draw walks that order and lets its facing flags decide the branch order (Task 2.7 gives the analysis).
- **A `Lit` actor's `SORT` gates are refreshed** when a new pose keeps its layout (Task 2.10).
- **The decal runs reuse `decal_pipeline`.**
  The prototype's `dbg_paint_decal_pipeline` has the same state.

## How the work splits into PRs

**Recommendation: PR 1 is docs only and merges first; PR 2 carries the code.**

- The owner's triage comment asks for this split.
- `mise run merge-bar` fails any PR that touches `docs/adr/` (`GATED_PREFIXES` in `python/stunt_reel/merge_bar.py`), so the owner merges PR 1 in either case.
  With the split, the ADR is a small diff for the owner to merge, and PR 2 stays under the normal merge bar.
- PR 2's code comments cite the new ADR by path.
  `test_code_cited_docs_exist` (ADR 0064) fails a cited file that does not exist, so the ADR must be on `main` first.
- The cloud cannot merge or arm a stacked PR (`cloud.md`).
  So PR 2 opens only after PR 1 merges.
  PR 2's work may start on a branch off `main` while PR 1 waits; merge `origin/main` into it before the first push.
- Directive 4 keeps current-truth documents in step with the code.
  So the SPEC § 2.1 and `[I5]` text, `render-model.md`, `docs/ARCHITECTURE.md` routing and `site/guides/drawing.md` change in PR 2.
  PR 1's ADR states those amendments as its decision and says they take effect with the renderer change.
- The ADR process needs nothing more:
  - `docs/adr/` has no index file.
  - The `[I5]` heading text stays, so `python/stunt_reel/doc_anchors.py` is unchanged.
  - Amended ADRs record the amendment in their own Status (as ADR 0046 does for 0054 and ADR 0056 does for #1166).

## Global constraints

- `mise run check` passes at the end of every task (Directive 2).
  Iterate with `mise run check-rust`, `mise run test-rust` (`--all-features`) and `STUNT_REQUIRE_GPU=1 mise run test-gpu` (lavapipe in the cloud).
  Run `git fetch origin main` before the full `mise run check` (`cloud.md`).
- Stage paths by name.
  Use Conventional Commit subjects with a body that says why.
  Never commit a `DBG_*` switch (cost rule 8); save it as a diff in the work folder instead.
- Every Markdown sentence starts on its own line.
- `stunt-core` stays pure (`[I7]`: no new dependency).
  `[I2]` flat arenas.
  Corpus-free tests only (Directive 1).
- Renders, scores, repins and timings run on the canonical lavapipe in this container (ADR 0055).
  Run `CLAUDE_CODE_REMOTE=true mise run cloud-session-start` first when the corpus is needed.
- GitHub is REST only (`gh api`; routes are in `cloud.md`).
  After every body write, read the body back and turn any picture the proxy rewrote into a plain link.

## File map

| File | PR | Change |
|---|---|---|
| `docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md` (new; confirm the number) | 1 | the ADR |
| `docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md`, `docs/adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md` | 1 | Status: amended by ADR 0066 |
| `crates/stunt-core/src/contracts/shape/mod.rs` | 2 | `ListPaint`, `SortBranches`, `SodModelIr::paint` |
| `crates/stunt-core/src/sod/vm.rs` | 2 | `VmRun::sorts` (the prototype's `dbg_sorts` and `dbg_marks`) |
| `crates/stunt-core/src/sod/tessellate.rs`, `sod/mod.rs` | 2 | painted decode, `decode_sod_painted`, invariants |
| `crates/stunt-core/src/scene/shapes.rs`, `scene/film.rs`, `world/tap_props.rs` (switch only) | 2 | which shapes are painted |
| `crates/stunt-cli/src/config/mod.rs`, `scene/mod.rs`, `main.rs`, `export.rs`, `playback.rs`, `shape_catalog/mod.rs` and test call sites | 2 | `paint_actors` |
| `crates/stunt-render/src/outline.rs` | 2 | rebuild the triangle places with the outline |
| `crates/stunt-render/src/paint.rs` (new) and `lib.rs` | 2 | `PaintOrder`: built at upload, walked per draw |
| `crates/stunt-render/src/mesh.rs` | 2 | `GpuModel::paint` and an index-range draw |
| `crates/stunt-render/src/pipeline.rs` | 2 | `ActorPaintPipelines` (parity look only) |
| `crates/stunt-render/src/scene_renderer.rs` | 2 | prepare, upload, encode, the `Lit` refresh |
| `tests/fixtures/synthetic_sort.sod` (new), `tests/fixtures/README.md` | 2 | fixture 31 |
| `crates/stunt-core/tests/it/contracts_shape_test.rs`, `sod/vm_tests.rs`, `sod/tessellate_tests.rs` | 2 | core tests |
| `crates/stunt-render/tests/gpu/draw_order.rs` | 2 | GPU tests |
| `research/parity/expected/lavapipe.toml` | 2 | repin |
| `docs/SPEC.md`, `docs/ARCHITECTURE.md`, `site/guides/drawing.md` | 2 | current truth |
| `research/parity/drawing/render-model.md`, `research/parity/drawing/prop-shape-loss.md`, `research/playone-exe/sod-vm-facing.md`, `research/parity/aircraft/aircraft-shading.md`, `research/render-perf/lavapipe-render-time.md` | 2 | findings |
| `work/2026-12/1751_actor-painter-adoption/` | 1, 2 | plan, journal, sweeps, images, ab CSVs, switch diff, README `outcome` |

---

## PR 1: the ADR (docs only)

### Task 1.1: branch, and commit the plan

- [ ] Run `git fetch origin main` and branch from `origin/main` (a `claude/...` name).
- [ ] Commit `work/2026-12/1751_actor-painter-adoption/README.md` and this `plan.md` with subject `docs(work): plan the actor painter adoption (#1751)`.
  The commit needs the trailer `Fresh-review: <what the reviewer read>`, for example `Fresh-review: plan.md against #1751 and the owner's comment, the #1736 README, journal and switch diff, ADRs 0046 and 0056, SPEC § 2.1 and [I5]`.
  The reviewer is a fresh subagent, per AGENTS.md § 3 Committing rule 5.
- [ ] Confirm the next free ADR number on `origin/main` (`ls docs/adr`) and in the open PRs.
  Check each open PR's files with `gh api 'repos/neilsh/stunt-reel/pulls?state=open&per_page=100'` and `pulls/<n>/files`.
  On 2026-12-04 the last ADR is 0065, and no open PR adds an ADR.

### Task 1.2: write ADR 0066

Create `docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md`, titled `# Actor shapes are painted in list order in the parity look`.
Use the sections of ADRs 0056 and 0065: Status, Context, Decision, Consequences, Considered Options.
It should contain the following.

- [ ] **Status.**
  - Accepted `<date>` for #1751, on the owner's decision of 2026-12-04 (link the comment), which adopts the change without a GPU timing first.
  - The prototype is the throwaway switch `DBG_ACTOR_PAINT.diff` (`../../work/2026-12/1736_actor-painter/switches/DBG_ACTOR_PAINT.diff`), value 3.
  - **Amends** ADR 0056 (`0056-sphere-shapes-are-drawn-in-list-order.md`): its "`OP_SORT` is unchanged" bullet and its "A `ZLINETO` line stays unranked" line no longer hold for an actor's shape drawn in the parity look.
  - **Amends** ADR 0046 (`0046-coplanar-decals-are-drawn-in-an-ordered-pass.md`) and `SPEC.md` `[I5]` Phase 2: in the parity look, an actor's decals are painted at their list place, and the bias decides ties only against other objects.
  - **Amends** `SPEC.md` § 2.1 (No CPU Software Rasterizer): inside such a shape, the CPU orders the triangles.
  - The other decisions of ADRs 0046, 0054 and 0056 stand.
  - SPEC, `render-model.md` and the site guide change in the PR that changes the renderer (#1751's second PR).
- [ ] **Context.**
  - `PLAYONE` paints a shape in list order, and `SORTON` runs its branches in the order of its facing flag (`render-model.md` § 2 (`../../research/parity/drawing/render-model.md#2-stage-by-stage`), `sod-vm-facing.md` (`../../research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis`)).
  - Three traced frames show what the depth buffer gets wrong: `intro` 2410's fuselage dots (a wing decal through the slope bias), `traintnl` 705's red top-wing decal, and `traintnl` 1189's underside panel (`render-model.md` § 3 (`../../research/parity/drawing/render-model.md#3-where-we-imitate-the-painter`), Near surfaces and Overhangs).
  - Each depth rule tried fixed one of these and broke another: #1689, #1708, #1712, #1711 and #1734 (one line each, linking their journals as `render-model.md`'s Ruled out does).
- [ ] **Decision**, one bullet each:
  - **Which draws.**
    An actor's body draw in the parity look with a perspective camera, of a shape that ADR 0056 does not rank.
    Shadows, per-frame props, the world, orthographic views and the Modern and Diagnostic looks keep the depth buffer, and their decals keep `[I5]`.
  - **What the decode keeps.**
    A painted shape's IR carries each triangle's list place and each `OP_SORT`'s branch ranges and flag gate (`SodModelIr::paint`).
    Its polygons never share vertices, so each polygon's outline and floor bias are its own.
    A `ZLINETO` line takes its list place.
  - **The order.**
    Per draw: the visible triangles by list place, each polygon's outline after its fill, and each `SORT`'s branches swapped where its flag is clear.
    The flag is the draw's register verdict where the tape models the face, else the face tested at the eye.
    The order is built when the shape is uploaded, and a draw picks the branch order by its flags, with no per-draw sort.
  - **Depth.**
    These triangles are drawn `Greater` against the depth drawn so far, writing none, so the actor's polygons cover each other in list order and other objects keep true depth.
    Its decal runs go through the `[I5]` decal pipeline.
    Then its base and decal slices are drawn again, depth only, so later objects test against it.
  - **A posed actor.**
    A `Lit` actor whose new pose keeps its layout takes the new decode's `SORT` gates.
- [ ] **Consequences.**
  Quote the prototype's figures and tag them `[Bounded Observation]`, lavapipe, `DBG_ACTOR_PAINT=0` → `3`.
  The reviewer rechecks them with `mise run judge -- --recheck work/2026-12/1736_actor-painter/sweeps/actor-painter-decal-bias.toml`.
  - Every film rises: `balloon` +0.0051, `intro` +0.0044, `traintnl` +0.0037, `land` +0.0023, `ctry` +0.0014, `bomb` +0.0010, `location` +0.0004.
    The last three are under the 0.002 noise floor.
    No frame falls by more than 0.005 (the worst is −0.0011).
    The target index is +0.0030, short of the +0.010 bar, so the change adopts on the heuristic film-mean branch.
  - The three traced frames come out as the capture shows them.
  - The prototype costs +35% render loop on `intro` 2380-2440 on lavapipe (summary (`../../work/2026-12/1736_actor-painter/actor-painter-summary.md`)).
    Production's cost is measured in #1751's journal.
    The GPU cost is unmeasured, by the owner's choice.
  - Inside such a shape, a polygon's depth no longer decides which of its own polygons shows.
    An earlier, nearer polygon is covered by a later one, as in `PLAYONE`.
  - An object lying between an actor's earlier near polygon and its later far polygon is covered wrongly.
    The stencil footprint (the plan's variant 2) was not built, and this case was not seen.
  - Painted shapes have more vertices, since polygons no longer weld to each other.
  - Faces off the register tape take the float test, `REJVEC` and `REJ2D` flags included.
  - Actors still depth-test against each other and against the world.
- [ ] **Considered Options**, each with its journal link and figure:
  - ADR 0056's ranking for actors (#1734).
  - A smaller slope scale (#1689).
  - A bias clamp or view-ray offset (#1708).
  - Plane depth for ties (#1712).
  - A decal only over an area it shares (#1711).
  - The painter with every `SORT` inline first (variant 1: target index −0.0024).
  - The painter with unbiased decals (variant 2: nine `bomb` frames down by up to 0.0164).
  - The stencil footprint (not built).
  - A whole-frame painter (`painter-order.md` (`../../research/parity/drawing/painter-order.md`): `ctry` lower).
  - The painter in the Modern look too (the owner chose the parity look only).

### Task 1.3: the amended ADRs' Status

- [ ] ADR 0056 Status gets a line: "Amended `<date>` by ADR 0066: in the parity look an actor's shape that this rule does not rank is painted in list order, each `OP_SORT` in facing order and each `ZLINETO` line at its list place; the **`OP_SORT` is unchanged** bullet and the unranked `ZLINETO` line hold for every other shape."
- [ ] ADR 0046 Status gets a line in its own style ("amended `<date>` by ADR 0066: ..."): in the parity look an actor's decals are painted at their list place in its painted draw, through the decal pass's pipeline, so the bias decides only ties with other objects.

### Task 1.4: review and gate

- [ ] A fresh reviewer reads the diff, the journal and the sweep file, and reports any claim broader than its evidence.
  It runs `mise run judge -- --recheck` on the figures file and checks the ADR's figures against it (the unrounded deltas are `ctry` +0.00142, `location` +0.00044).
- [ ] Run `mise run fix`, then `mise run check` (a docs-only diff runs the docs half), then `mise run pr-lint`.

### Task 1.5: open PR 1

- [ ] Commit with subject `docs(adr): paint actor shapes in list order in the parity look (#1751)`.
  Push, open the PR by the REST route, with `Part of #1751` at the top of the body and the attribution line at the end.
- [ ] `merge-bar` fails `human paths` on `docs/adr/`.
  Hand the PR to the owner (`status:ready-for-human`), and do not arm it.
- [ ] Start PR 2 only once PR 1 has merged, or merge `origin/main` into PR 2's branch before its first push.

---

## PR 2: the production change

### Task 2.0: start, and build the prototype binary

- [ ] Run `git fetch origin main` and branch from `origin/main`.
  Run `CLAUDE_CODE_REMOTE=true mise run cloud-session-start`.
- [ ] Read `.agents/skills/changing-seam-contracts/SKILL.md`, `.agents/skills/improving-render-parity/SKILL.md` with `cost-rules.md`, `loop-rules.md` and `pr-evidence.md`, and `.agents/skills/recording-findings/SKILL.md`.
- [ ] Build the prototype binary for the identity check in Task 2.13, on the clean tree:
  - `git apply work/2026-12/1736_actor-painter/switches/DBG_ACTOR_PAINT.diff`
  - `mise exec -- cargo build --release -p stunt-cli`
  - copy `target/release/stuntreel` to `build/scratch/proto/stuntreel`
  - `git apply -R` the same diff
  - `git status` must show `crates/` clean.
  Note the base commit in the journal.

### Task 2.1: contract types (`changing-seam-contracts` steps 1 and 2)

- [ ] In `crates/stunt-core/src/contracts/shape/mod.rs`, add:

  ```rust
  /// How a shape painted in display-list order orders its triangles
  /// (`docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md`).
  #[derive(Debug, Clone, Default, PartialEq)]
  pub struct ListPaint {
      /// Each triangle of `SodModelIr::indices`' polygon's place in the display list, from 0.
      pub places: Vec<u32>,
      /// Each `OP_SORT` the walk ran, in the order it ran.
      pub sorts: Vec<SortBranches>,
  }

  /// One `OP_SORT`: its inline branch emits places `start..mid`, its second `mid..end`.
  #[derive(Debug, Clone, Copy, PartialEq)]
  pub struct SortBranches { pub start: u32, pub mid: u32, pub end: u32, pub gate: VisibilityCondition }
  ```

  Add the field `pub paint: Option<ListPaint>` to `SodModelIr`, initialised to `None` in `SodModelIr::new`.
  Its doc says that `Some` marks a shape painted in list order (the prototype's `dbg_painted`), and that `None` means drawn by depth.
  `contracts/mod.rs` already re-exports `shape::*`.
- [ ] Serde: `SodModelIr` derives no serde, so the new types do not either.
  Say so in the commit body (skill step 2).
- [ ] `SodVertex::list_rank` keeps its one meaning (ADR 0056's ranked depth).
  Painted shapes leave it 0.

### Task 2.2: the VM records each `OP_SORT`

- [ ] In `sod/vm.rs`, port the prototype's `dbg_sorts` and `dbg_marks` as `sorts` and `sort_marks`, recorded always (not gated by any switch).
  Add `VmRun::sorts: Vec<(usize, Option<usize>, Option<usize>, VisibilityCondition)>`.
  In `sort`, read the third operand as `flag` and take the gate with `parse_visibility_condition(flag, &self.faces)`.
  In `return_op`, pop the marks exactly as the prototype does.
  Keep the prototype's two-line comments on what a mark is.
- [ ] Skill step 5: the `flag` word is already documented (`sod-opcodes.md` § 2.5, `SORTON` operands `first, second, flag`).
  State in the commit body that no byte is newly read without documentation.

### Task 2.3: the painted decode

- [ ] In `sod/tessellate.rs`, split `decode_sod_posed` into a private `decode(..., painted: bool)`.
  Add `pub fn decode_sod_painted(data, name, anchors, mode, light, bank)` (the same arguments as `decode_sod_posed`), and re-export it from `sod/mod.rs`.
- [ ] `build_tied_sod_model_ir(name, polygons, ties, painted)`:
  - Compute `sphere_ranked` as `list_ranks` does today; that test is unchanged.
  - For a sphere-ranked shape, keep today's path: vertex `list_rank` = rank, rank in the weld key, the rank sphere, and `paint = None` (ADR 0056's shapes keep their path).
  - For a painted shape that is not sphere-ranked:
    - Use `place + 1` in the weld key's rank slot, for fills and for `push_line` (which gains a `weld_rank` argument), so no two polygons share a vertex.
    - Leave vertex `list_rank` 0.
    - Push the polygon's place once per triangle into `paint.places`, in the same order as `ir.indices`: `num_v - 2` for a fill, 4 for a line quad.
  - Otherwise, today's path.
- [ ] In `decode`, when painted and not sphere-ranked, set `paint.sorts` from `run.sorts` with the prototype's filter.
  Drop a record whose `mid` or `end` is `None` or whose order is not `start <= mid <= end`, and convert with `arena_index`.
- [ ] `check_shape_invariants`: with `paint` set, `places.len() == indices.len() / 3`, and every sort has `start <= mid <= end`.

### Task 2.4: fixture and core tests (`changing-seam-contracts` steps 3 and 4)

- [ ] Add fixture `tests/fixtures/synthetic_sort.sod`, 114 bytes, written once with a one-off `mise exec -- uv run python -c ...`.
  Add README entry 31 with this layout:
  - header (10 B: `OP_ID = 0x000c`, `bounding_size = 100`, `yoff = 0`, `scale_index = 0`, `collision = 0`);
  - at 10: `OP_VECTORS` (`0x0075`), count 5, start 0, points `(0,0,0) (10,0,0) (0,10,0) (0,0,10) (10,10,10)`;
  - at 46: `OP_REJ` (`0x01b9`) `first = 1, count = 1`, face at register offsets `(12, 0, 24)`;
  - at 58: `OP_SORT` (`0x018c`) `38, 20, 1`;
  - at 66: the inline branch: `COLOR 5; POLYZ 3 (0,12,24); RETURN`;
  - at 82: the second branch: `COLOR 9; POLYZ 3 (0,12,36); RETURN`;
  - at 98: the continuation: `COLOR 7; POLYZ 3 (0,24,48); RETURN`.
  Check the offsets against `test_sort_runs_both_branches_and_the_continuation`, which uses the same `38, 20`.
- [ ] Add a test in `crates/stunt-core/tests/it/contracts_shape_test.rs` (pattern: `rej_tape_fixture_...`):
  - `decode_sod_painted` gives `places == [0, 1, 2]`.
  - It gives one `SortBranches { start: 0, mid: 1, end: 2, gate: FacesEye { .. } }`.
  - `decode_sod_posed` on the same bytes gives `paint == None` and today's vertex count.
- [ ] `vm_tests.rs`: test the sort records for:
  - a nested `SORT` in a second branch;
  - a `SORT` in a subroutine called twice (two records);
  - a malformed `SORT` with an out-of-chunk second branch (dropped).
- [ ] `tessellate_tests.rs`:
  - a painted shape with two coplanar, same-colour, adjacent polygons does not weld them, while an unpainted one does;
  - a `ZLINETO`'s four triangles take its place;
  - a sphere-ranked shape decoded painted keeps ADR 0056's ranks and `paint == None`.
- [ ] `mise run test-rust`.
  Commit `feat(sod): record each OP_SORT's branches and decode a shape painted in list order (#1751)`.

### Task 2.5: which shapes are painted

- [ ] Add `pub paint_actors: bool` to `FilmSceneInputs` (`scene/film.rs`) and to the CLI's `SceneSources`.
  In `config/mod.rs`, set it to `look == LookArg::Mode13h`, beside `scenery_detail`.
  Set it `false` in `export.rs`, `shape_catalog/mod.rs` and tests unless a test needs it.
  Find every construction site with `rg -n 'FilmSceneInputs \{|SceneSources \{' crates/`.
- [ ] In `scene/shapes.rs`, `decode_chunks` and its callers take `painted: impl Fn(u16) -> bool`.
  The painted decode replaces `decode_sod_lit` for a chosen id: use `decode_sod_painted` with `AngleBank::REST`.
- [ ] `RelitShapes` gets a `painted: bool`, set from `paint_actors`, which makes `RelitShapes::decode` use `decode_sod_painted`.
- [ ] `FilmScene::build` passes `|id| inputs.paint_actors && actor_shapes.contains(&id)`.
  The world build ignores `paint` and needs no stripping step.
- [ ] Decide the loose `--sod` model in `stunt-cli/src/scene/mod.rs`: it is drawn as an actor, so it is painted when `paint_actors` is set.
- [ ] Test (`crates/stunt-core/tests/it/scene_test.rs`): with `paint_actors` set, actor shapes carry `paint` and other shapes do not; without it, no shape does.

### Task 2.6: outlines keep each triangle's place

- [ ] In `outline.rs`, `outlined_with_words` rebuilds `out.indices` node by node, so it must rebuild `out.paint.places` in step when `ir.paint` is `Some`:
  - a copied source triangle keeps its place;
  - each pushed edge's 4 triangles take the place of the triangle that uses the edge.
  In a base node, carry `numbered_boundary_edges_with_apex`'s triangle number through `append_outline`.
  In a decal node, the fan's place.
- [ ] `gouraud::walked` rewrites triangles in place, so its places are unchanged; add a unit test that says so.
- [ ] Unit test: a painted two-polygon shape outlined gives `places.len() == indices.len() / 3`, and every outline triangle has its polygon's place.

### Task 2.7: the paint order, built at upload

**Analysis (why this form):**
- The prototype sorts every visible triangle per draw with `tris.sort_unstable()`, O(T log T).
  T includes 4 triangles per outline edge, and a painted shape outlines every polygon edge.
  It also allocates three vectors per draw.
- Only the order of a `SORT`'s two branches can change between draws.
  The places, each place's triangles and the `SORT` nesting are fixed per shape.
- One index buffer per flag combination needs 2^k buffers for k `SORT` records.
  k is unknown, a `SORT` in a subroutine called n times records n times, and nesting does not make the count polynomial.
  So that form is unsound in general.
- A static painted index buffer with per-draw ranges avoids the upload, but it breaks a draw at every invisible (gated-off) place, and polygons of different gates interleave in list order.
  So one actor would cost many `draw_indexed` calls.
- **Chosen: splice per draw.**
  At upload, precompute the fixed parts.
  Per draw, compute the k flags, walk the `SORT` tree in O(places), and copy the visible places' index triples into the frame's paint index list.
  This is O(places + painted indices), with no sort.
  It yields the prototype's index sequence and decal runs exactly, so the pixels are the same.

- [ ] New module `crates/stunt-render/src/paint.rs` with `pub(crate) struct PaintOrder`, built from an outlined IR whose `paint` is `Some`.
  It holds:
  - the CPU index copy;
  - the triangles bucketed by place in ascending triangle number (CSR: `tri_start: Vec<u32>`, `tris: Vec<u32>`);
  - each triangle's slice number (from the model's node slices);
  - each slice's `is_decal`;
  - `n` = 1 + the highest place any triangle has (the prototype's `polygons`; keep it as computed from triangles, not the polygon count);
  - the candidate `SORT`s, filtered `end <= n && start < end` and sorted by `(start, Reverse(end))`, once;
  - the gates in a separate `Vec<VisibilityCondition>`, so Task 2.10 can replace them.
- [ ] `fn flags(&self, eye: Vec3, verdicts: &[bool]) -> Vec<bool>`, ported from the prototype's mode 2:
  - for `FacesEye { point, normal, replay }`: `replay.and_then(|at| verdicts.get(at)).unwrap_or_else(|| normal·(point − eye) < 0)`;
  - for any other gate: `true`.
- [ ] Port `emit` verbatim; it walks the candidates recursively, swapping a candidate's halves where its flag is false.
  Then `fn append(&self, visible: &[GpuMeshSlice], flags: &[bool], out: &mut Vec<u32>) -> Vec<PaintRun>`.
  It marks the visible slices by `index_offset`, walks the emitted places, and for each place's triangles in a visible slice pushes their three indices.
  It merges consecutive triangles of the same decal flag into `PaintRun { indices: Range<u32>, decal: bool }`, offset by `out.len()` at entry.
- [ ] Unit tests in `paint.rs`:
  - no sorts gives place order, outline after fill;
  - one `SORT` with its flag false swaps;
  - a nested `SORT` in a second branch swaps independently;
  - a `SORT` with `end > n` is ignored;
  - an invisible slice's places are skipped, and runs split at the decal boundary;
  - **an equivalence test:** copy the prototype's `DbgPaint::places`/`emit` and `dbg_paint_order` sort into the test module as `reference_order`.
    Assert equal indices and runs for a decoded synthetic shape (nested `SORT`s, a decal, `ZLINETO`, outlined) under every flag combination and several visible-slice subsets.
- [ ] In `mesh.rs`, add `GpuModel::paint: Option<PaintOrder>`, built in `plan` from the IR (`None` for the world and unpainted shapes).
  Add `draw_paint(rpass, indices: &wgpu::Buffer, range)`, the prototype's `dbg_draw_indices`.
  Add `None` to the test `GpuModel` literal.

### Task 2.8: pipelines

- [ ] In `pipeline.rs`, add `pub(crate) actor_paint: Option<ActorPaintPipelines>`, `Some` only for `Look::Mode13h`, like `particles`.
  It holds:
  - `paint`: `scene_pipeline(model_primitive, depth_stencil(depth_format, false, Greater, default))`;
  - `depth`: the prototype's `dbg_paint_depth_pipeline`, every colour target's `write_mask` empty with `base_depth_stencil`.
- [ ] Decal runs use the existing `decal_pipeline`.
  Read both definitions to confirm the state is identical (`scene_pipeline(model_primitive, decal_depth_stencil.clone())`), and say so in a comment citing the ADR.

### Task 2.9: scene renderer

- [ ] `PreparedDraw` gains `paint_runs: Option<Vec<PaintRun>>`, `None` at every constructor (world, step props, `stage`).
  `SceneRenderer` gains `paint: PaintIndices { indices: Vec<u32>, buffer: Option<wgpu::Buffer> }`, cleared in `prepare`.
- [ ] In the actor loop, after `collect_visible_meshes`, compute the order when `camera_resources.look() == Look::Mode13h && controller.projection == Projection::Perspective` and `model.paint` is `Some`.
  Use `flags(local_eye, &verdicts)` and `append(base ∪ decals, ...)` into `self.paint.indices`.
  Set it on the body draw only (not the shadow draw), as the prototype does.
- [ ] Upload after `self.uniforms.upload`, as the prototype does.
  Grow to the next power of two, label `actor_paint_indices`, `INDEX | COPY_DST`, never shrink.
- [ ] In `encode`, before the `meshes.is_empty()` check, handle a draw with `paint_runs`:
  - in the decal pass, return;
  - in the base pass, set groups 2 and 3, draw each run through `actor_paint.paint` or `decal_pipeline` by `decal`, then `actor_paint.depth` with `draw_slices(&draw.base)` and `draw_slices(&draw.decals)`.
  Cite the ADR in one comment for why decals are drawn depth-only too (the `traintnl` 1189 houses).

### Task 2.10: the `Lit` pose refresh

**The path:** `scene_renderer.rs` `relight` calls `LitLayout::refresh`.
It returns `Keep` or `Rewrite` while the shape id, vertex count, indices, nodes and corner count match.
The kept `lit.model` (a `GpuModel`) then keeps its first decode's `register_tape` and, in the prototype, `dbg_paint.sorts`.
A `SORT` gate is a `FacesEye` point and normal the VM computed from the posed registers.
A flag face in a part the bank rotates, which no `IFVIS` node uses (so `nodes` compares equal), therefore keeps a stale gate.

- [ ] Add `paint: Option<ListPaint>` to `LitLayout`.
  `refresh` returns `Upload` when the places or any `(start, mid, end)` differ.
- [ ] On `Keep` and `Rewrite`, replace the model's gates with the new decode's: `GpuModel::paint` → `PaintOrder::set_gates(&[VisibilityCondition])`, CPU-only.
  Store the new `paint` in the layout.
- [ ] Unit tests on `LitLayout::refresh` and `PaintOrder::set_gates`.

### Task 2.11: GPU tests (`crates/stunt-render/tests/gpu/draw_order.rs`)

Follow `a_ranked_shapes_later_polygon_covers_an_earlier_nearer_one_near_and_far` and `an_actor_crossing_a_scenery_polygon_wins_where_it_is_nearer_near_and_far`, near and far, over `LOOKS`:
- [ ] An actor with an earlier, nearer polygon and a later, farther one that overlap.
  The later one wins in `Mode13h`, and the nearer one wins in Modern and Diagnostic.
- [ ] A `SORT` actor from synthetic bytes (REJ plus `SORT`) seen from each side of its face.
  The winning branch swaps in `Mode13h`.
- [ ] A painted actor crossing a scenery polygon still loses where the scenery is nearer.
  Set `paint` on the authored IR.
- [ ] A painted actor's decal coplanar with a world prop's face wins the tie (the `bomb` 3466 case).
- [ ] An actor drawn after a nearer painted actor is hidden where the first one's decal covers it (the depth-only pass).
- [ ] Run `STUNT_REQUIRE_GPU=1 mise run test-gpu`.

### Task 2.12: commit the production code

- [ ] Run `mise run fix` and `mise run check`.
  Commit by area, for example `feat(render): paint actor shapes in list order in the parity look (#1751)` and `feat(scene): decode actor shapes painted for the parity look (#1751)`.
  Bodies give the why and cite ADR 0066.

### Task 2.13: temporary switch and the check against the prototype (uncommitted)

- [ ] On top of the committed code, add `DBG_ACTOR_PAINT`, parsed once with `std::env::var(..).ok().and_then(|v| v.parse::<u32>().ok())`:
  - `0`: main: `paint_actors` forced false, which leaves the renderer inert;
  - `1`: prototype-equivalent:
    - painted decode for every shape in `decode_chunks`;
    - painted decode for `world/tap_props.rs`'s `decode_sod_lit`;
    - Task 2.10's gate refresh off;
  - unset or `2`: the committed behaviour.
  - Optional, under `DBG_ACTOR_PAINT_TRACE=1`: one stderr line per painted upload with `name places sorts nesting-depth`.
- [ ] Save `git diff` as `work/2026-12/1751_actor-painter-adoption/switches/DBG_ACTOR_PAINT.diff`.
  Build with `mise exec -- cargo build --release -p stunt-cli`.
- [ ] **Identity on the prototype's own span:** run
  `mise run ab -- --out work/2026-12/1751_actor-painter-adoption --name actor-painter-vs-prototype --film <data root>/builds/patch3/VAULT/INTRO.FLM --all <data root>/captures/vault-intro/archives/INTRO.ALL --icd /usr/share/vulkan/icd.d/lvp_icd.json --variant "proto binary=build/scratch/proto/stuntreel DBG_ACTOR_PAINT=3" --variant "equiv DBG_ACTOR_PAINT=1" --variant "prod DBG_ACTOR_PAINT=2" --span 2380..=2440 --adapter lavapipe`.
  `equiv`'s Stores column must read `same`.
  `prod` may differ only through the `Lit` refresh and the actor-only weld scope.
  The loop medians compare the CPU sort with the splice on identical pixels, which tests #1736's cost hypothesis.
- [ ] Before the sweep runs, write the journal entry's **Flags** line quoting: `--var DBG_ACTOR_PAINT=0,1,2 --track heuristic --target intro:2380-2440 --target traintnl:661-705 --topic actor-painter-production`.
- [ ] Run `mise run sweep -- --var DBG_ACTOR_PAINT=0,1,2 --track heuristic --target intro:2380-2440 --target traintnl:661-705 --record work/2026-12/1751_actor-painter-adoption --topic actor-painter-production --images work/2026-12/1751_actor-painter-adoption/images --crop 40,30,280,130 --jobs 4`.
  Run it in the background (it renders all seven films three times).
- [ ] Compare per frame with a scratch script, `build/scratch/compare_sweeps.py` (read with `tomllib`).
  Print one line per film, with the maximum `|Δssim|` and `|Δindex|` over ticks, for:
  - new `0` against the prototype's `0` (main has not moved for the parity look; expect 0);
  - new `1` against the prototype's `3` (expect 0 on every film);
  - new `2` against new `1`.
- [ ] Gate before going further:
  - the identity run reads `same`;
  - new `1` equals the prototype's `3` on every frame, or the journal explains every difference;
  - the winner line adopts `DBG_ACTOR_PAINT=2` with no frame down by more than 0.005;
  - `2` is not below `1` on any film mean by more than the noise floor.
  Otherwise, stop (see Stop rules).
  Recheck the file with `mise run judge -- --recheck work/2026-12/1751_actor-painter-adoption/sweeps/actor-painter-production.toml`.

### Task 2.14: cost, measured as the journal measured it

- [ ] Run `mise run ab -- --out work/2026-12/1751_actor-painter-adoption --name actor-painter-production --film <data root>/builds/patch3/VAULT/INTRO.FLM --all <data root>/captures/vault-intro/archives/INTRO.ALL --icd /usr/share/vulkan/icd.d/lvp_icd.json --variant "base DBG_ACTOR_PAINT=0" --variant "paint DBG_ACTOR_PAINT=2" --span 2380..=2440 --adapter lavapipe`.
  Optionally add an `intro` span where no actor is close (pick one from the sweep pictures), which the prototype did not measure.
- [ ] In a journal entry, record the medians and change against #1736's +35.2% (413.4 → 558.8 ms, LLVM 20.1.2).
  Record the attribution the two runs allow:
  - The splice-against-sort figure from Task 2.13 rules the CPU-sort hypothesis in or out.
  - What remains is `[Hypothesis]`: the depth-only second draw, the overdraw of painting with no depth write, and the extra vertices from unwelded polygons.
  No figure gates adoption (the owner's decision).

### Task 2.15: evidence pictures (`pr-evidence.md`)

- [ ] The sweep pictured `intro` and `traintnl`, plus any film with a frame down by more than 0.005.
  While the switch exists, also render `ctry` (required) and `balloon` (the largest gain), at the tick each moved most according to the compare script:
  `mise run frame -- --film ctry --ticks <t> --var DBG_ACTOR_PAINT=0,2`
  Copy them into `images/<film>-<tick>-actor-painter-production.png` and cite them from the journal.
- [ ] `git restore` the switch paths; `git status` must show `crates/` clean.

### Task 2.16: parity and the repin (`loop-rules.md` § After adopting)

- [ ] On the clean committed tree, run `mise run parity`.
  Every film's mean must equal the sweep's variant `2` exactly; otherwise the committed code is not what was swept, so stop and find out why.
- [ ] Run `mise run parity-repin -- --class lavapipe`.
  Commit `research/parity/expected/lavapipe.toml` alone, as `chore(parity): repin lavapipe expected scores for the actor painter (#1751)`.
  Any later `crates/` edit repeats this task.

### Task 2.17: current-truth docs and research notes (same PR, Directive 4)

- [ ] `docs/SPEC.md` § 2.1, after the ADR 0056 line: "In the parity look, inside an actor's shape that ADR 0056 does not rank, the CPU orders the triangles: display-list order, each `OP_SORT`'s branches in the order its facing flag picks; the depth buffer still orders the actor against everything else (ADR 0066)."
- [ ] `[I5]` Phase 2 gets one line: "In the parity look an actor's decals are painted at their list place in its painted draw, through the same biased pipeline, so the bias decides only ties with other objects (ADR 0066); the Modern and Diagnostic looks keep the pass above."
  The heading text is unchanged.
- [ ] `docs/ARCHITECTURE.md`: add ADR 0066 to the `crates/stunt-render/`, `crates/stunt-core/src/sod/` and `contracts/shape/mod.rs` rows.
  Add `paint.rs` to the `stunt-render` row's text if rows name modules.
- [ ] `site/guides/drawing.md` (lines 45-46): before "Everywhere else the nearer surface wins.", add one sentence.
  It says that in the look that copies the original, each moving model (aircraft, car) is painted the same way inside itself: its polygons and markings in the order the model lists them, with the part it draws first chosen by which way it faces, the way the original chooses; the depth buffer still decides which model or prop stands in front.
  Reread the whole guide for a claim this makes false (rule 5), including line 42's count of the places where the two renderers "part ways".
- [ ] `research/parity/drawing/render-model.md`:
  - **summary**: mention the actor painter; at most 200 characters.
  - **§ 1**: the depth-buffer paragraph names the exception.
  - **§ 2**:
    - The "Visibility order", "Sorting inside a shape" and "Decals inside a shape" rows: "Ours" now describes actor shapes in the parity look, and "Known divergence" moves to measured.
    - Cite the new journal entry with its `_Source:` line.
  - **§ 3**:
    - Near surfaces: rewrite "(#1736, a prototype not yet in the renderer)" and drop "Adopting it is an ADR for the owner".
    - Overhangs: `traintnl` 1189's panel is now drawn in the parity look; the overhang rule still holds for world decals.
  - **Ruled out**: narrow "A painter's renderer of our own" to the whole frame.
  - **Open questions**:
    - question 2: 3D actors are depth-tested against other objects and painted inside;
    - add the unbuilt stencil footprint case;
    - add `REJVEC`/`REJ2D` and off-tape faces;
    - add the unmeasured GPU cost.
- [ ] `research/parity/drawing/prop-shape-loss.md` § 2.3 ("Our VM still runs a `SORTON`'s inline branch first") and `research/playone-exe/sod-vm-facing.md` (line 28, "runs the inline branch first whatever the flag"): add that in the parity look, actor shapes take `SORT` in facing order (ADR 0066).
- [ ] `research/parity/aircraft/aircraft-shading.md` (line 123: "the fin, a later decal, paints over it") now holds for the Modern look only.
  Check the other hits of `rg -n "2410|1189|705" research/`.
- [ ] `research/render-perf/lavapipe-render-time.md` § 3: one line with the cost from Task 2.14, citing its journal entry.
- [ ] `mise run fix` (it regenerates `research/MAP.md`), `mise run verify-docs`, `mise run check`.
  Commit `docs(parity): record the actor painter in the render model and SPEC (#1751)`.

### Task 2.18: journal, README, review, PR

- [ ] `work/2026-12/1751_actor-painter-adoption/journal.md`: one entry per experiment (identity and cost; the sweep; the repin), each with Question, Method (commit and command), Result (figures, linking the sweep TOML and the ab CSVs and summaries), Verdict and Lives in.
- [ ] `README.md`: a Handoff section, and the `outcome` line, for example: "adopted: actor shapes painted in list order with facing-order SORT in the parity look (ADR 0066), reproducing #1736's figures; lavapipe repinned".
- [ ] Fresh review (rule 5): the reviewer reads the diff and the notes it cites.
  It checks each behavioural claim against the code and recomputes every quoted figure (using `judge --recheck` and the ab summaries).
  It rereads `site/guides/` pages that link to changed files (`rg -l 'render-model|SPEC|prop-shape-loss|sod-vm-facing|aircraft-shading' site/guides/`).
- [ ] `mise run pr-lint`, then push.
  Open the PR (`feat(render): paint actor shapes in list order in the parity look (#1751)`) with `Fixes #1751`.
  Under **Evidence**, give each film's sweep line, before and after, from the winner table, and link each committed picture at its commit (7-character hash).
  Give the identity and cost results.
  Say "check it on the GPU" for any film the sweep flagged so.
  End with the attribution line.
  Read the body back and fix rewritten links.
- [ ] Get a first review, then `mise run merge-bar -- <n>`.
  The PR touches no `docs/adr/` path, so arm it by the normal bar.
  The merged `Fixes #1751` closes the issue.
- [ ] Optional: file an `env:local-only` follow-up to time `intro` 2380-2440 on the GPU with `mise run ab -- --adapter gpu`.
  It is not a gate (the owner's decision).

## Stop rules

- If `equiv` does not read `same` against the prototype, the port differs.
  Diff the two binaries' frames with `mise run frame -- --var` at a differing tick, fix the port, and do not tune.
- If variant `2` misses the adoption rule, or falls below variant `1` past the noise floor, record it in the journal.
  Isolate which of the `Lit` refresh and the actor-only weld scope does it, with one more switch value.
  Ask the owner on #1751 before repinning.
- If `mise run parity` after the switch is removed does not equal variant `2`, do not repin.

## Notes for the implementer


- **Drift.**
  `git apply --check` of the prototype diff on `main` `8590c8e` passes with line offsets only (`contracts/shape/mod.rs` +1, `scene/film.rs` +4 and +5).
  Since `b8ca02b`, `crates/` changed only through #1755.
  `research/parity/expected/lavapipe.toml` was last repinned at #1739, before the prototype, so the sweep's variant `0` should equal the prototype's `0` frame for frame.
  If it does not, compare deltas instead, and lean on the ab identity check.
- **Conflict risk.**
  - Open PR #1740 (modern lamps) touches `pipeline.rs` and `scene_renderer.rs`.
  - Open PR #1607 rewrites `prop-shape-loss.md`, and open PR #1754 rewrites `aircraft-shading.md`; both are edited in Task 2.17.
  Merge `origin/main` before each push; never rebase a pushed branch.
- **A prototype side effect the plan chose not to keep.**
  The prototype's thread-local painted every shape's decode, so every non-sphere shape, world props and `OP_TAP` props included, lost its cross-polygon welds; only the ranks were stripped afterwards.
  Production splits welds only for actor shapes in the parity look.
  Switch value `1` reproduces the prototype's scope for the identity check, and the difference between `2` and `1` measures the effect.
  I expect it to be tiny: only coplanar, same-colour neighbours in one node weld today, and the only things that change are their floor bias and interior outlines.
- **Why `paint_actors` exists.**
  Painting the decode in every look would also unweld actor shapes in the Modern and Diagnostic looks: their outline quads and floor bias would change.
  The owner said those looks keep the depth buffer, so the plan keeps their geometry byte-identical.
  It costs a mechanical field at about ten construction sites.
- **SPEC § 4 wording.**
  It says "the single `decode_sod` entry point".
  `decode_sod_lit` and `decode_sod_posed` already exist beside it, and `decode_sod_painted` joins them.
  Consider "the `decode_sod` family" in the same PR if a reviewer objects.
- **Register tape staleness (not fixed here).**
  `LitLayout::refresh` does not compare `register_tape` either.
  The tape records raw vectors and no rotations, so it likely does not vary with the bank except through `BVGT` arm choice, which changes nodes and so uploads.
  This is unverified; if a test shows the tape varies at equal layout, file it separately, because it affects `IFVIS` gates in every look.
- **Exactness traps when porting.**
  - Keep `n` = 1 + the highest place among triangles, not the polygon count; trailing polygons without triangles can drop a `SORT` through the `end <= n` filter.
  - Keep ascending triangle number within a place, so the outline comes after the fill.
  - Keep the decal flag per slice, not per vertex.
  - Keep the paint draw in the base pass, returning in the decal pass.
- **The cost hypothesis may fail.**
  The painted pipeline writes no depth, so a close-up actor overdraws itself fully, and the depth-only pass doubles its vertex work.
  If the splice saves little in Task 2.13, the journal says so; the owner's decision does not depend on it.
- **Plan scope decisions I made:**
  - SPEC and notes go in PR 2, not PR 1.
  - The `Lit` fix ships in PR 2, judged as variant `2`.
  - Decal runs reuse `decal_pipeline`.
  - The new types derive no serde.
  - The fixture `synthetic_sort.sod` has a hand-computed layout of 114 bytes; verify the offsets against `vm_tests.rs`'s `38, 20` case when writing it.
