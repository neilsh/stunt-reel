# Journal

## 2026-12-23: the skipped ids that drew as boxes take rows

- **Question**: do rows from existing kinds and generators remove the boxes of the 40 skipped ids, and do the farm's goats draw as goats?
- **Method**: `stuntreel --headless --look modern --scenery-detail 1 --no-grade --no-vignette` three times per tick: the game's shapes, then `--force-open-models` with `data/open` from `origin/main` at `acdf4c9` (its own binary), then this branch.
  LOCATION used its capture's `.ALL`, INTRUD2 its own, COWSRVNG `SUPERSET.ALL`; all used the FreeFlight `SIDATA`.
- **Result**: the goats were green boards on `main` and are goats here: [LOCATION 1905](images/location-1905-goats.png), [COWSRVNG 1125](images/cowsrvng-1125-goat.png).
  The far tower cards draw towers ([LOCATION 3585](images/location-3585-towers.png)).
  [LOCATION 2585](images/location-2585-hedges.png) and [INTRUD2 960](images/intrud2-960-pier.png) differ little.
  `open-model-score --vault-only` totals match `main`: recall 99.0% (49840/50353), actor_in_rock 3, missed_solid 4.
  The game draws the far goats 0x040C and 0x040D as cards that turn to the camera, so ours, which keep a fixed heading, can face the other way at detail 1.
- **Verdict**: adopted.
- **Lives in**: `data/open/props/README.md`.
