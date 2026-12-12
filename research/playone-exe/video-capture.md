---
summary: "Whole-film video capture with dosbox-automation: the per-frame clock log, long films in segments, the end's clock settle, replay, tears, the composed-buffer stream and render_tick pairing."
sidebar_label: "Whole-film video capture"
---
# `PLAYONE.EXE`: Whole-Film Video Capture

How `mise run capture-video` records a whole film as an AVI with a per-frame log on [dosbox-automation](capture-dosbox-automation.md), and what the recordings show.
Frame-locked page capture, torn pages and the DAC lag, and the Lua instruction budget are in [`capture-dosbox-automation.md`](capture-dosbox-automation.md) (§ 4.5 and § 4.7 below refer to it).

## Findings

`mise run capture-video` ([`video.py`](../../python/stunt_reel/tac/video.py)) logs both clocks every frame and the working palette when it changes, until the clock holds 30 frames.
Each finding below is `[Bounded Observation]` unless tagged otherwise.

* **The log.** One row per video frame in three films; the first four ticks precede recording.
  Row *i* is AVI frame *i* (`CTRY.FLM`: 1,197 of 1,200 `slot_clock` changes meet a changed picture at shift 0, 1,106 to 1,148 at shifts -3 to +3); `emu_frame`'s row is `emu_frame - capture_start_frame - 1`, `video_index` one above.
  It also reads the slot pass's clock and ticks word (`slot_clock`, `slot_ticks`; Patch 3's offsets inferred, ADR 0057), two optional `meta.json` columns.
  Since [#1657](https://github.com/neilsh/stunt-reel/issues/1657) it also reads angle-bank word `0x12` in the work segment (`work:0x8120`, runtime segment `0x16B4` on Patch 3, `0x17C9` unpatched, checked against `DS:work_segment_pointer` when the run ends) and `p10` (`DS:0x22BC`; Patch 3's `0x1C42` paired by `pair-builds`, not yet read live), as the optional columns `bank_word_12` and `previous_var10`, read in the same step as the slot words; the whole-film fields (`video`, `emulator`, `layout`, `film_ticks`) are optional too, so version 1 stays.
  _Source: [the log, replay and pairing](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-27-whole-film-video-log-replay-and-pairing-on-the-video)._
* **Derived columns** (`mise run video-derive -- derive <film>`, local `derived.json`, never archived): `render_tick` by ADR 0057's `slot_clock - slot_ticks + 1` per row (a log row is not paired by the 2026-12-02 stale-read amendment, which only a pinned capture's frames use) and `palette_step` on each palette write's frame.
  No `finished` column: a frame before a `slot_clock` change can be torn ([§ 4.5](capture-dosbox-automation.md#45-torn-pages-and-the-dac-lag)), the neighbour rule fails ([#1200 comment](https://github.com/neilsh/stunt-reel/issues/1200#issuecomment-7228756891)), and the stream's composed flag does not predict a whole frame (below).
* **Two recordings of one film are identical** (`CTRY.FLM` and `LOCATION.FLM`, one pair each, Patch 3, stubbed samples): equal `capture.avi` and `meta.json` bytes, slot columns included.
  `LOCATION.FLM` ends `hold` at 11,616 frames and 118 palette changes, and its AVI hash equals that of a recording made in another container.
  ADR 0043's replay was shown for frame pages only.
* **The video tears** (one recording per film, seven films, 1,875 pinned pages, rows 0..184): a page's RGB lies in the video at its row plus 0 on 1,122 pages and plus 1 on 731, elsewhere on 22.
  1,032 pages are exact, 503 split between two frames and 340 a band; none is explained by its palette alone (0 of 466 mismatched on `CTRY` and `LOCATION`).
  Per-film medians are 99.9747% (`CTRY`) to 100% pixel-equal, minima 87.99% (`TRAINTNL`) to 97.14% (`INTRO`).
  That a tear is a frame built from `A000` mid-copy ([§ 4.5](capture-dosbox-automation.md#45-torn-pages-and-the-dac-lag)) is `[Supported Inference]` (how `capture_start` takes a frame was not read); below 640x480 `VGA_DrawSingleLine` draws one row per PIC event (`vga_draw.cpp`, `v0.85.1`, read), so a tear's row is where the copy meets the beam.
  On `CTRY.FLM` (121 pages: 31 exact, 28 split, 62 band) band pages start their unmatched rows at a median row 82.5, no start row holding more than 6 pages, and 22 of the 28 split pages differ only on the HUD timer rows (179 to 183).
  Neither video-only tear test tried works: row discontinuity is weak (ROC area 0.60; at its best threshold 21 of 90 torn frames caught, 1 of 31 whole ones flagged), and comparing a frame with its neighbours, in the form tried, separates nothing.
  The AVI is `zmbv` decoded as `bgr0`, not `pal8`.
  _Source: [the log, replay and pairing](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-27-whole-film-video-log-replay-and-pairing-on-the-video), [where tears fall](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-27-debugmsg-as-a-sink-and-where-tears-fall)._
* **`capture-video --stream` logs one composed picture a frame** through `debugmsg` as `p<f>:<flags>:<hex>` (the buffer `A000` equals, else the second), moved to `stream.log` beside `capture.avi`: 234.9 MB for `CTRY.FLM`'s 1,907 frames.
  On `CTRY` `capture.avi` is unchanged byte for byte and two stream recordings have equal payloads (`sha256_raw`); each pinned page (rows 0..184; none on a held frame on `CTRY` and five other films, not checked on `LOCATION`) equals the logged picture at its own frame on all seven films (121 of 121 on `CTRY`, 745 of 745 on `LOCATION`), with the working palette equal on every `CTRY` and `LOCATION` page.
  That holds largely by construction: the harness keeps a page only when `A000` equals a composed buffer.
  On `CTRY` `A000` equals the second word's buffer on 1,786 frames, the first on 31, both on 5 and neither on 85; on those 85 neither buffer's picture appears whole in `A000` in the 4 frames before, and 107 of the second buffer's 1,623 distinct pictures never appear whole, so a buffer can be read mid-compose.
  A frame with flags 0 is therefore `held`: a consumer repeats the last picture with flags 1 to 3.
  Not measured: which word is the newest finished picture on every frame.
* **The stream's cost and segments.** The row costs about 49 more Lua instructions a frame (spin-counter estimate, one run), about 115 if all of the stream-off run's cost is per-frame, so one script holds about 8,700 to 17,800 frames on the spin-counter estimate; the Legion `LOCATION.FLM` failure below puts it under 11,616.
  A Legion recording reported `LOCATION.FLM` (11,616 frames) out of instructions with `--stream` in one script while its stream-off recording fits; that failure was not reproduced here.
  `--stream-segment N` records the stream-off video first, then one emulator run per segment of at most N frames, consecutive segments sharing one frame, each skipping to its first frame with `wait_frames` and logging only the stream; the segments merge into one `stream.log`, refused unless each shared frame is byte-identical in both runs.
  `CTRY.FLM` in three segments of 700 gives the single pass's `capture.avi`, `meta.json` and stream `sha256_raw` byte for byte; `LOCATION.FLM` in two of at most 6,000 (frames 1276 to 7275 and 7275 to 12891) records to `hold` (713.7 MB raw, 608 held frames).
  A film of L frames in n segments plays about L (n + 3) / 2 emulated frames (`[Supported Inference]`, not timed).
  Not measured: the largest segment that fits, any film past 11,616 frames.
* **`mise run stream-encode`** turns `stream.log` into a lossless FFV1 `stream.mkv` (`CTRY`: 117.2 MB raw to 8.45 MB, decoding to the same SHA-256) with `stream.json` beside it listing the held frames.
* **`video-derive` reads the stream** (`reference-check --stream`, a `replay` hash comparison, `pairing --stream`, and `pairing --drop-held`, which scores the AVI on the run ends the stream does not hold), comparing pinned pages by palette index with the stream picture at `emu_frame + offset`.
* **The stream's composed flag does not predict a whole AVI frame** (seven films, one recording each): with an AVI frame whole when it equals a non-held stream picture of a frame in `f-2..f+1` and the flag is `f not in held`, P(whole | flag) is 0.3536 (`CTRY`, 577 of 1,632 flagged frames) to 0.6399 (`INTRO`) at rows 0..184 and 0.4179 to 0.7549 at rows 0..178.
* **ADR 0057's `render_tick` pairing on run ends** (last frame of each `slot_clock` run, lavapipe renders, mean SSIM against the tag): on the AVI +0.0054 to +0.0127 on `INTRO`, `BOMB`, `TRAINTNL` and `LOCATION`, -0.0005 to -0.0014 on `CTRY`, `LAND` and `BALLOON`; on the stream, held and lag-window rows left out (a full-tick lavapipe render at `bbab7d2a`, a different render from the AVI's figures above), +0.0059 to +0.0308 on all seven.
  On those unheld run ends the stream's `render_tick` SSIM beats the AVI's on all seven, by +0.0024 (`INTRO`) to +0.0161 (`LOCATION`); dropping the held rows moves the AVI's by -0.0007 to +0.0012 ([open question 2](#open-questions)).
  Offset 0 is best on 46% to 75% of the AVI's frames (44.5% to 74.6% on its unheld run ends) and 57.9% to 87.3% of the stream's.
  Most shared `render_tick` keys of consecutive run ends name more than one picture on each film (on the stream 97% to 100% of them; on `CTRY` 256 of 256 against the video's 296 of 296), as `slot_ticks` varies within a run of one picture (393 of 578 `CTRY` runs), so on `CTRY` tears are not why a key fails.
  The stream's held frames are still left out of the key test.
  The issue set no pass or fail bar for these figures.
  _Source: [the stream, the whole check and the stream pairing](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-28-the-composed-buffer-stream-the-whole-check-and-the-stream-pairing), [pairing on the video](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-27-whole-film-video-log-replay-and-pairing-on-the-video)._

* **The ZMBV decoder** matched `ffmpeg -pix_fmt bgr0` byte for byte on all 1,907 frames of `vault-ctry/video/001` while it existed in `stunt-score`; #1133 deleted it, and the result is not reproducible from the tree.
* **Audio is stripped after the run** (`video_only`): `CTRY.FLM` 2.5 MB, `INTRO.FLM` 6.2 MB.
* **A long film outruns one script's Lua budget** ([§ 4.7](capture-dosbox-automation.md#47-the-instruction-budget-and-three-retail-archives)), so `capture-video` records in segments.
  `szilla-sz1`, a film of about 15,800 recorded frames, ended `instruction limit exceeded` in one script.
  `[Hypothesis]` (counted offline on a mock emulator, not in dosbox-automation): the recording script cost 68.6 instructions a frame, boot included, so one script held about 14,500 frames; calling the API through locals cuts it to 52.6, plus about 210 a palette change.
  On `collage4-todd` (9,250 rows) the cheaper script logs the same frame, clock and slot columns.
  Without in-script `--stream` (which stays one script; `--stream-segment` is its way past the budget), a film past 12,000 frames goes on in fresh emulator runs, each replaying to the frame the run before ended on and checking that row and the palette before recording on; the AVIs join into one `capture.avi`.
  `szilla-sz1` (15,901 frames) and `twars2-p` (12,973) recorded in two runs each; against their pinned pages the video matches at a median 1.0000 on both sides of the join (minimum 0.9749 before, 0.9893 after).
  The cap is 92,000 frames, the 91,862 frames of 65,535 ticks, as far as the 16-bit film clock counts (`[Supported Inference]`: no film that long was seen).
  _Source: [the clock settles back, and long films outrun one script](../../work/2026-12/2443_capture-video-failures/journal.md#2026-12-12-the-film-clock-settles-back-at-the-end-and-long-films-outrun-one-script)._
* **The film clock settles back at the end** (three films): it runs one or two ticks past the film's last tick for up to three frames, then falls back to a tick it already showed and holds there.
  `collage4-todd` reads 6578, 6579, 6580, then 6579 held; `twars2-p` 9235, 9236, then 9235; `ufoact2-part02b` 8636, 8637, 8637, 8638, then 8636.
  The capture document allows that one fall: the clock's last change, at a `hold` end, onto a tick logged before.
  _Source: [the clock settles back, and long films outrun one script](../../work/2026-12/2443_capture-video-failures/journal.md#2026-12-12-the-film-clock-settles-back-at-the-end-and-long-films-outrun-one-script)._
* **Sky colours are not unique in RGB**: an RGB sky mask mislabels 3.6% of pixels over 6,047 frames of 95 captures, touching the per-second scorer's IoU, not its SSIM.

_Source: [whole-film video](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-31-video-capture), [slot words in the row](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-27-location-with-the-slot-words-in-the-per-frame-row), [reference check, replay and pairing](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-27-reference-check-replay-and-the-pairing-rule-on-seven-full-rate-recordings)._

## Ruled out

* That the end's fall undoes only the clock's last step: `ufoact2-part02b` falls from 8638 to 8636 across a step from 8637 ([the clock settles back](../../work/2026-12/2443_capture-video-failures/journal.md#2026-12-12-the-film-clock-settles-back-at-the-end-and-long-films-outrun-one-script)).
* A palette (DAC lag) difference alone as why a page is no video frame: on each of 466 mismatched `CTRY` and `LOCATION` pages some index shows two video colours ([reference check](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-27-reference-check-replay-and-the-pairing-rule-on-seven-full-rate-recordings)).
* The frame before a `slot_clock` change as a finished picture unchecked: the neighbour test failed on a `CTRY` window ([#1200 comment](https://github.com/neilsh/stunt-reel/issues/1200#issuecomment-7228756891)).
* The stream's per-frame `A000` composed flag as a predictor of a whole AVI frame: P(whole | flag) 0.3536 to 0.7549 on seven films ([whole check](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-28-does-the-streams-composed-flag-predict-a-whole-avi-frame)).
* Fixed strip-boundary rows as where the video tears: no fixed rows in `CTRY.FLM`, and `VGA_DrawSingleLine` draws a mode 13h row per PIC event, the four-part drawing being for Hercules and high-resolution modes only ([where tears fall, and debugmsg as a sink](../../work/2026-11/1211_torn-video/journal.md#2026-11-27-where-tears-fall-and-debugmsg-as-a-sink)).

## Open questions

1. Is the last frame of a `slot_clock` run a whole picture?
   Not settled: the composed-flag check (above) covered every row, not run ends apart.
   _Source: [whole check](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-28-does-the-streams-composed-flag-predict-a-whole-avi-frame)._
2. Which property of the AVI's pictures scores the `render_tick` pairing below the stream's (above)?
   Not mainly the held run ends; nothing else was tested.
   _Source: [the AVI on the stream's unheld run ends](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-28-the-avi-on-the-streams-unheld-run-ends-beside-the-stream-and-the-control)._
