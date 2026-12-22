---
title: "Open models: 30 hangars, churches and barns draw the wrong building or look"
started: 2026-12-19
issue: 2522
outcome: "Landed in PR 2874: all 31 checklist ids and 0x4074 draw from `building` recipe rows with seven far versions, `church` and `barn:open` are deleted, and the final blind grade passed 37 of 39 with two waivers"
---

# Open models: 30 hangars, churches and barns draw the wrong building or look

The [approved buildings plan](https://github.com/neilsh/stunt-reel/issues/2520#issuecomment-7817633000) sets the shared building recipe and sample gate.
The revised [port issue](https://github.com/neilsh/stunt-reel/issues/2522) assigns 31 checklist rows and the domed cylinder from #2521.

## Row ledger

Default pack winners before this branch, recomputed at `origin/main` `7904f2b8` for the 31 checklist ids and `0x4074`; they are the same at `697011e9`.

| Default winner | Count | IDs |
|---|---|---|
| Generated | 25 | `0x0262 0x0263 0x02CE 0x02CF 0x0515 0x05AA 0x0602 0x0604 0x060A 0x0692 0x0745 0x4002 0x4017 0x401A 0x401F 0x4023 0x4024 0x402F 0x4032 0x4048 0x4051 0x4067 0x4069 0x4082 0x4084` |
| Picks | 3 | `0x060C 0x063C 0x063E` |
| Kenney | 3 | `0x059F 0x403A 0x4066` |
| Sand3d | 1 | `0x4074` |

`stunt-gen` now wins all 32.
The `generated`, `picks` and `kenney` rows stay as fallbacks; the `0x4074` sand3d row and model are deleted.
The pack-count test derives its expectations from the row tables, and the ignored `print_default_order_pack_counts` test prints totals for the PR.

## Rebinding table for step 5

These are all the `data/open/props/` rows that use `church` (six) or `barn:open` (four).
Each takes a generator that already has a line in `data/open/rules/square-meshes.toml`, so the tie list only loses its `barn:open` and `church` lines.

| ID | Now | Rebind to | File |
|---|---|---|---|
| `0x0262` | `barn:open` | `building:gable:brick` | `buildings.toml` |
| `0x0263` | `barn:open` | `building:gable:brick` | `actors.toml`, moves to `actors-building.toml` |
| `0x0515` | `church` | `building:gable:grey` | `buildings.toml` |
| `0x05AA` | `church` | `hangar:truss:olive` | `structures.toml` |
| `0x4017` | `church` | `building:gable:grey` | `actors.toml`, moves to `actors-building.toml` |
| `0x401A` | `church` | `building:gable:grey` | `buildings.toml` |
| `0x4023` | `barn:open` | `hangar:truss:olive` | `actors.toml` |
| `0x4024` | `barn:open` | `hangar:truss:olive` | `actors.toml` |
| `0x4032` | `church` | `building:gable:brick` | `buildings.toml` |
| `0x4048` | `church` | `building:gable:grey` | `buildings.toml` |

The ten rows are rebound and the two tie-list lines are gone, with `0x0263` and `0x4017` moved to `actors-building.toml`.
`scenery:canopy:square` (for `0x05AA`) and `hangar:truss:grey` (for `0x4024`) draw closer but would be new tied generators, which the tie list forbids.

## Sample handoff

- `0x02CF` uses a stepped city block in masonry and slate, with one muted brick-brown accent and a glazing band on the high mass.
- `0x0745` uses a low arched roof, a warm neutral wall and a charcoal sliding door.
- `0x4017` uses a gabled nave, full-length side aisles, a diamond in the clear gable area and two octagonal towers under tall dark spires.

The sample forms and materials were designed by eye from the prop sheets.
The rows supply kinds, seeds, fronts and a feature, with placement through the existing exact-bounds path.
The square samples retain their full footprints and use explicit orientation, which the exact-bounds path applies without a long-axis heuristic.

An independent Gemini Helium visual review found that the 0x02CE tower anchored to the city block's shorter secondary mass, that the block's accent read olive-khaki, and that 0x4017's entrance and spires needed clearer proportions.
The feature anchor is now kind-scoped to the city-block peak, the accent uses warm brick/brown tones, and the church got a clear entrance and aisles that reach the rear wall (its lower spires and belfry break from that round were later dropped).
The current prop sheets of the three samples are posted in the project thread.
The earlier film-frame comparisons are stale and are not current evidence.
Neil [approved the samples](https://github.com/neilsh/stunt-reel/issues/2522#issuecomment-7906185076) at `a99c4df6`.
After the later refinements he chose the current samples with the older tall spires on `0x4017`, so the church's twin spires are single tall cones again, without windows or tower doors.
Review at `c26e3135` found that the windowless-mass rule redrew 96 existing rows; it now applies only to masses a design marks `blank`.

## The other 29 rows

Kinds, seeds, fronts and features were chosen by eye from the prop sheets.

- `0x02CE` is the far version of `0x02CF`, so it takes the same seed; its feature tower now stands on the lowered peak, since inside the peak it was flush with two walls in another colour.
- `0x0263` is the far version of `0x0262`, and `0x0692` of `0x0691`, so `0x0692` is the same `house` on a `lawn` and not the plan's `low_block`.
- A church has an end tower only when its row asks: `tower` for a belfry (`0x0515 0x4048`), `spire` for a steeple (`0x4051`); `0x401A` has neither, like its game shape.

Every row on `origin/main` and the three samples hash the same mesh as before, except `0x0603` and `0x0605`.

With `0x060C` and `0x063E` on `stunt-gen`, no default model reads the kit's `building-k.glb`, which both the `kenney` and `picks` orders still read; the web player's order zips held it for `kenney` alone, so a file two orders share now sits in the base zip, where it was before.

### Far versions

`0x0514 0x05A6 0x05AB 0x0603 0x0605 0x060B 0x060D` copy their near rows, as [the recipe guide](../../../docs/howto/write-a-stunt-gen-recipe.md#7-bind-the-rows) asks.
`0x0603` and `0x0605` had `low_block` rows on main; they now follow the barns `0x0602` and `0x0604`, and their `far-twins.toml` lines are gone.

### Redrawn after the first blind grade

The first blind grade left nine rows `wrong-look` or `wrong-kind`, and three `unsure`.
Six of the nine were redrawn; `0x05AB` is a far version, `0x0692` graded `ok` in the next round, and `0x0745` is a sample kept as approved.

- `0x4069` (`pavilion`): an octagonal platform and a centre post under open ribs, without a roof; redrawn again below.
- `0x401F` (`bar`, a new kind): a brown hall with a door and a lit window, and a neon cocktail glass on a hanging board, without words.
- `0x4032` (`firehouse`, a new kind): a red firehouse with a tower, redrawn again below; the `silo` feature it had is gone, since no other row used it.
- `0x4023` and `0x4024` (`open_shed`): a gable roof on two solid long walls, olive and red, open at both ends; `0x4023` has a ridge vent, and `0x4024` is redrawn again below.
- `0x4082` (`tent`, a new kind): a pale ridge tent with its flaps folded back from a dark opening.

The ribs, the sign and the tent are drawn by [`trim.rs`](../../../crates/stunt-gen/src/recipes/building/trim.rs), in the box of a mass that has no walls or roof of its own.
No other row's mesh changed.

### Redrawn after the second blind grade

The second blind grade flagged `0x4024`, `0x4032` and `0x4069` as `too-close` and `0x059F` as `wrong-look`; each has another design:

- `0x4024` (`open_shed`): its gable covers part of the width, with a cupola on the ridge, a window in the closed long wall and a lean-to on pale posts along the other side.
  The seed picks between this form and the ridge vent `0x4023` keeps, so the row's seed changed from 5 to 11.
- `0x4032` (`firehouse`): two gabled engine bays with white doors side by side, a flat-roofed wing with a pale cornice, and a slim tower with an octagonal lantern at the front between them.
- `0x4069` (`pavilion`): a stepped octagonal platform with a railing open at the front, a low brown post with a bench round it, and eight ribs that rise upright and sweep up in an ogee to a finial, tied by two hoops.
- `0x059F` (`arcade_hall`, a new kind): a tan hip-roofed hall with a bell turret, a green double door in one end, an open arched porch round the other and arched windows down its long sides.
  Its far version `0x05A6` has the same kind, front and seed; its box is wide where the near one is deep, so its door is in a long side, and its small budget paints the porch's arches on a solid wall.

The railing, the porch and the arched windows are drawn by `trim.rs` too.
No other row's mesh changed.

## Retirement and final grade

`church` and `barn:open` are gone from `open_model_gen`, with the ten rows rebound by the table above and the `0x4074` sand3d row and model deleted.

The third grade flagged `0x059F` as `too-close`, which only Neil could waive, so its roof, turret and door changed before the fourth.
The review then found that `0x0603` and `0x0605` had not followed their near rows.
The fifth and final round, a fresh Opus `sheet-grader` over all 39 changed ids, graded 37 `ok`.
The two waivers and their reasons are in the PR body.

## Earlier checks

At the sample round, `mise run check -- --step-timeout 600` passes 11/11 steps on the combined sample revisions.
Seven adapter-dependent GPU tests were skipped because this host has no usable adapter.

The independent [redraw issue](https://github.com/neilsh/stunt-reel/issues/2593) covers seven existing rows.
`0x0372` landed in #2520.
`0x4087`, `0x405D` and `0x4052` have film evidence under its corrected plan.
