# Journal: which explosion cel PLAYONE draws at INTRO 2740 (#1548)

## 2026-12-02: the paired render draws the capture's cel; the square is about a tick later

**Question.**
Which `OP_ANIMATE` cel does `PLAYONE` draw at `INTRO` page 2740, where the 2026-12-01 worst-frame sheet showed ours as a different, brighter cel, and is the explosion at page 1508, which #1549 found a tick or two bigger in the capture, the same case?

**Method.**
`main` at `87f76b8` (`crates/` tree as committed), rendered on the cloud container's lavapipe with `mise run parity -- --films intro` (`intro ssim 0.9272`), against the data root's `vault-intro` capture and archive.
[`cel_fit.py`](cel_fit.py) `249 16` (page 2740, slot 16) and `137 12` (page 1508, slot 12) prints the slot's creates and `animate` keys from `INTRO.FLM`, then fits every cel of the slot's `OP_ANIMATE` table to the capture's page and to our store ticks from the paired render tick −3 to +3.
A fit stretches the cel as `0x7DE6` does (16.16 source steps of `width / size` and `height / size`, index 0 transparent; [`sod-animate.md`](../../../research/playone-exe/sod-animate.md) § 3) and slides it over rows 0..184; its score is the share of the cel's opaque pixels inside the view whose index equals the page's, at the best size (140..279 px) and top-left corner, searched in steps of 4 and then ±3 in steps of 1.
Our render draws the sprite as a filtered quad, not by that stepping, so its best score is lower and its size and corner are approximate to a pixel.
It also prints each store tick's index agreement with the page over rows 0..184, overall and outside the capture's fitted square.
Output: [`cel-fit.txt`](cel-fit.txt).
The paired render tick is the score's, `slot_clock - slot_ticks + 1` (ADR 0057); the run's `report.json` gives page 2740 SSIM 0.7734559 and index agreement 0.8285811, the store tick 2739 agreement below to four places, not tick 2740's; page 1508, 0.7678411 and 0.8187669, tick 1508's.

**Result.**

| Page | Paired tick | Capture: cel, score, size, corner | Ours at the paired tick | Ours a tick later |
|---|---|---|---|---|
| 2740 | 2739 | `0x1F08` (index 7), 0.973, 172, (60, 20) | `0x1F08`, 0.852, 171, (62, 21) | `0x1F07`, 0.868, 172, (60, 20) |
| 1508 | 1508 | `0x1F09` (index 8), 1.000, 218, (54, −9) | `0x1F09`, 0.896, 216, (57, −7) | `0x1F09`, 0.899, 219, (55, −9) |

* **The cel is right at both pages.**
  At the paired tick our render draws the capture's cel.
  The 2026-12-01 sheet for page 2740 drew our store tick 2740, the tag, which draws `0x1F07` (the brighter cel); its script (`worst-frames/worst_frames.py` in the project files) loads the render at `film_tick`, while the score pairs `render_tick`.
  [`images/intro-2740-explosion-cel.png`](images/intro-2740-explosion-cel.png) shows the capture, our tick 2739 and our tick 2740, rows 0..184 and columns 40..249 at 2×.
* **The word rule holds against the capture.**
  Slot 16 keys its word to 51200 at tick 2736 and 4096 at 2744, and is re-created (flags `0x23`) in the slice that keys 4096.
  The paired state, 2738, is 2/8 of the way through that slice, so the word falls to 51200 − 47104 × 2/8 = 39424 and the frame is `(12 × 39424) >> 16` = 7, `0x1F08`, the capture's; a word that wrapped up through 65536 instead would be 55808, frame 10.
  So the fall does not wrap, as § 2 reads `0x3EF8..0x3F13`, and that re-create does not reset the word to 0 (frame 0); one page.
  At 1508 the word rises from 43008 (tick 1506) to 63488 (1517); our ticks 1508 to 1510 draw frame 8, the capture's.
* **The square is about a tick later in the capture.**
  At both pages the capture's square is 1 to 2 px larger and its centre 1.5 to 2 px left and 0.5 to 1 px up of ours at the paired tick: centres (146, 106) against (147.5, 106.5) at 2740, (163, 100) against (165, 101) at 1508.
  Ours a tick later puts its corner and size within a pixel of the capture's at both (exactly at 2740; at 1508 its centre, (164.5, 100.5), is 1.5 px right).
  At 2740 the rest of the page also agrees better with our tick 2740 than with 2739 (0.9362 against 0.9187 outside the capture's square), while the cel is tick 2739's; at 1508 the rest is uniform ground and agrees equally (0.9966) at every tick.
  At 1508 our ticks 1509 and 1510 draw the capture's cel too, consistent with `--retime +2` raising that page (0.768 to 0.867 in the 2026-12-01 table); at 2740 the cel changes every tick, so no retime helps.

**Verdict.**
Control: no candidate was scored.
The issue's premise, a wrong cel, is ruled out at the paired tick.
What is left is the square's size and place, by one of two readings that both pages fit: the cel's word lags the slot's position by a tick in `PLAYONE`, or `0x8073`'s rounding and the fixed-point size formula draw the square larger and further left than our quad.
A trace that reads `work:0x8124`, the projected point and the size at the blit settles it: [#1566](https://github.com/neilsh/stunt-reel/issues/1566).

**Lives in.**
[`sod-animate.md`](../../../research/playone-exe/sod-animate.md) § 2 (the word rule against the capture), Ruled out (a wrong cel at 2740) and Open questions (the square a tick later).
