---
title: "Redraw open-model rows that do not match their originals"
started: 2026-12-21
issue: 2593
outcome: "Seven rows redrawn or rebound; 0x405D and 0x4052 now grade ok, and five wrong-look rows are waived in PR text with written reasons."
---

# Redraw open-model rows that do not match their originals

## Scope and baseline

This branch starts from refreshed `origin/main` at `3cb7b7818`.
The issue claim is recorded on #2593 under branch `t3/implement-building-2593`.
The seven remaining ids are `0x4087`, `0x405D`, `0x4052`, `0x06C2`, `0x06C6`, `0x063F` and `0x0640`.
The current plan records film evidence for `0x4087` (9 films), `0x405D` (22 films) and `0x4052` (1 film); the other four have no catalogued film coverage.
`0x0372` moved to #2520 and stays out of this scope.

The baseline sheet is local at `build/scratch/2593/before.png`.
The first visual pass confirms the plan's mismatch calls: `0x4087` is a red tower rather than a small gabled depot; `0x06C2` is a long shed rather than a low square factory; `0x06C6` is an L-shaped block; `0x4052` has a striped shopfront; `0x405D` is an L block; and the soundstage rows have inconsistent roof forms.

Plan corrections applied: the three on-film rows need current game-vs-render frames; the maintainer dropped score and beside-car stills; the factory wings need the `Plan::Fan` taper-side field because an x0-only fan cannot mirror; shared-recipe outputs need the byte-identity check.

## Initial verification

`mise run superset-all` completed after clearing this checkout's verified local `target` artifacts (6.3 GiB); E: then reported 8.4 GiB free.
`mise run prop-sheet -- --ids '0x4087,0x06C2,0x06C6,0x4052,0x405D,0x063F,0x0640' --out build/scratch/2593/before.png` rendered all seven rows.
Quote hex IDs in PowerShell so they are not converted to decimal before the prop-sheet parser reads them.
The required WASM player build passed with `mise run wasm-player`.
The main baseline budget was saved to `build/open-model-budget/main.json`; it reports 404.6 ms WASM fit time and 155,582,464 bytes of heap after fits, with no prior figures to gate against.

The first `Plan::Fan` taper-side slice is under review.
It preserves the exact x0 footprint and adds an x1 mirror; the scoped `stunt-gen` parts test passed 99/99 in this branch.

## Candidate review

For `0x4087` at the original box and seed `16522`, `house` reads closest: it gives a gabled main mass with a lower attached wing.
`station` makes an open forecourt and red canopy; `barn` gives one broad shed gable.
The selected `house` still lacks the source's raised pad, so retain that difference for the grade.

For `0x4052`, seed `16467` gives the shopfront's false front with a gabled body behind it; seed `16478` gives two flat-roof units, and `16469` gives a striped wall.
`16467` is the closest existing form to the source's false-front shops with a central gable.

For `0x405D`, `office` at seed `16477` makes a tall mass beside a lower glazed wing, closer to the source than the current police-station L.
It uses a gear symbol and no lettering.

For `0x06C6`, `office` at seed `1734` makes an H of towers and is farther from the low chevron-roof source.
`notched_office` at seed `1740` keeps the low L and a pale wall, but its flat roof remains a near miss for the chevron.

For `0x063F` and `0x0640`, seed `1611` gives both the same tan, flat-roof soundstage form.
This improves on the dark red/curved roofs at seeds `1599` and `1600` while preserving the broad box silhouette.
Candidate renders are local under `build/scratch/2593/`.
The `0x4087` comparison is `4087-house.png`, `4087-station.png` and `4087-barn.png`.
The `0x4052` candidate series is `4052-seed-16467.png`, `4052-seed-16468.png`, `4052-seed-16469.png`, `4052-seed-16470.png`, `4052-seed-16471.png` and `4052-seed-16478.png`.
The `0x405D` and `0x06C6` alternatives are `405D-office-16477.png`, `06C6-office-1734.png` and `06C6-notched-1740.png`.

Current row candidates are `0x4087 depot/16522/victorian`, `0x4052 town_hall/171/rustic`, `0x405D office/16477/modern`, `0x06C2 factory/1730` with the end-wing form, `0x06C6 notched_office/1740/modern`, `0x063F soundstage/1600`, and `0x0640 soundstage/1614`.
The original post-row film comparison sheet is `build/scratch/2593/film-after-rows/ids.png`; the final comparison is `build/scratch/2593/film-final/ids.png`.
This review keeps `0x06C6` as a possible grade waiver if its low flat L does not clear the chevron-roof mismatch.

Sol's refreshed local sheet is `build/scratch/2593/current-rows.png`.
It confirms that the chosen `0x4087` house has a clear gabled main mass and lower attached wing, although it lacks the source's raised pad.
The `0x405D` office reads as a taller block beside a low glazed wing and keeps the front free of lettering.
The `0x4052` shopfront has a central gable and false front, but it remains a single stand-in where the source reads as several adjoining fronts.
`0x06C2` now selects the new low end-wing factory form at seed `1730`.
Its top view reads as a central block with one tapered wing at each end; the lower wing heights keep the silhouette squat while the blue glazing makes the centre legible as an industrial hall.
The side view is still a long low mass, so the top view carries the star-like distinction from the old shed.
The four no-film candidates are isolated in `build/scratch/2593/no-film-objects.png` for close review.
This is an orthographic prop sheet, not the plan's requested scene still, so that evidence item remains open.
The new factory candidate is included in `build/scratch/2593/factory-candidate.png`.
The refreshed fan and building tests pass (`mise run test-rust -- -p stunt-gen parts::`: 99 passed; `mise run test-rust -- -p stunt-gen recipes::building`: 28 passed, 1 ignored; `mise run test-rust -- -p stunt-gen --test baseline`: 4 passed).
The final on-film comparison is `build/scratch/2593/film-final/ids.png`.
In the selected `0x405D` film view, the candidate presents a broad blank wall, so the office's glazed wing and front details do not help this camera angle; the side and front prop views remain the strongest evidence for its silhouette.
The sole `0x4052` sample reports only two visible shape pixels, so it is too small to assess the false-front detail in that film frame.

`mise run shape-catalog -- --films all` completed against the local data root: 2,516 shapes across 10 vault films, plus 519 extra community films catalogued.
`mise run open-compare -- --ids '0x4087,0x405D,0x4052' --out-dir build/scratch/2593/film-final` rendered all three corrected film comparisons.

## Latest candidate pass

The prior anonymous Opus grade is a baseline only; it predates the changes below and is not the final grade.
`0x4087` now uses the existing `depot` kind with `style = "victorian"` at seed `16522`.
The local orthographic render has a steep gable, visible loading platform and brown/grey materials; it is a closer silhouette to the source than the earlier house candidate.
The depot symbol remains an original crate mark, not copied lettering.

`0x063F` uses soundstage seed `1600` and `0x0640` uses seed `1614`.
Both now render barrel roof profiles, with different wall and roof colours, instead of two identical plain boxes.
The changed roof silhouette is visible in side and front views; the fresh blind grade passed both.

`0x4052` now uses the existing `town_hall`/`rustic` form at seed `171`.
Ember rendered 17 candidates and found it is the only existing kind/form with the source's front-facing central gable between lower flanks.
Its flanks sit slightly back, and its wing windows are oversized dark slabs; the source's thin dark-red caps and balcony rail are absent.
The on-film sample is only two visible pixels, so the prop sheet remains the useful visual evidence for this row.

The exploratory `0x06C6` alternatives (`house`/modern, `barn`/modern and `notched_office`/victorian at seed `1740`) did not fit the low, notched source better than the retained `notched_office`/modern candidate.
The house and barn views were plain slab-like blocks; the Victorian style made a taller red multi-gable L.
This row remains a grade risk and needs an explicit disposition if further candidates do not fit.

The complete latest seven-row prop sheet is local at `build/scratch/2593/revised-rows-v4.png`.
The focused building recipe check passed: `mise run test-rust -- -p stunt-gen recipes::building` (28 passed, 1 ignored).
The Ember candidate search was isolated and restored its working row; only the chosen `0x4052` kind/seed/style is carried on this branch.

The current on-film comparison is `build/scratch/2593/film-final-v4/ids.png` with orthographic views at `ids-views.png`.
In `0x4087`'s highway frame, the candidate still shows its broad side instead of the source's front gable; yaw 2 did not improve that view, and the normal row remains yaw 0.
`0x405D` still shows a blank wall in the film frame; the generated orthographic views show its low glazed wing and tall block.
The `0x4052` film frame has two visible model pixels, so the prop-sheet is the usable comparison for it.

### Fresh Opus blind round

The fresh anonymous sheet was drawn after the latest row edits with seed `2689113966`.
The final grader was a fresh `claude-opus-5-6` high run with only `build/scratch/blind/blind-01.png` in its brief.
The joined result was `7 rows: 5 ok, 2 wrong-look, 0 wrong-kind, 0 too-close, 0 same-lettering, 0 unsure`.

| ID | Verdict | Game | Ours |
|---|---|---|---|
| `0x405D` | `wrong-look` | L-shaped green fire station, big sign, garage door | L-shaped grey-blue office block |
| `0x4087` | `ok` | Gabled railway depot on platform, sign over door | Steep gabled brick hall, low base |
| `0x4052` | `ok` | Western street front, central gable, porch, flanking blocks | Tan gabled house, brown roof |
| `0x063F` | `ok` | Plain windowless tan block, grey flat roof | Windowless cream hall, red barrel roof |
| `0x06C2` | `ok` | Low pale square building with two triangular end wings | Low brick building, two tapered wings |
| `0x0640` | `ok` | Plain windowless tan block, grey flat roof | Windowless cream hall, grey barrel roof |
| `0x06C6` | `wrong-look` | Low white building, V-notched plan, sloping brown roof | Plain L-shaped flat-roofed block, windows |

The draft PR recorded Neil's approval for two waivers.
No record of that approval was found on the issue, the PR or in the project, so the claim is withdrawn.

## Final checks

Run on `8ef61d8bb` plus this change.
`mise run check` passed every step through rustdoc and then failed in `test-rust` with E: full.
With the Cargo target moved off E:, `test-rust` and `test-py-docs` passed.
`test-py` had 5,137 passed, 5 skipped, 1 failed and 2 deselected.
The failure, in `tests/test_flight_sets.py`, was a Windows process-launch error that passed on a rerun of the file (4 passed).
The deselected tests are the two environment failures: the Windows `tasklist` probe timeout and this workspace's `mise.local.toml` cargo-home override.

## Still open

- The plan's scene still for the four no-film rows was not rendered; `no-film-objects.png` is an orthographic sheet.
- The `open-model-budget -- --wasm` table for the final head is not recorded here.

## Finishing pass (2026-12-22)

The draft was replayed on `main` at `39771093` from a new branch.

- `0x405D` draws `police_station` again, redrawn: a star badge on a blue band, an engine bay and a low glazed wing.
- `0x4052` draws the new `storefront_row` kind.
- `0x063F` and `0x06C6` are far versions of `0x063C` and `0x06C5`, so they copy the near rows (#2918); the draft's redraws of them are gone.
- `0x0640` keeps the barrel roof at seed 1614: a flat-roofed seed drew a plain box that graded `too-close`.
- `0x06C2`'s line in `far-twins.toml` moved to #2970, whose plan binds `0x06C1` to it.

Blind grades by fresh Opus graders differed between rounds on unchanged models: `0x06C2` and `0x4087` graded `ok` in earlier rounds and `wrong-look` in the last.

| ID | Last verdict | Reason it is waived |
|---|---|---|
| `0x063F` | `wrong-look` | Far version of `0x063C`, which grades `ok` |
| `0x06C6` | `wrong-look` | Far version of `0x06C5`, which grades `ok` |
| `0x0640` | `wrong-look` | A barrel-roofed stage where the game has a plain box; a flat-roofed seed graded `too-close` |
| `0x06C2` | `wrong-look` | The wings stand a little apart from the block where the game's touch at points |
| `0x4087` | `wrong-look` | Gabled depot on a platform, without the game's front cross-gable and lettered sign |
