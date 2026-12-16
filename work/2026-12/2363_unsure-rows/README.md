---
title: "Grade the 113 rows the sheet audit could not read"
started: 2026-12-16
issue: 2363
outcome: "12 non-plate rows graded (4 ok, 2 wrong-look, 6 wrong-kind); 101 plates: audit unsure, the 2026-12-11 plan recorded wrong-look from a three-plate tile-300 probe plus the tris-0 class rule, and they draw plate:outline since #2352; no prop row changed"
---

# Grade the 113 rows the sheet audit could not read

[`grades.csv`](grades.csv) holds one row for each of the 113 ids the #2272 audit marked `unsure`.
The 12 non-plate rows were graded again at base `8aceedab` by the method below.
The 101 plates keep the audit's `unsure` text and the 2026-12-11 plan's `wrong-look` verdict, recorded from a tile-300 probe of three of them and the tris-0 class rule for the other 98, with their fix under #2352, as the next section explains.

## Method

- `mise run superset-all` built `target/linked/superset/SUPERSET.ALL` (2,669 chunks).
- `mise run prop-sheet -- --no-build --ids '<12 ids>' --tile 300` drew ours beside the game shape in top, side and front views.
- A zoomed `--tile 300` sheet of 0x0725, 0x05BA and 0x03F2 settled those three rows.
- `mise run open-compare -- --ids '0x0101,0x0725,0x038D,0x4033' --no-build` drew the catalogued peak film frame for the four rows with films.
- In PowerShell the id list must be quoted, or `0x0101` reaches the script as decimal 257.
- The sheets and film frames are game-derived pictures, so they stay out of the repository.
- They were rendered under `build/scratch/` in the grading worktree and are not committed.

Verdicts follow the #2272 rubric.
0x0105 to 0x0107 are `ok` on Neil's decision: neither side draws anything, and `shapes.csv` gives them no extent.
0x05BA is `ok` by the audit's own precedent: `pylon:lattice` beside a thin lattice pylon was graded `ok` for 0x05B4, 0x05B5, 0x05B7 and 0x05B8, and the zoomed sheet shows an X-braced pylon frame with crossbars.
0x03F2 is `wrong-kind` by the same precedent: a long flat beam drawn as two thin wires was `wrong-kind` for 0x0293 and 0x0294 (#2353), and the zoomed sheet shows a flat olive strip.

Two rows grade what changed since the audit.
0x0101 has no generator or pack row in `data/open/props/actors.toml`, so it draws the wireframe floor, not the audit's green box.
0x0725 resolves to `sand3d/glb/0725.glb` under the default pack order, shadowing its `lot:house:2` and Kenney rows, so it grades as a slab, not as a lot with houses.

No oblique view was added.
0x0382 and 0x03F2 are readable at `--tile 300`, 0x0382 as a stepped structure and 0x03F2 as a flat strip, so the lean-pass condition for `View::Oblique` does not arise.

No prop row changed, so no blind grade was needed.
A generator swap would need a fresh Opus `sheet-grader` pass, and this session has no Opus grader.
Each wrong row instead names its owning issue in `grades.csv`: #2520 for 0x0725, #2359 for 0x038D and 0x023A, #2348 for 0x4033, and #2353 for 0x03F2.
0x0101, 0x0382 and 0x0458 name #2689, filed for them because their audit family issues (#2325 for gable buildings and #2303 and #2304 for flat tiles) are closed.

## The 101 plates

The plates are PRODTOOL collision windows.
`shapes.csv` gives tris 0 for each of the 101 ids, checked by script at grading time.
The #2272 audit left all 101 `unsure`; the 2026-12-11 plan's tile-300 probe sheet (`mise run prop-sheet -- --no-build --ids 0x3A02,0x3A34,0x3A36,0x3A28,0x0101,0x0458 --tile 300`) showed three of the 101 (0x3A02, 0x3A28 and 0x3A36) as white wire outlines against our solid plate, and the plan recorded all 101 `wrong-look` as one class (`tris` 0, the same PRODTOOL collision window).
Those 101 rows in `grades.csv` keep the audit's generator, game-shape and ours text, with grader `plan-probe-2026-12-11` and source `plan comment 2026-12-11`.
The three probed rows have checked `tile300-probe`; the other 98, which the probe did not show, have checked `class-rule-tris0`.
#2352 (closed) changed the generator to `plate:outline`.
Every row of `data/open/props/actors-plate.toml` now reads `generator = "plate:outline"`.
The plate rows were not re-graded by eye in this PR.

## Counts

| rows | ok | wrong-look | wrong-kind |
|---|---:|---:|---:|
| 12 others | 4 | 2 | 6 |
| 101 plates (wrong-look by the 2026-12-11 plan: 3 probed, 98 by tris-0 class rule) | 0 | 101 | 0 |
