# Journal

## 2027-01-01: how high the crease threshold must go

- **Question**: which `INK_CREASE` removes the lines down the `twars2-t` 3521 beam and the `britain-bob2` 12597 searchlight (#3789, #3787), and what are the tile borders of `twars2-a` 8307 and `twars2-e` 6788 (#3802)?
- **Method**: on `3cd8a712`, lavapipe, modern look.
  Rendered each frame with `INK_OPACITY` 0 and with `INK_CREASE` at (0.015, 0.035), (0.03, 0.06), (0.04, 0.08), (0.05, 0.10) and (0.06, 0.12), at 320x200, and some at 1280x720.
  A scratch shader, not committed, wrote each pixel's `bend` and distance as colour.
- **Result**: pixels that the ink darkens, per frame and candidate, are in [`inked-pixels.csv`](inked-pixels.csv) ([`count_ink.py`](count_ink.py)).
  Inside the `twars2-t` beam the ink darkens 73 pixels at the old pair, then 22, 10, 5 and 2 ([`beam-interior.csv`](beam-interior.csv), [`beam_interior.py`](beam_interior.py)).
  At the points sampled, the beam's crease reads a `bend` of about -0.025 to -0.04 and the searchlight's about -0.025.
  The beam pixels left at the higher candidates lie toward its tip and were not sampled.
  The searchlight's line is gone by eye from (0.03, 0.06) up; no count isolates it.
  The tile borders read 0.5 or more (the probe's ceiling) at points sampled 251 to 275 m off in `twars2-a` and within 10 m in `twars2-e`: steps in depth, not creases.
  One `twars2-e` point read only about 0.05, so not every line there is such a step.
  `egalloc-egalloc6` 3137 reads about 0.11 each way, also a step.
- **Verdict**: adopted (0.06, 0.12), the pair that leaves fewest of the beam's pixels inked.
  The cost, read from the pictures: shallow convex creases take no line, such as the back ledges of the `location` 4753 stadium.
  With the thin-strip rule of #3762, a ridge falling the same way on both sides takes none at any slope, so `cel_shading_inks_a_gentle_ridge` was replaced by a test of the threshold.
  Steps in depth went to #3935, marks that are not ink to #3936, and the tile borders to the owner on #3802.
- **Lives in**: [`docs/modern-look-finishes.md`](../../../docs/modern-look-finishes.md) § Cel shading.

## 2027-01-01: the other reported frames, the decal bias and the silhouettes

- **Question**: what is left at the other frames #3789 reported, does `MODERN_DECAL_DEPTH_BIAS_CONSTANT` cause the hull dots at `twars2-s` 9296, and what does the higher threshold take from silhouettes?
- **Method**: on `d59d1658`, lavapipe, each frame beside the original, with cel shading and with `--no-cel`; `twars2-s` 9296 and 2751 rendered again with the constant at 0.
- **Result**:
  - `collage5-col5-4` 6007: no dark lines on the orange face; it keeps a darker triangle with and without cel shading, so that is shading.
  - `szilla-promoz` 1706 and 2025: no dashed line; the red stripe along the ground is in the original too.
  - `szilla-sz2` 5963: two pale lines cross the far ground with and without cel shading, so they are not ink (#3936).
  - `twars2-s` 2751 and `twars2-t` 10165: no stray line seen.
  - `twars2-s` 9296: the dotted ink lines remain (#3935), and pale dots on the upper hull show without cel shading too (#3936).
  - `id5-id5` 1090: the light line across the M shows with and without cel shading (#3936).
  - `laborday-arbor2` 5193: in Mode 13h too, so it belongs with #3764.
  - Decal bias: at 0 both `twars2-s` frames are the same to the pixel, with and without cel shading, so it is not the cause.
  - Silhouettes: over a step of 6 to 12% the near side's line is fainter, and of 3 to 6% it is gone.
    In the 1280x720 renders this shows as thinner outlines on the struts and wing edges of the `ctry` 705 biplane and along its far fence.
- **Verdict**: accepted as the cost of the threshold; the far side's line, from `INK_SILHOUETTE`, is unchanged.
- **Lives in**: #3935, #3936 and [`docs/modern-look-finishes.md`](../../../docs/modern-look-finishes.md) § Cel shading.

![location 4753: original, before, after](images/location-4753-ink.png)
![ctry 1102: original, before, after](images/ctry-1102-ink.png)
![intro 1101: original, before, after](images/intro-1101-ink.png)
![bomb 298: original, before, after](images/bomb-298-ink.png)
