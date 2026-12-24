# Open models out of the decoder plan

Base `2c6a83e`.
Files under `crates/stunt-core/src/world/open_*` hold 28,377 of the crate's 69,561 lines, tests included: about 41%.
Slice 1 is specified in full and was tried.
Slice 3 needs a short design trial of its own, and slice 4 needs Neil's approval of an ADR.

## What the trials showed

- **World-source enum:** compiled for the whole workspace, and the tests of `stunt-core`, `stunt-scene`, `stunt-gltf`, `stunt-cli` and `stunt-player-wasm` passed.
  It touched 8 files, about 168 lines added and 134 removed.
- **Crate move:** copying the `open_*` modules to a scratch crate compiled once six private items were public: `FLAGS_UNSHADED`, `IDENTITY_MATRIX`, `UP`, `WORLD_EXTENT` and `push_mesh_node` in `world::mesh`, and `sod::push_dot`.
  `hexahedron`'s `pub(in crate::world)` path also had to change.
  The modules' own tests, and core without them, were not tried.
- So the hard part is not what open models need from core.
  It is where core calls open models, listed in slice 3.

## Slice 1: one enum for where the world comes from

`model-tier: medium`.
Blocked by: none.

Today [`SceneInputs`](../../../crates/stunt-core/src/scene/film.rs) carries `open_models` beside `map`, `scenery`, `scenery_detail`, `open_model_scenery` and `open_hills`, and its docs say that the first makes the others ignored.
Make that a type:

```rust
pub struct SceneInputs<'a> {
    pub film: &'a [u8],
    pub shapes: Option<ShapeSource<'a>>,
    pub anchors: Option<&'a [u8]>,
    pub world: WorldSource<'a>,
    pub paint_actors: bool,
    pub open_model_props: Option<&'a [PropOpenModel]>,
}

/// Where a film scene's world comes from.
pub enum WorldSource<'a> {
    /// The game's island, placed by its map and scenery tree.
    Placed(PlacedIsland<'a>),
    /// The clean-room island, built from its features alone.
    Features(&'a IslandFeatures),
}

pub struct PlacedIsland<'a> {
    pub map: Option<&'a [u8]>,
    pub scenery: Option<SceneryTree<'a>>,
    pub scenery_detail: u8,
    pub models: &'a [PropOpenModel],
    pub hills: &'a [OpenHill],
}
```

- Both types derive `Clone, Copy, Debug`.
  `PlacedIsland::default()` is empty with `scenery_detail: 1`, and `WorldSource::default()` is `Placed` of it.
- `models` replaces `open_model_scenery` and `hills` replaces `open_hills`; move each field's doc comment with it.
- `anchors` stays outside the enum: shape decoding reads it whatever the world is.
- In `film.rs`, a private `SceneInputs::placed()` returns the island, or the default for `Features`.
  The `windowed` test in `load_with_detail_source` becomes `matches!(inputs.world, WorldSource::Placed(_))`.
- `scene/mod.rs` re-exports both types.
- [`assemble.rs`](../../../crates/stunt-scene/src/assemble.rs): no kit and an open model gives `Features(&open_model.features)`; anything else gives `Placed`.
- `crates/stunt-player-wasm/src/film.rs`: `inputs()` takes `scenery_detail` as a parameter, because two callers override it today with `..self.inputs(…)`.
- Fix the literals in the tests: `scene_test.rs` and `scene_detail_test.rs` in stunt-core, `export_test.rs` and `gltf_import_test.rs` in stunt-gltf.

One reading changes: with `Features`, the scenery tree no longer helps choose which `.RES` shapes load.
The CLI gives `assemble` an empty island there today (`crates/stunt-cli/src/scene/mod.rs`) and the web player always sets `kit`, so no caller shows a difference.

**Proof:** the five crates' tests above pass with only literals edited; `mise run open-model-stills` on `main` and on the branch gives byte-identical images (it needs the kit and the reference films from the data root; without them, say so in the PR); `mise run check`.
**Conflicts:** `film.rs` and the web player's `film.rs` are busy.
The PR is small, so rebase late and land fast.

## Slice 2: stand-in models only without a shape source

`model-tier: medium`.
Blocked by: slice 1.
Optional.

`PlacedIsland::models` is read only when `shapes` is `None`, which is the one invalid mix slice 1 leaves.
Do it only if slice 3's trial keeps the field; the stand-in trait below may remove it.
Not tried.

## Slice 3: stop core calling open models

`model-tier: heavy`.
Blocked by: slice 1.
Start with a trial and add `plan-stand-ins.md` here before writing the PR; it may split into two.

What calls them today:

| Caller | Uses |
|---|---|
| `scene/film.rs` | `fill_open_model_shapes`, `grounded_open_shape`, `car_roads`, `build_open_model_world`, `drop_town_roads`, `open_actor_shape`, `open_model_sprite_extent`, `generator_mesh("wireframe")` |
| `scene/detail.rs`, `world/assemble.rs`, `world/tap_props.rs` | `open_hills`, drawn with `open_model_shape` |
| `sod/bank.rs` | `snorm8`; move it to a core module |
| `scene/shapes.rs`, `scene/spinner.rs` and `scene/film.rs` tests | Open models as sample data; build the shape by hand, or move the test with the open models |

The recommended shape, to be proved by the trial:

- A small trait in core that answers "what stands in for this shape id" for an actor, a placed prop and a tapped hill, returning a decoded shape.
  The open-model side implements it.
  It must stay lazy: only missing shapes are built today.
- `stunt-scene` builds the features world and passes it in already built, as `WorldFrom::Resident` allows for a decoded world.
  The hazard is `materials.adopt(&mut world.ir)`, which now runs inside the load, so the material order must not change.
- `car_roads`, `drop_town_roads` and the points lots stay clear of are read from the film's timeline, so they move with the build.
- The trial also drafts the ADR that slice 4 needs, so that slice 4 only moves files.

**Done when** `rg 'open_(model|hill)|OpenModel|OpenHill|IslandFeatures|PropClass|PlaneKind' crates/stunt-core/src` finds nothing outside `world/open_*`, `world/mod.rs` and the trait.
This renames or removes `SceneInputs::open_model_props`, the `PlacedIsland` fields and `WorldInputs::open_hills`.
**Proof:** as slice 1, plus `mise run open-model-budget -- --wasm` against a base saved on `main`.

## Slice 4: move the modules to their own crate

`model-tier: medium`.
Blocked by: slice 3, #3260 slices 1 to 4, and Neil's approval of the ADR.

- New crate, suggested name `stunt-open-models`, above `stunt-core` and below `stunt-gen`, holding `world/open_*`.
- Make the six items above public, or pass them another way if the core API should not grow.
- Land the ADR drafted in slice 3, which amends [ADR 0072](../../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md).
  That ADR turned down a `stunt-gen::legacy` module so that agents reading stunt-gen do not load legacy code.
  A separate crate keeps that property.
- Core cannot re-export a crate above it, so every crate that uses open models changes its imports, `stunt-gen`, `stunt-scene`, `stunt-cli`, `stunt-player-wasm` and `stunt-plane-wasm` among them.
- Carry the `serde` feature over, and give the crate the `opt-level = 1` dev profile that `stunt-core` has.
- Add the crate wherever crates are listed: its dependencies in `dependencies.toml` and `tests/test_dependency_admissions.py`; `GPU_INPUTS` in `python/scripts/gate.py` if the GPU tests use it; the path filters of `.github/workflows/open-model-budget.yml` and `pages.yml`; `DRAWING` and `MODELS` in `pr_sections.py`; `docs/development.md`'s crate table and `docs/SPEC.md`'s crate layering.
- Update what names the old paths: `python/scripts/open_model_audit.py`, `pr_sections.py`, `letter_glbs.py`, `runway_glyphs.py`, `tests/test_open_props.py`, `tests/test_open_model_audit.py`, `Cargo.toml`'s comment, `NOTICE.md`, `GLOSSARY.md`, `data/open/props/README.md`, `docs/ARCHITECTURE.md`, `docs/open-models/README.md`, `docs/howto/blind-grade-open-models.md`, `docs/agents/triage-labels.md` and `.claude/agents/reviewer.md`.
  Find the rest with `rg --hidden 'world/open_|open_model_gen' --glob '!work/**'`.

**Proof:** as slice 3; the moved tests keep their count.
**Conflicts:** it moves files that open-model work edits, so pause #3260's redraw slices while it is open.

## Decisions

| Question | Options | Taken |
|---|---|---|
| First step | enum; or straight to the crate | Enum: small, tried and useful alone |
| Where legacy code goes | new crate; `stunt-gen`; stay behind the trait | New crate. **Needs Neil**, through the ADR. If he declines, stop after slice 3, which already gives the decoder its boundary |
| Order against #3260 | move first; delete first | Delete first, so that less code moves |
