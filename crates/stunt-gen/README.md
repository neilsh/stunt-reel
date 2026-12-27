# stunt-gen

Open models built at load time from a pack's `[[recipe]]` rows ([ADR 0069](../../docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md)).
This crate is the consolidated home for new procedural open-model families and reusable parts ([ADR 0072](../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md)); it backs [`data/open/packs/stunt-gen/`](../../data/open/packs/stunt-gen/).
What is left of the string-dispatched generators, the wireframe floor and letter names in [`crates/stunt-core/src/world/open_model_gen/`](../stunt-core/src/world/open_model_gen/mod.rs) and the people in `open_model_person.rs`, is soft-frozen: only a data-only rebinding to an existing name, a narrow defect fix that leaves its other users unchanged, a ground mark on faces already painted (no geometry, colour or row change), or a night-gated glow on faces already painted (no geometry, colour, row or day-frame change) is allowed, and any other new or changed shape is a recipe here.

## Consolidation design principles (#2627)

1. Consolidate all new procedural models and reusable parts under `stunt-gen`; soft-freeze `open_model_gen` (rebinding, narrow defect fixes, ground marks and night glows only).
2. Draw inspiration from [`sand3d`](https://github.com/Sandflow-ai/sand3d/blob/main/docs/api.md)'s API (`Profile`, `extrude`, `loft`, `revolve`, `sweep`, `at`, `grid`, `ring`, `mirror`, `joint`, `facets`) using analogous names without tying to Python/Blender patterns (no string-keyed scene graphs, implicit global state, or 3D boolean CSG).
3. Follow idiomatic Rust and workspace best practices (value-oriented types, compile-time checked contracts, `unwrap_used`/`expect_used` `warn` lints promoted by Clippy `-D warnings`, metres + Y-up `[I1]`, degrees for user-facing angles).
4. Optimize for agent ergonomics and token efficiency (`crates/stunt-gen/README.md` as a concise LLM-sized API reference, single `prelude`, checked `Box3` box splitting, single-source recipe macro, shared invariant test harness).
5. Extract and use reusable parts whenever possible — reusability is more important than exact parity.

## Contract rules

What a caller must know before writing a recipe; the [module table](#current-public-surface-cratesstunt-gensrc) gives each non-recipe module's main items and each recipe module's role, and [`model.rs`](src/model.rs) and [`recipe.rs`](src/recipe.rs) hold the full signatures.

1. **A recipe is pure.**
   A mesh is a function of its `Params`, its `Site` and its triangle budget, with no I/O, clock or globals; variation is drawn from a named `site.rng("stream")`, so a new stream never reshuffles an old one ([`rng.rs`](src/rng.rs)).
2. **Metres, `y` up, on the floor** ([coordinates below](#coordinates-units-and-non-goals)).
   A recipe is given `Site { size, seed, budget }` and implements `Recipe { NAME, FLOOR, FIT, Params, build, fit, check }`; `FIT` defaults to `FitMode::Exact`.
3. **Spend the budget explicitly.**
   `Model::try_add(&mut budget, child)` charges `Budget::spend`, leaving model and budget untouched when it cannot pay, and `budget(tris, placed)` takes a `shapes.csv` row's `tris` and `near` columns, plus a far version's `placed` in `far-shapes.csv`.
4. **Colour is true sRGB at the boundary.**
   Triangles carry unsnapped corner colours and palette index 0 for the caller to snap and recolour to the 256-entry island palette (`[I3]`), except `Look::NightLit` faces, which carry palette index 213; `Look` picks shading, `Look::Windows` marks upright faces for the modern look's windows, `Look::Emissive` also a [light of the face's own](../../docs/modern-look-sky.md#time-of-day), by night or always, `Model::sheen` gives faces a [sheen](../../docs/modern-look-finishes.md#sheen), and `Model::lamp` places an `OP_DOT` lamp.
5. **`Recipe` is the registered whole-prop builder.**
   A `[[recipe]]` row names one in `RECIPES`, while `parts/` helpers return a `Model`, a typed value or a list of them and are not registered; internally a `Model` holds `ShadedSolid`s and an `OpenModelMesh` holds `MeshJoint`s (#2657).
6. **Composition flattens a child model.**
   `Model::place`/`place_each` copy a child through a `Frame`, `try_add` merges it whole (`try_add_solid` and `try_add_box` take one solid instead), and `add_joint` records its solid range, which `finish` maps to a triangle range; there is no named scene graph.
7. **Joints are v1 single-axis.**
   `Joint { pivot, axis, operand }` turns a range of solids about `pivot` on a signed principal `axis` by a non-zero `u16` bank-word `operand`; a jointed child cannot carry lamps or an existing joint, and a jointed model may only be scaled or fitted uniformly.

## Coordinates, units and non-goals

The coordinate contract is `[I1]`: metres, right-handed with `y` up, models standing on `y = 0` and bottom-centred in `x` and `z`.
The `yaw_deg` and `rotate_deg` methods take degrees; `Solid::yaw`, `PrismSpec::phase_radians` and `tube`'s `phase` take radians.
Colours are true sRGB `[u8; 3]` at this crate's boundary; the caller snaps and recolours them to the island palette (`[I3]`).
The crate is pure: no I/O, no clock, no globals, and a mesh is a function of its row, its box and its triangle budget.
Explicit non-goals: no 3D boolean CSG (`hole`, `pocket`, `fillet`), no post-process mesh decimation, no string-keyed scene graph, and no implicit global or thread-local `facets` state.

## Current public surface (`crates/stunt-gen/src/`)

The lists of registered recipes and of their kinds, styles and features are not repeated here.
The `register_recipes!` list in [`recipe.rs`](src/recipe.rs) names the registered recipes, and each recipe module's `Kind`, `Style` and `Feature` enums name its kinds, styles and features, where it has them (trees use `Species`).

| Module | Public items and role |
|---|---|
| [`lib.rs`](src/lib.rs) | Re-exports `Canvas`, `LAMP_HEIGHT_M`, `Colour`, `swatch`, `CurvePoint`, `cubic`, `quadratic`, `Canopy`, `FitMode`, `Joint`, `JointError`, `Look`, `Model`, `Profile`, `ProfileError`, `Budget`, `RECIPES`, `Recipe`, `RecipeError`, `Site`, `budget`, `build_row`, `check_row`, `Rng`, `mix`, `BallTier`, `Caps`, `Ends`, `ExtrudeError`, `LoftError`, `Round`, `SlopeAxis`, `Solid`, the `space` types (`Axis`, `Box3`, `BoxError`, `BoxFace`, `Detail`, `DetailTier`, `FaceFrame`, `Frame`, `Layout`, `Path`, `PathSample`, `Side`) and the `recipes::{building, tree}` module paths; declares the top-level modules below. |
| [`prelude.rs`](src/prelude.rs) | `use stunt_gen::prelude::*;` re-exports every item in the `lib.rs` row above except the `recipes::{building, tree}` module paths. |
| [`solid.rs`](src/solid.rs) | `Solid { verts, faces }`, `Face { v, smooth }`, `Axis::{X, Y, Z}`, `SideShading::{Faceted, Smooth}`, `BottomCap::{Open, Capped}`, `Caps`, `Ends::{Open, Closed}`, `ExtrudeError`, `LoftError`, `Round { axis, centre, radii, sides, turn }` (`ring(along, share)`; `turn` counts sides, not degrees; about `x` the radii run along `z` then `y`), `PrismSpec`, `TaperSides`, `BallTier::{Ring, Ico, Fine}` (`ALL`, `tris`); constructors `ball`, `prism(PrismSpec)`, `tube`, `strip`, `taper_sides`, `taper_box`, `facing`, `rod`, `circle(r, sides, turn)` (a `sweep` section); methods `tris`, `corners`, `bounds`, `map`, `reflect`, `fit`, `yaw`, `lumpy`, `append`, `two_sided` (both sides drawn, the back with its own vertices), `extrude`, `loft`, `revolve(round, stations, caps, shading)`, `plate(Box3, axis, outline, span)` (a closed extrusion in shares of the box), `sweep(section, path, up, ends, shading)`; helpers `cross`, `dot`, `unit`, `facet`, `bounds`. |
| [`decal.rs`](src/decal.rs) | `Model::try_decal`, `try_decal_as` and `try_decal_turning`: flat markings laid on the model's faces, emitted as the mesh's trailing decals; a turning one has a joint of its own on a still face. |
| [`model.rs`](src/model.rs) | `Model { new, add(solid, rgb, look), add_painted(solid, colours, look), lamp(at, index), push(other), try_add(budget, child), try_add_solid(budget, solid, rgb, look), try_add_box(budget, lo, hi, rgb), place(child, frame), place_each(child, frames), add_joint(joint, child), try_decal(budget, frame, reach, ring, colour), try_decal_as(.., look), try_decal_turning(.., colour, joint), ground(kind, matches_colour), ground_swatches, sheen(sheen, matches_colour), recolour_level(from, to), seat, tris, finish(size), finish_with(size, mode) }`; `Canopy { centre, radii }`; `Look::{Flat, Smooth, Gouraud, Canopy, FlatShaded, NightLit, Emissive(EmissiveMaterial), Windows(WindowMode)}`; `Joint { pivot, axis, operand }`, `JointError`, `FitMode::{Stretch, Exact}`; `GroundKind::{ByColour, Plain, Grass, Sand, Tarmac, Water}`, what the modern look draws a face past upright as; `Sheen::{Matt, Metal, Glass, Paint}`; `seat` centres the model in `x` and `z` and stands it on `y = 0` without scaling; `finish` stretches solids to the prop box and builds the `OpenModelMesh` with true-sRGB corner colours, corner normals and lamps. |
| [`canvas.rs`](src/canvas.rs) | 2D layered metre-scale XZ ground painter: `Canvas { blank, filled, paint_rect, paint_profile, paint_convex, overpaint, strip, dashed_strip, lamp, into_model }` and `LAMP_HEIGHT_M`, clipping concave ear-clipped profiles into pairwise non-overlapping convex pieces under bounds with independent lamps. |
| [`fit.rs`](src/fit.rs) | The size rule: `size_faults(mesh, size, &SizeRule)` returns each `SizeFault` of a model against its prop's box, within `FREE` (5%) a side, within the rule's `off` shares where it declares them, or, for a ground tile, edges to `SLOP` (1 mm) and either flat or the box's height; `face_bounds` gives the least and greatest corner it measures, decals left out. |
| [`recipe.rs`](src/recipe.rs) | `Site { size, seed, budget }` (`box3`, `detail`, `budget`, `rng`); `Recipe { NAME, FLOOR, FIT, Params, build, fit, check }` (`FIT` defaults to `FitMode::Exact`; `fit(params)` is the row's `FitMode`, `FIT` unless the recipe chooses by row); `register_recipes!` generates `RECIPES`, `build_row`, `build_row_as` (at a named `FitMode`) and `check_row`; `budget(tris, placed)`, `Budget::{spend, left}`; `#rrggbb` `parse_hex` used by `Colour`. |
| [`rng.rs`](src/rng.rs) | Deterministic `Rng` seeded by `(seed, stream name)` with `mix`; recipes draw from named streams so new streams never reshuffle existing ones. |
| [`colour.rs`](src/colour.rs) | True sRGB `Colour(pub [u8; 3])` with `rgb`, `hex`, `scale`, `darker`, `lighter`, `is_light`, `contrast` and `#rrggbb` deserialization; `swatch` holds the shared role colours (ground, materials, greys, paint, plants) recipes take from ([colour rule](../../docs/open-models/README.md#colour)). |
| [`curve.rs`](src/curve.rs) | Bezier curves: `quadratic(control, pieces)` and `cubic(control, pieces)` return `pieces + 1` `CurvePoint { position, slope }`s at even steps of the parameter, in any number of dimensions; `slope` is the derivative divided by the degree. `Path` spaces points by distance. |
| [`profile.rs`](src/profile.rs) | Checked 2D simple `Profile` and `ProfileError`: constructors `rect`, `rounded_rect`, `circle`, `ngon`, `arch`, `u_channel`, `poly`; transforms `translate`, `scale`, `rotate_deg`; `points`, `area`, `triangles`, `triangle_points`. |
| [`space.rs`](src/space.rs) | Checked `Box3` (`try_new`, `from_size`, `from_min_max`, `unit`, `min`, `max`, `size`, `width`, `height`, `length`, `has_volume`, `center`, `bottom_center`, `point_at`, `part(lo, hi)` (the box between two shares, flat allowed), `rect_xz`, `face_frame`, `slice_fraction`, `split`, `split2`, `inset`, `inset_all`, `on_top`, `beside`) and `BoxError`; `Frame` (`translate`, `yaw_deg`, `rotate_deg`, `mirror`, `then`, `apply_point`, `apply_vec`, `apply_normal`, `is_reflected`); `Axis::{X, Y, Z}` (`index`), `Side`, `BoxFace`, `FaceFrame` (`point_at`, `size`, `normal`, `sub`); `Layout` (`grid`, `ring`, `line`); `Path`/`PathSample` (`new`, `points`, `total_length`, `is_empty`, `at`, `samples`, `sample_count`, `station_frames`); `Detail::from_budget` and `DetailTier`. |
| [`parts/bands.rs`](src/parts/bands.rs) | Face-paint parts: `Face` (alias of `space::FaceFrame`), `Patch { rect, ink: Option<Colour>, window: WindowMode }`, `Patch::new`, `Patch::with_window` (the modern look's windows, `Look::Windows`), `Run`, `runs(base, patches)`, `cost`, `paint(face, base, patches) -> Model`, `rect_solid`, `stripes(&[Colour], n, up)`, `checks`, `windows(ink: Colour, ...)`. |
| [`parts/mark.rs`](src/parts/mark.rs) | Flat marks by the shares of a box: `Mark { frame, reach, ring, colour, look }` (`with_look`, `lay(model, budget)`, a decal), `On::{Top, Left, Right, Front, Back}`, `mark(Box3, On, reach, ring, colour: Colour) -> Mark`, `rect([s0, s1], [t0, t1])`, `roundel(centre, half)`, `quad(corners, out, reach, colour, budget, model)` for any flat quad (`UP` faces the sky) and `together(model, budget, lay)` for marks laid all or none. |
| [`parts/front.rs`](src/parts/front.rs) | Frontage parts: `door(size, at, ink: Colour) -> Patch`, `SIGN`, `Shape`, `emblem(face, shape, ink: Colour, base: Colour, at, side) -> (Vec<Patch>, Model)`, `awning(face, s, t, depth, drop, inks: &[Colour], stripes) -> Model`. |
| [`parts/roof.rs`](src/parts/roof.rs) | Roof parts: `Roof` kinds, `RoofModel { model: Model, top: Option<FaceFrame> }`, `roof(Box3, Roof, Plan, ridge_along_x, low, roof_colour: Colour, wall_colour: Colour, barrel_facets) -> RoofModel`. |
| [`parts/wall.rs`](src/parts/wall.rs) | Wall geometry and attachment surfaces: `Plan`, re-exported `Side`, `OCTAGON_CUT`, `footprint(plan, rect) -> Vec<[f32; 2]>`, `walls(ring, y0, y1) -> Vec<FaceFrame>`, `facing(&[FaceFrame], Side) -> Option<usize>`. |
| [`parts/symbol.rs`](src/parts/symbol.rs), [`parts/text.rs`](src/parts/text.rs) | Sign symbols and lettering: `Symbol`, `symbols(Symbol, count, ink: Colour, rect, size) -> Vec<Patch>`; `letters(text, ink: Colour, rect, size) -> Vec<Patch>`. |
| [`parts/curved_band.rs`](src/parts/curved_band.rs) | One closed curved band in a box: `curved_band(Box3, rise, thickness, detail: Detail, colour: Colour) -> Model` builds its upper and lower edges as one checked `Profile::poly` in the YZ plane and extrudes them across X with both caps. The footbridge deck and the bent arch share it with distinct rise and depth. |
| [`parts/limb.rs`](src/parts/limb.rs) | Bodies and limbs through oval sections: `Section { z, y, half_x, half }`, `s(..)`, `frame(Box3, x, &[Section], k)` and `limb(Box3, x, sides, &[Section]) -> Solid`. |
| [`parts/body.rs`](src/parts/body.rs) | Vehicle body parts: `Section { at, y0, belt, y1, bottom, shoulder, top }`, `body(Box3, &[Section], Colour) -> Model` (faceted hexagon-ring section loft), `cab(Box3, screen, paint: Colour, glass: Colour) -> Model` (truck cab with sloped windscreen and banded panes) and `heading([f32; 3], Option<Side>) -> ([f32; 3], Frame)` (local box size nose `+z` and yaw frame to the row's front). |
| [`parts/wheel.rs`](src/parts/wheel.rs) | Vehicle running gear: `Wheel { radius, width, sides, hub }` (`for_detail`, `drop`), `wheel(centre, Wheel, Side, tyre, hub) -> Model` (faceted tyre and proud hub disc), `axle(Box3, z, Wheel, tyre, hub) -> Model`, `axle_ends(Box3, z, Wheel)` (where that axle puts its wheels), `hub_holes(model, budget, centre, Wheel, Side, colour)` (five holes that turn on a `ROAD_HUB` hub), `bogie(Box3, Wheel, frame, tyre, hub) -> Model`, `track_run(Box3, road_wheels, Side, belt, wheel) -> Model` and `rounded_track` (the same, with a stadium-shaped belt). |
| [`parts/paint.rs`](src/parts/paint.rs) | Vehicle paints: `Paint` (24 named vehicle colours: swatch roles, their shades, and mauve, the midpoint of `RED` and `BLUE`), `Paint::ALL`, `colour(self) -> Colour` and `name(self) -> &'static str` (snake_case, serde name). |
| [`parts/ramp.rs`](src/parts/ramp.rs), [`parts/sawtooth.rs`](src/parts/sawtooth.rs), [`parts/stilts.rs`](src/parts/stilts.rs), [`parts/tiers.rs`](src/parts/tiers.rs) | Structural parts (`stilts` has no production callers yet): `ramp(from, to, width, colour: Colour) -> Model`, `ramp_in(Box3, Side, Colour) -> Model`; for a road on a grass bank along a centreline of `Station { at, top }`s (#2836, for the `ramp` and `interchange` recipes): `bank(&[Station], Bank, Colour) -> Model`, `road(&[Station], half, thick, Colour) -> Model`, `road_marks(model, budget, &slabs, &[Station], half, Marks)` and `road_line(model, budget, &slabs, &[Station], half, Colour)`, which lay flat decals on the road `slabs`; `sawtooth_roof(Box3, bays, Axis, glass: Colour, roof: Colour) -> Model`; `stilted_deck(Box3, thickness, posts, post: Colour, deck: Colour) -> Model`; `tiers(Box3, Side, steps, step_h: Option<f32>, colour: Colour) -> Model`. |
| [`parts/rock.rs`](src/parts/rock.rs) | Faceted rocks: `Rock { outline, peak, height, foot, crown, profile }` with `Profile::{Domed, Pointed}`, `rock(Box3, &Rock, &mut Rng) -> Solid` (a jittered loft from the outline to one summit — domed, rounding over, or pointed, straight to concave into a sharp point — or to a flat ring at `height` spanning `crown` of the outline when `crown` is above 0), `surface(Box3, points, tris, levels, fixed, &mut Rng) -> Solid` (a broken surface over `[p, q, height]` points, boundary and `fixed`-point midpoints exact so tiles meet and fixed regions stay put, walls below raised boundary edges), `prism(Box3, outline, foot, top) -> Solid` (a flat closed prism) and `tones(&Solid, Colour, &mut Rng) -> Vec<[u8; 3]>`. |
| [`parts/arcade.rs`](src/parts/arcade.rs) | Arcade wall parts: `Head::{Flat, Round, Pointed}`, `Arcade { openings, opening_share, spring, head, sill }`, `arcade(Box3, along: Axis, Arcade, Detail, Colour) -> Model`; one closed comb-profile wall with equal bays and flat, round or pointed heads, plus a solid base under a positive sill. |
| [`parts/post.rs`](src/parts/post.rs), [`parts/planks.rs`](src/parts/planks.rs), [`parts/railing.rs`](src/parts/railing.rs), [`parts/truss.rs`](src/parts/truss.rs), [`parts/cable.rs`](src/parts/cable.rs) | Shared structural parts for the span, linear and tower families (#2757); each returns one flat-look solid per kind of member: `post(base, height, half, Colour)`, `post_row(from, to, count, height, half, Colour)`, `spaced(from, to, count) -> Vec<[f32; 3]>`; `planks(Box3, along: Axis, count, gap, Colour, max_tris) -> Model` (fewer boards when `max_tris` is short, one slab when only one fits), `BOARD_TRIS`; `Railing { height, post_spacing, rails, post_half, rail_half }`, `Railing::new(height)`, `railing(Path<3>, Railing, Colour)`; `Pattern::{Warren, Pratt, Cross}`, `truss(lower: [p; 2], upper: [p; 2], bays, Pattern, half, Colour)`, `truss_in(Box3, along: Axis, bays, Pattern, half, Colour)`, `lattice_tower(Box3, top_share, bays, Pattern, half, Colour)`; `sag_curve(a, b, sag, segments) -> Vec<[f32; 3]>`, `cable(a, b, sag, half, Detail, Colour)` (`detail.facets` segments), `strut(a, b, half, Colour)` (one straight 12-triangle member). |
| [`recipes/egg.rs`](src/recipes/egg.rs) | A hen's egg lying on its side, or a fried egg. |
| [`recipes/flag.rs`](src/recipes/flag.rs) | Cloth flags on poles: a folded two-faced cloth in the named patterns. |
| [`recipes/plane/`](src/recipes/plane/mod.rs) | Planes from a `PlaneSpec` row, fitted to the box: fuselage, wings, tail, hulls, struts, engines, gear, pilot, rider and painted markings. |
| [`recipes/paraglider.rs`](src/recipes/paraglider.rs) | A ram-air paraglider: an arced canopy, suspension lines and a seated pilot. |
| [`recipes/tree/`](src/recipes/tree/mod.rs) | Trees and plants by species. |
| [`recipes/vessel/mod.rs`](src/recipes/vessel/mod.rs) | Low-polygon vessels, built bow-first in the local box each row names. |
| [`recipes/building/mod.rs`](src/recipes/building/mod.rs) | Buildings, each drawn by a seeded design from the row's kind, style and features and the prop's box. |
| [`recipes/canal.rs`](src/recipes/canal.rs) | Canal pieces such as cuts and road crossings, built along `z` from one shared cross-section. |
| [`recipes/carrier_section/mod.rs`](src/recipes/carrier_section/mod.rs) | Aircraft-carrier sections with a continuous 5 m flight deck, hulls and island superstructure on a `-x` sponson. |
| [`recipes/channel.rs`](src/recipes/channel.rs) | Channel-shaped ground features, such as a ditch between two sloped banks. |
| [`recipes/monument.rs`](src/recipes/monument.rs) | Monument props, such as a tank on a chequered base. |
| [`recipes/ramp.rs`](src/recipes/ramp.rs) | Ramp pieces, such as highway pieces on grass banks. |
| [`recipes/balloon.rs`](src/recipes/balloon.rs) | Hot-air balloons: a shaded patterned envelope over a basket. |
| [`recipes/bin.rs`](src/recipes/bin.rs) | Bin props, such as trash cans. |
| [`recipes/wall.rs`](src/recipes/wall.rs) | Wall-like props, such as walls, backdrops and ruins. |
| [`recipes/line.rs`](src/recipes/line.rs) | Line props, such as power-line spans, wires and pylons, built in the box's own orientation. |
| [`recipes/prod_tool.rs`](src/recipes/prod_tool.rs) | The film set's own markers: white rectangle frames and balls. |
| [`recipes/pole.rs`](src/recipes/pole.rs) | Pole props such as traffic lights, lamps and utility poles, built in the final box orientation. |
| [`recipes/signboard/`](src/recipes/signboard/mod.rs) | Boards on legs and gantries, such as scoreboards, built in the final box orientation, the two-faced ferry sign, the emergency call box, the give-way sign, and the marker signs (roadside boards, blade signs, targets, logo and braced boards, giant hands and totem poles). |
| [`recipes/stadium/mod.rs`](src/recipes/stadium/mod.rs) | Stadium structures, built at yaw 0 in the box as given, with `front` turning the plan. |
| [`recipes/stonehenge.rs`](src/recipes/stonehenge.rs) | Stonehenge's sarsens, trilithons and fallen stones, authored on the top view with `+z` north and `-x` east. |
| [`recipes/interchange/mod.rs`](src/recipes/interchange/mod.rs) | Interchange pieces, such as slip quadrants and hills joined by a road. |
| [`recipes/military/`](src/recipes/military/) | Military ground vehicles, guns, ordnance and installations, built nose on `+z` in the box's own orientation. |
| [`recipes/islet.rs`](src/recipes/islet.rs) | Lighthouses and towers on their rock, island or yard, built in the box's own orientation. |
| [`recipes/landmark/mod.rs`](src/recipes/landmark/mod.rs) | Landmarks, one kind per real place or per kind of landmark structure, built in the box's own orientation from solids; the Sphinx leaves out faces no one sees from outside. |
| [`recipes/bridge_arched.rs`](src/recipes/bridge_arched.rs) | Arched footbridge and trestle-bent geometry for `bridge`, built from the shared `curved_band` part. |
| [`recipes/flat_tile/`](src/recipes/flat_tile/mod.rs) | Flat ground tiles, painted in layers with `Canvas`, and bending roads. |
| [`recipes/harbour.rs`](src/recipes/harbour.rs) | Waterside pieces, such as quays and jetties. |
| [`recipes/bridge.rs`](src/recipes/bridge.rs) | Bridge pieces, such as decks, ramps and piers, built in the final box orientation with `z` along the length, except where a kind's module says `x`. |
| [`recipes/bridge_towers.rs`](src/recipes/bridge_towers.rs) | Pylon-frame, tower-wall and viaduct geometry for `bridge` (#2338). |
| [`recipes/bridge_approach.rs`](src/recipes/bridge_approach.rs) | One climb of a long road ramp on a two-leg pier. |
| [`recipes/bridge_cable.rs`](src/recipes/bridge_cable.rs) | Half of a suspension bridge's main cable, with hangers and lamps. |
| [`recipes/bridge_portal.rs`](src/recipes/bridge_portal.rs) | The arched stone tunnel mouth with wing walls. |
| [`recipes/bridge_half_arch.rs`](src/recipes/bridge_half_arch.rs) | Half a braced steel arch along `x`. |
| [`recipes/bridge_road_span.rs`](src/recipes/bridge_road_span.rs) | A level road deck along `x` with lattice side rails. |
| [`recipes/bridge_gate.rs`](src/recipes/bridge_gate.rs) | A stone gatehouse with a pointed passage and battlements. |
| [`recipes/bridge_overpass.rs`](src/recipes/bridge_overpass.rs) | A road overpass between two end piers. |
| [`recipes/bridge_twin_beam.rs`](src/recipes/bridge_twin_beam.rs) | Two lattice girders along `x` with cross ties. |
| [`recipes/bridge_mound_span.rs`](src/recipes/bridge_mound_span.rs) | A road bridge between two grassed mounds, under a bow arch. |
| [`recipes/bridge_long_truss.rs`](src/recipes/bridge_long_truss.rs) | A long truss bridge with two humps, seen from far off. |
| [`recipes/tent/`](src/recipes/tent/mod.rs) | Tents: a ridge tent, a striped pavilion, a sixteen-sided big top and a tipi, facing `+z`. |
| [`recipes/tower/`](src/recipes/tower/mod.rs) | Towers and masts: a water tower, an oil rig, a radio mast, a lookout tower, control towers, a watch tower, a tower crane and a round storage tank, built in the box's own orientation (#2338, #3464). |
| [`recipes/gravestone.rs`](src/recipes/gravestone.rs) | Grave markers, such as crosses and headstones, facing `+z`. |
| [`recipes/barrier.rs`](src/recipes/barrier.rs) | Barrier arms, such as a lowered crossing arm. |
| [`recipes/fence.rs`](src/recipes/fence.rs) | Fence structures. |
| [`recipes/grounds.rs`](src/recipes/grounds.rs) | Earthworks and their landscaping, parking decks, the far airport tiles and a road tunnel's rock mouth and hill sides. |
| [`recipes/playground/mod.rs`](src/recipes/playground/mod.rs) | Playground, park and fairground pieces such as slides, swings, benches, fountains, a ferris wheel and a beach court. |
| [`recipes/trough.rs`](src/recipes/trough.rs) | Water troughs. |
| [`recipes/hedge/`](src/recipes/hedge/mod.rs) | Clipped hedges, a straight run, a corner, a diagonal run or a maze, as lightly lumpy bodies. |
| [`recipes/windmill.rs`](src/recipes/windmill.rs) | Windmills. |
| [`recipes/vehicle/mod.rs`](src/recipes/vehicle/mod.rs) | Vehicles, built nose `+z` in the local box. |
| [`recipes/suspension_bridge.rs`](src/recipes/suspension_bridge.rs) | The red suspension bridge: towers, deck spans and main cable spans in real metres, so that neighbouring pieces meet. |
| [`recipes/animal/`](src/recipes/animal/mod.rs) | Animals lofted through oval sections, head toward `+z`, or `+x` in a box longer along `x`. |
| [`recipes/flyer/`](src/recipes/flyer/mod.rs) | A raptor and a pterosaur in box shares, wings still. |
| [`recipes/set_piece/`](src/recipes/set_piece/mod.rs) | Film-set and yard pieces, such as movie cameras, a road checkpoint and a mailbox. |
| [`recipes/helicopter/`](src/recipes/helicopter/mod.rs) | Helicopters in exact box metres, every rotor jointed on the propeller word. |
| [`recipes/hill/`](src/recipes/hill/mod.rs) | Hills beside a climbing road, corner slopes and rock faces, rock mounds, golf holes and a park square. |
| [`recipes/canyon/`](src/recipes/canyon/mod.rs) | Desert canyon tiles and sand mesas: flat-topped rock, ramps, shards and peaks, with dry pans, pools and a dam, a natural rock arch, road ledges and bored tunnel mountains. |
| [`recipes/crag/mod.rs`](src/recipes/crag/mod.rs) | Rock crags: boulders (the sample three stones and the wide `slab` layout), banks built from subdivided surfaces and stones — the ledge and wedge samples, turf wedges, a turf-topped ridge wall, a turf-crested fin, a bare spine, a vee ledge, a masonry sea wall, a spur, a slope, a fin and a pair (`banks.rs`) — tunnel mountains with straight or bent passages and masonry mouth frames (`bored.rs`), a distant olive army camp (`camp.rs`), and standing spires by layout — capped, horn, mesa, scattered spikes, shards, twin, blades, jagged and cluster (`spires.rs`) — built in the box's own orientation. |

## Arched bridge pilot (#2637)

The pilot's `footbridge` and `pier_bent` kinds now live in [`bridge`](src/recipes/bridge.rs), alongside the moved `tree` and `building` families and the #2576 named recipes.
The footbridge (`0x058A`) and pier bent (`0x05D8`) proportions and colours are designed from their box shapes, with no original mesh geometry or colour bytes read into the rows: the only parameter is `kind`, and both rows keep their existing prop boxes without explicit seeds (`site.rng` is unused).
The footbridge uses `#907c4c` olive-brown; the bent uses `#c0968c` pinkish-tan stone with `#b08c82` cap and end blocks.
The `curved_band` part carries the shared arched profile.
Both legacy bridge bindings, their square-mesh tie entries and the other #2330 rows stay untouched; the pilot deletes no legacy dispatcher entry.

## Adding a recipe

1. Implement `Recipe` in the recipe's module and add its type to the `register_recipes!` list in [`recipe.rs`](src/recipe.rs), which generates `RECIPES`, `build_row` and `check_row` from that single list.
   `FIT` defaults to `FitMode::Exact`, so omit it unless opting out.
2. Write the recipe's unit test with [`testing::check_recipe`](src/testing.rs), giving each row a `RecipeCase { label, params, toml, flat }` and passing `(tris, placed)` pairs for real `budget(tris, placed)` values; `Recipe::FLOOR` and a budget above 2000 are always checked too, and every case's `Recipe::fit` must be `CheckOpts::fit`.
   `testing::check_rows` takes its boxes and budgets from committed rows instead, for a kind that draws at true size; a site under `Recipe::FLOOR` is only checked for aligned corner data, and the below-floor budgets still run.
   Set `flat` only for zero-height props, which the harness checks with zero-height sites; a `FitMode::Exact` mesh is checked in its yawed local box by [`fit.rs`](src/fit.rs): no more than 5% too long or past a side, on the floor, and a ground tile on the box's edges, flat or filling its height; only its row can fault it as short or off-centre.
3. Keep the recipe's unique behaviour assertions in focused tests beside the shared harness checks.
`testing` is compiled only under `#[cfg(test)]`, so no test code reaches release or WASM builds.

## Planned Consolidation Roadmap (#2627)

Tracker [#2627](https://github.com/neilsh/stunt-reel/issues/2627) carries the consolidation plan and its sub-issue DAG; this README grows with each landed step.
[#2628](https://github.com/neilsh/stunt-reel/issues/2628) documents the principles, files ADR 0072 and soft-freezes `open_model_gen`.
Foundation: [#2629](https://github.com/neilsh/stunt-reel/issues/2629) adds `space` (`Box3`, `Frame`, `Layout`, `Detail`), `colour`/`swatch` and `prelude`; [#2630](https://github.com/neilsh/stunt-reel/issues/2630) makes `Model` composable with transforms, `Look::NightLit`, `Recipe::FIT` and v1 `Joint`; [#2631](https://github.com/neilsh/stunt-reel/issues/2631) expands the geometry kernel (`Profile`, `extrude`, `Path`, `beam`, `sloped_slab`, arch/channel); [#2633](https://github.com/neilsh/stunt-reel/issues/2633) adds `register_recipes!` and a shared invariant test harness.
Cross-crate and runtime: [#2632](https://github.com/neilsh/stunt-reel/issues/2632) adds `Exact` placement, flat/night pack gates, `pose_joints` smooth normals and serialization coverage.
Geometry and parts: [#2634](https://github.com/neilsh/stunt-reel/issues/2634) added caller-driven `revolve` and `sweep` to the ring-matched `loft` in `solid.rs`; [#2635](https://github.com/neilsh/stunt-reel/issues/2635) adds the 2D layered `Canvas`; [#2636](https://github.com/neilsh/stunt-reel/issues/2636) retrofits existing `parts/*` onto the unified `Box3`, `Colour` and `Model` contract.
Migration: [#2637](https://github.com/neilsh/stunt-reel/issues/2637) pilots one reconciled family into `stunt-gen/`; [#2638](https://github.com/neilsh/stunt-reel/issues/2638) retrofits and moves `tree`, `building` and the building-kind recipe under `src/recipes/`; [#2576](https://github.com/neilsh/stunt-reel/issues/2576) retires the serialized masses form and makes `building` kind-only, with named recipes replacing the ten former masses rows.
