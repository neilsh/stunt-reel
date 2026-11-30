# Journal

## 2026-11-30: the seven-film error readout after the 2026-11-29 baseline

**Question**: which kinds of render error, and on how many of each film's 12 frames, moved between the 2026-11-29 baseline (`17b1d60c`) and `main` at `d1e73e5d`, after the commits merged between them (`git log 17b1d60c..d1e73e5d -- crates/` lists 20 commits, among them #1355, #1378, #1379, #1381, #1398, #1401, #1402, #1406, #1418, #1421, #1422 and #1424).

**Method**:

1. Render: `mise run parity -- --software-only` at `d1e73e5d` on the canonical WSL lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)`, [`render-on-lavapipe.md` § 5](../../../docs/howto/render-on-lavapipe.md#5-render-the-canonical-lavapipe-under-wsl)); the lavapipe pins were caught up separately in #1428.
2. `mise run parity-bench -- errors-make --film <film>` for the seven films (12 sheets each, seed 1); each `run.json` records `revision` `d1e73e5d`, `pairing` `render_tick` and `categories_digest` `a2414c54`.
3. Two Haiku passes per film, `errors-disputes`, one Sonnet tie-break per film on its disputed and routed sheets, then `errors-score --film <film> --against research/parity/readouts/<film>.json`.

**Result**:

- The sheet ticks and `categories_digest` equal the baseline's on all seven films, and `render_digest` over those ticks differs from the baseline's on all seven.
- `errors-score` printed `changes since research/parity/readouts/<film>.json: none` on all seven films.
  The moves below `min_change` (4), baseline to now:

  | Film | Disputed | Routed | Moves below `min_change` |
  |---|---|---|---|
  | CTRY | 7 (was 6) | 0 (was 0) | `ground-shade-edges` 4 to 3, `background-misregistration` 1 to 4 |
  | INTRO | 4 (was 3) | 2 (was 2) | `background-misregistration` 2 to 3 |
  | LAND | 5 (was 1) | 0 (was 0) | `scenery-missing` 0 to 1 |
  | BALLOON | 1 (was 2) | 9 (was 8) | none |
  | TRAINTNL | 5 (was 3) | 0 (was 0) | `background-misregistration` 4 to 5, `object-misaligned` 1 to 2 |
  | BOMB | 3 (was 2) | 1 (was 2) | `background-misregistration` 3 to 0 |
  | LOCATION | 6 (was 2) | 0 (was 1) | `ground-shade-edges` 0 to 2, `background-misregistration` 1 to 0, `shadow-shape-wrong` 1 to 0, `object-misaligned` 1 to 0 |

- The largest moves are CTRY `background-misregistration` 1 to 4 and BOMB's 3 to 0, each of 3 frames, one short of `min_change`.
- The readouts' `other` notes, 15 on 15 frames:
  - shading on the flown aircraft: BOMB 6 frames (958, 1277, 1585 and 3158 as a palette-index difference with shape and placement matching, 1904 and 2850 as "shading/texture differs slightly") and LOCATION 2 (134 fuselage shading, 1233 helicopter body shading dithered differently);
  - trees: INTRO 2069 (stipple) and LOCATION 1772 (blob shapes);
  - one frame each: CTRY 980 (the pink arch's right flank drawn dark maroon), INTRO 3125 (propeller blades at a different spin angle), BALLOON 122 (dome outline about a pixel off) and 221 (sun disc slightly offset), LOCATION 2322 (a stray black speck on land).
- The 2026-11-29 readout's `other` named aircraft shading on LAND 11 frames, INTRO 5, BOMB 5 and LOCATION 1; the new readout names none on LAND or INTRO at the same ticks.
  The render changed between the two readouts (every film's `render_digest` moved), so these two readouts do not separate grader variation from a render change.
  Whether it, or the tree note, earns a category is [#1430](https://github.com/neilsh/stunt-reel/issues/1430).

**Verdict**: control; no category moved by `min_change` on any film, so the readout attributes no error change to any of the 20 `crates/` commits.
The readouts replace `research/parity/readouts/*.json` and `baseline.toml` as the baseline from 2026-11-30.

**Lives in**: [`batch-vault-films.md` § 7](../../../research/parity/batch-vault-films.md#7-the-patch-3-references-on-todays-renderer).
