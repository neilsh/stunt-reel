---
title: "Build a distributable web film player"
started: 2026-12-09
issue: 2129
outcome: ""
---

# Build a distributable web film player

Plan: [`plan.md`](plan.md).
Picking community and retail films in the player: [`plan-film-picker.md`](plan-film-picker.md), decided 2026-12-11; its seven steps are issues linked from #2129.

## Handoff

The owner approved the plan and all 13 recommendations on 2026-12-09.
Phase 0, the spike (#2134), is done: [`journal.md`](journal.md) has its measurements and a go, and [`spike.patch`](spike.patch) its code.
Firefox and the owner's GPU are measured in the journal (#2176): Chrome holds the display's rate in every look on the laptop's RTX, and Firefox 162 on that Windows laptop offers no `clip-distances`, so the player needs the shader variant there (#2136); Safari (#2177) is still to come.
Phase 1 (#2135) is under way; each phase gets its own issue linked from #2129.
A first cut of phase 2 (#2136) is on the research site at `player/` (`crates/stunt-player-wasm`, `site/src/pages/player.astro`): the kit films with their own `.ALL`, a dropped `.FLM` and `.ALL`, the three looks, play, pause, seek and speed.
Open models load in a Web Worker ([ADR 0068](../../../docs/adr/0068-the-web-player-fits-open-models-in-a-worker.md), #2369): the player's wasm exports `fit_open_models` for the worker, whose `FittedModels::encode` gives the bytes the page decodes with `stunt_scene::handoff::decode_open_models`; the worker script and the swap-in are #2136's.
Open models are in (film-picker step 2): the page's worker fits them from the site's open-assets zip (`mise run open-assets`), a dropped `.FLM` without its `.ALL` plays on them, Shapes switches the kit films between their own `.ALL` and them (D12), `player/credits/` lists every bundled pack, and the film library's scripts (#2415) play as `lib:<id>` entries through `load_script`; the Films button shows on every visit since the owner's go-ahead on 2026-12-11, after #2447 bounded the long films' worlds.
The journal's [step 2 figures](journal.md#film-picker-step-2-open-models-in-chrome-2136) put CTRY on open models within the memory budget, INTRO a little over it and over the 1 s load rule (1.9 s), and the long community films far over both (up to 16 s and 1.5 GiB of wasm heap), because their static world grows with the film; that choice, and a zip twice the 3 MB budget, are the owner's before the library ships.
Your own files are in (film-picker step 5, #2416): Your files opens a folder or takes a drop holding the game or films, the game's `RES` files draw any film's stock shapes (Shapes: own `.ALL`, then the game's, then the open models), a custom shape no source supplies draws as a box with a note, and Disney's films, never hosted, list in the library only once the visitor's files hold them; [`journal.md`](journal.md#film-picker-step-5-your-own-files-and-the-game-folder-2416) has the figures, and the game's sound and remembering the folder are not done.
The clip-distances shader variant is in (#2136): an adapter without the feature, as Firefox 162 on the owner's Windows laptop, gets `mode13h.wgsl` without the outline band ([journal](journal.md#the-clip-distances-shader-variant-in-firefox-2136)); `?noclip` forces it.
