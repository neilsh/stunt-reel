# Journal: aircraft shading where shape and place match (#1434)

Every run below is on `main` `b38cb3c` (`crates` tree `0fd9610`), lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)` in each store's `render.json`), the cloud `captures` archive `v2/captures-08307708de886a7f`, ticks rendered with `mise run frame -- --film <film> --ticks <ticks> --software-only` and paired as the scorer pairs them (`Reference.matched_frame` at the frame's render tick).
Frames: BOMB 958, 1277, 1585, 1904, 2850 and 3158 (the current readout's notes), LOCATION 134 and 1233, LAND 12 and INTRO 1002 (from #1430's lists).
The scripts beside this journal read the stores under `build/scratch/1434/` (`base-<film>` the default render, the others named per entry); their raw output is under [`raw/`](raw/).
"Actor pixels" are our pixels whose layer is an actor draw (`LAYER_FIRST_ACTOR` or above); a mismatch is a palette index that differs from the capture's there.

## 2026-12-01: The mismatches, and the vertex fraction floored

- **Question**: how many actor pixels differ, by how much, and does PLAYONE's 8.8 vertex value floored per pixel (`terrain-shade.md` section 6) remove them, where we drop the fraction and round?
- **Method**: [`summ.py`](summ.py) on the default render and on switch [`DBG_SHADE_FRAC`](switches/DBG_SHADE_FRAC.diff) (always on; the decoder appends each `GVPOLY` vertex's low byte of `s >> 1`, zero where the level clamps, the tessellator carries it in `list_rank`'s top byte, and the shader adds it over 256 and floors in place of rounding), rendered the same way into `frac-<film>`.
  Output: [`raw/mismatch-base-vs-frac.txt`](raw/mismatch-base-vs-frac.txt).
- **Result**: 29,826 actor pixels over the ten frames, 10,463 mismatched.
  Of those, by `|capture - ours|`: 5,319 by one index, 1,384 by two, 3,760 by three or more (each frame's split is in the raw file; BOMB 958: 524 mismatched, 217 / 88 / 219).
  Under the switch 10,162 are mismatched, 301 fewer (2.9%): BOMB 958 524 to 524, 1277 1,312 to 1,259, 1585 1,123 to 1,123, 1904 1,065 to 1,011, 2850 1,313 to 1,269, 3158 801 to 805; LOCATION 134 769 to 802, 1233 1,348 to 1,235; LAND 12 1,057 to 971; INTRO 1002 1,151 to 1,163.
- **Verdict**: control.
  The fraction and the floor are PLAYONE's rule and move pixels toward the capture on five of ten frames, but they own about 3% of the mismatches, so they are not why the aircraft's shading differs.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 2.

## 2026-12-01: Mismatches by face, against the face's own offset

- **Question**: which faces hold the mismatches, and is a face's difference a constant shift (the shade-index choice), a reshuffle at a constant mean (the ramp's phase), or another face or material showing?
- **Method**: switch [`DBG_FACE_ID`](switches/DBG_FACE_ID.diff) with `STUNT_DBG_FACE_ID=1`: every polygon draws its display-list ordinal plus one as its index (`face-<film>`; its layer plane equals the default render's on every frame).
  [`classify.py`](classify.py) groups each mismatched actor pixel: "other ramp" when the capture's index is in another colour group than ours (16-entry groups below 32, 32-entry above), else by its face's median `capture - ours` over the face's same-group pixels, `k`: "lighting" when `k != 0`, "ramp phase" when `k = 0`; each split into edge pixels (a four-neighbour in another face or off the actor) and interior ones.
  [`faces.py`](faces.py) prints BOMB 958 per face, with a plane fit of the capture's and our indices over the face's interior pixels.
  Output: [`raw/classify.txt`](raw/classify.txt), [`raw/faces-bomb-958.txt`](raw/faces-bomb-958.txt).
- **Result**: over the ten frames, other ramp 1,893 (1,781 at edges), lighting 5,008 (3,150 interior), ramp phase 3,562 (1,918 interior).
  BOMB 958: other ramp 110, lighting 222, ramp phase 192.
  BOMB's lighting share is the largest on every BOMB frame (1277: 892 of 1,312); LOCATION 134's is 67 of 769, its mismatches being other ramp (335) and ramp phase (367).
  At BOMB 958 the left wing's top face (ordinal 45) holds 193 of the 524, `k = +2`, the capture's plane fit RMS 1.60 index against our 0.56: in the capture's two lowest rows of the face a slow ramp (93 down to 85 over 32 px) and a row of 95 stand where ours continues the face's steep ramp ([`bomb-958-wing-shading-b38cb3c.png`](images/bomb-958-wing-shading-b38cb3c.png), capture left, ours right).
- **Verdict**: no single class owns most of BOMB 958's mismatched pixels (lighting 42%); face-level shifts are the largest class (48% of all mismatches), with edge pixels (5,283 of the 10,463) a large part of every class.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1.

## 2026-12-01: No dither pattern in the captured aircraft

- **Question**: is any part of the difference a dither pattern, as the readout notes "dithered differently" suggest?
- **Method**: [`flips.py`](flips.py): over the actor's interior pixels (all four neighbours in the same face), the pixels whose two horizontal or two vertical neighbours equal each other and differ from it, in the capture and in ours.
  Output: [`raw/isolated-pixels.txt`](raw/isolated-pixels.txt).
- **Result**: the capture has 0 to 46 such pixels per frame, at most 3.9% of the interior (BOMB 958, 20 of 513); ours 0 to 6.
  The capture's per-face plane fits have a median RMS of 0.34 index on Gouraud triangles and 0.38 on larger Gouraud polygons, against our 0.29 (next entry).
- **Verdict**: ruled out, `[Bounded Observation]` on these ten frames: the captured aircraft show no alternating dither; a two-entry alternation would isolate about half the pixels (a coarser pattern is not tested by this count).
  Their faces are linear ramps, as the filler `0x75DB` writes them.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1 and Ruled out.

## 2026-12-01: Per-vertex levels fitted to the capture

- **Question**: on a Gouraud face, which vertex levels would make our interpolation draw the capture's pixels, and how far are they from ours?
- **Method**: six more renders under the same switch with `STUNT_DBG_VWEIGHT=k`, `k` 0 to 5 (`w<k>-<film>`): corner `k` of every polygon draws 250 and the others 0, so a pixel's index over 250 is its interpolation weight for that corner.
  [`vfit.py`](vfit.py) fits, per face with 12 or more interior same-group pixels, levels to our render (unbiased, rounded) and to the capture (adding 0.5 for PLAYONE's floor) by least squares on those weights.
  A difference within 0 to 1 is the fraction we drop; beyond that the level itself differs.
  Output: [`raw/vertex-fit.txt`](raw/vertex-fit.txt).
- **Result**: the fit to our render returns our decoded levels (BOMB 958 ordinal 45: 95.0, 95.0, 73.0, 70.0 against the decoder's 95, 95, 73, 70).
  116 faces fitted, 27 rank-deficient skipped.
  Flat faces (53): 175 of 180 vertices within the fraction.
  Gouraud triangles (29 faces, 1,632 mismatched pixels): of 87 vertices 48 within the fraction, 25 beyond it by up to one level, 14 by more.
  Gouraud polygons of four to six corners (34 faces, 3,752 mismatched pixels): of 142 vertices 62, 50 and 30.
  Examples: BOMB 958 ordinal 35 differs by -1.0, +0.8 and -2.5 levels; BOMB 1277 ordinal 28 by -1.7, -2.2 and +1.7.
- **Verdict**: the lighting class is per-vertex level differences on Gouraud faces, mostly one to three ramp steps and on 11 vertices more (up to +8.5, and -22.2 on a 30-pixel triangle whose fit is poorly constrained), in both directions on one face; flat faces agree.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1.

## 2026-12-01: One light error per frame does not fit the vertex levels

- **Question**: are the level differences one wrong light vector (a pose or `R · L` error) per frame?
- **Method**: switch `DBG_FACE_ID` with `STUNT_DBG_FACE_DUMP=1` prints each relit decode's light, and per `GVPOLY` its levels, shade words and the `SHADES` normal behind each vertex ([`dump.py`](dump.py); BOMB's actor shape `0x7F0E` at 958, 1277 and 1904 in [`raw/`](raw/)).
  [`lfit.py`](lfit.py) fits `ΔL` to `delta - 0.5 ≈ -(n · ΔL) / 2^25` over the fitted vertices whose level is 1 to 30 (unclamped).
  Output: [`raw/light-fit.txt`](raw/light-fit.txt).
- **Result**: our light for the shape is `(98, 32766, -21)` at all three ticks.
  At 1277 the best `ΔL` (`(-214, -2325, 692)`, 7% of the light) lowers the RMS level difference over 15 vertices only from 3.22 to 2.75; at 1904 from 1.20 to 1.01 over 8; 958's 6 vertices leave the fit unconstrained.
- **Verdict**: rejected as the explanation on BOMB: a single turned light leaves most of the difference.
  Too few unclamped vertices were fitted to rule out a light error mixed with another cause, and the polygon vertices carry the next entry's interpolation error too.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) Ruled out.

## 2026-12-01: An edge-walk interpolation of polygons, simulated

- **Question**: PLAYONE's filler interpolates the index along a polygon's left and right edges, then across each span (`terrain-shade.md` section 6); we split a polygon into a fan of triangles and interpolate each.
  For four or more corners whose levels are not coplanar in screen space the two differ.
  Does the edge walk draw the capture's pixels better?
- **Method**: [`scan.py`](scan.py), per face of three to six corners: screen positions of the corners from the weight renders (an affine fit per fan triangle), levels from our render plus 0.5, then two predictions floored per pixel: the fan (our rule) and an edge walk at pixel centres; each counted against the capture on interior same-group pixels.
  Triangles, where the two rules agree, are the control.
  Output: [`raw/scanline-sim.txt`](raw/scanline-sim.txt).
- **Result**: on BOMB the fan prediction differs from the capture about as often as our render does (958 polygons: ours 291, fan 287), so the model holds there.
  On BOMB's polygons the edge walk differs from the capture on 2,134 pixels against the fan's 2,497 (958 287 to 238, 1277 639 to 480, 1585 343 to 300, 1904 288 to 239, 2850 624 to 546, 3158 316 to 331); on triangles 917 against 931.
  On LOCATION, LAND and INTRO the fan prediction does not reproduce our own render (LAND 12 polygons: ours 681, fan 1,011), so the simulation is not evidence there.
- **Verdict**: lead, not adopted: the edge walk removes 15% of the polygon mismatches on five of six BOMB frames in a simulation whose pixel rules are approximate.
  A render switch is the test.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 2.
