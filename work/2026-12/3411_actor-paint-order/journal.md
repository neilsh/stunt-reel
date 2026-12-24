# Journal

## 2026-12-24: Actors painted in the walk's order

**Question.** Does painting actors as `PLAYONE`'s scenery walk orders them fix the films that build a set around or behind their actors, without costing a frame?

**Method.** `mise run re-tool -- disasm` on the unpatched image: the slot loop `0x1DD5..0x1E3A`, the queue push `0x1AD8..0x1B0B`, the entry sort `0x1B8C..0x1BFE`, the plane, slope, `SP_1NODE` and `SP_LEAF` handlers `0x1EF2..0x2354`.
The port is [`world/actor_walk.rs`](../../../crates/stunt-core/src/world/actor_walk.rs).
Then renders of one binary with the order behind [`switches/DBG_ACTOR_ORDER.diff`](switches/DBG_ACTOR_ORDER.diff) (0 is before, 1 is after), on lavapipe at 320x200:
`mise run sweep -- --var DBG_ACTOR_ORDER=0,1 --track evidence` over the reference films,
and `mise run batch-parity -- --stages render,score --rerun render --no-build --software-only` over the seven community films #3350's plan names, once per value.

**The ground.**
The plan's first choice, a ground that writes no depth, was swept with the order ([`sweeps/actor-order-and-ground.toml`](sweeps/actor-order-and-ground.toml), measured on the tree before PR 3441 merged).
It raised the reference mean from 0.9681 to 0.9704 but lowered 17 `intro` and `ctry` frames by more than 0.005.
In `intro` 893 and 2201 the lost pixels are two one-pixel ground strips at the horizon: without the ground's depth a mountain, painted after the ground, covers them, and the capture shows them over it.
So the walk appears to paint some flat ground after that mountain, which our ground pass does not model; the other fifteen frames were not looked at, and the ground switch of that sweep was not kept.
The ground keeps its depth, and only painted actors' fragments ignore the ground plane's (`painted_depth` in `mode13h.wgsl`).
The rise is the same with and without the actor order, so it comes from the ground (probably the feet of props that reach below it), and is left for later work.

**Result.**

Reference films ([`sweeps/actor-order.toml`](sweeps/actor-order.toml)): the mean rises from 0.9681 to 0.9682 (`bomb` 0.9706 to 0.9709), no frame falls by more than 0.005, and the winner line is `winner: DBG_ACTOR_ORDER=1 adopts (evidence, film means)`.
Both sides of the sweep paint a sphere-ranked actor shape in list order ([ADR 0056](../../../docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md) shapes, new in this change).

Against `main` (`a5c54c2`) with `mise run parity`, `main`'s scores equal the committed lavapipe pins:

| Film | `main` | This change | Frames changed | Frames up > 0.005 | Worst frame |
|---|---|---|---|---|---|
| `ctry` | 0.976591 | 0.976591 | 0 | 0 | 0 |
| `intro` | 0.970287 | 0.970418 | 89 | 0 | -0.0002 |
| `land` | 0.974555 | 0.974598 | 64 | 0 | 0 |
| `balloon` | 0.963523 | 0.963600 | 21 | 0 | 0 |
| `traintnl` | 0.967861 | 0.968006 | 60 | 0 | -0.0005 |
| `bomb` | 0.970598 | 0.970902 | 50 | 6 | -0.0010 |
| `location` | 0.953485 | 0.953593 | 72 | 1 | 0 |

In the frames that move most, something a nearer actor's depth had hidden now shows as in the capture (capture, `main`, this change): [`bomb` 3378](images/bomb-3378.png), [`location` 969](images/location-969.png), [`intro` 1420](images/intro-1420.png).

Community films ([`community-means.csv`](community-means.csv)), mean SSIM over scored frames, with `PFONT.BIN`; part B's recorded means for comparison ("Before" is the switch at 0, which already paints sphere-ranked shapes):

| Film | Part B | Before | After | Frames up > 0.005 | Frames down > 0.005 |
|---|---|---|---|---|---|
| `ufoact2-devscn23` | 0.5795 | 0.5795 | 0.9980 | 443 | 0 |
| `egalloc-egalloc1` | 0.8807 | 0.8807 | 0.9538 | 135 | 0 |
| `egalloc-egalloc5` | 0.8619 | 0.8637 | 0.9394 | 357 | 7 |
| `boz-end3` | 0.9165 | 0.9165 | 0.9443 | 563 | 1 |
| `twars2-b` | 0.9197 | 0.9197 | 0.9384 | 801 | 0 |
| `twars2-t` | 0.9219 | 0.9219 | 0.9275 | 204 | 2 |
| `twars2-u` | 0.7818 | 0.7818 | 0.9621 | 1174 | 0 |

The frames the issue and the plan list:

| Frames | Before to after | Verdict |
|---|---|---|
| `egalloc-egalloc1` 9769, 10352 ([picture](images/egalloc-egalloc1-10352.png)) | 0.001 to 0.964, 0.000 to 0.952 | fixed |
| `egalloc-egalloc5` 7459 | 0.002 to 0.704 | the ship shows; a roof piece still differs |
| `ufoact2-devscn23` 1860, 4951 ([picture](images/ufoact2-devscn23-4951.png)) | 0.540 to 0.998, 0.555 to 0.999 | fixed |
| `twars2-t` 5732 | 0.993 both | part A had fixed it |
| `boz-end3` 15764 ([picture](images/boz-end3-15764.png)) | 0.286 to 0.854 | the domes show; the shuttle is still dark and turned, probably #3381 |
| `egalloc-egalloc5` 7195-7899 | worst -0.025 | the trial's 0.16 to 0.20 loss is gone; see below |
| `egalloc-egalloc5` 1332, 1420, 1156, 2829, 9054, 9142; `boz-end3` 18030 | unchanged | the trial's losses do not appear |
| `twars2-b` 7581-7932 | +0.014 | improved |

The frames that fall:

* `egalloc-egalloc5` 7184 to 7856, seven frames by 0.014 to 0.025 ([7316](images/egalloc-egalloc5-7316.png)): two copies of shape `0x7E14` stand at one position with one depth word.
  The walk splits both alike, so slot 8 is painted over slot 7 on each.
  In renders with one copy left out by a throwaway switch (not kept, figures not recorded), the capture at 7316 matches slot 7 alone, and at 7228, 7668 and 7856 it is closer to slot 8 alone.
  The cause is not found.
* `boz-end3` 12915, by 0.016: the capture is one flat grey there, which neither render has ([#3409's journal](../3409_switched-off-slots/journal.md)).
* `twars2-t` 2476 and 2487: the capture shows a flash that neither render has.

Modern look: twelve ticks of eight films render identical stills from `main`'s binary and this change's; four of the twelve are one near-black picture and test little.

Timing on lavapipe, four rounds, `main`'s binary against this change's ([`intro-timing.csv`](intro-timing.csv), [summary](intro-timing-summary.md)): the render loop's median is unchanged on `intro` 2380-2440 (+0.3%) and 3.6% longer on `intro` 1380-1440.
`--report-timing`, two runs each, gives `renderer_open` 160 and 167 ms on `main` and 232 and 248 ms with this change, probably the added pipelines; no GPU was measured.

A first round of these two checks compared two builds of `main` (the second build reused the first's artifacts in the shared target directory), so it was discarded.

**Verdict.** Adopted: the order is read from the binary (`[Established]`, not watched live), the reference sweep adopts and no community film falls below part B's mean.

**Lives in.** [`scene-walk-actors.md` § 2](../../../research/playone-exe/scene-walk-actors.md#2-how-each-node-passes-it-on), [`render-model.md` § 3](../../../research/parity/drawing/render-model.md#3-where-we-imitate-the-painter).
