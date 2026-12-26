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
The frames #3617 names were rendered too: `BANK.FLM` ticks 1651, 1697, 1743 (its samples 37 to 39 of 60), `SZ2.FLM` 2551 and 5316 (13 and 26), `HIGHWAY.FLM` 399 (22), and `CHASE.FLM` 1100, 2600, 2900.
I saw no lost or blotted window, stripe or clock ring in them; the near clock of `SZ2.FLM` 5316 reads as on `main`.

- Outlining every decal triangle turned the hubs of distant cars and bogies dark: each hub hole, a decal under 0.25 m, grew by a line width.
  Skipping decal triangles whose longest edge is under 0.25 m brought the hubs back.
- A decal's dropped outline still wrote depth in the decal depth pass, which removed the cel ink line round a decal (`cel_shading_inks_a_facet_that_is_all_decal`).
  `fs_modern_decal_depth` now discards it.
- Drawing a placed prop's mark outlines before every decal fill, so they cover no other mark, removed the outline of a mark lying on another decal, such as a window bar on glass or a clock hand on its face.
  It changed no pixel of the 160 sampled modern frames of the four films, and was reverted; world outlines follow all of a decal slice's fills, as `docs/SPEC.md` [I5] says.
- `SZ2.FLM` tick 3293, not fixed: a far building clock that read as a white disc now reads mostly dark, its hands, under 1.5 page pixels wide, outlined.
- Far windows change: `BANK.FLM` 236's dark panes and light bars each draw wider or narrower by about a line, its clock hands draw thicker, and `SZ2.FLM` 3293's small panes to the clock's lower right break up.
- Edge-on wing roundels (`BANK.FLM` 2132) draw more whole.
- `edge_decal_pipeline`'s zero depth bias: a reviewer's probe of a strip lifted 2 mm over a base (slopes 0 to 2, 40 to 400 m, 1280x960) found strips across the view on slopes up to 0.5 losing about 40 to 50% of their outlined pixels to the base, strips running away at most 6 pixels, and none vanishing.
  This is the loss `docs/SPEC.md` [I5] describes, and it is left.
- The Mode 13h renders of 40 samples each of `SZ2.FLM` and `HIGHWAY.FLM` are byte-identical to `main`'s.

![before and after](images/films-modern-decals.png)
