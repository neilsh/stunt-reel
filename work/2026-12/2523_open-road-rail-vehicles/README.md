---
title: "Open models: 68 road and rail vehicles draw the wrong vehicle or look"
started: 2026-12-21
issue: 2523
outcome: "The 68 ids draw stunt-gen `vehicle` rows: 41 road rows in PR #2893, 27 rail and special rows in PR C."
---

# Open models: 68 road and rail vehicles draw the wrong vehicle or look

## Hand-off

PR #2893 holds the 41 road rows (PR B, merged); PR C holds the other 27 ids (rail cars and locomotives, dragsters, formula cars, the chopper, the cart, the cage wagon, the saucers), so #2523 closes with PR C.
The history and Neil's directions are in [journal.md](journal.md).

`final27-blind-grades.csv` (seed 2068078705, fresh Opus `sheet-grader`, 2026-12-22) is the last blind round over all 41 rows, drawn at PR #2893's final designs after Neil's 2026-12-22 directions (`0x3E36` a rigid flatbed, `0x3E47` a red cross, the two police rows black and white, `0x4143` a police wagon, `0x413F` a wider black band and a white door, no floating race stripes on `0x4158`): 41 `ok`, nothing to waive.
`final26` (41 `ok`) graded the designs before the police wagon and the van's wider band; `final25` (38 `ok`, 3 `wrong-look`) graded the designs before Neil's directions.
The earlier `final21`-`final26` rounds predate the designs it grades.

A follow-up to PR #2893 adds `0x4142`, the police sedan the plan left on a Kenney model, on Neil's ask (2026-12-22): kind `sedan`, white with black trim and a light bar; its Kenney row stays as the fallback for pack orders without `stunt-gen`.
Neil then asked, with a photo of a black-and-white patrol car in the project thread, for that colour scheme: the police sedan has a black nose and tail, white doors and roof, and a blue, white and red light bar.
For the `0x4143` police wagon he then gave a drawing of a police van: white above the belt line and on the front door, black below it on the nose and from behind that door to the tail, with one long rear window pane and a star badge (drawn without lettering).
This replaces `0x4143`'s black lower doors, so `final27` graded an earlier wagon.
`final30-blind-grades.csv` (seed 1263856674, fresh Opus `sheet-grader`) grades both police cars `ok`; `final28` and `final29` graded earlier paint.
It also graded `0x4158`, which this follow-up does not change, `wrong-look` for having no number 55, which the plan's no-lettering rule leaves off.

PR C's rounds, on the 27 rail and special ids:

`final34-blind-grades.csv` (seed from `final34-blind-key.csv`, fresh Opus `sheet-grader`, 2026-12-22) is the last blind round of PR C, on the designs after Neil's sheet comments: 27 `ok`.
One change came after its draw: the level faces of the motorcycle's jeans and the wagon's navy flags take slate, so they do not draw as water.
`final31` to `final33` (27 `ok` each) graded earlier designs.
The grader varies between rounds: rows it passed in one round it has graded `too-close` or `wrong-look` in the next with the same design (the journal lists them).
The three earlier PR C rounds are not saved: round 1 had four `too-close` rows (the saucers), round 2 three `wrong-look` rows and one `too-close`, round 3 three `too-close`; each was fixed by changing the saucer's airframe (twelve sides, blade fins, an antenna, a pilot on a collar, rim lights), not its colours.
