# Stand-ins boundary plan

Base: `73ad2a5`.
Tracks issue #3347 (slice 3 of #3261).

## Design

The decoder no longer imports or calls open-model code outside `crates/stunt-core/src/world/open_*` and `crates/stunt-core/src/world/mod.rs`.

| Previous caller | New boundary |
|---|---|
| `sod/bank.rs` calling `world::snorm8` | `snorm8` moved to `crates/stunt-core/src/sod/bank.rs` and re-exported as `pub(crate)` from `sod/mod.rs`; `world/open_model.rs` imports `crate::sod::snorm8`. |
| `scene/film.rs` (`fill_open_model_shapes`, `grounded_open_shape`, `open_model_shape`, `open_model_sprite_extent`) | `ShapeStandIns` trait and `HillModel` enum in `crates/stunt-core/src/world/stand_in.rs`. `OpenModelStandIns` in `world/open_model.rs` implements it lazily for missing actor, placed scenery and `OP_TAP` hill shapes, plus sprite extents and `retained_bytes`. |
| `scene/film.rs` (`SceneInputs::open_model_props`, `PlacedIsland::{models, hills}`) | Replaced by `SceneInputs::stand_ins: Option<Arc<dyn ShapeStandIns>>`. `PlacedIsland` now carries only `map`, `scenery` and `scenery_detail`. |
| `scene/detail.rs`, `world/assemble.rs`, `world/tap_props.rs` (`open_hills`) | Replaced by `DetailSource::stand_ins: Option<Arc<dyn ShapeStandIns>>` and `WorldInputs::stand_ins: Option<&'a dyn ShapeStandIns>`. `WorldInputs` stays `Copy`. |
| `scene/film.rs` (`WorldSource::Features`, `car_roads`, `drop_town_roads`, `build_open_model_world`) | Replaced by `WorldSource::External`. `stunt-scene/src/assemble.rs` runs `drop_town_roads`, `car_roads` and `build_open_model_world` and passes the result through `WorldFrom::Resident`. Inside `FilmScene::load_building`, `WorldSource::External` runs `materials.adopt(&mut world.ir)` after `adopt_materials(&mut materials, &mut decoded.shapes)`, preserving material numbering. |
| `FilmScene::open_actor_shape` | Replaced by `FilmScene::actor_poses(&self, shape_id: u16) -> Vec<[f32; 16]>`. `grounded_open_shape` moved to `world/open_model.rs`. `stunt-player-wasm/src/alternate.rs` calls `grounded_open_shape(&prop, &scene.actor_poses(prop.id))`. |
| `FilmScene::drawn_after` calling `open_model_sprite_extent` | `load_building` caches extents for the film's actor shapes in `FilmScene::sprite_extents: HashMap<u16, i32>`. |
| `scene/shapes.rs`, `scene/film.rs` tests | `posable_tests` builds a minimal `SodModelIr` with a `JointTurn`; `the_lowest_point_turns_each_vertex_by_its_pose` moved to `world/open_model.rs`; `car_roads_return_still_open_tracks_in_actor_id_order` moved to `stunt-scene/src/assemble.rs`; `drawn_after_takes_an_authored_sprite_shape_from_its_game_extent` seeds `sprite_extents` directly. |

## Verification

- `rg -n 'open_(model|hill)|OpenModel|OpenHill|IslandFeatures|PropClass|PlaneKind' crates/stunt-core/src --glob '!**/world/open_*' --glob '!**/world/open_*/**' --glob '!**/world/mod.rs'` returns no matches.
- `mise exec -- cargo test -p stunt-core -p stunt-scene -p stunt-player-wasm -p stunt-gltf --no-fail-fast` checks all unit and integration tests touching `SceneInputs`, `WorldInputs`, `WorldSource`, `ShapeStandIns`, `OpenModelStandIns` and `assemble`.
- `mise run check` runs before committing.
- `mise run open-model-stills` and `mise run open-model-budget -- --wasm` are noted in the PR if data-root assets or `wasm32-unknown-unknown` target are unavailable in this environment.

## Draft ADR outline for slice 4

Title: `stunt-open-models` holds the legacy open-model modules outside `stunt-core`.

- **Context**: With slice 3 landed, `crates/stunt-core/src` has zero calls into `world/open_*` outside `world/open_*` and `world/mod.rs`.
  The `world/open_*` modules are about 41% of `stunt-core`.
  ADR 0072 declined a `stunt-gen::legacy` module so agents reading `stunt-gen` do not load legacy code.
- **Decision**: Move `world/open_*` into a new workspace crate `stunt-open-models`, sitting above `stunt-core` and below `stunt-gen`.
  Keep `ShapeStandIns` and `HillModel` in `stunt-core`.
  Export the six items open models read from `stunt-core` (`FLAGS_UNSHADED`, `IDENTITY_MATRIX`, `UP`, `WORLD_EXTENT`, `push_mesh_node`, `sod::push_dot`) as needed.
- **Consequences**: `stunt-core` shrinks by roughly 40% and compiles without procedural open-model code.
  Downstream crates (`stunt-gen`, `stunt-scene`, `stunt-cli`, `stunt-player-wasm`, `stunt-plane-wasm`) import open models from `stunt-open-models` directly.
  The legacy code remains isolated from `stunt-gen`, preserving ADR 0072's rationale.
- **Status**: Draft; needs Neil's approval before slice 4 runs.
