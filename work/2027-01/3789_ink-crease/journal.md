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

![location 4753: original, before, after](images/location-4753-ink.png)
![ctry 1102: original, before, after](images/ctry-1102-ink.png)
![intro 1101: original, before, after](images/intro-1101-ink.png)
![bomb 298: original, before, after](images/bomb-298-ink.png)
