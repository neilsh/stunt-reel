# Journal: BOMB's church roof pokes through the tower (#3766)

## 2026-12-28: steep faces near the ground keep their own depth

- **Question**: does bounding the slide of steep-faced vertices near the ground, as well as raised ones, stop BOMB's church roof showing over its tower?
- **Method**: cloud lavapipe, `main` `8e47cb9` plus the rule behind a `DBG_STEEP` switch (never committed), `mise run sweep -- --var DBG_STEEP=0,1 --track heuristic --target bomb:2-210`; the target was quoted in the issue's plan before the run.
- **Result**: [figures](sweeps/steep-prop-hold.toml).
  Film SSIM: `bomb` 0.9715 to 0.9736, `ctry` 0.9766 to 0.9768, `traintnl` 0.9690 to 0.9692, `land` 0.9753 to 0.9754, `intro`, `balloon` and `location` level.
  Target frames: SSIM +0.0160, index agreement +0.0051.
  Two frames fall by more than 0.005, `location` 276 (-0.0140) and 298 (-0.0074); the plan found the 161 changed pixels at 276 in the top 15 rows, along the foot of the hills.
  Why either frame falls is not known; 298 was not examined.
  By eye at `bomb` 12 the roof ends at the tower's edge but for a sliver reaching about three pixels past it.
  Modern and diagnostic stills at 14 ticks of each of the seven films are byte-identical with the switch off and on.
  The new `draw_order.rs` test fails without the rule and passes with it.
- **Verdict**: the adoption rule gives no winner (film means short of +0.002 each or +0.004 on one; target index not above +0.010). The owner waived the bar on 2026-12-28 ("Yes, waive the bar", [the question](https://claude.ai/code/project/chan_01VnoHCVrEw6USZe2CqVCpfG?thread=cmsg_01VnoHCVrEw6USZe2CqVCpfG1tEhQvaFuAsZE3zqZGqEj5)), so it merges.
- **Lives in**: [`raised-prop-slide.md`](../../../research/parity/drawing/raised-prop-slide.md#4-bombs-church-a-walls-foot-seen-from-near-the-ground).

## 2026-12-28: the planner's tighter near bound was ruled out

- **Question**: does raising the nearer bound from 90% to 98% remove the sliver left at `bomb` 12?
- **Method**: the planner's trial against `main` `3dc6dfc`, reported in [#3766's plan](https://github.com/neilsh/stunt-reel/issues/3766); not rerun here, and no sweep file was kept.
- **Result**: it removes most of the sliver, but 23 `location` frames fall by more than 0.005 and the film by 0.0004.
- **Verdict**: rejected, on those falls.
- **Lives in**: [`raised-prop-slide.md`](../../../research/parity/drawing/raised-prop-slide.md#ruled-out).
