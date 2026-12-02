# Journal: log bank word 0x12 (#1657)

## 2026-12-02: the video log carries the bank word

The plan's phase 1, narrowed: the video log and `meta.json` gain `bank_word_12` and `previous_var10`, the layout records where they were read, and `video-derive bank-words` reads them at a pinned capture's pages.
`CapturedFrame` fields, the window pass's `s<f>` words and the render's use of the word wait for phase 3, whose route (capture fields or a sidecar table) Neil decides.
The `--table` output serves either route.

The recording checks the work segment: the script reads `DS:work_segment_pointer` once the loop ends, and `record_video` refuses a run whose segment is not the layout's, so a wrong segment cannot fill the column with another segment's word.

Phase 2's run, per film (`traintnl`, `intro`, `location`), with the `--film` the film's `captures-video` `meta.json` names:

```
mise run capture-video -- --film <FILM> --game-root <data root>/builds/patch3 --out <out> --stream
mise run video-derive -- replay <data root>/captures-video/vault-<film> <out>
mise run video-derive -- bank-words <film> --dir <out> --table <out>/bank-words.json
```

`replay` exits 1 because `meta.json` gains columns, and names `log.bank_word_12` and `log.previous_var10` (the old log lacks them); the pass is no other `differs: log.*` line and `bank-words` deriving every page with none missing or differing.

## 2026-12-02: the three films re-recorded with the bank word

On Legion (`main` at 45463af, Patch #3 tree from `mise run game-builds`, no `--stream`), each recording went to `<data root>/bench/<film>/video-1657`; no stored capture or pin changed.
Every recording's `layout.work_segment` is `0x16B4`, and `replay` against the stored recording found the AVI bytes identical and no log or palette difference but the two new columns.

| Film | Frames | Pages derived | Off-step rows | Word zero at the page / frame before |
|---|---|---|---|---|
| TRAINTNL | 1,768 | 112 of 112 | 64 | 19 / 26 |
| INTRO | 5,383 | 347 of 347 | 179 | 221 / 234 |
| LOCATION | 11,616 | 745 of 745 | 1,357 | 508 / 527 |

No page lacked a log row or had words differing from the log, so nothing in these counts stops `bank-words --replace` from carrying the words onto all three pinned captures; it has not been run yet.
Off-step rows are rows where `p10` moved but word `0x12` is not its change since the row before; their share was not split into "two bank writes between samples" and "a wrong `p10` offset", so `p10` on Patch #3 is not yet confirmed by them.
Each film's per-page table is `bank-words.json` in its `video-1657` folder.
