# Redraw what still uses the legacy generators

Base `9cade5f`.
[plan.md](plan.md) deleted the generators nothing drew; this page plans the families that still draw through them, one pull request each.
It replaces plan.md's "Later slices" table.
Each family's section holds the block [Write a stunt-gen recipe family § 11](../../../docs/howto/write-a-stunt-gen-recipe.md#11-what-a-plan-must-contain) asks for.

## Where it stands

1,140 rows are `stunt-gen` recipes and 1,062 still draw a legacy shape.
28 of those are the `ship:` rows #3387 redraws in PR 3435; the slices below take the other 1,034, each row once.
A row's id, not its old generator name, says which slice owns it.

| Issue | Slice | Rows | In films | Recipe | Blocked by |
|---|---|---|---|---|---|
| #3446 | `tools` | 160 | 78 | `prod_tool` (new) | nothing |
| #3447 | `flags` | 93 | 23 | `flag` (new), `pole` | nothing |
| #3448 | `road-signs` | 25 | 20 | `signboard` | nothing |
| #3449 | `markers` | 23 | 18 | `signboard` | #3448, #3351 |
| #3450 | `flat-roads` | 151 | 0 | `flat_tile` | nothing |
| #3451 | `flat-ground` | 113 | 13 | `flat_tile` | #3450 |
| #3452 | `flat-airfield` | 55 | 0 | `flat_tile`, `grounds` | #3450 |
| #3453 | `flat-plans` | 44 | 3 | `flat_tile` | #3450 |
| #3454 | `crags` | 39 | 3 | `crag` (new) | nothing |
| #3455 | `canyon` | 40 | 0 | `canyon` | #3454 |
| #3456 | `hills` | 18 | 5 | `hill` (new), `wall` | #3454 |
| #3457 | `town-blocks` | 33 | 0 | `town_block` (new) | nothing |
| #3458 | `buildings` | 28 | 8 | `building` | #3451, #3460 |
| #3459 | `playground` | 15 | 13 | `playground`, `set_piece`, `stadium`, `military` | nothing |
| #3460 | `yard-props` | 21 | 17 | `set_piece`, `windmill`, `tent`, `bin`, `gravestone` | nothing |
| #3461 | `bridges` | 35 | 1 | `bridge` | #3351 |
| #3462 | `walls` | 26 | 1 | `wall`, `fence`, `stadium` | nothing |
| #3463 | `greenery` | 47 | 6 | `tree`, `hedge`, `set_piece` | nothing |
| #3464 | `towers` | 15 | 4 | `tower`, `pole` | #3428 |
| #3465 | `power-lines` | 30 | 0 | `line`, `pole`, `barrier` | #3351 |
| #3466 | `landmarks` | 8 | 3 | `landmark`, `islet` | nothing |
| #3467 | `animals` | 10 | 7 | `animal`, `egg` | nothing |
| #3468 | `clouds` | 5 | 5 | `cloud` (new) | nothing |
| #3469 | `shell` | 0 | 0 | none | every row above, #3387 |

"In films" counts rows a catalogued film creates or overrides; most of the rest stand on the island.
`flat-roads`, `road-signs`, `crags`, `flat-ground` and `yard-props` unblock others, so start with those.
Then prefer the slices whose section names a wrong shape: `yard-props`, `playground`, `buildings`, `towers`, `hills`, `canyon`, `flat-ground`.

## What the trial showed

`tools` was built end to end in a scratch worktree at the base commit, without committing it.

- Both kinds drew on the prop sheet, but the 36 level frames drew as filled plates; all 160 rows left the legacy path.
- Of the `packs::` and `prop_assets::` tests in `stunt-scene`, 79 passed and one failed: `no_new_generator_relies_on_the_tie`, which wants the family's stale line removed from `square-meshes.toml`.
- In `tests/test_open_props.py`, two tests failed: they pick rows by generator name.
- In `stunt-gen`, the pinned `RECIPES` list in `recipe.rs`'s tests needs the new name.
- The `stunt-gen` pack then held 363,321 triangles against its test's 1.6 million limit; every remaining row spending its whole budget would add at most about 410,000.
- 599 of the 601 live names (all but the two the trial had deleted) were built and counted: where a name draws more triangles than `stunt_gen::budget` allows its row, the section says so.

## Rules for every slice

These add to the how-to; they do not replace it.

1. **Look first.**
   Draw `mise run prop-sheet -- --ids <ids> --views top,side,front,iso --tile 100` for the whole slice before writing code, and correct this plan's words where the picture disagrees.
   This plan's likeness notes were made by eye from such sheets, and a fresh reviewer looked again at the rows it calls wrong.
2. **Meet the [open-models brief](../../../docs/open-models/README.md).**
   Same kind, right size, recognisably ours: facets and angles rather than stacked boxes, Gouraud on round parts, and a little more detail than the game's.
   Colour matters only where it names the kind or tells twins apart.
   Never read the game's vertices or faces, even to debug.
3. **Sample, then wait.**
   Each slice posts its three sample rows on a draft PR, blind-graded once by Haiku at `xhigh` or dsh, with sheet and film frames as PNGs in the project thread, and waits for Neil's go before drawing the rest.
   A slice whose look is meant to stay says so and shows before and after.
4. **Who draws.**
   Ember makes the first pass at each generator, one object at a time; Sonnet takes over an object it struggles with.
   Opus reviews the sample PR and gives the final grade.
5. **Stay inside the outline.**
   A model fills today's box and no more; where films use it, check the community films' frames (`mise run shape-catalog -- --films all`, then `mise run open-compare`) for a camera or flight path it would block.
6. **Check the budget before the detail.**
   `Model::try_add` drops a piece past `stunt_gen::budget` without a word; `push` ignores the budget, so the pack gate fails instead.
   Test that a row at its own budget draws as many pieces as at a huge one, or list which pieces may go.
   `check_recipe` also builds every kind at the recipe's `FLOOR` (`wall` 10, `hedge` 44, `line` and `tree` 60, `tower` 120), so the first pieces must fill the box within it.
7. **Delete in the same PR.**
   Remove the names from `GENERATORS`, their arms, functions, constants and tests, their `square-meshes.toml` lines, and any pin in `crates/stunt-gen/tests/baseline.rs`.
   Tests elsewhere use generator names as samples; search `crates/`, `python/` and `tests/` for each name before deleting it, and swap in one that stays (`wireframe`, `person:standing:brown` or `letter:excl`).
   Several slices share a legacy file and its helpers: delete a helper with its last user, and the file when it is empty.
   Rewrite the family's bullet in `data/open/props/README.md`.
8. **Expect easy conflicts.**
   Every slice removes lines from `GENERATORS` and `square-meshes.toml`, and new recipes add lines to `recipe.rs`; merge main just before merging and keep both sides.
   Slices may run at the same time otherwise, unless the table blocks one.
9. **Verify** with `mise run test-rust -- -p stunt-gen` and `-- -p stunt-scene`, `mise run test-py -- tests/test_open_props.py tests/test_far_shapes.py`, then `mise run check` once before pushing.
   To prove no other row changed, hash every prop's mesh before and after, as plan.md's proof does, and list the ids that differ: they must be the slice's own.
10. **Near and far rows can land apart.**
   When a far row's near row belongs to a slice that has not landed, or lands later, add a `[todo]` line in the far row's family file that names that slice's issue; the slice that moves the partner removes it.
   Run `tests/test_far_shapes.py` and drop every waiver it calls stale.
11. **Ground marks are pinned.**
   A recipe that marks grass, sand or tarmac adds or edits its line in `GROUND_BY_RECIPE` (`stunt_gen_gates.rs`); water is `swatch::WATER` marked `GroundKind::Water`.

## Decisions

Each takes the recommended option, so no slice waits on one; Neil can change any of them on its issue.

| # | Question | Taken |
|---|---|---|
| 1 | Where does a flat tile's layout live? | In `flat-roads` the side spans stay in the row (`bands`, or `road`'s ends), as #2306 approved, and the inside is a named table in the recipe. In the other three flat slices the row names a layout or outline, and the recipe's table holds its side spans and its inside, as `grounds` does for 0x04C4 and 0x04D0. Each PR adds the `NOTICE.md` line that says which recipe repeats which spans. Rows full of coordinates would break the row contract |
| 2 | What of the 35 rows `kenney` still splits? | Drop them from `split`, as Neil chose for the first 143 (#3345, option a). Only orders that put `kenney` before `stunt-gen` change |
| 3 | Do flats that keep their look still need a sample? | Yes. The brief exempts no new row set, and the sample is a quick yes |
| 4 | One recipe per old family, or by kind of object? | By kind of object: a row goes to the recipe that already draws that kind, and a new recipe is made only where none fits (`prod_tool`, `flag`, `crag`, `hill`, `town_block`, `cloud`) |
| 5 | Is `generated` alone allowed to lose these shapes? | Yes, it draws the floor for them, as plan.md decided |

## Slice `tools`: production markers

`model-tier: light`.
Blocked by: nothing.

**Rows (160):** 0x3A02-0x3A25 0x3A28-0x3A7F 0x3A81-0x3AA4.

**Today:** The frames read right; the balls are grey and faceted where the game's are plain white.

- `frame`: the four edges of a rectangle in white, one closed ring.
  Its plane is the box's two longer axes, which is level for 0x3A28-0x3A4B (thin axis `y`) and upright for the rest.
- Bars are 3% of the rectangle's shorter side, at most 0.1 m, in both directions.
  A level ring sits at `y = 0`; an upright one is centred on its thin axis with its foot at `y = 0`.
  Use `FitMode::Exact`.
- `ball`: `Solid::revolve` with `SideShading::Smooth` and `Look::Gouraud`, white, 12 sides by 8 bands (168 triangles, inside the 200 every row may spend).

`tests/test_open_props.py` checks box shape by generator name (`test_a_plate_row_is_thin_on_one_axis`, `test_a_sphere_row_is_a_centred_cube`): select the rows by recipe kind instead, keeping both assertions.
The trial above is a working draft of this slice; its patch is `/mnt/project-files/3260-redraws/trial-prod-tool.patch` in the project's files.
It draws upright frames only, with thicker bars that `Stretch` to the box, so its level frames come out as filled plates.

### Consolidation

- **Recipe:** new `prod_tool`; kinds `frame`, `ball`.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind` only; no sizes or places; every value chosen by eye.
- **Far versions:** none of these ids is a far stand-in in `data/open/far-shapes.csv`.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x3A28, 0x3A14, 0x3A4C; drawn with `mise run open-compare -- --ids 0x3A28,0x3A14,0x3A4C`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `Solid::revolve`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; upright and level frames are closed rings with an open middle; the ball's normals point out.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-plate.toml`, `actors.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 2 generator names; `plate_outline`, `lat_long_sphere`, `OUTLINE_BAR`, `SPHERE_BANDS`, `SPHERE_SEGMENTS` and their three tests in `mod.rs`; 1 line of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `flags`: flags

`model-tier: medium`.
Blocked by: nothing.

**Rows (93):** 0x0701-0x0702 0x0705-0x071D 0x0721-0x0723 0x0726-0x0728 0x072D-0x0735 0x3D02-0x3D05 0x3D07-0x3D08 0x3D0C 0x3D0F 0x3D11 0x3D13 0x3D17-0x3D18 0x3D1B-0x3D21 0x3D28-0x3D2B 0x3D2F-0x3D32 0x3D34-0x3D39 0x3D3B-0x3D3C 0x3D41-0x3D43 0x3D45-0x3D48 0x3D4A 0x3D4E-0x3D4F 0x3D52-0x3D53 0x3D5C-0x3D5F.

**Today:** Patterns and colours read right, near and far; the cloth is larger and the pole thinner than the game's.
The two race markers are tapered chequered pylons, and ours read right.

- A tapered pole with a finial and a small stepped foot, and a cloth with two or three gentle folds, so the flag is not a flat card.
- Paint the pattern on the cloth's own facets, both faces, so nothing floats in front of it.
- A far row uses the same params; the budget drops the folds and the finial.
- `chequered_pylon`: a four-sided tapered pylon, chequered on every face, with a small red pennant on a short stem on top; `pole`'s `FLOOR` is 120.

`signs.rs` holds the shared `mark`, `CLOTH_Z` and `MARK_Z`, so whichever of this slice and `road-signs` lands second deletes it.

### Consolidation

- **Recipe:** new `flag`, kind `cloth` (on a pole); existing `pole`, new kind `chequered_pylon` (0x3D47, 0x3D48), beside its `race_pylon`.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `pattern` (`plain`, `stripes`, `cross`, `triangle`, `union`, ... as `flags.rs` names them), `colours` (a list of swatch-role names); `chequered_pylon` takes `kind` and `colours`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x0701-0x0702 0x0706-0x0707 0x070B-0x070C 0x070E-0x070F 0x0711-0x0714 0x0716-0x0717 0x0719-0x071C 0x0722-0x0723 0x0727-0x0728 0x072E-0x072F 0x0731-0x0732 0x0734-0x0735; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; no waiver today, so a near and far pair must match or gain one.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x3D5C, 0x3D48, 0x0733; drawn with `mise run open-compare -- --ids 0x3D5C,0x3D48,0x0733`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `parts::bands` (`Patch`, `stripes`, `checks`), `parts::post`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; both faces of a cloth carry the pattern (the back mirrored, not blank); each pattern gives distinct patches; the pylon is chequered on every face.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-flag.toml`, `markers.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 48 generator names; all of `flags.rs`, the `flag:` arm of `signs::mesh`, `marker:race-flag:*`; no `square-meshes.toml` line; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `road-signs`: road signs

`model-tier: medium`.
Blocked by: nothing.

**Rows (25):** 0x05C7-0x05CA 0x3D0B 0x3D0E 0x3D10 0x3D16 0x3D19 0x3D22-0x3D27 0x3D2C-0x3D2E 0x3D3A 0x3D44 0x3D4C-0x3D4D 0x3D50-0x3D51 0x3D5B.

**Today:** Shapes and colours read right; 0x3D51 crosses its two blades where the game sets them in an L.

- A thin plate with a coloured rim and an inset face on a round-ish post, a back in bare metal, and one bracket.
- 0x3D51: two blades at right angles meeting at the post, not crossing it.
- 0x05C7-0x05CA: a wide board on two legs with bracing; no words, two pale bars in their place.
- Symbols are pictograms of our own; a word sign shows bars, never the game's lettering.
- 0x3D16 and 0x3D5B have no post in the game, where they float.
  Give them a thin bare-metal post so the model stands on `y = 0`, and separate symbols: a wiggle for 0x3D16, a bend to the left for 0x3D5B.
- `signboard`'s `FLOOR` is 60, so each new kind must still draw whole within 60 triangles.

`signs.rs` goes with whichever of this slice and `flags` lands second.

### Consolidation

- **Recipe:** existing `signboard`; new kinds `road_sign`, `street_name`, `highway_board`, `barricade`.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `plate` (`diamond`, `round`, `shield`, `octagon`, `square`), `symbol` (a pictogram name), `colours`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x05C9-0x05CA; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; no waiver today, so a near and far pair must match or gain one.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x3D50, 0x3D51, 0x05C8; drawn with `mise run open-compare -- --ids 0x3D50,0x3D51,0x05C8`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `parts::bands`, `parts::symbol`, `parts::post`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; the symbol's face looks along the box's thin axis; the back has no symbol.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-scenery.toml`, `markers.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 16 generator names; `signs.rs` `sign:*`, `barricade:stop`, `scenery:sign:board:*`; 2 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `markers`: markers and hung signs

`model-tier: medium`.
Blocked by: #3448, #3351; it waits for PR 3396 (edits `billboards.rs`).

**Rows (23):** 0x3D06 0x3D09 0x3D0D 0x3D12 0x3D14-0x3D15 0x3D1A 0x3D33 0x3D3D-0x3D40 0x3D4B 0x3D54-0x3D5A 0x3D60-0x3D62.

**Today:** Hands (0x3D4B, 0x3D55, 0x3D60-0x3D62) are stacks of blocks.
0x3D12 and 0x3D14 hang from a bracket where the game's stand on the ground.
The blades 0x3D3D-0x3D40 are stepped diamonds.
The totems (0x3D56-0x3D59) lack one pair of wings; 0x3D1A's pharmacy mark is stepped; 0x3D0D is a cube.

- Hands: a palm, bent fingers and a cuff from `parts::limb` sections, not cuboids; keep pointing left, right and thumb-up apart.
- Blades: one extruded, bevelled `Profile::poly` each.
  0x3D3D has blue fins and 0x3D3E is an orange arrow; 0x3D3F is a red blade with three square tiles down one side, blank or with our own marks; 0x3D40 is a tapering wedge with straight side fins.
- Totems: a tapered pole of stacked faceted faces with two pairs of angled wings, a long feathered upper pair and a short lower pair in another colour on 0x3D56-0x3D58, a long pair and a small pale pair near the top on 0x3D59.
- `braced_board` (0x3D12, 0x3D14): a full-width framed board standing on the ground, a leaning triangular brace behind each end, two lamps on short arms over the top edge.
  0x3D12 has a panel of pale bars in its upper part, no words; 0x3D14 is an empty frame with a few torn scraps.
- 0x3D0D: a flat bullseye board with a wedge behind it.

`marker.rs`'s `NAVY` is used by `billboards.rs` and `props.rs`: move it.
`billboards.rs` also holds `prop:pavilion` (`playground`), `prop:drive-in` (`buildings`) and `prop:satellite:upright` (`yard-props`), so the file stays until those land.

### Consolidation

- **Recipe:** existing `signboard`; new kinds `totem`, `hand`, `arrow_blade`, `target`, `logo_board`, `roadside_board`, `braced_board`.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `style`, `colours`, `front`; no sizes or places; every value chosen by eye.
- **Far versions:** none of these ids is a far stand-in in `data/open/far-shapes.csv`.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x3D09, 0x3D4B, 0x3D56; drawn with `mise run open-compare -- --ids 0x3D09,0x3D4B,0x3D56`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `parts::limb`, `parts::bands`, `parts::symbol`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; left and right hands are mirror images; the braced boards and their braces touch the ground and each other.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `markers.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 21 generator names; `marker.rs` once `flags` has landed, and the rows' arms in `billboards.rs`; 6 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `flat-roads`: flat roads, highways and rivers

`model-tier: medium`.
Blocked by: nothing.

**Rows (151):** 0x020B 0x020D 0x023B 0x0283-0x028F 0x02AC-0x02AE 0x02B0-0x02B2 0x0324-0x0325 0x039D 0x03C1-0x03C2 0x03E5 0x03E9 0x0461 0x04AD 0x04E4-0x04F3 0x0516-0x0532 0x0535 0x053E 0x0541-0x0543 0x0546-0x054E 0x0550-0x0553 0x0555-0x0559 0x055E-0x0562 0x0564 0x0566 0x056B 0x056D-0x0570 0x0572 0x057B 0x057D 0x057F 0x0581 0x05C0-0x05C1 0x05CE-0x05D7 0x064B-0x064C 0x06D3 0x06D5 0x06D7 0x06D9-0x06DC 0x0792-0x0795 0x07B1-0x07B2 0x07BD-0x07C4.

**Today:** Most match the game closely and neighbours join up: keep that.
Wrong: 0x0543 is a broken diamond of thin lines with thin arms in the game, not a paved ring; 0x053E and 0x0541 need wider, marked arms placed by eye.
Check 0x0542 with them.

- Use `road` and its `Paving` first: `Canvas` cuts each quad along later edges, which costs too much for a marked bend.
  Use `Canvas` for tiles without one.
- Carry each row's side spans over from its props row unchanged; draw the insides ourselves.
  A new side span, such as a wider roundabout arm that reaches a side, needs Neil's approval first ([provenance](../../../docs/open-models/provenance.md)).
- For the rows listed below as over budget, join dashes into fewer, longer ones and drop shoulder lines first.
- 0x0572 stands 6,974 times and 0x0566 2,884: a plain quad with at most the lines it has today.
- These draw more triangles today than `stunt_gen::budget` allows, so a straight port fails the pack gate or loses pieces: 0x04E4 0x04E8 0x04EC-0x04EE 0x04F0 0x051A 0x051C 0x051E 0x0520 0x0527 0x0529 0x052C 0x052E-0x052F 0x0546-0x0547 0x054B-0x054C 0x0550-0x0551 0x0555-0x0556 0x07C2-0x07C4.
- 0x055F, 0x0566, 0x056D, 0x056E and 0x0572 may spend 60, 0x06DC 127 and 0x0560 138, under `flat_tile`'s `FLOOR` of 200.
  Keep `FLOOR`; choose their lean drawing from the site's budget, and test their kinds in a separate `check_recipe` call with their own `(tris, placed)` pairs.

Paint with `swatch::ASPHALT`, `ROAD`, `WATER`, `GRASS` and `SAND`; `FlatTile::build` marks the ground from those.
0x0535 is water: use `swatch::WATER`, not navy.
By the reviewer's simulation, landing this slice first unmatches the far rows 0x02FC, 0x02FD, 0x04AD, 0x057F, 0x0581, 0x06C7 and 0x07C5, and clears the waivers of 0x0371, 0x04D2, 0x0516, 0x0557, 0x05CE, 0x05D0, 0x05D2 and 0x05D4 (rule 10).
Trim this slice's names from `flat_paving_is_marked_and_nothing_else_is` (`open_model_gen/mod.rs`), the `FLAT` lists in `nature.rs`, `dock.rs` and `flat_plan/mod.rs`, and `the_older_ground_pieces_are_unchanged`.
The last flat slice to land also deletes `every_paved_row_is_marked` (`island_features.rs`), which needs one legacy `flat:` row.

### Consolidation

- **Recipe:** existing `flat_tile`; existing kind `road` for straight, bent and paired roads; new kinds `bands` (areas named by the side spans they join), `corner_cut`, `roundabout`, `waterway`, and `link` or `curve` only for a layout `road` cannot express.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `base`, `bands` (colour and side spans in 48ths), `marking`, `seed`; the side spans in 48ths are the ones the props rows already hold ([NOTICE.md](../../../NOTICE.md), #2306), moved, not read again, to where decision 1 puts them; any new side span needs Neil's approval first.
- **Far versions:** 0x020B 0x023B 0x028C-0x028F 0x02AC 0x02AE 0x02B0 0x03E9 0x04AD 0x04E4-0x04E6 0x04E8-0x04EA 0x04EC-0x04EE 0x04F0-0x04F2 0x0516-0x051A 0x051C 0x051E-0x051F 0x0521 0x0523-0x0527 0x0529 0x052B-0x052C 0x052E 0x0530-0x0532 0x053E 0x0541-0x0543 0x0547-0x054A 0x054C-0x054E 0x0551-0x0553 0x0556-0x0559 0x055E-0x0562 0x0564 0x056B 0x056D-0x0570 0x057D 0x057F 0x0581 0x05CE 0x05D0 0x05D2 0x05D4 0x06D9-0x06DB 0x0792-0x0795 0x07B1-0x07B2 0x07BD-0x07C0 0x07C2-0x07C4; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x023B 0x04E4-0x04E6 0x04E8-0x04E9 0x04EC-0x04ED 0x04F0-0x04F1 0x0516 0x051F 0x0524-0x0525 0x0531-0x0532 0x053E 0x0548 0x054A 0x054D 0x0552 0x0557 0x055E 0x056B 0x057D 0x05CE 0x05D0 0x05D2 0x05D4.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x0572, 0x0526, 0x0543; drawn with `mise run open-compare -- --ids 0x0572,0x0526,0x0543`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `Canvas`, `flat_tile/road.rs`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; each row's colours meet the box sides at the spans its row names, near and far twin alike (port `flat_plan`'s edge-span test before deleting it).
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-flat.toml`, `actors-scenery.toml`, `ground-fill.toml`, `ground-roads.toml`, `ground-water.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 100 generator names; `flat_plan/curve.rs`, the `tile`, `link`, `cut` and `curve` arms of `flat_plan/mod.rs`, `flat:road*` in `nature.rs`, the named `scenery_ground.rs` arms; 35 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; no catalogued film creates these ids, so add an `island-mosaic` pair and a film frame where the island shows one.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `flat-ground`: flat fields, fills and mats

`model-tier: medium`.
Blocked by: #3450.

**Rows (113):** 0x0201 0x0217 0x02AB 0x02AF 0x02B3 0x02F8-0x02F9 0x0307-0x0308 0x031E-0x0320 0x0323 0x0355-0x0356 0x0370 0x0374-0x0375 0x037E 0x0391-0x039C 0x039E-0x03A0 0x03BE-0x03C0 0x03C3 0x03E4 0x03E6 0x0424 0x043C-0x043D 0x0473-0x0478 0x04A9-0x04AC 0x04D5 0x04F6 0x0534 0x0536-0x053D 0x057C 0x057E 0x0580 0x0582-0x0589 0x05BE 0x05C2-0x05C3 0x05CB 0x0609 0x064F 0x0663 0x06B6 0x06CE-0x06CF 0x0724 0x0743 0x0790-0x0791 0x0796 0x07B0 0x07B3-0x07B6 0x07BC 0x07C5-0x07C6 0x3F02-0x3F06 0x3F16-0x3F18 0x3F1E-0x3F20 0x3F24 0x3F51 0x4056 0x4059.

**Today:** Most plain fills and the towels read right.
Wrong outline: 0x03BE-0x03C0, 0x03C3, 0x0791 and 0x07B0 are regular octagons where the game has irregular patches; 0x0790 is a full square and 0x0796 a square with two cut corners; 0x0534 and 0x0536-0x053D are rectangles where it has irregular water; 0x057E and 0x0580 are large irregular lakes with paths; 0x02AB, 0x02AF, 0x02B3, 0x03E4 and 0x03E6 share one generic shore band; 0x3F16 and 0x3F17 lack their dark marks and 0x3F18 is sand, not olive.
Not flat in the game: 0x4056 is a slab 2.5 m high with a red rim; 0x4059 (23 films) is a floor with small upright marks and a small blue box; 0x3F24 is a raised tee with a round green; 0x3F1E-0x3F20 have a bent fairway, bunkers, a green and a flag; 0x04D5 has a blue wall side 2 m high.

- Give each wrong row the outline described above, picked by eye from the top view, as a named table in the recipe.
- Where a patch meets a tile side, check its neighbours: a side span already in a props row carries over; a new one needs Neil's approval first (provenance).
- Towels and golf mats keep their pattern and gain a fringe or a hem.
- 0x0307, 0x0308 and 0x031E-0x0320 are grey `building:flat` boxes today but are paved slabs in the game: draw them as `slab`.
- These draw more triangles today than `stunt_gen::budget` allows, so a straight port fails the pack gate or loses pieces: 0x0374.
- 0x06CE may spend 120, under `flat_tile`'s `FLOOR` of 200.
  Keep `FLOOR`; choose their lean drawing from the site's budget, and test their kinds in a separate `check_recipe` call with their own `(tris, placed)` pairs.

0x0473-0x0477 are flat olive marks far off, drawn by `hill:patch` today; as `patch` they may clear their waivers.
Before calling any other row flat, check its box height: 0x07B6 is 4.25 m, 0x057C 3.56, 0x0583 2.98, 0x02F8 80 and 0x02F9 56.
Do not paint the rail beds 0x06CE and 0x06CF or 0x4056's top in a road swatch, or they are marked as tarmac.
Trim this slice's names from `flat_paving_is_marked_and_nothing_else_is` (`open_model_gen/mod.rs`), the `FLAT` lists in `nature.rs`, `dock.rs` and `flat_plan/mod.rs`, and `the_older_ground_pieces_are_unchanged`.
The last flat slice to land also deletes `every_paved_row_is_marked` (`island_features.rs`), which needs one legacy `flat:` row.

### Consolidation

- **Recipe:** existing `flat_tile`; new kinds `field`, `patch`, `shore`, `pool`, `slab`, `mat`, `green`.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `ground` (a swatch role), `outline` (a named outline of ours), `trim`, `seed`; the side spans in 48ths are the ones the props rows already hold ([NOTICE.md](../../../NOTICE.md), #2306), moved, not read again, to where decision 1 puts them; any new side span needs Neil's approval first.
- **Far versions:** 0x0201 0x0217 0x02F8-0x02F9 0x0307-0x0308 0x031E-0x0320 0x0323 0x0355 0x0374-0x0375 0x0473-0x0478 0x04F6 0x057C 0x0583 0x0585-0x0587 0x0663 0x06CE-0x06CF 0x0790-0x0791 0x0796 0x07B0 0x07B3-0x07B5 0x07BC 0x07C5; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x0201 0x0217 0x02F9 0x0374 0x0473-0x0478 0x04F6 0x057C 0x0586.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x3F05, 0x0537, 0x03BE; drawn with `mise run open-compare -- --ids 0x3F05,0x0537,0x03BE`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `Canvas`, `Profile::poly`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; no two outlines in the family are the same; water faces are marked `Water`.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-building.toml`, `actors-flat.toml`, `actors-scenery.toml`, `actors.toml`, `ground-fill.toml`, `ground-roads.toml`, `ground-water.toml`, `hills.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 37 generator names; `flat:fill`, `fields`, `patch`, `coast`, `lake`, `farm`, `disc`, `triangle`, `tile:*` but `tile:path:diag`, `hill:patch:olive:*` and the scenery arms these rows name; `building:flat:grey` stays until `buildings`, so its name and tie line do not go here; 21 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `flat-airfield`: airfield tiles

`model-tier: medium`.
Blocked by: #3450.

**Rows (55):** 0x04B7-0x04B9 0x04BB-0x04BC 0x04BE-0x04C0 0x04C2-0x04C3 0x04C6-0x04CE 0x04D1 0x04D3 0x04D9-0x04E3 0x04F4-0x04F5 0x0738-0x0742 0x0746-0x074F.

**Today:** The tiles match well: runways, taxiways, aprons, designators and lamps line up across tiles.
0x04D9 is not flat: a 32 m pad, 10 m high, with a two-storey octagonal core and cables to its corners.

- Move each layout into a typed table in `flat_tile/airfield.rs`, one named `plan` per distinct layout, as `grounds` already does for 0x04C4 and 0x04D0.
- Keep the lamps: white runway edge lamps every 8/48 of a side on the tile's fixed grid, yellow ones along each threshold (`Canvas::lamp`, `LAMP_HEIGHT_M`).
- Runway designators come from `flat_plan/runway_glyphs.rs`; move the table, do not redraw it, and point `python/scripts/runway_glyphs.py` at the new path.
- 0x04D9 goes to `grounds`, beside 0x04D7: a pad, a two-storey octagonal core and cables from its top to the corners.
- These draw more triangles today than `stunt_gen::budget` allows, so a straight port fails the pack gate or loses pieces: 0x04BE 0x04C2-0x04C3 0x04F4-0x04F5 0x0738 0x0741.

Moving the glyphs also changes the path named in `assets/packs/CREDITS.md`, `data/open/props/README.md` and the script's docstring; `tests/test_bake_env.py` imports the script.
Trim this slice's names from `flat_paving_is_marked_and_nothing_else_is` (`open_model_gen/mod.rs`), the `FLAT` lists in `nature.rs`, `dock.rs` and `flat_plan/mod.rs`, and `the_older_ground_pieces_are_unchanged`.
The last flat slice to land also deletes `every_paved_row_is_marked` (`island_features.rs`), which needs one legacy `flat:` row.

### Consolidation

- **Recipe:** existing `flat_tile`; new kinds `airfield`, `apron`, `spur`, `windsock_circle`; and `grounds`, new kind `cable_pad` for 0x04D9.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `plan` (a named layout), nothing else; 0x04D9 `kind` only; the side spans in 48ths are the ones the props rows already hold ([NOTICE.md](../../../NOTICE.md), #2306), moved, not read again, to where decision 1 puts them; any new side span needs Neil's approval first.
- **Far versions:** 0x04B7-0x04B9 0x04BB-0x04BC 0x04BF-0x04C0 0x04C6-0x04CE 0x04D1 0x04D3 0x0738-0x0741; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x04B9.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x04DC, 0x04C3, 0x0742; drawn with `mise run open-compare -- --ids 0x04DC,0x04C3,0x0742`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `Canvas`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; side spans of neighbouring plans agree; lamp count and spacing per plan (port the test at `flat_plan/air.rs`).
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-flat.toml`, `actors-scenery.toml`, `buildings.toml`, `ground-fill.toml`, `ground-roads.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 53 generator names; `flat_plan/air.rs`, `flat_plan/airfield.rs`, `flat_plan/runway_glyphs.rs`, `scenery:yard:lines`, `scenery:pad:cables`; 19 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; no catalogued film creates these ids, so add an `island-mosaic` pair and a film frame where the island shows one.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `flat-plans`: far plans and footprints

`model-tier: medium`.
Blocked by: #3450.

**Rows (44):** 0x02FA-0x02FE 0x0301-0x0302 0x0309-0x030B 0x031C-0x031D 0x0321-0x0322 0x0354 0x037C-0x037D 0x0423 0x042B-0x042D 0x0457-0x0458 0x04BA 0x053F-0x0540 0x0544-0x0545 0x054F 0x0554 0x0567 0x056C 0x05A1 0x064A 0x06C7-0x06CA 0x06CD 0x06D1 0x4006 0x405E-0x405F 0x4062.

**Today:** Most read right as flat stand-ins.
0x06C7 and 0x06C8 are visibly off in layout, and 0x0301 and 0x0302 have an angular dark basin with thin lines leading off, not square slabs.

- Redraw 0x06C7 and 0x06C8, the far town grids, simply: streets, a few roof patches, a few trees, in under 200 triangles (559 and 666 today).
- 0x06D1 stands 3,312 times and may spend 60 triangles (230 today): keep the rails and drop the sleepers.
- 0x0567 and 0x056C take `highway_diagonal`, as 0x0568-0x056A do, which should fit their 60 triangles (107 today) and clear 0x0568's waiver in `far-twins/flat_tile.toml`.
- The rest keep their layout as named tables.
- These draw more triangles today than `stunt_gen::budget` allows, so a straight port fails the pack gate or loses pieces: 0x031C 0x0540 0x0567 0x056C 0x06C7-0x06C8 0x06CD 0x06D1.
- 0x0567, 0x056C, 0x06CD and 0x06D1 may spend 60, under `flat_tile`'s `FLOOR` of 200.
  Keep `FLOOR`; choose their lean drawing from the site's budget, and test their kinds in a separate `check_recipe` call with their own `(tris, placed)` pairs.

0x06C7 and 0x06C8 are rows #3198 tracks; say so there when they are redrawn.
Do not paint the rail beds 0x06CD and 0x06D1 in a road swatch, or they are marked as tarmac.
Trim this slice's names from `flat_paving_is_marked_and_nothing_else_is` (`open_model_gen/mod.rs`), the `FLAT` lists in `nature.rs`, `dock.rs` and `flat_plan/mod.rs`, and `the_older_ground_pieces_are_unchanged`.
The last flat slice to land also deletes `every_paved_row_is_marked` (`island_features.rs`), which needs one legacy `flat:` row.

### Consolidation

- **Recipe:** existing `flat_tile`; existing kind `highway_diagonal` for 0x0567 and 0x056C, `road` where it fits 0x054F and 0x0554; new kinds `plan` (a named layout) and `footprint` (a named outline).
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `plan` or `outline`, `ground`; the side spans in 48ths are the ones the props rows already hold ([NOTICE.md](../../../NOTICE.md), #2306), moved, not read again, to where decision 1 puts them; any new side span needs Neil's approval first.
- **Far versions:** 0x02FA-0x02FE 0x0301-0x0302 0x0309-0x030B 0x031D 0x0321-0x0322 0x037D 0x042B-0x042C 0x0458 0x053F-0x0540 0x054F 0x0554 0x0567 0x05A1 0x06C7-0x06C8 0x06CA 0x06CD; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x02FA 0x02FE 0x0302 0x031D 0x054F 0x0554 0x06C8 0x06CD.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x06D1, 0x02FD, 0x06C7; drawn with `mise run open-compare -- --ids 0x06D1,0x02FD,0x06C7`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `Canvas`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; 0x06CD, 0x06D1, 0x0567 and 0x056C draw within 60 triangles and still show their main lines.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-flat.toml`, `actors-scenery.toml`, `ground-fill.toml`, `ground-roads.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 33 generator names; `flat_plan/mod.rs` with its last user (`hills` and `playground` also take rows from it), `flat:footprint:*` in `buildings.rs`, `stadium:field`, `dock:basin:flat`, `scenery:park:pond`, `scenery:plant:flat:1`; 13 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `crags`: rock crags and stone wedges

`model-tier: medium`.
Blocked by: nothing.

**Rows (39):** 0x0213-0x0215 0x02A0-0x02A6 0x030C-0x0311 0x0314-0x0315 0x034E 0x0350 0x0369 0x03D4-0x03D7 0x03DA 0x0450-0x0453 0x0464 0x063B 0x0644-0x0647 0x3F09-0x3F0B.

**Today:** Kind and colour mostly read right at a glance, but many share one simple solid.
0x034E lacks the game's masonry sea wall and wide water; 0x0464 is a distant army camp, standing in for tents, a hangar and armour, not rubble.

- Faceted rock from a jittered ring loft: a broad foot, a broken top, no two faces level.
- A crag that meets a tile side keeps its foot on that side: check `mise run island-mosaic` before and after.
- `bored` keeps the tunnel opening clear for the road or rail that runs through it.
- The three boulders 0x3F09-0x3F0B are in over 30 films each: keep them inside today's outline.
- These draw more triangles today than `stunt_gen::budget` allows, so a straight port fails the pack gate or loses pieces: 0x0644.

Empty `MIXED_WINDING` in `island_features.rs`: its two ids, 0x030E and 0x030F, are redrawn here, and `every_closed_part_of_an_open_model_faces_outward` pins the list.

### Consolidation

- **Recipe:** new `crag`; kinds `boulder`, `spires`, `ridge`, `wedge`, `ledge`, `bored` (with a tunnel mouth), `far_camp`.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `stone` (`brown`, `grey`), `features` (`turf`, `strip`, `water`), `seed`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x0214-0x0215 0x02A2-0x02A4 0x030D 0x030F 0x0311 0x0315 0x03D4 0x03D7 0x0451 0x0453 0x0464 0x063B; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x02A2-0x02A4 0x0464.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x3F09, 0x02A5, 0x0452; drawn with `mise run open-compare -- --ids 0x3F09,0x02A5,0x0452`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `canyon`'s `Mass` pieces as a model. **Parts added:** `parts/rock.rs`, a jittered faceted loft, also used by the `canyon` and `hills` slices; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; face directions point out; the tunnel of 0x03D5, 0x03D7 and 0x0644 is open along its axis.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-rock.toml`, `actors-scenery.toml`, `hills.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 26 generator names; `hill:crag:*` but `hill:crag:brown:flat` (rows use it as `hill:crag:brown:flat:z`), which `canyon` retires, `hill:wedge:stone:*`, `hill:ridge:brown`, `hill:tunnel:*` in `hills.rs`, `rock:stone`, `scenery:spikes:*`, `scenery:rubble:*`; 12 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `canyon`: sand mesas and cliffs

`model-tier: medium`.
Blocked by: #3454.

**Rows (40):** 0x047A-0x0489 0x0495-0x0498 0x049F-0x04A1 0x05DB-0x05DF 0x05E2-0x05E9 0x05EE-0x05F0 0x05F5.

**Today:** Wrong: 0x047C, 0x047D, 0x0486-0x0489 and 0x0495-0x0498 all draw one boulder where the game has tan and brown cliff pieces with dark tops, some with a road strip.
0x047A and 0x047B are dark-topped cliffs of the same sort.
The gorge pools 0x047E-0x0481, 0x0484 and 0x0485 and their far 0x049F-0x04A1 are stepped.
0x0482 and 0x0483 are open sand basins where the game has a dark-topped brown mass with a narrow inlet of water.
The sand mesas 0x05DB-0x05F5 read about right.

- Give each cliff pair one piece table in the recipe, drawn by eye from its own sheet, with a dark cap and the road strip where the game shows one; the far row copies the near one's kind.
- Pools: an irregular bank round level water marked `Water`; 0x047E keeps its dam and 0x047F stays without it.
  0x049F-0x04A1 are far `gorge_pool`s.
  0x0482 and 0x0483 take a new kind `inlet`: a dark-capped mass with water in one notch.
- 0x05E2-0x05E6: keep the tunnel bore clear.
  0x05E7 stands in for 0x05E6 alone: give both `bored_hill`, or keep the waiver.
- `FLOOR` is 330, but 29 of these rows may spend less, 19 of them 200.
  Add every row to the recipe's `ROWS` test table, so `every_row_can_pay_for_every_piece` checks that it draws whole at its own budget.
- These draw more triangles today than `stunt_gen::budget` allows, so a straight port fails the pack gate or loses pieces: 0x047E-0x0481 0x0484-0x0485 0x049F-0x04A1.

Two gates in `stunt_gen_gates.rs` change here.
`canyon_rock_keeps_its_hue_as_a_film_darkens` refuses road and water hues: skip faces painted as road, water or dam and still check every rock face.
`GROUND_BY_RECIPE`'s `canyon` line gains `Tarmac`.
`data/open/prop_assets.toml` scatters stones on 0x05DB, 0x05DC, 0x05DD, 0x05DF, 0x05E7, 0x05E9 and 0x05F5 and avoids palette entry 38, the old asphalt: check which entry the new road strip snaps to, put it in `avoid`, and show a modern-look picture of one.
`prop_assets/tests.rs` uses `tunnel:hill` as a sample mesh: use `wireframe`.
Drop the four `hill:` sand pins from `stunt-gen/tests/baseline.rs`.

### Consolidation

- **Recipe:** existing `canyon`; new kinds `mesa_ramp`, `mesa_step`, `shelf`, `pass`, `spur`, `corner`, `peak`, `bored_ridge`, `bored_hill`, `gorge_pool`, `inlet`, `capped_crag` (0x047A-0x047B) and five cliff kinds named by outline, one for each pair 0x047C-0x047D, 0x0486-0x0487, 0x0488-0x0489, 0x0495-0x0496 and 0x0497-0x0498.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `features` (`road`, `water`, `dam`), `seed`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x047B 0x047D 0x047F 0x0481 0x0483 0x0485 0x0487 0x0489 0x0496 0x0498 0x049F-0x04A1 0x05DB-0x05DD 0x05DF 0x05E3 0x05E5 0x05E7 0x05E9 0x05F0 0x05F5; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x047F 0x05E7.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x0497, 0x0484, 0x05EF; drawn with `mise run open-compare -- --ids 0x0497,0x0484,0x05EF`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `canyon/tiles.rs`. **Parts added:** none (uses `parts/rock.rs`); added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; each cliff kind differs from the others; bores are open; water is level and marked.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-rock.toml`, `hills.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 18 generator names; `rock:grey`, `crater`, `crater:edge`, `crater:dam`, `crater:pool`, `tunnel:hill`, `tunnel:mountain`, `tunnel:mountain2`, `hill:mesa/pass/shelf/spur/corner:sand/peak:sand` in `nature.rs`, `hill:canyon:water` and `hill:crag:brown:flat` in `hills.rs`; 9 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; no catalogued film creates these ids, so add an `island-mosaic` pair and a film frame where the island shows one.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `hills`: olive hills and golf mounds

`model-tier: medium`.
Blocked by: #3454.

**Rows (18):** 0x0312-0x0313 0x0401 0x042A 0x0443 0x0445-0x0448 0x0465-0x0468 0x3F1A-0x3F1D 0x4005.

**Today:** Wrong: 0x0465-0x0468 are olive square peaks where the game has dark brown eight-sided crags; 0x0445 and 0x0447 are whole peaks where it has half a hill with a road; 0x3F1A-0x3F1D lack their bunker, green and flag; 0x4005 (9 films) is a flat plan where it has a grass hill 8 m high with trees, a small marked square and a paved rim.

- Rounded or faceted slopes with smooth normals, never a stepped pyramid.
- 0x3F1A-0x3F1D are in films: keep the walkable outline, and set the bunker and green into the slope.
- 0x4005: check the films that use it before raising the ground under their actors.

0x0401 is a thin upright green panel in the game, and its props row has `min` z equal to `max` z, which `build_recipe` refuses: delete its `min` and `max`, so it takes its `shapes.csv` box.
0x0465-0x0468 may fit `crag` better once it exists; if so, bind them there and say so in the PR.
Add `hill`'s line to `GROUND_BY_RECIPE`.

### Consolidation

- **Recipe:** new `hill`; kinds `peak`, `half_peak`, `corner`, `wedge`, `golf_mound`, `park_knoll` (0x4005); existing `wall`, kind `flat`, for 0x0401.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `cover` (`olive`, `brown`, `fairway`), `features` (`road`, `bunker`, `flag`, `trees`), `seed`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x0313 0x0466 0x0468; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; no waiver today, so a near and far pair must match or gain one.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x0465, 0x3F1B, 0x0445; drawn with `mise run open-compare -- --ids 0x0465,0x3F1B,0x0445`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `grounds`'s mound pieces as a model. **Parts added:** none (uses `parts/rock.rs`); added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; a hill's foot reaches every box side it touches today.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-flat.toml`, `actors.toml`, `hills.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 6 generator names; `hill:corner:olive`, `hill:peak:olive`, `mound:fairway` in `nature.rs`, `hill:wedge:olive:*` in `hills.rs`, 0x4005's `flat:plan` name; 2 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `town-blocks`: town blocks

`model-tier: medium`.
Blocked by: nothing.

**Rows (33):** 0x02C8-0x02CD 0x02D0-0x02D3 0x02D7-0x02E6 0x0669-0x066F.

**Today:** The dense blocks (0x02C8-0x02E6) are a grid of nine boxes with streets between; the game's are touching flat-roofed blocks of uneven size round open courts.
The sparse blocks read right.

- Uneven blocks that touch, round one or two open courts, with no street grid inside the tile.
  Taller blocks only on the 12 rows with boxes 12 m or higher (0x02C8-0x02CD, 0x02D0-0x02D3, 0x02E5-0x02E6).
  Mostly flat roofs with a parapet.
- Rows sit side by side many times (0x02DA 166, 0x02DC 138): blocks must meet the tile sides; check `mise run island-mosaic`.
- No `Look::Windows`: only `building` may ask for it; paint panes instead.
- These ids also have a `split` row in `data/open/packs/kenney.toml`, which needs the old mesh: 0x02C8-0x02CD 0x02D0-0x02D3 0x02D7-0x02E6.
  Take them out of it (decision 2).

Update `picks_and_kenney_split_the_old_id_rows_by_generator` (`prop_assets/tests.rs`): the `kenney` ids fall by 26 and the count without a generator stays.
`every_split_row_composes_its_generator_into_its_box` (`prop_assets/compose.rs`) asserts at least 35 split rows: lower that number to the rows left (this slice removes 26).
The last of `town-blocks`, `buildings` and `towers` to land deletes the test.
Drop `town_block:0` from the `plain` list of `flat_paving_is_marked_and_nothing_else_is` (`open_model_gen/mod.rs`).

### Consolidation

- **Recipe:** new `town_block`; kinds `quilt` (dense low blocks), `sparse`.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `density`, `seed`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x02C8 0x02CA 0x02CC 0x02D0 0x02D2 0x02D7 0x02D9 0x02DB 0x02DD 0x02DF 0x02E1 0x02E3 0x02E5 0x0669-0x066F; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x0669-0x066F.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x02DA, 0x02CD, 0x066D; drawn with `mise run open-compare -- --ids 0x02DA,0x02CD,0x066D`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `parts::roof`, `parts::wall`, `parts::bands`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; two seeds differ; courts stay open; near and far twins share their block plan.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors.toml`, `buildings-lots.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 14 generator names; `town_block` in `mod.rs`, `town_block:sparse:*` in `buildings.rs`; no `square-meshes.toml` line; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; no catalogued film creates these ids, so add an `island-mosaic` pair and a film frame where the island shows one.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `buildings`: plain buildings

`model-tier: medium`.
Blocked by: #3451, #3460.

**Rows (28):** 0x0260 0x034F 0x036F 0x03E1-0x03E2 0x03FB-0x03FC 0x05A0 0x05A3 0x05BF 0x0670-0x0673 0x06A4 0x06A7 0x06E7-0x06E8 0x072A 0x0737 0x3F26 0x3F34-0x3F35 0x402A-0x402B 0x405A 0x4094 0x4096.

**Today:** Wrong: 0x05BF (the game has a long lodge with a stepped roof), 0x06A4 and 0x06A7 (a gabled house with a hedge and fence), 0x06E7 and 0x06E8 (small shops on a paved lot), 0x402B (a shop with a tall red sign), 0x0260 (a gabled bar with a bull's head on its roof), 0x405A (a gate booth with a barrier arm).
0x4094 and 0x4096 have a low wall along one end, with the roof about a quarter of the height below it, where ours are plain boxes.
0x3F26 and 0x05A3 are plain blocks in the game too.
The church and fire-hall lots read right.

- Pick the nearest existing kind first; add a kind only when none reads right.
  `kiosk` is a gabled counter and `outhouse` a board hut, so neither fits the phone booth 0x3F34 or the blue toilet 0x3F35.
- The plain blocks (0x4094 is in 21 films, 0x3F26 in 15) are stand-ins films build with: keep the roof where the game has it and the sides square at the box, and add only a plinth or panel lines inside the outline.
- 0x036F, 0x03E2 and 0x03FC are far stand-ins: few masses, no fine marks.
- 0x034F: a hall behind a wall beside a water basin with two jetties; mark the basin `GroundKind::Water`.
- These ids also have a `split` row in `data/open/packs/kenney.toml`, which needs the old mesh: 0x03FB 0x05A0 0x06A4 0x06A7 0x06E7-0x06E8 0x072A 0x0737.
  Take them out of it (decision 2).

`flat-ground` takes five `building:flat:grey` slabs and `yard-props` the chest 0x3F2C, so that name and its tie line go only here, after both.
Replace the three uses of `building:flat:grey` in `prop_assets/tests.rs` with a small `OpenModelMesh` box built in the test; `wireframe` is also the floor mesh, so it would make the pack-left-out test prove nothing.
Use `wireframe` for `lot:church` in `rows_sharing_a_generator_keep_their_own_yaw` (`island_features.rs`).
Update `picks_and_kenney_split_the_old_id_rows_by_generator`: the `kenney` ids fall by 8, and the count without a generator rises by 4 (0x0260, 0x05BF, 0x402B and 0x4096 keep their `kenney` model rows).
0x072A's near id 0x0729 is in `skip.toml`, so it has no near row: draw it from its own sheet.
PR 3396 also edits `building/{mod,facade,works}.rs`: merge it first or expect conflicts.
`every_split_row_composes_its_generator_into_its_box` (`prop_assets/compose.rs`) asserts at least 35 split rows: lower that number to the rows left (this slice removes 8).
The last of `town-blocks`, `buildings` and `towers` to land deletes the test.

### Consolidation

- **Recipe:** existing `building`; existing kinds `church` (`spire`, `lawn`) for 0x0670-0x0671, `firehouse` for 0x0672-0x0673, `house` with a `fenced` feature added for 0x06A4 and 0x06A7, and `bar`, `compound`, `shopfront` or `plant` where one fits; new kinds `plain_block` (0x3F26, 0x05A3, and 0x4094 and 0x4096 with an `end_wall` feature), `lodge_hall`, `drive_in`, `park_gate`, `phone_booth`, `portable_toilet`, `yard_blocks`, `basin_hall` (0x034F).
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `front`, `style`, `features`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x036F 0x03E2 0x03FC 0x05A0 0x05A3 0x0671 0x0673 0x06A7 0x06E8 0x072A; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x036F 0x05A3.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x402B, 0x06A4, 0x4094; drawn with `mise run open-compare -- --ids 0x402B,0x06A4,0x4094`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** the `building` parts and designs. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; 0x3F26 and 0x05A3 are level at the box height; 0x4094 and 0x4096 have a level roof below their end wall.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-building.toml`, `actors-prop.toml`, `actors-scenery.toml`, `actors.toml`, `buildings-lots.toml`, `buildings.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 19 generator names; `flat_building`, `gable_building`, `lot_church`, `lot_fire_hall`, `building:compound:*`, `scenery:complex:2`, `scenery:blocks:scatter`, `scenery:blocks:scattered`, `scenery:block:brick`, `scenery:block:olive`, `scenery:plant:basin`, `prop:bar:bull`, `prop:booth`, `prop:drive-in`, `prop:gate`, `prop:toilet`; 6 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `playground`: playground, benches and fountains

`model-tier: medium`.
Blocked by: nothing.

**Rows (15):** 0x037F 0x03C6 0x3F08 0x3F0C 0x3F29 0x3F31 0x3F33 0x3F36 0x3F42 0x3F4E-0x3F50 0x4031 0x403D 0x404F.

**Today:** Wrong: 0x037F is a tan board where the game has football goalposts; 0x3F31 is a duck where it has a spring rider on a stand; 0x3F36 is an upright pavilion where it has a radar station, a tilted dish on a short mast over a low square hut; 0x3F08 is drawn as a pool deck where it has a road checkpoint with lane lines, a wide overhead sign, two booths and barrier arms; 0x3F4E is a flat sand tile where it has a net on two posts and corner flags; 0x403D is a flat plan where it has a track, a grandstand with a red roof and small buildings, 14 m high.

- Goalposts: two uprights, a crossbar and a padded base, thin enough to fly through.
- The ferris wheel and swing keep their hubs and seats where the box allows; no moving parts.
- Benches differ by slats, back and legs, so the three stay apart.
- 0x3F08, 0x3F4E and 0x403D: keep the ground level where films stand actors on it, and keep the checkpoint's lanes open.

No sign carries the game's words: 0x3F08's and 0x403D's signs and 0x3F0C's advert board stay blank or take our own pictogram.
If a kind marks a lawn or a road, give its recipe the matching line in `GROUND_BY_RECIPE`.

### Consolidation

- **Recipe:** existing `playground`; new kinds `swing`, `seesaw`, `ferris_wheel`, `water_slide`, `spring_rider`, `bench`, `fountain`, `goalposts`, `beach_court` (0x3F4E); `set_piece` new kind `checkpoint` (0x3F08); `stadium` new kind `racetrack` (0x403D); `military` new kind `radar_station` (0x3F36).
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `style` for the three benches and `paint` for 0x3F36; no sizes or places; every value chosen by eye.
- **Far versions:** none of these ids is a far stand-in in `data/open/far-shapes.csv`.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x3F36, 0x3F42, 0x037F; drawn with `mise run open-compare -- --ids 0x3F36,0x3F42,0x037F`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `parts::paint`, `military`'s `Dish` (both 0x3F36). **Parts added:** none.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; the goal mouth is open; seats hang from their bars.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-flat.toml`, `actors-prop.toml`, `actors-scenery.toml`, `actors.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 14 generator names; `infrastructure.rs`, `swing_set` and `seesaw` in `towers.rs`, `bench_wood`, `prop:pavilion` in `billboards.rs`, `prop:slide:water` in `hills.rs`, the two `flat:plan` names, and the arms of `props.rs`, `scenery.rs` and `scenery_misc.rs` these rows name; 6 lines of `square-meshes.toml`; the § 10 checklist run.
  0x3F31 drew `animal:bird:grey`, whose code in `animal.rs` leaves with the `animals` slice.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `yard-props`: yard and film props

`model-tier: medium`.
Blocked by: nothing.

**Rows (21):** 0x03C8-0x03C9 0x03DF-0x03E0 0x3F07 0x3F0D-0x3F0E 0x3F14 0x3F19 0x3F21-0x3F22 0x3F25 0x3F27 0x3F2A-0x3F2C 0x3F2E-0x3F2F 0x3F32 0x3F52 0x4090.

**Today:** Wrong: 0x3F21 (a red spotlight on a four-footed stand), 0x3F2F (a mailbox on a post) and 0x4090 (a wind turbine 7 m tall) all draw as the same flag post; 0x3F2C is a chamfered chest with a lid seam, not a building.
Boxy or missing parts: 0x3F07 has no round speakers, 0x3F22, 0x03DF and 0x03E0 are blocks for one gun on a bipod, 0x3F2E has a stepped roof, 0x3F0E is plain where the game's camo tent has facets and a dark opening.

- Round parts (speakers, spotlight, basin, satellite) use `Solid::revolve` with Gouraud shading.
- One mailbox kind serves 0x03C8, 0x03C9 and 0x3F2F by `style`.
- Each row is a separate object: give Ember one object at a time and show Neil one per picture.

0x03DF, 0x03E0 and 0x3F22 all take `bipod_gun`: add the three ids to `WEAPON_IDS` in `crates/stunt-cli/src/cad_export/mod.rs` in the same PR, or the CAD export stops refusing 0x3F22.
PR 3435 adds the `ship:` ids to the same list.
Keep 0x3F27's `hide_inside`.

### Consolidation

- **Recipe:** existing `set_piece` (new kinds `boombox`, `call_box`, `beams`, `haystack`, `coffin`, `basin`, `satellite`, `bipod_gun`, `lean_to`, `spotlight`, `mailbox`, `chest`); `windmill` (new kind `turbine` for 0x4090); `tent` (`ridge` with a new `camo` feature), `bin` and `gravestone` where they fit.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `style`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x03DF; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; no waiver today, so a near and far pair must match or gain one.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x3F07, 0x3F2F, 0x3F0E; drawn with `mise run open-compare -- --ids 0x3F07,0x3F2F,0x3F0E`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `parts::post`, `parts::planks`, `Solid::revolve`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; round parts are smooth and closed; each object stands on the ground.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-building.toml`, `actors-post.toml`, `actors-prop.toml`, `actors-scenery.toml`, `actors.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 17 generator names; `props.rs` with its last user, `post` in `mod.rs`, `nature::tent`, `prop:satellite:upright` in `billboards.rs`, `scenery:mailbox:*`, `scenery:ramp:legs:*`; `building:flat:grey` stays until `buildings`; 13 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `bridges`: bridge pieces and arches

`model-tier: medium`.
Blocked by: #3351; it waits for PR 3396 (edits `bridge.rs`).

**Rows (35):** 0x0228-0x0233 0x0235-0x0237 0x024C-0x024E 0x0250 0x0252-0x0259 0x0290 0x0328 0x032D-0x032E 0x03D0-0x03D2 0x4088.

**Today:** Cables, half arches and overpasses read right.
0x0235-0x0237 draw a deck where the game has a sloping deck on two legs; 0x0250 is a bridge between two mounds and draws both crudely.

- Pieces butt against each other (cables to towers, half arches to half arches): keep each end where it is today and check a mosaic of the span.
- 0x4088 is in 14 films, which fly or drive through it: its opening must be at least as wide and high as today's.
- The far cables may be plain sagging strips.
- These draw more triangles today than `stunt_gen::budget` allows, so a straight port fails the pack gate or loses pieces: 0x024D-0x024E 0x0252 0x0254 0x0256 0x0258 0x03D0.

`stunt-gen/tests/baseline.rs` pins `bridge:deck`, `bridge:cable` and `bridge:truss`: drop the pins with the code.

### Consolidation

- **Recipe:** existing `bridge`; existing kinds `approach` for 0x0235-0x0237, `truss_deck` for 0x024C-0x024E, and `cable_span`, `bowstring`, `portal` where they fit; new kinds `half_arch`, `overpass`, `gate_arch`, `arched_portal`.
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `features`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x0228-0x0229 0x022B-0x022C 0x022E-0x022F 0x0231-0x0232 0x024C-0x024D 0x0250 0x0252 0x0254 0x0256 0x0258 0x0290 0x032E 0x03D0-0x03D2; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x0250 0x03D0.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x4088, 0x0237, 0x0230; drawn with `mise run open-compare -- --ids 0x4088,0x0237,0x0230`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `parts::cable`, `parts::truss`, `parts::curved_band`, `parts::ramp`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; the portal and gate arches are open along their axis; a cable's two ends reach the box ends.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-bridge.toml`, `actors-scenery.toml`, `actors.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 11 generator names; `bridge:*` and `arch*` in `nature.rs`, `tunnels.rs`, `scenery:bridge:ramps`, `scenery:truss:twin`; 10 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `walls`: walls, fences and castle pieces

`model-tier: medium`.
Blocked by: nothing.

**Rows (26):** 0x0264 0x0267-0x0268 0x0282 0x0291 0x02A9 0x0319-0x031B 0x0326-0x0327 0x0329-0x032C 0x0388-0x038F 0x03CE 0x03EF 0x4033.

**Today:** Wrong: 0x4033 is a stone wall where the game has a road barrier with a green top; 0x038C-0x038F fence one pair of opposite sides where it fences two sides in an L; 0x0326 and 0x0327 are a broad dock where it has a thin castle wall in a square ring with a gate block, inside a moat; 0x03EF is a dark stone wall where it has a thin green panel.
0x0319 and 0x031A are a flat outline where it has a rail fence with goats inside.

- `edge_pair` gains an optional `front` (`Side`, as `stadium` has) naming one fenced side; the other is the next one clockwise.
- `castle_ring`: a crenellated square ring wall with a gate block, in a moat marked `GroundKind::Water`.
- `goat_pen`: posts and rails round the box with a few white goats a handful of triangles each; match the fence rows it stands in for.
- 0x0264 stands 136 times: posts and rails only, no palings.
- Castle towers are open drums with a sunken floor in the game: keep the open top, and add battlements, a batter at the foot and painted arrow slits as our own detail.

#3198 keeps 0x031A with a waiver; note there that this slice redraws it.

### Consolidation

- **Recipe:** existing `wall` (existing `flat` for 0x03EF; new kinds `stone`, `jersey_barrier`, `castle_tower`, `castle_ring`), `fence` (new kinds `rail`, `edge_pair`, `goat_pen`), `stadium` (new kind `seat_block`).
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `style`, `features`, and `front` for `edge_pair`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x0268 0x0282 0x0291 0x02A9 0x0319-0x031A 0x0326-0x0327; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x0319-0x031A 0x0327.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x0264, 0x4033, 0x0282; drawn with `mise run open-compare -- --ids 0x0264,0x4033,0x0282`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `parts::post`, `parts::railing`, `parts::tiers`, `parts::wall`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; 0x038C-0x038F fence exactly two adjoining sides, and different ones per row.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-dock.toml`, `actors-scenery.toml`, `actors-tower.toml`, `actors-wall.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 7 generator names; `tower_castle` in `mod.rs`, `wall:stone` and `fence:*` in `nature.rs`, `dock:basin`, `stadium:seats`, `scenery:lot:lights`; `dock.rs` and `stadium.rs` go with whichever of this slice and `flat-plans` lands second; 4 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `greenery`: tree rows, hedges and plants

`model-tier: medium`.
Blocked by: nothing.

**Rows (47):** 0x03F3 0x03F6 0x04F7 0x0771-0x0773 0x0775-0x077B 0x077D-0x078F 0x0798-0x07A0 0x3B04 0x3B08 0x3B0A-0x3B0B 0x3F2D 0x3F30.

**Today:** Tree edges and most hedges read right but each strip costs more than a recipe may spend (up to 1,596 triangles).
0x3B08 is a thin sapling where the game has a tall flowering stalk; 0x3F2D has the path but not its palms.

- Tree rows: overlapping crowns with a shared bare base, cut to the row's budget; 0x078D and 0x078E stand 272 times and may spend about 367 triangles each.
- Strips meet at tile corners: keep each on the side it lines today.
- 0x04F7 and 0x3F2D: a path with palms on both sides, from `tree`'s `palm`.
- These draw more triangles today than `stunt_gen::budget` allows, so a straight port fails the pack gate or loses pieces: 0x0771-0x0773 0x0775-0x0777 0x0779-0x077B 0x077D-0x077F 0x0781-0x0783 0x0785-0x0787 0x0789-0x078B 0x078D-0x078F.

`palm_path` marks its grass `Grass` and its path `Sand`: add `("tree", &[Grass, Sand])` to `GROUND_BY_RECIPE`.
`lowpoly_tree.rs` holds code ported from Rand Monster's generator under MIT, credited in `NOTICE.md`.
Write the recipe fresh and port none of it; if any ported code moves, its licence text moves with it.
Ask Neil before removing the credit, and leave it in place until he answers.
`every_generator_is_closed` in `mod.rs` skips `tree:lowpoly:edge` and `strip:palms`: drop both exceptions with the names.
`a_generator_parses_and_an_unknown_one_is_refused` (`island_features.rs`) and the origin test in `prop_assets/tests.rs` use `hedge` as a sample name: use `person:standing:brown`, which stays.

### Consolidation

- **Recipe:** existing `tree` (new species `row`, `agave`, `flower_stalk` for 0x3B08, `palm_path` for 0x04F7 and 0x3F2D), `hedge` (existing `line`; new kinds `diagonal`, `diagonal_tree`, `maze`) and `set_piece` (new kind `saguaro` for 0x3B04).
- **Boundary:** stunt-gen recipe.
- **Row contract:** `species` or `kind`, `leaf`, `lobes`, `seed`, and a direction for the diagonals only; the straight strips' boxes already sit on one side; no sizes or places; every value chosen by eye.
- **Far versions:** 0x03F3 0x03F6 0x0773 0x0777-0x0778 0x077B 0x077F-0x0780 0x0783-0x0784 0x0787-0x0788 0x078B-0x078C 0x078F 0x0798-0x07A0; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x0778 0x0780 0x0784 0x0788 0x078C 0x0798-0x0799 0x079B-0x079C.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x078E, 0x3B08, 0x3F2D; drawn with `mise run open-compare -- --ids 0x078E,0x3B08,0x3F2D`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `tree`, `hedge`, `Look::Canopy`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; each strip's crowns lie along the side its row names; the maze has at least one way through.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-scenery.toml`, `actors-tree.toml`, `actors.toml`, `nature.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 24 generator names; `lowpoly_tree.rs`, `plants.rs`, `hedge*`, `tile:path:diag` and `cactus:green` in `nature.rs`, and the `scenery_*.rs` arms these rows name; 1 line of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `towers`: towers, masts and tanks

`model-tier: medium`.
Blocked by: #3428; it waits for PR 3436 (edits `control_towers.rs`).

**Rows (15):** 0x0316-0x0318 0x03E3 0x0409 0x04C1 0x0664 0x0667-0x0668 0x0744 0x07B8 0x4039 0x4060 0x4092 0x4099.

**Today:** Wrong: 0x4039 is a water tower where the game has an open lookout tower with cross-braced legs and a pyramid roof (25 films).
0x4060's watch tower and the control towers read right.

- Lookout: four braced legs, a railed deck, a pyramid roof; keep the deck height films stand on.
- Control towers keep their night-lit cab and always-lit beacon: carry over what PR 3436 lands, as `Look::Emissive`.
- 0x4099 and 0x4092 draw 648 and 672 triangles today and may spend 200: a four-sided lattice of two bays; do not use `parts::truss::lattice_tower`, whose single X-braced bay is already 240 triangles; `solid::rod(.., 3)` draws a member in 8, so four legs and two X-braced bays are 160.
- These draw more triangles today than `stunt_gen::budget` allows, so a straight port fails the pack gate or loses pieces: 0x0409 0x4092 0x4099.
- These ids also have a `split` row in `data/open/packs/kenney.toml`, which needs the old mesh: 0x0668.
  Take them out of it (decision 2).

0x4044 and 0x407E draw from `picks` but still name `tower:water` and `tower:control`: drop their `generator`, and move 0x407E to `actors.toml`, where `group_of` then puts it.
Retire `tower:control` too, a tenth name.
In `picks_and_kenney_split_the_old_id_rows_by_generator` (`prop_assets/tests.rs`), both ids join the `bare` list, the `kenney` total falls by one (0x0668), and the `kenney` count without a generator rises by two (0x0409, 0x07B8).
`a_generator_parses_and_an_unknown_one_is_refused` (`island_features.rs`) uses `tower:water` as a sample name: use `person:standing:brown`.
`every_split_row_composes_its_generator_into_its_box` (`prop_assets/compose.rs`) asserts at least 35 split rows: lower that number to the rows left (this slice removes 1).
The last of `town-blocks`, `buildings` and `towers` to land deletes the test.

### Consolidation

- **Recipe:** existing `tower` (existing `water_tank`, new kinds `control`, `lookout`, `radio_mast`, `tower_crane`, `storage_tank`) and `pole` (existing `smokestack` for the chimneys).
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `features` (`beacon`, `annex`); no sizes or places; every value chosen by eye.
- **Far versions:** 0x0316-0x0317 0x0409 0x0668 0x07B8; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; no waiver today, so a near and far pair must match or gain one.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x4099, 0x4039, 0x04C1; drawn with `mise run open-compare -- --ids 0x4099,0x4039,0x04C1`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `solid::rod`, `parts::railing`, `parts::roof`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; every control tower has night-lit panes and one beacon (port the test at `control_towers.rs`).
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-scenery.toml`, `actors-tower.toml`, `actors.toml`, `buildings.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 9 generator names; `control_towers.rs`, `towers.rs` with `playground`, `tower_chimney`, `tower_water`, `scenery:tank:round`; 3 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `power-lines`: pylons, wires and street lamps

`model-tier: medium`.
Blocked by: #3351; it waits for PR 3396 (edits the pylon in `mod.rs`).

**Rows (30):** 0x0411-0x0414 0x058C-0x0591 0x05A7-0x05A9 0x05B3-0x05BC 0x0648-0x0649 0x0657-0x065A 0x065D.

**Today:** Wrong: the wires draw one high wire on one side and one low wire on the other, where the game's 0x0411 and 0x0413 have two heights on both sides; the pylons 0x05B3-0x05B8 lack the wires that cross them; 0x05B9-0x05BC draw a tapered lattice where it has a portal frame.
The transformers, lamps and crossbars read right.

- Choose one set of attachment heights and offsets by eye, share it as constants between `pylon`, `portal_pylon` and the spans, and check a mosaic of three tiles.
- The ten pylons draw 372 triangles today and may spend 200: do not use `parts::truss::lattice_tower`, whose single X-braced bay is already 240 triangles; `solid::rod(.., 3)` draws a member in 8, so four legs and two X-braced bays are 160.
- 0x065D stands in for 0x065C, a `barrier` `boxed_arm`: give it the same, which clears its waiver; if the sheet reads wrong, keep the waiver in `far-twins/barrier.toml`.
- Street lamps glow as the existing `street_lamp` kind does; 0x0657 and 0x0659 face opposite ways, so one takes `yaw = 2`.
- These draw more triangles today than `stunt_gen::budget` allows, so a straight port fails the pack gate or loses pieces: 0x05B3-0x05BC.

### Consolidation

- **Recipe:** existing `line` (existing `power_span`, new kinds `pylon`, `portal_pylon`, `transformer`), `pole` (existing `street_lamp`, new kind `crossbar`) and `barrier` (existing `boxed_arm` for 0x065D).
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `features`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x0412 0x0414 0x058E-0x0591 0x05A8-0x05A9 0x05B4-0x05B5 0x05B7-0x05B8 0x05BA-0x05BC 0x0648 0x0658 0x065A 0x065D; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x065D.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x058C, 0x05B6, 0x05B9; drawn with `mise run open-compare -- --ids 0x058C,0x05B6,0x05B9`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `solid::rod`, `parts::cable`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; wires on both long sides reach both box ends at the shared heights.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-pylon.toml`, `actors-scenery.toml`, `actors-wires.toml`, `actors.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 7 generator names; `pylon_lattice`, `transformer` and `wires` in `mod.rs`, `scenery:lamp:*`, `scenery:post*`; 5 lines of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; no catalogued film creates these ids, so add an `island-mosaic` pair and a film frame where the island shows one.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `landmarks`: landmarks and lighthouse

`model-tier: medium`.
Blocked by: nothing.

**Rows (8):** 0x02A7-0x02A8 0x035D 0x0410 0x400E 0x4045 0x404D-0x404E.

**Today:** 0x404D and 0x404E lack the open slit in their domes; the rest read about right.

- Domes are Gouraud with a cut slit and a dark inside.
- 0x400E: tiered hipped roofs with upturned eaves over an open gate; no lettering.
- 0x035D and 0x0410 are far stand-ins: keep them plain and in the colour of what they replace.

`control_towers.rs` and `scenery.rs` use `landmark::pyramid_frustum` and `landmark::frustum`: move those helpers to `geometry.rs` when `towers` has not landed yet.

### Consolidation

- **Recipe:** existing `landmark` (new kinds `pagoda_gate`, `observatory`, `dome_tower`, `bandstand`, `four_legs`, `hip_roof` for 0x0410) and `islet` (new kind `keepers_light` for 0x4045, a lighthouse with a low roofed base and no island).
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `features`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x02A8 0x035D 0x0410; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; waivers to delete where the pair now matches, else move to the family's far-twins file: 0x035D 0x0410.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x400E, 0x404D, 0x02A7; drawn with `mise run open-compare -- --ids 0x400E,0x404D,0x02A7`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `parts::roof`, `parts::tiers`, `Solid::revolve`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; domes are smooth and closed but for the slit.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors-scenery.toml`, `actors.toml`, `buildings.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 7 generator names; `landmark.rs`, `lighthouse` in `mod.rs`, `scenery:canopy:*`, `scenery:legs:four`; 1 line of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `animals`: animals and the fried egg

`model-tier: medium`.
Blocked by: nothing.

**Rows (10):** 0x010F 0x040B-0x040D 0x3B09 0x3B11-0x3B12 0x3B15-0x3B16 0x3B22.

**Today:** Kinds are guessable, but 0x3B15 and 0x3B16 are boxy and could be a pig or a hippo; the goats 0x040B-0x040D are bare white shapes.

- Bodies and limbs from `parts::limb` sections, Gouraud, with ears, horns, snout and tail as the kind's marks; Neil wants animals less blocky.
- Judge each kind from the `iso` view and name it in the PR before drawing it.
- The far goats 0x040C and 0x040D keep the near one's pose with fewer sections.
- `animal`'s `FLOOR` is 460 and the goats may spend 200: lower `FLOOR` to 200 and order each kind's pieces, horse and duck included, so body, legs and head fill the box within 200.

`tests/test_open_props.py` (`test_animal_rows_name_an_animal_generator`) already accepts a recipe row; delete it when no `animal:` generator is left.
`ANIMAL_KINDS` and `ANIMAL_COLOURS` are re-exported by `world/mod.rs`; remove the export too.
`person_and_animal_paint_is_pinned` (`open_model_person.rs`) loops over both: drop its animal half and re-pin the hash for the people.

### Consolidation

- **Recipe:** existing `animal` (existing `horse`, new kinds `cow`, `goat`, `pig`) and `egg` (new kind `fried`).
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `coat`; no sizes or places; every value chosen by eye.
- **Far versions:** 0x040C-0x040D; bound to the near row's kind, params and `seed` (written out, since it defaults to the row's own id), except where the waiver names a real difference; no waiver today, so a near and far pair must match or gain one.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x3B22, 0x3B15, 0x040B; drawn with `mise run open-compare -- --ids 0x3B22,0x3B15,0x040B`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `parts::limb`, `animal`'s horse. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; four legs reach the ground; near and far goats share a coat.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors.toml`, `structures.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 7 generator names; `animal.rs` (`ANIMAL_KINDS`, `ANIMAL_COLOURS`) with `playground`, `fried_egg`; no `square-meshes.toml` line; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `clouds`: cloud props

`model-tier: light`.
Blocked by: nothing.

**Rows (5):** 0x3F0F-0x3F13.

**Today:** All five are stepped blocks; the game's are rounded banks.

- Overlapping Gouraud balls on a flat underside, pale with a slightly darker base.
- The boxes are flat cards, about 3,000 m wide and 150 m deep, and 0x3F13 has almost no depth: squash the balls in depth.
- They may spend 4,761 to 5,092 triangles (0x3F13 560); spend far less, at most 560 each.
- They stay `pass_through = true`, and planes and cameras can fly through them: draw no inside faces.

### Consolidation

- **Recipe:** new `cloud`; kinds `bank`, `layer` (0x3F13).
- **Boundary:** stunt-gen recipe.
- **Row contract:** `kind`, `lobes`, `seed`; no sizes or places; every value chosen by eye.
- **Far versions:** none of these ids is a far stand-in in `data/open/far-shapes.csv`.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet; the odd `yaw` values of the old rows do not carry over.
- **Sample ids:** 0x3F10, 0x3F12, 0x3F13; drawn with `mise run open-compare -- --ids 0x3F10,0x3F12,0x3F13`; blind-graded by a cheaper grader first; the PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** `solid::ball`. **Parts added:** none; added by this PR where one is named.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row; smooth, closed lobes; the five differ by seed.
- **Binding:** no pack-order change; `generator` and `yaw` dropped from the rows in `actors.toml`; per-pack counts from `print_default_order_pack_counts` in the PR body.
- **Legacy retired:** 1 generator names; `cloud:bank` in `nature.rs`; 1 line of `square-meshes.toml`; the § 10 checklist run.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds Haiku at `xhigh`, or dsh.
- **Evidence:** prop sheet and `open-model-stills` as PNGs in the thread; game-vs-ours film frames.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.

## Slice `shell`: take down the empty module

`model-tier: medium`.
Blocked by: every slice above, and #3387.

No prop draws differently, so the PR says `Blind grades: none — no prop draws differently` and needs no sample.

1. Check that `WEAPON_IDS` (`crates/stunt-cli/src/cad_export/mod.rs`) holds 0x03DF, 0x03E0, 0x3F22 and the 28 `ship:` ids (0x032F-0x033B, 0x033D-0x034B).
   Then delete `WEAPON_GENERATORS`, `is_weapon_generator`, the half of `refuse_weapons` that reads the props rows and the test `only_the_gun_and_ship_families_are_weapon_generators`, and list those ids in a refusal test.
2. Delete `scenery_ship.rs` and every other generator file and helper left without a user.
   What stays: `wireframe`, `letters.rs` (names only), the `person:` arm with its crease normals, the plane shapes, and what `open_model_person.rs` imports (`cuboid`, `hexahedron` and the helpers under them).
3. Reduce `GENERATORS` to what stays.
   Keep `no_new_generator_relies_on_the_tie` and `square-meshes.toml`: its `letter:` and `person:` names remain.
4. `kenney.toml` then has no `split` row, so remove what only served one:
   - `split` and `lots` in `prop_assets/rows.rs` and `mod.rs`, and the lot code in `compose.rs`;
   - `building_masses` and `open_model_masses.rs` in `stunt-core`, with the export in `world/mod.rs`, and `every_split_row_composes_its_generator_into_its_box` in `compose.rs` if it is still there;
   - `a_split_row_reads_the_generator_mesh_in_any_order` and the `row.split` branch in `prop_assets/tests.rs`;
   - the split cases in `python/scripts/open_model_audit.py`, `tests/test_open_model_audit.py` and `tests/test_prop_sheet.py`;
   - the comments in `kenney.toml` and `picks.toml`.
5. Search for `open_model_gen` and `generator` in the pages and tools that describe the old path, and rewrite what is no longer true.
   Known: `data/open/props/README.md`, `data/open/rules/far-twins/README.md`, `data/open/prop_assets.toml`, `docs/open-models/README.md`, `docs/open-models/orientation.md`, `docs/howto/write-a-stunt-gen-recipe.md` (§ 1, § 7, § 10), `docs/howto/blind-grade-open-models.md`, `docs/agents/triage-labels.md`, `.claude/agents/reviewer.md`, `crates/stunt-gen/README.md`, `AGENTS.md`, `GLOSSARY.md`, `Cargo.toml` (a comment), `research/formats/auxiliary/set.md`, and `ROAD_GROUND`, `WATER_GROUND`, `ACTOR_SPLIT_KINDS` and `group_of` in `python/stunt_reel/open_props.py`.
   ADRs 0069 and 0072 are Neil's to change: suggest the wording on the issue.
6. These read the module by path and must keep working: `python/scripts/pr_sections.py`, `GENERATOR_ONLY` in `python/scripts/open_model_audit.py`, `python/scripts/letter_glbs.py` and `tests/test_open_props.py`.
7. Tell #3348, which moves the open-model modules to their own crate: there is less to move.

**Proof:** the mesh-hash comparison of plan.md's slice 1 changes for no prop in the default order.

### Consolidation

- **Recipe:** none; it draws nothing.
- **Boundary:** deletion only.
- **Row contract:** none; no row changes.
- **Far versions:** none; no row changes.
- **Orientation:** none; no mesh changes.
- **Sample ids:** none; no prop draws differently.
- **Parts reused:** none. **Parts added:** none.
- **Tests:** the pack gates and `prop_assets` tests, with sample meshes taken from names that stay.
- **Binding:** none.
- **Legacy retired:** everything in `open_model_gen/` but what step 2 keeps, with the § 10 checklist run.
- **Grade:** none, as no prop draws differently.
- **Evidence:** the mesh-hash comparison.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`; the wasm heap and zip should fall.
