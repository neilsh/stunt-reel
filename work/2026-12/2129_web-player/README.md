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
Phase 0, the spike (#2134), is done: [`journal.md`](journal.md) has its measurements and a go, and [`spike.patch`](spike.patch) its code, which no longer applies to `main`.
Firefox and the owner's GPU are measured in the journal (#2176): Chrome holds the display's rate in every look on the laptop's RTX, and Firefox 162 on that Windows laptop offers no `clip-distances`, so the player needs the shader variant there (#2136); Safari (#2177) is still to come.
Phase 1 (#2135) is done; each phase gets its own issue linked from #2129.
Still open as of 2026-12-25: the community `.ALL` archives (#2417), and detail windows for the Modern look (#3158, #3159, #3192).
A first cut of phase 2 (#2136) is on the research site at `player/` (`crates/stunt-player-wasm`, `site/src/pages/player.astro`): the kit films with their own `.ALL`, a dropped `.FLM` and `.ALL`, the three looks, play, pause, seek and speed.
Open models load in a Web Worker ([ADR 0068](../../../docs/adr/0068-the-web-player-fits-open-models-in-a-worker.md), #2369): the player's wasm exports `fit_open_models` for the worker, whose `FittedModels::encode` gives the bytes the page decodes with `stunt_scene::handoff::decode_open_models`; the worker script and the swap-in are #2136's.
Open models are in (film-picker step 2): the page's worker fits them from the site's open-assets zip (`mise run open-assets`), a dropped `.FLM` without its `.ALL` plays on them, Shapes switches the kit films between their own `.ALL` and them (D12), `player/credits/` lists every bundled pack, and the film library's scripts (#2415) play as `lib:<id>` entries through `load_script`; the Films button shows on every visit since the owner's go-ahead on 2026-12-11, after #2447 bounded the long films' worlds.
At step 2 the journal's [figures](journal.md#film-picker-step-2-open-models-in-chrome-2136) put the long community films far over budget (up to 16 s and 1.5 GiB of wasm heap); [after #2447](journal.md#after-2447-bounded-the-world) they load in about 3.5 s within about 460 MiB, though the modern look on a long film still takes about 17 s, and the open-assets zip was over its 3 MB budget (#2448) until the smoke PNGs shrank (#2490) and the posed people moved to a zip fetched only for a film that names one (#2491): 1.7 MB for the others ([journal](journal.md#the-posed-people-in-their-own-zip-2491)).
Your own files are in (film-picker step 5, #2416): Your files opens a folder or takes a drop holding the game or films, the game's `RES` files draw any film's stock shapes (Shapes: own `.ALL`, then the game's, then the open models), a custom shape no source supplies draws as a box with a note, and Disney's films, never hosted, list in the library only once the visitor's files hold them; [`journal.md`](journal.md#film-picker-step-5-your-own-files-and-the-game-folder-2416) has the figures.
Chrome and Edge offer to reopen the game folder on the next visit (#3235; [journal](journal.md#2026-12-23-reopening-the-game-folder-in-a-headed-chromium-3235)).
The clip-distances shader variant is in (#2136): an adapter without the feature, as Firefox 162 on the owner's Windows laptop, gets `mode13h.wgsl` without the outline band ([journal](journal.md#the-clip-distances-shader-variant-in-firefox-2136)); `?noclip` forces it.
Offline play is in (#2427, #2138 PR A): `site/public/player/sw.js` keeps the build files, the kit, the catalogue and the open-assets zips in Cache Storage and drops the kit when its URL answers 404; reloading with the network off loads CTRY ([journal](journal.md#offline-play-2427)); the release zip for hosting a copy is in (#2428): `mise run player-release` packs the player into a zip beside the page that anyone can serve anywhere, fetching the kit, the catalogue and the films from our site; [`journal`](journal.md#release-zip-2428) has its layout.
The `?debug` inspector's open-model row, permalink and film count are PR 1 of #2280 ([journal](journal.md#2026-12-22-the-inspectors-open-model-row-permalink-and-film-count-2280)); PR 2, the swap of the picked occurrence, is in ([journal](journal.md#2026-12-22-swapping-the-picked-occurrence-between-game-and-open-model-2280)).
The pick and the diagnostic labels list only the level of detail the frame draws (#3019, [journal](journal.md#2026-12-22-the-inspector-picks-only-the-level-of-detail-drawn-3019)).
Left to a person, with and without retail files: the Chrome/WebGPU check of the panel on a kit film with `?debug`, swapping an actor, a building and a flat tree each way, then a revert and a look change, and of the row link on a build made with the commit set.
Detail windows for the Modern look (#2494) are proved natively (P0, `--detail-window`): [`journal`](journal.md#2026-12-22-detail-windows-proved-natively-2494) has the frame proof and costs; the browser baseline is in the [next entry](journal.md#2026-12-22-detail-windows-in-the-browser-baseline-and-one-prototype-swap-2494), measured against the bars approved on #2494 (2026-12-20).
