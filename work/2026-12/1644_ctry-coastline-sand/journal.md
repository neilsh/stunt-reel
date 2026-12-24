# Journal: CTRY's coastline sand band on current main

## 2026-12-02: the coastline sand band is no longer misplaced

`[Bounded Observation]`

- **Question**: Does CTRY's capture still draw a band of sand (indices 88 and 91) in the horizon band, rows 40 to 64, where our render draws another index, as it did at `d90a047` (74,333 capture sand pixels on our terrain, 40,480 of 106,774 drawn as sand by us)?
- **Method**:
  - **Render.** `mise run parity -- --films ctry --software-only` on `main` at `dca20cc`, adapter `llvmpipe (LLVM 20.1.2, 256 bits)` (class `cpu`, the canonical lavapipe); SSIM 0.9725 and IoU 0.9973 equal the `lavapipe` expected row (delta 0.0000000), index agreement 0.987, 114 of 121 frames scored.
  - **Count.** [`sand_band.py`](sand_band.py) walks the report's 114 scored frames, each paired with the page ADR 0057 dates it to, over the 185 viewport rows, and counts the capture's sand pixels, ours, both, the capture's sand where ours is not sand (by our index, our layer and 10-row band, and in rows 40 to 64), and those of them more than one pixel (8-neighbour) from any sand of ours.
  - **Probe.** `mise run parity-probe -- index --film ctry --ticks 590,771 --index 88` and `--index 91`, `--ours build/parity/ours/ctry_current`, for the frame with the most misses.
- **Result**:
  Raw output: [`sand-band.txt`](sand-band.txt).
  - **Over the 114 frames** the capture has 146,651 sand pixels and we draw 145,868; 142,023 coincide (0.968 of the capture's).
    The capture's sand falls on another index of ours on 4,628 pixels, 1,095 of them in rows 40 to 64; we draw sand where the capture does not on 3,845.
    At `d90a047` the capture's 106,774 sand pixels over the same count of scored frames met 40,480 of ours; the capture's own sand total differs although both runs score 114 frames, and this run does not explain why (another pairing of capture frames, another set of rows or another index set are all possible), so the 2026-10-23 figures are not a baseline for a measured change.
  - **Edges, not a band.** 4,256 of the 4,628 misses lie within one pixel of our sand; the other 372 are spread at most 16 to a frame (CTRY 1113 and 1145).
    The misses fall across the frame, 1,361 in rows 40 to 69 and 862 in rows 90 to 99, with no 10-row band above 1,000.
  - **What ours draws there**: props (layer 3) on 3,305, terrain (layer 2) on 1,314, sky (layer 0) on 2 and an actor on 7; by index 163 on 1,219, the airfield's 193, 196 and 194 on 1,683, and 14 on 689.
  - **Worst frame**: tick 771, 288 misses (156 in rows 40 to 64, 3 beyond one pixel of our sand).
    `index` there: 88 holds 387 capture pixels against our 401, centroid offset +3.01, -0.12; 91 holds 980 against our 857, offset -6.75, -1.71.
    Tick 590, the 2026-10-23 example, is no longer a captured tag (nearest 584 and 595).
- **Verdict**: control.
  The coastline band is no longer misplaced on current `main`: 0.968 of the capture's sand coincides with ours and 0.92 of the misses lie within one pixel of our sand, so which prop owned the band no longer needs an answer.
- **Lives in**: [`attribution.md` § 5](../../../research/parity/surveys/attribution.md#5-coastline-and-sea) and [`framing-and-actors.md`](../../../research/parity/drawing/framing-and-actors.md) open question 2.
