# Journal: distilling `capture-dosbox-automation.md`, second pass

Text of [`capture-dosbox-automation.md`](../../../research/playone-exe/capture-dosbox-automation.md) as of commit `be24372`, moved here verbatim when the note was distilled again to fit its budget.
Only relative link paths changed; a `§` number in the moved text names a section of the note at `be24372` (`git show be24372:research/playone-exe/capture-dosbox-automation.md`).
The first pass's rounds are in [`distill-capture-dosbox-automation`](../distill-capture-dosbox-automation/journal.md).

## 2026-11-09: Sound samples in the archive and the stub

* **Sound samples in the archive make replays differ** (`[Bounded Observation]` on `BALLOON.FLM`, 2026-11-09).
  Two `MAKEONE` `BALLOON.ALL` captures on Patch 3, the second started 0.1 s after the first, differed on 26 of 102 shared pages; with both chunks in `0xC000`–`0xCFFF` (samples `0xC307`, `0xC565`) cut to one byte, they agreed on 108 of 108.
  `CTRY.FLM` fits without a controlled pair: the 2026-11-08 `MAKEONE` `CTRY.ALL` pair, one after the other, differed on 27 of 111 shared pages; a pair with its five chunks in that range cut to one byte, 0.1 s apart, agreed on 121 of 121 (2026-11-09).
  The demo's `CTRY.ALL` (samples `0xC302`, `0xC31E` one byte, `0xC319` 1,839 bytes) agreed on 121 of 121 across three captures.
  Which chunk in the range matters is not isolated.
  `vault-location` replays nearly bit for bit although its `LOCATION.ALL` holds a sample-like chunk (`0xC447`, 6,034 bytes) and six music chunks there (open question 16).
  Stubbing also changes the pictures: stubbed `BALLOON` differs from the with-sound reference on 66 of 96 pages, more than two with-sound captures differ; how is not measured.
  _Source: [sound samples in the archive](../305_recapture-noise/journal.md#2026-11-09-sound-samples-in-the-archive-make-replays-differ)._
* **Captures play the film with its sound samples stubbed** ([ADR 0043](../../../docs/adr/0043-captures-play-with-the-archives-sound-samples-stubbed.md)).
  - Staging replaces each payload in `0xC000`–`0xCFFF` with the one byte `0x04`, the stub the demo's `CTRY.ALL` holds in `0xC302`.
    `--sound-samples kept` plays the archive as is, and `meta.json` records which was used.
  - The range holds two kinds of chunk: sample-like chunks, whose first byte is `0x00` or `0x02` (the source of those under `0xC4` and `0xC5` is unchecked), and music, chunks that begin `03 'FORM'` under `0xC0` and `0xC1` ([`linking.md`](../../../research/makeone-exe/linking.md) § 5).
    The demo's `CTRY.ALL` shortens its samples, keeps music `0xC010` whole; the stub replaces both. `[Bounded Observation]`
  - Known: with the stub, one pair of captures of each of the seven reference films replayed page for page on 2026-11-09, and on 2026-11-28 six films' recaptures replayed their pins page for page while LOCATION's took 59 of 745 pages 1 to 4 emulated frames later from page 549 (a second recapture matched its pin on all 745) ([`../parity/metric-bench.md`](../../../research/parity/measurement/metric-bench.md#221-recapture-noise-of-the-reference-films) § 2.2.1).
  - What is not known: what it does with the byte, whether it skips the sample or plays a click.
    A zero-length payload and a minimal well-formed sample were not tried. `[Bounded Observation]`

**Lives in**: [`capture-dosbox-automation.md`](../../../research/playone-exe/capture-dosbox-automation.md).

## 2026-11-13: COUNT.FLM with its sound sample stubbed

* **`COUNT.FLM`'s sound sample (`0xC31E`, 12 bytes) is what makes runs vary** (`[Bounded Observation]`, 2026-11-13).
  Ten `capture-ref` traces of its archive (unpatched build) with the sample stubbed were identical; ten with it kept gave five variants (a 1-pixel page, a 300-pixel page, an `emu_frame` 1354 for 1355; `torn_frames` 1 in 7 runs, 0 in all ten stubbed), never a different `film_tick`.
  A trace keeps 10 pages, one per window (one window pass), too few for `capture-compare`: pages were hashed.
  The stub shifts the windows' ticks.
  That the 157-frame jitter above has this cause is `[Supported Inference]`: that harness was not rerun stubbed, nor the `sb16`, `core = normal` and no-key setups.
  _Source: [2026-11-13: COUNT.FLM with its sound sample stubbed](../179_count-flm-jitter/journal.md#2026-11-13-countflm-with-its-sound-sample-stubbed)._

**Lives in**: [`capture-dosbox-automation.md`](../../../research/playone-exe/capture-dosbox-automation.md).

## 2026-11-20: A THE.FLM capture that stopped with no output

* A relaunch loop in a `THE.FLM` capture (`--max-frames 1200`) stopped after 20 minutes with no frame and no output, by inference (`[Hypothesis]`: its log is gone, so it is taken to have behaved like the rerun): the same command on 2026-11-20 finished in 1,004 s with 1,192 frames, its 30 window passes each launching a DOSBox with a new `dosbox-<n>.conf`; `capture-ref` printed no per-pass progress line after queueing them, only DOSBox's own launch chatter, and wrote the frames only at the end (§ 4.8) ([THE.FLM's high shadows in the captured pixels](../628_high-actor-shadow-pixels/journal.md#2026-11-20-theflms-high-shadows-in-the-captured-pixels)).

**Lives in**: [`capture-dosbox-automation.md`](../../../research/playone-exe/capture-dosbox-automation.md).

## 2026-11-23: Pages with one tag, and sound playback

15. Do two pages labelled with one `film_tick` show the same moment?
    On `vault-balloon` tick 265 a reference page and a recapture page agree best with renders 3 ticks apart (264 and 267), which § 4.4's "never mislabels" would not allow, if confirmed; one page checked ([`../parity/metric-bench.md`](../../../research/parity/measurement/metric-bench.md#221-recapture-noise-of-the-reference-films) § 2.2.1).
    Matching pages to render ticks cannot settle it at today's render fidelity (Ruled out).
    Across captures with different settings they often are not the same page: on LOCATION the stubbed Patch 3 reference's pages (rows 0..184) are index-identical at 406 of 645 shared tags with a Patch 3 capture with sound, 277 of 625 with an unpatched one with sound and 281 of 629 with an unpatched stubbed one, against 745 of 745 for a stubbed Patch 3 repeat.
    In aggregate, which is what escapes the single-page objection above, the differing pages also differ in tick: where the reference prefers a render offset off the page lag and the other page differs by over 100 pixels, the other capture prefers the same offset on 5 of 33 such tags, 6 of 64 and 8 of 58 (all ticks; outside the canyon run 4 of 32, 4 of 61, 4 of 53), nearly always preferring offset 0 instead ([`capture.md` § 4](../../2026-12/1504_dosbox-x-notes/capture.md#4-observed-results)).
    _Source: [a frame's off-model tick changes with the capture's settings](../1033_per-frame-time-offsets/journal.md#2026-11-23-a-frames-off-model-tick-changes-with-the-captures-settings)._
    Answered on CTRY by the slot words (unpatched build, sound stubbed, one capture each of the own and #348's padded archive, [`film-load.md`](../../../research/playone-exe/film-load.md) § 5): two pages with one tag show the same moment where their `slot_clock - slot_ticks` agree, which in DOSBox-X's runs was the film step's clock of the frame that drew them, and not otherwise.
    The two captures' states are one tick apart on all 23 viewpoint pages where the pages differ along edges across the view, and equal at all 88 other shared tags, the propeller pages among them; 15 of the 23 show one HUD clock in both (read from the 2026-11-24 captures), so the HUD clock does not date a page.
    Paired by its own words, each arm's curve over render offsets fits the other's at shift 0 on every page the fit decides, and no page decides another shift.
    Open on the other films: whether the words date the pages that differ between captures with other settings (LOCATION above, `vault-balloon` 265), captured before the words were logged.
    _Source: [on 12 viewpoint pages the two arms' scenes are one tick apart](../826_ctry-padded-viewpoint/journal.md#2026-11-24-on-12-viewpoint-pages-the-two-arms-scenes-are-one-tick-apart); [the slot words put the arms a tick apart on all 23 viewpoint pages](../826_ctry-film-step-clock/journal.md#2026-11-28-the-slot-words-put-the-two-arms-a-tick-apart-on-all-23-viewpoint-pages-and-on-no-other); [the slot pass's clock word is the film step's reading](../826_ctry-film-step-clock/journal.md#2026-11-28-the-slot-passs-clock-word-is-the-film-steps-reading-on-every-drawn-frame)._

17. How does sound playback move the picture (§ 4.4): the render loop's pacing, the tick a page's render starts from, or something else?
    And does a page captured without samples show its labelled tick more often than one with them?
    Not measurably on LOCATION, one capture per setting: a best render offset off the page lag that beats offset 0 by over 0.01 of index agreement falls on 168 of 732 scored frames stubbed and 172 of 733 with sound on Patch 3, and on 161 of 732 stubbed and 162 of 732 with sound on the unpatched build.
    _Source: [a frame's off-model tick changes with the capture's settings](../1033_per-frame-time-offsets/journal.md#2026-11-23-a-frames-off-model-tick-changes-with-the-captures-settings)._

**Lives in**: [`capture-dosbox-automation.md`](../../../research/playone-exe/capture-dosbox-automation.md).

## 2026-11-27: debugmsg as a sink, and where tears fall

* **`dosbox.debugmsg(s)` is a file sink** (`[Bounded Observation]`, `v0.85.1`, 500 lines of 128,000 characters and 500 real `A000` pages): with the script loaded as `POST /script/load?debug=true` it appends `[F:<frame> T:<time>] debugmsg: <s>` to `<config dir>/logs/lua-debug-<time>-<script name>.log` (`<config dir>` is `$XDG_CONFIG_HOME/dosbox-automation` or `~/.config/dosbox-automation` on Linux, observed on a cloud session, and `%LOCALAPPDATA%\dosbox-automation` on Windows, observed on Legion) and flushes per call.
  The code has no size cap, and a string is cut at its first NUL (`nul\0tail` arrived as `nul`).
  500 synthetic lines (64 MB) arrived byte for byte, and 500 `A000` pages ran in 1.2 s without a heap error (their content was not checked); the 16 MB Lua heap (100 held strings of 128,000 characters ran, 140 died `not enough memory`) limits what a script keeps, not what it writes.
  The instruction count and peak heap were not measured (`collectgarbage` is removed).
  _Source: [where tears fall, and debugmsg as a sink](../1211_torn-video/journal.md#2026-11-27-where-tears-fall-and-debugmsg-as-a-sink)._

* **Against the pinned frame captures** (`[Bounded Observation]`, one recording per film, 1,875 pages): a page's RGB on rows 0..184 lies in the video at `emu_frame - capture_start_frame - 1` plus 0 on 1,122 pages and plus 1 on 731; 22 lie elsewhere.
  Medians are 99.9747% (`CTRY`) to 100% pixel-equal, minima 87.99% (`TRAINTNL`) to 97.14% (`INTRO`).
  By the journal's row rule (§ 4.5) 1,032 pages are exact, 503 split between two frames and 340 a band; no page is explained by its palette alone (0 of 466 mismatched on `CTRY` and `LOCATION`).
  The bands and splits match § 4.5's tears of a video frame built from `A000` while the game copies into it; that cause is `[Supported Inference]` (the emulator's capture path, how `capture_start` takes a finished frame into the AVI, was not read).
  The draw path was read (`vga_draw.cpp` at `v0.85.1`): in a VGA mode below 640x480 `VGA_DrawSingleLine` draws one row per PIC event and reads video memory then, so a tear's row is where the copy meets the beam, with no fixed strip rows (the four-part drawing is for Hercules and high-resolution modes).
  _Source: [reference check, replay and pairing](../1194_full-rate-video/journal.md#2026-11-27-reference-check-replay-and-the-pairing-rule-on-seven-full-rate-recordings), [where tears fall, and debugmsg as a sink](../1211_torn-video/journal.md#2026-11-27-where-tears-fall-and-debugmsg-as-a-sink)._
* **Where `CTRY.FLM`'s tears fall** (`[Bounded Observation]`, one recording, 121 pinned pages: 31 exact, 28 split, 62 band, rows 0..184): no fixed rows.
  Band pages start their unmatched rows at a median row 82.5 (34 of 62 within 80..97, no start row holds more than 6 pages; 833 of the 1,575 unmatched rows lie in rows 80 to 113) and span a median 20.5 rows (maximum 91); 22 of the 28 split pages differ from their best frame only on the HUD timer rows (179 to 183).
  A video-only test of row-to-row discontinuity is a weak detector (area under the ROC curve 0.60 over rows 0..183; at the best threshold 21 of 90 torn frames caught, 1 of 31 whole ones flagged).
  Comparing a frame with its two neighbours separates nothing in the form tried: 1,634 of 1,905 frames hold rows equal to neither, and that holds for 26 of 31 whole frames as well as 82 of 90 torn ones, so it separates nothing.
  The AVI is `zmbv` decoded as `bgr0`, not `pal8`.
  _Source: [where tears fall, and debugmsg as a sink](../1211_torn-video/journal.md#2026-11-27-where-tears-fall-and-debugmsg-as-a-sink)._

**Lives in**: [`capture-dosbox-automation.md`](../../../research/playone-exe/capture-dosbox-automation.md) (`debugmsg`) and [`video-capture.md`](../../../research/playone-exe/video-capture.md) (tears, log and stream).

## 2026-11-27: Whole-film video log, replay and pairing on the video

* **One log row per video frame** in three films; the first four ticks precede recording.
* **The row also reads the slot pass's clock and ticks word** (`slot_clock`, `slot_ticks`; Patch 3's offsets are inferred, ADR 0057), written as two optional `meta.json` columns that come together.
  `LOCATION.FLM` still ended `hold` at 11,616 frames and 118 palette changes, and two runs wrote one `capture.avi` hash and equal logs, slot columns included.
  The whole-film fields beside the log (`video`, `emulator`, `layout`, `film_ticks`) are optional, so version 1 stays.
* **Derived columns** (`mise run video-derive -- derive <film>`, local `derived.json`, never archived): `render_tick` by ADR 0057 per log row and `palette_step` on each palette write's frame.
  No `finished` column: the frame before a `slot_clock` change is not known to be a whole picture, because a video frame can be torn between the composed buffers (§ 4.5) and the neighbour rule that would spot it fails ([#1200 comment](https://github.com/neilsh/stunt-reel/issues/1200#issuecomment-7228756891)).
  The stream logs a per-frame `A000` composed flag (`--stream`'s `p<f>:<flags>`), and the whole check below rejects it as a predictor of a whole AVI frame.

* **Row *i* of the log is AVI frame *i*** (`[Bounded Observation]`, `CTRY.FLM`): 1,197 of 1,200 `slot_clock` changes coincide with a changed picture at shift 0, and 1,106 to 1,148 at each other shift from -3 to +3.
  The row of `emu_frame` is `emu_frame - capture_start_frame - 1`; `video_index` is one above it.
* **Two recordings of one film are identical** (`[Bounded Observation]`, `CTRY.FLM` and `LOCATION.FLM`, one pair each, Patch 3, stubbed samples): equal `capture.avi` and `meta.json` bytes.
  `LOCATION`'s AVI hash equals that of a recording made in another container.
  ADR 0043's replay was shown for frame pages only.
  _Source: [reference check, replay and pairing](../1194_full-rate-video/journal.md#2026-11-27-reference-check-replay-and-the-pairing-rule-on-seven-full-rate-recordings)._

* **ADR 0057's rule on run ends** (`[Bounded Observation]`, last frame of each `slot_clock` run, lavapipe renders): pairing by `render_tick` scores above the tag on `INTRO`, `BOMB`, `TRAINTNL` and `LOCATION` (+0.0054 to +0.0127 mean SSIM) and below it on `CTRY`, `LAND` and `BALLOON` (-0.0005 to -0.0014).
  The best offset is the rule's own on 46% to 75% of compared frames.
  `slot_ticks` varies within a run of one picture in 393 of 578 `CTRY` runs, so the tick a picture gets depends on which row of its run is read, and consecutive run ends share one `render_tick` while showing different pictures (296 of 296 shared keys on `CTRY`).
  Whether a run end is a whole picture is open; the stream's composed flag does not settle it (§ 4.6, the whole-check bullet).
  _Source: [reference check, replay and pairing](../1194_full-rate-video/journal.md#2026-11-27-reference-check-replay-and-the-pairing-rule-on-seven-full-rate-recordings)._

**Lives in**: [`video-capture.md`](../../../research/playone-exe/video-capture.md).

## 2026-11-28: The composed-buffer stream, the whole check and the stream pairing

* **The stream's `A000` composed flag does not predict a whole AVI frame** (`[Bounded Observation]`, one recording per film, seven films; rows 0..184 unless stated): the flag is `f not in held`, and an AVI frame is whole when it equals a non-held stream picture of a frame in `f-2..f+1`.
  P(whole | flag) is 0.3536 (`CTRY`), 0.6399 (`INTRO`), 0.4777 (`LAND`), 0.4773 (`BALLOON`), 0.4595 (`TRAINTNL`), 0.6369 (`BOMB`) and 0.4267 (`LOCATION`); at rows 0..178 it is 0.4179, 0.6989, 0.6789, 0.5888, 0.5235, 0.7549 and 0.5213.
  On `CTRY` at rows 0..184, 577 of 1,632 flagged frames are whole (564 at offset 0, 13 at +1) and 1,055 are not.
  In [Comment 3](https://github.com/neilsh/stunt-reel/issues/1200#issuecomment-7228756891)'s 18-frame window at rows 0..178 (AVI indices 300 to 317, emulated frames 1576 to 1593) 5 are whole and 12 flagged frames are not; Comment 3 reported 8 of 18, comparing the AVI frames with both composed buffers under the logged palette.
  Taking the AVI index as Comment 3's video frame, Comment 3's own pairing (its video frame 300 is emulated frame 1575, AVI index 299 here) puts its 18 frames at 299..316, where 6 are whole and 11 flagged-not-whole; the one-frame shift does not change the verdict.
  So on these seven recordings the flag does not predict a whole AVI frame, and `derived.json` gains no `finished` column.
  _Source: [whole check](../1194_full-rate-video/journal.md#2026-11-28-does-the-streams-composed-flag-predict-a-whole-avi-frame)._

* **A per-frame stream of the composed buffers matched every pinned `CTRY.FLM` page** (`[Bounded Observation]`, one run, Patch 3, `?debug=true`): both buffers' rows 0..191 through `dosbox.debugmsg`, 1,907 frames, 469 MB of hex.
  Each of the 121 pages equals a streamed buffer at the page's own frame (119 the second word, 2 the first), and the working palette at that frame equals the page's on 121 of 121; the video is exact on 31 of the 121.
  That match holds by construction (the harness keeps a page only when `A000` equals a composed buffer), so it shows the stream is read at the right frame and replays, and that a whole picture is there on the 90 pages where the video is torn; it does not show the stream whole on frames the harness skips.
  `A000` equals the second word on 1,786 frames, the first on 31, both on 5 and neither buffer on 85, the frames the harness would count as torn; none of the 121 pinned pages is on one.
  The stream does not change `capture.avi` or `meta.json` and replays (two runs, equal payloads).
  It cost about 71 more Lua instructions a frame (estimate from a spin counter, one run each); with the row's own cost that leaves between about 7,300 and 12,300 frames a script, depending on how much of the 126,000 instructions the stream-off run used is boot.
  Not measured: which word is the newest finished picture on every frame, and any film but `CTRY`.
  _Source: [streaming the composed buffers of CTRY through debugmsg](../1211_torn-video/journal.md#2026-11-27-streaming-the-composed-buffers-of-ctry-through-debugmsg)._
* **`capture-video --stream` logs one composed picture a frame** (`[Bounded Observation]`, `CTRY.FLM`, one run): `p<f>:<flags>:<hex>` through `debugmsg` (the buffer `A000` equals, else the second), 234.9 MB for 1,907 frames, moved from the emulator's log directory to `stream.log` beside `capture.avi`.
  `capture.avi` equals the stream-off recording byte for byte, and each of the 121 pinned pages (rows 0..184) equals the logged picture at its own frame, which holds largely by construction (the harness keeps a page only when `A000` equals a buffer).
  The row costs about 49 more Lua instructions a frame (spin-counter estimate, one run), about 115 a frame if all of the stream-off run's 126,000 instructions are per-frame, so one script holds about 8,700 to 17,800 frames if the stream-off cost is all per-frame or all boot; the `LOCATION.FLM` failure below puts it under 11,616 frames.
  _Source: [step 2, the stream inside capture-video](../1211_torn-video/journal.md#2026-11-28-step-2-the-stream-inside-capture-video)._
* **`capture-video --stream` does not fit `LOCATION.FLM` in one script, and `--stream-segment N` records it in passes** (`[Bounded Observation]`, one run each): the Legion recording reported `LOCATION.FLM` (11,616 frames) failing with `--stream` on ("instruction limit exceeded" after about 157 s) while its stream-off recording succeeds, so step 2's guess that `LOCATION.FLM` fits unless about half or more of the stream-off cost is per-frame was wrong.
  With `--stream-segment 6000` the stream-off recording runs first, then one emulator run per segment of at most 6,000 frames, consecutive segments sharing one frame, each skipping to its first frame with `wait_frames` and logging only the stream; the segments merge into one `stream.log`, refused unless each shared frame is byte-identical in both runs.
  `CTRY.FLM` in three segments of 700 gives the single-pass run's `capture.avi`, `meta.json` and stream `sha256_raw` byte for byte; `LOCATION.FLM` in two (frames 1276 to 7275 and 7275 to 12891) records 11,616 frames to `hold` (stream 713.7 MB raw, 52.4 MB `stream.mkv`, 608 held frames), and all 745 of its pinned pages equal the stream picture at offset 0 with the working palette equal on 745 of 745.
  Each segment is one more emulator run from boot to its own end, so on that reading a film of L frames in n segments plays about L (n + 3) / 2 emulated frames in all (an inference, not timed).
  Not measured: the largest segment that fits, any film past 11,616 frames, `LOCATION.FLM`'s single-pass failure here.
  _Source: [step 5, segmented stream passes](../1211_torn-video/journal.md#2026-11-28-step-5-segmented-stream-passes)._
* **`mise run stream-encode` turns `stream.log` into a lossless index video** (`[Bounded Observation]`, `CTRY.FLM`, one run): the 1,907 pictures (117.2 MB raw, 235 MB of log) encode to an 8.45 MB FFV1 `stream.mkv` that decodes back to the same SHA-256, with `stream.json` beside it (it lists the frames with flags 0 as `held`, which a consumer repeats the last whole picture on), and each of the 121 pinned pages (rows 0..184) equals the decoded picture at its own frame.
  _Source: [step 3, decoding the stream log to an index video](../1211_torn-video/journal.md#2026-11-28-step-3-decoding-the-stream-log-to-an-index-video)._
* **On frames where `A000` equals neither buffer, neither buffer is a picture the screen shows whole** (`[Bounded Observation]`, `CTRY.FLM`, one run of the two-buffer probe): on 85 of 1,907 frames, neither buffer's picture appears whole in `A000` in the 4 frames before, and the second word's appears in the 4 after on 5 of 85, the first word's on none.
  The second word's buffer changed with no word change on 967 frames, and 107 of its 1,623 distinct pictures never appear whole in `A000`, so a buffer can be read mid-compose.
  The second buffer that `--stream` logs on those frames is therefore not known to be whole; a decoder that wants whole pictures treats a `p` line with flags 0 as held and repeats the last picture with flags 1 to 3.
  _Source: [the front rule](../1211_torn-video/journal.md#2026-11-28-the-front-rule-on-frames-where-a000-equals-neither-buffer)._
* **`video-derive` reads the stream: `reference-check --stream`, a `replay` hash comparison and `pairing --stream`** (`[Bounded Observation]`, `CTRY.FLM`, two recordings with the stream on): the pinned pages are compared by palette index against the stream picture at `emu_frame + offset`, so 121 of 121 pages equal the picture at offset 0 (rows 0..184, none on a held frame) and the logged working palette equals the page's on 121 of 121; two stream recordings have equal `capture.avi`, `meta.json` and stream payload (`sha256_raw`).
  On the stream's run-end pictures (held frames left out, 1,031 of 1,202 run ends compared against 1,100 on the video), the ADR 0057 key test gives the video's answer: with the last row of a run as the key, 256 of 256 shared `render_tick` keys and 141 of 141 `film_tick` keys name more than one picture, against 296 of 296 and 180 of 180 on the video; with the first row, 164 of 164 and 65 of 65, against 179 of 179 and 78 of 78.
  So tears in the video are not why a run's keys fail to name one picture on `CTRY`.
  The render-SSIM half and the other six films are in the stream-pairing bullet below.
  Not measured: a stream's flags-0 frames, which the key test still leaves out, though the whole check compares the AVI frame at a held row with its non-held neighbours.
  _Source: [step 4, the stream in video-derive](../1211_torn-video/journal.md#2026-11-28-step-4-the-stream-in-video-derive)._

* **The same rule on the stream's pictures** (`[Bounded Observation]`, one recording per film, seven films, run ends with held and lag-window rows left out, a full-tick lavapipe render (`llvmpipe (LLVM 20.1.2, 256 bits)`) at `bbab7d2a`): pairing by `render_tick` scores above the tag on all seven, by +0.0059 (`CTRY`, `TRAINTNL`) to +0.0308 (`LOCATION`) mean SSIM (`INTRO` +0.0120, `LAND` +0.0103, `BALLOON` +0.0078, `BOMB` +0.0106); the rule scores higher on 38.5% (`INTRO`) to 88.0% (`LOCATION`) of the frames where the two ticks differ.
  The best offset is the rule's own on 57.9% (`TRAINTNL`) to 87.3% (`LOCATION`) of the frames scored.
  Shared `render_tick` keys of consecutive compared run ends that name more than one picture: 256 of 256 (`CTRY`), 580 of 585, 127 of 131, 239 of 240, 261 of 262, 644 of 654 and 1,387 of 1,396 (`LOCATION`), so on the stream's pictures a key still names more than one picture on each of the seven films.
  The same stores on the AVI's pictures give the video bullet's signs (`render_tick` below the tag on `CTRY`, `LAND` and `BALLOON`, above on four, SSIM within 0.0020 of the 2026-11-27 video table's), and the stream's `render_tick` SSIM is higher than the AVI's by +0.0035 to +0.0154 on all seven; the stream's frames also leave out the held run ends (3.0% to 5.7% of the run ends), which the next bullet separates.
  `reference-check --stream` equals the pinned page at offset 0 on 347 of 347 (`INTRO`), 103 of 103, 108 of 108, 112 of 112 and 339 of 339 (`BOMB`) pages, none on a held frame.
  The issue set no pass or fail bar for these figures.
  _Source: [the stream render-SSIM pairing on seven full-rate recordings](../1194_full-rate-video/journal.md#2026-11-28-the-stream-render-ssim-pairing-on-seven-full-rate-recordings)._
* **The AVI on the stream's unheld run ends** (`[Bounded Observation]`, the stream bullet's seven recordings, render tree and adapter; `video-derive pairing --drop-held` keeps the AVI's pictures and leaves out the run ends `stream.json` lists as held): on the same 884 to 7,327 frames per film, the stream's `render_tick` SSIM is above the AVI's on all seven films, by +0.0024 (`INTRO`) to +0.0161 (`LOCATION`) (`CTRY` +0.0069, `LAND` +0.0088, `BALLOON` +0.0084, `TRAINTNL` +0.0036, `BOMB` +0.0048), against +0.0035 to +0.0154 over the AVI control that keeps the held rows.
  Leaving the held rows out of the AVI pairing moves its `render_tick` SSIM by -0.0007 to +0.0012 and its tag SSIM by 0.0000 to +0.0021; `render_tick` against the tag keeps the control's sign on the AVI (below on `CTRY`, `LAND` and `BALLOON`, above on the other four), where the stream is above on all seven.
  The rule scores higher than the tag on 29.1% (`INTRO`) to 71.0% (`TRAINTNL`) of the frames where the ticks differ on the AVI, against 38.5% to 88.0% on the stream; offset 0 is the best offset on 44.5% to 74.6% of the AVI's frames and on 57.9% to 87.3% of the stream's.
  Leaving the held rows out moves the AVI's `render_tick` SSIM by 0.0007 or less on six films and by +0.0012 on `INTRO`, about a third of its +0.0035 gap to the stream, where the stream stays +0.0024 above; which property of the AVI's pictures lowers the score is not tested.
  The issue set no pass or fail bar for these figures.
  _Source: [the AVI on the stream's unheld run ends](../1194_full-rate-video/journal.md#2026-11-28-the-avi-on-the-streams-unheld-run-ends-beside-the-stream-and-the-control)._

**Lives in**: [`video-capture.md`](../../../research/playone-exe/video-capture.md).
