# New procedural open models consolidate in stunt-gen

## Status

accepted 2026-12-23 (proposed 2026-12-14 alongside the [consolidation plan](../../work/2026-12/2627_stunt-gen-consolidation/plan.md)); the owner accepted it in the project thread, together with the ground-mark amendment of [#3047](https://github.com/neilsh/stunt-reel/issues/3047).
It amends [ADR 0069](0069-open-models-draw-from-an-ordered-list-of-shape-packs.md)'s static-only pack expectation by permitting v1 articulated moving joints (`MeshJoint`) and intrinsic exact-bounds placement for models built from `[[recipe]]` rows.

Amended 2026-12-17 (Neil): the soft-freeze allowance for "bug fixes to existing legacy shapes" is narrowed to the rebinding and narrow-defect-fix rule in the first Decision bullet.
This supersedes the #2514 D2 note that the other 20 audit-fix families (the "rest" issues in #2514's plan) are fixed in their existing Rust generators.

Amended 2026-12-22 (Neil): asked whether the flat roads in the frozen code may be marked where they stand, he chose "Yes, allow ground marks there" ([#3047](https://github.com/neilsh/stunt-reel/issues/3047#issuecomment-7969055542)).
The first Decision bullet now allows a third kind of change, a ground mark.

Amended 2026-12-24 (Neil): asked "Allow night glow on the control tower's old code?", Neil chose "Yes, allow night glow there" ([#3428](https://github.com/neilsh/stunt-reel/issues/3428#issuecomment-8031926163)).
The first Decision bullet now allows a fourth kind of change, a night-gated glow.

Amended 2026-12-25 (Neil): the planes are `stunt-gen` `plane` recipe rows ([#3621](https://github.com/neilsh/stunt-reel/issues/3621)).
Asked whether plane rows keep sizes, Neil answered "Let's keep sizes in rows for now" ([Neil's answer](https://github.com/neilsh/stunt-reel/issues/3621#issuecomment-8080330272)), so a `plane` row may give sizes and places, as shares of its box or of a host part, chosen by eye.

Amended 2026-12-26 (Neil): `Recipe::FIT` now defaults to `FitMode::Exact` ([#3556](https://github.com/neilsh/stunt-reel/issues/3556)), so `stunt-gen` recipes build with `exact_bounds = true` unless they explicitly opt out; `OpenModelMesh::exact_bounds` itself remains `false` by default.

## Context

Non-plane procedural open-model generators are split between the legacy unit-box string dispatcher in `crates/stunt-core/src/world/open_model_gen/` (22,602 lines across 31 files at `90848a8d`, plus sibling `open_model_vehicle.rs` and `open_model_person.rs`) and the pure recipe crate `crates/stunt-gen/` (8,149 lines across 23 files under `src/` at `90848a8d`) that backs `data/open/packs/stunt-gen.toml`.
Keeping legacy `open_model_gen` active for new work leaves geometry duplicated inside `stunt-core` (where untrusted-byte lints apply and `dev` rebuilds are heavier), spreads reusable parts across incompatible unit-box vs. metre conventions, and bypasses `stunt-gen.toml`'s parameterized, budget-aware model loading.
At the same time, moving 22k lines of legacy `open_model_gen` code directly into `crates/stunt-gen/` would pollute agent context with old idioms, and flat ground tiles plus articulated shapes require `OpenModelMesh` placement and joint contracts that the initial pack-row amendment in ADR 0069 left out.

## Decision

* **Consolidate all new procedural models and parts in `stunt-gen`.**
  All new procedural open-model families, recipes, and reusable parts live in `crates/stunt-gen/` and ship as `[[recipe]]` rows in the `stunt-gen` pack, `data/open/packs/stunt-gen/<recipe>.toml` (one file per recipe since #2782).
  `crates/stunt-core/src/world/open_model_gen/` (with `open_model_vehicle.rs` and `open_model_person.rs`) is soft-frozen, enforced by review rather than a shrink-only CI gate.
  Any new or changed model shape for an open-model row, including a geometry fix to a shape a legacy generator already draws, is a `stunt-gen` recipe.
  The legacy code keeps only four kinds of change: a data-only rebinding of a `data/open/props/` row to a generator name that already exists, a narrow defect fix that leaves every other user of that generator unchanged, a ground mark (`GroundKind`) on faces a legacy generator already paints, changing no geometry, colour or row, and a night-gated glow (`EmissiveMaterial::night`) on faces a legacy generator already paints, changing no geometry, colour or row, and no day frame.
  A `plane` recipe row may give sizes and places, as shares of its box or of a host part, chosen by eye, where other recipe rows name a kind and the recipe decides the sizes (amended 2026-12-25 for [#3621](https://github.com/neilsh/stunt-reel/issues/3621)).
* **Keep legacy code out of `stunt-gen` and gate deletions on pack compatibility.**
  Legacy generators remain in `open_model_gen` until superseded by `stunt-gen` pack recipes and deleted in family-sized slices after passing the [Legacy Deletion Pack-Compatibility Checklist](../../work/2026-12/2627_stunt-gen-consolidation/plan.md#legacy-deletion-pack-compatibility-checklist) across `generated`, `stunt-gen`, default, and affected alternate pack orders (including `split`, `dress`, odd `yaw`, and axis tie-gate allowlists).
* **Follow a `sand3d`-inspired, idiomatic Rust value API with explicit non-goals.**
  `stunt-gen` adopts a `sand3d`-inspired composable vocabulary (`Profile`, `extrude`, `mirror`, `joint`, `facets`/generation-time `Detail`) paired with Rust value types and structural builders (`Box3`, `Frame`, `Layout`, `beam`, `sloped_slab`), using plain Rust structs, enums, inherent methods, a single `Budget` ledger, `[I1]` metres/`y`-up coordinates, and degree-based rotation APIs.
  String-keyed scene graphs, implicit global/thread-local `facets` state, post-process mesh decimation, and 3D boolean CSG (`hole`, `pocket`, `fillet`) are excluded by design; reusable clean parts take precedence over bit-identical output matching legacy generators or earlier baseline digests.
* **Extend `OpenModelMesh` for exact-bounds placement, night-lit faces, and v1 joints.**
  `OpenModelMesh::exact_bounds` (`#[cfg_attr(feature = "serde", serde(default))]`, false by default) declares an intrinsic unstretched floor-centred placement contract independent of `[pack] keep_orientation`, supporting partial and flat ground tiles built via `Canvas`.
  `Recipe::FIT` defaults to `FitMode::Exact`, so `stunt-gen` recipes set `exact_bounds = true` unless they explicitly opt out; `OpenModelMesh::exact_bounds` itself remains `false` by default (including `FitMode::Stretch` rows and `Model::finish`).
  `build_recipe` preserves night-lit palette entries (`is_night_face`, `Look::NightLit`) through snapping and island recolouring, and `stunt-gen` + `pose_joints` support v1 single-joint rigid/uniformly-scaled moving joints (`MeshJoint`).

## Considered options

* **Continue writing generators in `crates/stunt-core/src/world/open_model_gen/`.**
  Avoids extending `stunt-gen` with 2D ground canvases, exact placement, and joints, but keeps splitting procedural investment across two incompatible stacks inside `stunt-core`.
* **Move `open_model_gen` into a `stunt-gen::legacy` module immediately.**
  Removes generator code from `stunt-core`, but brings 22k lines of unit-box string-dispatched patterns into `crates/stunt-gen/`, hurting agent context efficiency and blurring idioms.
* **Add a shrink-only CI check forbidding edits to `open_model_gen`.**
  Prevents accidental additions mechanically, but blocks the rebinding, narrow defect fixes, ground marks and night glows the soft-freeze still allows and creates friction when cleaning up shared legacy helpers.

## Consequences

* `crates/stunt-gen/` stays small, idiomatic, and self-documented in `crates/stunt-gen/README.md` while growing into the primary long-term procedural prop-model crate.
  The aircraft planes moved from `generated` to `stunt-gen` `plane` recipe rows by the separate decision of 2026-12-25 (#3621).
* Flat ground tiles (`Canvas`), night-lit control towers, and single-joint vehicles/windmills/buildings can migrate into the `stunt-gen` pack without dropping runtime capabilities.
* Contributors and coding agents follow a single written boundary enforced in review and linked from `AGENTS.md`, `docs/ARCHITECTURE.md`, and `docs/open-models/README.md`.
