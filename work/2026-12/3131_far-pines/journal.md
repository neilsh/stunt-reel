# Journal

## 2026-12-23: far pines draw as pines

- **Question**: do `tree` rows for the ten far pine cards remove the flat boards at the game's own scenery distance?
- **Method**: on this branch and with `data/open` from `origin/main` at `04ef2720`, `stuntreel --headless INTRO.FLM --at-ticks 783,3235 --software-only --force-open-models`, plain (Mode 13h) and with `--look modern --scenery-detail 1`, with the capture's `INTRO.ALL` beside the film and the FreeFlight `SIDATA`.
  The capture holds neither tick 781 nor 3239, which the issue names, so the nearest captured ticks were drawn.
  Placed triangles are the `placed` column of `data/open/far-shapes.csv` times each row's triangles.
- **Result**: the boards of `main` are pines on this branch in both looks: [tick 783](images/intro-783-far-pines.png), [tick 3235](images/intro-3235-far-pines.png).
  Each pair places 7,458 of each card across the five species.
  Boards were 12 triangles each, 178,992 in all; the new rows are 298,320.
  The plan's crown-only row had one tier and 10 triangles (223,740 in all); its blind grade was `too-close` on all five, a plain cone beside the game's plain triangle.
  With `lobes = 2` (20 triangles) the final grade is `ok` on all.
- **Verdict**: adopted with two tiers; the one-tier crown was set aside for likeness, at a cost of 74,580 placed triangles.
- **Lives in**: `data/open/props/README.md`.
