---
title: "Modern look: rim darkening and per-point sun-shadow receive on OP_SPHERE crowns"
started: 2026-12-03
issue: 1698
outcome: "adopted: a lit modern sphere darkens to 0.75 of its light at its limb, and under --sun-shadows each fragment looks up its own point on the sphere; Mode 13h unchanged"
---

# Modern look: rim darkening and per-point sun-shadow receive on OP_SPHERE crowns

In the modern look a lit `OP_SPHERE` darkens toward its limb (`sphere_rim`, `SPHERE_RIM` 0.25 at power 2), and under `--sun-shadows` each fragment looks up the sun maps at the point it shows on the sphere (`sphere_surface_point`), so a shadow's edge can cross a crown.
No specular on crowns, and the edge is still FXAA's; crowns casting shadows stays out of scope.
Pictures and checks are in the [journal](journal.md).
