# Journal

## 2026-12-01: new sheets against old on one render, and a CTRY calibration

`[Bounded Observation]`, 2026-12-01, `main` at `d29895c` (`crates/` at `1a6bf93`) plus this branch's `bench/` changes, lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)`), cloud session.

**Method.**
1. `mise run parity -- --software-only`, then `errors-make --film <f>` for the seven films (seed 1, 12 sheets each, 20 categories, pairing `render_tick`) twice: once with this branch's sheets and brief, once with `main`'s (the branch's changes stashed, `--out …/errors-old`), so both read the same render and ticks.
2. Two Haiku passes on each set, 28 passes in all; no tie-break, since the measure is how often the two passes disagree.
3. [`flips.py`](flips.py) counts, per category, the sheets whose two passes fall on opposite sides of grade 2, and the `other` notes that name shading, palette or colour; [`flips.txt`](flips.txt) holds its output, with the 2026-11-27 regrade of `6d511d1` (old sheets, an older render) for reference.
4. The CTRY calibration: `errors-make --film ctry --calibrate` with the recapture from the 1163 pairing check (index-identical to the reference on all 121 pages), 48 sheets, two Haiku passes, a Sonnet tie-break on the 12 disputed sheets, `errors-score`.

The new sheets were graded before a fix to the shade-only luma test (it took the luma of the per-channel absolute difference, not the absolute luma difference); the fix moves 0 to 2 pixels per frame between real and shade-only on the CTRY and INTRO frames compared, so the graded pictures differ from the committed code's by those pixels. The calibration sheets predate the fix too.

**Results.**

| sheets | flips across grade 2 | `background-misregistration` flips | `other` notes | naming shading, palette or colour |
|---|---|---|---|---|
| old, this render | 34 | 24 | 63 | 52 |
| new, this render | 19 | 10 | 12 | 4 |

- `background-misregistration` grades of 2 or more fell from 50 to 20 over both passes, and `ground-shade-edges` from 10 to 4; `object-misaligned` flips rose from 2 to 4 and `aircraft-shape-broken` gained one sheet graded 2 by one pass.
- The CTRY calibration printed `calibration PASS`: controls clean 12/12, `actors_removed` 6/6, `shift_y:4` 6/6, `advance:5` 4/6, `props_shift:8` 0/6 (the 2026-11-27 calibration of the old sheets: 12/12, 6/6, 6/6, 3/6, 0/6).
- On the real frames, near misses are most of the mismatch (CTRY tick 14: 54 real, 614 near-miss, 81 shade-only pixels; INTRO 1178: 372, 3538, 462).

**Palette ramps.**
The shade test was first meant to compare palette ramps (#1458).
TRAINTNL's palette at tick 46 of the 1163 pairing-check capture, read as hue and lightness per index, holds a 16-colour grey ramp (0-15), a 16-colour red one (16-31), 32-colour grey and tan ones (32-63, 64-95), and 8-colour ramps of different hue sharing a 16-colour group (128-135 brown and 136-143 blue, 160-167 green and 168-191 olive, 192-199 green and 200-207 mixed), so no fixed ramp width marks a shade; the test compares hue instead.

One sample of two passes per sheet set on one render: the drop in flips and notes is what this run shows, not a measured rate.
The grade files, `run.json`s and two before/after sheets are in the project's `1458-sheets/` folder, not in the repository.
