---
title: "Open models for hangars, control towers and the remaining form-specific buildings"
started: 2026-12-10
issue: 2207
outcome: "Shipped the [[composite]] table (PR 2367), seven tower/terminal/civic/wall composites (PR 2371) and five hangar rows (PR 2372); 0x046F, 0x05C5, 0x060A, 0x0692, 0x0745, 0x4069, 0x0515, 0x02CE, 0x02CF are ruled out (reasons in the README and on the issue); 0x0316 and 0x0318 are chimneys and stay."
---

# Open models for hangars, control towers and the remaining form-specific buildings

The plan and Neil's approval (D-A to D-E, 2026-12-09) are on [#2207](https://github.com/neilsh/stunt-reel/issues/2207).
Three PRs:

1. The `[[composite]]` table in `data/open/prop_assets.toml` (a model built at load time from placed parts).
2. Control towers, the terminal 0x03E3, the civic tower 0x401E and the mural wall 0x401B.
3. Hangars.

The #2272 audit's fix issues overlap these rows: #2347 (hangars), #2338 (`tower:control`), #2348 (0x401B), #2351 (0x0515).
Several audit rows read the original as a different kind of building than the generator draws (0x04F8 and 0x04F9 are lighthouses, 0x02CE and 0x02CF a city block), so each PR checks the original on a sheet before modelling.

## Outcome

- PR 2367: `[[composite]]` table and guard tests.
- PR 2371: control tower with annex (0x0744), capped tower (0x4060), lighthouse on rock (0x04F8, 0x04F9), terminal (0x03E3), airport complex (0x04C1), civic tower (0x401E, with the Castle Kit cap piece) and mural wall (0x401B).
- PR 2372: 0x05C6 and 0x4067 (two tiles of the Industrial arched barn), 0x060C and 0x063E (Industrial `building-k`), 0x063C (Industrial `building-j`).
- Ruled out: 0x046F and 0x05C5 (squat quonsets that tiling turns into rows of houses; the generators already match), 0x060A (one curved hangar, 8x2x4 m: one arched barn over that box stretches 2.65x, over a half box 1.7x), 0x0692 (open footprint), 0x0745 (a flat block, tiles read as a grid of small buildings), 0x4069 (octagonal open canopy), 0x0515 (a chapel with a belfry, see #2351), 0x02CE and 0x02CF (city blocks, see #2347).
- Also left alone: 0x0316 and 0x0318 are chimneys (PR 2371), so they keep their chimney generator.
- Not done: the laptop search for a CC0 quonset (step 6), because no device was linked; a curved CC0 hangar would take 0x046F, 0x05C5, 0x060A.
