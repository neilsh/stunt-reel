# Journal: full-rate video captures

## 2026-11-27: LOCATION with the slot words in the per-frame row

**Question.** Does `capture-video` still finish `LOCATION.FLM` (previous row: `end` `hold` at 11,616 frames) when the row also reads `slot_clock` and `slot_ticks`, against the emulator's one-million-instruction Lua budget (`capture-dosbox-automation.md` § 4.7)?

**Method.** `main` at `d21e5cd` plus the change in #1198, Patch 3 build, the reference `.ALL` pinned in `references.toml`, stubbed samples, `capture` profile (`core = dynamic`, `cpu_cycles = 45000`), dosbox-automation 0.85.1 in a cloud session.
The row read `film_tick`, `global_tick`, `slot_clock` and `slot_ticks` (`DS:0x421C`, `0x1C3E`, `0x4220`, `0x1C62`; the last two inferred, ADR 0057) every frame.
Two runs of `mise run capture-video -- --film corpus/stuntisl/VAULT/LOCATION.FLM --out <dir>`: the first with `meta.json` carrying the slot columns only, the second with the whole-film fields too.

**Result.**

| Run | `end` | Frames | Palette changes | `capture.avi` | `meta.json` | Whole task |
|---|---|---|---|---|---|---|
| 1 | hold | 11,616 | 118 | 19,996,314 B | 2,622,322 B | 334 s (its first build) |
| 2 | hold | 11,616 | 118 | 19,996,314 B | 2,622,941 B | 185 s |

* Both runs finished before the budget ran out, so the row costs under about 86 instructions per frame, the million divided by 11,616 frames, boot and tail included.
  The count itself is not exposed, so the 0.6 to 0.7M estimate ([#1194 budget check](https://github.com/neilsh/stunt-reel/issues/1194#issuecomment-7227024791)) stands unmeasured.
* The two runs' `capture.avi` share one SHA-256 (`16f37fb3980c1b98a0fa2cf3d28bfb22c4a6fcacb250a568ab23a63f0df656ad`), and their `log` and `palettes` objects (`frame`, `film_tick`, `global_tick`, `slot_clock`, `slot_ticks`) are equal.
* `slot_ticks` runs 0 to 2 in the log; `slot_clock` runs 3 to 8,266 with 7,897 distinct values.
* The previous row's `capture.avi` was 19,996,314 bytes (issue #1194, 2026-11-27 comment), the same length as both runs here.
* `meta.json` pretty-printed at indent 2 grew from 2.38 MB to 2.62 MB with the two columns.
* Run 2's `meta.json` validates against the regenerated `video.schema.json` (`jsonschema`), loads in `load_video_capture` (Python) and reads and validates as `VideoCapture` in `stunt-parity`.

**Verdict.** Adopted: the per-frame slot columns stay, and the change-only `slot` log the issue held in reserve is not needed for LOCATION.

**Lives in.** [`capture-dosbox-automation.md` § 4.6 and § 4.7](../../../research/playone-exe/capture-dosbox-automation.md).

## 2026-11-27: Reference check, replay and the pairing rule on seven full-rate recordings

**Question.** (1) Does a recording replay identically? (2) How do the pinned frame captures' pages compare with the video? (3) Does ADR 0057's pairing rule hold on full-rate video frames, which the plan validated only on kept pages?

**Method.** `main` at `9efc5dd` plus #1200's change, a cloud session, Patch 3, the reference `.ALL`s (each recording's `film.all_sha256` equals its `references.toml` row's), stubbed samples, `capture` profile, dosbox-automation 0.85.1.
One `mise run capture-video -- --film <flm> --out <dir>` per film, nothing uploaded, a second recording of `CTRY` and of `LOCATION`.
`mise run video-derive -- reference-check <film> --dir <dir>` against the film's pinned `captures/<slug>/frames` (the `references.toml` digest).
Each page's indices go through its own palette to RGB, rows 0..184 are compared with the video frame at `emu_frame - capture_start_frame - 1 + offset`, offsets -8..+8, the best frame taking the page, ties to the offset nearest zero.
A page that no frame equals is a `split` when each of its rows equals that row of some video frame in `-2..+4` of the paired frame (the journal's rule of 2026-10-30), else a `band`.
`mise run video-derive -- pairing --dir <dir> --render <store>` against a store of the film's ticks `1..last` rendered on lavapipe (`render_film`, `--at-ticks`, software adapter) at this tree's `crates/`, SSIM of the luma over rows 0..184 with `bench/ssim.py`'s 11x11 windows at stride 8, no overlay mask.
Frames are the last frame of each run of one `slot_clock` value (a run end), minus those in the two frames after a palette write, which the DAC may show in a lagged palette (`capture-dosbox-automation.md` § 4.5).
That a run end is a whole picture was not established (a video frame can be torn between two buffers), so the figures describe run ends, not finished frames.
The palette check (a page's index to video colour mapping, per page), the first-row against last-row comparison, the alignment counts and the key-sharing counts came from one-off scripts that are not committed; the offset, class and pairing figures come from `video-derive`.
Control: the same render store scores the pinned pages' own `render_tick` against their tag (CTRY 0.9509 against 0.9493, LOCATION 0.9205 against 0.9016), the ADR's gain.

**Replay.**

| Film | Recordings | `capture.avi` | `meta.json` |
|---|---|---|---|
| CTRY | 2 in one session | identical, 2,532,660 B, sha256 `e1e8cd339069ee1f53afc17822a2e291e6c7d3e80239016c2efbad79d717827a` | identical, 1,291,880 B |
| LOCATION | 2 in one session | identical, 19,996,314 B, sha256 `16f37fb3980c1b98a0fa2cf3d28bfb22c4a6fcacb250a568ab23a63f0df656ad` | identical |

The LOCATION hash equals the one of the 2026-11-27 slot-word entry above, made in another container.

**Alignment.** Log row *i* is AVI frame *i*: over CTRY, a `slot_clock` change at row *i* coincides with a changed picture at AVI frame *i* + *s* in 1,197 of 1,200 changes at *s* = 0, and 1,106 to 1,148 at the other six shifts from -3 to +3 (`slot_clock` change rows 1,200; picture changes 1,750 to 1,756).
The row of `emu_frame` is `emu_frame - capture_start_frame - 1` (the first row is frame `capture_start_frame + 1`), so `VideoCapture.video_index` runs one above the AVI index of the same frame.

**Reference check.** Counts of pages by their best offset:

| Film | Pages | -5 or less | -2..-1 | 0 | +1 | +2 or more | Median pixel-equal | Min | Exact | Split | Band |
|---|---|---|---|---|---|---|---|---|---|---|---|
| CTRY | 121 | 1 | 0 | 57 | 63 | 0 | 99.9747% | 95.98% | 31 | 28 | 62 |
| INTRO | 347 | 0 | 0 | 272 | 75 | 0 | 100% | 97.14% | 235 | 62 | 50 |
| LAND | 103 | 0 | 0 | 37 | 66 | 0 | 99.9949% | 93.55% | 46 | 39 | 18 |
| BALLOON | 108 | 0 | 0 | 64 | 44 | 0 | 100% | 97.08% | 65 | 29 | 14 |
| TRAINTNL | 112 | 0 | 0 | 63 | 49 | 0 | 99.9992% | 87.99% | 56 | 44 | 12 |
| BOMB | 339 | 0 | 0 | 204 | 132 | 3 | 100% | 96.53% | 230 | 94 | 15 |
| LOCATION | 745 | 2 | 5 | 425 | 302 | 11 | 99.9983% | 90.86% | 369 | 207 | 169 |

Exact, split and band sum to the pages in every row.
`CTRY`'s offsets are the plan's baseline (0 on 63, -1 on 57) in the plan's base, which is one higher than this one; its median, minimum and 31 exact pages repeat.
Every page's video frame lies inside the `-8..+8` window (0 skipped).
Of the mismatched pages, no page is explained by a palette alone: for each of the 90 mismatched CTRY pages and 376 LOCATION pages some palette index shows two video colours on one page, which a palette (DAC lag) difference alone would not give ([#1200's comment 7228671938](https://github.com/neilsh/stunt-reel/issues/1200#issuecomment-7228671938) reached the same for CTRY with the working palette log).

**Pairing rule on run ends.** Frames compared, then the best offset of the `render_tick` pairing, mean SSIM with the `render_tick` pairing and with the tag, and the frames where the two ticks differ and the rule scores higher:

| Film | Compared | Best offset 0 | -1 | SSIM `render_tick` | SSIM tag | Rule higher where ticks differ |
|---|---|---|---|---|---|---|
| CTRY | 1,099 | 544 | 437 | 0.9427 | 0.9441 | 161 of 441 |
| INTRO | 3,563 | 2,665 | 359 | 0.9528 | 0.9443 | 668 of 2,156 |
| LAND | 914 | 418 | 358 | 0.9318 | 0.9323 | 151 of 386 |
| BALLOON | 1,161 | 542 | 287 | 0.9060 | 0.9074 | 261 of 522 |
| TRAINTNL | 1,194 | 579 | 229 | 0.9186 | 0.9132 | 352 of 496 |
| BOMB | 3,603 | 2,314 | 639 | 0.9248 | 0.9166 | 1,079 of 1,916 |
| LOCATION | 7,774 | 5,148 | 2,219 | 0.9050 | 0.8923 | 2,309 of 3,923 |

* `render_tick` scores above the tag on four films (+0.0054 to +0.0127) and below it on three (-0.0005 to -0.0014).
* A key naming two pictures: on CTRY the pairs of consecutive run ends that share one `render_tick` all differ in picture (296 of 296 shared keys, 592 of 1,100 frames), against 180 of 180 shared tags (360 frames).
  The other films' shared `render_tick` keys that name more than one picture, in frames of the compared run ends: INTRO 1,016, LAND 320, BALLOON 570, TRAINTNL 558, BOMB 1,222, LOCATION 3,292.
* `slot_ticks` is not constant in a run: of the runs of two or more frames, it varies in 393 of 578 (CTRY), 315 of 527 (LAND), 424 of 497 (BALLOON), 315 of 471 (TRAINTNL), 991 of 1,506 (BOMB), 1,058 of 1,601 (INTRO) and 2,455 of 3,533 (LOCATION).
  The commonest CTRY pattern in a two-frame run is 1 then 0 (386 runs).
* Taking the words from the first row of each run instead of its last scored below the last row on six films (CTRY above by 0.0009).

Compared counts are frames with all seven render offsets in the store (CTRY 1,099); the key-sharing counts (CTRY 592 of 1,100 frames) are over every kept run end (1,100), whether or not a render exists.

**Verdict.** Adopted for the code: `derived.json` keeps `render_tick` per row by the ADR's rule, `finished` is left out, and `palette_step` marks the write frame.
The rule's gain over the tag holds on run ends for four of seven films and is below it by at most 0.0014 on three, so it is not refuted; whether run ends are whole pictures is the open part.

**Lives in.** [`capture-dosbox-automation.md` § 4.6](../../../research/playone-exe/capture-dosbox-automation.md#46-whole-film-video-capture).

## 2026-11-28: Does the stream's composed flag predict a whole AVI frame?

**Question.** The issue's revised step proposed using the stream's per-frame `A000` composed flag (`f not in stream.json`'s `held`) as the `finished` column.
Does that flag at a log row predict that the row's AVI frame is one whole composed picture?

**Method.** `origin/main` at `f72028ff` (this branch's merge base) plus the tree committed as `fb9941a4` (`python/stunt_reel/video_check.py`, `mise run video-derive -- whole`), one recording per film from the local data root (`captures-video/vault-<film>/capture.avi` and `stream.mkv`).
`CTRY`'s `capture.avi` sha256 is `e1e8cd339069ee1f53afc17822a2e291e6c7d3e80239016c2efbad79d717827a`, the recording the 2026-11-27 entry measured.
For each log row *i* at emulated frame *f*, outside the palette write's own frame and the two after it (`PALETTE_LAG_FRAMES`), the flag is `f not in held`; the AVI frame's rows are *whole* when they equal a stream picture of a frame in `f-2..f+1` that is not held, mapped through the working palette at *f*, the offsets tried in the order `0, +1, -1, +2`.
Rows 0..184 and 0..178 were both checked; the raw command output is [`whole.txt`](whole.txt).
The per-frame window below is `whole_check(directory, capture, rows=(0, 178)).detail` rows 300 to 317.

**Result.** Rows 0..184:

| Film | Compared | Flagged | Whole | Offset 0 | +1 | Flag whole | Flag not whole | Unflagged whole | P(whole \| flag) | P(flag \| whole) |
|---|---|---|---|---|---|---|---|---|---|---|
| CTRY | 1,716 | 1,632 | 577 | 564 | 13 | 577 | 1,055 | 0 | 0.3536 | 1.0000 |
| INTRO | 5,188 | 5,051 | 3,280 | 3,107 | 173 | 3,232 | 1,819 | 48 | 0.6399 | 0.9854 |
| LAND | 1,427 | 1,392 | 665 | 561 | 104 | 665 | 727 | 0 | 0.4777 | 1.0000 |
| BALLOON | 1,692 | 1,605 | 767 | 735 | 32 | 766 | 839 | 1 | 0.4773 | 0.9987 |
| TRAINTNL | 1,765 | 1,704 | 829 | 696 | 133 | 783 | 921 | 46 | 0.4595 | 0.9445 |
| BOMB | 5,251 | 5,112 | 3,338 | 2,975 | 363 | 3,256 | 1,856 | 82 | 0.6369 | 0.9754 |
| LOCATION | 11,309 | 10,701 | 4,737 | 4,237 | 500 | 4,566 | 6,135 | 171 | 0.4267 | 0.9639 |

Rows 0..178:

| Film | Compared | Flagged | Whole | Offset 0 | +1 | Other | Flag whole | Flag not whole | Unflagged whole | P(whole \| flag) | P(flag \| whole) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| CTRY | 1,716 | 1,632 | 707 | 598 | 109 | 0 | 682 | 950 | 25 | 0.4179 | 0.9646 |
| INTRO | 5,188 | 5,051 | 3,602 | 3,169 | 433 | 0 | 3,530 | 1,521 | 72 | 0.6989 | 0.9800 |
| LAND | 1,427 | 1,392 | 979 | 600 | 379 | 0 | 945 | 447 | 34 | 0.6789 | 0.9653 |
| BALLOON | 1,692 | 1,605 | 1,007 | 789 | 218 | 0 | 945 | 660 | 62 | 0.5888 | 0.9384 |
| TRAINTNL | 1,765 | 1,704 | 944 | 722 | 222 | 0 | 892 | 812 | 52 | 0.5235 | 0.9449 |
| BOMB | 5,251 | 5,112 | 3,981 | 3,144 | 836 | 1 at +2 | 3,859 | 1,253 | 122 | 0.7549 | 0.9694 |
| LOCATION | 11,309 | 10,701 | 6,034 | 4,506 | 1,526 | 2 at +2 | 5,578 | 5,123 | 456 | 0.5213 | 0.9244 |

* The decided pass bar (D1) was `P(whole | flag) >= 0.99` on `CTRY` at rows 0..184 and no flagged-but-not-whole frame on the 18-frame window below.
  `CTRY` measures 0.3536 at 0..184 and 0.4179 at 0..178, so the bar fails by a wide margin.
* No film reaches 0.99 at either row range; the highest is `BOMB` at 0.7549 (rows 0..178).
  The flag is therefore not a predictor of a whole AVI frame on any of the seven recordings.
* The composed flag is not the same as "a new picture is on screen": at 0..184 the unflagged rows (held frames) include whole frames in every film but `CTRY` and `LAND`, which have none there (25 and 34 at 0..178).
* [Comment 3](https://github.com/neilsh/stunt-reel/issues/1200#issuecomment-7228756891)'s 18-frame window at rows 0..178 (AVI indices 300 to 317, emulated frames 1576 to 1593; `capture_start_frame` 1275 puts row 0 at frame 1276):

| AVI row | Emulated frame | Flag | Matched offset |
|---|---|---|---|
| 300 | 1,576 | 1 | +1 |
| 301 | 1,577 | 1 | none |
| 302 | 1,578 | 1 | none |
| 303 | 1,579 | 1 | none |
| 304 | 1,580 | 1 | +1 |
| 305 | 1,581 | 1 | none |
| 306 | 1,582 | 1 | 0 |
| 307 | 1,583 | 1 | none |
| 308 | 1,584 | 1 | none |
| 309 | 1,585 | 1 | none |
| 310 | 1,586 | 1 | 0 |
| 311 | 1,587 | 1 | none |
| 312 | 1,588 | 1 | none |
| 313 | 1,589 | 1 | 0 |
| 314 | 1,590 | 1 | none |
| 315 | 1,591 | 1 | none |
| 316 | 1,592 | 0 | none |
| 317 | 1,593 | 1 | none |

  Five of the 18 are whole, and 12 flagged frames are not (17 flagged, five whole), so the window has 12 false positives.
  Comment 3 reported 8 finished of 18 by comparing the AVI frames with both composed buffers under the logged palette; this check has one stream picture per frame and accepts a picture from `f-2..f+1`, so the two counts measure different things.
  The table takes the AVI index as Comment 3's video frame; Comment 3 pairs its video frame 300 with emulated frame 1575, which is AVI index 299 here (`video_index` is one above the row), so Comment 3's 18 frames at 299..316 give 6 whole and 11 flagged-not-whole.
  The one-frame shift does not change the verdict.
* The `0..184` offset histogram has only 0 and +1; at `0..178` `BOMB` (1 row) and `LOCATION` (2 rows) also match two frames back.

**Verdict.** Rejected: the stream's composed flag does not predict a whole AVI frame, so `derived.json` gains no `finished` column and `stream.json`'s `held` list stays the signal for a consumer that repeats the last unheld picture.
The render-SSIM half of the pairing check on the stream, and the other six films' key counts, remain unmeasured for #1200.

**Lives in.** [`capture-dosbox-automation.md` § 4.6](../../../research/playone-exe/capture-dosbox-automation.md#46-whole-film-video-capture).

## 2026-11-28: The stream render-SSIM pairing on seven full-rate recordings

**Question.** On the stream's pictures (held run-end rows left out), does ADR 0057's `render_tick` key still name more than one picture, and does it score above the slot tag against a full-tick lavapipe render, film by film?
Issue #1267, the pairing half of the approved plan's step 6 and decision D4 on #1200 ([#1274](https://github.com/neilsh/stunt-reel/pull/1274) did the whole-check half).

**Method.**
Tree: `main` at `bbab7d2a`, cloned into a WSL 2 Ubuntu 24.04 worktree on the Linux filesystem, release `stuntreel` built there (`cargo build --release -p stunt-cli`), no code change.
Adapter: every store's `render.json` records `llvmpipe (LLVM 20.1.2, 256 bits)`, class `cpu`, from Ubuntu's `mesa-vulkan-drivers` 25.2.8-0ubuntu0.24.04.5, the adapter `expected/lavapipe.toml` pins ([`render-on-lavapipe.md` § 5](../../../docs/howto/render-on-lavapipe.md#5-render-the-canonical-lavapipe-under-wsl)).
`ffmpeg` 6.1.1 (apt, Ubuntu 24.04) decodes `stream.mkv`.
Inputs: the seven recordings of `<data root>/captures-video/vault-<film>/` (`capture.avi`, `meta.json`, `stream.mkv`, `stream.json`), copied from the Windows data root to the WSL one; `CTRY`'s and `LOCATION`'s `capture.avi` equal the hashes of the 2026-11-27 entries above.

| Film | `capture.avi` sha256 (first 12) | `meta.json` sha256 (first 12) | `stream.json` sha256 (first 12) |
|---|---|---|---|
| CTRY | `e1e8cd339069` | `6a682bd2c427` | `d40f1c847423` |
| INTRO | `f1b7291e40e1` | `abedc5144fda` | `6559ea4eb3fa` |
| LAND | `58bd23555b33` | `7f07fb17d3e2` | `8f5041bff79b` |
| BALLOON | `498226c178f5` | `163ba49311fb` | `9944d26d10cc` |
| TRAINTNL | `5ed9bfb6b4ec` | `e1ff8952894b` | `cb0a2aa38006` |
| BOMB | `f1aa455cd6fb` | `a3c4bf6fe119` | `3734ae4b7db9` |
| LOCATION | `16f37fb3980c` | `d7612212d8b8` | `fa721d9384b1` |

Per film, the render was the plan's step 6 command, with the film's pinned `.FLM` and `.ALL` and the `SIDATA` resolved by `parity_pipeline.reference_job` and `all_archive.resolve_all` (a one-off script, not committed), and no `--tick-range`, so ticks `0..=total_ticks`; then the pairing, run through `mise exec -- uv run python python/scripts/video_derive.py` (the script `mise run video-derive` runs) with `STUNT_DATA_ROOT` at the WSL data root:

```bash
stuntreel --headless <flm> --all <all> --sidata <SIDATA> --out-dir <store> \
  --width 320 --height 200 --viewport-rows 185 --software-only --workers 8
video_derive.py pairing <film> --stream --render <store>
```

The store was deleted after each film's pairing.
Stores held 1,343 ticks (`CTRY`, 0 to 1,342), 3,823 (`INTRO`), 1,137 (`LAND`), 1,193 (`BALLOON`), 1,244 (`TRAINTNL`), 3,731 (`BOMB`) and 8,267 (`LOCATION`), took 2 to 19 s to render on eight workers and were 4 to 45 MB.
The pairing's other settings are the command's defaults: key row last, SSIM of the luma over rows 0..184 with `bench/ssim.py`'s 11x11 windows at stride 8, no overlay mask, run ends inside a palette write's two-frame lag window left out, and, with `--stream`, run ends on a held frame left out and the AVI not decoded.
*Control:* each store also went through `pairing <film> --render <store>` without `--stream` (the AVI's pictures), to put the stream beside the video on one render tree, since the 2026-11-27 table used `9efc5dd` and a store of ticks `1..last`.

**Stream, per film.**
Frames scored are the run ends with all seven render offsets in the store, one to three fewer than the run ends compared.

| Film | Run ends | In lag window | Held, left out | Run ends compared | Frames scored |
|---|---|---|---|---|---|
| CTRY | 1,202 | 102 | 69 | 1,031 | 1,030 |
| INTRO | 3,633 | 67 | 111 | 3,455 | 3,452 |
| LAND | 990 | 75 | 30 | 885 | 884 |
| BALLOON | 1,164 | 2 | 64 | 1,098 | 1,097 |
| TRAINTNL | 1,198 | 2 | 50 | 1,146 | 1,145 |
| BOMB | 3,607 | 1 | 113 | 3,493 | 3,491 |
| LOCATION | 7,896 | 119 | 447 | 7,330 | 7,327 |

| Film | `render_tick` keys shared / naming more than one picture | `film_tick` keys shared / naming more than one picture | SSIM `render_tick` | SSIM tag | Difference | Rule higher where ticks differ |
|---|---|---|---|---|---|---|
| CTRY | 256 / 256 | 141 / 141 | 0.9517 | 0.9458 | +0.0059 | 369 of 429 |
| INTRO | 585 / 580 | 460 / 454 | 0.9574 | 0.9454 | +0.0120 | 807 of 2,096 |
| LAND | 131 / 127 | 146 / 146 | 0.9404 | 0.9301 | +0.0103 | 312 of 375 |
| BALLOON | 240 / 239 | 159 / 159 | 0.9140 | 0.9062 | +0.0078 | 403 of 511 |
| TRAINTNL | 262 / 261 | 217 / 217 | 0.9222 | 0.9163 | +0.0059 | 344 of 459 |
| BOMB | 654 / 644 | 556 / 552 | 0.9302 | 0.9196 | +0.0106 | 1,170 of 1,831 |
| LOCATION | 1,396 / 1,387 | 1,120 / 1,118 | 0.9215 | 0.8907 | +0.0308 | 3,292 of 3,741 |

Best offset from the rule's own tick, frames at each offset (the SSIM at offset 0 is the `render_tick` column above):

| Film | -3 | -2 | -1 | 0 | +1 | +2 | +3 |
|---|---|---|---|---|---|---|---|
| CTRY | 3 | 14 | 77 | 839 | 86 | 10 | 1 |
| INTRO | 112 | 79 | 100 | 2,764 | 268 | 93 | 36 |
| LAND | 5 | 25 | 57 | 692 | 63 | 22 | 20 |
| BALLOON | 4 | 22 | 103 | 678 | 160 | 81 | 49 |
| TRAINTNL | 101 | 42 | 96 | 663 | 120 | 70 | 53 |
| BOMB | 149 | 97 | 251 | 2,586 | 233 | 86 | 89 |
| LOCATION | 83 | 77 | 452 | 6,396 | 197 | 81 | 41 |

* `render_tick` scores above the tag on all seven films, by +0.0059 to +0.0308.
  The rule scores higher on 38.5% (`INTRO`) to 88.0% (`LOCATION`) of the frames where the two ticks differ.
* Offset 0 is the best offset on 57.9% (`TRAINTNL`) to 87.3% (`LOCATION`) of the frames scored.
* `video-derive pairing <film> --stream` with no render prints the same run-end, lag, compared and key counts for all seven films (run on the WSL data root; `--render` adds the render lines).
  `CTRY`'s counts equal the 2026-11-28 `1211_torn-video` step-4 entry's (1,031 of 1,202 run ends compared, 256 of 256 and 141 of 141 keys).

**Control: the same stores on the AVI's pictures** (no `--stream`; frames scored `CTRY` 1,099, `INTRO` 3,563, `LAND` 914, `BALLOON` 1,161, `TRAINTNL` 1,195, `BOMB` 3,604, `LOCATION` 7,774).

| Film | `render_tick` keys shared / naming more than one picture | `film_tick` keys shared / naming more than one picture | Best offset 0 | -1 | SSIM `render_tick` | SSIM tag | Difference | Rule higher where ticks differ |
|---|---|---|---|---|---|---|---|---|
| CTRY | 296 / 296 | 180 / 180 | 541 | 442 | 0.9447 | 0.9461 | -0.0014 | 159 of 441 |
| INTRO | 635 / 508 | 499 / 347 | 2,664 | 360 | 0.9539 | 0.9454 | +0.0085 | 665 of 2,156 |
| LAND | 160 / 160 | 167 / 167 | 419 | 359 | 0.9317 | 0.9323 | -0.0006 | 151 of 386 |
| BALLOON | 285 / 285 | 191 / 191 | 544 | 287 | 0.9057 | 0.9071 | -0.0014 | 261 of 522 |
| TRAINTNL | 279 / 279 | 229 / 229 | 579 | 229 | 0.9186 | 0.9133 | +0.0053 | 352 of 497 |
| BOMB | 691 / 611 | 596 / 571 | 2,315 | 639 | 0.9248 | 0.9166 | +0.0082 | 1,079 of 1,917 |
| LOCATION | 1,663 / 1,646 | 1,263 / 1,242 | 5,149 | 2,219 | 0.9061 | 0.8934 | +0.0127 | 2,310 of 3,923 |

* The control reproduces the key, compared and SSIM figures of the 2026-11-27 video table (its best-offset counts moved): every key count and compared count equals it to within one frame (`TRAINTNL` 1,195 against 1,194, `BOMB` 3,604 against 3,603), its SSIM figures differ by at most 0.0020 (`CTRY`'s two), and `render_tick` is below the tag on `CTRY`, `LAND` and `BALLOON` and above it on the other four, as there.
  The tree and the store's ticks changed since that table, which the entry above gives as `9efc5dd`.
* Stream against the control, per film: the `render_tick` SSIM is higher on the stream on all seven, by +0.0035 (`INTRO`), +0.0036 (`TRAINTNL`), +0.0054 (`BOMB`), +0.0070 (`CTRY`), +0.0082 (`BALLOON`), +0.0087 (`LAND`) and +0.0154 (`LOCATION`); the tag SSIM moves by -0.0027 to +0.0030 (`CTRY` -0.0003, `INTRO` 0.0000, `LAND` -0.0022, `BALLOON` -0.0009, `TRAINTNL` +0.0030, `BOMB` +0.0030, `LOCATION` -0.0027).
* Offset 0 is the best offset on a larger share of the stream's frames than of the control's on all seven films (`CTRY` 81.5% against 49.2%, `INTRO` 80.1% against 74.8%, `LAND` 78.3% against 45.8%, `BALLOON` 61.8% against 46.9%, `TRAINTNL` 57.9% against 48.5%, `BOMB` 74.1% against 64.2%, `LOCATION` 87.3% against 66.2%).
* The stream drops the held run ends (3.0% to 5.7% of the run ends: 69, 111, 30, 64, 50, 113 and 447 on the films in the table's order) and the control does not, so the stream and control frame sets differ by those rows as well as by the pictures; this entry does not separate the two ([#1296](https://github.com/neilsh/stunt-reel/issues/1296) does).

**`reference-check --stream` on the five films not yet checked** (the pinned pages, rows 0..184, by palette index against the stream picture at `emu_frame + offset`): every page equals the stream picture at offset 0, none on a held frame, and the logged working palette equals the page's: `INTRO` 347 of 347, `LAND` 103 of 103, `BALLOON` 108 of 108, `TRAINTNL` 112 of 112, `BOMB` 339 of 339.
(`CTRY` 121 of 121 and `LOCATION` 745 of 745 are the earlier entries'.)

**Result, to read against the 2026-11-27 video table.**
On the stream, `render_tick` scores above the slot tag on all seven films (+0.0059 to +0.0308); on the video it scored above on four, and the control on the same stores gives the same four.
Shared `render_tick` keys that name more than one picture are 256 of 256 (`CTRY`), 580 of 585 (`INTRO`), 127 of 131 (`LAND`), 239 of 240 (`BALLOON`), 261 of 262 (`TRAINTNL`), 644 of 654 (`BOMB`) and 1,387 of 1,396 (`LOCATION`) on the stream; on the video control they are 296 of 296, 508 of 635, 160 of 160, 285 of 285, 279 of 279, 611 of 691 and 1,646 of 1,663.
The issue sets no bar, so this entry states the figures and leaves the call to the owner.

**Scope.**
One recording per film, one run, one render tree (`bbab7d2a`), the WSL lavapipe adapter named above, run ends only (the last frame of each `slot_clock` run, held and lag-window rows left out).
The one-off script resolving each film's inputs and the commands' raw output were not committed; every figure above is from that output.

**Lives in.** [`capture-dosbox-automation.md` § 4.6](../../../research/playone-exe/capture-dosbox-automation.md#46-whole-film-video-capture).

## 2026-11-28: The AVI on the stream's unheld run ends, beside the stream and the control

**Question.** On the frames the stream pairing scores (held run ends left out), does the AVI's `render_tick` SSIM equal the stream's, or does the stream still score higher?
The entry above found the stream's `render_tick` SSIM above the AVI control's on all seven films, but the stream drops the held run ends and the control does not, so it did not say which of the two moved the score.
Issue #1296, follow-up to #1267; the issue sets no bar.

**Method.**
Code: `07dcb9f3` (`feat(parity): pair the AVI on the stream's unheld run ends (#1296)`), which adds `video-derive pairing --drop-held`: it keeps the AVI's pictures and leaves out each run-end row whose frame `stream.json` lists in `held` (the rows `--stream` leaves out), reading `stream.json` only and never decoding `stream.mkv`; it is refused with exit 2, before `derived.json` is written, when the recording has no `stream.json`, and cannot be combined with `--stream`.
Render tree and adapter as the entry above: `bbab7d2a` release `stuntreel` in a WSL 2 Ubuntu 24.04 tree, `VK_DRIVER_FILES` at Ubuntu's `lvp_icd.json` (`mesa-vulkan-drivers` 25.2.8-0ubuntu0.24.04.5), `--software-only`, `ffmpeg` 6.1.1; a one-off render of `CTRY` after the run reads `llvmpipe (LLVM 20.1.2, 256 bits)`, class `cpu`, in `render.json` (the seven stores were deleted after pairing, so their own `render.json` files are not kept).
Inputs: the seven recordings of the WSL data root the entry above used, unchanged (`capture.avi` first-12 sha256 as in its table; `CTRY` `e1e8cd339069`, `LOCATION` `16f37fb3980c`).
Per film, one store of ticks `0..=total_ticks` (no `--tick-range`), rendered with the entry above's command (a one-off script resolving the film's `.FLM`, `.ALL` and `SIDATA` as `parity_pipeline.reference_job` and `all_archive.resolve_all` do, not committed), 2.2 to 18.9 s to join on eight workers and 3.8 to 45 MB (`CTRY` 5.8, `INTRO` 15, `LAND` 3.8, `BALLOON` 4.9, `TRAINTNL` 4.4, `BOMB` 13, `LOCATION` 45); then three pairings on that store, run through `mise exec -- uv run python python/scripts/video_derive.py` from the `07dcb9f3` tree with `STUNT_DATA_ROOT` at the WSL data root, and the store deleted:

```bash
video_derive.py pairing <film> --stream    --render <store>   # the stream's pictures
video_derive.py pairing <film> --drop-held --render <store>   # the AVI's pictures, the stream's frames
video_derive.py pairing <film> --render <store>               # the control: the AVI's pictures, held run ends kept
```

Settings are the command's defaults, as in the entry above.
The stream rows equal that entry's stream figures (frames scored, key counts, SSIM `render_tick` and tag, best-offset counts), and the control rows equal its control table's.
Frames scored are equal on the stream and on the AVI-on-the-stream's-frames pairing in all seven films: `CTRY` 1,030, `INTRO` 3,452, `LAND` 884, `BALLOON` 1,097, `TRAINTNL` 1,145, `BOMB` 3,491, `LOCATION` 7,327 (held rows left out: 69, 111, 30, 64, 50, 113, 447); the control scores 1,099, 3,563, 914, 1,161, 1,195, 3,604 and 7,774.
`E:` free space was 13.8 GB after the run (the stores lived on the WSL filesystem).

**Mean SSIM, `render_tick` pairing** (offset 0): the stream, the AVI's pictures on the stream's frames, and the control.

| Film | Stream | AVI, stream's frames | AVI, control | Stream - AVI, same frames | AVI, same frames - control | Earlier: stream - control |
|---|---|---|---|---|---|---|
| CTRY | 0.9517 | 0.9448 | 0.9447 | +0.0069 | +0.0001 | +0.0070 |
| INTRO | 0.9574 | 0.9551 | 0.9539 | +0.0024 | +0.0012 | +0.0035 |
| LAND | 0.9404 | 0.9317 | 0.9317 | +0.0088 | -0.0000 | +0.0087 |
| BALLOON | 0.9140 | 0.9056 | 0.9057 | +0.0084 | -0.0002 | +0.0082 |
| TRAINTNL | 0.9222 | 0.9186 | 0.9186 | +0.0036 | -0.0000 | +0.0036 |
| BOMB | 0.9302 | 0.9253 | 0.9248 | +0.0048 | +0.0006 | +0.0054 |
| LOCATION | 0.9215 | 0.9054 | 0.9061 | +0.0161 | -0.0007 | +0.0154 |

The difference columns are of the unrounded figures.

**Mean SSIM, tag pairing** (`film_tick`), and the `render_tick` figure above minus it:

| Film | Tag: stream | Tag: AVI, stream's frames | Tag: AVI, control | `render_tick` - tag: stream | AVI, stream's frames | AVI, control |
|---|---|---|---|---|---|---|
| CTRY | 0.9458 | 0.9465 | 0.9461 | +0.0059 | -0.0017 | -0.0014 |
| INTRO | 0.9454 | 0.9475 | 0.9454 | +0.0120 | +0.0076 | +0.0085 |
| LAND | 0.9301 | 0.9325 | 0.9323 | +0.0103 | -0.0008 | -0.0006 |
| BALLOON | 0.9062 | 0.9071 | 0.9071 | +0.0078 | -0.0015 | -0.0014 |
| TRAINTNL | 0.9163 | 0.9134 | 0.9133 | +0.0059 | +0.0052 | +0.0053 |
| BOMB | 0.9196 | 0.9187 | 0.9166 | +0.0106 | +0.0066 | +0.0082 |
| LOCATION | 0.8907 | 0.8946 | 0.8934 | +0.0308 | +0.0108 | +0.0127 |

**Frames where the rule scores higher than the tag, of the frames where the two ticks differ**, and frames whose best offset is 0 (share of the frames scored):

| Film | Rule higher: stream | AVI, stream's frames | AVI, control | Best offset 0: stream | AVI, stream's frames | AVI, control |
|---|---|---|---|---|---|---|
| CTRY | 369 of 429 | 152 of 429 | 159 of 441 | 839 (81.5%) | 497 (48.3%) | 541 (49.2%) |
| INTRO | 807 of 2,096 | 610 of 2,096 | 665 of 2,156 | 2,764 (80.1%) | 2,574 (74.6%) | 2,664 (74.8%) |
| LAND | 312 of 375 | 141 of 375 | 151 of 386 | 692 (78.3%) | 393 (44.5%) | 419 (45.8%) |
| BALLOON | 403 of 511 | 253 of 511 | 261 of 522 | 678 (61.8%) | 508 (46.3%) | 544 (46.9%) |
| TRAINTNL | 344 of 459 | 326 of 459 | 352 of 497 | 663 (57.9%) | 551 (48.1%) | 579 (48.5%) |
| BOMB | 1,170 of 1,831 | 996 of 1,831 | 1,079 of 1,917 | 2,586 (74.1%) | 2,221 (63.6%) | 2,315 (64.2%) |
| LOCATION | 3,292 of 3,741 | 2,137 of 3,741 | 2,310 of 3,923 | 6,396 (87.3%) | 4,732 (64.6%) | 5,149 (66.2%) |

Shared `render_tick` keys that name more than one picture, of the keys shared (the stream, the AVI on the stream's frames, the control): `CTRY` 256 of 256, 256 of 256, 296 of 296; `INTRO` 580 of 585, 458 of 585, 508 of 635; `LAND` 127 of 131, 131 of 131, 160 of 160; `BALLOON` 239 of 240, 240 of 240, 285 of 285; `TRAINTNL` 261 of 262, 262 of 262, 279 of 279; `BOMB` 644 of 654, 574 of 654, 611 of 691; `LOCATION` 1,387 of 1,396, 1,380 of 1,396, 1,646 of 1,663.

* On the same frames the stream's `render_tick` SSIM is above the AVI's on all seven films, by +0.0024 (`INTRO`) to +0.0161 (`LOCATION`), against +0.0035 to +0.0154 for the stream over the control: `CTRY` +0.0069 against +0.0070, `LAND` +0.0088 against +0.0087, `BALLOON` +0.0084 against +0.0082, `TRAINTNL` +0.0036 against +0.0036, `BOMB` +0.0048 against +0.0054, `LOCATION` +0.0161 against +0.0154, `INTRO` +0.0024 against +0.0035.
* Leaving the held run ends out of the AVI pairing moves its `render_tick` SSIM by -0.0007 to +0.0012 (six of the seven films by 0.0007 or less in magnitude) and its tag SSIM by 0.0000 to +0.0021 (`INTRO` +0.0021, `BOMB` +0.0021, `LOCATION` +0.0012, `CTRY` +0.0004, `LAND` +0.0002, `TRAINTNL` +0.0001, `BALLOON` 0.0000).
* The AVI on the stream's frames has the control's sign for `render_tick` against the tag: below it on `CTRY`, `LAND` and `BALLOON`, above on the other four; the stream is above it on all seven.
* Offset 0 is the best offset on 44.5% to 74.6% of the AVI's frames on the stream's frames (the control's: 45.8% to 74.8%) and on 57.9% to 87.3% of the stream's.
* `INTRO` is the film where dropping the held rows moves the AVI most: +0.0012 of the +0.0035 control gap.

**Verdict.** The issue sets no bar, so this entry states the figures and leaves the call to the owner.
Dropping the held rows does not account for most of the stream's higher `render_tick` SSIM on these seven recordings: on the same frames the stream is +0.0024 to +0.0161 above the AVI, against +0.0035 to +0.0154 before, and the AVI's own score moves by -0.0007 to +0.0012 when the rows are left out.
On `INTRO` the rows are about a third of the gap (+0.0012 of +0.0035, the stream staying +0.0024 above); on the other six films the AVI moves by 0.0007 or less, at most about 11% of the control gap (`BOMB` +0.0006 of +0.0054).
What differs between the two rows is the picture the pairing reads (the stream's palette-index picture of the frame, mapped through the logged working palette, against the AVI's decoded frame); which property of the AVI's pictures lowers the score is not tested here.

**Scope.**
One recording per film, one run, one render tree (`bbab7d2a`), the WSL lavapipe adapter named above, run ends only (the last frame of each `slot_clock` run; lag-window rows left out, and held rows in the stream and `--drop-held` rows).
The first launch of the batch ran twice at once and the two runs overwrote each other's stores; both were killed and every figure above is from the one clean rerun (its stream rows equal the earlier entry's).
The one-off input-resolving script and the commands' raw output were not committed; every figure above is from that output.

**Lives in.** [`capture-dosbox-automation.md` § 4.6](../../../research/playone-exe/capture-dosbox-automation.md#46-whole-film-video-capture).
