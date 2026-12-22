# Modern-look windows are opt-in on a face's material

## Status

Accepted 2026-12-20 ([#2857](https://github.com/neilsh/stunt-reel/issues/2857), Neil's [approval](https://github.com/neilsh/stunt-reel/issues/2857#issuecomment-7896381536) of the revised plan).

## Context

The modern look drew a window grid on every upright prop face whose palette entry lay in the grey ramp's 36 to 58 ([#1763](https://github.com/neilsh/stunt-reel/issues/1763)).
The rule guessed from a colour what a surface was, so it also windowed signboards, stadium walls, hangars, piers and derricks.
Recipes then avoided those entries by hand, and it doubled the windows the building recipe already paints.

## Decision

* **A face has windows only when its material asks**, through `WindowMode` on its `MaterialTable` slot (`smooth_normal[3]`, [#2500](https://github.com/neilsh/stunt-reel/issues/2500)).
  The palette entry plays no part.
* **Two kinds.** `Glass` turns the whole face into one pane, for painted windows.
  `Grid` draws panes over a bare wall.
* **Only the `stunt-gen` building recipe asks**, where a building has a window colour: its painted windows are glass, and a wall that lost them to its triangle budget takes the grid.
  The mark adds no triangle and moves no colour, so no other look changes (`[I3]`).

## Consequences

* The game's own shapes and `.glb` pack models draw no windows.
  Either can gain them by naming a window material.
* Landmarks ask for none; skyline towers can opt in later.

## Considered options

* **Narrow the palette rule, or recolour what it catches.** Each new family would need the same check again.
* **Drop the pass and rely on painted windows and night-lit faces.** It is what lights a city at dusk.
