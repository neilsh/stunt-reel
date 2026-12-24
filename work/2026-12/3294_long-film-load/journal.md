# Journal

## 2026-12-24: A long film's own load cut (#3294)

**Question**: how much of a long film's own load goes when work that depends only on a shared mesh, or on a repeated pose, is done once, with the world it builds unchanged.

**Method**: [`long-film-bench/run.sh`](long-film-bench/run.sh) with its `inputs`, `build`, `digest` and `time` steps, `main` against this change, on a 4-core Intel Xeon (2.10 GHz) cloud container.
`time` runs `Kit::scene` then `PlannedWorld::take_from` as release wasm under Node 22.24, with no graphics work, on the open models, classic look: five interleaved rounds a film, each a new process with five loads, nothing else running.
"Total" is the scene load plus the outline plan.
`digest` hashes the `Debug` text of each film's shapes, world and plan, natively, for `ACCIDENT`, `BACKSTAB`, `CTRY`, `INTRO`, `747`, `2000AD`, `AIRSHOW` and `AFTERBRN`, in Classic and Modern, on the open models and on the film's own `.ALL` where it has one.
The change was timed twice, on `main` at `a7c042d` and at `5a180dd` ([`long-film-time.txt`](long-film-time.txt)); the digests are from `5a180dd` ([`long-film-digest.txt`](long-film-digest.txt)).

**Result**: median total ms, `main` then this change, first load in a process:

| `main` at | `ACCIDENT` | `BACKSTAB` |
|---|---|---|
| `a7c042d` | 1,793 → 1,141 | 1,635 → 1,223 |
| `5a180dd` | 1,960 → 1,162 | 1,733 → 1,269 |

On `5a180dd` the later loads in the same process went 1,344 → 796 and 1,229 → 825.
All 30 worlds compared were identical.
The planner's trial also built the wasm with `+simd128`, three runs each: the ranges overlapped, so no gain was resolved; its output was not kept.

**Verdict**: adopted, against the bars set on the issue: the first load plus plan at least 25% faster on `ACCIDENT` and 10% on `BACKSTAB` (measured 41% and 27% on `5a180dd`), and no digest differing.

**Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) § 5.
