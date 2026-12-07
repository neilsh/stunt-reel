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
2. **One lookup for every shape id**, actor or scenery, in this order: a row naming a model (`prop_assets.toml` Kenney model, `planes.toml` plane, `props.toml` `generator`), then the row's box, then a **catch-all box** from the per-id table (D6), coloured by its geometry family.
   The catch-all gives 100 % coverage from the first step, so every later step improves looks, never whether a film plays.
3. **Boxes and lift.** A scenery placement's height includes the shape header's `ground_y_offset` ([`scenery.md`](../../../research/formats/auxiliary/scenery.md) § 3.3), which the `.ALL` would supply.
   The per-id table therefore carries extent and lift as separate columns: the stock decoder adds `ground_y_offset` to every vertex (`sod/vm.rs` `metric_point`), so a decoded extent already includes the lift; the table stores the extent without it and the lift (`−ground_y_offset >> scale_index`) apart, scenery adds the lift, and actors never do.
   A test checks that each `props.toml` row equals that id's extent plus its lift.
   The values are measured from the stock `RES` files in scratch and committed as numbers only, for ids placed by the tree or used by films (D6), as `props.toml` already is (game-derived functional data, [`NOTICE.md`](../../../NOTICE.md)); no committed extractor (owner, 2026-12-05).
4. **Near shapes at every distance, if affordable.** The game's far substitutes are themselves `.ALL` shapes; we draw our near model instead, so only the 661 near ids need models.
   That stops the walk cutting at `SP_1NODE`, so every placement draws every frame; step 5 measures CTRY frame time both ways, and above 1.5 times slower keeps the cut and draws a box for the far substitute.
   A far id can stand for a whole cluster, so step 4 also records which far ids cover subtrees.
6. **Comparable dimensions** (owner, 2026-12-07): a model must match the original's size and proportions, not only fill its box.
   See [Dimensions](#dimensions).
5. **Effects and palette.** Step 1 confirms what else a render takes from an `.ALL` today (palette, sky, sprite cels, smoke and explosion cels, `SMOKE.BIN`) and what the kit's `VDATA.BIN` or our procedural effects replace.

## Scenery categories

No meaningful categories exist yet (2026-12-07).
Three partial sortings do: the size kinds of [`community-film-kinds.md`](../1840_map-contacts-verdicts/community-film-kinds.md) (tiles, strips, patches, low, solid, big), the shape catalog's colour families, and the developers' eight-character names in the SODParse `scenery*.h` headers (`corpus-sodparse`).
A keyword match on those names sorted about one in five of the 661 near ids (scratch, 2026-12-07); names such as `cblok7b` or `b3supnea` need a look at the shape.
Step 4 therefore assigns each near id one category from a fixed list (hill, flat piece, building, town block, tree, bridge, tunnel, water and dock, fence and wall, tower and mast, stadium and stand, vehicle, sign and small prop, other): a Haiku pass reads the name, size kind and a `shape-views` picture of each shape, and a Sonnet pass checks a sample and every `other`.
The committed column holds the category only, not the name, as `props.toml` holds `class`.
Step 7's issues then follow the categories, largest film-use first.

## Steps

Model column: **dsh** = DeepSeek via `delegate-to-deepseek` (clear spec, mechanical code), **Haiku** = mechanical edits, data rows, runs, **Sonnet/Opus** = design or debugging; a Claude reviewer checks each dsh or Haiku result.

| # | Step | Model | Depends on |
|---|---|---|---|
| 1 | Confirm in the code that palette, sky, cels and `SMOKE.BIN` come from `VDATA.BIN`, the image or procedural code, not the `.ALL` (the #1918 plan says the renderer takes only shapes from it); any exception blocks step 5 | Haiku | — |
| 2 | Rename "stand-in" (D1): flag (old one kept as an alias), `data/island/` to `data/open/`, modules, docs | Haiku, Sonnet reviews | D1 |
| 3 | `film-shapes` census: per film, the shape ids its slots create (every `create` opcode, as `FlmPlayer::decode_slice` reads it, not sampled), in-scope flag, actor ids that are also tree ids (they share one model), ranked uncovered list as a committed CSV of ids and counts only | dsh | — |
| 4 | Per-id table for every id the tree places or films use (D6): extent, lift, colour family (scratch measurement, committed numbers) and a **category** (section [Scenery categories](#scenery-categories)) | Haiku for measurement and the keyword pass; Sonnet categorises the rest from pictures | scenery: — ; actors: 3 |
| 5 | Kit-layout path: #1920's placements and ground (its tree ground and record rule, reused) draw through the one lookup, the catch-all being one default box per `RES` file until step 4 lands; no `.ALL` read; forcing flag; LOD cost measurement; synthetic fixture test; the default does not change before #1920's anchor scoring lands | Opus | #1920 |
| 6 | `OP_TAP` hills: Sonnet measures the 14 hills' face colours and origin lift (and `0x0401`'s 41 m lift) from the kit's `CTRY.ALL`, then a generator from anchors | Sonnet, then Opus | 5 |
| 7 | Scenery families, one issue each, largest film-use first: flat pieces (roads, runways, rail, lots: flat quads in the tree's colour), buildings and town blocks (Kenney city and suburban plus windows), trees (Kenney nature, exists), bridges, tunnel, hangars and towers (generators) | dsh per generator, Haiku for mapping rows | 5 |
| 8 | Actor families by film-use: `LETTERS` (extend the eight `letter:` generators to the full set), `VEHICLES` and `MILITARY` (Kenney car and train kits, new generators), `ACTORS` (people generator), `STRUCTUR`, `MISCELLA`, `MARKERS`, `PRODTOOL` | Haiku rows, dsh generators | 4 |
| 9 | Animated parts (#1864) for helicopters, rotors and gear on the new models | Opus | 8 |
| 10 | Retire or freeze `features.toml` per D4 | Haiku | 5, D4 |

Steps 7 and 8 run in parallel threads by family once step 5 lands; within a family the ids go in film-use order from step 3, so the 60 ids used by 10 or more films come first.

## Dimensions

A model that fills its box can still look wrong: a Kenney house stretched to a long shed, a car squashed to a bus, a hangar whose door is at the wrong end.
1. **Orientation and origin** come from the table: the box is in the shape's own axes about its origin, with the lift apart, so a model's front, base and pivot land where the original's are.
2. **Proportion guard:** a mapping row may stretch its model to the box only within a set limit per axis (start at 1.5 times the model's own aspect); beyond it the step picks another model or a generator, and a test fails the row.
3. **Size check per family:** a scratch script overlays each model's bounds on the original's decoded extent for every mapped id; the family's PR quotes the worst ratio per axis, and the contact sheet shows game over ours at the same scale.
4. **In the scene:** the review stills place ours and the original at the same camera, so a wrong size shows against the actors that touch it (a car on a road, a plane on a runway).
5. **Units:** every number is `[I1]` metres; the generators and Kenney models are scaled to metres once, in their loader, never per row.

## Measuring "looks reasonable"

1. **Coverage**, per film and overall, from step 3's census and a render-side count: the share of drawn shape pixels that come from the catch-all box rather than a model.
   Target: no catch-all box on screen in the top 50 in-scope films by length; overall share falling with each family.
2. **Contact recall** with `map-contacts` on the kit layout against the same film with real shapes: a miss is a loader bug or a box-extent error; step 5 separates them by running CTRY and INTRO with the kit's own `.ALL`.
3. **A fixed review set** of about 12 films (vault films plus the most-used community films and one per scenery kind from [`community-film-kinds.md`](../1840_map-contacts-verdicts/community-film-kinds.md)): stills at fixed ticks, the original (`.ALL`, local only) beside ours, posted in the project thread as PNGs the owner can annotate; family contact sheets likewise: `shape-views --stand-in` draws only `props.toml` actor rows from an `.ALL` today, so step 5 extends it to scenery ids and the catch-all.
   Never committed, since the originals are game renders.
4. **A coarse parity check** on the vault references: silhouette agreement of ours against the capture, as a regression floor, not a fidelity target.

## What happens to `features.toml`

With the kit, the layout comes from the tree, so `features.toml` (#1846, #1894 layers) is not read.
It stays only as the no-kit fallback; D4 asks whether to freeze it there or remove it once the kit fetch is routine.
Layers 2 to 4 of the #1894 "in layers" plan stop; their recall work moves to contact recall (measuring, item 2).

## Decisions for the owner

D1 and D6 are decided; D2 to D5 wait for the steps that need them.

- **D1, the name for our models: decided 2026-12-07, "open models"** (flag `--open-models`, data under `data/open/`), meaning ours or openly licensed.
  "Stand-in" also names the game's own far level-of-detail substitute (`SP_1NODE`, `scenery.md`), which is why it goes.
- **D2, the kit's two `.ALL` files.** They are in the kit the handbook lets anyone distribute ([`NOTICE.md`](../../../NOTICE.md)) and hold 151 of the 661 near scenery ids (CTRY and INTRO regions).
  Options: use them as a shape library for those ids; or use our models everywhere.
  Recommended: our models everywhere, for one consistent look across the island; the kit's `.ALL` still plays its own two films.
- **D3, films that have their `.ALL`.** Options: keep today's path (their `.ALL`, real geometry) and use our models only with no `.ALL`; or our models always.
  Recommended: keep today's path, with the forcing flag for comparison.
- **D4, `features.toml`.** Options: freeze as the no-kit fallback; or delete once the kit path is the default and its recall is at least the features path's.
  Recommended: freeze now, delete later.
- **D5, the review gate.** Recommended: a family's issue closes when its contact sheet and the review-set stills pass the owner's look, and the coverage share falls.
- **D6, which ids get committed numbers: decided 2026-12-07.**
  Bounding boxes only (min and max corners about the shape origin, with the ground lift as the box's vertical offset), for ids the tree places or films use, under `NOTICE.md`'s game-derived functional data terms.
