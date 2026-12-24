# Load times: journal

## 2026-12-23: Where a cached load goes

**Question**: how long a visit waits when the browser already holds every file, and on what.

**Method**: the published player at `7d4d95d`, in the Claude desktop app's browser (Chromium 156) on one Windows laptop with an AMD RDNA 2 GPU, one load of each address in turn, its files and shaders cached, twice each, reading `window.playerStats`.
The table is the whole record: no raw file was kept.

**Result**: milliseconds from navigation to the first moving frame, and the stages inside it.

| Film | First moving frame | Fit | Encode | Decode | Film load |
|---|---|---|---|---|---|
| `CTRY` (its own `.ALL`) | 84-204 | - | - | - | 9 |
| `747.FLM` | 848-867 | 446-447 | 75-77 | 81 | 172 |
| `ACCIDENT.FLM` | 2559-2581 | 594-595 | 63-75 | 104-107 | 1636-1651 |

One load of `ACCIDENT` with nothing cached took 8095 ms.

**Verdict**: control.
With the files cached, a film on the open models waits on the fit and its hand-over and then on its own load, which for a long film is the larger.

**Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) § 5.

## 2026-12-23: The sub-pixel cull skips far stretches of the path (#3253)

**Question**: what a long film's world build spends its time on, and whether the largest part can go without changing the world.

**Method**: `perf` on a release `stuntreel` playing `ACCIDENT` on the kit island's open models (`--force-open-models --headless --software-only --ticks 1`, 4-core cloud container), at `7d4d95d`.
Then the cull with the path cut into boxed runs of 32 segments, stopping at the first segment that shows the prop, and the distance-cut test (`scale_reach_may_drop`) reading each run's box instead of every eye, against `1307c04`, five interleaved runs a film ([`world-build.csv`](world-build.csv)).

**Result**: measuring every prop against every segment of the camera path (`reaches_a_pixel`) was 11.6% of the process and the scene build 36.0% (the profile was not kept).
Median world build, base then new: `ACCIDENT` 795 → 474 ms, `BACKSTAB` 870 → 463 ms, `CTRY` 11.1 → 10.7 ms.
Each film's vertex and index counts and its first frame's PNG are identical between the two builds, and a scratch build that ran the full scan beside the new test agreed on every prop of `ACCIDENT` and `BACKSTAB`.

**Verdict**: adopted, the saving on the two long films being larger than the spread of the runs.

**Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) § 5.

## 2026-12-23: The fitted models kept between visits (#3254)

**Question**: how much of a return visit's wait goes when the models the worker fitted are read back instead of fitted again.

**Method**: `747.FLM` from the address (`?film=`) in headless Chromium on a software GPU, 4-core cloud container, a cold visit and then a reload in the same browser context, four interleaved runs a build: `main` at `7d4d95d`, and this change on `1307c04` with #3253 ([`kept-models.csv`](kept-models.csv)).
Then [`kept-models.cjs`](kept-models.cjs), which exits 1 at the first case that ends wrong, in one browser context: a first and a return visit, two visits with the kept entry overwritten by four bytes, the second with the store refusing to delete, a film with posed people, one without, one with them picked while a changed pack order is being fitted, and a reload.

**Result**: on the return visit, median ms from the page script's start, `main` then this change: models on the page 777 → 169, film loaded 962 → 361.
The kept entry is 40.3 MB, or 51.2 MB with the posed people.
In the session the film without posed people drew from the entry that has them with no fit, both overwritten entries were fitted again once and the film played, the people picked during the refit were in the entry it left, and the changed order was read back on the next visit; one entry was held at each check.
The cold visits are not compared: the software GPU holds the page's thread for seconds in either build.

**Verdict**: adopted.

**Lives in**: [ADR 0078](../../../docs/adr/0078-the-web-player-keeps-the-fitted-open-models-between-visits.md), [`open-model-load.md`](../../../research/render-perf/open-model-load.md) § 5.
