---
title: "Find how PLAYONE covers an aircraft face's outer edge pixels"
started: 2026-12-01
issue: 1499
outcome: "The other-group pixels are mostly silhouette (1,069 over, 1,236 under); none of eight span rules on our corners meets the bar, PLAYONE's as read fixes 23%; corners left open"
---

# Find how PLAYONE covers an aircraft face's outer edge pixels

The finding is [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are) and its open question 2; the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

Stores live under `build/scratch/1499/`.
The default render and its face-ordinal panel, `base-<film>` and `face-<film>`, are the draw-order spike's: `switches/DBG_FACE_ID.diff` (#1497's) applied, `mise run frame -- --film <film> --ticks <ticks> --software-only --var DBG_VWEIGHT=base,face`, each store moved there.
Every other store comes from [`render.sh`](render.sh) with `switches/DBG_SPAN.diff` applied (it holds the face switch too, and applies at `main` `1f885c4`; never committed): it sets the shader constant `DBG_SPAN`, exports `DBG_SPAN_FLAT=1` and renders the ten frames into `<panel>-<tag>-<film>`.
The constant's values are listed at its definition in the switch: 1 draws each polygon's kind (`base-kind-`), 2 drops the outline quads (`base-nol-`, run before `DBG_SPAN_FLAT` was set and before value 2 spared `ZLINETO` lines), 3 draws whether each walked fragment is inside its polygon's span (`base-xc-`), and 10 to 18 are the coverage variants (`base-v<k>-`).
[`coverage.py`](coverage.py) measures them (run on all four films by [`each.sh`](each.sh)); [`cc53_check.py`](cc53_check.py) and [`expand_check.py`](expand_check.py) check the switch; [`spike_shift.py`](spike_shift.py) and `switches/DBG_LIST_ALL.diff` are the spike's, whose output is `raw/spike-*.txt`.

Handoff: no span rule tested on our corners explains the class, so no renderer issue follows; what stays open is open question 2 of the note.
