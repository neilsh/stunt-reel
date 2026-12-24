# Plan: log bank word 0x12 per emulated frame and draw the arm from it (#1657)

Written by an Opus planner before the work; the [journal](journal.md) holds what was found.
Phase 1 landed narrower than written here (7-field rows only, `--table` instead of capture fields, no window-pass change): the journal's first entry says what shipped.

## Goal and ceiling

`BVGT 0x12` picks the propeller's or rotor's arm.
The reference logs carry only `slot_clock` and `slot_ticks`, so #1167, #1353 and #1641 had to infer the arm, and on "1 after 1" one-pass rows they cannot ([`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4.1, Open question 3).
This plan logs the word itself, carries it onto each pinned page and draws the page's arm from it.
Ceiling, from #1641's forced-arm renders: about +0.0009 on TRAINTNL and +0.0017 on INTRO.
The real aim is the solid propeller drawn at TRAINTNL 683 and 1123 and INTRO 3301, where the capture shows spin flecks.

## Facts this plan rests on

- **Where the harness reads the slot words.** In `python/stunt_reel/tac/luagen.py`, `video_script` writes one row per emulated frame, `f:t:g:sc:st`, with `dosbox.mem_read_word(DS, layout.slot_clock/slot_ticks)`; `window_script` writes `s<f> = sc:st:psc:pst` for the page it keeps.
  The row is parsed by `decode_video_log` (`python/stunt_reel/tac/video.py`) into `TickLog` (`python/stunt_reel/parity_artifacts/video.py`; Rust `crates/stunt-parity/src/video.rs`); the `s<f>` field by `plan._slot_words`.
- **Runtime segment of the work segment.** dosbox-automation loads the image at paragraph `0x1F5` (`IMAGE_PARAGRAPH`, `playone.py`).
  The image's work paragraph is `0x15D4` unpatched and `0x14BF` on Patch #3, so the runtime segment is `0x17C9` unpatched and `0x16B4` on Patch #3; all three reference films use Patch #3.
  Work-segment offsets did not move between builds, so `0x8120` holds on both.
  Cross-check at runtime: `DS:work_segment_pointer` (`0x05BE` on Patch #3, `0x0542` unpatched) holds this segment.
- **`p10`** is `DS:0x22BC` unpatched and `DS:0x1C42` on Patch #3 (matched by `pair-builds`, not inferred).
  After a bank write it is that pass's var 10, so logging it lets word `0x12` be checked across rows.
- **How the arm is drawn today.** `CapturedFrame::bank_span` feeds `parity_pipeline.bank_span_ticks`, then `--bank-span-ticks`, `FilmScene::frame_spanned` and `angle_bank`'s `change_from`.
  Word `0x12` is one value per frame: it comes from film var 10, not from the actor.
- **No re-capture is needed to join a log to the pinned pages.** `video_check.previous_slot_words` joins a video log to the pinned pages by `emu_frame`; recordings replay deterministically (#1353 matched 745 of 745 LOCATION pages, #1641 112 of 112 TRAINTNL and 347 of 347 INTRO pages).
- **Seam.** `CapturedFrame` and `TickLog` belong to Seam 4 in `stunt-parity`; `changing-seam-contracts`' rules apply (serde default, fixture with a README entry, roundtrip test, regenerated schemas).

## Phase 1 (PR A): harness, parser, capture fields, derive tool

Mergeable with no recording; rendered output does not change.

1. `PlayoneLayout` gains `work_paragraph`, a `work_segment` property, `bank_word_12 = 0x8120` and `previous_var10`; a test pins `0x16B4` and `0x17C9`.
2. `video_script` reads `WS:0x8120` and `DS:p10` right after the slot reads and writes `f:t:g:sc:st:w:p`; once after boot it records `ws` from `DS:work_segment_pointer`.
   `window_script` extends `s<f>` to `sc:st:psc:pst:w:pw`.
3. `decode_video_log` accepts 5- or 7-field rows and refuses a mix; `TickLog` gets optional `bank_word_12` and `previous_var10` columns (both or neither); the writer refuses a recording whose `ws` differs from the layout.
4. `CapturedFrame` (Rust and Python) gains optional `bank_word_12` and `prev_bank_word_12`; `set_log_words` sets them with the previous slot words in one write.
5. `video_check.log_words` generalises `previous_slot_words`, joining by `emu_frame`, judging mismatch as today, and counting rows where `p10` disagrees with word `0x12` (reported, not failing).
6. `video-derive bank-words <film> [--dir D] [--out DIR | --replace]`, modelled on `prev-words`, writes nothing unless every page is derived with 0 mismatches.
7. Synthetic tests for each of the above, Python and Rust.
8. Docs: `page-timing.md` § 1 and the `memory-map-vm.md` `0x8120` row.

## Phase 2: record on Neil's laptop

For each of `traintnl`, `intro`, `location`, with the `--film` path the existing `captures-video/vault-<film>/meta.json` records:

```
mise run capture-video -- --film <FILM> --game-root <data root>/builds/patch3 --out <out> --stream
mise run video-derive -- replay <data root>/captures-video/vault-<film> <out>
mise run video-derive -- bank-words <film> --dir <out>
```

Pass condition: `bank-words` reports 0 missing and 0 differing on all three films, and `ws` = `0x16B4`.
If a run does not reproduce the pinned words, do not repin frames: check `replay` for a constant frame offset and join with it, else join by content (unique row near `emu_frame` whose words match); a page left unmatched keeps today's span rule.
Neil uploads the three new video archives after the manifest keys are committed.

## Phase 3 (PR C): render the word, sweep, record

1. Render plumbing: `FilmScene::frame_banked(tick, bank_span, word_12)`, a `--bank-word-12 TICK:WORD,...` flag, the render record carrying the word, and `check_render` refusing a render drawn with another word.
2. Arm rule `CapturedFrame::arm_word()`, shared case file `tests/fixtures/parity/arm_word.json`: a stale read takes `bank_word_12`; span 0 takes `prev_bank_word_12`; otherwise `None` and today's rule.
3. `video-derive bank-words <film> --replace` for the three films and a metadata-only repin of `references.toml`; Neil uploads the captures archives before merge.
4. Sweep a temporary `DBG_ARM_WORD` (0 today, 1 the rule, 2 `bank_word_12` always, 3 `prev_bank_word_12` always) on the evidence track with targets `traintnl:661-705`, `traintnl:1101-1145`, `intro:3279-3323` and LOCATION's #1353 ranges; commit the winner and repin `expected/lavapipe.toml`.
5. Record findings in `angle-bank.md` § 4.1 and Open question 3, `memory-map-vm.md` and `page-timing.md`.

## Open questions

1. Does a row's sampled word belong to the pass its `slot_clock` names? The `p10` column tests this; sweep variants 2 and 3 cover a one-row shift.
2. Repin or sidecar: the capture-field route repins three captures (metadata only); the alternative is a committed per-film table keyed to the capture digest.
3. `p10` on Patch #3 (`0x1C42`) is matched by `pair-builds`, not read live; the phase-2 consistency count confirms it.
4. Span-1 pages (1 TRAINTNL, 35 INTRO) still fall back to the inference.
