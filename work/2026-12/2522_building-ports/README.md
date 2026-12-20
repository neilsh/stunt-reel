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

- `0x02CF` uses a stepped city block in masonry and slate, with one muted accent and a glazing band on the high mass.
- `0x0745` uses a low arched roof, a warm neutral wall and a charcoal sliding door.
- `0x4017` uses a gabled nave, narrow side aisles, a diamond over the portal and two octagonal towers under dark spires.

The sample forms and materials were designed by eye from the prop sheets.
The rows supply kinds, seeds, fronts and a feature, with placement through the existing exact-bounds path.
The square samples retain their full footprints and use explicit orientation, which the exact-bounds path applies without a long-axis heuristic.

Local evidence is under `build/scratch/2522/`, including the five-view prop sheet and the film-frame comparisons.
The other 29 rows and the generator and asset retirements follow Neil's sample approval.
The full-port round requires a fresh Opus blind grade.

The independent [redraw issue](https://github.com/neilsh/stunt-reel/issues/2593) covers seven existing rows.
`0x0372` landed in #2520.
`0x4087`, `0x405D` and `0x4052` have film evidence under its corrected plan.
