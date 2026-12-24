---
title: "The modern look always plays at noon"
started: 2026-12-10
issue: 2253
outcome: "adopted (Neil, 2026-12-10): B as --sun dawn, D (B with lit windows and brighter lamps) as --sun dusk, 40% lit windows also under a film's own night sun; --sun film stays the default, byte-identical for a film whose sun never reaches night"
---

# The modern look always plays at noon

Time-of-day presets for the modern look (`--sun film|dawn|dusk`), prototyped first so Neil can pick a look from clips.
The prototype's code is the patch [`switches/SUN_PRESETS.diff`](switches/SUN_PRESETS.diff) on `f1823d9`; the [journal](journal.md) records the method, the spans and the recommendation.

## Handoff

Done: Neil picked B for dawn and D for dusk on 2026-12-10, and asked for 40% lit windows at night too; production landed with `--sun film|dawn|dusk` ([`docs/modern-look.md` § Time of day](../../../docs/modern-look.md#time-of-day)).
Open: a web player Sun menu beside Look, a later follow-up.
