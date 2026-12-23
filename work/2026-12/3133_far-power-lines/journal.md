# Journal

## 2026-12-23: far power lines draw as poles and wires

- **Question**: can the `line` recipe replace the four green walls the far power lines drew as?
- **Method**: `stuntreel --headless --look modern --scenery-detail 1 --no-grade --no-vignette` three times per tick: the game's shapes, then `--force-open-models` with `data/open` from `origin/main` at `acdf4c9` (its own binary), then this branch at `588e189` less its last commit.
  `acdf4c9` is older than the branch base `084cb9a`, so those panels also differ by the rows of #3140.
  Each film used its capture's `.ALL` and the FreeFlight `SIDATA`.
- **Result**: the walls on `main`'s horizon are poles and wires here: [LAND 565](images/land-565.png), [CTRY 0](images/ctry-0.png).
  `open-model-score --vault-only` totals: recall 99.0% (49840/50353), actor_in_rock 3, missed_solid 4, as before #3132.
- **Verdict**: adopted; Neil gave the go on the three sample rows on 2026-12-23 at 07:34 UTC in the project thread.
- **Lives in**: `data/open/props/README.md`.
