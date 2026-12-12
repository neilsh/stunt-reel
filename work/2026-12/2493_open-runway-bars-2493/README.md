---
title: "Open models: threshold bars past the left-strip 27 numerals in LOCATION"
started: 2026-12-12
issue: 2493
outcome: "0x074C drew the bars; its row gained keys@9-14,45-48 (PR 2502)"
---

# Open models: threshold bars past the left-strip 27 numerals in LOCATION

The tile under the bars is `0x074C`, not one of the six #2480 left bare.
Reading the Mode 13h shape plane of LOCATION tick 2504 (`stuntreel --tick-range 2504..=2504 --out-dir`, `shapes.zst`, word = id + 1): the pad's white bars are index 52 pixels of word `0x074D`, the numerals are word `0x0743` (`0x0742`), and the near neighbour is word `0x074C` (`0x074B`).
The game's `0x074C` top view shows them as two small bars on the pad's near end, about x 9.5-10.5 and 12.5-13.5, z 45-48 (read by eye from the prop-sheet top view); #2493's list called `0x074C` barless because they are only 3/48 long.
`0x074C` now carries `keys@9-14,45-48`: two bars 1.25/48 wide, within about a unit of the game's on the top view; in the film frame ours read heavier than the game's thin bars, and we accept that (markings read as the game's, not match it).

Evidence: `images/location-2504-bars-game-before-after.png`, game | open before | open after, LOCATION tick 2504 on `corpus/stuntisl` with the capture's `.ALL` for the game panel.
