---
title: "The modern look always plays at noon"
started: 2026-12-10
issue: 2253
outcome: ""
---

# The modern look always plays at noon

Time-of-day presets for the modern look (`--sun film|dawn|dusk`), prototyped first so Neil can pick a look from clips.
The prototype's code is the patch [`switches/SUN_PRESETS.diff`](switches/SUN_PRESETS.diff) on `f1823d9`; the [journal](journal.md) records the method, the spans and the recommendation.

## Handoff

- **Waiting on**: Neil's pick of B (graded), C (game's own night term) or D (B with lit windows and brighter lamps), from the clips in the project's files at `/mnt/project-files/2253-time-of-day/`.
- **Next**: production of the pick per the plan on #2253 (Step 2 onward), starting from the patch: rename the prototype `SunPreset` variants to `Film`, `Dawn`, `Dusk`, keep `Film` byte-identical, add the tests the plan names, and document the flag.
