# Plan: consolidate procedural open-model generators under stunt-gen

Issue [#2627](https://github.com/neilsh/stunt-reel/issues/2627), tracker for moving all new procedural open-model work from legacy `open_model_gen` into `stunt-gen`.
Written 2026-12-14 at `main` `90848a8d`.
The governing decisions are [ADR 0069](../../../docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md), [ADR 0072](../../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md), and the open-model rules in [`docs/open-models/README.md`](../../../docs/open-models/README.md); the crate-level guide is [`crates/stunt-gen/README.md`](../../../crates/stunt-gen/README.md).
The first sub-issue ([#2628](https://github.com/neilsh/stunt-reel/issues/2628)) lands this documentation, files ADR 0072, soft-freezes `crates/stunt-core/src/world/open_model_gen/`, and seeds this plan; the remaining sub-issues are filed under #2627 and linked in the DAG below.

## Strategy

1. **Document and freeze the boundary first (#2628).**
   Record the principles in `crates/stunt-gen/README.md`, file [ADR 0072](../../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md), soft-freeze legacy `open_model_gen` in its module docs, and wire the boundary into `AGENTS.md`, `docs/ARCHITECTURE.md`, and `docs/open-models/README.md`.
   Enforce the soft freeze by review, not a shrink-only CI gate: bug fixes to existing legacy shapes remain allowed, while new generators and families go only to `stunt-gen` and `parts.toml`.
2. **Build the shared value API and geometry kernel (#2629, #2630, #2631, #2632, #2633, #2634).**
   Introduce `Box3`/`Frame`/`Layout`/`Detail`, `Colour`/`swatch`, and `prelude`; make `Model` composable with transforms, `Look::NightLit`, `Template::FIT`, and v1 `Joint`; expand the geometry kernel with checked profiles, extrusion, paths, beams, sloped slabs, and arch/channel builders; deduplicate template registration and tests; and add the cross-crate exact placement, night-face, pose-joints, serialization, and pack-gate contracts.
   Caller-driven `loft`/`revolve`/`sweep` waits for its needs-plan issue (#2634) anchored to the first curved or organic family.
3. **Retrofit reusable parts and add the flat-tile composer (#2635, #2636).**
   Add the 2D layered `Canvas` for flat ground tiles, then move existing `parts/*` onto `Box3`, `Colour`, `Model`, `FaceFrame`, and `prelude::*` so one part vocabulary serves trees, buildings, and future families.
4. **Prove the stack on one family, then finish the template move (#2637, #2638).**
   Port one reconciled open-model family into `stunt-gen`, proving part reuse across at least two `kind` variants and exercising the Legacy Deletion Pack-Compatibility Checklist; after that, move `tree`, `building`, and `building_kind` under `src/templates/` and remove remaining legacy idioms and compatibility shims.
5. **Delete legacy families in family-sized slices only after pack compatibility is verified.**
   Each deletion replaces the family's rows with `[[template]]` rows in `data/open/packs/parts.toml`, proves the checklist below across the affected pack orders, and removes the legacy dispatcher entries in the same family-sized PR.

## Target `stunt-gen` architecture

The target crate stays pure: no I/O, no clock, no globals, and a mesh is a function of its row, its box, and its triangle budget.
The public surface is organized around value types and composable verbs:

- **`space.rs`**: one `Axis` enum, checked `Box3` (rejecting non-finite or inverted bounds), `Frame` for rigid/reflected transforms (degrees for user-facing rotations), `Layout` combinators (`grid`, `ring`, `line`), `Detail`/`DetailTier`, `Side`, `BoxFace`, and `FaceFrame`.
- **`colour.rs` and `swatch`**: plain `Colour([u8; 3])` with `#rrggbb` deserialization, tonal helpers, and island-safe swatch constants tested against `PALETTE_BAR` and the blue-snap rule.
- **`prelude.rs` and `lib.rs`**: one ergonomic import surface for templates and parts.
- **`profile.rs` and `space::Path`**: checked 2D simple polygons with ear-clipped triangulation, borrowed path sampling, and `station_frames` for placing parts along a path.
- **`solid.rs`**: closed outward-wound solids, checked `Profile` extrusion, `beam`, `sloped_slab`, arch/channel builders, and caller-driven `loft`/`revolve`/`sweep` (deferred to #2634); every constructor documents closedness, winding, and cap behavior.
- **`model.rs`**: `Model` as a composable assembly with fluent transforms (`translate`, `at`, `scale`, `fit`, `yaw_deg`, `rotate_deg`, `apply`, `mirror`, `mirror_and_merge`), budget-checked `try_add`, `place`/`place_each`, `add_joint`, `Look::NightLit`, `FitMode::{Stretch, Exact}`, and disjoint `MeshPart` emission.
- **`template.rs`**: `Template { NAME, FLOOR, Params, build, check }`, `Template::FIT`, `Site` accessors (`box3`, `detail`, `budget`, `rng`), one `Budget` ledger, and `register_templates!` as the single registry source.
- **`parts/*`**: plain functions from `Box3`/`FaceFrame` and `Colour` to `Model` (or a small typed part struct such as `RoofModel` when exposing attachment frames), covering wall, roof, bands, front, text, symbol, ramp, sawtooth, stilts, tiers, and tone helpers migrated into `Colour` methods.
- **`canvas.rs`**: metre-scale 2D layered `Canvas` for flat ground, road, runway, and marking tiles (`+Y` one-sided triangles, `0.3 m` lamps, non-overlapping convex pieces, no coplanar overlap).
- **`templates/`**: `tree`, `building`, and `building_kind` templates moved under `src/templates/` with `pub use` compatibility paths during transition.
- **`testing.rs`**: `#[cfg(test)]` shared invariant harness (`check_template`) covering direct and serialized paths across seeds, box aspect ratios, budgets, fallible checks, grounding, fill/containment, determinism, valid `parts` ranges, and night-face/color-normal alignment.

Cross-crate contracts sit in `stunt-core` and `stunt-scene` rather than in `stunt-gen`:

- **`OpenModelMesh::exact_bounds`**: `#[cfg_attr(feature = "serde", serde(default))]`, false by default; an intrinsic unstretched floor-centred placement contract independent of `[pack] keep_orientation`, with `box_fit` and `fitted` supporting partial and flat ground tiles.
- **Night-lit faces**: `build_template` preserves `is_night_face` entries (`213`/`214`) through palette snapping and island recolouring, keeping `corner_colours`/`corner_normals` aligned.
- **Joints**: `stunt-gen` emits v1 single-joint rigid/uniformly-scaled sub-parts as disjoint `MeshPart`s; `pose_joints` rotates both `normal` and `smooth_normal`; `merge`/`compose_masses` rejects jointed inputs instead of stripping joints; `OpenModelMesh::fitted` remains documented as a static snapshot.
- **Pack gates**: `parts_gates`, `axis_gates`, `prop_assets`, and serialization/handoff tests cover exact-bounds local frames, flat tiles, night-lit faces, and jointed meshes.

The data flow remains: a `[[template]]` row in `data/open/packs/parts.toml` -> `stunt_scene::prop_assets::build_template` -> `stunt_gen::build_row` -> `Template::build` into `Model` -> `Model::finish` / `finish_with` -> `OpenModelMesh` -> snapping/recolouring -> placement and `pose_joints`.

## Codebase audit findings (6)

1. **Two incompatible procedural stacks.**
   `crates/stunt-core/src/world/open_model_gen/` holds 22,602 lines across 31 Rust files of unit-box, string-dispatched generators inside `stunt-core` (untrusted-byte lints and heavier `dev` rebuilds), while `crates/stunt-gen/` holds 8,149 lines across 23 `src/` files of pure metre/true-sRGB templates backing `data/open/packs/parts.toml`.
2. **Duplicated foundations and type drift inside `stunt-gen`.**
   `Axis` is declared separately in `solid.rs` and `building.rs`, `parts/tone.rs` exposes free-function colour helpers, `template.rs` carries `#rrggbb` serde adapters, and templates thread raw `[f32; 4]` rects plus local `Site`/`Budget` plumbing instead of shared `Box3`/`Colour`/`Detail` types.
3. **Manual template registry and duplicated test harness.**
   Adding a template requires editing `TEMPLATES`, `build_row`, and `check_row` by hand in `template.rs`, and `tree.rs`, `building.rs`, and `building_kind/` maintain separate ad-hoc unit tests that duplicate box-fill, grounding, budget, and determinism checks unevenly (leaving gaps in `building.rs` and `building_kind/`) instead of sharing one invariant harness.
4. **Legacy geometry worth lifting is trapped in unit-box/dispatcher code.**
   `open_model_gen/geometry.rs` has ear-clipping profile triangulation, `Path` station sampling, and extrude/beam/sloped-slab blocks, while `open_model_gen/flat_plan/mod.rs`'s `Canvas::polygon` splits polygons with star-fanning (`star_pieces`) and unit-square sliver assumptions; none of this is typed or reusable in metres from `stunt-gen` yet.
5. **Existing `stunt-gen/src/parts/*` is partial and on the old contract.**
   `parts/ramp.rs`, `parts/sawtooth.rs`, `parts/stilts.rs`, and `parts/tiers.rs` have zero production callers, and the called modules (`bands`, `front`, `roof`, `wall`, `symbol`, `text`, `tone`) trade in `Vec<(Solid, [u8; 3])>`, `Vec<Piece>`/`Vec<Patch>`, `[f32; 4]` rects, and raw `[u8; 3]` colours rather than `Box3`/`Colour`/`Model` values.
6. **Cross-crate contracts block flat, night-lit, and jointed templates.**
   `OpenModelMesh` has `MeshPart` and `keep_orientation` but no intrinsic `exact_bounds` field, `build_template` snaps and recolours every palette entry without preserving `is_night_face` (`213`/`214`), `pose_joints` does not rotate `smooth_normal`, and `stunt-gen` lacks `FitMode::Exact`, `Look::NightLit`, and v1 `Joint` emission.

## Legacy Deletion Pack-Compatibility Checklist

Run every item for the affected prop ids and pack orders before removing any legacy generator or dispatcher entry from `open_model_gen`:

- [ ] Author the replacement `[[template]]` row(s) in `data/open/packs/parts.toml` in final box orientation (`yaw = 0` or `2`), never relying on legacy odd `yaw` values.
- [ ] Verify `dress` and `split` behavior both when `parts` wins and when `generated` wins, including any affected scene shapes that stand on a mesh face.
- [ ] Verify default, `parts`, `generated`, and every affected alternate pack order (including `kenney` before `generated` where `split` rows are involved).
- [ ] Run pack gate tests (`parts_gates`, `axis_gates`), open-model shape tests, and any affected `data/open/props/*.toml` or `data/open/rules/*.toml` checks.
- [ ] Update `GENERATORS`, generator-name tables, `data/open/rules/square-meshes.toml`, and square-mesh/axis tie-gate allowlists for removed names and retired tie entries.
- [ ] Check odd `yaw` rows and orientation-sensitive props against the replacement rows in final orientation.
- [ ] Generate `mise run prop-sheet`, `mise run open-model-stills`, and film frames where films show the shape; refresh or record per-row blind grades and waivers per `docs/open-models/README.md`.
- [ ] Run `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate` and report load/bytes changes where the migration affects them.
- [ ] Delete the legacy family in one family-sized slice only after the replacement rows cover every affected id, and leave no dead dispatcher entries, generator names, or allowlist rows behind.

## Filed issue DAG

All sub-issues are linked under parent [#2627](https://github.com/neilsh/stunt-reel/issues/2627):

| Step | Issue | Scope | Blocked by | State / notes |
|---:|---|---|---|---|
| #1 | [#2628](https://github.com/neilsh/stunt-reel/issues/2628) | Docs, ADR 0072, soft-freeze `open_model_gen`, seed work folder | — | `status:in-progress` on this branch |
| #2 | [#2629](https://github.com/neilsh/stunt-reel/issues/2629) | `space` (`Box3`, `Frame`, `Layout`, `Detail`), `colour`/`swatch`, `Site`, `prelude` | — | `status:ready-for-agent` |
| #3a | [#2630](https://github.com/neilsh/stunt-reel/issues/2630) | Composable `Model`, transforms, `Look::NightLit`, `Template::FIT`, v1 `Joint` | #2629 | `status:ready-for-agent` |
| #4 | [#2631](https://github.com/neilsh/stunt-reel/issues/2631) | Geometry kernel: `Profile`, `extrude`, `Path`, `beam`, `sloped_slab`, arch/channel | #2629 | `status:ready-for-agent` |
| #3b | [#2632](https://github.com/neilsh/stunt-reel/issues/2632) | Cross-crate `Exact` placement, flat/night gates, `pose_joints` smooth normals, serialization | #2630 | `status:ready-for-agent` |
| #6 | [#2633](https://github.com/neilsh/stunt-reel/issues/2633) | `register_templates!` and shared `testing` invariant harness | #2630 | `status:ready-for-agent` |
| #10 | [#2634](https://github.com/neilsh/stunt-reel/issues/2634) | Caller-driven `Solid::loft`, `revolve`, `sweep` | #2631 | `status:needs-plan` |
| #5 | [#2635](https://github.com/neilsh/stunt-reel/issues/2635) | 2D layered `Canvas` for flat ground tiles | #2632, #2631 | `status:ready-for-agent` |
| #7 | [#2636](https://github.com/neilsh/stunt-reel/issues/2636) | Retrofit existing `parts/*` onto `Box3`, `Colour`, `Model` | #2632, #2631, #2633 | `status:ready-for-agent` |
| #8 | [#2637](https://github.com/neilsh/stunt-reel/issues/2637) | Pilot migration of one reconciled family and reusable part extraction | #2632, #2631, #2633, #2636 (add #2635 if flat tiles) | `status:needs-plan` |
| #9 | [#2638](https://github.com/neilsh/stunt-reel/issues/2638) | Retrofit and move `tree`, `building`, `building_kind` under `src/templates/` | #2636, #2637 | `status:ready-for-agent` |

Dependency waves:

- Wave 0: #2628, #2629.
- Wave 1: #2630 and #2631 (after #2629).
- Wave 2: #2632 and #2633 (after #2630); #2634 (after #2631).
- Wave 3: #2635 (after #2632, #2631); #2636 (after #2632, #2631, #2633).
- Wave 4: #2637 (after #2632, #2631, #2633, #2636).
- Wave 5: #2638 (after #2636, #2637).
