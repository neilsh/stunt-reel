# Journal

## 2026-12-02: on main, INTRO 1508 no longer pairs late

**Question.**
Is the capture's explosion at `intro` 1508 larger than ours because of page timing or because of how the explosion is drawn ([`page-timing.md` § 5](../../../research/playone-exe/page-timing.md#5-pages-that-match-a-tick-or-two-off-the-rule), open question 2)?

**Method.**
On `main` `c1e0ff4`, Linux lavapipe in a cloud container: `mise run parity -- --films intro --software-only` (INTRO 0.9569, equal to `expected/lavapipe.toml`'s 0.9568537 to the fourth place), then `mise run parity -- --films intro --no-render --no-build --retime N` for N in -2, -1, 1 and 2 ([`probes.md` § 6](../../../research/parity/measurement/probes.md#6-timing-hypotheses-post-hoc-retime)); the three pages' rows of each `report.json` are [`page-curves.txt`](page-curves.txt).
#1548's [`cel_fit.py`](../1548_intro-2740-explosion-cel/cel_fit.py) `137 12` fitted every cel of slot 12's table to the page and to our store ticks 1505..1511 ([`cel-fit-1508.txt`](cel-fit-1508.txt)); #1549's [`explosion_extent.py`](../1549_early-pages/explosion_extent.py) measured the non-background extent of the three pages and of our render around each ([`explosion-extent.txt`](explosion-extent.txt)).

**Result.**

*1508's late peak is gone.*

| Page | -2 | -1 | 0 | +1 | +2 | #1549 at `f264cd5`, 0 → +2 |
|---|---|---|---|---|---|---|
| 1486 | 0.8949 | 0.8957 | 0.9907 | 0.9807 | 0.9802 | 0.989 → 0.986 |
| 1497 | 0.7559 | 0.7547 | 0.9425 | 0.9466 | 0.9286 | 0.884 → 0.921 |
| 1508 | 0.5904 | 0.5883 | 0.8932 | 0.8962 | 0.7688 | 0.768 → 0.867 |

At the paired tick 1508 scores 0.893, against 0.768 at `f264cd5`; its best offset, +1, gains 0.003, and 1497's, +1, gains 0.004, both far inside the 0.05 cut #1549 used.

*Our square moved onto the capture's.*
The capture's square is cel `0x1F09`, 218 px at (54, -9) (match 1.000, as #1548 found).
Ours at render tick 1508 (state 1507) is the same cel, 216 px at (55, -8) (match 0.939), where #1548's fit at `f264cd5` put it at (57, -7) (match 0.896); index agreement on the page rose from 0.819 to 0.921.
#1566's trace put `PLAYONE`'s square up to about 2 px left of and above ours because `PLAYONE` projects through angle words with their low nibble cleared.
Rendering INTRO at the commits around the view changes and fitting each ([`view-commits.txt`](view-commits.txt)) puts the move on #1553 and #1556:

| Commit | 1497 | 1508 | Our square at render tick 1508 |
|---|---|---|---|
| `e2914ba`, after #1555, before #1553 | 0.8842 | 0.7678 | 216 px at (57, -7) |
| `83e580e`, #1553 (12-bit angle words) | 0.9425 | 0.8547 | 215 px at (56, -8) |
| `fad9ca3`, #1556 (the words blended one by one) | 0.9425 | 0.8932 | 216 px at (55, -8) |

`fad9ca3`'s figures are `c1e0ff4`'s, so nothing since has moved the page.
#1555's stale-page pairing does not touch it: `e2914ba` scores it as #1549 did at `f264cd5`.

*What is left is a pixel on each side.*
The extent proxy at 1508 now spans x 59..264, y 10..178 against the capture's 58..265, 9..178 (area 25,657 against 25,993; ours at 1509 is 57..265, 9..178, 26,026); at 1497, 74..221, 23..173 against 74..222, 23..174; at 1486 ours matches to a pixel.
So the capture's explosion is still a pixel or two wider than ours at the paired tick, as the fit's 216 against 218 px says: the capture's square spans x 54..271 and ours 55..270, the same centre, ours a pixel short on each side.
The opaque extent agrees: the capture's 208 columns are 0.954 of its 218 px square, and ours, 206 columns, are that share of 216 px, so the shortfall is in our drawing, not the fit; #1566's dump put our quad at 217.99 px at this state (its size should come from the eye's distance, which #1553 and #1556 do not change, `[Hypothesis]`: no dump on the current view was made), so our raster draws about 2 px less than its geometry, the open "size against its geometry" question.

**Verdict.**
Drawing, not page timing, at this page (`[Bounded Observation]`, one approach of one film): on main the page gains at most 0.003 off ADR 0057's tick, and its cel is the one `PLAYONE` drew at that slot clock (#1566).
The late-looking explosion was the square's place on our view, which #1553 and #1556 corrected (+0.125 SSIM on the page); a 2 px size gap at the same centre remains, the "size against its geometry" question of [`sod-animate.md`](../../../research/playone-exe/sod-animate.md) Open questions.

**Lives in.**
[`page-timing.md` § 5](../../../research/playone-exe/page-timing.md#5-pages-that-match-a-tick-or-two-off-the-rule) and its Ruled out.

## 2026-12-02: #1569's integer square and the blit's phase, again on the corrected view

**Question.**
#1569 parked `PLAYONE`'s integer square and `0x7DE6`'s sampling phase because `intro:1508` fell past the per-frame guard while our square sat 2 to 3 px right of and below the capture's; now that it sits within a pixel, does either adopt?

**Candidate.**
#1569's [`DBG_SPRITE_SQUARE`](../1569_explosion-integer-square/switches/DBG_SPRITE_SQUARE.diff), applied unchanged and never committed: `0` the baseline, `1` the integer square on our view, `2` that square at the blit's phase, `3` our exact quad at the blit's phase.

**Track and targets.**
Evidence-backed (`--track evidence`), `0x7DE6`'s rule as #1569 read it; #1569's targets: `--target intro:1487-1516 --target intro:2716-2744 --target ctry:851-885`.

**Result.**
Sweep [`sweeps/integer-square-and-phase.toml`](sweeps/integer-square-and-phase.toml), lavapipe, every reference film, on `c1e0ff4` with the switch applied.
None adopts; the guard frame is `intro:1508` again, falling as it did under #1569: `1` -0.0284, `2` -0.0382, `3` -0.0369, with target-frame SSIM -0.0042, +0.0025 and +0.0043.
Target-frame SSIM is #1569's to 0.0001 and the film scores moved with main (INTRO 0.9501 there, 0.9569 here), but at 1508 the figures repeat: #1569's baseline row for `intro:1508` is 0.8932202, this round's too, which is `fad9ca3`'s score (entry above), so #1569's build appears to have held #1553 and #1556 (inferred from that one frame).
#1569's journal placed our paired quad at (56.13, -7.06) from #1566's dump, which predates #1553; on the view both sweeps ran on, our square at 1508 is 216 px at (55, -8), the capture's 218 at (54, -9), one centre.
On that geometry the half-pixel phase shifts our 2 px smaller square right and down inside the capture's, and the integer square truncates our size rather than adding the missing 2 px, so neither closes the size gap that costs the page; the pictures are #1569's ([intro 1508](../1569_explosion-integer-square/images/intro-1508-sampling-phase.png)).

**Verdict.**
Negative, as #1569's: not adopted, the switch reverted.
The premise for sweeping these candidates again, "once our square sits where `PLAYONE`'s does", held already at #1569's run; what is left at 1508 is our square's size, so a candidate for this page has to explain why our raster draws 2 px under its geometry before the phase can be judged there.

**Lives in.**
[`sod-animate.md`](../../../research/playone-exe/sod-animate.md) Ruled out and Open questions.
