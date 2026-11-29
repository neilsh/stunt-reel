# Journal

## 2026-11-29: the seven-film error readout after the 2026-11-27 baseline

**Question**: which kinds of render error, and on how many of each film's 12 frames, moved between the 2026-11-27 baseline (`6d511d14`) and `main` at `17b1d60c`, after the render PRs merged between them (`git log 6d511d14..17b1d60c -- crates/` lists 21 commits, among them #1215, #1225, #1230, #1249, #1352 and #1356).

**Method**:

1. The seven pinned captures were checked first: `mise run capture-digest -- vault-<film>` printed `[<film>] already pins this capture` for all seven in both the Windows data root and the WSL data root, so none needed restoring (#1207's owner comment records the 2026-11-28 restore).
2. Render: `mise run parity -- --software-only` in a WSL 2 Ubuntu 24.04 worktree at `17b1d60c` (`crates/` `9997409`), adapter `llvmpipe (LLVM 20.1.2, 256 bits)` on every film, the canonical lavapipe ([`render-on-lavapipe.md` § 5](../../../docs/howto/render-on-lavapipe.md#5-render-the-canonical-lavapipe-under-wsl)); score lines in [`parity.txt`](parity.txt).
3. `mise run parity-bench -- errors-make --film <film>` for the seven films (12 sheets each, seed 1), in the same worktree.
   The sheets were copied to the Windows checkout for grading, with only the folder path in `brief.md`, `brief-2.md` and `brief-tiebreak.md` rewritten to the copy, and the grades copied back.
4. Two Haiku passes per film, `errors-disputes`, one Sonnet tie-break per film on `brief-tiebreak.md`, then `errors-score --film <film> --against research/parity/readouts/<film>.json`.
5. The routed sheets (#1186, merged after `6d511d14`, so the 2026-11-27 baseline's tie-break graded disputed sheets only) were split out with [`split_routed.py`](split_routed.py): each film's count of frames graded 2 or more, scored as committed and with the tie-break applied to the disputed sheets only; output in [`routed-split.txt`](routed-split.txt).

**Result**:

- Scores: every film's `mean_ssim_scored` equals its `expected/lavapipe.toml` row (`crates` `814c8e2`, #1207's repin) within 0.0000001 (BOMB +0.0000001, the rest 0.0000000 at seven decimals).
- The sheet ticks equal the baseline's on all seven films (`errors-score` refuses otherwise), and `render_digest` over those ticks differs from the baseline's on six; TRAINTNL's is unchanged.
- `errors-score` printed `changes since research/parity/readouts/<film>.json: none` on all seven films.
  The moves below `min_change` (4), baseline to now, with the count under the old disputed-only tie-break in brackets:

  | Film | Disputed | Routed | Moves below `min_change` |
  |---|---|---|---|
  | CTRY | 6 (was 8) | 0 | `ground-shade-edges` 3 to 4 (4), `background-misregistration` 2 to 1 (1) |
  | INTRO | 3 (was 3) | 2 | `background-misregistration` 4 to 2 (2) |
  | LAND | 1 (was 2) | 0 | none |
  | BALLOON | 2 (was 4) | 8 | `background-misregistration` 3 to 0 (2) |
  | TRAINTNL | 3 (was 3) | 0 | none |
  | BOMB | 2 (was 2) | 2 | `background-misregistration` 2 to 3 (1) |
  | LOCATION | 2 (was 3) | 1 | `scenery-missing` 1 to 0 (0), `background-misregistration` 3 to 1 (0), `shadow-shape-wrong` 0 to 1 (1), `object-misaligned` 0 to 1 (1) |

- Unchanged counts: INTRO `propeller-solid` 1 and `object-misaligned` 2, LAND `background-misregistration` 1, TRAINTNL `background-misregistration` 4, `propeller-solid` 2 and `object-misaligned` 1.
- TRAINTNL's render is the same at its 12 ticks, yet its `background-misregistration` frames changed from 12, 123, 342, 452 to 12, 342, 452, 562 at an equal count: grader variation alone moves which frames a category lands on.
- The most repeated `other` notes: shading differences on the flown aircraft (LAND 11 of 12 frames, INTRO 5, BOMB 5), balloon shading banding (BALLOON 6), and a dark-red sliver on CTRY's barn roof (892 and 980).

**Verdict**: control; no category moved by `min_change` on any film, so the readout attributes no error change to any of the merged render PRs.
The largest move, BALLOON `background-misregistration` 3 to 0, is 3 to 2 under the baseline's disputed-only tie-break; routing (#1186) and the render both changed since the baseline, so no move is split between them.
The readouts replace `research/parity/readouts/*.json` and `baseline.toml` as the baseline from 2026-11-29.

**Lives in**: [`batch-vault-films.md` § 7](../../../research/parity/batch-vault-films.md#7-the-patch-3-references-on-todays-renderer).
