# Journal

## 2026-12-02: the props loss re-ranked on the current tree

- **Question**: which prop shapes carry the `props` loss on `location`, `bomb` and `ctry` (and `intro`, `land`) since #1064, #1066 and #1163, and, for the costliest, whether each loses to timing, to motion, or in place, and whether at an edge or inside.
- **Method**: `main` at `f264cd5` (crates tree `70427cb` with the switches below; every film's SSIM and IoU within 0.0000001 of `expected/lavapipe.toml`, measured on crates `79b2b09`), cloud lavapipe (`/usr/share/vulkan/icd.d/lvp_icd.json`, `--software-only`), `mise run parity -- --films location,bomb,ctry,intro,land`.
  The ranking is each report's `mean_loss_by_shape_scored` ([`ranking.csv`](ranking.csv)); each film's largest classes and its `unattributed` key are in [`ranking-classes.txt`](ranking-classes.txt).
  [`DBG_SHAPE_DUMP_FILE`](switches/DBG_SHAPE_DUMP_FILE.diff) appends every frame's per-shape loss to a CSV when the render is rescored with `--no-render --no-build`.
  `--retime -1` and `--retime +1` rescored `bomb`, `location` and `ctry`; a frame's "±1-tick drop" (its SSIM minus the mean of the two retimed SSIMs) measures how far its picture moves in a tick ([`motion.txt`](motion.txt)).
  [`edges_split.py`](edges_split.py) read each render's `shapes.zst`, index plane and the capture at the scorer's pairing, and split each costliest shape's disagreeing pixels on its 12 costliest frames into near-miss and real, with the near-miss direction ([`edges.txt`](edges.txt)).
- **Result**:
  - `location`: SSIM 0.9249, `props` 0.03942 (52% of `1 - SSIM`) over 1,019 shapes; the worst, the railway track 1745, holds 0.00157 (4.0%), the ten worst 21.6%.
    `bomb`: SSIM 0.9334, `props` 0.03462 (52%) over 137 shapes; 1737 0.00448 (12.9%) and 1756 0.00443 (12.8%) lead, the ten worst hold 64.5%.
    `ctry`: SSIM 0.9505, `props` 0.02787 (56%) over 94 shapes; 926 0.00910 (32.7%), 917 0.00401 (14.4%), the ten worst 81.0%.
    `intro` (`props` 38% of its loss): 928 holds 42.3% and 920 29.2%; `land` (41%): 1867 30.2% and 521 18.9%.
  - Against #989's ranking on `3e53f767`, `location`'s canyon rocks 1145, 1164, 1179, 1162 have left its ten worst; `bomb`'s `props` fell from 0.0597 to 0.0346 and its trees 545 and 542 from 0.00423 and 0.00230 to 0.00155 and 0.00081.
  - Whole-tick timing is a small part of the costliest shapes now: frames where `--retime -1` or `+1` scores more than 0.005 higher carry 0% to 5% of each of `bomb`'s eight costliest shapes, 1% to 14% of `ctry`'s eight, and 0% to 7% of `location`'s, except 525 (27%) and 996 (24%).
  - Motion carries `bomb`'s: the half of its scored frames whose picture moves most in a tick carries 72% of its `props` loss (0.0414 and 0.0569 a frame against 0.0199 and 0.0194 for the still half); on `location` the halves carry 52% and 48% of it, on `ctry` 50% and 50%.
    By shape, frames with a drop above 0.02 carry 89% of `bomb` 1754's loss, 90% of 1654's and 73% of 1737's, against 27% of 1650's and 32% of 1648's (the static opening shots).
  - The costliest shapes lose at their edges: on each one's 12 costliest frames, 0.4% to 9.2% of its own pixels differ from the capture (`location` 1745: 26.4%), and the capture's index lies in one of our 8 neighbours on 78% to 99% of those for 18 of the 21 shapes (the others: `ctry` 915 36%, `location` 525 62%, `bomb` 1637 68%).
    Counting each axis apart and leaving out ties (the capture's index in ours on both sides, common on one-pixel lines: 3,036 row ties on `bomb` 1754), the row direction differs by shape, within a film too: the capture sits a row up on `bomb` 1737 (4,495 up against 803 down), 1648, 545, 1654 and `location` 1745 (22,880 against 1,416) and 1835, a row down on `bomb` 1754 (3,126 against 847) and `ctry` 610; it sits a column left on 20 of the 21, by 1.5 to 1 or more on 16 (`bomb` 1650 4,428 against 48; narrowly on `bomb` 1756, 963 against 751, and 1754, 2,323 against 1,562; `location` 525 is even).
- **Verdict**: control (diagnosis).
- **Lives in**: [`prop-shape-loss.md`](../../../research/parity/drawing/prop-shape-loss.md) § 1 and § 2.

## 2026-12-02: BOMB's chase frames lose a sub-pixel registration

- **Question**: why `bomb` 2927, 2971, 3015 and 3059 lose: in the 2026-12-01 worst-frame survey (#1550; project files `worst-frames-2026-12-01/retime-minus2-to-plus2.txt`) they score 0.868, 0.812, 0.868 and 0.856 and peak sharply at offset 0 (2971: 0.450, 0.576, 0.812, 0.619, 0.469 at -2..+2); whether a whole-frame shift, a sub-tick phase or the 12-bit view angles (#1553) explain them.
- **Method**: same tree and renders as the entry above; [`bomb-chase-frames.txt`](bomb-chase-frames.txt) holds every figure.
  `mise run frame -- --film bomb --ticks 2927,2971,3015,3059 --software-only --var ...` with [`DBG_TICK_FRAC`](switches/DBG_TICK_FRAC-and-DBG_SLICE_TICKS.diff) (a fraction of a tick added to the sampled time, after the scorer's pairing) and [`DBG_BAM12`](switches/DBG_BAM12.diff) (every slot angle word's low 4 bits cleared before conversion, so at slice keyframes only: our ticks between keyframes interpolate eye and target, not the words); a script counted the pixels of each panel (rows 6 to 169, columns 6 to 313) whose colour equals the capture's, and the best whole-frame shift in -3..3 px.
  `DBG_SLICE_TICKS` wrote the film's slice ticks.
- **Result**:
  - In the same survey 2927 scores 0.538 and 0.587 at -1 and +1.
  - `props` is 0.0998 to 0.1664 of each frame's loss (2971: 0.1664 of 0.1876), led by the red road 1754 on all four (0.0164 to 0.0560); 1754's differing pixels on them are 99% near-miss, the capture's road a row lower than ours (1,638 against 93, with 1,426 ties).
  - No whole-frame shift recovers them: the best shift adds nothing on 2927 and 3015, 0.0096 on 2971 (one column) and 0.0232 on 3059 (a column and a row); per region the best shift is (0,0) or one pixel and differs between regions.
  - Sub-tick phase in ±0.5 tick: a quarter tick either way lowers each frame (2927 0.9192 at 0, 0.8444 and 0.9101 at -0.25 and +0.25); at finer steps 2927 peaks at +0.10 (0.9455) and 2971 rises to the grid's end at +0.15 (0.9155, against 0.9040; +0.25 gives 0.8961), while 3015 spreads 0.0066 (best +0.05) and 3059 is best at -0.05 to 0.
    The four lie 0.4 to 0.8 of the way through 10- to 14-tick slices (2923..2933, 2965..2976, 3008..3018, 3048..3062), and over `bomb`'s moving frames (drop above 0.02) the mean SSIM by position in the slice runs 0.9248 on keyframes (3 frames), 0.9359, 0.9229, 0.9172, 0.9136 by quarter: the keyframe figure, above three quarters and below the first, rests on 3 frames, too few to compare.
  - `DBG_BAM12=1` raises 2927 from 0.9192 to 0.9426 and lowers 2971, 3015 and 3059 by 0.0112, 0.0120 and 0.0103.
- **Verdict**: control (diagnosis).
  The four frames lose a sub-pixel registration of the world that varies across the frame and between frames, in a shot whose picture moves several pixels a tick; neither a whole-frame shift, a single sub-tick phase nor 12-bit keyframe angles removes it.
  The keyframe-only `DBG_BAM12` does not test #1553's per-tick form, so it neither supports nor rules it out.
- **Lives in**: [`prop-shape-loss.md`](../../../research/parity/drawing/prop-shape-loss.md) § 3.
