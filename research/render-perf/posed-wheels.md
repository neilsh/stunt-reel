---
summary: "Turning wheels (#3684): outlining each posed vehicle again took about 0.5 ms; turning the outline built at rest cut HIGHWAY from 12.9 to 10.7 ms a frame on an RTX 4070."
sidebar_label: "Turning wheels"
---
# Render Perf: Outlines of Turning Wheels

* **Scope**: what a rolling wheel costs the modern look's frame, natively on one Windows laptop's RTX 4070.
* **Sources**: `#3684`, one session on 2026-12-26 on AC power, open models.
  * **Evidence tier**: `[Bounded Observation]` throughout; each figure holds for that tree, machine and run.

## 1. Where the time went

A wheel that rolls changes its vehicle's angle bank, so the scene renderer decoded, outlined and uploaded the vehicle again on each frame its pose changed.
With timers around the decode on `HIGHWAY` ticks 100 to 499, posing the joints took about 8 µs a call and outlining the posed shape about 515 µs; five vehicles missed the decode cache on all 400 frames.

## 2. The change

A wheel's turn is rigid, so the renderer keeps the outline of the vehicle with its wheels at rest in its decode cache and turns that outline's wheel vertices and apexes ([`outline::turned`](../../crates/stunt-render/src/outline.rs)).
The rest outline is looked up under one light, since our shapes carry none and an actor's light turns with it.

| `HIGHWAY` ticks 100 to 499, 1280×960, ms a frame, 6 rounds | Median | Range |
|---|--:|--:|
| `da7ce6b2d` | 12.91 | 12.64 to 13.20 |
| with the turned outline | 10.69 | 10.36 to 11.30 |

The two builds' stills of the 57 of those ticks that divide by 7 were identical in every pixel.

**Method**: release `stuntreel --headless --force-open-models --look modern --width 1280 --height 960 --report-timing --no-sound`, the timing loop over 400, with PNG writing skipped by a local probe and the two builds' order alternating.

## Ruled out

1. Posing the joints as the main cost: about 8 µs a call, against about 515 µs for outlining the posed shape (§ 1).

## Open questions

1. What else the rolling costs: with the wheel angle forced to 0, `#3684` measured 8.87 ms a frame at `940b05b2b` and 9.41 ms at `3ed1ab975`, neither of which this session re-ran.
