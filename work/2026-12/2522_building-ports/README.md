---
title: "Open models: 30 hangars, churches and barns draw the wrong building or look"
started: 2026-12-19
issue: 2522
outcome: ""
---

# Open models: 30 hangars, churches and barns draw the wrong building or look

The [approved buildings plan](https://github.com/neilsh/stunt-reel/issues/2520#issuecomment-7817633000) sets the shared building recipe and sample gate.
The revised [port issue](https://github.com/neilsh/stunt-reel/issues/2522) assigns 31 checklist rows and the domed cylinder from #2521.

## Row ledger at `697011e9`

| Default winner | IDs |
|---|---|
| Generated | `0x0262 0x0263 0x02CE 0x02CF 0x0515 0x05AA 0x0602 0x0604 0x060A 0x0692 0x0745 0x4002 0x4017 0x401A 0x401F 0x4023 0x4024 0x402F 0x4032 0x4048 0x4051 0x4067 0x4069 0x4082 0x4084` |
| Picks | `0x060C 0x063C 0x063E` |
| Kenney | `0x059F 0x403A 0x4066` |
| Sand3d | `0x4074` |

All six `church` consumers (`0x0515 0x05AA 0x4017 0x401A 0x4032 0x4048`) and all four `barn:open` consumers (`0x0262 0x0263 0x4023 0x4024`) are in the ledger.
The sample changes the default winner for three generated rows.
The pack-count test on this base derives its expectations from the row tables, and the ignored `print_default_order_pack_counts` test prints totals for the PR.

## Sample handoff

- `0x02CF` uses a stepped city block in masonry and slate, with one muted brick-brown accent and a glazing band on the high mass.
- `0x0745` uses a low arched roof, a warm neutral wall and a charcoal sliding door.
- `0x4017` uses a gabled nave, full-length side aisles, a diamond in the clear gable area and two octagonal towers under tall dark spires.

The sample forms and materials were designed by eye from the prop sheets.
The rows supply kinds, seeds, fronts and a feature, with placement through the existing exact-bounds path.
The square samples retain their full footprints and use explicit orientation, which the exact-bounds path applies without a long-axis heuristic.

An independent Gemini Helium visual review found that the 0x02CE tower anchored to the city block's shorter secondary mass, that the block's accent read olive-khaki, and that 0x4017's entrance and spires needed clearer proportions.
The feature anchor is now kind-scoped to the city-block peak, the accent uses warm brick/brown tones, and the church got a clear entrance and aisles that reach the rear wall (its lower spires and belfry break from that round were later dropped).
The current prop sheets of the three samples are posted in the project thread.
The 0x02CE tower render used a temporary local row that was reverted; 0x02CE remains unbound pending sample approval.
The earlier film-frame comparisons are stale and are not current evidence.
The other 29 rows and the generator and asset retirements follow Neil's sample approval.
Neil [approved the samples](https://github.com/neilsh/stunt-reel/issues/2522#issuecomment-7906185076) at `a99c4df6`.
After the later refinements he chose the current samples with the older tall spires on `0x4017`, so the church's twin spires are single tall cones again, without windows or tower doors.
Review at `c26e3135` found that the windowless-mass rule redrew 96 existing rows; it now applies only to masses a design marks `blank`.
Before binding `0x02CE`: its tower stands flush with the peak on two sides in another colour, which would z-fight.
The full-port round requires a fresh Opus blind grade.

`mise run check -- --step-timeout 600` passes 11/11 steps on the combined sample revisions.
Seven adapter-dependent GPU tests were skipped because this host has no usable adapter.

The independent [redraw issue](https://github.com/neilsh/stunt-reel/issues/2593) covers seven existing rows.
`0x0372` landed in #2520.
`0x4087`, `0x405D` and `0x4052` have film evidence under its corrected plan.
