---
title: "Per-frame shapes draw back-facing polygons' outlines: the renderer change, scored on lavapipe"
started: 2026-11-20
issue: 717
outcome: "Landed in #730 (Fixes #717): each outline corner takes its triangle's apex, so back-facing polygons' outlines are hidden as PLAYONE culls them; the cull is adopted on the evidence track and the GPU pins are repinned."
---

# Per-frame shapes draw back-facing polygons' outlines: the renderer change, scored on lavapipe

## Handoff

The cull is adopted on the evidence track (journal entry 1) and the GPU pins are repinned.
Left: the `needs-triage` follow-up for `PLAYONE`'s crossing-run rows against the 1 px² exemption; the `outcome` is for the finishing PR to write.
