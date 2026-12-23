# The web player's Modern world is built per cut-bounded window and swapped between frames

## Status

Accepted 2026-12-23 ([#3158](https://github.com/neilsh/stunt-reel/issues/3158), Neil's go on P1 of [#2494](https://github.com/neilsh/stunt-reel/issues/2494)).
Opt-in under `?detail=stream`; the default waits on #3158's acceptance figures.

## Context

The modern look draws 32 times `PLAYONE`'s scenery detail ([ADR 0060](0060-the-static-world-is-streamed-each-frame-not-uploaded.md), [ADR 0068](0068-the-web-player-fits-open-models-in-a-worker.md)).
Building that world for a whole long film blocks the page for seconds before the picture moves.

## Decision

* A film is cut into windows of whole shots, each at least 10 s (`stunt_core::scene::detail_windows`).
* Modern opens on the classic-detail world, and a dedicated worker builds one window at a time: the one after the playhead's.
* A built window replaces the world, in the scene and renderer together, only between frames and only where the picture jumps anyway: a cut, seek, step or wrap during play.
* A window not ready then leaves the classic-detail world until the next such moment.
  Nothing swaps in while paused; a paused seek out of the installed window puts the classic world back, which covers the whole film.
* Every view draws the film camera's window.
* The choice of what draws and what builds is `stunt_player::detail::DetailStream`, pure and tested natively.

## Consequences

* A film script on the open models alone streams: the worker builds from nothing else.
  Other films load their Modern world whole, as before.
* A shot longer than a window, or a film with no cut, stays at classic detail until a seek or the loop.
* Native `stuntreel`, Classic and Diagnostic keep one up-front build.

## Considered options

* **Fade between worlds, or swap off screen only.** Each needs its own visual measurement; a swap at a cut is hidden already.
* **Build on the page's thread.** A window's build blocks it for longer than the 100 ms bar.
* **Keep two or more windows ready.** Left to P2, which holds them by a byte budget.
