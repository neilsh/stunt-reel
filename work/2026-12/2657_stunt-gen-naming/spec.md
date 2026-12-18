# Open-model naming convention for `stunt-gen` and its pack schema

Status: draft specification for [issue #2657](https://github.com/neilsh/stunt-reel/issues/2657), part of [#2627](https://github.com/neilsh/stunt-reel/issues/2627).
Conventions settled in the 2026-12 grill interviews (see § 5); `#2576` merged at `6770fac2`, and this change lands after it with the refreshed inventory below.

## 1. Context and current overload map

`crates/stunt-gen/` and the open-model pack loader currently overload `part` / `parts` across six distinct meanings and use `template` for both a whole-prop builder and its pack row.
This spec retires the public, pack-schema and out-of-crate uses of `part` / `parts` outside the reusable helper modules (remaining local names and prose inside `stunt-gen` are mapped for cleanup below), adopts **`Recipe`** for the whole-prop builder and **`[[recipe]]`** for its pack row, aligns the remaining vocabulary with [`sand3d`](https://github.com/Sandflow-ai/sand3d/blob/main/docs/api.md) where it fits Rust and `[I1]`/`[I3]`, and maps every current symbol and file path to its target before `#2330` (18 legacy bridge/structure rows) and the remaining [`open_model_gen`](../../../crates/stunt-core/src/world/open_model_gen/mod.rs) migration land.

### Overloads of `part` / `parts`

| # | Current meaning | Current locations | In scope? |
|---|---|---|---|
| 1 | **Whole-prop procedural shape pack** (234 whole-prop rows, zero parts) | [`data/open/packs/parts.toml`](../../../data/open/packs/stunt-gen/pack.toml), `PackOrder::DEFAULT` in [`packs/mod.rs`](../../../crates/stunt-scene/src/packs/mod.rs), [`parts_gates.rs`](../../../crates/stunt-scene/src/packs/stunt_gen_gates.rs), `DEFAULT_PACKS` in [`prop_sheet.py`](../../../python/scripts/prop_sheet.py), CLI `--packs parts`, web player `stunt-reel-player-packs` in [`main.ts`](../../../site/src/player/main.ts) with `readPacks` in [`packs.ts`](../../../site/src/player/packs.ts), [ADR 0069](../../../docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md), [ADR 0072](../../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md) | Yes — rename to `stunt-gen` |
| 2 | **Reusable sub-builders** (`Box3`/`FaceFrame`/`Colour` -> `Model`, `RoofModel`, `Vec<Patch>`, or `Vec<FaceFrame>`) | [`crates/stunt-gen/src/parts/mod.rs`](../../../crates/stunt-gen/src/parts/mod.rs) (`bands`, `curved_band`, `front`, `ramp`, `roof`, `sawtooth`, `stilts`, `symbol`, `text`, `tiers`, `wall`; zero imports outside `crates/stunt-gen/`) | Yes — keep `parts` exclusively here |
| 3 | **Placed shaded `Solid` inside `Model`** | Private `struct Part { solid, rgb, look }`, `Model::parts: Vec<Part>`, and `JointSpan::part_range` in [`model.rs`](../../../crates/stunt-gen/src/model.rs) | Yes — rename to `ShadedSolid` / `solids` / `solid_range` |
| 4 | **Composable sub-`Model` argument** | `Model::{try_add, place, place_each, add_joint}` taking `part: Self` / `&Self` in [`model.rs`](../../../crates/stunt-gen/src/model.rs) (while `Model::push` takes `other: Self`) | Yes — rename the four arguments to `child`; `push` keeps `other` as the raw merge |
| 5 | **Articulated moving triangle range on `OpenModelMesh`** | [`OpenModelMesh::parts: Vec<MeshPart>`](../../../crates/stunt-core/src/world/open_model.rs) (`{ triangles, pivot, axis, operand }`), where static props have `mesh.parts.is_empty()` ([`reject_jointed`](../../../crates/stunt-scene/src/prop_assets.rs)) | Yes — rename to `MeshJoint` / `joints` |
| 6 | **Out-of-crate uses** | `CompositeRow::parts: Vec<CompositePart>` in [`prop_assets.rs`](../../../crates/stunt-scene/src/prop_assets.rs) (`picks.toml`/`kenney.toml`); `PlaneGeometry::parts()` and `PlaneMesh::parts` in [`stunt-plane-wasm`](../../../crates/stunt-plane-wasm/src/lib.rs) and the [plane toy](../../../site/src/toys/plane/main.ts); `PackCredit.parts: list[Part]` in [`open_assets.py`](../../../python/stunt_reel/open_assets.py) and the [credits page](../../../site/src/pages/player/credits.astro) | Yes — rename to `CompositePlacement` / `placements`, `joints()`, and `CreditEntry` / `entries` |

### `template` roles and TOML stutter

| Role | Current locations | Count / state |
|---|---|---|
| **Whole-prop builder trait and modules** | `pub trait Template`, `TEMPLATES`, `register_templates!`, `build_row`, `check_row` in [`template.rs`](../../../crates/stunt-gen/src/recipe.rs); [`recipes/mod.rs`](../../../crates/stunt-gen/src/recipes/mod.rs) (`tree`, `building`, `channel`, `monument`, `ramp`, `bin`, `wall`, `arched_bridge`); [`testing.rs`](../../../crates/stunt-gen/src/testing.rs) (`TemplateCase`, `check_template`) | After `#2576` (merged at `6770fac2`): 8 recipes; `building` keeps `masses.rs` as an internal design and adds `variants.rs` |
| **Pack TOML row binding a prop `id` to a builder** | `[[template]]` header with `template = "..."` field in [`data/open/packs/parts.toml`](../../../data/open/packs/stunt-gen/pack.toml); `PackFile::template: Vec<TemplateRow>` and `Resolved::Template` in [`prop_assets.rs`](../../../crates/stunt-scene/src/prop_assets.rs) and [`packs/mod.rs`](../../../crates/stunt-scene/src/packs/mod.rs); Python readers in [`open_coverage.py`](../../../python/stunt_reel/open_coverage.py), [`open_assets.py`](../../../python/stunt_reel/open_assets.py), and [`prop_sheet.py`](../../../python/scripts/prop_sheet.py) | 234 rows (`134 tree`, `90 building`, `4 channel`, `2 arched_bridge`, `1 each wall, monument, ramp, bin`) |
| **sand3d's own bake templates** | `assets/packs/sand3d/templates/<family>.py`, [`write-a-sand3d-family-template.md`](../../../docs/howto/write-a-sand3d-family-template.md), `sand3d_rows.py` | Not renamed; `template` stays sand3d's word for its Python bake scripts |

### Collision traps (reserved repository terms)

The names below already have distinct meanings in the codebase and must not be reused for `stunt-gen` packs, recipes, or parts:

- `kind`: Parameter discriminator inside `params = { kind = "..." }` (`building::Kind`, `arched_bridge::Kind`, [open-models README](../../../docs/open-models/README.md)).
- `family`: Domain prop cohort (`Prop.family` from `prop.class` in [`prop_sheet.py`](../../../python/scripts/prop_sheet.py), "one family first"); one family can span recipes, and one recipe can cover part of a family (`arched_bridge` covers 2 rows of `#2330`). The trait doc's old phrase "a family of models" is replaced with "a recipe for a whole prop".
- `generator` / `generated`: Legacy unit-box string-dispatched generators in [`open_model_gen`](../../../crates/stunt-core/src/world/open_model_gen/mod.rs), `[[prop]]` rows in `data/open/props/*.toml`, and the built-in `generated` pack. `Generator` is rejected while legacy lives; it could only be reconsidered once `open_model_gen` and the `generated` pack (or its planes/sprites/flats fallback) are gone.
- `assembly`: Film scene assembly in public [`stunt_scene::assemble`](../../../crates/stunt-scene/src/assemble.rs) and the private static-world assembly module [`stunt_core::world::assemble`](../../../crates/stunt-core/src/world/assemble.rs); sand3d's `assembly` is the composed group that our `Model` already is; and `building::Kind::Assembly` / `block::assembly` is the UN General Assembly building.
- `template`: Retired for `stunt-gen` builders; remains sand3d's Python bake template word and generic config/document template word. Do not use it for new `stunt-gen` concepts.
- `program`: `.SOD` bytecode display-list programs in [`drawing.md`](../../../site/guides/drawing.md) and offline Python scripts in `assets/packs/sand3d/` ([`bake-the-sand3d-pack.md`](../../../docs/howto/bake-the-sand3d-pack.md)).
- `prop` / `model`: [GLOSSARY](../../../GLOSSARY.md) defines **Prop** (a shape placed in the world by a `SCENERY.scn` leaf, distinct from **Placement**); `data/open/props/*.toml` writes `[[prop]]` rows; `Model` is [`stunt_gen::Model`](../../../crates/stunt-gen/src/model.rs).
- `builtin`, `native`, `block`, `feature`: Claimed respectively by `generated` ("the built-in pack"), native-vs-WASM budget timing, block buildings, and `IslandFeatures` / `building::Feature`.

Within `stunt-gen` and the open-model pack schema, `recipe` is **not** reserved: it is the chosen whole-prop noun.
Legacy `crates/stunt-core/src/world/open_model_gen/lowpoly_tree.rs` keeps its private `Recipe` struct and `recipe()` helper, and general prose about geometry recipes remains, until the legacy migration.
The internal `block`, `facade` and `gabled` "recipe" wording of `building` becomes **design** wording in prose and comments (the function is already `design(p, site)` and the constants `DESIGN_MASSES`), including the module docs in `building/{mod,block,facade,gabled,masses,variants}.rs` and `README.md`, and local `fn parts` in `building/masses.rs` becomes `design`, so in `stunt-gen`'s public API `recipe` means only a registered whole-prop builder; its `#[cfg(test)]` harness still uses `RecipeSpec`/`recipe_case` to check internal designs.

## 2. Revised naming convention

Keeping `part` / `parts` exclusively for [`crates/stunt-gen/src/parts/`](../../../crates/stunt-gen/src/parts/mod.rs) and using `Recipe` for the whole-prop builder removes the collisions that caused the confusion.
The mapping below also renames the remaining private `part` / `parts` names and prose in `stunt-gen` (local helpers, docs and comments), while generic English uses outside the pack and model vocabulary are left alone.

| Layer | Target name | Denotes | Excludes |
|---|---|---|---|
| **Shape pack** | `stunt-gen` (`data/open/packs/stunt-gen.toml`, `stunt_gen_gates.rs`) | The shape pack whose meshes `crates/stunt-gen/` builds live at load time, parallel to `sand3d` and `kenney`. | Legacy `generated` (`open_model_gen` + planes/sprites/flats), baked GLB packs (`sand3d`, `people`, `picks`, `kenney`), and internal `src/parts/`. |
| **Pack TOML row** | `[[recipe]]` + `recipe = "..."` (`PackFile::recipe: Vec<RecipeRow>`, `Resolved::Recipe`) | One prop-`id` binding in a pack table that delegates model construction to a registered `Recipe` using `seed`, `yaw`, and `params`. | Static `[[asset]]` rows, named GLB assemblies (`[[composite]]`), and Rust `Recipe` definitions. |
| **Whole-prop builder** | `Recipe` (`pub trait Recipe` in `recipe.rs`, `src/recipes/`, `RECIPES`, `register_recipes!`, `RecipeCase`, `check_recipe`) | A registered, TOML-addressable whole-prop procedure owning `Site` (box, seed, triangle budget), `Params`, `FLOOR`, and `FIT` that produces an `OpenModelMesh`. | Unregistered helpers in `src/parts/`, domain `family` cohorts, inner `params.kind` enums, and legacy `open_model_gen` generators. |
| **Reusable sub-builders** | `parts` (`crates/stunt-gen/src/parts/` — singular: **part**) | Unregistered Rust helpers over `Box3`/`FaceFrame`/`Colour` returning `Model`, a typed attachment struct like `RoofModel`, `Vec<Patch>`, or `Vec<FaceFrame>`. | Whole-prop `Recipe`s, geometric primitives (`Solid`, `Profile`, `Canvas`), `Model::solids`, and runtime `MeshJoint`s. |
| **`Model` internals & composition args** | `ShadedSolid` (`Model::solids: Vec<ShadedSolid>`, `JointSpan::solid_range`); composition argument `child: Self` / `child: &Self` on `try_add`, `place`, `place_each`, `add_joint` (`push(other)` stays the raw merge) | `ShadedSolid`: one primitive `Solid` paired with `(rgb, Look)` inside `Model`; `child`: a composable sub-`Model` merged, placed or jointed into `self` (whose solids are flattened; no retained hierarchy). | Reusable helper modules under `src/parts/` and runtime articulated `MeshJoint`s. |
| **Articulated moving spans** | `MeshJoint` (`OpenModelMesh::joints: Vec<MeshJoint>`); `PlaneMesh::joints` and `PlaneGeometry::joints()` | A contiguous range of `OpenModelMesh::triangles` turning about `(pivot, axis)` via an `AngleBank` `operand`, lowered to `JointTurn` for `pose_joints`. | Static props (`mesh.joints.is_empty()`), `Model::solids`, and `CompositePlacement`s. |
| **Composite placements** | `CompositeRow::placements: Vec<CompositePlacement>` (`[[composite]] placements = [{ model, min, max, yaw }]`) | One static GLB model placed in a `min`..`max` box inside a named composite model. | `[[recipe]]` rows, `parts/` helpers, and `Model::solids`. |
| **Pack credits** | `PackCredit.entries: list[CreditEntry]` (manifest JSON `entries`) | One credited kit, pack or item of a `PACK.toml` that an open-assets zip draws from. | `parts/` helpers and geometry of any kind. |

Resulting end-to-end data flow:
`data/open/packs/stunt-gen.toml` `[[recipe]]` row -> `Recipe` (`src/recipes/`) -> composes `parts` (`src/parts/`) and primitives (`Profile` / `Solid` / `Canvas`) into `Model` (`solids`, `lamps`, `joints`) -> `OpenModelMesh` (`triangles`, `joints: Vec<MeshJoint>`) -> `JointTurn` (`pose_joints`).

### Alignment with, and deviations from, `sand3d`

[ADR 0072](../../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md) and this convention follow [`sand3d`'s api.md](https://github.com/Sandflow-ai/sand3d/blob/main/docs/api.md) where it fits Rust and Stunt Island's renderer:

| `sand3d` pattern | `stunt-gen` disposition | Rationale |
|---|---|---|
| `Profile` -> `Solid` -> `parts/` -> `templates/`, top-down `build()` | **Adapt**: `Profile` -> `Solid` -> `parts/` -> `recipes/`, top-down `Recipe::build` | Matches [`profile.rs`](../../../crates/stunt-gen/src/profile.rs), [`solid.rs`](../../../crates/stunt-gen/src/solid.rs), [`parts/mod.rs`](../../../crates/stunt-gen/src/parts/mod.rs), and [`recipes/arched_bridge.rs`](https://github.com/neilsh/stunt-reel/blob/5b2db8118f7766f792d966c55d669f9c58e58a60/crates/stunt-gen/src/recipes/arched_bridge.rs); the directory is `recipes/` because sand3d's `template` names its Python bake script (`templates/<family>.py`) and its return value is an `assembly`. |
| `Frame`, `at`, `grid`, `ring`, `line`, `mirror`, `joint` | **Follow** (Rust value types) | [`space.rs`](../../../crates/stunt-gen/src/space.rs) (`Box3`, `Frame`, `Layout`, `FaceFrame`, `Path`, `Detail`) and [`model.rs`](../../../crates/stunt-gen/src/model.rs). |
| Compact single-page API reference | **Follow** | [`crates/stunt-gen/README.md`](../../../crates/stunt-gen/README.md) parallels sand3d's concise `api.md`. |
| `assembly` / `group` / `Handle` / `attach` | **Adapt**: `Model` + `Recipe` | `OpenModelMesh` flattens geometry into one mesh with no scene graph; `Model` is the flat assembly, typed attachment structs such as `RoofModel { model, top }` carry anchor frames. |
| String anchors (`bbox(ob, "+X")`, `plate.top`) | **Adapt**: `Box3` + `FaceFrame` + typed `BoxFace`/`Side` | Typed methods (`face_frame(BoxFace::Top)`, `on_top`, `beside`, `slice_fraction`) prevent typos with zero runtime query state. |
| `material` + `smooth(deg)` + lights | **Adapt**: `Colour` + `Look` + `Model::lamp` | Procedural props snap to the 256-entry island palette (`[I3]`); `Look::{Flat, Smooth, Canopy, FlatShaded, NightLit}`, lamps as `OP_DOT` points, no PBR or scene lights. |
| Ambient `with s3d.facets(n):` | **Adapt**: `Detail` + `&mut Budget` | `stunt-gen` is pure and spends from an explicit `Budget` (`budget(tris, near)`: ten times `tris` clamped to 200..=2000, cut to the placement share but never below `tris`, so large shapes exceed 2000), via `Model::try_add` or a `cost()` comparison against `site.budget`. |
| Boolean CSG (`hole`, `pocket`, `fillet`, `cut`, `join`, `intersect`, `shell`, `blend`, `soften`, `dent`, `displace`, `seat`), implicit fields (`field`, `fill`), named scene nodes, `program`, mm/Z-up, `units()`, URDF/USDA/IFC export | **Skip** | `OpenModelMesh` has no node hierarchy; `.SOD` bytecode already owns `program`; live WASM booleans are slow/brittle and an explicit non-goal of ADR 0072; `[I1]` requires metres Y-up; `AngleBank` supports single-axis rotations only. |
| `Canvas`, `FitMode::{Stretch, Exact}`, `Look::NightLit`, `Model::lamp` | **Keep (Stunt-Reel native)** | Required by flat tiles, exact placement, night-lit faces, and `OP_DOT` lamps with no sand3d counterpart. |

Where this convention deliberately deviates from sand3d's api.md in naming and contract:

- **Builder and assembly nouns**: sand3d calls the Python source a *template* and the returned top-level object an `assembly`; we call the registered whole-prop procedure `Recipe` (`src/recipes/`, `[[recipe]]` rows) and use `Model` where sand3d has `group`/`assembly`.
- **`part` is narrower**: sand3d uses "part" for both helper modules in `parts/` and any child object in a group/assembly; we reserve `part` for `src/parts/` helpers, with `ShadedSolid`/`solids` for placed solids, `MeshJoint`/`joints` for articulated spans, `CompositePlacement` for composite entries, and `CreditEntry` for pack-credit entries.
- **Composition arguments**: sand3d uses `ob` / `*children` / `*others` / `joint(name, child, …)`; our `try_add`, `place`, `place_each` and `add_joint` name their operand `child`, while `push(other)` is the raw merge.
- **No names on geometry**: sand3d makers take a name for every solid and edits consume objects; our `Solid`/`Profile`/`Canvas` types and `Model::add` take no names (only `Recipe::NAME` and pack-row `id` carry names), and `Model` uses `&mut self` builders plus consuming transforms.
- **Flat model, no hierarchy**: sand3d has `group(name, *children)`, `assembly(..., **anchors)`, `Handle`, `attach`, and named descendants; our `Model` flattens solids/lamps/joints into one `OpenModelMesh`, with no names, anchors, handles, attach or detach.
- **Units, axes, box and budget**: sand3d defaults to millimetres and Z-up (`units("m")` optional) and validates exact baked box fill; ours is fixed metres/Y-up (`[I1]`), floor-centred, with `Site { size, seed, budget }`, `Recipe::{NAME, FLOOR, FIT, Params, build, check}`, `Model::finish`/`finish_with(FitMode::{Stretch, Exact})`, and `budget(tris, near)`/`Budget::{spend, left}`; pack `keep_orientation` and row `yaw` are ours.
- **Materials, shading, lighting**: sand3d has `material(...)` with PBR presets, opacity/transmission/IOR/absorb/scatter media, callable colour functions, `light` kinds and `smooth(angle)`; ours has sRGB `Colour` snapped to the island palette, `Look` variants, `Canopy`, per-face `Face.smooth`, and `Model::lamp` points.
- **Joints**: sand3d has single/multi-joint mechanisms (`revolute`/`continuous`/`prismatic`/`free`, `axis`, `range`, `follows`, `ratio`, `pose(child, value)`, named children, export); ours is v1 single-axis rotation about a principal axis with an `AngleBank` `operand: u16`, stored as `JointSpan`/`MeshJoint { triangles, pivot, axis, operand }` and lowered to `JointTurn` for `pose_joints`, rejecting lamps in a joint, nested joints, zero operands, non-principal axes and non-uniform scale/fit of jointed models.
- **Geometry and edits**: sand3d's api.md covers a broad 3D kernel plus path laws, distributions and exports; ours currently has `Profile` (`rect`, `rounded_rect`, `circle`, `ngon`, `arch`, `u_channel`, `poly`), `Solid` (`extrude`, `ball`, `prism`, `tube`, `strip`, `taper_sides`/`taper_box`, `facing`, `cuboid`/`box_`/`cylinder`/`cone`, `beam`, `sloped_slab`, `arch_opening`, `channel`, transforms), `space` (`Box3`, `Frame`, `Layout`, `Path`, `Detail`), `Canvas`, `parts/*` and `Rng`; `loft`/`revolve`/`sweep` wait on #2634, and CSG, post-process decimation, implicit fields, exports and PBR materials are explicit non-goals.
- **Placement and anchors**: sand3d uses string anchors, `Frames` with bulk/jitter methods, `at(on=, anchor=, scale=)`, `scatter`/`snap`/`lay` and natural-form distributions (`phyllotaxis`, `branches`, `tufts`); ours uses typed `Box3`/`FaceFrame`/`Frame`, `Layout::{grid, ring, line}`, `Path::{at, samples, station_frames}` and `Model::place`/`place_each`.
- **Native additions**: `Canvas` layered XZ painting, `Canopy`/`FlatShaded` shading, `Look::NightLit`, `Model::lamp`, `FitMode::Exact`, island-palette snapping and baseline digest tests have no sand3d counterpart.
- **Runtime contract**: sand3d is an authoring library with I/O, exports and global context (`facets()`, `units()`, `SAND3D_STRICT`, `fingerprint()`); ours is a pure no-I/O Rust crate with explicit `Result` errors (`BoxError`, `ProfileError`, `ExtrudeError`, `JointError`), `#[must_use]` transforms, explicit `Budget` charging and deterministic `Rng` streams.

#### Worth borrowing later (not in #2657)

1. **Section-based solids and path laws** — sand3d's `station(z, w, d, x, y, n, taper)` (superellipse `n`: 2 = ellipse → 4 = box) with `loft(*sections, follow, loop, tip, rings)`, `sweep(profile, path, scale, twist)`, `revolve(profile, angle)`, `body(plan, top, bottom, n)`, and `scale`/`twist` as `[(u, value)]` laws; also `Profile` outline helpers `offset`, `stroke`, `wrap`, `arc`, `spline`. Belongs to caller-driven [#2634](https://github.com/neilsh/stunt-reel/issues/2634); recorded there as design references.
2. **README contract preamble** — a short numbered-rules section at the top of [`crates/stunt-gen/README.md`](../../../crates/stunt-gen/README.md), modeled on sand3d api.md's opening rules (pure/deterministic, metres Y-up box contract, budget, true-sRGB snapping, parts vs recipes, composition/joint rules). Tracked as [#2658](https://github.com/neilsh/stunt-reel/issues/2658).
3. **Bulk frame and distribution ergonomics** — a `Frames`-like wrapper for bulk transforms/seeded jitter over `Vec<Frame>`, `along(path, count/pitch/span/spin)`, `vary`, and (when recipes need them) `scatter`/`snap`/`lay` surface placement and natural-form `phyllotaxis`/`branches`/`tufts`. Tracked as caller-driven [#2659](https://github.com/neilsh/stunt-reel/issues/2659).
4. **Actionable error reports** — sand3d names the offending value, the limit and the fix; match that phrasing in new kernel errors and keep the strict-vs-convenience split (`try_*` vs infallible wrappers) already used by `Model`.
5. **Flat face-colour predicate** — an optional `Fn(centroid, normal) -> Colour` (or similar) on `Model::add`/`ShadedSolid` to weather or two-tone faces without splitting solids; hold until a recipe needs it.
6. **`Solid::smooth_by_angle(deg)`** — convenience angle-based smoothing for future lofted/prismatic primitives that would otherwise hand-flag faces.
7. **Frame/anchor conveniences** — small `Frame`/`FaceFrame` helpers such as `.offset(d)` and `.point(x, y, z)`; keep typed `BoxFace`/`Side` anchors instead of sand3d's strings.

Deliberately not borrowed: 3D CSG/boolean and mesh-edit verbs, implicit fields/`fill`, named scene graphs/`Handle`/`attach`, export formats and `trace`/`fingerprint`, PBR materials/media and light kinds, mm/Z-up/`units`, ambient `facets`/`SAND3D_STRICT`, `gear`/`knurl`/`thread`, and outline-font `text` profiles (we use `parts/text.rs` glyph patches and baked letter models).

---

## 3. Mapping from current code

### `crates/stunt-core/`

| File | Current symbol / path / text | Target symbol / path / text |
|---|---|---|
| [`open_model.rs`](../../../crates/stunt-core/src/world/open_model.rs) | `pub parts: Vec<MeshPart>` on `OpenModelMesh` | `pub joints: Vec<MeshJoint>` |
| [`open_model.rs`](../../../crates/stunt-core/src/world/open_model.rs) | `pub struct MeshPart` and doc/test references to `parts` | `pub struct MeshJoint` and updated doc/test references (`mesh.joints`, `fitted.joints`, `JointTurn`) |
| [`world/mod.rs`](../../../crates/stunt-core/src/world/mod.rs) | `pub use open_model::{..., MeshPart, ...}` | `pub use open_model::{..., MeshJoint, ...}` |
| [`open_model_gen/mod.rs`](../../../crates/stunt-core/src/world/open_model_gen/mod.rs) | `data/open/packs/parts.toml`, `` `parts` `` pack order note, `use super::open_model::{MeshPart, ...}`, `mesh.parts.push(MeshPart { ... })` | `data/open/packs/stunt-gen.toml`, `` `stunt-gen` `` pack order note, `use super::open_model::{MeshJoint, ...}`, `mesh.joints.push(MeshJoint { ... })` |

### `crates/stunt-gen/`

| File | Current symbol / path / text | Target symbol / path / text |
|---|---|---|
| [`src/parts/`](../../../crates/stunt-gen/src/parts/mod.rs) | `pub mod parts` (11 modules); doc "Parts that templates share" | Unchanged (keep `parts`); doc says "Parts that recipes share" and "when a recipe uses it" |
| [`src/model.rs`](../../../crates/stunt-gen/src/model.rs) | `use stunt_core::world::{MeshPart, ...}`, `struct Part`, `Model::parts: Vec<Part>`, `JointSpan::part_range`, `part: Self` / `&Self` on `try_add`/`place`/`place_each`/`add_joint`, `mesh.parts.push(MeshPart { ... })`; doc "builder a template fills" and doc/local `part`/`parts` wording (`add`, `push`, `bounds`, `tris`, `JointError` docs, test locals) | `use stunt_core::world::{MeshJoint, ...}`, `struct ShadedSolid`, `Model::solids: Vec<ShadedSolid>`, `JointSpan::solid_range`, `child: Self` / `&Self` on the four methods (`push` keeps `other`), `mesh.joints.push(MeshJoint { ... })`; doc "builder a recipe fills" and `solid`/`child` wording in docs and test locals; `crate::recipe::Budget` |
| [`src/recipe.rs`](../../../crates/stunt-gen/src/recipe.rs) (renamed from `template.rs`) | `pub trait Template`, `[[template]]` doc comment, `parse::<T: Template>`, `build::<T: Template>`, `FlatCanvasFixture` impl, error "no template named {template}; the templates are ..." | `pub trait Recipe`, `[[recipe]]` doc comment, `parse::<T: Recipe>`, `build::<T: Recipe>`, `FlatCanvasFixture impl Recipe`, error "no recipe named {recipe}; the recipes are ..."; trait doc "A recipe for a whole prop built from parameters" |
| [`src/template.rs`](../../../crates/stunt-gen/src/recipe.rs) / [`src/testing.rs`](../../../crates/stunt-gen/src/testing.rs) | `TEMPLATES`, `register_templates!`, `TemplateCase`, `check_template`, `Template::*` doc references, `mesh.parts` loop | `RECIPES`, `register_recipes!`, `RecipeCase`, `check_recipe`, `Recipe::*` doc references, `mesh.joints` loop |
| [`src/prelude.rs`](../../../crates/stunt-gen/src/prelude.rs), [`src/lib.rs`](../../../crates/stunt-gen/src/lib.rs) | `pub use ... Template ...`, `pub mod template; pub mod templates;`, `pub use templates::{building, tree}`, `lib.rs:1-4` doc "Open models built from parts ... from solid parts placed in a `Model`" | `pub use ... Recipe ...`, `pub mod recipe; pub mod recipes;`, `pub use recipes::{building, tree}`, docs and `#[doc]` `template` → `recipe`, `lib.rs` doc "from a recipe's parameters ... from `ShadedSolid`s and `parts` helpers placed in a `Model`" |
| [`src/templates/`](../../../crates/stunt-gen/src/recipes/mod.rs) | `src/templates/{mod, tree, building/, channel, monument, ramp, bin, wall, arched_bridge}.rs`, `impl Template for ...`; `mod.rs:1` "Built-in templates by family"; `building` internal "recipe" wording in `mod.rs`, `block.rs`, `facade.rs`, `gabled.rs` and `masses.rs`; local `part` in `tree.rs` and `arched_bridge.rs`, and local `fn parts` in `building/masses.rs` | `src/recipes/` with `tree`, `building/{mod,block,facade,gabled,masses,variants}`, `channel`, `monument`, `ramp`, `bin`, `wall` and `arched_bridge`; `impl Recipe for ...`; `mod.rs` doc "Built-in recipes by family"; internal "recipe" wording → "design" in `building/{mod,block,facade,gabled,masses,variants}.rs` and `README.md` (`block`, `facade`, `gabled`, `masses` and `variants` module names stay); local `part` in `tree.rs`/`arched_bridge.rs` → `child`, local block counts → `bodies`/`stages`, and `building/masses.rs`'s `fn parts` → `design` |
| [`src/colour.rs`](../../../crates/stunt-gen/src/colour.rs), [`src/space.rs`](../../../crates/stunt-gen/src/space.rs), [`src/rng.rs`](../../../crates/stunt-gen/src/rng.rs) | `crate::template::parse_hex`; doc "shared by templates"; doc "ported template"; `rng.rs:1` "one named stream per part" | `crate::recipe::parse_hex`; "shared by recipes"; "ported recipe"; "one named stream per variation" |
| [`tests/baseline.rs`](../../../crates/stunt-gen/tests/baseline.rs) | `use stunt_gen::template::Template as _;`, `stunt_gen::template::{Site, build_row}`, `mesh.parts` in `digest` | `use stunt_gen::recipe::Recipe as _;`, `stunt_gen::recipe::{Site, build_row}`, `mesh.joints` in `digest` (digests unchanged) |
| [`Cargo.toml`](../../../crates/stunt-gen/Cargo.toml), [`README.md`](../../../crates/stunt-gen/README.md) | comment "test-only template"; `[[template]]`, `data/open/packs/parts.toml`, `parts.toml`, `Template`, `src/templates/`, `template.rs`, internal "recipe modules" wording, "stretches parts" (`README.md:29`), "family" wording (`README.md:68`) | comment "test-only recipe"; `[[recipe]]`, `recipe =`, `data/open/packs/stunt-gen.toml`, `stunt-gen.toml`, `Recipe`, `src/recipes/`, `recipe.rs`; internal "design modules" wording; "stretches solids"; fix the trait doc's "family" wording in `recipe.rs` now and leave README's general family cohort wording |

### `crates/stunt-scene/` and `crates/stunt-cli/`

| File | Current symbol / path / text | Target symbol / path / text |
|---|---|---|
| [`packs/mod.rs`](../../../crates/stunt-scene/src/packs/mod.rs) | `PackOrder::DEFAULT` = `["parts", "sand3d", "people", "picks", GENERATED, "kenney"]`; `Resolved::Template { ... }`; `file.template.iter()`; `parts_gates` module; docs `[[template]]` | `PackOrder::DEFAULT` = `["stunt-gen", "sand3d", "people", "picks", GENERATED, "kenney"]`; `Resolved::Recipe { ... }`; `file.recipe.iter()`; `stunt_gen_gates` module; docs `[[recipe]]` |
| [`packs/parts_gates.rs`](../../../crates/stunt-scene/src/packs/stunt_gen_gates.rs) | File path `parts_gates.rs`, `data/open/packs/parts.toml`, `parts_pack()`, `parts_models()`, `parts_gate_failures`, `every_parts_*`, `the_parts_pack_*`, template wording | File path `crates/stunt-scene/src/packs/stunt_gen_gates.rs`, `data/open/packs/stunt-gen.toml`, `stunt_gen_pack()`, `stunt_gen_models()`, `stunt_gen_gate_failures`, `every_stunt_gen_*`, `the_stunt_gen_pack_*`, recipe wording |
| [`prop_assets.rs`](../../../crates/stunt-scene/src/prop_assets.rs) | `PackFile::template: Vec<TemplateRow>`, `TemplateRow` (`template: String`), `check_template_rows`, `build_template`, `snap_template_mesh`, `"parts"` pack names & `"open/packs/parts.toml"` test fixtures, `mesh.parts` in `reject_jointed` and tests | `PackFile::recipe: Vec<RecipeRow>`, `RecipeRow` (`recipe: String`), `check_recipe_rows`, `build_recipe`, `snap_recipe_mesh`, `"stunt-gen"` pack names & `"open/packs/stunt-gen.toml"` fixtures, `mesh.joints`; row errors "recipe row ..." |
| [`prop_assets.rs`](../../../crates/stunt-scene/src/prop_assets.rs) | `CompositePart { model, min, max, yaw }`, `CompositeRow { name, parts }`, `compose_parts`, comments "placed parts", errors "has no parts" / "a composite part is a model" / "a composite part's min is below its max"; `[[composite]]` test fixtures at lines ~2015, 2741-2758, 2777 and 3294 | `CompositePlacement`, `CompositeRow { name, placements }`, `compose_placements`, matching comments/errors/tests; 3 committed `[[composite]]` rows exist in `data/open/packs/` (2 in `picks.toml`, 1 in `kenney.toml`), plus the `parts = [` test fixtures in `prop_assets.rs` and `tests/test_prop_sheet.py:475` |
| [`handoff.rs`](../../../crates/stunt-scene/src/handoff.rs) | `MeshPart` and `mesh.parts` in `exact_bounds_and_parts_roundtrip_through_the_handoff` test | `MeshJoint` and `mesh.joints` in the round-trip test (test name may stay or follow `joints`) |
| [`Cargo.toml`](../../../crates/stunt-scene/Cargo.toml) | comment "through `build_template`" | "through `build_recipe`" |
| [`stunt-cli/src/config/mod.rs`](../../../crates/stunt-cli/src/config/mod.rs) | `--packs` doc comment `(default parts,sand3d,picks,generated,kenney)` | `--packs` doc comment `(default stunt-gen,sand3d,people,picks,generated,kenney)` (also adds missing `people`) |

### `crates/stunt-plane-wasm/`

| File | Current symbol / path / text | Target symbol / path / text |
|---|---|---|
| [`src/mesh.rs`](../../../crates/stunt-plane-wasm/src/mesh.rs) | `PlaneMesh::parts: Vec<f32>`, doc "articulated parts" | `PlaneMesh::joints: Vec<f32>`, doc "articulated joints" |
| [`src/lib.rs`](../../../crates/stunt-plane-wasm/src/lib.rs) | `PlaneGeometry::parts()` (WASM export) and doc link `PlaneMesh::parts` | `PlaneGeometry::joints()` and `PlaneMesh::joints` |
| [`tests/mesh.rs`](../../../crates/stunt-plane-wasm/tests/mesh.rs) | `mesh.parts`, `prop.parts`, `jet.parts`, `propellers(&...)` | `mesh.joints`, `prop.joints`, `jet.joints` |
| [`site/src/toys/plane/main.ts`](../../../site/src/toys/plane/main.ts) | `let parts = ...`, `parts = g.parts()`, `parts.length` loop | `joints = g.joints()` and the local variable/loop renamed; the compiled binding under `site/src/wasm/` is gitignored, so run `mise run wasm-plane` to rebuild it after the rename |

### `data/open/packs/`

| File | Current content | Target content |
|---|---|---|
| [`data/open/packs/parts.toml`](../../../data/open/packs/stunt-gen/pack.toml) | File path `parts.toml`; comment `# The parts pack's table`; 234 `[[template]]` headers with `template = "..."` | `git mv` to `data/open/packs/stunt-gen.toml`; comment `# The stunt-gen pack's table`; 234 `[[recipe]]` headers with `recipe = "..."` |
| [`picks.toml`](../../../data/open/packs/picks.toml), [`kenney.toml`](../../../data/open/packs/kenney.toml) | Header comments naming the `parts` pack and "named parts" / "placed parts" (`picks.toml:10,14`, `kenney.toml:6`); 3 `[[composite]]` rows with `parts = [` (2 in `picks`, 1 in `kenney`) | Comments naming `stunt-gen` and "named/placed placements"; `placements = [` in the 3 composite rows and header comment `parts = [...]` → `placements = [...]` |
| [`sand3d.toml`](../../../data/open/packs/sand3d.toml), [`people.toml`](../../../data/open/packs/people.toml) | Header comments naming the `parts` pack / `parts, sand3d, people, picks, generated, kenney` order; `sand3d.toml` is generated by `python/stunt_reel/sand3d_pack.py` | Comments naming `stunt-gen` / `stunt-gen, sand3d, people, picks, generated, kenney`; regenerate `sand3d.toml` after updating `table_text` (below) |

### `python/`, `tests/` and `site/`

| File | Current symbol / path / text | Target symbol / path / text |
|---|---|---|
| [`python/scripts/prop_sheet.py`](../../../python/scripts/prop_sheet.py) | `DEFAULT_PACKS = ("parts", ...)`; `data.get("template", [])`, row `row.get("template")`, label `template:<name>`, error/doc text "template" | `DEFAULT_PACKS = ("stunt-gen", ...)`; `data.get("recipe", [])`, row `row.get("recipe")`, label `recipe:<name>`, "recipe" error/doc text |
| [`python/stunt_reel/open_coverage.py`](../../../python/stunt_reel/open_coverage.py) | `_table(path, "template")` and docstring citing `[[template]]` | `_table(path, "recipe")` and updated docstring |
| [`python/stunt_reel/sand3d_pack.py`](../../../python/stunt_reel/sand3d_pack.py) | `table_text` header line 389: `"# The sand3d pack's table (ADR 0069), after parts in the default pack order."` | `"... after stunt-gen in the default pack order."`; `mise run bake-sand3d` rewrites `sand3d.toml` from it, and `tests/test_sand3d_pack.py:262` asserts the committed table equals `table_text` |
| [`python/stunt_reel/open_assets.py`](../../../python/stunt_reel/open_assets.py) | `for kind in ("asset", "template")`; `_PART_TABLES = ("kits", "packs", "items")`; `class Part`; `PackCredit.parts: list[Part]`; `credit.parts.append(_part(...))`; `for p in c.parts`; docstrings "parts it uses" | `for kind in ("asset", "recipe")`; `_CREDIT_TABLES`, `class CreditEntry`, `PackCredit.entries: list[CreditEntry]`, `_credit_entry(...)`, `credit.entries`, `for e in c.entries`, "entries it uses" (manifest JSON field becomes `entries` via `dataclasses.asdict`) |
| [`python/scripts/open_assets.py`](../../../python/scripts/open_assets.py) | `"credits": [dataclasses.asdict(c) for c in built.credits]` | Unchanged code; serialized credit entries follow `CreditEntry` / `entries`; docstrings naming credits updated if needed |
| [`tests/test_prop_sheet.py`](../../../tests/test_prop_sheet.py), [`test_blind_sheet.py`](../../../tests/test_blind_sheet.py), [`test_open_coverage.py`](../../../tests/test_open_coverage.py), [`test_open_assets.py`](../../../tests/test_open_assets.py), [`test_sand3d_pack.py`](../../../tests/test_sand3d_pack.py) | `parts.toml` fixture filenames, `[[template]]` strings, `"parts": ["parts"]` order fixture, `template:` labels, composite `parts = [` fixture (`test_prop_sheet.py:475`), `credit.parts` / manifest assertions, `sand3d.toml` header assertion (`test_sand3d_pack.py:262`) | `stunt-gen.toml` fixtures, `[[recipe]]` strings, `"stunt-gen": ["stunt-gen"]` order fixture, `recipe:` labels, composite `placements = [` fixture, `credit.entries` / `entries` manifest assertions, updated `sand3d.toml` header assertion |
| [`site/src/player/packs.ts`](../../../site/src/player/packs.ts) | `readPacks` filters stored `order`/`dropped` strictly against `known` | Add one-way `RENAMED_PACKS = { parts: "stunt-gen" }`, applied to parsed `order` and `dropped` entries before `knownOnce`, preserving customized positions; no permanent alias in `PackOrder`/`read_packs` |
| [`site/src/player/packs.test.ts`](../../../site/src/player/packs.test.ts), [`lazy-packs.test.ts`](../../../site/src/player/lazy-packs.test.ts) | No migration test; sample orders `["parts", "people"]`, `["parts", "kenney"]`, `["parts", "people", "kenney"]` | Migration test for saved `order`/`dropped` with `parts`; samples renamed to `stunt-gen` |
| [`site/src/pages/player/credits.astro`](../../../site/src/pages/player/credits.astro) | `interface Part`, `Credit.parts: Part[]`, `c.parts.length`, `c.parts.map((p) => ...)` | `interface CreditEntry`, `Credit.entries: CreditEntry[]`, `c.entries` |

### Docs and ADRs

| File | Scope of update |
|---|---|
| [`AGENTS.md`](../../../AGENTS.md), [`docs/ARCHITECTURE.md`](../../../docs/ARCHITECTURE.md) | Update `[[template]]` -> `[[recipe]]` summary in `ARCHITECTURE.md`; `AGENTS.md` already names `crates/stunt-gen/` |
| [`GLOSSARY.md`](../../../GLOSSARY.md) | Add **Shape pack**, **Recipe**, **Part** (`stunt-gen::parts`), and **MeshJoint** entries with `_Avoid_` notes (`template` for whole-prop builder, `parts pack`, `part` outside `parts/`, `assembly` for whole-prop builder, `MeshPart`) |
| [`docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md`](../../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md) | Edit in place while `proposed`: `parts.toml` -> `stunt-gen.toml`, `[[template]]` -> `[[recipe]]`, `Template` -> `Recipe`, `build_template` -> `build_recipe`, singular/"template crate" prose -> recipe wording, `templates` -> `recipes`, `MeshPart` -> `MeshJoint`, `parts` pack -> `stunt-gen` pack |
| [`docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md`](../../../docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md) | Edit the current-state body in place (`parts` pack -> `stunt-gen` pack, `parts.toml` -> `stunt-gen.toml`, `[[template]]` + `template =` -> `[[recipe]]` + `recipe =`, `Template` -> `Recipe`, `MeshPart` -> `MeshJoint`) and add a Status amendment line recording the rename, consistent with its earlier amendments |
| [`docs/open-models/README.md`](../../../docs/open-models/README.md), [`orientation.md`](../../../docs/open-models/orientation.md), [`provenance.md`](../../../docs/open-models/provenance.md), [`budget.md`](../../../docs/open-models/budget.md) | Update `parts.toml` / `parts` pack / `[[template]]` / `template.rs` references to `stunt-gen.toml` / `stunt-gen` / `[[recipe]]` / `recipe.rs`; leave sand3d's own "template" prose |
| [`docs/howto/bake-the-sand3d-pack.md`](../../../docs/howto/bake-the-sand3d-pack.md), [`docs/howto/write-a-sand3d-family-template.md`](../../../docs/howto/write-a-sand3d-family-template.md) | Update `parts` pack references to `stunt-gen` and the `stunt-gen` `tree` recipe mention; keep sand3d's "template" vocabulary (title, `templates/*.py`, family-template how-to) |
| [`NOTICE.md`](../../../NOTICE.md) | Update the three `parts.toml` references (lines 50, 53, 63) to `stunt-gen.toml`; keep the provenance content and "generator" historical wording |
| [`research/render-perf/open-model-load.md`](../../../research/render-perf/open-model-load.md) | Update current-state references to `[[template]]` / `parts` pack, keeping historical measurement labels as taken with a "(now `stunt-gen`)" note where needed |
| `site/guides/` and other `work/*/` | Check for matches; frozen `work/` records stay untouched, and sand3d's own "template" prose is not renamed |

---

## 4. Migration plan, compatibility, and verification

### Sequencing

1. **`#2576` merged** at `6770fac2` (#2661); the row and recipe inventory was refreshed from that state (8 recipes, 234 rows, 3 composites).
2. Land as one standalone, mechanical PR from updated `main`, before `#2330` (18 bridge/structure rows) and before [ADR 0072](../../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md) moves from `proposed` to `accepted`.

### Compatibility

- **Web player `localStorage` (`stunt-reel-player-packs`):** Without an alias, [`readPacks`](../../../site/src/player/packs.ts) drops unknown names and inserts new default names at their default index, silently re-enabling `stunt-gen` for any visitor who had demoted or dropped `parts`.
  The one-way `RENAMED_PACKS` map (`parts -> stunt-gen`) applied to `order` and `dropped` before `knownOnce` preserves each visitor's customized order and dropped state; no permanent alias is added to `PackOrder`/`read_packs`.
- **CLI `--packs` and `stunt-open-assets`:** Clean break. `PackOrder::parse` still parses any valid name; a strict order naming `parts` fails cleanly with the existing error listing every valid pack name including `stunt-gen`. No special hint (the list already shows the replacement).
- **Pack TOML schema:** `[[template]]`/`template =` becomes `[[recipe]]`/`recipe =`; `[[composite]] parts =` becomes `placements =`; `parts.toml` becomes `stunt-gen.toml`. Only in-repo `data/open/packs/` rows use this schema (234 recipe rows; 3 composite rows in `picks` and `kenney`), and the test fixtures in `prop_assets.rs`/`test_prop_sheet.py` are updated alongside.
- **WASM plane toy:** `PlaneGeometry::parts()` is renamed to `joints()` (JS binding); the only caller in the repo is [`site/src/toys/plane/main.ts`](../../../site/src/toys/plane/main.ts), updated in the same PR. No persisted state.
- **Same-build worker handoff:** [`handoff.rs`](../../../crates/stunt-scene/src/handoff.rs) carries Postcard bytes only within one matching build and is never persisted, so `MeshPart` -> `MeshJoint` has zero serialization compatibility risk.
- **Baseline digests:** [`baseline.rs`](../../../crates/stunt-gen/tests/baseline.rs) hashes field values in order (`triangles`, joints, `smooth`, `corner_colours`, `corner_normals`, `lamps`, `exact_bounds`) rather than field names, so the rename leaves pinned digests unchanged; `#2576` has landed; refresh the baseline digest count/list from updated `main` if it differs.
- **No visual or mesh change:** every rename is mechanical; the PR qualifies for `Blind grades: none — no prop draws differently`.

### Verification checklist for the implementation PR

- Run `mise run check` (covers Rust fmt/clippy/tests including `stunt_gen_gates` and `axis_gates`, Python `pytest`/`ruff`/`mypy`, and the docs half; site `bun test` is separate).
- Run `mise run test-site` for the site changes (`packs.ts`/`packs.test.ts`/`lazy-packs.test.ts`, `credits.astro`, and the plane toy).
- Rebuild the gitignored plane WASM binding with `mise run wasm-plane` before checking the plane toy binding, and build the player WASM with `mise run wasm-player` before the budget gate runs.
- Run `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate` and verify zero triangle-count regression; the base zip's byte delta comes from the renamed table filename (`parts.toml` → `stunt-gen.toml`) and the changed pack-table comments/keys in `stunt-gen.toml`, `picks.toml`, `kenney.toml`, `sand3d.toml` and `people.toml` (all pack tables ship in the base zip), so expect a small zip-bytes change, not filename length alone.
- Record `Blind grades: none — no prop draws differently` in the PR body per [reviewer rules](../../../.claude/agents/reviewer.md).
- Run a fresh-context documentation review over all changed `docs/` / `GLOSSARY.md` / `NOTICE.md` / `research/` / `AGENTS.md` edits before pushing (`AGENTS.md` § Committing rule 5).
- The inventory in this spec is refreshed for the post-`#2576` state (8 recipes, 234 rows, 3 composites), and all renamed identifiers and fixtures are covered.

## 5. Decisions settled (2026-12 grill interviews)

1. **Whole-prop noun:** `Recipe` — `trait Recipe`, `src/recipes/`, `RECIPES`, `register_recipes!`, `RecipeCase`/`check_recipe`, `impl Recipe for ...`; pack stays `stunt-gen`.
2. **Pack row and field:** `[[recipe]]` with `recipe = "..."`; `PackFile::recipe: Vec<RecipeRow>`, `Resolved::Recipe`, `RecipeRow::recipe`.
3. **Internal `building_kind` wording:** its `block`/`facade`/`gabled` "recipe" modules become "design" modules in prose/comments, so within `stunt-gen` `recipe` means only the registered whole-prop builder (the legacy `lowpoly_tree::Recipe` is untouched).
4. **Pack name:** `stunt-gen` (`data/open/packs/stunt-gen.toml`, `stunt_gen_gates.rs`), not `stuntgen`.
5. **`Model` and mesh names:** `Part` -> `ShadedSolid`, `Model::parts` -> `Model::solids`, `JointSpan::part_range` -> `solid_range`; composition arguments `part` -> `child` on `try_add`/`place`/`place_each`/`add_joint` (`push` keeps `other`); `MeshPart` -> `MeshJoint`, `OpenModelMesh::parts` -> `joints`.
6. **Other `part` renames:** `CompositeRow::parts`/`CompositePart` -> `placements`/`CompositePlacement`; `PlaneMesh::parts`/`PlaneGeometry::parts()` -> `joints`/`joints()`; `PackCredit.parts`/`Part` -> `entries`/`CreditEntry` (manifest JSON `entries`).
7. **Sequencing:** wait for `#2576` to merge, then one standalone mechanical PR before `#2330` and before ADR 0072 is accepted.
8. **Docs coverage:** include NOTICE and the research load note (historical figures labelled as taken); edit ADR 0069's current-state body in place plus a Status amendment, and edit proposed ADR 0072 in place; fix the trait doc's "family" wording now and leave README's general family cohort wording.
9. **CLI/localStorage:** clean CLI break with the existing error listing all packs, plus the one-way `parts -> stunt-gen` alias in the web player's `localStorage` only.
10. **Rejected names:** `assembly` (scene/world assembly, sand3d's composed group = `Model`, `building::Kind::Assembly`) and `generator` (legacy `open_model_gen` and the `generated` pack) are added to the collision traps; `Generator` may only be reconsidered once legacy and the `generated` fallback are gone.
