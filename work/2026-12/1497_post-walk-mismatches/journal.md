# Journal: aircraft mismatches left after the edge walk (#1497)

Every run below is on `main` `d27cf3d` (`crates` tree `77308f6`, after #1487's edge walk), lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)` in each store's `render.json`), the cloud `captures` archive `v2/captures-08307708de886a7f`, on #1434's ten frames: BOMB 958, 1277, 1585, 1904, 2850 and 3158, LOCATION 134 and 1233, LAND 12 and INTRO 1002.
Stores and switch are as the [README](README.md) says; raw output is under [`raw/`](raw/).

## 2026-12-01: The remaining mismatches by class

- **Question**: of the 6,164 actor mismatches #1465 left, how many are another colour group, a face-level shift, or ramp phase, and which leads?
- **Method**: #1434's [`summ.py`](../1434_aircraft-shading/summ.py) on `base-<film>` ([`raw/summ.txt`](raw/summ.txt)), then [`classify.py`](classify.py) (#1434's classes, plus each class's pixels off by one index) on `base-<film>` and `face-<film>`.
  Output: [`raw/classify.txt`](raw/classify.txt).
- **Result**: 6,164 mismatched of 29,824 actor pixels, frame by frame as #1465's variant 3 (BOMB 3,090, LOCATION 1,488, LAND 400, INTRO 1,186), so the switch left the default render unchanged.
  Ramp phase (face median 0) 2,477 (1,286 at a face edge), 1,944 of them off by one index; another colour group 1,894 (1,782 at an edge); face shift (median not 0) 1,793 (956 at an edge), 914 off by one.
  Before the walk (#1434): 3,562, 1,893 and 5,008.
  By film: BOMB ramp phase 1,461, other group 787, shift 842; LOCATION 809, 610, 69; LAND 75, 133, 192; INTRO 132, 364, 690.
  INTRO 1002's differences lean one way: of its mismatches 319 are `capture - ours` = +1 against 26 at -1, and 259 at +2 against 31 at -2.
- **Verdict**: ramp phase now leads (40%), mostly one index; over the ten frames the walk took most of the face shifts (5,008 to 1,793; INTRO 1002's mismatches rose, 1,151 to 1,186) and left the other-group pixels as they were (1,893 to 1,894).
  65% of the mismatches (4,024) sit at a face edge.
- **Lives in**: [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are).

## 2026-12-01: Single-corner renders through the walk are not weights

- **Question**: can #1434's per-corner weight renders run through the walk, so the level fit models the walk?
- **Method**: the switch first set the walked polygon's 8.8 corner values too (corner `k` `120 << 8`, others 0; 120, not #1434's 250, because the walk takes differences as signed 16-bit words).
  Summed the six weight renders over each fitted face's interior at BOMB 958.
- **Result**: the sums ran from 119 to 140 on ordinal 31, to 162 on ordinal 40; one row of ordinal 31 read 120 on four pixels in corner 1's render while corner 0's rose 10, 20, 30, 40 across them.
  The fits to our own render missed by up to 2.4 index RMS and returned levels such as -640.
  With the walk left out of the weight renders (the fan, as #1434 drew them), the sums are 119 to 121 on those faces.
- **Verdict**: ruled out as a method: the walk is not linear in its corner values, so a pixel's value is not a weighted sum of single-corner renders.
  Read from `gouraud.rs` (not tested apart), the right walk's half step ahead or behind and its steep or shallow branch both depend on the edge's values, and the edge and span steps truncate and wrap at 16 bits, any of which would do this.
  The fit below takes fan weights; on graded faces our walk-drawn render's fit to them misses by a median 0.39 index RMS (90th percentile 0.73), against 0.29 (0.39) for #1434's fan-drawn render; the capture is fitted with the same weights, so the comparison carries the same approximation on both sides.
- **Lives in**: this journal.

## 2026-12-01: Per-vertex levels fitted after the walk

- **Question**: with the walk drawing our render, how far are the fitted vertex levels from the capture's?
- **Method**: [`vfit.py`](vfit.py) on `base-`, `face-` and fan-drawn `w<k>-<film>`: per face with 12 or more interior same-group pixels, levels fitted to our render and to the capture, both plus 0.5 since both floor; a vertex agrees within ±0.5.
  Faces are split by our fitted levels, "uniform" (spread 0.3 or less: flat faces and Gouraud faces with one level) or "graded" triangles and polygons.
  Output: [`raw/vertex-fit.txt`](raw/vertex-fit.txt).
- **Result**: 116 faces fitted, 27 rank-deficient skipped (#1434: 116 and 27).
  Uniform (44 faces): 145 of 148 vertices agree, 3 within one level.
  Graded triangles (33 faces, 1,268 mismatched pixels): of 99 vertices 65 agree, 19 within one level, 15 beyond.
  Graded polygons (39 faces, 1,831 mismatched pixels): of 162 vertices 119, 21 and 22.
  The 36 vertices printed beyond 1.5 (the 37th prints as -1.5) lie on 19 faces: 10 on BOMB (BOMB 1277 ordinal 8 by -7.9, +3.9 and -4.6; ordinal 6 by -2.3, -2.9, +2.2 and -7.8), 5 on INTRO 1002, each by +1.8 to +2.9 on two corners (ordinal 172 also -2.5 on a third), 3 on LOCATION (134 ordinal 24 by -22.9 on a 30-pixel triangle whose capture fit misses by 3.5 RMS) and LAND 12 ordinal 6 (+10.4, -2.9, +3.8).
- **Verdict**: 70% of graded vertices agree within half a level (184 of 261; 80% of all fitted vertices, 329 of 409).
  #1434 had 110 of 229 Gouraud vertices within the dropped fraction, but its classes (decoded kind) and window (0 to 1) differ, so the two shares are not like for like, and how much of the change the walk made is not measured.
  Of the 36 vertices shown beyond 1.5 levels, 25 are within 3.5 and 11 more (up to 22.9), in both directions on BOMB, LOCATION and LAND and upward on INTRO but one corner.
- **Lives in**: [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are) and open question 1.
