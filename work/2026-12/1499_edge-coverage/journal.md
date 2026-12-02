# Journal: how PLAYONE covers an aircraft face's outer edge pixels (#1499)

Every run below is on `main` `1f885c4`, lavapipe (`llvmpipe` in each store's `render.json`), the cloud `captures` archive, on #1434's ten frames: BOMB 958, 1277, 1585, 1904, 2850 and 3158, LOCATION 134 and 1233, LAND 12 and INTRO 1002.
Stores and switches are as the [README](README.md) says; raw output is under [`raw/`](raw/).
"Group" is #1434's colour group of a palette index (`coverage.py` `group`).

## 2026-12-01: Draw order inside the shape is not the cause

- **Question**: is the other-group class (1,894 actor pixels where the capture shows another colour group) a matter of which face `PLAYONE` paints last?
- **Method**: the spike before the plan was rewritten.
  Each other-group pixel was put in a class by its 3 × 3 neighbours: crease (a neighbouring face of the same actor has the capture's group), silhouette (a background neighbour has it) or unexplained.
  At a crease, the spike asked whether the capture shows the face later in the display list.
  [`spike_shift.py`](spike_shift.py) shifted our render by each `(dx, dy)` in `{-1, 0, 1}²`.
  `switches/DBG_LIST_ALL.diff` made `list_ranks` rank every shape, so actors draw in list order (`SORT` still inline first).
  Output: [`raw/spike-edges.txt`](raw/spike-edges.txt), [`raw/spike-shift.txt`](raw/spike-shift.txt), [`raw/spike-listorder.txt`](raw/spike-listorder.txt); #1497's `classify.py` on the default render, [`raw/classify-base.txt`](raw/classify-base.txt).
- **Result**: 594 crease pixels, 1,069 silhouette, 23 crease with another actor, 208 unexplained.
  At the creases the capture shows the later face on 361 and the earlier on 233 (61%), with frames going both ways (BOMB 1277 23 later and 27 earlier, LAND 12 64 and 13).
  8 of the 10 frames are best unshifted; BOMB 3158 gains 17 at `(0, -1)` and LOCATION 1233 52 at `(-1, 0)`.
  List order raises the class from 1,894 to 2,079 (BOMB 787 to 925, INTRO 364 to 457, LAND 133 to 105, LOCATION 610 to 592, though LOCATION 134's actor shrank from 3,510 to 2,955 pixels).
- **Verdict**: ruled out as the main cause: draw order can reach only the crease third of the class, the capture picks the later face only 61% of the time there, and list order makes the class larger.
  A whole-actor offset is ruled out too.
  `SORT` branches in facing order were not tested; they could act only on the crease pixels.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) Ruled out.

## 2026-12-01: The class split again, with every crease neighbour counted

- **Question**: does [`coverage.py`](coverage.py) `edges` give the spike's split, and which way do the crease pixels lean once a pixel's qualifying neighbours are all counted?
- **Method**: `coverage.py edges` on `base-<film>` and `face-<film>`.
  A crease pixel's direction is each qualifying neighbour's, weighted by one over their number; the spike took the first in scan order, from the top left.
  Output: [`raw/edges.txt`](raw/edges.txt).
- **Result**: other group 1,894; crease 594, crease with another actor 23, silhouette ("over": we draw the actor, the capture the background) 1,069, unexplained 208, as the spike found.
  The converse set ("under": our background pixel beside the actor where the capture shows the adjacent actor face's group) is 1,236, as in the spike's own output; the spike's issue comment gave 1,255, a slip in summing it.
  At BOMB's 256 crease pixels, 181.9 of the weight goes to a face below (61.9 straight down, 53.1 below left, 66.9 below right); at INTRO's 193, 116.9 goes to a face to the right (41.0 right, 42.0 above right, 33.9 below right).
- **Verdict**: the baseline holds.
  The spike's below-left lean at BOMB was mostly its scan order: counted evenly, BOMB's crease pixels take the face below and INTRO's the face to the right.
- **Lives in**: [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are).

## 2026-12-01: Where the silhouette pixels sit

- **Question**: on which side of a face, in which quadrant, on which kind of face, and under which part of our drawing are the over and under pixels?
- **Method**: `coverage.py sides` with `base-kind-` and `base-nol-` (the default render with the outline quads dropped).
  Side: the over pixel's off-actor four-neighbours, and the under pixel's on-actor ones turned round, so both name the face's side.
  Control: our silhouette pixels (actor, with an off-actor four-neighbour) whose group agrees with the capture.
  Output: [`raw/sides.txt`](raw/sides.txt).
- **Result**: of the 1,069 over pixels, 840 (79%) are covered by an outline quad alone, against 2,349 of the 5,108 control pixels (46%).
  711 over pixels lie on a face's bottom side and 298 on its top; 930 under pixels on its top and 258 on its bottom.
  By quadrant about the centre (160, 92): over 658 above and 411 below, under 857 and 379; left and right are about even.
  Shallow and steep boundaries are about even (over 495 and 572, under 649 and 587).
  By kind: over 506 on Gouraud faces, 459 flat, 104 other; under 295, 744 and 197.
- **Verdict**: half the silhouette pixels (1,203 of 2,305) are on flat faces, so the flat faces' left walk `0xCC53` had to be modelled (the plan's bar was 10%).
  We draw a row too many at faces' bottoms and a row too few at their tops more often than the reverse, and the over pixels are mostly our outlines.
- **Lives in**: [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are).

## 2026-12-01: `PLAYONE`'s spans as a render, flat faces included

- **Question**: can `PLAYONE`'s span rule, applied to our corner pixels, be drawn and checked so the six candidate rules can be scored?
- **Method**: the plan's Python port and corner dump were replaced by the shader's own walk.
  The fragment walk that `mode13h.wgsl` already runs (`walk_shade`, tested against `stunt_core::sod::gouraud::walk_value`) gives each row's ends from the corners' pixels (`playone_pixel`).
  The switch adds `dbg_member`, which reports whether a fragment is inside its polygon's span.
  With `DBG_SPAN_FLAT=1`, tessellation hands flat polygons to the walk as well, marked by a `0x80` fraction on every corner.
  Their left ends follow `0xCC53` (`dbg_cc53`, read with `mise run re-tool -- disasm 0xCC53 0xCDB0`); Gouraud polygons keep the stepper `0xCB18`.
  The reading, `[Established]` for the instructions, static: for an edge from column `c0` to `c1` over `n` rows, with `s` the 16.16 step `|c1 − c0| / n` by two `div`s, a shallow edge whose column rises writes `c0` on its first row and `floor(c0 + s/2 + s·(k − 1))` on row `k` (`0xCCB5..0xCCDB`), and `c1 − (floor(s) >> 1)` on the polygon's bottom row (`0xCCEC`).
  A shallow edge whose column falls writes `floor(c0 − s/2 − s·k)` from its first row (`0xCD3C..0xCD5F`).
  A steep one moves a column each time an error term starting at `n` and losing `2·|c1 − c0|` a row goes below zero (`0xCCF5`, `0xCD76`).
  Every case but the rising shallow one writes `c1` on the bottom row (`movsw`), and an edge that ends above the bottom hands its last row to the next edge.
  The clipped-top path (`0xCC5C..0xCC82`) and the stop at `[41D2]` were not read.
  Each coverage variant pushes every walked polygon's edges 2 px outward and discards fragments outside the span, so coverage comes from the span rule, not from the rasteriser.
  The push is mitred, keeps depth on the plane through the projected corners, and is capped at five times its length at sharp corners.
  The outline quads are dropped, apart from `ZLINETO` lines.
  `cc53_check.py` compares `dbg_cc53`'s closed forms with a register-level emulation of the loops at `0xCC9C..0xCDAC`.
  `expand_check.py` checks that the pushed fans keep every pixel the unpushed membership render (`base-xc-`) puts inside a span.
  `coverage.py cross` counts the over pixels that render puts outside their polygon's span.
  Output: [`raw/cc53-check.txt`](raw/cc53-check.txt), [`raw/expand-check.txt`](raw/expand-check.txt), [`raw/cross.txt`](raw/cross.txt).
- **Result**: the emulation and the closed forms agree on all 757,890 rows (edges of 1 to 60 rows, columns −200 to +200).
  Both come from the same reading of the instructions, so this checks the transcription, not the reading.
  The pushed M0 render keeps 26,670 of the 26,673 in-span pixels (2 lost at LOCATION 1233, 1 at INTRO 1002).
  A first version pushed corners 4 px from the centroid with their own depth and lost 669 ([`raw/expand-check-first.txt`](raw/expand-check-first.txt)); that the moved vertices tilted each fan's depth plane is the inference the fix bore out.
  In the default render, 961 over pixels lie on walked polygons and 292 of them (30%) are outside the span; of 4,334 agreeing control pixels on walked polygons, 95 are (2.2%).
  Recolouring flat polygons through the walk alone, with coverage unchanged (`base-m0f-`), breaks 9 agreeing pixels near the silhouette and fixes none ([`raw/score-m0f.txt`](raw/score-m0f.txt)).
- **Verdict**: the span model draws as intended.
  On our corner pixels the span rule already leaves out 30% of the over pixels the fill covers, against 2.2% of agreeing ones.
- **Lives in**: this journal, which holds the `0xCC53` reading; [`sod-vm-lines-spans.md` § 8.12](../../../research/playone-exe/sod-vm-lines-spans.md#812-back-faces-the-span-test) points to it.

## 2026-12-01: No span rule tested on our corners explains the silhouette pixels

- **Question**: which rule for turning corners into covered pixels makes the over and under pixels agree with the capture without breaking the agreeing ones?
- **Method**: `coverage.py score` on `base-v10-` to `base-v18-`.
  "Fixed" counts the over and under pixels (2,305) whose group now matches the capture's.
  "Broken" counts the pixels within one pixel of our silhouette that matched before and do not now.
  A frame gains when, near the silhouette, fixed exceeds broken; the whole frame's net is in `raw/score.txt` too (M0's is −373 over the ten frames; the switch walks every per-frame shape, scenery props too, and where the loss falls was not split).
  The plan's bar: a rule explains the class if it fixes at least 60%, breaks at most a tenth as many as it fixes, and gains on at least 8 of 10 frames.
  Output: [`raw/score.txt`](raw/score.txt).
- **Result**:

  | Variant | Fixed (of 2,305) | Over | Under | Broken | Frames gaining | Other group (1,894) |
  |---|---|---|---|---|---|---|
  | M0: as read (truncation toward the centre, ends and rows inclusive) | 531 (23.0%) | 328 | 203 | 476 | 8 | 1,615 |
  | M1: floor instead of truncation | 1,359 (59.0%) | 522 | 837 | 3,032 | 1 | 3,139 |
  | M2: round to nearest | 1,290 (56.0%) | 491 | 799 | 2,054 | 3 | 2,630 |
  | M3: right end exclusive | 779 (33.8%) | 605 | 174 | 1,054 | 5 | 1,265 |
  | M4: bottom row exclusive | 641 (27.8%) | 447 | 194 | 1,033 | 6 | 1,485 |
  | M5: `0xCC53` for Gouraud faces' left ends too | 265 (11.5%) | 83 | 182 | 536 | 2 | 2,047 |
  | M6: rows floored, columns truncated | 1,315 (57.0%) | 523 | 792 | 2,622 | 1 | 2,802 |
  | M7: columns floored, rows truncated | 670 (29.1%) | 337 | 333 | 1,017 | 3 | 2,065 |
  | M0 with our outline quads kept | 494 (21.4%) | 290 | 204 | 208 | 10 | 1,655 |

  An earlier pass walked Gouraud faces only, kept the outlines and pushed corners 4 px from the centroid with their own depth.
  It too ranked M0 first and floor and round last.
- **Verdict**: none of the eight span rules (M0 to M7), nor M0 with our outlines, meets the bar, so the silhouette class is not one of these span rules applied to our corner pixels.
  Of the span rules, M0, `PLAYONE`'s as read, is the best balance, but it breaks nearly as many pixels as it fixes.
  With our outlines kept it fixes 494, breaks 208 and gains on all ten frames: on these frames the M0 span rule plus our outlines is closer to the capture than our rasteriser plus outlines.
  The rules that fix most (M1, M2, M6) move vertex rows, as the top-row and bottom-row lean of the previous entry would ask for, but they break 2,000 to 3,000 agreeing pixels.
  The inference: whatever moves the rows is local to some corners, not one rule for every corner (`[Hypothesis]`).
  Our corners against traced ones are what is left to test; #1530, landing the same day, compared ours with the corners #1518 traced for BOMB ordinal 13 and found two of them a row below `PLAYONE`'s at 1585 and 1904 ([`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are), #1532).
- **Lives in**: [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are), open question 2 and Ruled out; [`render-model.md` § 2](../../../research/parity/drawing/render-model.md) "Rasterisation".

## 2026-12-01: The crease pixels under M0

- **Question**: how many of the 594 crease pixels does the span rule hand to the face the capture shows?
- **Method**: the M0 row of the previous entry, crease pixels only.
- **Result**: 155 of 594 take the capture's group under M0 (BOMB 57, LOCATION 17, LAND 13, INTRO 68).
  The plan's split of each crease pixel by which faces' spans cover it (ours only, the capture's only, both or neither) needs a per-face coverage render, and was not made.
- **Verdict**: the span rule settles about a quarter of the creases, as it does the silhouettes.
  How many of the rest both faces cover, where `PLAYONE`'s paint order would decide, is not measured.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) open question 2.
