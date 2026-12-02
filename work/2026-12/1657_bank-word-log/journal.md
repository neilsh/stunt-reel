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
