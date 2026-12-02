---
summary: "Where the terrain loss of TRAINTNL, LAND and BALLOON lies: in windows holding an edge (props, actors, patch edges), not flat ground; PLAYONE's 12-bit angle lookup cuts it 9-18%."
sidebar_label: "Terrain loss on three films"
---

# Terrain Loss on `traintnl`, `land` and `balloon`

Terrain is about a third of the loss on three films: 34.7% of `traintnl`'s `1 - SSIM`, 35.4% of `land`'s and 33.0% of `balloon`'s (the `[<film>.loss]` tables of [`expected/lavapipe.toml`](expected/lavapipe.toml) at `crates` `51c262b`).
This note says where that loss lies and what puts it there.
How the class is measured is [`attribution.md` § 1](attribution.md#1-method-loss-by-render-layer); the projection rules it tests against are [`truncated-vertices.md`](truncated-vertices.md).

## 1. The loss is at edges, not in the ground's shade

`[Bounded Observation]`, lavapipe, `main` at `87f76b8`, the 97, 112 and 107 scored frames of the three films.
Each SSIM window's terrain share, grouped by what the whole window holds (first match wins):

| Window holds | `land` | `traintnl` | `balloon` |
|---|---|---|---|
| a props pixel (scenery or a ground decal) | **43%** | **48%** | 18% |
| an actor pixel | 15% | 25% | **43%** |
| a terrain edge between ramps (patch edge) | 21% | 22% | 21% |
| a terrain edge within one ramp (shade step) | 11% | 2% | 12% |
| sky | 9% | 2% | 5% |
| ocean | 2% | 0% | 1% |
| no edge at all | 0% | 0% | 0% |

* **Flat ground costs almost nothing.**
  Windows without an edge hold 0.00001 to 0.00003 of the 0.019 to 0.028 terrain loss, and the terrain pixels more than 2 px from an edge or another class take the capture's palette index on all but a rounding 0% of pixels.
  Split by pixel instead of by window, those flat pixels carry 44% to 48% of the class, because a window's loss is shared among all its pixels; the window split says what the loss comes from.
  The ground's colour and shade inside a patch match `PLAYONE`'s ([`terrain-shade.md`](../playone-exe/terrain-shade.md)); the class's loss is where it borders something else.
* **Props and actors, not terrain, draw most of those edges.**
  On `land` and `traintnl` nearly half sits in windows holding a props pixel (on `land` 606 the runway decals), and on `balloon` 43% in windows holding the balloon or its ropes.
  The split is by what our render draws and says where the loss is, not what is wrong (attribution.md § 1): these windows' terrain loss may come from the prop or actor edge, the terrain edge beside it, or both.
* **Truncation toward the centre is rarely the clear signature.**
  Frames whose terrain edges move toward the centre on both sides, the edge probe's signature for it ([`probes.md` § 12](probes.md#12-edge-offsets-edges)), hold 3.8% of `land`'s terrain loss, 0.9% of `balloon`'s and none of `traintnl`'s.
  Frames whose capture edges sit a row above ours on one or both sides hold 41% (`land`), 34% (`traintnl`) and 23% (`balloon`), and a row below 8%, 12% and 1%; the rest is mixed.
  These are buckets of a heuristic on the probe's neighbour counts, and a one-sided bucket can hold truncation below the centre ([`truncated-vertices.md` § 1](truncated-vertices.md#1-where-our-pixels-and-playones-differ)), so the 3.8% is not a bound on it.
* **No single page shift fits.**
  The best one-pixel shift of our page, chosen per frame, removes 10%, 11% and 5% of the terrain loss; of the 108 frames one helps, 107 want ours moved up or left, never right, and each of the four one-pixel shifts applied to a whole film scores worse than none.

_Source: [what lies under the terrain loss](../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-what-lies-under-the-terrain-loss)._

## 2. Where it lies by frame run

`[Bounded Observation]`, as § 1; runs are stretches whose leading window kind and level hold, read off the per-frame table, not shots from the film.
Runs holding at least 10% of a film's terrain loss:

| Film | Ticks | Share | What borders the ground there |
|---|---|---|---|
| `land` | 12-155 | 20% | the runway decals, patch and shade edges |
| `land` | 166-375 | **36%** | patch edges, the jet, props ([#1560](https://github.com/neilsh/stunt-reel/issues/1560)) |
| `land` | 518-617 | 20% | the runway decals and the jet, a row low (§ 3) |
| `land` | 771-1071 | 11% | decals and patch edges |
| `traintnl` | 12-199 | 29% | the track and scenery, patch edges |
| `traintnl` | 210-276 | 13% | the train and its track, 10 px off at 243 before the per-word camera blend of [#1556](https://github.com/neilsh/stunt-reel/issues/1556) |
| `traintnl` | 287-617 | 27% | scenery and the track |
| `traintnl` | 628-716 | 14% | the train |
| `traintnl` | 727-1002 | 10% | patch edges, the track, the train |
| `balloon` | 265-452 | **36%** | the balloon's ropes |
| `balloon` | 463-595 | 15% | patch edges, props |
| `balloon` | 804-1178 | **42%** | the balloon, patch edges, props |

`traintnl` 1013-1101 and `balloon` 12-254 hold no terrain.

_Source: [what lies under the terrain loss](../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-what-lies-under-the-terrain-loss)._

## 3. `PLAYONE`'s 12-bit angle lookup cuts the terrain loss

`PLAYONE` builds the view's and each actor's rotation from the angle words with their low 4 bits dropped ([#1553](https://github.com/neilsh/stunt-reel/issues/1553)); our rotations used all 16 bits before #1553, so each of our angles was up to 15 BAM (0.08 degrees) larger than `PLAYONE`'s, never smaller.
`[Bounded Observation]`, lavapipe, `87f76b8`, a switch clearing the low 4 bits of every angle word before it becomes radians:

* It raises every film: mean SSIM 0.9313 to 0.9448 over the seven, from `land` +0.0044 to `bomb` +0.0242 (`balloon` +0.0110, `traintnl` +0.0161); 101 frames fall by more than 0.005, the worst `land` 562 (−0.1205).
* It cuts the terrain loss by 8.7% on `land` (0.01942 to 0.01773), 15.1% on `traintnl` and 17.6% on `balloon`, most on the runs a row off: `land` 518-617 −27% (540 SSIM 0.806 to 0.906, 606 0.862 to 0.947), `balloon` 265-452 −25% (298 0.868 to 0.917, the ropes landing on the capture's) and `traintnl` 287-617 −23%.
* So `land` 540 and 606's runway and hill, a row off and best paired at the current tick in #1551's retime survey, are mostly this lookup: 606's index mismatch falls from 7.2% to 2.1% of the page.
* It leaves `land` 166-375 and `traintnl` 210-276 within 2% of where they were, and raises `land` 628-760 (+11%) and 771-1071 (+8%).

Of the levers measured on these films (it and the one-pixel page shift), it is the larger; [#1553](https://github.com/neilsh/stunt-reel/issues/1553) adopted it at each slice keyframe, for the view and the actors ([`coordinates-and-units.md` § 3.4](../formats/concepts/coordinates-and-units.md#34-rotation-conventions--unit-quaternions-seam-2)).

_Source: [the 12-bit angle lookup removes the row-low run](../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-the-12-bit-angle-lookup-removes-the-row-low-run)._

`[Bounded Observation]`, 2026-12-02, canonical lavapipe: `traintnl` 243's train and track were the camera's fast turn, which our look-at blend missed; with the view's words blended one by one and then masked ([#1556](https://github.com/neilsh/stunt-reel/issues/1556)), 243 goes from 0.7339 to 0.9480 and `land` 562, which the keyframe mask had dropped, from 0.7966 to 0.9358.
_Source: [the view's words blended per word, then through the 12-bit lookup](../../work/2026-12/1556_camera-per-word/journal.md#2026-12-02-the-views-words-blended-per-word-then-through-the-12-bit-lookup)._

## Ruled out

* Flat ground shade as a share of the terrain loss: windows without an edge hold at most 0.00003 of it ([entry](../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-what-lies-under-the-terrain-loss)).
* Truncation toward the centre as the main edge offset: its clear two-sided signature holds at most 3.8% of a film's terrain loss ([entry](../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-what-lies-under-the-terrain-loss)).
* A constant one-pixel page offset over a film: each of the four film-wide shifts scores worse than none ([entry](../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-what-lies-under-the-terrain-loss)).

## Open questions

1. What `land` 166-375's terrain loss is, the film's largest run, which the 12-bit lookup leaves ([#1560](https://github.com/neilsh/stunt-reel/issues/1560)).
2. What remains on `balloon` 804-1178 (42% of its terrain loss, −15% with the lookup): the balloon's outline and patch edges, not yet probed.
3. Why the lookup raises `land` 628-760 and 771-1071.
