# Plan: play stock films on a clean-room island file

**Issue:** [#1846](https://github.com/neilsh/stunt-reel/issues/1846).
**Goal:** CTRY, LAND and TRAINTNL render with no `MAP.BIN`, `SCENERY.*` or `ANCHORPT.DAT` present, on a world built from one committed file of simplified features.
**Scope change (Neil, 2026-12-05):** no extractor is committed.
The values were derived once by throwaway scratch analysis outside the repo and are hand-checked into the committed file; the plan ships only that file and the stand-in world path.

Each step is marked **dsh** (DeepSeek-ready: exact files, signatures, tests, acceptance command) or **Claude** (judgement, cross-cutting wiring, review or data).

## The derived values

`features-draft.toml` held every value with its derivation in comments (removed; superseded by `data/island/features.toml`); the scratch scripts are in the project files (`1846-clean-island/`), not the repo.

| Feature | Count | Source |
| :--- | :--- | :--- |
| City grids | 2 (384 × 386 m, 352 × 338 m, 64 m blocks) | 877 of 1,139 road tiles; the other 16 clusters are left out |
| Runways | 4 (896, 808, 640, 320 m long) | 45 runway tiles in 4 strips |
| Rails | 2 straight lines (8,636 m and 4,604 m, 2 m wide) | 3,312 track tiles in 2 clusters |
| Coast | centre (701, 1032), radius 9200 m | land centroid of 124 top-level `MAP.BIN` patches less sea colour 76 |
| Tunnels | 1 (16 × 12 × 12 m, on rail 1) | 3 tiles: two portals and a cap at x −1162…−1146, z 7273 |

Findings the plan relies on:

- **CTRY passes through no tunnel.**
  `map-contacts` gives it 4 contact placements: a farm patch, a field, a barn (533 solid ticks) and a small prop; TRAINTNL is the only stock film of the three that enters a tunnel.
  The issue's "at least CTRY, TRAINTNL" is narrowed to TRAINTNL.
- **LAND**'s only solid or box contacts are 7 of the 808 m runway's tiles (x 5104…5488, z 6900).
- **The equal-area coast disc fails.**
  Land area is 151.4 km², an equal-area radius of 6943 m, which puts the north grid, rail 1's east end and both east runways in the sea; the draft uses the farthest feature corner (9058 m) plus margin.
- **The fourth runway is at sea**: its centre lies inside a sea-colour patch, so it is a deck, not an airfield.

## Steps

### 1. Core types and strip mesh (dsh)

- **File:** new `crates/stunt-core/src/world/stand_in.rs`, `mod stand_in;` and re-exports in `crates/stunt-core/src/world/mod.rs`.
- **Types** (plain data, no serde, `[I7]`):
  ```rust
  pub struct IslandFeatures { pub coast: Coast, pub grids: Vec<CityGrid>, pub runways: Vec<Runway>, pub rails: Vec<Rail>, pub tunnels: Vec<Tunnel> }
  pub struct Coast { pub centre: [f32; 2], pub radius: f32 }
  pub struct CityGrid { pub corner: [f32; 2], pub size: [f32; 2], pub heading_deg: f32, pub block: f32, pub road_width: f32 }
  pub struct Runway { pub ends: [[f32; 2]; 2], pub width: f32 }
  pub struct Rail { pub points: Vec<[f32; 2]>, pub width: f32 }
  pub struct Tunnel { pub min: [f32; 3], pub max: [f32; 3], pub axis: TunnelAxis }
  pub enum TunnelAxis { X, Z }
  ```
- **Functions:**
  `pub fn strip_quads(a: [f32; 2], b: [f32; 2], width: f32) -> [[f32; 2]; 4]` (corners, counter-clockwise seen from +y);
  `pub fn grid_streets(grid: &CityGrid) -> Vec<([f32; 2], [f32; 2])>` (centre lines: every `block` across each axis, both edges included, rotated by `heading_deg` about `corner`);
  `pub fn tunnel_faces(t: &Tunnel) -> Vec<[[f32; 3]; 4]>` (four faces, the two ends along `axis` left open).
- **Tests** (`#[cfg(test)] mod tests` in the file): a 128 × 128 grid with block 64 yields 3 + 3 streets; a strip from (0,0) to (10,0) width 2 has corners at z = ±1; `tunnel_faces` returns 4 faces, none with all four corners at `min.x` or `max.x` for axis X.
- **Acceptance:** `mise run check-rust`.

### 2. Stand-in world assembly (Claude, then dsh for tests)

- **File:** `stand_in.rs`, `pub fn build_stand_in_world(features: &IslandFeatures) -> World`.
- Builds one `SodModelIr` (`WORLD_BASE` with a `GROUND_NODE` child, reusing `world/mesh.rs`'s ocean quad and `push_flat_quad` helpers): the ocean quad at y = −1, a 64-sided ground disc at y = 0, streets, runways and rails as coplanar decals at y = 0 (`[I5]`), and tunnel faces as solid quads.
  Every other `World` field is empty; `terrain` is a flat `TerrainSurface` over the disc so shadows and ground probes see y = 0.
  The hand-built `World { .. }` values in `scene/film.rs` tests (from line 1278) are the template.
- **Palette indices** (`[I3]`): ground, sea, road, runway, rail, tunnel wall as named constants; values chosen by Claude from the indices the retail render shows for those surfaces (sea 76 and land 195 are `MAP.BIN`'s); decision 4 below.
- **Tests (dsh):** a features value with one of each kind builds a world whose `ir` has the expected node names, whose `bounds` reach the disc radius, and whose `terrain.plane_near(centre, 0)` is y = 0.
- **Acceptance:** `mise run check-rust`.

### 3. Scene seam (Claude)

- Add `pub stand_in: Option<&'a IslandFeatures>` to `SceneInputs` (`scene/film.rs`); `load_with_timeline` uses `build_stand_in_world` when it is `Some`, skipping the scenery walk and `build_world_placed`.
  Update every `SceneInputs { .. }` literal (`stunt-cli/src/scene/mod.rs`, `stunt-core/tests/it/scene_test.rs`, `stunt-gltf/tests/it/*`) with `stand_in: None`.
- `OP_TAP` and anchored shapes resolve against an empty anchor table, as they already do when `ANCHORPT.DAT` is missing.
- **Acceptance:** `mise run check-rust`; existing scene tests unchanged.

### 4. Committed file and its reader (dsh for the reader, Claude for the data)

- **Data (Claude):** `data/island/features.toml` (path decision 1), copied from the hand-checked draft, comments kept; `NOTICE.md` § Game-derived data gains an entry naming the file as committed game-derived functional data (positions and sizes only, no shape, name or byte of a game file).
- **Reader (dsh):** new `crates/stunt-cli/src/island_features.rs`, serde DTOs mirroring the TOML (`toml` is already a stunt-cli dependency) and `pub fn read_island_features(path: &Path) -> Result<IslandFeatures, String>`, rejecting a non-positive width, radius or block, and a rail with fewer than 2 points.
- **Tests (dsh):** parse the committed file: 2 grids, 4 runways, 2 rails, 1 tunnel, radius 9200; parse an inline string with `width = 0` and assert the error names the field.
- **Acceptance:** `mise run check-rust`.

### 5. CLI path (Claude)

- `stunt-cli/src/scene/mod.rs` `build_film_scene`: when `ANCHORPT.DAT`, `MAP.BIN` and `SCENERY.scn` are all absent, or on a new `--stand-in-island` flag, read `data/island/features.toml` (found from the repo root, overridable by `--island-features <path>`) and pass `stand_in: Some(..)`; print `[stuntreel] scene: stand-in island (<n> features)`.
  A partial set of retail files keeps today's behaviour and warns.
- A CLI test with a synthetic film and no SIDATA files asserts the stand-in line and a non-empty world.
- **Acceptance:** `mise run check`.

### 6. Renders and the record (Claude)

- In a scratch copy of the game tree with `MAP.BIN`, `SCENERY.*` and `ANCHORPT.DAT` removed, render CTRY, LAND and TRAINTNL; render the same frames with retail data; commit side-by-side sheets in `work/2026-12/1846_clean-island-features/images/` (comparison images per `NOTICE.md` § Illustrative comparison images) and link them in the PR.
- Record the stand-in path in `docs/ARCHITECTURE.md` routing and a short `research/` or `docs/` section on what the stand-in leaves out (props, terrain relief, interior water, the CTRY barn).
- Fresh review per AGENTS.md § Committing 5 (NOTICE, docs, research), `mise run check`, PR, README `outcome`.

### 7. Props file values (Claude, scratch only)

Scope added by Neil on 2026-12-05: a committed `props.toml` beside `features.toml`, one row per shape id the stock vault films use (actors and `.SET` props), so actors render without retail shapes.
- **Scratch derivation** (outside the repo, no committed extractor): collect every actor shape id from the stock `VAULT` films' slices and every prop id from their `.SET` files; for each, read the decoded `SodModelIr` extent (min/max in `[I1]` metres, pivot at the origin implied) and the `map-contacts` flags (`solids`, `flat`).
  Hand-assign a class word and the flags; draft in this folder as `props-draft.toml` for review.
- **Row schema:** `[[prop]] id = 0x0123` (the film's own shape reference, needed to match a film actor; no name), `min = [x, y, z]`, `max = [x, y, z]`, `class = "plane" | "car" | "train" | "boat" | "building" | "ramp" | "person" | "tile" | "other"`, `solid = bool`, `pass_through = bool`, `flat = bool`, and `sprite = bool` for explosion and smoke sprites.
- The `NOTICE.md` entry of step 4 names both files.

### 8. Props reader and stand-in actors (dsh for the reader and mesh, Claude for the wiring)

- **Core (dsh):** in `world/stand_in.rs`, `pub struct PropStandIn { pub id: u16, pub min: [f32; 3], pub max: [f32; 3], pub class: PropClass, pub solid: bool, pub pass_through: bool, pub flat: bool, pub sprite: bool }`, `pub enum PropClass { Plane, Car, Train, Boat, Building, Ramp, Person, Tile, Other }`, `pub const fn class_colour(c: PropClass) -> u8`, and `pub fn stand_in_shape(p: &PropStandIn) -> SodModelIr`: a flat-shaded box over `min..max` in the class colour; a pass-through prop omits its two faces across the longest horizontal axis; a flat tile is one quad at `min.y`; a sprite is a unit icosphere the scene scales by its age.
  Tests: a box has 6 faces, a pass-through 4, a flat tile 1; colours are distinct per class.
- **Reader (dsh):** `read_props(path) -> Result<Vec<PropStandIn>, String>` in `stunt-cli/src/island_features.rs`; tests parse the committed file and reject `min > max` on any axis.
- **Wiring (Claude):** with no retail shapes, `SceneInputs.shapes` is `None`; `load_with_timeline` fills the scene's shape map from the stand-ins for every actor and `.SET` id, so film poses place them unchanged; the sprite path draws the sphere grown over the sprite's life instead of its cels.
  An id the file lacks draws a 1 m `other` box and is counted in the scene report.
- **Acceptance:** `mise run check`; the three films render with no `RES` files at all as well as no SIDATA files, in step 6's sheets.

## Decisions for Neil

1. **Path**: `data/island/features.toml` (issue's suggestion) or under `crates/stunt-cli/`.
2. **Coast radius**: 9200 m (covers every feature, land disc ~1.7× retail land area) or the equal-area 6943 m with features outside the disc dropped or the centre moved; or the minimum enclosing circle of the features (centre (72, 683), radius 8726 m) plus margin.
3. **What to keep**: the at-sea runway (a deck), the 128 × 634 m road strip and the 16 small road clusters are out of the draft; CTRY's stunt hits a barn the stand-in does not have, its car is inside the barn's solid for 533 ticks, which the stand-in shows as open ground unless a barn box is added (a sixth feature kind).
4. **Colours**: palette indices for road, runway, rail and tunnel (step 2).
5. **Road width**: 8 m stand-in for the grids' streets (the tiles are 2–16 m strips).
6. **Props acceptance**: whether the films must also render with no `RES` shapes (step 8), or the props file is a fallback only for missing shapes.
7. **Shape ids in the props file**: the issue says no shape ids in the island file; the props file needs the id to match a film's actor, so it keeps ids but no names.

## Amendments at implementation (2026-12-05)

Neil answered the decisions with the recommendations (issue comment), and the plan review (PR 1847 comment 7447274682) found five blocking points; the implementation follows these, which override the steps above where they differ.

- **Decisions.** Path `data/island/features.toml`; coast centre (701, 1032), radius 9200 m (about 1.76× the land's 151.4 km²); the 320 m at-sea runway is kept as a strip on the disc; the road strip and the 15 small road clusters are left out; streets 8 m; `props.toml` keeps shape ids without names; stand-in shapes fill in only for shapes the game files do not supply.
- **Equal-area disc.** At radius 6943 m grid 1, grid 2, both east runways and LAND's 808 m runway lie wholly in the sea, and both ends of rail 1, rail 2's east end and the at-sea runway partly; it was not chosen. The 9200 m disc is about 1.76× the land's area.
- **Rails** are 1 m wide, as every track tile measures 4 × 1 m.
- **Grids** carry a per-axis street `offset` from `corner`; grid 2's z-running streets are 31 m in from its corner's x.
- **`[I7]` and NOTICE.md** both name the two data files as a documented exception.
- **Boxes.** Tunnels and the CTRY barn are one `[[box]]` kind with a class and an optional open axis; the barn is open along x, because CTRY's plane tries to fly through it and fails (Neil, 2026-12-05).
- **Props** are carried by a `stand_in_props` field of `SceneInputs`; actor flags are hand-set, not from `map-contacts`; sprites (explosions, smoke) are a static icosahedron for now.
- **Colours.** Sea is the game's ocean index 208 (`MAP.BIN`'s sea code 76 is a map colour code, palette 76 being tan), land 195, roads, runways and rails dark greys.
- **Not built.** The stand-in is opt-in (`--stand-in-island[=DIR]`, default `data/island` found upward from the working directory or the executable), not an automatic fallback when the scenery files are missing, and there is no `--island-features`; stand-ins fill only actor shapes, not `.SET` props, and the scene report does not count them; the world's `terrain` is empty, so ground probes find no surface; there is no CLI or film-level test of the stand-in path, only unit tests of the geometry and the reader.
- **Pictures** (retail, stand-in with game shapes, stand-in with no game files) are in the project files under `1846-clean-island/renders/`, not committed, as `NOTICE.md` § Illustrative comparison images covers captures beside renders, not two renders.
- **Scratch inputs.** The scratch scripts' `/tmp` inputs were not kept; the committed files were rechecked by hand against `map-contacts` output and the plan review's recomputation.
