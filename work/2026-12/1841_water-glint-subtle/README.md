---
title: "water-glint-subtle"
started: 2026-12-05
issue: 1841
outcome: "Option C adopted: glint at half strength, exponent 600, on a normal with half the ripples' slope (PR #1839)."
---

# water-glint-subtle

Neil found the modern look's water sun glint too bright and busy.
Three options were rendered on `LOCATION.FLM` ticks 1500 and 6500 (lavapipe, 640x480, base `9fc530e`), current look top-left:
A dimmer (`GLINT` 0.45), B soft sheen (`GLINT` 0.3, `GLINT_POWER` 120), C calm sparkle (`GLINT` 0.5, `GLINT_POWER` 600, glint normal at half the ripples' slope).
Neil picked C on 2026-12-05.

![LOCATION tick 1500: current, A, B, C](images/location-1500-water-glint-options.jpg)
![LOCATION tick 6500: current, A, B, C](images/location-6500-water-glint-options.jpg)

The Mode 13h parity scores do not move: the glint is in the viewer-only modern look.
