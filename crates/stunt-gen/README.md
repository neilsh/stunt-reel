# stunt-gen

Open models built at load time from a pack's `[[template]]` rows ([ADR 0069](../../docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md)).
This crate is the consolidated home for new procedural open-model families and reusable parts ([ADR 0072](../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md)); it backs [`data/open/packs/parts.toml`](../../data/open/packs/parts.toml).
The legacy string-dispatched generators in [`crates/stunt-core/src/world/open_model_gen/`](../stunt-core/src/world/open_model_gen/mod.rs) are soft-frozen: bug fixes to existing legacy shapes remain allowed, but no new generators or families go there.

## Consolidation design principles (#2627)

1. Consolidate all new procedural models and reusable parts under `stunt-gen`; soft-freeze `open_model_gen` (legacy bug fixes only) and delete legacy families only after running the Legacy Deletion Pack-Compatibility Checklist as `parts.toml` replaces them.
2. Draw inspiration from [`sand3d`](https://github.com/Sandflow-ai/sand3d/blob/main/docs/api.md)'s API (`Profile`, `extrude`, `loft`, `revolve`, `sweep`, `at`, `grid`, `ring`, `mirror`, `joint`, `facets`) using analogous names without tying to Python/Blender patterns (no string-keyed scene graphs, implicit global state, or 3D boolean CSG).
3. Follow idiomatic Rust and workspace best practices (value-oriented types, compile-time checked contracts, `unwrap_used`/`expect_used` `warn` lints promoted by Clippy `-D warnings`, metres + Y-up `[I1]`, degrees for user-facing angles).
4. Optimize for agent ergonomics and token efficiency (`crates/stunt-gen/README.md` as a concise LLM-sized API reference, single `prelude`, checked `Box3` box splitting, single-source template macro, shared invariant test harness).
5. Extract and use reusable parts whenever possible — reusability is more important than exact parity.

## Coordinates, units and non-goals

The coordinate contract is `[I1]`: metres, right-handed with `y` up, models standing on `y = 0` and bottom-centred in `x` and `z`.
New template-facing rotation APIs will take degrees; existing low-level `solid.rs` angles (`Solid::yaw`, `PrismSpec::phase_radians`, and `tube`'s `phase`) take radians until the planned `space::Frame` retrofit adds degree-based transforms.
Colours are true sRGB `[u8; 3]` at this crate's boundary; the caller snaps and recolours them to the island palette (`[I3]`).
The crate is pure: no I/O, no clock, no globals, and a mesh is a function of its row, its box and its triangle budget.
Explicit non-goals: no 3D boolean CSG (`hole`, `pocket`, `fillet`), no post-process mesh decimation, no string-keyed scene graph, and no implicit global or thread-local `facets` state.

## Current public surface (`crates/stunt-gen/src/`)

| Module | Public items and role |
|---|---|
| [`lib.rs`](src/lib.rs) | Re-exports `Canvas`, `LAMP_HEIGHT_M`, `Canopy`, `Look`, `Model`, `Rng`, `mix`, `BallTier`, `Solid`, `Site`, `TEMPLATES`, `Template`, `budget`, `build_row`, `check_row` and the `templates::{building, tree}` module paths; declares the top-level modules below. |
| [`solid.rs`](src/solid.rs) | `Solid { verts, faces }`, `Face { v, smooth }`, `Axis::{X, Y, Z}`, `SideShading::{Faceted, Smooth}`, `BottomCap::{Open, Capped}`, `PrismSpec`, `TaperSides`, `BallTier::{Ring, Ico, Fine}` (`ALL`, `tris`); constructors `ball`, `prism(PrismSpec)`, `tube`, `strip`, `taper_sides`, `taper_box`, `facing`; methods `tris`, `corners`, `bounds`, `map`, `reflect`, `fit`, `yaw`, `lumpy`, `append`; helpers `cross`, `dot`, `unit`, `facet`, `bounds`. |
| [`model.rs`](src/model.rs) | `Model { new, add(solid, rgb, look), lamp(at, index), tris, finish(size) }`; `Canopy { centre, radii }`; `Look::{Flat, Smooth, Canopy, FlatShaded}`; `finish` stretches parts to the prop box and builds the `OpenModelMesh` with true-sRGB corner colours, corner normals and lamps. |
| [`canvas.rs`](src/canvas.rs) | 2D layered metre-scale XZ ground painter: `Canvas { blank, filled, paint_rect, paint_profile, paint_convex, overpaint, strip, dashed_strip, lamp, into_model }` and `LAMP_HEIGHT_M`, clipping concave ear-clipped profiles into pairwise non-overlapping convex pieces under bounds with independent lamps. |
| [`template.rs`](src/template.rs) | `Site { size, seed, budget }`; `Template { NAME, FLOOR, Params, build, check }`; `register_templates!` generates `TEMPLATES`, `build_row` and `check_row`; `budget(tris, near)`, `Budget::{spend, left}`; `#rrggbb` `parse_hex` used by `Colour`. Registry currently holds `tree`, `building`, `channel`, `monument`, `ramp`, `bin`, `wall` and `arched_bridge`. |
| [`rng.rs`](src/rng.rs) | Deterministic `Rng` seeded by `(seed, stream name)` with `mix`; templates draw from named streams so new streams never reshuffle existing ones. |
| [`parts/bands.rs`](src/parts/bands.rs) | Face-paint parts: `Face` (alias of `space::FaceFrame`), `Patch { rect, ink: Option<Colour> }`, `Patch::new`, `Run`, `runs(base, patches)`, `cost`, `paint(face, base, patches) -> Model`, `rect_solid`, `stripes(&[Colour], n, up)`, `checks`, `windows(ink: Colour, ...)`. |
| [`parts/front.rs`](src/parts/front.rs) | Frontage parts: `door(size, at, ink: Colour) -> Patch`, `SIGN`, `Shape`, `emblem(face, shape, ink: Colour, base: Colour, at, side) -> (Vec<Patch>, Model)`, `awning(face, s, t, depth, drop, inks: &[Colour], stripes) -> Model`. |
| [`parts/roof.rs`](src/parts/roof.rs) | Roof parts: `Roof` kinds, `RoofModel { model: Model, top: Option<FaceFrame> }`, `roof(Box3, Roof, Plan, ridge_along_x, low, roof_colour: Colour, wall_colour: Colour, barrel_facets) -> RoofModel`. |
| [`parts/wall.rs`](src/parts/wall.rs) | Wall geometry and attachment surfaces: `Plan`, re-exported `Side`, `OCTAGON_CUT`, `footprint(plan, rect) -> Vec<[f32; 2]>`, `walls(ring, y0, y1) -> Vec<FaceFrame>`, `facing(&[FaceFrame], Side) -> Option<usize>`. |
| [`parts/symbol.rs`](src/parts/symbol.rs), [`parts/text.rs`](src/parts/text.rs) | Decals and lettering: `Symbol`, `symbols(Symbol, count, ink: Colour, rect, size) -> Vec<Patch>`; `letters(text, ink: Colour, rect, size) -> Vec<Patch>`. |
| [`parts/curved_band.rs`](src/parts/curved_band.rs) | One closed curved band in a box: `curved_band(Box3, rise, thickness, detail: Detail, colour: Colour) -> Model` builds its upper and lower edges as one checked `Profile::poly` in the YZ plane and extrudes them across X with both caps. The footbridge deck and the bent arch share it with distinct rise and depth. |
| [`parts/ramp.rs`](src/parts/ramp.rs), [`parts/sawtooth.rs`](src/parts/sawtooth.rs), [`parts/stilts.rs`](src/parts/stilts.rs), [`parts/tiers.rs`](src/parts/tiers.rs) | Structural parts, no production callers yet: `ramp(from, to, width, colour: Colour) -> Model`, `ramp_in(Box3, Side, Colour) -> Model`; `sawtooth_roof(Box3, bays, Axis, glass: Colour, roof: Colour) -> Model`; `stilted_deck(Box3, thickness, posts, post: Colour, deck: Colour) -> Model`; `tiers(Box3, Side, steps, step_h: Option<f32>, colour: Colour) -> Model`. |
| [`templates/tree.rs`](src/templates/tree.rs) | The `Tree` template: `Tree`, `Species`, `TreeParams`. |
| [`templates/building/mod.rs`](src/templates/building/mod.rs) | The kind-only `Building` template: `Kind`, `Style`, `Feature`, `KindParams`, `design(p, site)`; internal `block`, `facade`, `gabled` and `variants` recipe modules. Its internal masses design and validation live in [`masses.rs`](src/templates/building/masses.rs) and re-export `BuildingParams`, `Mass`, `Bands`, `Emblem`, `Awning`, `MASSES`, `DESIGN_MASSES` and `Axis`, with public `build_masses` and `check_masses` entry points. |
| [`templates/channel.rs`](src/templates/channel.rs) | The `Channel` template: `Kind::{Stepped, Pit, Trough, Ditch}`, `Params`; one shared sloped-bank construction for the four channel rows (#2576). |
| [`templates/monument.rs`](src/templates/monument.rs) | The `Monument` template: `Kind::Tank`, `Params`; a chequered base and an authored tank silhouette (#2576). |
| [`templates/ramp.rs`](src/templates/ramp.rs) | The `Ramp` template: `Kind::LowPlatform`, `Params`; a low pad, sloped ramp and patchwork-topped block (#2576). |
| [`templates/bin.rs`](src/templates/bin.rs) | The `Bin` template: `Kind::TrashCan`, `Params`; an octagonal body, dark lid and the existing crate-sign helper (#2576). |
| [`templates/wall.rs`](src/templates/wall.rs) | The `Wall` template: `Kind::Diagonal`, `Params`; the stepped diagonal wall and doorway silhouette (#2576). |
| [`templates/arched_bridge.rs`](src/templates/arched_bridge.rs) | The `ArchedBridge` template: `Kind::{Footbridge, PierBent}`, `Params { kind }`. Both kinds build in the final Z-long box orientation (yaw 0) with `FitMode::Stretch`, the footbridge as one humped closed deck band grounded at both approaches, and the bent as a narrower arch band under a cap, two grounded legs, feet and end blocks. |

## Arched bridge pilot (#2637)

`arched_bridge` is the pilot template under [`src/templates/`](src/templates/), alongside the moved `tree` and `building` families and the #2576 named recipes.
The footbridge (`0x058A`) and pier bent (`0x05D8`) proportions and colours are designed from their box shapes, with no original mesh geometry or colour bytes read into the rows: the only parameter is `kind`, and both rows keep their existing prop boxes without explicit seeds (`site.rng` is unused).
The footbridge uses `#907c4c` olive-brown; the bent uses `#c0968c` pinkish-tan stone with `#b08c82` cap and end blocks.
The `curved_band` part carries the shared arched profile.
Both legacy bridge bindings, their square-mesh tie entries and the other #2330 rows stay untouched; the pilot deletes no legacy dispatcher entry.

## Adding a template

1. Implement `Template` in the template's module and add its type to the `register_templates!` list in [`template.rs`](src/template.rs), which generates `TEMPLATES`, `build_row` and `check_row` from that single list.
2. Write the template's unit test with [`testing::check_template`](src/testing.rs), giving each row a `TemplateCase { label, params, toml, flat }` and passing `(tris, near)` pairs for real `budget(tris, near)` values; `Template::FLOOR` and a budget above 2000 are always checked too.
   Set `flat` only for zero-height props, which the harness checks with zero-height sites; `FitMode::Exact` containment is checked in the mesh's yawed local box.
3. Keep the template's unique behaviour assertions in focused tests beside the shared harness checks.
`testing` is compiled only under `#[cfg(test)]`, so no test code reaches release or WASM builds.

## Planned Consolidation Roadmap (#2627)

Tracker [#2627](https://github.com/neilsh/stunt-reel/issues/2627) carries the consolidation plan and its sub-issue DAG; this README grows with each landed step.
[#2628](https://github.com/neilsh/stunt-reel/issues/2628) documents the principles, files ADR 0072 and soft-freezes `open_model_gen`.
Foundation: [#2629](https://github.com/neilsh/stunt-reel/issues/2629) adds `space` (`Box3`, `Frame`, `Layout`, `Detail`), `colour`/`swatch` and `prelude`; [#2630](https://github.com/neilsh/stunt-reel/issues/2630) makes `Model` composable with transforms, `Look::NightLit`, `Template::FIT` and v1 `Joint`; [#2631](https://github.com/neilsh/stunt-reel/issues/2631) expands the geometry kernel (`Profile`, `extrude`, `Path`, `beam`, `sloped_slab`, arch/channel); [#2633](https://github.com/neilsh/stunt-reel/issues/2633) adds `register_templates!` and a shared invariant test harness.
Cross-crate and runtime: [#2632](https://github.com/neilsh/stunt-reel/issues/2632) adds `Exact` placement, flat/night pack gates, `pose_joints` smooth normals and serialization coverage.
Geometry and parts: [#2634](https://github.com/neilsh/stunt-reel/issues/2634) (needs-plan) adds caller-driven `loft`/`revolve`/`sweep`; [#2635](https://github.com/neilsh/stunt-reel/issues/2635) adds the 2D layered `Canvas`; [#2636](https://github.com/neilsh/stunt-reel/issues/2636) retrofits existing `parts/*` onto the unified `Box3`, `Colour` and `Model` contract.
Migration: [#2637](https://github.com/neilsh/stunt-reel/issues/2637) pilots one reconciled family into `parts.toml`; [#2638](https://github.com/neilsh/stunt-reel/issues/2638) retrofits and moves `tree`, `building` and the building-kind template under `src/templates/`; [#2576](https://github.com/neilsh/stunt-reel/issues/2576) retires the serialized masses form and makes `building` kind-only, with named recipes replacing the ten former masses rows.
