---
title: "Class agreement at 57fa24d: GPU and lavapipe disagree on 2-13x more pixels per tick than at the 3bb9878 pin"
started: 2026-11-28
issue: 1125
outcome: "Closed as completed on 2026-11-28: #1231 traced the rise to the pixel-centre vertex placement from #1099, and #1243 pinned the higher GPU-against-lavapipe disagreement on crates 3b485bd under ADR 0055; a placement the classes agree on was left to #1241."
---

# Class agreement at 57fa24d: GPU and lavapipe disagree on 2-13x more pixels per tick than at the 3bb9878 pin

## Handoff

The 2026-11-26 batch's rise is #1099's vertex placement on pixel centres: with it off (`switches/DBG_SNAP.diff`, `DBG_SNAP=off`), every film is within 0.22 pixels a tick of the pin or below it ([journal](journal.md#2026-11-28-the-rise-is-the-pixel-centre-vertex-placement); finding in [`lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md)).
A (5, 3)/256-pixel offset from the centre removes only part of it, and capping grazing slides moves it by 0.02 pixels a tick or less.

The dig of 2026-11-28 (`switches/DBG_TIES.diff`, on `main` `27fab8c5`, both classes scored against the restored captures):

* **Turning the placement off costs fidelity**: lavapipe SSIM falls on every film, by 0.0016 (BALLOON) to 0.0167 (INTRO) ([journal](journal.md#2026-11-28-the-placements-fidelity-on-both-classes)).
* **A placement the classes agree on**: `DBG_SNAP=-4,-4 DBG_MAJOR=1 DBG_QUAD_OWN=apex` (vertices 4/256 pixel up and left of the centre, 45-degree outlines x-major, the outline cull on the apex's own projection) leaves every film under its pin and changes lavapipe's SSIM by -0.0003 to +0.0011, moving each class's render 66 to 154 pixels a tick; it was not swept under the adoption rule ([journal](journal.md#2026-11-28-the-rest-is-the-outline-cull-on-placed-points)).
* **LAND's hot ticks are an artefact**: streaks in a tree's colours that the capture lacks, which the cull apex's own projection removes; that the outline cull on placed points draws them is `[Hypothesis]`, not traced.

Left for the owner (ADR 0055): pin the higher disagreement with `mise run agreement -- pin --accept "<reason>"` after a fresh batch on current `main`, or adopt the candidate placement (or part of it) through its own round on lavapipe.
