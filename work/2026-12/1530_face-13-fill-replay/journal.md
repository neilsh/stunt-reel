# Journal: replay PLAYONE's fill for BOMB face 13 from the traced corners (#1530)

Every run below is on `main` `1f885c4`, lavapipe (`--software-only`), the cloud `captures` archive, with the switches the [README](README.md) names.

## 2026-12-01: The walk port reproduces our render

- **Question**: does [`walk.py`](walk.py), a Python port of `walk_value` with the span table's coverage added, compute what the renderer's walk does, so that its replay of `PLAYONE`'s inputs can stand for `PLAYONE`'s fill?
- **Method**: gate 1, `python -I walk.py`: every case of `gouraud_tests.rs`.
  Gate 2, [`replay.py`](replay.py): the port fed our face-13 corners ([`corners.py`](corners.py)) and our 8.8 levels (#1518's) at BOMB 1585, 1904 and 2850, against our render's indices on our face's pixels.
- **Result**: gate 1 passes all 17 cases (`0x1354` on `RISING` at `[2, 2]` among them).
  Gate 2: 0 of 63, 0 of 56 and 0 of 72 pixels differ ([`raw/replay.txt`](raw/replay.txt)).
- **Verdict**: control: the port is the renderer's walk on these faces, so a replay of other inputs through it is what the walk would draw from them.
  `[Bounded Observation]`: one face, three frames.
- **Lives in**: this folder (a tool, not a finding).

## 2026-12-01: Our face-13 corners sit up to a row below PLAYONE's

- **Question**: are our screen corners for BOMB ordinal 13 (stream offset `0x05FA`, slots 18 to 21) the ones `PLAYONE` hands its filler, and which traced frame drew captures 1585, 1904 and 2850?
- **Method**: [`corners.py`](corners.py) on renders over ticks 1584 to 1612, 1900 to 1914 and 2848 to 2888 ([`raw/corners.txt`](raw/corners.txt)): each corner the modal value over the face's pixels in the `DBG_CORNER` render.
  [`align.py`](align.py) against #1518's [`trace-1585.txt`](../1518_bomb-actor-light-trace/raw/trace-1585.txt), [`trace-1904.txt`](../1518_bomb-actor-light-trace/raw/trace-1904.txt) and [`trace-2850.txt`](../1518_bomb-actor-light-trace/raw/trace-2850.txt): for each traced frame, our ticks with the same four columns ([`raw/align.txt`](raw/align.txt)).
- **Result**: every traced frame's columns are ours at some tick, the traced film tick 0 to 5 ahead of our render tick in 1588 to 1610 (traced 1588 is ours at 1585 only, 1610 ours at 1607 to 1610); at 2852 to 2885 the corners hold still and so do ours.
  Rows, ours minus `PLAYONE`'s, corners 0 to 3: `0, 0, +1, +1` at traced 1588 to 1595, `0, 0, +1, 0` at 1599 to 1610, `0, +1, +1, 0` at 1911, `0, 0, 0, 0` at 2852 to 2885.
  Every row that differs is ours one lower.
  Capture 1585 (render tick 1585) pairs with traced 1588; capture 1904 with traced 1911, the one hero frame traced in that window, our corners being the same from 1900 to 1909 (our render draws no face-13 pixel at 1910 to 1914, so the pairing rests on the columns); capture 2850 with 2852.
  Our face draws 63, 56 and 72 pixels, while the span table of the same corners covers 83, 83 and 101 (the rest are drawn as neighbouring faces in our render).
- **Verdict**: our top edge (corners 1 and 2, levels 54 and 53) sits a row low at 1904, and corner 2 (with corner 3 at 1588 to 1595) at 1585; at 2850 all four agree.
  `[Bounded Observation]`: one film, one face, Patch #3.
- **Lives in**: [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are); the cause is [#1532](https://github.com/neilsh/stunt-reel/issues/1532).

## 2026-12-01: PLAYONE's traced inputs through the walk give the capture

- **Question**: fed the traced corners and 8.8 levels, does the walk give the capture's face-13 pixels, and so is ordinal 13's difference in the corners, the frame pairing or the fill rule?
- **Method**: [`replay.py`](replay.py) ([`raw/replay.txt`](raw/replay.txt)): `walk.fill` of the traced frame's corners and levels against the capture, on the pixels the replay covers where the capture shows the face's colour group (32 to 63), and on those our render also draws as face 13 against our render.
- **Result**:

  | Capture | Traced frame | Replay = capture (covered, in the face's group) | Replay = capture (our face's pixels) | Our render = capture (same pixels) |
  |---|---|---|---|---|
  | 1585 | 1588 | 64 of 75 | 50 of 56 | 7 of 56 |
  | 1904 | 1911 | 84 of 84 | 56 of 56 | 13 of 56 |
  | 2850 | 2852 | 95 of 101 | 72 of 72 | 72 of 72 |

  The replay covers 80, 92 and 101 pixels; 5 at 1585 and 8 at 1904 (its whole top row, row 61) show another colour group in the capture and are not compared.
  No compared pixel is more than one index off the capture at 1585 or 1904.
  At 1585 the 11 that differ are one index each, 5 of them on the replay's top or left boundary; the frame that drew capture 1585 is not traced (traced 1588, the first hero frame of the run, is paired by its columns), so a corner or level one frame apart is not excluded there.
  At 2850 the 6 that differ are the right half of the top row, where the capture reads 55 and 56 against the replay's 53 and 54, as if another face drew there (#1499's question).
- **Verdict**: the cause of ordinal 13's two to four darker steps is our screen corners: from `PLAYONE`'s corners the walk gives the capture, and 2850, the control, matches with ours.
  Frame pairing and the fill rule are ruled out for this face at 1904 and 2850: the paired traced frames through the walk give the capture on every pixel where both draw face 13; at 1585 on 50 of 56, the rest one index off.
  `[Bounded Observation]`: one film, one face, three frames, Patch #3.
- **Lives in**: [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are), Ruled out and open question 1.

## 2026-12-01: Refitted through the walk, one outlier vertex passes as a level difference

- **Question**: of the 28 graded vertices #1498 found more than 1.5 levels off ([`outliers.txt`](../1498_vertex-level-offsets/raw/outliers.txt), on 16 faces), which are level differences and which poor fits, once the fit runs through the walk rather than the fan's weights?
- **Method**: renders of #1434's ten frames with corners 0 to 5 (README), then [`wfit.py`](wfit.py) ([`raw/wfit.txt`](raw/wfit.txt)): on `vfit.py`'s pixels, each face's corners from the switch and its 8.8 levels fitted to our render and to the capture by coordinate descent (steps 1, 1/4 and 1/16 level, within the face's ramp, from the start and 40 seeded random starts), minimising the squared index difference of the walk.
  [`classes.py`](classes.py) ([`raw/classes.txt`](raw/classes.txt)) matches #1498's outlier vertices to the refit's corners by index ([`vertex-fit.txt`](../1498_vertex-level-offsets/raw/vertex-fit.txt)).
  A corner is a level difference when the fits differ by more than one level, the capture fit's RMS is at most 0.5 index and at least 3 fitted pixels lie within 2 pixels of it; else a poor fit (RMS above 0.5) or unsupported (fewer pixels).
- **Result**: 15 of the 16 faces refit; BOMB 1277 ordinal 8 is not walked (a corner off the view; the switch reads the fan's colour), so its 3 outlier vertices are not refitted.
  Our render's own walk fit is exact (RMS 0.00) on 9 faces and at most 0.40 on the rest.
  Of the 15 faces' 54 corners, 31 agree within one level, 2 are level differences by the rule, 5 poor fits and 16 unsupported.
  The 2 are BOMB 958 ordinal 35 corner 2 (-1.64, capture RMS 0.47, 3 pixels near) and LOCATION 1233 ordinal 21 corner 0 (+1.24, 0.00, 4 pixels).
  The 28 outlier vertices: 1 level difference (BOMB 958 ordinal 35 corner 2), 8 agree, 5 poor fits, 11 unsupported, 3 not refitted; LOCATION 1233 ordinal 21 corner 0 is not one of them (that face's outlier is corner 2, unsupported).
  BOMB 958 ordinal 32, BOMB 1904 ordinal 43 and INTRO 1002 ordinal 172 agree on every corner; ordinal 172's corner that the fan fit put at 10.9, below its ramp base 16, and BOMB ordinal 13's at 29.7 below 32, both fit at the ramp's base through the walk, the level clamp.
  BOMB ordinal 13 at 1585 and 1904 still fits 1.6 to 4.9 levels darker on corners 1 and 2, with 1 or 2 fitted pixels near each: a fit through our corners cannot see a corner moved a row.
- **Verdict**: of the 25 outlier vertices refitted, one passes the plan's rule as a level difference, by 1.64 levels on 3 nearby pixels; 16 are poor fits or unsupported and 8 agree, so the fan fit's large deltas are mostly extrapolations, from few pixels or past the ramp's clamp.
  `[Bounded Observation]`: ten frames, four films, lavapipe.
- **Lives in**: [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are) and open question 1.
