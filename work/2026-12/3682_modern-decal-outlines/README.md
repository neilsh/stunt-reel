---
title: "Keep width-gated thin-part outlines on authored decals in the modern look"
started: 2026-12-26
issue: 3682
outcome: "Authored decals keep width-gated outlines in the modern look; triangles under 0.25 m stay unoutlined."
---

# Keep width-gated thin-part outlines on authored decals in the modern look

## Journal, 2026-12-26

Plan: the `## Tentative plan` comment on #3675 (PR 1).

Method: release `stuntreel` builds of `main` and the branch, lavapipe,
`--force-open-models --look modern --width 640 --height 480 --at-ticks` on 40 evenly spaced ticks of `BANK.FLM`, `SZilla/SZ2.FLM`, `OldPLAY/Vault/HIGHWAY.FLM` and `CHASE.FLM`.
These are not the sample ticks of #3617.

- Outlining every decal triangle turned the hubs of distant cars and bogies dark: each hub hole, a decal under 0.25 m, grew by a line width.
  Skipping decal triangles whose longest edge is under 0.25 m brought the hubs back.
- A decal's dropped outline still wrote depth in the decal depth pass, which removed the cel ink line round a decal (`cel_shading_inks_a_facet_that_is_all_decal`).
  `fs_modern_decal_depth` now discards it.
- `SZ2.FLM` tick 3293: a far building clock that read as a white disc now reads mostly dark, its hands and ticks outlined.
  Not fixed.
- Edge-on wing roundels (`BANK.FLM` 2132) and window bars (`BANK.FLM` 236) draw more whole.
- The Mode 13h renders of 40 samples of `SZ2.FLM` and `HIGHWAY.FLM` are byte-identical to `main`'s.
- World outlines are drawn after all of a decal slice's fills, so an earlier polygon's outline can cover a later one's fill; actors interleave them.

![before and after](images/films-modern-decals.png)
