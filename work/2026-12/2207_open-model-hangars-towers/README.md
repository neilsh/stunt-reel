---
title: "Open models for hangars, control towers and the remaining form-specific buildings"
started: 2026-12-10
issue: 2207
outcome: ""
---

# Open models for hangars, control towers and the remaining form-specific buildings

The plan and Neil's approval (D-A to D-E, 2026-12-09) are on [#2207](https://github.com/neilsh/stunt-reel/issues/2207).
Three PRs:

1. The `[[composite]]` table in `data/open/prop_assets.toml` (a model built at load time from placed parts).
2. Control towers, the terminal 0x03E3, the civic tower 0x401E and the mural wall 0x401B.
3. Hangars.

The #2272 audit's fix issues overlap these rows: #2347 (hangars), #2338 (`tower:control`), #2348 (0x401B), #2351 (0x0515).
Several audit rows read the original as a different kind of building than the generator draws (0x04F8 and 0x04F9 are lighthouses, 0x02CE and 0x02CF a city block), so each PR checks the original on a sheet before modelling.
