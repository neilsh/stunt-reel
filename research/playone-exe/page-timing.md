---
summary: "Which film state a captured `PLAYONE.EXE` page shows: the one-tick lag, pairing by the slot words (ADR 0057), stale reads (#1232), offsets set by capture settings, and retime outliers (#1549)."
sidebar_label: "Captured page timing"
---
# `PLAYONE.EXE`: Which Film State a Captured Page Shows

A captured page carries a film-clock tag (`film_tick`) and, since 2026-11-27, the slot pass's words; this note says which film state the page on screen shows relative to them, and so which render tick `stuntreel parity` scores it against.
The capture mechanics are in [`capture-dosbox-automation.md`](capture-dosbox-automation.md) and, for captures made before the switch, [`dosbox-x-legacy.md`](dosbox-x-legacy.md); the order of the per-frame call is in [`film-load.md` § 5](film-load.md#5-what-a-drawn-frame-steps).
The rule in use is [ADR 0057](../../docs/adr/0057-a-captured-page-is-paired-by-the-slot-pass-before-the-one-that-drew-it.md).

---

## 1. The one-tick page lag

* **The captured page lags the film clock by one tick (`[Bounded Observation]`).**
  The page captured for clock `t` matches the scene at `t - 1` on most pages; § 2 and § 3 date the others.
  The cause is open; two readings stand, neither read in code nor isolated by a run: `[Hypothesis]` the frame step reads the film clock for its draw before the 50 Hz interrupt increments it once more ([`memory.md` § 3.2](memory.md#32-tick-counter-evidence)), so the trap reads a clock one tick ahead of the page it shows; `[Hypothesis]` the debugger's late, wall-paced tags ([`dosbox-x-legacy.md` § 5](dosbox-x-legacy.md#5-measured-behaviour)), though the late tags measured there were 7 to 10 ticks, not one.
  _Source: [the cause of the one-tick page lag is open](../../work/2026-11/472_research-contradictions/journal.md#2026-11-13-the-cause-of-the-one-tick-page-lag-is-open)._ Copying every rendered file one tick back (`tick_t` to `tick_{t-1}`, official scorer) raised `mean_ssim_scored` CTRY 0.7713 to **0.7732** and INTRO 0.6775 to **0.6793**; a two-tick shift gives 0.7723 and 0.6773, so one tick is the match, not a monotone blur. The gain concentrates on the fast-cut montage: +0.0126 over the 19 frames at ticks 1290 to 1500, +0.0027 over the 28 at 2600 to 2900, +0.0009 over the other 161. `headless.rs` now samples the scene at `tick - 1` while keeping the requested file name, so parity frames and the palette sidecar describe the page the original displays. Fresh release renders: CTRY **0.7732** (IoU 0.978 to 0.9783), INTRO **0.6799** (IoU 0.9194 to 0.9205, index agreement 0.503 to 0.535).
* **The page phase is a whole tick (`[Bounded Observation]`).**
  Shifting the sampled scene by fractions of a tick around that offset (`mean_ssim_scored`, CTRY / INTRO): -0.5 0.7718 / 0.6774, -0.25 0.7731 / 0.6776, 0 0.7732 / **0.6799**, +0.25 0.7723 / 0.6762, +0.5 0.7711 / 0.6778.
  Zero peaks on both films, so the page corresponds to the state at an integer `t - 1`.

_Found 2026-10-22; see the [parity log](../../work/2026-10/parity-log/log.md)._

## 2. The slot words date a page

* **The page shows the state one slot pass back (`[Bounded Observation]`, all seven reference films, 2026-11-27).**
  The window pass reads the slot pass's clock (`DS:0x4220` on Patch 3, `0x489A` unpatched) and the ticks word (`DS:0x1C62`, `0x22DC`) in the step that reads the page, and `meta.json` records them per frame as `slot_clock` and `slot_ticks`.
  Since #1360 it also records the words it read at the emulated frame before, as `prev_slot_clock` and `prev_slot_ticks`; a capture made before then lacks them; `mise run video-derive -- prev-words <film> --out DIR` derives them from the film's video log into a copy of the pinned capture, and `--replace` swaps that copy into the capture store (`video-derive -- bank-words <film> --replace` does the same and also sets `bank_word_12` and `prev_bank_word_12` from a log that carries them, [#1657](https://github.com/neilsh/stunt-reel/issues/1657)); LOCATION's reference carries them since #1353, TRAINTNL's and INTRO's since #1657, and all three also carry the bank words since #1657, and the scorer reads them for the bank span a page's render tick is drawn at ([`angle-bank.md` § 4.1](angle-bank.md#41-the-arm-the-reference-recording-draws)) and to pair a stale read (§ 3).
  Pages score best, on each film's mean, against the state at `slot_clock - slot_ticks`, the clock of the slot pass before the one the words name ([`film-load.md` § 5](film-load.md#5-what-a-drawn-frame-steps)), and the scorer pairs it with render tick `slot_clock - slot_ticks + 1`, the store keying state `T - 1` at `T`.
  `slot_clock` is the tag or one below it and `slot_ticks` is 0, 1, 2 or 3 (on LOCATION: 0 on 280 of 745 pages, 1 on 446, 2 on 19), so the state differs from the tag's `t - 1` by -2 to +1 on 236 of LOCATION's 745 pages (161 of INTRO's 347).
  Scored this way the seven films gain 0.0013 to 0.0189 SSIM against the tag pairing (+0.0132 over their 1,687 scored frames), and the variants dated by the HUD tick, or by the last slot clock at or below it, score lower on four of the five films that have them and the same on the fifth (TRAINTNL, equal to four places).
  The cause of the ticks word's values is `[Hypothesis]`: passes run per emulated frame, 70 of which fall in 50 ticks, so two passes in one tick give 0 and a tick no pass fell in gives 2 or more.
  A capture without the words (any made before 2026-11-27) is scored at its tag, which is § 1's `t - 1`.
  _Source: [pair a page by the slot clock minus the ticks word](../../work/2026-11/1163_pair-by-slot-clock/journal.md#2026-11-27-pair-a-page-by-the-slot-clock-minus-the-ticks-word)._
* **A page can show the film's last state (`[Bounded Observation]`, six community films, 2026-12-12).**
  Their last pages read `slot_ticks` 0 at the clock's last tick, so the rule above pairs them with render tick `total_ticks + 1`, which a one-PNG-per-tick `--tick-range` or `--at-ticks` may name though a default whole-film render stops at `total_ticks`.
  _Source: [#2411's last-page readings](https://github.com/neilsh/stunt-reel/issues/2411#issuecomment-7652363343)._

## 3. A read after its own pass's copy

* **A page read after its own pass's copy shows the slot clock (`[Established]` for the two paths of `0x49F9`, read statically; `[Bounded Observation]` for the pages, one full-rate recording each of LOCATION and INTRO, one Windows lavapipe render, 2026-11-29, [#1232](https://github.com/neilsh/stunt-reel/issues/1232)).**
  When `DS:0x488A` is nonzero, the per-frame call `0x49F9` runs the film step `0x3A72`, the slot pass `0x13EA`, which writes the words, the render step `0x0EE9`, then `0x31C0`, which calls `[0x2242]`, the driver entry `0x738C` that swaps the composed buffers and copies one to `A000` ([`capture-dosbox-automation.md` § 4.3](capture-dosbox-automation.md#43-the-render-path-and-segments)).
  When it is zero, `cmp word [bx+2],0` / `je 4A4Fh` (`0x4A01`, `0x4A05`, `BX = 0x4888`) jumps straight to `call 31C0h`: the swap and copy with no film step, slot pass or render.
  `0x488A` is a segment word (`mov es,[488Ah]` at `0x38FC`, `mov ds,[488Ah]` at `0x391F`) that `0x3950` and `0x3964` clear beside a call of `0x81A3`; that it stays nonzero through playback is `[Supported Inference]`, not read on these recordings, so this branch is not excluded on any frame.
  So, on the first path, the words name a pass before its picture is on screen, and a read between the copy and the next call's slot pass sees the words over the picture they name, `[Supported Inference]` from that order.
  The order was seen live on `LOCATION`, Patch #3, DOSBox-X at 8,000 cycles (calls in ticks 862..1005) and 45,000 (857..1009): in all 416 calls the slot words, the bank write and the copy ran once each in that order, each bank write saw its own call's slot clock, each copy exchanged `0x22CA` and `0x22CC` and copied the page that call drew (the one `0x22CA` named), and the `0x4A05` branch never ran (`[Bounded Observation]`, [#1679](https://github.com/neilsh/stunt-reel/issues/1679), [`angle-bank.md` § 4.1](angle-bank.md#41-the-arm-the-reference-recording-draws)).
  Such a read repeats the previous frame's words while the picture has changed (a stale row); the `0x4A05` branch could also give one, copying the other buffer with no new words, though the stale rows below match a newer state (`slot_clock`), not an older one.
  On the recordings' new pictures (rows 0..178 changed, held and palette-lag frames left out), stale rows with `slot_ticks` 1 match the render best at `slot_clock` on 10 of LOCATION's 11 and 4 of INTRO's 5, against `slot_clock - slot_ticks` on most other rows (LOCATION 4,708 of 5,136 where one pass ran between the reads).
  LOCATION's pages 2003 and 2080, which score 0.6911 and 0.6954 as paired and 0.8890 and 0.8902 a tick later, are two of the 11; LOCATION's 1321, 2003 and 2080 are the three of the seven films' 1,875 pinned pages that are stale with a nonzero ticks word, which the frame's own words cannot show.
  INTRO's 1343, 1508 and 2696 are not stale.
  1343 and 2696 lie in ticks 1300..1349 and 2650..2799, where most new pictures with a peaked score curve match our render a tick or more later at either ticks word (0 or 1), so the offset there lies between the slot clock and our scene ([`film-segments.md` § 2.3](../parity/film-scenes/film-segments.md#23-montage-frames)), not in which pass the words name.
  1508 does not: in ticks 1500..1549 7 of 12 such pictures match best at ADR 0057's tick; the words' dating is ruled out for it on one ground, that its best state, tick 1509, is one no slot pass had reached when it was read, so it is late against our render at that frame, cause open.
  The scorer pairs a page whose words equal the previous frame's at `slot_clock + 1` (ADR 0057's 2026-12-02 amendment, adopted on [#1232](https://github.com/neilsh/stunt-reel/issues/1232), built in [#1555](https://github.com/neilsh/stunt-reel/issues/1555)).
  It moves only stale pages with a nonzero ticks word, so of the seven references only LOCATION's 1321, 2003 and 2080.
  LOCATION's `mean_ssim_scored` rose by +0.0005403, from 0.9252341 to 0.9257744, on Linux lavapipe at `crates/` tree `1003320`; its pages 1321, 2003 and 2080 score 0.825, 0.896 and 0.898, against 0.834, 0.692 and 0.696 at the old pairing on [#1549](https://github.com/neilsh/stunt-reel/issues/1549)'s render.
  The other six films' scores did not change.
  _Source: [a page read after its own pass's copy shows the slot clock](../../work/2026-11/1232_slot-page-offset/journal.md#2026-11-29-a-page-read-after-its-own-passs-copy-shows-the-slot-clock-and-intros-1343-and-2696-lie-in-runs-our-render-dates-late)._

## 4. Offsets that follow the capture's settings

* **Which tick a page shows can change with the capture's settings (`[Bounded Observation]`, LOCATION, 2026-11-23).**
  Some captured frames match our render best one or two ticks off § 1's `t - 1` lag: 157 of LOCATION's 732 scored frames gain 0.02 SSIM or more at an offset in -2..+2.
  Repeat captures of one configuration replayed them in the recaptures compared on 2026-11-23: a stubbed Patch 3 recapture was index-identical to the reference on 745 of 745 frames, `emu_frame` included (a later recapture, 2026-11-28, took 59 pages 1 to 4 emulated frames later from page 549; [`metric-bench.md` § 2.2.1](../parity/measurement/metric-bench.md#221-recapture-noise-of-the-reference-films)).
  A capture with other settings (sound kept, or the unpatched build) holds a different page at many shared tags, and there the reference's offset rarely recurs: of the reference's gainers with a decidable offset whose page at that tag differs from the other capture's by over 100 pixels (rows 0..184), outside the canyon run, the offset recurs on 4 of 32 (Patch 3 with sound), 4 of 61 (unpatched with sound) and 4 of 53 (unpatched, stubbed), the other capture preferring offset 0 on nearly all the rest.
  Where the pages match, the offset recurs, so for those frames this test cannot tell the capture's timing from the film.
  The canyon run, ticks 6700 to 7400, is the exception: its offset recurs on 7 of 9 such differing frames across the three captures, and no pair prefers a different one there ([#1029](https://github.com/neilsh/stunt-reel/issues/1029)).
  The offset's sign follows where the frame falls in its tick, by a local fit of `film_tick` to `emu_frame` (ten frames either side, the frame left out): a frame early in its tick (the tag over 0.3 ticks ahead of the fit) gives 19 negative and 3 positive offsets of 69 frames, one late in its tick 2 negative and 12 positive of 83, in the same direction in every capture tested; most frames keep offset 0 at any phase.
  Neither relabelling each frame to its emulator-time tick nor rendering it at its emulator-time phase raises the seven-film mean.
  That the scene is drawn at a clock that varies around the tag with the frame step's timing is `[Bounded Observation]` on CTRY ([`film-load.md`](film-load.md) § 5) and `[Hypothesis]` elsewhere; the slot words of § 2 date it ([#1163](https://github.com/neilsh/stunt-reel/issues/1163)).
  The code allows it: the film step sets the slots' fraction from the clock it reads before the render, and the HUD reads the clock again after it; under DOSBox-X's debugger the two differ by 2 to 4 ticks on most of CTRY's drawn frames, and on all 23 of CTRY's padded-archive viewpoint pages the own and padded captures' slot words put their scenes a tick apart at one tag, the slot clock being the film step's own reading in DOSBox-X's runs ([`film-load.md`](film-load.md) § 5).
  LOCATION's frames were not dated this way.
  _Source: [a frame's off-model tick changes with the capture's settings](../../work/2026-11/1033_per-frame-time-offsets/journal.md#2026-11-23-a-frames-off-model-tick-changes-with-the-captures-settings), [the offset's sign follows the frame's phase within its tick](../../work/2026-11/1033_per-frame-time-offsets/journal.md#2026-11-23-the-offsets-sign-follows-the-frames-phase-within-its-tick) and [rendering each frame at its emulator-time phase](../../work/2026-11/1033_per-frame-time-offsets/journal.md#2026-11-23-rendering-each-frame-at-its-emulator-time-phase)._

## 5. Pages that match a tick or two off the rule

* **The pages that gain most from a retime share no one cause (`[Bounded Observation]`, seven films, one Linux lavapipe render at `f264cd5`, 2026-12-02, [#1549](https://github.com/neilsh/stunt-reel/issues/1549)).**
  Retimed by -2..+2, 11 scored pages gain 0.05 SSIM or more over ADR 0057's tick: INTRO 1310, 1321, 1343, 1508 and 2685, LOCATION 188, 243, 287, 2003 and 2080, and TRAINTNL 441; CTRY, LAND, BALLOON and BOMB have none.
  157 of LOCATION's bank-span-1 pages are not in that count: a retimed store holds no render of the shifted tick at their span, so they score at offset 0 only.
  * LOCATION 2003 and 2080 (+0.203 and +0.201 at +1) are § 3's stale reads; of the word classes, only the stale rows with a nonzero ticks word gain on the class mean, and the stale-page pairing of § 3 now scores them at that later tick.
  * LOCATION 188, 243 and 287 (+0.053 to +0.076 at -1) are rows with ticks word 0 after a row at the same clock with ticks word 1.
    That class holds at ADR 0057's tick on 251 of its 256 retimed pages, but on LOCATION's full-rate recording, rows with ticks word 0 match best a tick earlier on 49 of 50 in ticks 0..249, 69 of 182 in 250..499 and 179 of 437 in 7500..7999, against 22 to 43 in each bin from 750 to 1499 and at most 11 of a bin from 1500 to 7499, while ticks-1 rows in those runs rarely do; what sets the runs apart is not found.
  * INTRO 1310, 1321 and 1343 lie in the montage and 2685 in the held sand shots, where § 3 found most pictures match our render later; their best offsets differ page to page (+2, -1, +1 and +2), 1321's against that run's direction.
  * INTRO 1508 (+0.099 at +2) was the last page of an approach into an explosion whose square sat 2 to 3 px right of and below the capture's; since #1553 and #1556 corrected our view's angle words it scores 0.893 at ADR 0057's tick, 0.896 at +1 and 0.769 at +2 on `c1e0ff4`, so it no longer gains past #1549's 0.05 cut, and 1497 gains 0.004 at +1 (`[Bounded Observation]`, one approach of one film).
    The capture's cel is the one `PLAYONE` drew at the paired slot clock ([`sod-animate.md` § 2](sod-animate.md#2-frame-selection)); our square drew 2 px under its quad, a vertex snap #1683 removed, and the blit's square of whole pixels now draws 217 px from state 1507 against the capture's 218 ([`sod-animate.md`](sod-animate.md) Open questions).
    _Source: [on main, INTRO 1508 no longer pairs late](../../work/2026-12/1626_intro-1508-explosion/journal.md#2026-12-02-on-main-intro-1508-no-longer-pairs-late)._
  * TRAINTNL 441 (+0.054 at -1) loses at its paired tick to the horizon band (`reference_only` and sky), not examined further.
  _Source: [the pages that pair a tick or two early](../../work/2026-12/1549_early-pages/journal.md#2026-12-02-the-pages-that-pair-a-tick-or-two-early-and-the-other-gainers-on-the-seven-films)._

## Ruled out

- **A second slot pass after the words are read, as the cause of LOCATION 2003's and 2080's later state.**
  Their rows repeat the previous frame's words, so no slot pass ran between the two reads; they match the named pass's own state, as a copy after its words were written gives, and not an older one, as the `0x4A05` branch's copy alone would (that branch is not excluded on these frames; § 3; [journal](../../work/2026-11/1232_slot-page-offset/journal.md#2026-11-29-a-page-read-after-its-own-passs-copy-shows-the-slot-clock-and-intros-1343-and-2696-lie-in-runs-our-render-dates-late)).
- **The slot words' dating as the cause of INTRO 1343's and 2696's later state.**
  Their neighbours in the same runs match a later render tick at either ticks word (§ 3; [journal](../../work/2026-11/1232_slot-page-offset/journal.md#2026-11-29-a-page-read-after-its-own-passs-copy-shows-the-slot-clock-and-intros-1343-and-2696-lie-in-runs-our-render-dates-late)).
- **The slot words' dating as the cause of INTRO 1508's later state.**
  Its best state, tick 1509, is one no slot pass had reached when it was read; its neighbours mostly match at ADR 0057's tick (§ 3; [journal](../../work/2026-11/1232_slot-page-offset/journal.md#2026-11-29-a-page-read-after-its-own-passs-copy-shows-the-slot-clock-and-intros-1343-and-2696-lie-in-runs-our-render-dates-late)).
- **Page timing as the cause of INTRO 1508's larger explosion.**
  On main the page gains at most 0.003 off ADR 0057's tick and shows the cel `PLAYONE` drew at that slot clock; the late look was our square's place on our view, which #1553 and #1556 corrected (§ 5; [journal](../../work/2026-12/1626_intro-1508-explosion/journal.md#2026-12-02-on-main-intro-1508-no-longer-pairs-late)).
- **Pairing every page by the previous frame's slot clock.**
  It scores below ADR 0057's rule on both recordings, losing where two passes ran between the reads (§ 3; [journal](../../work/2026-11/1232_slot-page-offset/journal.md#2026-11-29-a-page-read-after-its-own-passs-copy-shows-the-slot-clock-and-intros-1343-and-2696-lie-in-runs-our-render-dates-late)).

## Open questions

1. What puts INTRO's scene a tick or more ahead of our render at ticks 1300..1349 and 2650..2799 ([`film-segments.md`](../parity/film-scenes/film-segments.md) § 2.3 and § 2.1).
2. What makes LOCATION's ticks-0 rows in ticks 0..499 and 7500..7999 (and less often 750..1499) often show the state a tick before ADR 0057's (§ 5).
3. Whether `DS:0x488A` is ever zero during playback, sending a frame down the `0x4A05` branch.
4. Whether a read after the copy can follow another such read, which the words cannot tell from ADR 0057's case.
5. The cause of the one-tick page lag before the slot words (§ 1).
   A retime (`--retime -1/0/+1`, [`probes.md` § 6](../parity/measurement/probes.md#6-timing-hypotheses-post-hoc-retime)) against the frame-locked dosbox-automation references would separate the two readings: a peak still at one tick counts against the debugger's late tags.
   A read of when the frame step takes the clock relative to its draw would decide the other; matching each page to the render tick it agrees with best cannot resolve one tick ([`capture-dosbox-automation.md`, Ruled out](capture-dosbox-automation.md#ruled-out)).
