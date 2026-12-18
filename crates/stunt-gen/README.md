# stunt-gen

Open models built at load time from a pack's `[[recipe]]` rows ([ADR 0069](../../docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md)).
This crate is the consolidated home for new procedural open-model families and reusable parts ([ADR 0072](../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md)); it backs [`data/open/packs/stunt-gen.toml`](../../data/open/packs/stunt-gen.toml).
The legacy string-dispatched generators in [`crates/stunt-core/src/world/open_model_gen/`](../stunt-core/src/world/open_model_gen/mod.rs) are soft-frozen: only a data-only rebinding to an existing generator or a narrow defect fix that leaves its other users unchanged is allowed, and any other new or changed shape is a recipe here.

## Consolidation design principles (#2627)

1. Consolidate all new procedural models and reusable parts under `stunt-gen`; soft-freeze `open_model_gen` (rebinding and narrow defect fixes only) and delete legacy families only after running the Legacy Deletion Pack-Compatibility Checklist as `stunt-gen.toml` replaces them.
2. Draw inspiration from [`sand3d`](https://github.com/Sandflow-ai/sand3d/blob/main/docs/api.md)'s API (`Profile`, `extrude`, `loft`, `revolve`, `sweep`, `at`, `grid`, `ring`, `mirror`, `joint`, `facets`) using analogous names without tying to Python/Blender patterns (no string-keyed scene graphs, implicit global state, or 3D boolean CSG).
3. Follow idiomatic Rust and workspace best practices (value-oriented types, compile-time checked contracts, `unwrap_used`/`expect_used` `warn` lints promoted by Clippy `-D warnings`, metres + Y-up `[I1]`, degrees for user-facing angles).
4. Optimize for agent ergonomics and token efficiency (`crates/stunt-gen/README.md` as a concise LLM-sized API reference, single `prelude`, checked `Box3` box splitting, single-source recipe macro, shared invariant test harness).
5. Extract and use reusable parts whenever possible — reusability is more important than exact parity.

## Contract rules

What a caller must know before writing a recipe; the [module table](#current-public-surface-cratesstunt-gensrc) lists each module's main items, and [`model.rs`](src/model.rs) and [`recipe.rs`](src/recipe.rs) hold the full signatures.

1. **A recipe is pure.**
   A mesh is a function of its `Params`, its `Site` and its triangle budget, with no I/O, clock or globals; variation is drawn from a named `site.rng("stream")`, so a new stream never reshuffles an old one ([`rng.rs`](src/rng.rs)).
2. **Metres, `y` up, on the floor** ([coordinates below](#coordinates-units-and-non-goals)).
   A recipe is given `Site { size, seed, budget }` and implements `Recipe { NAME, FLOOR, FIT, Params, build, check }`.
3. **Spend the budget explicitly.**
   `Model::try_add(&mut budget, child)` charges `Budget::spend`, leaving model and budget untouched when it cannot pay, and `budget(tris, near)` takes a `shapes.csv` row's `tris` and `near` columns.
4. **Colour is true sRGB at the boundary.**
   Triangles carry unsnapped corner colours and palette index 0 for the caller to snap and recolour to the 256-entry island palette (`[I3]`), except `Look::NightLit` faces, which carry palette index 213; `Look` picks shading and `Model::lamp` places an `OP_DOT` lamp.
5. **`Recipe` is the registered whole-prop builder.**
   A `[[recipe]]` row names one in `RECIPES`, while `parts/` helpers return a `Model`, a typed value or a list of them and are not registered; internally a `Model` holds `ShadedSolid`s and an `OpenModelMesh` holds `MeshJoint`s (#2657).
6. **Composition flattens a child model.**
   `Model::place`/`place_each` copy a child through a `Frame`, `try_add` merges it whole, and `add_joint` records its solid range, which `finish` maps to a triangle range; there is no named scene graph.
7. **Joints are v1 single-axis.**
   `Joint { pivot, axis, operand }` turns a range of solids about `pivot` on a signed principal `axis` by a non-zero `u16` bank-word `operand`; a jointed child cannot carry lamps or an existing joint, and a jointed model may only be scaled or fitted uniformly.

## Coordinates, units and non-goals

The coordinate contract is `[I1]`: metres, right-handed with `y` up, models standing on `y = 0` and bottom-centred in `x` and `z`.
New recipe-facing rotation APIs will take degrees; existing low-level `solid.rs` angles (`Solid::yaw`, `PrismSpec::phase_radians`, and `tube`'s `phase`) take radians until the planned `space::Frame` retrofit adds degree-based transforms.
Colours are true sRGB `[u8; 3]` at this crate's boundary; the caller snaps and recolours them to the island palette (`[I3]`).
The crate is pure: no I/O, no clock, no globals, and a mesh is a function of its row, its box and its triangle budget.
Explicit non-goals: no 3D boolean CSG (`hole`, `pocket`, `fillet`), no post-process mesh decimation, no string-keyed scene graph, and no implicit global or thread-local `facets` state.

## Current public surface (`crates/stunt-gen/src/`)

| Module | Public items and role |
|---|---|
| [`lib.rs`](src/lib.rs) | Re-exports `Canvas`, `LAMP_HEIGHT_M`, `Colour`, `swatch`, `Canopy`, `FitMode`, `Joint`, `JointError`, `Look`, `Model`, `Profile`, `ProfileError`, `Budget`, `RECIPES`, `Recipe`, `RecipeError`, `Site`, `budget`, `build_row`, `check_row`, `Rng`, `mix`, `BallTier`, `Caps`, `ExtrudeError`, `SlopeAxis`, `Solid`, the `space` types (`Axis`, `Box3`, `BoxError`, `BoxFace`, `Detail`, `DetailTier`, `FaceFrame`, `Frame`, `Layout`, `Path`, `PathSample`, `Side`) and the `recipes::{building, tree}` module paths; declares the top-level modules below. |
| [`prelude.rs`](src/prelude.rs) | `use stunt_gen::prelude::*;` re-exports every item in the `lib.rs` row above except the `recipes::{building, tree}` module paths. |
| [`solid.rs`](src/solid.rs) | `Solid { verts, faces }`, `Face { v, smooth }`, `Axis::{X, Y, Z}`, `SideShading::{Faceted, Smooth}`, `BottomCap::{Open, Capped}`, `PrismSpec`, `TaperSides`, `BallTier::{Ring, Ico, Fine}` (`ALL`, `tris`); constructors `ball`, `prism(PrismSpec)`, `tube`, `strip`, `taper_sides`, `taper_box`, `facing`; methods `tris`, `corners`, `bounds`, `map`, `reflect`, `fit`, `yaw`, `lumpy`, `append`; helpers `cross`, `dot`, `unit`, `facet`, `bounds`. |
| [`model.rs`](src/model.rs) | `Model { new, add(solid, rgb, look), lamp(at, index), push(other), try_add(budget, child), place(child, frame), place_each(child, frames), add_joint(joint, child), tris, finish(size), finish_with(size, mode) }`; `Canopy { centre, radii }`; `Look::{Flat, Smooth, Canopy, FlatShaded, NightLit}`; `Joint { pivot, axis, operand }`, `JointError`, `FitMode::{Stretch, Exact}`; `finish` stretches solids to the prop box and builds the `OpenModelMesh` with true-sRGB corner colours, corner normals and lamps. |
| [`canvas.rs`](src/canvas.rs) | 2D layered metre-scale XZ ground painter: `Canvas { blank, filled, paint_rect, paint_profile, paint_convex, overpaint, strip, dashed_strip, lamp, into_model }` and `LAMP_HEIGHT_M`, clipping concave ear-clipped profiles into pairwise non-overlapping convex pieces under bounds with independent lamps. |
| [`recipe.rs`](src/recipe.rs) | `Site { size, seed, budget }` (`box3`, `detail`, `budget`, `rng`); `Recipe { NAME, FLOOR, FIT, Params, build, check }`; `register_recipes!` generates `RECIPES`, `build_row` and `check_row`; `budget(tris, near)`, `Budget::{spend, left}`; `#rrggbb` `parse_hex` used by `Colour`. Registry currently holds `tree`, `building`, `channel`, `monument`, `ramp`, `bin`, `wall` and `bridge`. |
| [`rng.rs`](src/rng.rs) | Deterministic `Rng` seeded by `(seed, stream name)` with `mix`; recipes draw from named streams so new streams never reshuffle existing ones. |
| [`colour.rs`](src/colour.rs) | True sRGB `Colour(pub [u8; 3])` with `rgb`, `hex`, `scale`, `darker`, `lighter`, `is_light`, `contrast` and `#rrggbb` deserialization; `swatch` holds the shared role colours (ground, materials, greys, paint, plants) recipes take from ([colour rule](../../docs/open-models/README.md#colour)). |
| [`profile.rs`](src/profile.rs) | Checked 2D simple `Profile` and `ProfileError`: constructors `rect`, `rounded_rect`, `circle`, `ngon`, `arch`, `u_channel`, `poly`; transforms `translate`, `scale`, `rotate_deg`; `points`, `area`, `triangles`, `triangle_points`. |
| [`space.rs`](src/space.rs) | Checked `Box3` (`try_new`, `from_size`, `from_min_max`, `unit`, `min`, `max`, `size`, `width`, `height`, `length`, `center`, `bottom_center`, `point_at`, `rect_xz`, `face_frame`, `slice_fraction`, `split`, `split2`, `inset`, `inset_all`, `on_top`, `beside`) and `BoxError`; `Frame` (`translate`, `yaw_deg`, `rotate_deg`, `mirror`, `then`, `apply_point`, `apply_vec`, `apply_normal`, `is_reflected`); `Axis::{X, Y, Z}` (`index`), `Side`, `BoxFace`, `FaceFrame` (`point_at`, `size`, `normal`, `sub`); `Layout` (`grid`, `ring`, `line`); `Path`/`PathSample` (`new`, `points`, `total_length`, `is_empty`, `at`, `samples`, `sample_count`, `station_frames`); `Detail::from_budget` and `DetailTier`. |
| [`parts/bands.rs`](src/parts/bands.rs) | Face-paint parts: `Face` (alias of `space::FaceFrame`), `Patch { rect, ink: Option<Colour> }`, `Patch::new`, `Run`, `runs(base, patches)`, `cost`, `paint(face, base, patches) -> Model`, `rect_solid`, `stripes(&[Colour], n, up)`, `checks`, `windows(ink: Colour, ...)`. |
| [`parts/front.rs`](src/parts/front.rs) | Frontage parts: `door(size, at, ink: Colour) -> Patch`, `SIGN`, `Shape`, `emblem(face, shape, ink: Colour, base: Colour, at, side) -> (Vec<Patch>, Model)`, `awning(face, s, t, depth, drop, inks: &[Colour], stripes) -> Model`. |
| [`parts/roof.rs`](src/parts/roof.rs) | Roof parts: `Roof` kinds, `RoofModel { model: Model, top: Option<FaceFrame> }`, `roof(Box3, Roof, Plan, ridge_along_x, low, roof_colour: Colour, wall_colour: Colour, barrel_facets) -> RoofModel`. |
| [`parts/wall.rs`](src/parts/wall.rs) | Wall geometry and attachment surfaces: `Plan`, re-exported `Side`, `OCTAGON_CUT`, `footprint(plan, rect) -> Vec<[f32; 2]>`, `walls(ring, y0, y1) -> Vec<FaceFrame>`, `facing(&[FaceFrame], Side) -> Option<usize>`. |
| [`parts/symbol.rs`](src/parts/symbol.rs), [`parts/text.rs`](src/parts/text.rs) | Decals and lettering: `Symbol`, `symbols(Symbol, count, ink: Colour, rect, size) -> Vec<Patch>`; `letters(text, ink: Colour, rect, size) -> Vec<Patch>`. |
| [`parts/curved_band.rs`](src/parts/curved_band.rs) | One closed curved band in a box: `curved_band(Box3, rise, thickness, detail: Detail, colour: Colour) -> Model` builds its upper and lower edges as one checked `Profile::poly` in the YZ plane and extrudes them across X with both caps. The footbridge deck and the bent arch share it with distinct rise and depth. |
| [`parts/ramp.rs`](src/parts/ramp.rs), [`parts/sawtooth.rs`](src/parts/sawtooth.rs), [`parts/stilts.rs`](src/parts/stilts.rs), [`parts/tiers.rs`](src/parts/tiers.rs) | Structural parts, no production callers yet: `ramp(from, to, width, colour: Colour) -> Model`, `ramp_in(Box3, Side, Colour) -> Model`; `sawtooth_roof(Box3, bays, Axis, glass: Colour, roof: Colour) -> Model`; `stilted_deck(Box3, thickness, posts, post: Colour, deck: Colour) -> Model`; `tiers(Box3, Side, steps, step_h: Option<f32>, colour: Colour) -> Model`. |
| [`parts/arcade.rs`](src/parts/arcade.rs) | Arcade wall parts, no production callers yet: `Head::{Flat, Round, Pointed}`, `Arcade { openings, opening_share, spring, head, sill }`, `arcade(Box3, along: Axis, Arcade, Detail, Colour) -> Model`; one closed comb-profile wall with equal bays and flat, round or pointed heads, plus a solid base under a positive sill. |
| [`parts/post.rs`](src/parts/post.rs), [`parts/planks.rs`](src/parts/planks.rs), [`parts/railing.rs`](src/parts/railing.rs), [`parts/truss.rs`](src/parts/truss.rs), [`parts/cable.rs`](src/parts/cable.rs) | Shared structural parts for the span, linear and tower families (#2757), no production callers yet; each returns one flat-look solid per kind of member: `post(base, height, half, Colour)`, `post_row(from, to, count, height, half, Colour)`, `spaced(from, to, count) -> Vec<[f32; 3]>`; `planks(Box3, along: Axis, count, gap, Colour, max_tris) -> Model` (fewer boards when `max_tris` is short, one slab when only one fits), `BOARD_TRIS`; `Railing { height, post_spacing, rails, post_half, rail_half }`, `Railing::new(height)`, `railing(Path<3>, Railing, Colour)`; `Pattern::{Warren, Pratt, Cross}`, `truss(lower: [p; 2], upper: [p; 2], bays, Pattern, half, Colour)`, `truss_in(Box3, along: Axis, bays, Pattern, half, Colour)`, `lattice_tower(Box3, top_share, bays, Pattern, half, Colour)`; `sag_curve(a, b, sag, segments) -> Vec<[f32; 3]>`, `cable(a, b, sag, half, Detail, Colour)` (`detail.facets` segments), `strut(a, b, half, Colour)` (one straight 12-triangle member). |
| [`recipes/tree.rs`](src/recipes/tree.rs) | The `Tree` recipe: `Tree`, `Species`, `TreeParams`. |
| [`recipes/building/mod.rs`](src/recipes/building/mod.rs) | The kind-only `Building` recipe: `Kind`, `Style`, `Feature`, `KindParams`, `design(p, site)`; internal `block`, `facade`, `gabled` and `variants` design modules. Its internal masses design and validation live in [`masses.rs`](src/recipes/building/masses.rs) and re-export `BuildingParams`, `Mass`, `Bands`, `Emblem`, `Awning`, `MASSES`, `DESIGN_MASSES` and `Axis`, with public `build_masses` and `check_masses` entry points. |
| [`recipes/channel.rs`](src/recipes/channel.rs) | The `Channel` recipe: `Kind::{Stepped, Pit, Trough, Ditch}`, `Params`; one shared sloped-bank construction for the four channel rows (#2576). |
| [`recipes/monument.rs`](src/recipes/monument.rs) | The `Monument` recipe: `Kind::Tank`, `Params`; a chequered base and an authored tank silhouette (#2576). |
| [`recipes/ramp.rs`](src/recipes/ramp.rs) | The `Ramp` recipe: `Kind::LowPlatform`, `Params`; a low pad, sloped ramp and patchwork-topped block (#2576). |
| [`recipes/bin.rs`](src/recipes/bin.rs) | The `Bin` recipe: `Kind::{TrashCan, Drum}`, `Params`; an octagonal body, dark lid and the existing crate-sign helper (#2576), or a red 12-sided drum with two pale hoops and a darker lid (#2334). |
| [`recipes/wall.rs`](src/recipes/wall.rs) | The `Wall` recipe: `Kind::{Diagonal, Backdrop, Flat, MuralStage, RuinShell, RuinArch, RuinChimney, RuinWall}`, `Params { kind, front, style, features }`; the stepped diagonal wall and doorway silhouette (#2576), a painted mountain backdrop on a timber frame, an olive or brick theatre flat, and a mural stage with wing flats and footlights, all built x-long (#2348); four ruin kinds (#2334), the shell turned to the box's long axis. |
| [`recipes/pole.rs`](src/recipes/pole.rs) | The `Pole` recipe: `Kind::{TrafficLight, SignalHead, GlobeLamp, LanternLamp, Windmill, Rocket, StreetLamp, UtilityPole}`, `Feature::{FlaredFoot, Guys, Transformer}`, `Params { kind, features }`; thin upright props built from boxes, posts, a ball and cables (#2341). |
| [`recipes/signboard.rs`](src/recipes/signboard.rs) | The `Signboard` recipe: `Kind::{Scoreboard, Notice}`, `Feature::Pennants`, `Params { kind, features }`; boards on tall legs built x-long (#2341). |
| [`recipes/bridge_arched.rs`](src/recipes/bridge_arched.rs) | Geometry for the `bridge` recipe's `footbridge` and `pier_bent` kinds: the footbridge as one humped closed deck band grounded at both approaches, and the bent as a narrower arch band under a cap, two grounded legs, feet and end blocks. |
| [`recipes/bridge.rs`](src/recipes/bridge.rs) | The `Bridge` recipe: `Kind::{TrussDeck, PillarPair, RopeFootbridge, RoadDeck, PlankDeck, RampDeck, PeakedRamp, Approach, BracedSpan, TrestleBent, PierWall, PierBlock, Abutment, Portal, Footbridge, PierBent}`, `Params { kind }`. Builds in the box's own orientation with `FitMode::Stretch`: a grey slab with a centre lane strip between two ochre Warren truss panels, two light-grey posts on footing blocks at the length ends, a brown sagging plank deck between four corner posts with two hand ropes, a grey road deck with a light stripe and edge rails, a brown board deck, a thin grey ramp deck, a brown peaked plank ramp, a ramp on a two-leg bent, a braced span, a two-leg trestle bent, a notched pink-brown pier wall, a pink-brown pier block, a stepped abutment with an arch opening, an arched pier portal, a humped footbridge or an arched two-leg trestle bent. |

## Arched bridge pilot (#2637)

The pilot's `footbridge` and `pier_bent` kinds now live in [`bridge`](src/recipes/bridge.rs), alongside the moved `tree` and `building` families and the #2576 named recipes.
The footbridge (`0x058A`) and pier bent (`0x05D8`) proportions and colours are designed from their box shapes, with no original mesh geometry or colour bytes read into the rows: the only parameter is `kind`, and both rows keep their existing prop boxes without explicit seeds (`site.rng` is unused).
The footbridge uses `#907c4c` olive-brown; the bent uses `#c0968c` pinkish-tan stone with `#b08c82` cap and end blocks.
The `curved_band` part carries the shared arched profile.
Both legacy bridge bindings, their square-mesh tie entries and the other #2330 rows stay untouched; the pilot deletes no legacy dispatcher entry.

## Adding a recipe

1. Implement `Recipe` in the recipe's module and add its type to the `register_recipes!` list in [`recipe.rs`](src/recipe.rs), which generates `RECIPES`, `build_row` and `check_row` from that single list.
2. Write the recipe's unit test with [`testing::check_recipe`](src/testing.rs), giving each row a `RecipeCase { label, params, toml, flat }` and passing `(tris, near)` pairs for real `budget(tris, near)` values; `Recipe::FLOOR` and a budget above 2000 are always checked too.
   Set `flat` only for zero-height props, which the harness checks with zero-height sites; `FitMode::Exact` containment is checked in the mesh's yawed local box.
3. Keep the recipe's unique behaviour assertions in focused tests beside the shared harness checks.
`testing` is compiled only under `#[cfg(test)]`, so no test code reaches release or WASM builds.

## Planned Consolidation Roadmap (#2627)

Tracker [#2627](https://github.com/neilsh/stunt-reel/issues/2627) carries the consolidation plan and its sub-issue DAG; this README grows with each landed step.
[#2628](https://github.com/neilsh/stunt-reel/issues/2628) documents the principles, files ADR 0072 and soft-freezes `open_model_gen`.
Foundation: [#2629](https://github.com/neilsh/stunt-reel/issues/2629) adds `space` (`Box3`, `Frame`, `Layout`, `Detail`), `colour`/`swatch` and `prelude`; [#2630](https://github.com/neilsh/stunt-reel/issues/2630) makes `Model` composable with transforms, `Look::NightLit`, `Recipe::FIT` and v1 `Joint`; [#2631](https://github.com/neilsh/stunt-reel/issues/2631) expands the geometry kernel (`Profile`, `extrude`, `Path`, `beam`, `sloped_slab`, arch/channel); [#2633](https://github.com/neilsh/stunt-reel/issues/2633) adds `register_recipes!` and a shared invariant test harness.
Cross-crate and runtime: [#2632](https://github.com/neilsh/stunt-reel/issues/2632) adds `Exact` placement, flat/night pack gates, `pose_joints` smooth normals and serialization coverage.
Geometry and parts: [#2634](https://github.com/neilsh/stunt-reel/issues/2634) (needs-plan) adds caller-driven `loft`/`revolve`/`sweep`; [#2635](https://github.com/neilsh/stunt-reel/issues/2635) adds the 2D layered `Canvas`; [#2636](https://github.com/neilsh/stunt-reel/issues/2636) retrofits existing `parts/*` onto the unified `Box3`, `Colour` and `Model` contract.
Migration: [#2637](https://github.com/neilsh/stunt-reel/issues/2637) pilots one reconciled family into `stunt-gen.toml`; [#2638](https://github.com/neilsh/stunt-reel/issues/2638) retrofits and moves `tree`, `building` and the building-kind recipe under `src/recipes/`; [#2576](https://github.com/neilsh/stunt-reel/issues/2576) retires the serialized masses form and makes `building` kind-only, with named recipes replacing the ten former masses rows.
