# Plan: play corpus films with no `.ALL` on the PLAYONE island with our own models

Issue [#1928](https://github.com/neilsh/stunt-reel/issues/1928), after [#1920](https://github.com/neilsh/stunt-reel/issues/1920) (island loader from the `PLAYONE.EXE` image) and [ADR 0067](../../../docs/adr/0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md) (the kit; still proposed).
Written 2026-12-07 for the owner's request in the project thread; open decisions are under [Decisions for the owner](#decisions-for-the-owner).

## Goal

Play every in-scope retail and community `.FLM` with **no `.ALL`**: the layout (scenery tree, ground polygons with their colours, 231 anchors) comes from the kit's `PLAYONE.EXE`, and every shape is drawn by one of our clean-room models or, until a family has one, a plain box.
"Looks reasonable" is measured (section [Measuring "looks reasonable"](#measuring-looks-reasonable)) rather than judged once.

**Out of scope** (owner, 2026-12-07): films that need their own `.ALL` because they use custom shapes.
A film is out of scope when it references a shape id that no stock `RES` file holds.
The scope below is provisional until step 3's census reads every create rather than two ticks.
Also out of scope: per-shape mixing of a film's `.ALL` geometry with our models, which #1928's body proposed; a film that has its `.ALL` keeps today's path (decision D3).

## Measured starting point

Scratch counts, 2026-12-07, from the 421 community films (`corpus-community-films`) plus the retail `VAULT` and `SIFILMS` films, 430 with actors.
Actor shapes were read with `stuntreel film-slots` at ticks 0 and 1500 only, so a slot created later is missed: the counts are lower bounds.
Stock membership is `stuntreel shape-catalog --game <stuntisl>` (2,516 stock shapes, the `SCENERY1`–`SCENERY6` files included).

| Measure | Value |
|---|---|
| Distinct actor shape ids used | 991 |
| … with a row in `props.toml` | 91 |
| Films referencing a non-stock (custom) shape: out of scope | 82 |
| In-scope films, 348, whose actor shapes all have a row already | 75 |
| Uncovered stock actor ids | 560 |
| … used by at least 10 / 5 / 3 / 2 films | 60 / 181 / 302 / 418 |
| … that make up 80 % of uncovered film-uses | 252 |
| Median uncovered actor shapes per film | 5 |

Uncovered stock actor ids by `RES` file (ids, film-uses): `STRUCTUR` 121 / 451, `LETTERS` 93 / 439, `VEHICLES` 85 / 461, `MILITARY` 75 / 303, `MISCELLA` 61 / 254, `ACTORS` 57 / 464, `MARKERS` 30 / 72, `PRODTOOL` 27 / 131, `PLANES` 6 / 28, `GAME` 5 / 20.

Scenery (scratch count from the kit's image with `scene_tree.placements`, same date): the tree places 1,505 distinct shape ids from `SCENERY1`–`SCENERY6`, of which 661 are placed as near shapes (`SP_LEAF`) and the rest only as the game's own far level-of-detail substitutes (`SP_1NODE`).
The kit's `CTRY.ALL` and `INTRO.ALL` hold 151 of the 661 near ids.
`props.toml` holds no scenery ids today: the hand-built `features.toml` stands in for the island instead.

The ground needs no `.ALL`: its 158 polygons and their colours are inline in the tree ([#1918 plan](../1918_playone-dist/plan.md), facts).
The `OP_TAP` hills (`0x0202`–`0x0208`, `0x0402`–`0x0408`) are shapes whose corners are anchors ([`scenery.md`](../../../research/formats/auxiliary/scenery.md) § 3.3), so their outline can come from the anchors; their faces' colours and the lift at their origin still need measuring (step 6).

## Design

1. **Mode.** No `.ALL` beside the film and the kit present: kit layout plus our models.
   A forcing flag renders a film that has an `.ALL` this way too, for comparison.
   With no kit, `--stand-in-island` (renamed per D1) stays the fallback.
2. **One lookup for every shape id**, actor or scenery, in this order: a row naming a model (`prop_assets.toml` Kenney model, `planes.toml` plane, `props.toml` `generator`), then the row's box, then a **catch-all box** from a per-id table every stock id has, coloured by its geometry family.
   The catch-all gives 100 % coverage from the first step, so every later step improves looks, never whether a film plays.
3. **Boxes and lift.** A scenery placement's height includes the shape header's `ground_y_offset` ([`scenery.md`](../../../research/formats/auxiliary/scenery.md) § 3.3), which the `.ALL` would supply.
   The per-id table therefore carries extent and lift, measured from the stock `RES` files in scratch and committed as numbers only, as `props.toml` already is (game-derived functional data, [`NOTICE.md`](../../../NOTICE.md)); no committed extractor (owner, 2026-12-05).
4. **Near shapes at every distance.** The game's far substitutes are themselves `.ALL` shapes; we draw our near model instead (a cheap model needs no substitute), so only the 661 near ids need models.
5. **Effects and palette.** Step 1 lists what else a render takes from an `.ALL` today (palette, sky, sprite cels, smoke and explosion cels, `SMOKE.BIN`) and what the kit's `VDATA.BIN` or our procedural effects replace.

## Steps

Model column: **dsh** = DeepSeek via `delegate-to-deepseek` (clear spec, mechanical code), **Haiku** = mechanical edits, data rows, runs, **Sonnet/Opus** = design or debugging; a Claude reviewer checks each dsh or Haiku result.

| # | Step | Model | Depends on |
|---|---|---|---|
| 1 | Inventory what a render reads from an `.ALL` (shapes, palette, sky, cels, smoke, sounds) and what replaces each with no `.ALL`; record it in this folder | Sonnet | — |
| 2 | Rename "stand-in" (D1): flag, `data/island/` names, modules, docs | Haiku | D1 |
| 3 | `film-shapes` census: per film, the shape ids its slots create (every create, not sampled), in-scope flag, ranked uncovered list as a committed CSV of ids and counts only | dsh | — |
| 4 | Per-id table for every stock id: extent, lift, geometry family (scratch measurement, committed numbers) | Haiku runs, Sonnet reviews | 3 |
| 5 | Kit-layout path: #1920's placements and ground draw through the one lookup with the catch-all; no `.ALL` read; forcing flag; synthetic fixture test | Opus | #1920, 4 |
| 6 | `OP_TAP` hill generator from anchors | Opus | 5 |
| 7 | Scenery families, one issue each, largest film-use first: flat pieces (roads, runways, rail, lots: flat quads in the tree's colour), buildings and town blocks (Kenney city and suburban plus windows), trees (Kenney nature, exists), bridges, tunnel, hangars and towers (generators) | dsh per generator, Haiku for mapping rows | 5 |
| 8 | Actor families by film-use: `LETTERS` (extend the eight `letter:` generators to the full set), `VEHICLES` and `MILITARY` (Kenney car and train kits, new generators), `ACTORS` (people generator), `STRUCTUR`, `MISCELLA`, `MARKERS`, `PRODTOOL` | Haiku rows, dsh generators | 4 |
| 9 | Animated parts (#1864) for helicopters, rotors and gear on the new models | Opus | 8 |
| 10 | Retire or freeze `features.toml` per D4 | Haiku | 5, D4 |

Steps 7 and 8 run in parallel threads by family once step 5 lands; within a family the ids go in film-use order from step 3, so the 60 ids used by 10 or more films come first.

## Measuring "looks reasonable"

1. **Coverage**, per film and overall, from step 3's census and a render-side count: the share of drawn shape pixels that come from the catch-all box rather than a model.
   Target: no catch-all box on screen in the top 50 in-scope films by length; overall share falling with each family.
2. **Contact recall** with `map-contacts` on the kit layout, which should reach every placement the film touches since the layout is the game's own; any miss is a loader bug.
3. **A fixed review set** of about 12 films (vault films plus the most-used community films and one per scenery kind from [`community-film-kinds.md`](../1840_map-contacts-verdicts/community-film-kinds.md)): stills at fixed ticks, the original (`.ALL`, local only) beside ours, posted in the project thread as PNGs the owner can annotate; family contact sheets likewise: `shape-views --stand-in` draws only `props.toml` actor rows from an `.ALL` today, so step 5 extends it to scenery ids and the catch-all.
   Never committed, since the originals are game renders.
4. **A coarse parity check** on the vault references: silhouette agreement of ours against the capture, as a regression floor, not a fidelity target.

## What happens to `features.toml`

With the kit, the layout comes from the tree, so `features.toml` (#1846, #1894 layers) is not read.
It stays only as the no-kit fallback; D4 asks whether to freeze it there or remove it once the kit fetch is routine.
Layers 2 to 4 of the #1894 "in layers" plan stop; their recall work moves to contact recall (measuring, item 2).

## Decisions for the owner

- **D1, the name for our models.** "Stand-in" also names the game's own far level-of-detail substitute (`SP_1NODE`, `scenery.md`), which confuses both.
  Options: **doubles** (as in stunt double; `--doubles`, `data/doubles/`), **proxies**, **clean-room models**, **house models**.
  Recommended: doubles, which fits the subject and is short in flags and file names.
- **D2, the kit's two `.ALL` files.** They are in the kit the handbook lets anyone distribute ([`NOTICE.md`](../../../NOTICE.md)) and hold 151 of the 661 near scenery ids (CTRY and INTRO regions).
  Options: use them as a shape library for those ids; or use our models everywhere.
  Recommended: our models everywhere, for one consistent look across the island; the kit's `.ALL` still plays its own two films.
- **D3, films that have their `.ALL`.** Options: keep today's path (their `.ALL`, real geometry) and use our models only with no `.ALL`; or our models always.
  Recommended: keep today's path, with the forcing flag for comparison.
- **D4, `features.toml`.** Options: freeze as the no-kit fallback; or delete once the kit path is the default and its recall is at least the features path's.
  Recommended: freeze now, delete later.
- **D5, the review gate.** Recommended: a family's issue closes when its contact sheet and the review-set stills pass the owner's look, and the coverage share falls.
