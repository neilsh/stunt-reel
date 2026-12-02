---
title: "The modern look has no sun-cast shadows"
started: 2026-12-02
issue: 1478
outcome: "--sun-shadows: three sun depth maps shade the modern look, replacing the flat actor shadow; off by default; the prototype ran about 30% slower on lavapipe at 1280x960"
---

# The modern look has no sun-cast shadows

The modern look drew only PLAYONE's flat actor shadows.
The spike's census, pictures and timings, and the owner's two rounds of review, are in [`journal.md`](journal.md); the owner signed off on 2026-12-02 (go; keep the film's sun; off by default behind a flag; the sun shadow replaces the flat one).

What changed: `--sun-shadows` ([Render the modern look § Sun shadows](../../../docs/howto/render-the-modern-look.md#sun-shadows)), the census in [`light.md` § 1.4](../../../research/playone-exe/light.md#14-how-high-the-films-set-the-sun), and the GPU tests in `crates/stunt-render/tests/gpu/modern_sun_shadow.rs`.
Left open: casters outside the view (a hill behind the camera) and `OP_SPHERE` crowns cast nothing.
