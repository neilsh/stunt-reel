---
title: "Whether PLAYONE's Gouraud edge walk would move the world's prop pixels is unmeasured"
started: 2026-12-02
issue: 1640
outcome: "Measured: the world walk moves no pixel on the seven reference films (static-world Gouraud polygons only on LOCATION, never visible); not adopted, ADR 0062 stands"
---

# Whether PLAYONE's Gouraud edge walk would move the world's prop pixels is unmeasured

The plan is [`plan.md`](plan.md); the census, its controls and the cost are in [`journal.md`](journal.md), with raw figures in `raw/` and the scripts that made them ([`census.py`](census.py), [`timing.py`](timing.py)).
The prototype is [`switches/DBG_WORLD_WALK.diff`](switches/DBG_WORLD_WALK.diff), made on `70a6292`, whose `crates/` are `main` `fc49d38`'s; it builds the release binary, and its test files' `SharedMesh` literals lack the new `gouraud` field.
The finding is in [`render-model.md`](../../../research/parity/drawing/render-model.md)'s Ruled out.

Handoff: nothing remains.
ADR 0062 stands as written: its "not measured" option for the walk on the world is answered in `render-model.md`'s Ruled out, not in the ADR, since an accepted ADR is not edited and nothing here changes its decision.
