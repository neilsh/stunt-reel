# Journal

## 2026-12-02: the view switches in the film step that decodes it, and the two cut mismatches were the tag pairing

**Question.**
When does `PLAYONE` apply a `view_obj` switch relative to the film tick that carries it, and does one rule explain LAND 419 (the capture showing the next shot a tick before our render, [`framing-and-actors.md`](../../../research/parity/drawing/framing-and-actors.md) open question 6) and BOMB 3302 (our camera cutting a captured frame before the capture's, [`attribution.md`](../../../research/parity/surveys/attribution.md) open question 7)?

**Method.**
The plan is [`plan.md`](plan.md).
On branch `claude/project-thread-g25onx` at `c1e0ff4`, Linux lavapipe in a cloud container, with the pinned seven reference captures (`mise run cloud-assets -- fetch --replace-unmarked`).

* *The cuts.* `FilmTimeline::slices()` (`stunt-core`) on each Patch 3 `VAULT` film, through a scratch program printing each slice whose camera has `cut_from_previous`: [`cuts.txt`](cuts.txt), 36 cuts on the seven films.
  The program, outside the repository, was:

  ```rust
  let t = FilmTimeline::from_bytes(&std::fs::read(path)?)?;
  for s in t.slices() { if s.record.camera.cut_from_previous { println!("{}", s.tick); } }
  ```

* *The pages near a cut.* [`cut_join.py`](cut_join.py) reads each capture's `meta.json` and lists every page whose paired state (`render_tick - 1`, ADR 0057) lies within 3 ticks of a cut: [`cut-join.txt`](cut-join.txt).
  A *witness* is a page whose state is the cut tick or the tick before it, so that a one-tick difference in when the view switches would change the shot it shows.
* *The profiles.* For each witness, `mise run frame -- --no-build --software-only --film <film> --ticks <the tick's neighbours>` rendered the ticks around its `render_tick`, and [`cut_pages.py`](cut_pages.py) printed the fraction of the 320 × 185 viewport whose palette index matches the capture at render offsets -3..+3 from ADR 0057's tick: [`cut-pages.txt`](cut-pages.txt).
  `mise run parity-probe -- register --time-reach 3 --with-props` on the same stores found the best time offset on backdrop edges, and on LOCATION 7580's.
* *The code.* `mise run re-tool -- disasm` over the per-frame call `0x49F9..0x4A52`, the film step `0x3A72..0x3BED`, the record decode `0x3C94..0x3D90` and the snapshot copy `0x39AE..0x3A00`; `mise run re-tool -- callers 0x13E7` and `xref 0x1A`.

**Result.**

*Both reported mismatches were the tag pairing.*
LAND's cut is a zero-duration slice at tick 419 (slice 47, after slice 46 at 419, 8 ticks after 411); BOMB's at 3301 (slice 330, after slice 329 at 3301, 14 ticks after 3287).
Our sampler shows the old shot at 418 and 3300 and the new one from 419 and 3301.
LAND's page 419 reads `slot_clock` 419, `slot_ticks` 0, so ADR 0057 dates it to state 419, the new shot, which the capture shows; the tag pairing (`t - 1`, 418) gave the old shot.
BOMB's page 3302 reads 3301 and 1, so state 3300, the old shot, which the capture shows; the tag pairing (3301) gave the new one.
The 2026-11-22 and 2026-11-23 observations predate the slot words (captured 2026-11-27), so each sign is the tag's error on that page.

*Every witness shows the shot our sampler gives its state, with the step at the cut.*
`cut-join.txt` holds 23 pages within 3 ticks of a cut on six films (CTRY's one cut has none); 7 are witnesses, 4 at the cut tick and 3 the tick before.
Index agreement by render offset from ADR 0057's tick (the cut falls between the offsets where it jumps):

| Page | Cut | Words (clock, ticks) | State | Shot | -1 | 0 | +1 |
|---|---|---|---|---|---|---|---|
| INTRO 760 | 760 | 760, 1 | 759 | old | 0.992 | 0.999 | 0.000 |
| INTRO 2630 | 2630 | 2629, 0 | 2629 | old | 0.971 | 0.971 | 0.043 |
| BOMB 3302 | 3301 | 3301, 1 | 3300 | old | 0.928 | 0.990 | 0.096 |
| INTRO 3081 | 3078 | 3081, 3 | 3078 | new | 0.022 | 0.973 | 0.934 |
| LAND 419 | 419 | 419, 0 | 419 | new | 0.426 | 0.993 | 0.992 |
| BOMB 221 | 219 | 220, 1 | 219 | new | 0.252 | 0.988 | 0.988 |
| BOMB 2751 | 2750 | 2751, 1 | 2750 | new | 0.094 | 0.960 | 0.925 |

On all seven, offset 0 matches at 0.960 or more, and the offset on the far side of the cut at 0.43 or less.
`register` ([`register.txt`](register.txt)) puts the best time offset at 0 on five, ties -1 with 0 on INTRO 2630 (both the old shot), and finds no backdrop edge on INTRO 760.
A view lagging the slots by one tick would give the four new-shot witnesses the old shot (their -1 column), and one leading would give the three old-shot witnesses the new one (their +1 column).

LOCATION 7580 (cut 7578, state 7580, two ticks into the new shot, not a witness) matches best a tick early by index agreement (0.935 at -1, 0.911 at 0, 0.319 at -3 across the cut), while `register`'s backdrop edges put it at 0; it is a `slot_ticks` 0 row in ticks 7500..7999, the run of [`page-timing.md` § 5](../../../research/playone-exe/page-timing.md#5-pages-that-match-a-tick-or-two-off-the-rule) whose ticks-0 rows often match a tick before ADR 0057's; that it shares that run's cause is an analogy, not tested, but its offset is not cut timing.

*In the code, the switch is written by the film step that decodes its slice, and read by the render of the same per-frame call.*

* The per-frame call `0x49F9` sets `BX = 0x4888` (`0x49FE`) and calls the film step `0x3A72` on that record (`0x4A07`), then the slot pass `0x13EA` with `SI = 0x4888` (`0x4A14..0x4A17`), then loads `AX = [0x4888 + 0x1A]` (`0x4A2F..0x4A32`) for the render step `0x0EE9` (`0x4A35`).
  So in playback the film step decodes into `0x4888` itself, not into `0x474A` for a later copy.
* The film step decodes a record through `0x3C94` (calls at `0x3ACC`, `0x3AD2`, `0x3B1C`, `0x3B82`, `0x3B99`).
  `0x3C94` dispatches opcodes `0x90..0x97` at `0x3D05..0x3D0F` to `0x3D72`, which writes `[bx + 0x1A] = opcode - 0x90` (`0x3D7B..0x3D7F`) when the word `[bx + 0x1C]` is nonzero, and skips the write otherwise.
* On the forward path, after decoding a record at `0x3B1C` the step jumps back to `0x3A88` (`0x3B29`), which compares the clock's offset into the slice with the slice's length (`0x3AE4`) and decodes the next record while it is not less; a zero-duration slice has length 0, so the step decodes it, and the cut it carries, in the same call that reaches its tick.
* The snapshot copy `0x39AE` copies `[0x4764]` (`0x474A + 0x1A`) to `[0x48A2]` (`0x39DB..0x39DE`); its callers are the slot pass entry `0x13E7` at `0x1401` while byte `0x2276` is set, the zero-length path at `0x3B71` while byte `0x2281` is set (`0x3B0F..0x3B14`), and the paths at `0x3F93..0x3FAD` and `0x3FD0..0x3FDF`, which run the film step on `0x474A` (`BX = 0x474A`), then `0x13E7`, then the copy.
  Two of them are reachable from the per-frame call: the slot pass `0x13EA` reaches `0x1401` while the deferred-call count `0x2366` is nonzero and byte `0x2276` is set, and the film step reaches `0x3B71` while byte `0x2281` is set and the next slice has length 0.
  `xref` finds `0x2281` set at `0x3F48` and `0x3F6F` and cleared at `0x3FB0`, and `0x2276` cleared at `0x403D` with no setter found; neither byte's value in playback was read.

So, where neither gated copy runs, the slots' fraction and the view come from one film-step reading of the clock, and the page shows the view of the state ADR 0057 dates it to; the seven witnesses agree with that path.

**Verdict.**
Our sampler's rule, that the view switches at the tick of the slice that carries it, holds on all seven witnesses, so it does not change; no sweep was run.
The two mismatches were the tag pairing ADR 0057 replaced.
What the word `[bx + 0x1C]` holds, which gates the switch, and the playback values of `0x2276` and `0x2281`, which gate the two copies, were not read; every witness switched.

**Lives in**: [`timeline-and-ticks.md` § 3.2](../../../research/formats/concepts/timeline-and-ticks.md#32-director-cut-suppression), [`framing-and-actors.md` § 4](../../../research/parity/drawing/framing-and-actors.md#4-background-misregistration-is-neither-one-time-offset-nor-one-page-shift), [`attribution.md`](../../../research/parity/surveys/attribution.md#open-questions), [`prop-shape-loss.md`](../../../research/parity/drawing/prop-shape-loss.md), [`memory-map-main.md`](../../../research/playone-exe/memory-map-main.md).
