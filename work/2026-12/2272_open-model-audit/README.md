---
title: "Audit every open-model row against its game shape by sheet"
started: 2026-12-10
issue: 2272
outcome: "2,071 rows graded by sheet: 1,011 ok, 818 wrong-look, 129 wrong-kind, 113 unsure; fixes filed as #2298-#2362, unsure rows as #2363"
---

# Audit every open-model row against its game shape by sheet

The plan and Neil's five decisions are on #2272.
Every in-scope row of `data/open/props/*.toml` at `b73d115` got a prop sheet (ours left, game right) and a verdict by the [rubric](rubric.md); [`findings.csv`](findings.csv) holds one row per id with the issue that now carries it.

## Scope

2,071 of the 2,383 rows.
Left out: 179 `actors-letters` glyphs (#2092), 23 people (#2079), 51 rows in 0x3F02-0x3F35 (#2271), 49 `tree:lowpoly:scatter` and `tree:lowpoly:edge` rows (#2228) and 10 `pylon`, `crane:tower`, `mast:radio`, `tower:eiffel` and `transformer` rows (#2229).
The `films` column is the sum of `films_scenery_solid`, `films_scenery_box_only` and `films_actor_inside` in `data/open/shapes.csv`.

## Method

1. One id list per group file, ordered by films, cut into 224 sheets of 10 ids: `mise run prop-sheet -- --no-build --ids <ids> --tile 160`.
   Sheets, id lists, raw grades and the one-off scripts are in `/mnt/project-files/2272-audit/` (game-derived pictures stay out of the repository).
2. **Calibration** on the 51 rows of 0x3F02-0x3F35 ([`calibration.csv`](calibration.csv)): the reference is #2271's 16 wrong-kind rows plus an Opus reading of the rest at `b73d115`, after PR 2293 had fixed the towels, boulders, tent and hedge; the 0x3F0C row reads either way and is left out, so the bar is 50 rows.
   Sonnet matched 40 of 50 (80%) twice, the second time with the rubric's three-step method added, and both times missed 8 of the 16 known wrong-kind rows, grading by our generator label.
   Opus matched 48 of 50 (96%), graded 0x3F33 (a striped bench drawn as a fence) `unsure` and 0x3F23 `wrong-look`.
   Sonnet failed the bar, so Opus graded the bulk (decision 1 allows Opus when Sonnet fails); Haiku was not tried.
3. **Bulk grading**: 15 Opus subagents, about 15 sheets each.
   Five ids were misread (0x3A54 as 0x3A64 and the like); each was matched back to the one id missing from its sheet.
4. **Spot check**: a blind second Opus pass on fresh sheets of every `wrong-kind` row, every `unsure` row except the production-tool plates, and 10% of the `ok` rows per group (286 rows, ids shuffled across sheets).
   It agreed on 217; the coordinator settled the 69 others by eye.
   Most of these were `wrong-kind` against `wrong-look`.
   In 25 the question was whether the row is `ok`, and 8 of those stayed `ok`.
5. **Regrade**: in seven groups (`actors`, `actors-building`, `actors-flat`, `buildings`, `buildings-lots`, `ground-roads`, `vehicles-military`) more than 1 in 10 of the spot-checked `ok` rows was wrong.
   Their 377 remaining `ok` rows were graded again by fresh Opus subagents with the rubric's regrade notes, which name the misses the spot check found.
   89 became `wrong-look` and 1 `wrong-kind`.
   The plan had the coordinator regrade these rows itself; subagents did it to keep the coordinator's context small.
6. The plan had the coordinator view every `unsure` row at `--tile 300` and recheck every `wrong-look` row whose fix is not obvious; instead the `unsure` rows went to #2363 for that look, and a coordinator check of 30 random `wrong-look` rows not otherwise rechecked (20 viewed) found each a fair call; 0x0446 (a hill wedge) and 0x3E2E (a missile in a silo) are borderline.

`checked` in `findings.csv` is `opus-spot` (second pass agreed), `opus-adjudicated` (settled by the coordinator), `opus-regrade` (regraded `ok` row), `opus-spot+regrade` (both) or empty (first pass only).

## Counts

| group | rows | ok | wrong-look | wrong-kind | unsure |
|---|---|---|---|---|---|
| `actors` | 199 | 105 | 73 | 17 | 4 |
| `actors-billboard` | 5 | 1 | 1 | 3 | 0 |
| `actors-boat` | 1 | 0 | 1 | 0 | 0 |
| `actors-bridge` | 55 | 39 | 16 | 0 | 0 |
| `actors-building` | 111 | 20 | 78 | 12 | 1 |
| `actors-dock` | 7 | 3 | 4 | 0 | 0 |
| `actors-fence` | 6 | 1 | 0 | 4 | 1 |
| `actors-flag` | 29 | 26 | 3 | 0 | 0 |
| `actors-flat` | 166 | 69 | 86 | 10 | 1 |
| `actors-plate` | 113 | 6 | 6 | 0 | 101 |
| `actors-post` | 13 | 1 | 0 | 12 | 0 |
| `actors-pylon` | 6 | 4 | 0 | 1 | 1 |
| `actors-ramp` | 10 | 4 | 6 | 0 | 0 |
| `actors-rock` | 21 | 7 | 14 | 0 | 0 |
| `actors-scenery` | 89 | 79 | 8 | 2 | 0 |
| `actors-tower` | 17 | 5 | 10 | 2 | 0 |
| `actors-tree` | 74 | 74 | 0 | 0 | 0 |
| `actors-wall` | 9 | 3 | 4 | 1 | 1 |
| `actors-wires` | 21 | 14 | 1 | 5 | 1 |
| `buildings` | 156 | 10 | 121 | 25 | 0 |
| `buildings-lots` | 54 | 23 | 25 | 5 | 1 |
| `ground-fill` | 61 | 37 | 24 | 0 | 0 |
| `ground-roads` | 77 | 40 | 37 | 0 | 0 |
| `ground-water` | 18 | 8 | 10 | 0 | 0 |
| `hills` | 88 | 40 | 46 | 2 | 0 |
| `markers` | 97 | 47 | 46 | 4 | 0 |
| `nature` | 52 | 27 | 25 | 0 | 0 |
| `planes` | 52 | 44 | 8 | 0 | 0 |
| `structures` | 232 | 151 | 69 | 11 | 1 |
| `vehicles-air` | 15 | 4 | 11 | 0 | 0 |
| `vehicles-military` | 63 | 22 | 33 | 8 | 0 |
| `vehicles-rail` | 30 | 15 | 15 | 0 | 0 |
| `vehicles-road` | 62 | 32 | 26 | 4 | 0 |
| `vehicles-water` | 62 | 50 | 11 | 1 | 0 |
| **all** | 2071 | 1011 | 818 | 129 | 113 |

`actors-tree` is all `ok` because #2214 and #2228 redrew its trees days before the audit.
`buildings` and `actors-building` are mostly `wrong-look`: the Kenney City Kit models draw a whole block or a cluster of houses where the game shape is one tower or one building.

## Issues filed

One issue per generator family, at most 20 rows each, largest families split by sub-generator; families with fewer than 4 rows share two `one-off` issues.
Each has a `Wrong kind of object` and a `Right kind, wrong look` table (id, game shape, ours today, films, sheet), is a sub-issue of #2095 by reference, and is labelled `status:needs-plan`, `area:render`, `type:bug`, and `priority:p2` when any row is in 5 or more films, else `priority:p3`.
`findings.csv`'s `issue` column names each row's issue, in place of a table of all 947 rows here.

| issue | rows | wrong-kind | wrong-look | generators or models |
|---|---|---|---|---|
| #2298 | 20 | 0 | 20 | `flat:fill:dark`, `flat:fill:field`, `flat:fill:grey`, `flat:fill:lawn` and 1 more |
| #2299 | 20 | 3 | 17 | `flat:fill:dark`, `flat:fill:field`, `flat:fill:grey`, `flat:fill:sand` and 1 more |
| #2300 | 20 | 4 | 16 | `flat:fill:dark`, `flat:fill:field`, `flat:fill:grey` |
| #2301 | 20 | 3 | 17 | `flat:fields`, `flat:fill:dark`, `flat:fill:field`, `flat:fill:grey` and 5 more |
| #2302 | 20 | 0 | 20 | `flat:runways` |
| #2303 | 15 | 0 | 15 | `flat:road`, `flat:road:bend`, `flat:road:diag2`, `flat:runways` |
| #2304 | 20 | 0 | 20 | `flat:road`, `flat:road:bend`, `flat:road:bend2`, `flat:road:diag2` |
| #2305 | 14 | 1 | 13 | `flat:coast` |
| #2306 | 16 | 0 | 16 | `flat:highway`, `flat:patch:olive` |
| #2307 | 20 | 2 | 18 | `vehicle:bomb:grey`, `vehicle:bomb:olive`, `vehicle:box_truck:brown`, `vehicle:box_truck:grey` and 5 more |
| #2308 | 20 | 1 | 19 | `vehicle:box_car:brown`, `vehicle:box_car:grey`, `vehicle:box_car:olive`, `vehicle:missile_up:grey` and 3 more |
| #2309 | 20 | 4 | 16 | `vehicle:apc:olive`, `vehicle:caboose:black`, `vehicle:caboose:brown`, `vehicle:field_gun:olive` and 7 more |
| #2310 | 20 | 4 | 16 | `vehicle:artillery:olive`, `vehicle:bus:yellow`, `vehicle:dozer:brown`, `vehicle:dozer:olive` and 13 more |
| #2311 | 10 | 0 | 10 | `vehicle:carrier:grey`, `vehicle:dump_truck:grey`, `vehicle:liner:white`, `vehicle:monster_truck:grey` and 6 more |
| #2312 | 20 | 0 | 20 | `building-a.glb`, `building-c.glb`, `building-d.glb`, `building-e.glb` and 9 more |
| #2313 | 20 | 1 | 19 | `building-a.glb`, `building-c.glb`, `building-e.glb`, `building-g.glb` and 4 more |
| #2314 | 20 | 1 | 19 | `building-a.glb`, `building-b.glb`, `building-d.glb`, `building-e.glb` and 10 more |
| #2315 | 18 | 1 | 17 | `building-b.glb`, `building-c.glb`, `building-d.glb`, `building-e.glb` and 11 more |
| #2316 | 20 | 0 | 20 | `building-type-a.glb`, `building-type-d.glb`, `building-type-e.glb`, `building-type-f.glb` and 10 more |
| #2317 | 20 | 1 | 19 | `building-type-b.glb`, `building-type-d.glb`, `building-type-g.glb`, `building-type-j.glb` and 7 more |
| #2318 | 20 | 1 | 19 | `building-type-a.glb`, `building-type-b.glb`, `building-type-d.glb`, `building-type-g.glb` and 11 more |
| #2319 | 11 | 3 | 8 | `building-type-a.glb`, `building-type-e.glb`, `building-type-f.glb`, `building-type-g.glb` and 6 more |
| #2320 | 20 | 2 | 18 | `building-a.glb`, `building-b.glb`, `building-c.glb`, `building-e.glb` and 9 more |
| #2321 | 20 | 2 | 18 | `building-c.glb`, `building-e.glb`, `building-g.glb`, `building-h.glb` and 7 more |
| #2322 | 13 | 0 | 13 | `building-b.glb`, `building-d.glb`, `building-f.glb`, `building-g.glb` and 8 more |
| #2323 | 20 | 5 | 15 | `building:flat:brick`, `building:flat:grey`, `building:flat:tan` |
| #2324 | 15 | 9 | 6 | `building:flat:brick`, `building:flat:grey`, `building:flat:tan`, `building:slab:d:t` and 2 more |
| #2325 | 18 | 6 | 12 | `building:gable:brick`, `building:gable:grey`, `building:gable:tan` |
| #2326 | 20 | 0 | 20 | `plant_bushDetailed.glb`, `tree_cone.glb`, `tree_cone_dark.glb`, `tree_default_dark.glb` and 9 more |
| #2327 | 19 | 2 | 17 | `cliff_cave_stone.glb`, `stone_tallI.glb`, `tree_cone.glb`, `tree_detailed.glb` and 10 more |
| #2328 | 20 | 0 | 20 | `hill:peak:grass`, `hill:peak:olive` |
| #2329 | 19 | 1 | 18 | `hill:corner:olive`, `hill:peak:grass`, `hill:peak:olive` |
| #2330 | 20 | 2 | 18 | `bridge:deck`, `bridge:piers` |
| #2331 | 12 | 0 | 12 | `bridge:draw`, `bridge:hangers`, `bridge:hangers:up`, `bridge:pier` and 1 more |
| #2332 | 20 | 1 | 19 | `rock:grey` |
| #2333 | 9 | 0 | 9 | `rock:grey` |
| #2334 | 20 | 1 | 19 | `landmark:alcatraz`, `landmark:arch`, `landmark:butte`, `landmark:cafe` and 14 more |
| #2335 | 7 | 1 | 6 | `landmark:drum`, `landmark:fountain`, `landmark:head`, `landmark:platform:oil` and 3 more |
| #2336 | 17 | 0 | 17 | `ramp` |
| #2337 | 4 | 0 | 4 | `ramp:road` |
| #2338 | 20 | 6 | 14 | `tower:bridge`, `tower:castle`, `tower:control`, `tower:water` |
| #2339 | 19 | 5 | 14 | `billboard` |
| #2340 | 19 | 1 | 18 | `sign` |
| #2341 | 18 | 17 | 1 | `post` |
| #2342 | 15 | 8 | 7 | `lot:house`, `lot:house:2`, `lot:small:corner:tl:t` |
| #2343 | 14 | 0 | 14 | `flag:bands-h:red-white-black`, `flag:bands-v:blue-white-red`, `flag:canton:red-blue-blue`, `flag:cross:blue-red` and 5 more |
| #2344 | 12 | 3 | 9 | `tunnel:portal` |
| #2345 | 11 | 2 | 9 | `scenery:complex:0`, `scenery:deck:stripe`, `scenery:hills:crossroads`, `scenery:hills:crossroads:2` and 5 more |
| #2346 | 11 | 0 | 11 | `stadium:bowl:blue:brown`, `stadium:bowl:blue:green`, `stadium:bowl:blue:green:rim`, `stadium:bowl:brown:pitch` and 1 more |
| #2347 | 10 | 3 | 7 | `hangar:curved:grey`, `hangar:curved:olive`, `hangar:open:grey` |
| #2348 | 8 | 2 | 6 | `wall:brick`, `wall:stone` |
| #2349 | 8 | 0 | 8 | `plane:jet`, `plane:prop` |
| #2350 | 7 | 0 | 7 | `marker:hand:point`, `marker:hand:point-left`, `marker:hand:thumb`, `marker:totem` |
| #2351 | 6 | 2 | 4 | `church` |
| #2352 | 6 | 0 | 6 | `plate` |
| #2353 | 6 | 5 | 1 | `wires` |
| #2354 | 6 | 0 | 6 | `blank` |
| #2355 | 5 | 0 | 5 | `balloon` |
| #2356 | 5 | 0 | 5 | `ambulance.glb`, `delivery.glb`, `garbage-truck.glb`, `race.glb` |
| #2357 | 4 | 0 | 4 | `barn:open` |
| #2358 | 4 | 0 | 4 | `dock:harbour`, `dock:harbour:blocks`, `dock:pier:flat` |
| #2359 | 4 | 4 | 0 | `fence:edge`, `fence:rail` |
| #2360 | 4 | 1 | 3 | `class:building` |
| #2361 | 20 | 7 | 13 | `Tank2.glb`, `animal:bird:white`, `animal:large:brown`, `arch` and 8 more |
| #2362 | 8 | 1 | 7 | `barn.glb`, `bin:trash`, `crater:edge`, `hangar_largeA.glb` and 4 more |
| #2363 | 113 | | | unsure rows: 101 production-tool `plate` rows and 12 others |

## Findings for later work

- The prop sheet shows several Kenney Nature Kit trees with blue crowns or pink trunks (0x03B1, 0x3B2C); #2326 asks to check the island-palette recolour before swapping models.
- `shape-views` draws nothing for the zero-thickness production-tool plates, so no prop sheet can show them (#2363).
- Sonnet failed calibration on 0x3F02-0x3F35: it named what our generator label says rather than what the game shape shows.
