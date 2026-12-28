# Journal

## 2026-12-28: restoring the three river bank anchors

`[Bounded Observation]`, lavapipe, Mode 13h, `mise run parity -- --software-only` on the seven reference films, unmodified `3dc6dfc` against `5990247` (`parse_anchor_table` reads a sentinel height on anchors 51, 68 and 71 as 0).

- SSIM: LOCATION `0.9552399` to `0.9559209`; CTRY, INTRO, LAND, BALLOON, TRAINTNL and BOMB are equal to seven places.
- Over every stored render tick, INTRO, LAND, BALLOON, TRAINTNL and BOMB are identical, CTRY differs by one pixel at tick 405, and LOCATION differs in 1,472 of 8,252 ticks.
- Over LOCATION's 732 scored captured pages (rows above the bar), 31,252 pixels differ between the two renders.
  The capture equals the new render on 28,674 of them, the old one on 1,500 and neither on 1,078.
  The plan's count and the review's each give 31,249, 28,672, 1,500 and 1,077; the 3-pixel difference is untraced.
- The INTRO, LAND and BOMB renders do not change, so the pixels where their captures side with FreeFlight's data over `--player` ([`anchorpt.md`](../../../research/formats/auxiliary/anchorpt.md) section 4.2) do not come from these three anchors.

Capture, render before and render after, each at its tick:

![LOCATION tick 3191](images/location-3191-river-bank.png)

![LOCATION tick 6700](images/location-6700-river-bank.png)
