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

`final31-blind-grades.csv` (seed from `final31-blind-key.csv`, fresh Opus `sheet-grader`, 2026-12-22) is the last blind round of PR C, on the designs after Neil's sheet comments: 27 `ok`.
`final28` to `final30` (27 `ok` each) graded earlier designs.
The grader varies between rounds: rows it passed in one round it has graded `too-close` or `wrong-look` in the next with the same design (the journal lists them).
The three earlier PR C rounds are not saved: round 1 had four `too-close` rows (the saucers), round 2 three `wrong-look` rows and one `too-close`, round 3 three `too-close`; each was fixed by changing the saucer's airframe (twelve sides, blade fins, an antenna, a pilot on a collar, rim lights), not its colours.
`final27-blind-grades.csv` is PR B's last round (41 `ok`).
