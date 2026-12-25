---
title: "Combine the PLAYONE island layout with open models"
started: 2026-12-07
issue: 1928
outcome: "films with no .ALL play on the kit island with open models (#1940 and later)"
---

# Combine the PLAYONE island layout with open models

Plan: [`plan.md`](plan.md).

## Handoff

All six decisions are made (plan, 2026-12-07); steps 1 to 6 are done.
Steps 7 (scenery families) and 8 (actor families) are recorded below in part (step 8: vehicles and military only).
Step 9 (animated parts on the new models) is not recorded here (#1864 closed on 2026-12-06, before the plan), and step 10 (`features.toml`) is not recorded as done.
#1928 closed on 2026-12-23; further model work is tracked on #3260 and #3536.

Step 1 (2026-12-07, code read, not run): beside shape geometry, a render takes sprite cels, the smoke cels `0x1F11`-`0x1F14`, explosion cels and `SMOKE.BIN` (shape `0x3A80`) from the `.ALL` or `RES` tree.
Palette, sky and fonts do not come from it.
`--look modern` draws smoke and explosions procedurally but finds them through the shapes' sprite records, so it still needs `SMOKE.BIN` and the explosion shapes.
So step 5 must supply those shapes or their sprite tables, and every other sprite's cel images, whichever look is used; the classic look also needs the smoke and explosion cels.
How an open-model film is judged (#1953): [`open-models.md`](../../../research/parity/measurement/open-models.md), `mise run open-model-score`.
Step 3: [`census.md`](census.md); island scenery, 2026-12-10: [`island-census.md`](island-census.md).
Step 4 note: the lift is `+ground_y_offset * scale_factor` (what the decoder adds to y), not the plan's `−ground_y_offset >> scale_index`; with that sign about 86 of the 91 measurable `props.toml` rows equal extent plus lift within 0.05 m.

Step 4 (2026-12-07): [`data/open/shapes.csv`](../../../data/open/shapes.csv), 2,341 stock ids (1,504 tree ids and 837 film ids).
Columns: `min_*`/`max_*` the decoded box in the shape's own axes without the lift, `lift`, `family` (shape catalog), `category` (near scenery ids only), and three contact counts.
Boxes are blank for the 14 `OP_TAP` hills (their decoded corners are anchors, not a box) and 12 shapes with no vertices.
Categories: a name-prefix pass over the SODParse names, then a picture check of the 180 unsure ids (81 changed); counts are flat piece 156, building 137, hill 69, tree 67, bridge 66, sign and small prop 56, water and dock 30, tower and mast 18, fence and wall 17, town block 16, stadium and stand 12, vehicle 11 (the carrier decks among them), tunnel 5.
Contacts, for the owner's ask about films that need an exact box: `films_scenery_solid` and `films_scenery_box_only` count community films whose actors touch the shape's solids or only enter its box (a hole, as TRAINTNL's tunnel), from the 2026-12-06 `map-contacts` survey (321 and 512 shapes); `films_actor_inside` counts films where another actor's box corner or centre lies inside this actor shape's box, sampled every 2 ticks, which riders and attached parts dominate, so it is an upper bound.
A test holds each `props.toml` box to its row's extent plus lift within 0.21 m.

Step 5 (2026-12-07): a film named with no `.ALL` (no `--all`, `--game` or `--sod`) plays on the kit island when `<data root>/playone-dist/PLAYONE.EXE` or `--player` is found; `--force-open-models` does so for a film with its `.ALL`, which is then never looked up.
Every shape, actor or scenery, goes through `OpenModels::lookup` (`crates/stunt-cli/src/island_features.rs`): the `props.toml` row (its Kenney, plane or generator model, else its box), then the `shapes.csv` box in a shade of its colour family (a zero-height box as one quad), lifted for scenery only; an id both placed and an actor's takes the scenery model.
Blank rows draw nothing: `SMOKE.BIN` and the other no-vertex shapes give an empty actor model, so smoke and explosion cels were not drawn at first.
Sprite step: the ten stock shapes in the game's `RES` that carry sprites, all sprite-only (explosions `0x0105`-`0x010C`, smoke columns `0x010D` and `0x3A80`) now draw their sprite tables (`world/open_model_sprites.rs`) with cels made from Kenney's Smoke Particles pack (`assets/packs/kenney/smoke-particles/`, `stunt-cli` `open_model_cels`); an explosion's game anchor sits two sides up but the actor draw takes that lift back out, so the authored record centres on the origin, and each takes its game header's slot extent into the walk, so its sprites are ordered among the scenery as the game's are.
Review stills (not committed): `/mnt/project-files/1928-open-models/sprites/` (HIGHWAY explosion and community film `1.FLM` smoke, game `RES` cels over Kenney's).
Step 6 (2026-12-07): when the kit is found, the 14 `OP_TAP` hills draw as sheets from its anchors (`data/open/hills.toml`, `world::OpenHill`; research/formats/auxiliary/scenery.md § 3.3); follow-ups (foot placement, `0x0204`'s peak, Nature Kit dressing) are in the project's follow-up list.
Without the kit, `--open-models` keeps the `features.toml` island (D4).
LOD, CTRY on lavapipe, release build, 336 frames (`--frame-step 4`, `--report-timing`, three runs each): with `PLAYONE`'s `SP_1NODE` cut, 344 props, world build 3-4 ms, loop 1,935-2,435 ms (5.8-7.2 ms a frame); near shapes at every distance (`scenery_detail` 255), 46,565 props, world build 500-659 ms, loop 12,491-12,756 ms (37-38 ms a frame), about 6 times slower (5.1 to 6.6 times run for run), so the cut stays and each far substitute draws its own catch-all box.
Review stills (not committed): `/mnt/project-files/1928-open-models/step5/` (CTRY forced, BOMB, ARMYATTK, AIRWAR, three ticks each at a quarter, half and three quarters).
Seen in them: barns and buildings as crimson and grey boxes, flat pieces mostly hidden in the ground, one ARMYATTK frame inside a box; models replace boxes family by family in steps 7 and 8.
`shape-views --open-models` now draws every shape as the kit path does (a `props.toml` row, else its `shapes.csv` box lifted as scenery), for the family contact sheets.
Open from step 5: separating contact misses into loader bugs and box-extent errors by running CTRY and INTRO with the kit's own `.ALL` (plan, measuring item 2) is not done, and no issue was filed for it.

Step 7, buildings, town blocks, towers and masts (2026-12-07): 169 of the 171 `building`, `town block` and `tower and mast` ids now draw a model; 0x04D9 (a domed stand) waits for the stadium family, and 0x0729 has no vertices, so it has no box and draws nothing.
Each id was tagged by style from a `shape-views` picture (scratch, not committed): Kenney City Commercial, Industrial and Suburban models where one is within the plan's 1.5 times proportion guard (29 ids, worst pair of axes 1.49; worst axis against the mean stretch: long 1.20, height 1.25, short 1.22), otherwise a new `generator` in `open_model_gen.rs`: `building:{flat,gable,tower}:<colour>`, `hangar:curved:<colour>`, `tower:{control,castle,water,bridge}`, `church`, `lot:house`, `town_block:0`–`7` (a seeded 3 by 3 block of separate buildings, one full height), `pylon`, `wires`, `billboard`.
A `prop_assets.rs` test fails an id row whose model stretches past the guard; four earlier tree rows were exempt until the trees family refitted them (done below).
The low-detail Kenney buildings are left out: their texture snaps to flat white.
Generators stretch to any box, so the guard covers Kenney rows only; a generator could not be turned per row, so an end-weighted one (the church's spire, a hangar's door) can face the wrong way (the nature step below added `yaw`; the rows are not turned yet).

Step 7, flat pieces, trees, fences and walls, tunnels and bridges (2026-12-07): 297 of the 311 ids in those five categories now draw a model (and 0x0508, a tree with no category, too); the 14 left on their catch-all box are 0x0227, 0x02AA, 0x03F4, 0x044D, 0x04F7, 0x050B, 0x05F6, 0x0641, 0x064A, 0x0742, 0x0746, 0x0747, 0x07B6 and 0x07B7 (paint stripes, runway numbers, a whole-island map piece, an airfield layout, a palm grove, a backdrop, an X-shaped overpass and a portal building).
Each id was picked by look from a `shape-views` picture (scratch, not committed): Kenney Nature Kit trees within the proportion guard (25 ids, worst pair of axes 1.43), otherwise a generator in the new `open_model_gen/nature.rs`: ground pieces (`flat:road`, `flat:highway`, diagonal and bend strips, `flat:runways`, `flat:coast`, `flat:lake`, `flat:fields`, patches, triangles and plain fills, one-sided and tiled without overlap), `tree:round`, `tree:row` and diagonal rows, `bush:clump`, `fence:rail`, `fence:edge`, walls, `hedge`, `arch`, `tunnel:mountain` (a bore at ground level), `tunnel:portal`, and bridge decks, arches, cables, hangers, trusses, piers and ramps.
A plain ground piece's fill colour is the main colour of its game picture.
`props.toml` rows with a `generator` now take `yaw`, which sets direction-dependent pieces (coasts, runways, hangers, half arches, portals) and can turn the church and hangar.
The four tree rows the guard exempted now draw `tree:round`, and the exemption is gone.
Kenney models now snap to palette entries 0 to 199 only: entries from 200 hold effect colours and the sky gradient (224-238, which a film's night fade rewrites), so trees drew blue and orange (and buildings' walls blue-white).

Step 8, vehicles and military (2026-12-07): 187 of the 193 film-used `VEHICLES` and `MILITARY` ids now draw a model (170 new `props.toml` rows with `shapes.csv` boxes plus the lift, as the earlier rows; 17 earlier rows, which already drew a model, now draw a vehicle one where it fits better).
Kenney car models only within the 1.5 times guard and where their own colours match (police, rescue, garbage and catering trucks, racing cars: 8 ids with an id row); Kenney's sports cars, vans and train carriages were too far off in colour or proportion (carriages stretch about 2.7 times).
Everything else draws a new `vehicle:<kind>:<colour>` generator (`world/open_model_vehicle.rs`, 54 kinds: cars, vans, buses, trucks, tankers, rigs, tractors, tanks and their hulls and turrets, carriers, launchers, missiles, bombs, warships, liners, tankers, carriers, submarines, sail and tall ships, tugs, locomotives and wagons, zeppelins, UFOs, tents, cranes), picked from the shape catalog name, the colour sampled from a picture of the shape (scratch, not committed).
A class row in `prop_assets.toml` no longer replaces a prop's own generator mesh.
Left on the catch-all box: 0x3E10 (zero height), 0x3E0C, 0x3E0D, 0x3E17, 0x3E1D, 0x3E49 (small rare props).
Review stills and contact sheets (not committed): `/mnt/project-files/1928-open-models/step8-vehicles/`.
