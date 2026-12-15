# Plan: rows name a kind, templates design the object

Issue [#2559](https://github.com/neilsh/stunt-reel/issues/2559), follows B1 ([#2519](https://github.com/neilsh/stunt-reel/issues/2519), PRs 2546 and 2549) under tracker [#2514](https://github.com/neilsh/stunt-reel/issues/2514) (closed; its family port order still applies).
Written 2026-12-12 at `main` `d0ae3d9` (`parts.toml` last changed in `9558627`).
Neil's decisions and the family-wide rule are on the issue ([body](https://github.com/neilsh/stunt-reel/issues/2559), first comment); the look brief is [`docs/open-models/`](../../../docs/open-models/README.md); B1's record is [`2519_block-buildings`](../2519_block-buildings/README.md) and its [closing comment](https://github.com/neilsh/stunt-reel/issues/2519).
The candidate kinds come from the project file `2519-block-buildings/kinds.md`, the B1 blind grader's description of each game shape.

**Amended after the sample:** § 9 supersedes, where they differ, R1, R2's twin clause (twins now differ by seed, as no row gives a colour) and R3, § 1's row list and `kind.rs`, § 3's mass cap, word lists and denylist, § 4's `colour` param, § 5's denylist bullet and the closeness report's PR numbers, D1(d) (a symbol replaces the words), D5 (no words at all) and D7 (B2 starts after PR 0 and PR 3).

## Requirements

Each PR's review lists these `met`, `waived` (a `Waived:` line) or `missing` ([`harness.md`](../../../docs/harness.md)).

- **R1** A `building` row's `params` hold `kind` and at most `colour` and `front`; `seed` and `yaw` stay the row's own fields; its size is the prop's box (`Site.size`, [`template.rs`](../../../crates/stunt-gen/src/template.rs) l. 16).
  No row holds masses, roof kinds, sign words or hex colours; `deny_unknown_fields` refuses them.
- **R2** Two rows of one kind differ by seed; twin rows (§ 4) share a seed and differ only by `colour`.
- **R3** No lettering a model draws equals or contains a word on the denylist (§ 3); a test checks every word list.
- **R4** The blind grade carries a `too-close` verdict that fails a row (§ 5); the grader's brief still names only sheet paths.
- **R5** Each PR passes `mise run check`, `packs/parts_gates.rs` (fill, palette, 1.6M, determinism), `packs/axis_gates.rs`, and the open-model budget (no gated figure over +10%, or a `Waived: budget` line).
- **R6** Each PR changes at most about 90 rows (B1-D5), reports blind grades, the closeness report (§ 5), load ms and bytes as the pilot rule asks, and posts labelled sheets in the project thread (never in the PR).
- **R7** Provenance ([`provenance.md`](../../../docs/open-models/provenance.md)): a row's kind and colour family are chosen by eye; nothing is read from game faces, and a recipe takes nothing from the B1 rows' masses.
  Twin detection (§ 4) reads only box sizes and triangle counts from `shapes.csv`, and the closeness report (§ 5) reads the B1 rows as our own proxy, never as a design input.

## 1. Row contract (every family)

A row says *what*; the template says *how*:

```toml
[[template]]
id = 0x020A
template = "building"
seed = 522
params = { kind = "warehouse" }        # optional: colour = "brick", front = "s"
```

- `kind`: a snake_case enum per family, as `tree`'s `species` already is ([`tree.rs` at the pre-move revision](https://github.com/neilsh/stunt-reel/blob/5e3a11dd71ea9354b3a4773de5903a8e6653a1f8/crates/stunt-gen/src/tree.rs#L53)).
- `seed`: the row's existing seed; the recipe draws from named [`Rng`](../../../crates/stunt-gen/src/rng.rs) streams (`plan`, `roof`, `windows`, `sign`, `tone`), so a new stream never reshuffles another.
- `colour`: a named colour family (`white`, `cream`, `sand`, `tan`, `brown`, `brick`, `red`, `pink`, `mauve`, `olive`, `green`, `blue`, `grey`), only under the rule in § 4.
- `front`: the side the door and sign face, when the seed's choice would face a wall; never a geometry value.
- Other families add their own few count-like params only with a reason in their plan (a vehicle's `axles`, a tower's `tiers`), never a part's place or size.

New `crates/stunt-gen/src/kind.rs` holds what every family shares: the colour-family enum and its resolution against a kind's palette, the denylist check, and a test helper that builds every kind × 3 seeds × 3 box shapes at the floor and full budget and asserts fill, ground, palette and determinism.
Each family keeps its own recipe table: `kind -> (recipe fn, palette, words)` as a `const` match in the family's file.
`docs/open-models/README.md` § Likeness and `provenance.md` § The rule gain the contract in PR 1, so B2-B4 and V1-V3 start from it.

## 2. Kinds for the 99 B1 ids

Nineteen kinds on six recipes cover 88 ids; 11 ids are not buildings (D3).
The per-id mapping is this table: the PR that converts an id writes its `kind` into the row, so no separate CSV is committed.
The implementer confirms each by eye on the sheet; the grade's "right kind" settles it.

| Recipe | Kind | n | ids |
|---|---|---:|---|
| `block` | low block | 14 | 06E1 06FC 06F2 06F3 4097 0605 0603 06E4 06C0 06E6 0751 0640 06E2 06EF |
| | office | 8 | 0372 06BB 06BD 06C1 06C5 405D 06BC 06C6 |
| | tower | 5 | 062C 02D4 040A 0409 063F |
| | store | 5 | 06F6 06F7 06E0 404B 035A |
| | compound | 5 | 06FE 06EA 06FB 02C7 06FF |
| | pad | 4 | 06C4 06C2 0381 0380 |
| | hotel | 3 | 403F 040E 4068 |
| | station | 3 | 06E5 4087 4085 |
| | hospital | 1 | 403E |
| `gabled` | warehouse | 6 | 020A 0209 4038 06F8 400A 06F4 |
| | town hall | 6 | 4007 4093 4010 0260 4041 0606 |
| | barn | 4 | 408C 4072 03FD 03F7 |
| | house | 4 | 03CA 050A 06ED 06EE |
| | cottages | 3 | 06C3 06FA 03F9 |
| `facade` | shopfront | 4 | 4037 404C 03CD 4052 |
| | theatre | 3 | 400C 0736 4058 |
| `pavilion` | cafe | 6 | 0703 0704 057A 4053 075B 06E3 |
| `hut` | hut | 3 | 4073 4042 040F |
| `castle` | castle | 1 | 03F0 |
| moved (D3) | not a building | 11 | 4014 gate, 400F gun pit, 0386 ditch, 06F9 069C ramps, 3F4C bin, 405A sign, 0384 grandstand, 07E1 wall, 0383 0385 pits |

`house` and `cottages` are B2's kinds too; `tower` is B3's; `barn` reaches B4.

## 3. Recipes in `building.rs`

Today's `BuildingParams` and `Mass` (l. 184, l. 113) become the internal *design*: a recipe returns one, and the existing `parts()` (l. 285), detail levels (l. 236) and `check()` (l. 452) build and verify it unchanged.
So the parts (`wall`, `roof`, `front`, `bands`, `text`, `tone`, `solid::taper_box`) are reused as they are.

Each recipe draws, from the seed, within the kind's ranges:

- **layout**: one of the kind's plan forms (bar, L, T, U, stepped, courtyard, row of n units) placed to fill the box on the 0.05 grid, within today's `MASSES = 4` cap and `check()`'s rule that the masses span the box (a courtyard or row of units that needs more raises the cap in PR 3, which is then a change to `check()` reviewed as such);
- **massing**: heights per mass, storeys from height ÷ about 3.2 m;
- **roof**: one of the kind's roof styles (a warehouse draws gable, shed or barrel; a town hall gable or hip with a clock gable);
- **windows and bands**: pane or strip rhythm, a trim band, a stripe count;
- **front**: door place, sign place and an emblem or awning where the kind has one.

`castle` needs one new part, battlements along a wall top (`parts::crenel`, small `taper_box`es); every other recipe uses existing parts.
Sign words come from a per-kind list typed fresh in `building.rs` (store: MARKET, GROCER; hotel: INN, LODGE; theatre: PICTURES, SHOWS; station: FUEL; cafe: CAFE), picked by the `sign` stream.
The denylist (`data/open/rules/sign-denylist.toml`) holds the 14 B1 rows' words: BIJOU, SIFC, BSI, A OK, STOP N, FUNS FAB, DEPOT, TRASH, HOTEL, PARK (D5 on the generic ones).
A test fails any list word that, upper-cased with spaces removed, equals or contains a denied word of three letters or more; `text.rs`'s own test (l. 159) letters BIJOU and PARK and changes to list words.

## 4. Colour

Each kind has two to four palettes (wall, roof, trim) chosen by eye from [`palette.toml`](../../../data/open/palette.toml)'s anchors, avoiding the snaps B1 recorded; the `tone` stream picks one and varies its shade a little.
A row names `colour` only when the colour matters to the kind or when it is a twin.
Twin candidates are found without game faces: rows whose `shapes.csv` box matches within 5% (either way round) and whose `tris` are equal.
At `d0ae3d9` that gives five pairs: 4007/4093, 403F/040E, 057A/4053, 063F/0640 and 06E1/06E5.
Twins must share a kind, so the last two (tower/low block and low block/station in § 2) count as twins only if the sheet shows one kind for both, and the implementer then moves one id's kind.
The implementer confirms each pair on the sheet; a confirmed pair shares its seed and differs by `colour`.
Same-kind lookalikes with different `tris` (06F6/06F7, 0603/0605, 0703/0704, 06F2/06F3) are not twins and differ by seed.

## 5. Grading

`too-close` joins the [`sheet-grader`](../../../.claude/agents/sheet-grader.md) rubric and `VERDICTS` in [`blind_sheet.py`](../../../python/scripts/blind_sheet.py) (l. 96):

> `too-close`: ours reads as a copy of the game shape, not a new design of the same kind: it reads as the same masses in the same places with the same roofs, the same colours on the same parts; or any of the game's lettering.
> Same kind, size and general outline alone are not too close.
> Grade it before `ok` and `wrong-look`; `wrong-kind` still comes first.

The rubric lives in the agent file, so the brief stays sheet paths only and the no-labels rule holds.
Calibration (PR 1): grade the 99 ids at `9558627` (expect many `too-close`) and at `7f15e60^` (generator, Kenney and sand3d draws; expect few or none, except the 5 sand3d rows B1 deleted for being measured off faces: 062C 06EA 06ED 06EE 405D); a rubric that misses either way is reworded before it gates.
A `too-close` row is waived only by Neil's recorded answer (D6), not by any written reason as other verdicts are.

Cheap automatic checks:

- the denylist test (§ 3);
- a closeness report, `closeness.py` in this folder: for each id it compares the new design's masses (dumped by an ignored Rust test) with the B1 row's at `9558627` (both ours, no game data): equal mass count, equal roof kinds and plan IoU ≥ 0.8 flag the row, and the PR reruns it with the recipe varied more or reports why it stays;
- a recipe test that eight seeds of each kind give at least four distinct layouts.

## 6. PRs

Revised after the sample (§ 9); the sample's PR is PR 0.

| PR | What | Rows | Tier | Who |
|---|---|---:|---|---|
| 0 | The sample: `building_kind` template, `style`, `features`, sign `Symbol`s, six recipes (warehouse, town hall, theatre, store, hotel, low block), 18 rows | 18 | heavy | Opus (done in the plan's thread) |
| 1 | `too-close` rubric as § 9 tried it, `VERDICTS` and its counts line and tests, howto, likeness and provenance pages gain the contract; calibration grades | 0 | medium | Opus writes the rubric; Haiku the `VERDICTS` edit; Opus grades |
| 2 | D1: the lettered rows not yet converted show a symbol in place of the game's words | ≤ 14 | light | Haiku; Opus grades |
| 3 | The other 13 kinds of § 2 as recipes on PR 0's pattern, `crenel` for `castle`, and the other 70 building rows with kind, style and features read by eye | 70 | heavy | Opus designs and reads descriptors; DeepSeek (dsh) per recipe from PR 0's pattern; Opus grades |
| 4 | The `building` template's masses row form leaves the pack (kept as the internal design); `building_kind` is renamed `building`; audit per D4 | 0 | medium | Opus; Haiku files issues |

Every PR's gates are R5 and R6; PR 3 and 4 run the closeness report and the full blind grade, and each family PR from here deletes the B1 rows it replaces.
The 11 moved ids keep their rows (or follow D1) until their family's port; their checklists move by issue comment, as B1-D1 did.
Each PR is a sub-issue of #2559 with `area:open-models` and the tier above; PR 3 also `model-context:wide`.
This plan's commit and PR 1 change `docs/` and need the fresh review of AGENTS.md § Committing 5.

**B2-B4 handoff:** B2 (#2520) starts from PR 0's `building_kind` contract (kind, style, features) and the `house` and `cottages` kinds once PR 3 merges (D7); B3 (#2521) from `tower`, B4 (#2522) from `barn`; each port's plan lists its kinds and twin pairs first, and its rows hold no geometry.

## 7. Generalisation audit

Most families drawn one shape at a time are already scheduled for a kind-based rewrite: the sand3d house, tower, car and boat rows go in B2, B3, V1 and V3.
What no port redraws: the 134 `parts.toml` tree rows (colours read from game faces with approval, per its header) and the `generated` families in `stunt-core/src/world/open_model_gen/` behind the 20 R-family audit issues (#2330-#2362).
Cheapest useful audit: one `too-close` grade of the tree rows (about 14 sheets, one grader), and `too-close` added to each R-family issue's requirements so it is graded when that issue is worked; a family with `too-close` rows gets one issue listing them.

## 8. Decisions for Neil

- **D1 The 99 deployed rows until replaced.** (a) Pull all now: they fall back down the pack order (`packs/mod.rs` l. 31: Kenney, `generated` or town-block draws), which the before grade ([`grades-before.md`](../2519_block-buildings/grades-before.md)) judged wrong or unsure for 95 of 99 (80 wrong-look, 10 wrong-kind, 5 unsure); the other 4 graded ok only under the sand3d rows B1 deleted; (b) keep until each kind's PR replaces them; (c) pull only the 14 rows with game lettering; (d) keep the 14 rows but drop their lettering.
  **Recommend (d)** now, then (b): the words are the plainest copy, a one-line change per row; (a) trades copies for wrong models in the web player for about two PRs.
- **D2 Kind count.** (a) 19 kinds on 6 recipes (§ 2); (b) about 10 kinds (merge hotel/office, store/shopfront, hut/cafe, theatre/town hall, barn/warehouse); (c) a kind per game description (about 40).
  **Recommend (a)**: recipes are the cost, kinds are cheap presets.
- **D3 The 11 non-buildings.** (a) Move them to their families' issues (#2361 one-offs, #2345 scenery, #2336/#2337 ramps, #2346 stadium, #2348 wall, #2334 landmark), as B1-D1 did; (b) give them a `building` kind (pad, yard).
  **Recommend (a).**
- **D4 Audit.** (a) § 7: trees graded once, `too-close` added to the R-family issues; (b) grade every family now (a rough 240 sheets at 10 rows each) and file per family; (c) none beyond the ports.
  **Recommend (a).**
- **D5 Generic game words.** HOTEL and PARK are ordinary words: (a) deny them with the rest; (b) allow them as kind words.
  **Recommend (a)**: INN and LOT read as well and remove the question.
- **D6 Waiving `too-close`.** (a) Only Neil's recorded answer; (b) any written reason, like other verdicts.
  **Recommend (a).**
- **D7 When B2 starts.** (a) After PR 3 (contract and first recipe exist); (b) after PR 4.
  **Recommend (a).**
- **D8 The hospital mark.** The red cross on white is a protected emblem (Geneva Conventions; many countries restrict its use), not only the game's: (a) red cross as in the game; (b) a green cross; (c) an `H` sign.
  **Recommend (c)**, which also keeps the kind recognisable.

## 9. The sample and what it changed

Neil agreed D1-D8 as recommended and asked for a sample of generators first (2026-12-12 16:57 UTC); he then asked for symbols in place of sign words (16:59), and for consistent scale, the originals' notable details and an architecture style in the row (17:36).
He judged the second round "Looks great" (17:56).
The sheets and the grades are in the project files (`2559-kind-sample/`) and the thread, not here, since the sheets hold game shapes.

What the sample settled:

- **Row contract** (replaces § 1's `colour` and `front` list): `kind`, `seed`, and optionally `front`, `style` (classical, victorian, art deco, modern, industrial, rustic, western) and `features` (clock, tower, twin towers, spire, chimney, mast, statue, blade sign, roof sign, marquee, chequer roof).
  Style and features are named by eye from the original, as the kind is: names, never sizes or places (R7 holds).
  The recipe decides where and how each feature goes; a clock sits on the tower if there is one, else in a turret rising from the roof with a face on the front.
- **Symbols, not words** (supersedes § 3's word lists, the denylist and D5): signs show one of eight hand-typed 7×7 pictograms (`parts/symbol.rs`: star, bed, cart, crate, columns, gear, cup, pump), so no row or recipe carries lettering.
- **Scale:** a model fills its prop's box (the fill gate holds every axis within 1%), and panes and storeys are spaced in metres (3.2 m), so they match between buildings.
  The box's top is often a mast, spire or chimney, so the bodies scale down by the largest rise among the row's features (at most to 0.4 of the box) and that feature reaches the top; the `blade sign` feature adds no rise and stands the full height, while a theatre's own blade scales with its bodies.
  Round 1, which filled the box with walls, drew those buildings too tall.
- **Masses:** a design may hold up to 8 masses (`DESIGN_MASSES`), bodies and features; a hand-written row keeps the cap of 4 (§ 3's open question).
- **Grading:** the rubric tried here grades a missing notable detail `wrong-look`, does not grade a different colour, layout or roof `wrong-look` when the kind reads the same, and grades `too-close` as § 5 says.
  It caught the one copy the sample drew: the fun-fair roof's chequer in the game's red and white; in colours of our own it graded `ok`, as Neil's colour rule wants.
- **Result:** round 1 (kind only) graded 13 ok, 3 wrong-look, 2 unsure of 18; round 2 (style and features) first graded 13 ok, 4 wrong-look, 1 too-close, and after the fixes those grades asked for (a bigger clock, a statue on a plinth, our own chequer colours, a roof sign, twin towers) 18 ok, 0 too-close.
