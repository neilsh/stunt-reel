# The web player's Modern world is built per cut-bounded window and swapped between frames

## Status

Accepted 2026-12-23 ([#3158](https://github.com/neilsh/stunt-reel/issues/3158), Neil's go on P1 of [#2494](https://github.com/neilsh/stunt-reel/issues/2494)).
Opt-in under `?detail=stream`; the default stays off while #3158's load and heap bars are not met ([open-model load](../../research/render-perf/open-model-load.md) section 5).

## Context

The modern look draws 32 times `PLAYONE`'s scenery detail (`MODERN_SCENERY_DETAIL`).
On the two long community films, switching to it blocks the page's thread for seconds ([open-model load](../../research/render-perf/open-model-load.md) section 5).

## Decision

* A film is cut into windows of whole shots, each at least 10 s, the last aside (`stunt_core::scene::detail_windows`).
* Modern opens on the classic-detail world, and a dedicated worker builds one window at a time: the one after the playhead's.
* A built window replaces the world, in the scene and renderer together, only between frames and only where the picture jumps anyway: a cut, seek, step or wrap during play.
* A window not ready as the picture enters it leaves the classic-detail world, and the build moves on to the window after it.
  Nothing swaps in while paused; a paused seek out of the installed window puts the classic world back, which covers the whole film.
* A window's planned world is at most 125 MiB: a larger one is built again at the scenery detail, of 16, 8, 4 and 2, that `stunt_player::detail::fit_window` picks ([#3192](https://github.com/neilsh/stunt-reel/issues/3192)).
* While a window is installed, the classic world's mesh arrays are held only in its plan, and are copied back into the scene with the classic world.
* Every view draws the film camera's window.
* The choice of what draws and what builds is `stunt_player::detail::DetailStream`, pure and tested natively.

## Consequences

* A film script on the open models alone streams: the worker builds from nothing else.
  Other films load their Modern world whole, as before.
* A film with no cut stays at classic detail until a seek or the loop.
  A window not built by the time it is entered stays classic for as long as the film plays on inside it.
* Native `stuntreel`, Classic and Diagnostic keep one up-front build.

## Considered options

* **Fade between worlds, or swap off screen only.** Each needs its own visual measurement; a swap at a cut is hidden already.
* **Build on the page's thread.** A window's build blocks it for longer than the 100 ms bar.
* **Keep two or more windows ready, or build the playhead's own late one.** Dropped in the [#3159 plan](https://github.com/neilsh/stunt-reel/issues/3159): its model of build times and random seeks found little to gain from either, at the memory of one more window.
* **A byte budget shared by the windows held.** A window's detail would depend on its neighbour, so a stretch could look different on the next lap.
