# Journal: capture-video failures on community films (#2443)

## 2026-12-12: the film clock settles back at the end, and long films outrun one script

**Question.**
Why did five of the twenty #2133 sample films fail `capture-video` on Legion: three on `film_tick falls` (`twars2-p` 9235 after 9236, `collage4-todd` 6579 after 6580, `ufoact2-part02b` 8636 after 8638) and two on a Lua error after 457 s (`szilla-sz1`, `egalloc-egalloc7`)?

**Method.**
A cloud session at `62aafc2` (dosbox-automation 0.85.1, Patch 3, sound stubbed), with `corpus-community-films-all` and the films' `captures-<slug>` archives fetched.
`collage4-todd` and `szilla-sz1` were recorded with `mise run capture-video -- --film <FLM> --out <dir>`, once on `62aafc2` (with `write_video_capture` wrapped to dump the log before validation) and once on the fix.
The Lua cost was counted offline by [`count_lua.py`](count_lua.py) (lupa's Lua 5.4 count hook on a mock emulator, a clock of 11,000 ticks, the Patch 3 layout), on `62aafc2` and on the fix.
`twars2-p` and `ufoact2-part02b` were recorded on the fix; `ufoact2-part02b`'s log was dumped as above.
The join was checked by [`junction_check.py`](junction_check.py) against the pinned frame captures of `szilla-sz1` and `twars2-p`.

**Result.**

* **The clock settles back.**
  `collage4-todd`'s log reads, by frame, 10492: 6578, 10493: 6579, 10494: 6580, 10495: 6579, then 6579 held to the end (`hold`, 9,250 rows); its pinned frame capture's last tick is 6579.
  `twars2-p` reads 14215: 9234, 14216: 9235, 14217: 9236, 14218: 9235, then 9235 held (`hold`, 12,973 rows).
  `ufoact2-part02b` reads 13376: 8636, 13377: 8637, 13378: 8637, 13379: 8638, 13380: 8636, then 8636 held (`hold`, 12,135 rows).
  So the film clock runs one or two ticks past the film's last tick, for one to three frames, then falls back to a tick it already showed; the fall is the clock's last change.
  A first rule, that the fall undoes only the last step, refused `ufoact2-part02b` (8638 back to 8636 across a step from 8637) and was dropped for "a tick logged before".
* **The Lua error is the instruction budget.**
  `szilla-sz1` ended `instruction limit exceeded` after 227 s in the cloud on a film of about 15,800 recorded frames (frames 1,289 to 17,125 in its frame capture); where in the film it stopped was not logged.
  The recording script cost 68.6 instructions a recorded frame, boot included (1,058,444 over 15,430 frames), so one script held about 14,500 frames.
* **The cheaper script.**
  Calling the API through locals and building each row in one concatenation cuts it to 52.6 (811,568 over 15,430 frames).
  With every palette byte changing every 10th frame it is 73.2 (1,129,364), about 210 instructions a palette change.
  On `collage4-todd` the new script logs the same frame, clock and slot columns as the old one, row for row.
* **Segments.**
  Long films now record in runs of 12,000 frames, each a fresh emulator that replays to the frame the run before ended on and logs it again; that row and the palette must match before the run records on.
  `szilla-sz1` recorded 15,901 frames (`hold`, film ticks 3 to 11,324, 98 palette changes) in two runs and 437 s, and the joined `capture.avi` decodes in ffmpeg to 15,901 `zmbv` frames with no error.
  Against its pinned pages, the 777 pages before the join match the video at a median 1.0000 (minimum 0.9831, 572 exact), the 250 after it at 1.0000 (minimum 0.9893, 213 exact).
  `twars2-p` recorded 12,973 frames in two runs (395 s); its 777 pages before the join match at a median 1.0000 (minimum 0.9749, 652 exact), the 57 after at 1.0000 (minimum 0.9999, 54 exact).
  `ufoact2-part02b` (12,135 frames) and `egalloc-egalloc7` (14,873 frames; its Legion "Lua script error" was not reproduced, and the budget as its cause is inferred from its length) also recorded to `hold` in two runs each.
  `collage4-todd` records on the fix to `hold` in one run (150.8 s).

**Verdict.**
Adopted: the capture document allows the one settle back at a `hold` end; long films record in segments, capped at 92,000 frames, the 16-bit film clock's 65,535 ticks.

**Lives in.**
[`research/playone-exe/video-capture.md`](../../../research/playone-exe/video-capture.md).
