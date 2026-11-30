---
summary: "dosbox-automation 0.85.1 as capture emulator: frame-locked capture reading `film_tick` per frame at `DS = 0x0F46`, bit-identical `CTRY.FLM` runs with the demo archive, replays made to differ by sound samples in the archive, torn pages, DAC lag, the Lua instruction budget, and the stream's composed flag failing to predict a whole AVI frame."
sidebar_label: "Capture with dosbox-automation"
---
# `PLAYONE.EXE`: Capture with dosbox-automation (Frame-Locked Video)

[dosbox-automation](https://github.com/dosbox-automation/dosbox-automation/) 0.85.1, a DOSBox Staging fork with a REST and Lua API (GPL-2.0-or-later), is the capture emulator.
`stunt_reel/tac` drives it ([ADR 0025](../../docs/adr/0025-capture-runs-are-plans-not-sessions.md)): [`luagen.py`](../../python/stunt_reel/tac/luagen.py) writes the scripts, [`plan.py`](../../python/stunt_reel/tac/plan.py) runs the passes, [`framebuffer.py`](../../python/stunt_reel/tac/framebuffer.py) writes the capture.
The retired DOSBox-X harness: [`dosbox-x-legacy.md`](dosbox-x-legacy.md).
Measurements ran 2026-10-30 to 2026-11-28, the first rounds on one 16-core host.

---

## 1. What the Tool Offers

* **Install:** pinned in `mise.toml`; run `mise exec -- dosbox`.
* **Control:** REST on `127.0.0.1:<webserver_port>` with a bearer token (`DOSBOX_API_TOKEN`, 64 hex characters or it is discarded), and a Lua script on the emulation thread (`POST /api/v1/script/load`, `/start`, `GET /status`; results in `dosbox.output`).
* **Guest access:** REST `memory`, `cpu/state` and `io/port`; Lua `dosbox.mem_read[_word]`, `frame()` and `wait_frames(n)`.
* **Capture:** `dosbox.capture_start()` / `capture_stop()` records lossless ZMBV AVI, one video frame per emulated frame.
  The REST call takes only `mode` (`raw` or `rendered`); nothing drops the audio stream.
* **Absent:** the debugger (`debugger` is `false` in the OpenAPI document): no breakpoints, pause, step or hooks ([ADR 0034](../../docs/adr/0034-breakpoints-run-on-dosbox-x.md)).
* **`dosbox.debugmsg(s)` is a file sink** (`[Bounded Observation]`, `v0.85.1`): with the script loaded as `POST /script/load?debug=true` it appends `[F:<frame> T:<time>] debugmsg: <s>` to `<config dir>/logs/lua-debug-<time>-<script name>.log` and flushes per call (`<config dir>`: `$XDG_CONFIG_HOME/dosbox-automation` or `~/.config/dosbox-automation` on Linux, `%LOCALAPPDATA%\dosbox-automation` on Windows).
  The code has no size cap; a string is cut at its first NUL.
  500 lines of 128,000 characters (64 MB) arrived byte for byte and 500 `A000` pages ran in 1.2 s (content not checked; instruction count and peak heap not measured); the 16 MB Lua heap (100 held strings of 128,000 characters ran, 140 did not) limits what a script keeps, not what it writes.
  _Source: [debugmsg as a sink](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-27-debugmsg-as-a-sink-and-where-tears-fall)._
* **Mounts:** a mount under `Temp` or far from its conf is refused (`MOUNT: Blocked`): conf and mount sit together under the data root.

_Source: [first evaluation](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-first-evaluation), [scratch driver](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-scratch-driver), [whole-film video](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-31-video-capture)._

## 2. Frame-Locked Capture

A script starts capture and presses the dialog keys at fixed emulated frames (`dosbox.frame()` counts from boot), then reads guest memory per frame.

* **`DGROUP` is `DS = 0x0F46`** for `CTRY.FLM` and `INTRO.FLM` on the unpatched build, with DOSBox-X's offsets.
  `cpu/state` reports the running code's `DS` (`0x17C9` while `CS` is `0x0A19`, § 4.3), so scripts read `0x0F46:offset`. `[Bounded Observation]`
* **`CTRY.FLM` replays bit for bit with the demo's `.ALL`.**
  Nine runs at 8,000 cycles and 12, 16 and 24 runs started together gave identical video and tick logs, no dropped frames; three `INTRO.FLM` runs gave identical video (unpatched build, demo `.ALL`).
  With a Patch 3 `MAKEONE` archive, whose sound samples the demo's `.ALL` shortens (§ 4.4), two captures one after the other differed on 27 of 104 paired `CTRY.FLM` pages and 78 of 172 `INTRO.FLM` pages (2026-11-08, [`metric-bench.md`](../parity/metric-bench.md#221-recapture-noise-of-the-reference-films) § 2.2.1). `[Bounded Observation]`
* **Video frame *j* is emulated frame `capture_start_frame + j`**, at 70.087 Hz.
  The HUD timer (`film_tick / 50`, redrawn per render loop) trails the live tick by 0 to 3 ticks between render loops. `[Bounded Observation]`
* **Recorded RGB is the DAC**, each 6-bit component expanded as `round(x * 255 / 63)`, zero error on the indices checked.
  Two indices can share an RGB, so video does not always give the index plane: index scoring uses the page (§ 4.1). `[Bounded Observation]`

_Source: [first evaluation](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-first-evaluation), [follow-up](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-follow-up), [second round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-second-round)._

## 3. DOSBox-X Video for Comparison

* **The guest runs at another speed.**
  At 8,000 cycles dosbox-automation completes 424 render loops of `CTRY.FLM` to DOSBox-X's 369; at 7,000 the counts agree (370), yet none of 58 timer-aligned frames is byte-identical. `[Bounded Observation]`
* **DOSBox-X expands the DAC as `(v << 2) | (v >> 4)`**, one away from `round(v * 255 / 63)` at levels 11 to 15 and 48 to 52, read from its source, not measured. `[Supported Inference]`
* **Wider differences are mostly another instant** of `vault-ctry/frames/001`: index differences before the fade, another fade phase in it (96%); the page lags the clock by different ticks in each emulator. `[Bounded Observation]`

_Source: [first evaluation](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-first-evaluation), [second round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-second-round), [third round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-third-round), [fourth round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-fourth-round)._

## 4. Measurements

### 4.1 Guest Speed, Cores and Page Reads

* **Render loops scale with `cpu_cycles`** (`CTRY.FLM`, normal core): 318 at 6,000, 370 at 7,000, 424 at 8,000, 631 at 12,000, 827 at 16,000. `[Bounded Observation]`
* **At 8,000 cycles the dynamic core does not replay the normal core**: 417 loops, clocks a tick or two apart from frame 2067, pictures different from frame 1280. `[Bounded Observation]`
* **A page and working palette read in one Lua step see one instant**, since Lua blocks the emulation: `mem_read(0xA000, 0, 64000)` and `mem_read(0x0F46, 0x2768, 768)` (6-bit).
  The game draws straight into `A000`.
  The Lua heap limits a pass: 90 pages (about 11.5 MB of hex) failed with `not enough memory`, 40 work (`MAX_DUMPS`). `[Bounded Observation]`
* **A page can match no video frame**: of 97 `INTRO.FLM` pages, four palette races, ten mid-render reads (§ 4.5). `[Bounded Observation]`

_Source: [follow-up](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-follow-up), [second round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-second-round), [third round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-third-round), [fourth round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-fourth-round), [production harness](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-production-harness)._

### 4.2 No Render Counter in `DGROUP`

A per-frame diff of `DS:0000..FFFE` over 90 `CTRY.FLM` frames found no render counter: the one byte that stepped near the loop rate, `DS:0x578C`, is a cycling index.
A render-complete signal must come from the code.
`[Bounded Observation]` _Source: [third round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-third-round)._

### 4.3 The Render Path and Segments

`[Supported Inference]`, static, from the unpacked image.

* **`set_palette` (image `0x7B70`, vtable `DS:0x2252`) uploads the DAC in two retrace-gated 384-byte halves**: `call 7B79` waits for retrace and runs `rep outsb`, and its `ret` at `0x7B8E` (`0F17:0C5E`) returns into `0x7B79` for the second half.
  Whether DOSBox-X's `BP 0D51:0C5E` named them is open ([`dosbox-x-legacy.md`](dosbox-x-legacy.md)).
* **The `A000` update never waits for retrace.**
  Vtable entry `0x738C` swaps buffers `[22CA]`/`[22CC]`, diff-copies to `A000` (`0x73A8` to `0x73D6`), draws sprites, ends at `0x7417` (untried as a breakpoint).
* **`CS = 0x0A19` and `DS = 0x17C9` are the same image**, loaded at paragraph `0x1F5`: the VM code segment (image `0x8240`) and a second work segment of about 111 KB (image `0x15D40`) holding the anchor table and VM variables, set by `mov ax,15D4h` at image `0xB012`.
  `0x336B` and `0x430B` lie past the image end, DOS-allocated `[Hypothesis]`, holding the composed pages (§ 4.5).

_Source: [fourth round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-fourth-round), [torn pages](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-31-torn-pages)._

### 4.4 The Capture Profile and Replays

* **The render rate saturates near 45,000 cycles** (`CTRY.FLM`, normal core): new pages on 46% of frames at 7,000, 98% at 30,000, 99% from 35,000 to about 100,000, fewer above (`max`: 80% to 95%); wall time is constant. `[Bounded Observation]`
* **The `capture` profile, shared by `play`, is the dynamic core at 45,000 cycles**: the normal core's rate within about 1%, 0.22 to 0.24 of a host core against 0.39, own traces byte-identical.
  Dump passes run up to eight at once, each with its own `dosbox-<port>.conf`. `[Bounded Observation]`
* **Replays are not always identical.**
  Five `COUNT.FLM` traces gave four variants, a tick apart in 10 to 18 of 157 frames; `nosound` kept it, `sbtype = none` stopped the film.
  Each page carries its own pass's tick (§ 4.8). `[Bounded Observation]`
* **Sound samples in the archive make replays differ** (`[Bounded Observation]`): on Patch 3 `MAKEONE` archives, two `BALLOON.ALL` captures 0.1 s apart differed on 26 of 102 shared pages and agreed on 108 of 108 with the chunks in `0xC000`–`0xCFFF` cut to one byte; a `CTRY.ALL` pair one after the other differed on 27 of 111, and a pair cut the same way, 0.1 s apart, agreed on 121 of 121.
  The demo's `CTRY.ALL`, which shortens its samples and keeps music `0xC010` whole, agreed on 121 of 121 across three captures.
  On the unpatched build with a `MAKEONE` `COUNT.ALL`, ten `COUNT.FLM` traces with its 12-byte sample `0xC31E` stubbed were identical; ten with it kept gave five variants, never a different `film_tick`; the stub shifts the windows' ticks.
  That the 157-frame `COUNT.FLM` jitter above has this cause is `[Supported Inference]`: that harness was not rerun stubbed.
  Which chunk matters is not isolated; stubbing also changes the pictures (stubbed `BALLOON` differs from the with-sound reference on 66 of 96 pages), and `vault-location` replays nearly bit for bit with a sample-like chunk (open question 16).
  _Source: [sound samples](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-09-sound-samples-in-the-archive-and-the-stub), [COUNT.FLM stubbed](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-13-countflm-with-its-sound-sample-stubbed)._
* **Captures play the film with its sound samples stubbed** ([ADR 0043](../../docs/adr/0043-captures-play-with-the-archives-sound-samples-stubbed.md)): staging replaces each payload in `0xC000`–`0xCFFF` with the one byte `0x04`, the demo `CTRY.ALL`'s stub in `0xC302`; `--sound-samples kept` plays the archive as is, and `meta.json` records which.
  The range holds sample-like chunks (first byte `0x00` or `0x02`; the source of those under `0xC4` and `0xC5` is unchecked) and music (`03 'FORM'` under `0xC0` and `0xC1`, [`linking.md`](../makeone-exe/linking.md) § 5); the stub replaces both, so a stubbed capture is not what the demo archive plays. `[Bounded Observation]`
  With it a pair of captures of each of the seven reference films replayed page for page (2026-11-09); on 2026-11-28 six films' recaptures replayed their pins, and `LOCATION`'s took 59 of 745 pages 1 to 4 emulated frames later (a second recapture matched all 745) ([`metric-bench.md`](../parity/metric-bench.md#221-recapture-noise-of-the-reference-films) § 2.2.1).
  Not known: what the game does with the byte; a zero-length payload and a minimal well-formed sample were not tried.
  _Source: [sound samples](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-09-sound-samples-in-the-archive-and-the-stub)._
* **The mouse cursor is parked** below the 3D view by `dosbox.mouse_move(-2000, 2000)`, lighting no button; captures before 2026-10-31 show it at screen centre. `[Bounded Observation]`

_Source: [production harness](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-production-harness)._

### 4.5 Torn Pages and the DAC Lag

* **A page read in the frame callback can be torn** (`[Supported Inference]`): the `A000` update (§ 4.3) takes tens of thousands of cycles and a frame boundary can land inside it.
  The composed pages' segments are in `DS:0x22CA` and `0x22CC`, swapped every render; after a finished copy rows 0–191 of `A000` equal one, and a torn page takes its top rows from one and the rest from the other.
* **How often** (`[Bounded Observation]`, `capture` profile): 66 of 1,908 `CTRY.FLM` frames (4.1% of changed frames) and 127 of 5,384 `INTRO.FLM` frames (2.9%).
  Rate against cycles: open question 7.
* **The DAC lags the working palette** (`[Bounded Observation]`, one `CTRY.FLM` fade, five steps): with page *f* the DAC's low half is `W(f-1)` and its high half `W(f-2)`.
  An `INTRO.FLM` fade showed each step's mixed frame as low half new, high half previous in 180 of 180 samples.
* **The harness** skips torn frames and each palette step's two frames ([`plan.py`](../../python/stunt_reel/tac/plan.py)).
  `meta.json` counts `composed_matches`; zero, which `capture-ref` warns about, means wrong `composed_pages` offsets.
* **Skipping torn pages did not raise the score:** `vault-ctry/frames/005` SSIM 0.7800 against `004`'s 0.7808, `vault-intro/frames/005` 0.5444 against 0.5488.
  Why `INTRO.FLM` falls is open question 9. `[Bounded Observation]`

_Source: [torn pages](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-31-torn-pages), [fourth round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-fourth-round)._

### 4.6 Whole-Film Video Capture

`mise run capture-video` ([`video.py`](../../python/stunt_reel/tac/video.py)) logs both clocks every frame and the working palette when it changes, until the clock holds 30 frames.
Each finding below is `[Bounded Observation]` unless tagged otherwise.

* **The log.** One row per video frame in three films; the first four ticks precede recording.
  Row *i* is AVI frame *i* (`CTRY.FLM`: 1,197 of 1,200 `slot_clock` changes meet a changed picture at shift 0, 1,106 to 1,148 at shifts -3 to +3); `emu_frame`'s row is `emu_frame - capture_start_frame - 1`, `video_index` one above.
  It also reads the slot pass's clock and ticks word (`slot_clock`, `slot_ticks`; Patch 3's offsets inferred, ADR 0057), two optional `meta.json` columns; the whole-film fields (`video`, `emulator`, `layout`, `film_ticks`) are optional too, so version 1 stays.
  _Source: [the log, replay and pairing](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-27-whole-film-video-log-replay-and-pairing-on-the-video)._
* **Derived columns** (`mise run video-derive -- derive <film>`, local `derived.json`, never archived): `render_tick` by ADR 0057 per row and `palette_step` on each palette write's frame.
  No `finished` column: a frame before a `slot_clock` change can be torn (§ 4.5), the neighbour rule fails ([#1200 comment](https://github.com/neilsh/stunt-reel/issues/1200#issuecomment-7228756891)), and the stream's composed flag does not predict a whole frame (below).
* **Two recordings of one film are identical** (`CTRY.FLM` and `LOCATION.FLM`, one pair each, Patch 3, stubbed samples): equal `capture.avi` and `meta.json` bytes, slot columns included.
  `LOCATION.FLM` ends `hold` at 11,616 frames and 118 palette changes, and its AVI hash equals that of a recording made in another container.
  ADR 0043's replay was shown for frame pages only.
* **The video tears** (one recording per film, seven films, 1,875 pinned pages, rows 0..184): a page's RGB lies in the video at its row plus 0 on 1,122 pages and plus 1 on 731, elsewhere on 22.
  1,032 pages are exact, 503 split between two frames and 340 a band; none is explained by its palette alone (0 of 466 mismatched on `CTRY` and `LOCATION`).
  Per-film medians are 99.9747% (`CTRY`) to 100% pixel-equal, minima 87.99% (`TRAINTNL`) to 97.14% (`INTRO`).
  That a tear is a frame built from `A000` mid-copy (§ 4.5) is `[Supported Inference]` (how `capture_start` takes a frame was not read); below 640x480 `VGA_DrawSingleLine` draws one row per PIC event (`vga_draw.cpp`, `v0.85.1`, read), so a tear's row is where the copy meets the beam.
  On `CTRY.FLM` (121 pages: 31 exact, 28 split, 62 band) band pages start their unmatched rows at a median row 82.5, no start row holding more than 6 pages, and 22 of the 28 split pages differ only on the HUD timer rows (179 to 183).
  Neither video-only tear test tried works: row discontinuity is weak (ROC area 0.60; at its best threshold 21 of 90 torn frames caught, 1 of 31 whole ones flagged), and comparing a frame with its neighbours, in the form tried, separates nothing.
  The AVI is `zmbv` decoded as `bgr0`, not `pal8`.
  _Source: [the log, replay and pairing](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-27-whole-film-video-log-replay-and-pairing-on-the-video), [where tears fall](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-27-debugmsg-as-a-sink-and-where-tears-fall)._
* **`capture-video --stream` logs one composed picture a frame** through `debugmsg` as `p<f>:<flags>:<hex>` (the buffer `A000` equals, else the second), moved to `stream.log` beside `capture.avi`: 234.9 MB for `CTRY.FLM`'s 1,907 frames.
  On `CTRY` `capture.avi` is unchanged byte for byte and two stream recordings have equal payloads (`sha256_raw`); each pinned page (rows 0..184, none on a held frame) equals the logged picture at its own frame on all seven films (121 of 121 on `CTRY`, 745 of 745 on `LOCATION`), with the working palette equal on every `CTRY` and `LOCATION` page.
  That holds largely by construction: the harness keeps a page only when `A000` equals a composed buffer.
  On `CTRY` `A000` equals the second word's buffer on 1,786 frames, the first on 31, both on 5 and neither on 85; on those 85 neither buffer's picture appears whole in `A000` in the 4 frames before, and 107 of the second buffer's 1,623 distinct pictures never appear whole, so a buffer can be read mid-compose.
  A frame with flags 0 is therefore `held`: a consumer repeats the last picture with flags 1 to 3.
  Not measured: which word is the newest finished picture on every frame.
* **The stream's cost and segments.** The row costs about 49 more Lua instructions a frame (spin-counter estimate, one run), about 115 if all of the stream-off run's cost is per-frame, so one script holds about 8,700 to 17,800 frames.
  A Legion recording reported `LOCATION.FLM` (11,616 frames) out of instructions with `--stream` in one script while its stream-off recording fits; that failure was not reproduced here.
  `--stream-segment N` records the stream-off video first, then one emulator run per segment of at most N frames, consecutive segments sharing one frame, each skipping to its first frame with `wait_frames` and logging only the stream; the segments merge into one `stream.log`, refused unless each shared frame is byte-identical in both runs.
  `CTRY.FLM` in three segments of 700 gives the single pass's `capture.avi`, `meta.json` and stream `sha256_raw` byte for byte; `LOCATION.FLM` in two of at most 6,000 (frames 1276 to 7275 and 7275 to 12891) records to `hold` (713.7 MB raw, 608 held frames).
  A film of L frames in n segments plays about L (n + 3) / 2 emulated frames (`[Supported Inference]`, not timed).
  Not measured: the largest segment that fits, any film past 11,616 frames.
* **`mise run stream-encode`** turns `stream.log` into a lossless FFV1 `stream.mkv` (`CTRY`: 117.2 MB raw to 8.45 MB, decoding to the same SHA-256) with `stream.json` beside it listing the held frames.
* **`video-derive` reads the stream** (`reference-check --stream`, a `replay` hash comparison, `pairing --stream`, and `pairing --drop-held`, which scores the AVI on the run ends the stream does not hold), comparing pinned pages by palette index with the stream picture at `emu_frame + offset`.
* **The stream's composed flag does not predict a whole AVI frame** (seven films, one recording each): with an AVI frame whole when it equals a non-held stream picture of a frame in `f-2..f+1` and the flag is `f not in held`, P(whole | flag) is 0.3536 (`CTRY`, 577 of 1,632 flagged frames) to 0.6399 (`INTRO`) at rows 0..184 and 0.4179 to 0.7549 at rows 0..178.
* **ADR 0057's `render_tick` pairing on run ends** (last frame of each `slot_clock` run, lavapipe renders, mean SSIM against the tag): on the AVI +0.0054 to +0.0127 on `INTRO`, `BOMB`, `TRAINTNL` and `LOCATION`, -0.0005 to -0.0014 on `CTRY`, `LAND` and `BALLOON`; on the stream, held run ends left out, +0.0059 to +0.0308 on all seven.
  On those unheld run ends the stream's `render_tick` SSIM beats the AVI's on all seven, by +0.0024 (`INTRO`) to +0.0161 (`LOCATION`); dropping the held rows moves the AVI's by -0.0007 to +0.0012 (open question 20).
  Offset 0 is best on 46% to 75% of the AVI's frames (44.5% to 74.6% on its unheld run ends) and 57.9% to 87.3% of the stream's.
  Most shared `render_tick` keys of consecutive run ends name more than one picture on each film (on the stream 97% to 100% of them; on `CTRY` 256 of 256 against the video's 296 of 296), as `slot_ticks` varies within a run of one picture (393 of 578 `CTRY` runs), so on `CTRY` tears are not why a key fails.
  The stream's held frames are still left out of the key test.
  The issue set no pass or fail bar for these figures.
  _Source: [the stream, the whole check and the stream pairing](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-28-the-composed-buffer-stream-the-whole-check-and-the-stream-pairing), [pairing on the video](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-27-whole-film-video-log-replay-and-pairing-on-the-video)._

* **The ZMBV decoder** matched `ffmpeg -pix_fmt bgr0` byte for byte on all 1,907 frames of `vault-ctry/video/001` while it existed in `stunt-score`; #1133 deleted it, and the result is not reproducible from the tree.
* **Audio is stripped after the run** (`video_only`): `CTRY.FLM` 2.5 MB, `INTRO.FLM` 6.2 MB.
* **A long film runs out of Lua budget** (§ 4.7): `COL3-1.FLM` died near 24,500 frames, so `capture-video` covers films to about 5.5 minutes.
* **Sky colours are not unique in RGB**: an RGB sky mask mislabels 3.6% of pixels over 6,047 frames of 95 captures, touching the per-second scorer's IoU, not its SSIM.

_Source: [whole-film video](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-31-video-capture), [slot words in the row](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-27-location-with-the-slot-words-in-the-per-frame-row), [reference check, replay and pairing](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-27-reference-check-replay-and-the-pairing-rule-on-seven-full-rate-recordings)._

### 4.7 The Instruction Budget and Three Retail Archives

* **A script runs one million Lua instructions across yields.**
  `[Established]` from the source (`src/lua/lua_engine.{h,cpp}`, `DefaultInstructionLimit`); no REST parameter sets it.
  The old per-frame trace cost about 92 instructions on a composed frame and 723 on another: about 10,900 or 1,380 frames a script (`[Bounded Observation]`).
* **`capture-video`'s row with the slot words fits `LOCATION.FLM`** (`[Bounded Observation]`, two runs): 11,616 frames ended `hold` under the million, so the row costs under about 86 instructions per frame including boot.
  The Lua host reports no count, so [#1194's](https://github.com/neilsh/stunt-reel/issues/1194#issuecomment-7227024791) estimate of 0.6 to 0.7M for the film (`[Supported Inference]`) is unchecked.
* **Patch #3's `PLAYONE.EXE` stalls on the retail `NewPLAY` archives of `TOD.FLM` and `INTRO.FLM`** (`[Supported Inference]`, one run per pairing): `TOD.FLM`'s clock falls to 0 near tick 200, `INTRO.FLM` holds its title card, so the trace spends its budget waiting for a held clock.
  Changing only the executable or only the archive makes each play; the engine files did not matter on `TOD.FLM`.
  Compare `BIGMAN` in [`patch3.md` § 3](patch3.md#3-which-build-each-film-needs).
* **`LOCATION.FLM` failed on length** (`[Supported Inference]`): it plays, but its 8,266 ticks outlast one per-frame trace; it captures on § 4.8's passes.
* **Build choice** (`[Established]` from the code): [`staging._engine_root`](../../python/stunt_reel/tac/staging.py) uses a film's own `PLAYONE.EXE`, and [`capture_run`](../../python/stunt_reel/capture_run.py) retries a stalled patch3 capture on the unpatched build.
  `meta.json` records `playone_build` and `playone_sha256` ([`playone.layout_for`](../../python/stunt_reel/tac/playone.py)).

_Source: [instruction budget](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-11-01-instruction-budget), [slot words in the row](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-27-location-with-the-slot-words-in-the-per-frame-row), [archive, engine files or build](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-11-01-archive-or-build)._

### 4.8 Clock and Window Passes

* **The budget stopped every long capture** (`[Bounded Observation]`, five films, 11,060 to 20,825 ticks). 209 of 529 distinct corpus films outlast the about 7,800 ticks one per-frame trace held.
* **Composed or torn** (`[Bounded Observation]`, four captures' meta): composed matches plus torn frames cover almost every traced frame, so "usable only when composed" rejects nearly what the 24-band tear test does.
* **Two passes cost per kept frame** ([`plan.run_stride_plan`](../../python/stunt_reel/tac/plan.py)).
  The clock pass reads only the film clock every 6 frames (`CLOCK_EVERY`); one window opens after the last sample below each stride goal; window passes, up to 40 windows each and eight at a time, dump the first frame at or past the goal that is changed, composed and outside a palette step.
  The dense trace stays for the light probe.
* **Drift between boots reached 5 ticks on `Act1.flm`** (`[Bounded Observation]`): 217 of 1,363 windows were more than 2 ticks off the clock pass, at most 5.
  A window labels its page with its own clock; a pass fails only past `MAX_WINDOW_SKEW_TICKS`.
* **Cost** (`[Bounded Observation]`): `Act1.flm` captured 1,341 frames, ticks 12 to 14,994, in 21 minutes (35 passes).
  Each pass runs in real time to its last window, so a 2,000-frame film should exceed 30 minutes (`[Supported Inference]`); the batch's capture timeout is 3,600 s.

_Source: [clock and window passes](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-11-01-window-passes)._

## 5. HUD Timer Glyphs

`CTRY.FLM`'s HUD timer, `MM:SS.cc` in 3x5 digits at rows 179 to 183, decodes from video by a glyph table.
Its six digit cells start at columns 1, 5, 11, 15, 21 and 25, with the colon and dot between them, so the timer spans columns 1 to 27.
_Source: [scratch driver](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-scratch-driver)._

---

## Ruled out

* A wall-clock start: one run in three began a frame late ([first evaluation](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-first-evaluation)).
* A frame-for-frame match with DOSBox-X video: no timer-aligned pair is byte-identical ([second round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-second-round)).
* The dynamic core as a drop-in for the normal core at 8,000 cycles ([second round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-second-round)).
* A palette change at frame 2400: a one-frame offset in the HUD rows ([second round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-second-round)).
* REST port reads of the DAC per scored frame: 5.75 s per palette, not frame-locked ([second round](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-second-round)).
* `Ctrl+Alt+F5` and `F11+I` through `SendInput` to start DOSBox-X video ([first evaluation](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-first-evaluation)).
* A cheaper tear test as the fix for the `TOD.FLM`/`INTRO.FLM` stalls ([instruction budget](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-11-01-instruction-budget)).
* A harness change since the `vault-intro` captures ([instruction budget](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-11-01-instruction-budget)).
* The archive alone as the cause of the two stalls, or the engine files as `TOD.FLM`'s ([archive, engine files or build](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-11-01-archive-or-build)).
* `LOCATION.FLM`'s archive or build as its cause ([archive, engine files or build](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-11-01-archive-or-build)).
* The Patch 3 build, the window-pass harness, or a still scene as the cause of differing replays: unpatched builds also differ (`BALLOON` 24 of 101 pages, `BOMB` 110 of 292), the demo `CTRY.ALL` replays identically under the current harness on either build, and `vault-location` moves more than the short films ([what does not make recaptures differ](../../work/2026-11/305_recapture-noise/journal.md#2026-11-09-what-does-not-make-recaptures-differ), [sound samples](../../work/2026-11/305_recapture-noise/journal.md#2026-11-09-sound-samples-in-the-archive-make-replays-differ)).
* Matching a page to the render tick it agrees with best: our render agrees too loosely to resolve one tick from the next ([what does not make recaptures differ](../../work/2026-11/305_recapture-noise/journal.md#2026-11-09-what-does-not-make-recaptures-differ)).
* A palette (DAC lag) difference alone as why a page is no video frame: on each of 466 mismatched `CTRY` and `LOCATION` pages some index shows two video colours ([reference check](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-27-reference-check-replay-and-the-pairing-rule-on-seven-full-rate-recordings)).
* The frame before a `slot_clock` change as a finished picture unchecked: the neighbour test failed on a `CTRY` window ([#1200 comment](https://github.com/neilsh/stunt-reel/issues/1200#issuecomment-7228756891)).
* The stream's per-frame `A000` composed flag as a predictor of a whole AVI frame: P(whole | flag) 0.3536 to 0.7549 on seven films (§ 4.6) ([whole check](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-28-does-the-streams-composed-flag-predict-a-whole-avi-frame)).
* A relaunch loop as why a `THE.FLM` capture (`--max-frames 1200`) stopped after 20 minutes with no frame and no output (`[Hypothesis]`: its log is gone): the same command finished on 2026-11-20 in 1,004 s with 1,192 frames over 30 window passes, and `capture-ref` prints no per-pass progress line and writes the frames only at the end (§ 4.8) ([THE.FLM](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-20-a-theflm-capture-that-stopped-with-no-output)).
* Fixed strip-boundary rows as where the video tears (§ 4.6) ([where tears fall, and debugmsg as a sink](../../work/2026-11/1211_torn-video/journal.md#2026-11-27-where-tears-fall-and-debugmsg-as-a-sink)).
* `nosound = true` to make `COUNT.FLM` repeat: three variants in four runs ([production harness](../../work/2026-11/distill-capture-dosbox-automation/journal.md#2026-10-30-production-harness)).

## Open questions

1. What leaves 653, 489 and 1,082 pixels at DOSBox-X ticks 220, 495 and 660 with no exact dosbox-automation page (§ 3)?
   Is it a sub-tick state, a tear, or DOSBox-X variance?
   Capture two DOSBox-X runs of the same film to measure its own variance first.
2. Does a breakpoint at image `0x7417` (end of the `A000` diff-copy) give a whole page?
   It was read from the listing, not tried (§ 4.3).
3. Does an `INTRO.FLM` fade (frames 6140–6400), or a second cycle count, show the one-frame and two-frame DAC lag of § 4.5?
4. What else lives in the `DS = 0x15D4` segment (image `0x15D40` onward) that deserves a [`memory-map-vm.md`](memory-map-vm.md) entry, and what are the other relocated segment words `0x1DE7`, `0x1DEA` and `0x20F6`?
5. Likely answered (`[Supported Inference]`): `COUNT.FLM`'s sound sample (§ 4.4); the three fallback setups were not needed.
6. Do the patched `PLAYONE.EXE` (Patch #3) and its `DS`, film clock and working-palette offsets match the unpatched build's, and which films need which build?
7. Does the torn rate scale as 1/cycles (§ 4.5)?
   A trace at 7,000 cycles should show about six times the rate at 45,000.
8. Do other films double-buffer through `DS:0x22CA` and `0x22CC`?
   A film that does not would read as never torn; `torn_frames` per film in a batch survey would show it.
9. Why does `vault-intro/frames/005`, with torn pages replaced by their clean neighbours, score 0.0044 SSIM below `004` (§ 4.5)?
   Scoring the ten `004` picks that were torn against their `005` replacements, tick by tick, would show whether the tear or the render dominates.
10. What in the retail `NewPLAY` archives of `TOD.FLM` and `INTRO.FLM` stalls the patched `PLAYONE.EXE` (§ 4.7), which `MAKEONE` built them, and what does the patched build do at the stall?
    The retail `TOD.ALL` is 140,260 bytes and the patched `MAKEONE`'s 49,732, so a resource-by-resource diff would show the first; after the stall the working palette at `0x20EE` reads values above 63.
11. Answered for `TOD.FLM` and `INTRO.FLM`: a stalled film needs a playing pairing (§ 4.7), not an end test that would turn a stall into a valid-looking capture of the wrong picture.
12. Which other `NewPLAY` films stall on the patched build?
    Five played on it in the batch (`CTRY`, `HIGHWAYS`, `SPLANES`, `BALLOON`, `TRAINTNL`); the rest were not surveyed on both builds.
13. Should a film whose clock already runs at the clock pass's first sample keep its first goal?
    `Act1.flm`'s (tick 1) was left out, so its capture starts at tick 12.
14. Is drift between boots (§ 4.8, up to 5 ticks on `Act1.flm`) a property of film length, the film, or host load?
    Two clock passes of one film, alone and under `--jobs 3`, would tell.
15. Do two pages labelled with one `film_tick` show the same moment?
    Answered on CTRY by the slot words, on one unpatched, sound-stubbed capture each of its own and #348's padded archive ([`film-load.md`](film-load.md) § 5): where their `slot_clock - slot_ticks` agree, and not otherwise; the HUD clock does not date a page.
    Open on films captured before the words were logged: on LOCATION a stubbed Patch 3 reference is index-identical with captures of other settings at 277 to 406 of 625 to 645 shared tags (a stubbed repeat: 745 of 745), and on `vault-balloon` tick 265 a reference and a recapture page agree best with renders 3 ticks apart.
    Matching pages to render ticks cannot settle it at today's render fidelity (Ruled out).
    _Source: [pages with one tag](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-23-pages-with-one-tag-and-sound-playback)._
16. Why does `vault-location` replay nearly bit for bit when its archive holds a sample-like chunk (`0xC447`) and six music chunks (§ 4.4)?
    The film may never play `0xC447`; its `0x9C` cues are not checked.
17. How does sound playback move the picture (§ 4.4): the render loop's pacing, the tick a page's render starts from, or something else?
    A page captured without samples does not show its labelled tick measurably more often on LOCATION (one capture per setting: an off-lag best render offset on 168 of 732 frames stubbed and 172 of 733 with sound on Patch 3, 161 of 732 and 162 of 732 unpatched).
    _Source: [sound playback](../../work/2026-11/distill-capture-dosbox-automation-2/journal.md#2026-11-23-pages-with-one-tag-and-sound-playback)._
18. Likely answered (`[Supported Inference]`): `vault-location`'s 2 to 3 differing pages per with-sound pair came from its sound-range chunks; a stubbed pair agreed on 745 of 745.
19. Is the last frame of a `slot_clock` run a whole picture?
    Not settled: the composed-flag check (§ 4.6) covered every row, not run ends apart.
    _Source: [whole check](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-28-does-the-streams-composed-flag-predict-a-whole-avi-frame)._
20. Which property of the AVI's pictures scores the `render_tick` pairing below the stream's (§ 4.6)?
    Not mainly the held run ends; nothing else was tested.
    _Source: [the AVI on the stream's unheld run ends](../../work/2026-11/1194_full-rate-video/journal.md#2026-11-28-the-avi-on-the-streams-unheld-run-ends-beside-the-stream-and-the-control)._
