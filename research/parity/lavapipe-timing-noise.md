---
summary: "Run-to-run spread of one binary as both variants of mise run ab on Span B lavapipe: 32.2% over 8 runs, other load slowing the loop up to 75.2%, and 9.6% on a quiet machine."
sidebar_label: "Timing noise of mise run ab"
---
# Parity: Timing Noise of `mise run ab` on Lavapipe

* **Scope**: how far one binary's Span B loop time on lavapipe, Mesa's software Vulkan driver, spreads against itself when `mise run ab` times it as both variants, what other processes' load does to it, and what `mise run ab` does about it; split from [`lavapipe-render-time.md`](lavapipe-render-time.md), which holds which renderer changes cut render time.
* **Sources**: `#1004` and `#1018`, each from one Windows machine on `mesa-dist-win 25.2.8`, Span B (`LOCATION 3680..=3979`, 300 ticks, defined in [`lavapipe-render-time.md`](lavapipe-render-time.md)); the pairs the spread needs are in [`lavapipe-ab-pair-count.md`](lavapipe-ab-pair-count.md).
  * **Evidence tier**: `[Bounded Observation]` throughout; each figure holds for the tree, machine and run it names.

## 1. One binary against itself on Span B (`#1004`, `#1018`)

`[Bounded Observation]`, Windows `mesa-dist-win 25.2.8`, one release binary as both variants of `mise run ab` ([`time-a-headless-render.md`](../../docs/howto/time-a-headless-render.md) § 3) or run back to back, each figure from one run on one machine; it says nothing about other days or cells.
On `71b6e10d` (`#1004`, 2026-11-23, 4 pairs, the order alternated, load not recorded) the loop medians were `4319.0` and `3914.5 ms` (`-9.4%`), `b` faster in 2 of 4 pairs, the eight runs spread `32.2%` (`3680.8..4867.3 ms`) and the stores hashed alike in every run: the owner's A/A bar (a median within `±1%`) was missed.
On `d4f00c76` (`#1018`, 2026-11-24, the owner's 16-thread Ryzen 7 7745HX laptop, other processes' share of all logical CPUs recorded per run), other load slows the loop: 8 spinning processes (about `55%` of the CPUs) raised the median `19.3%` over a quiet probe's (`2885.5` against `2418.05 ms`) and 16 (about `92%`) `75.2%` (`4237.3 ms`, its runs `4103.2..4318.1 ms`, inside `#1004`'s range); a steady load moved every run alike (spreads `3.7%` and `5.2%` under 8 and 16 spinners).
In `#1018`'s A/A the one run at `10.3%` other load was `16.3%` slower than the slowest of the four runs before it (`2815.1 ms`, at `3.1%..4.5%`); no probe tested whether that load caused it, and in a quiet probe a run at `12.7%` was faster than one at `5.3%` (`2482.7` against `2563.4 ms`).
On a quiet machine (`4.5%..12.7%` other load) seven runs still spread `9.6%` (`2338.1..2563.4 ms`), unexplained by load or by the effective clock (`119.2%..128.5%` of base, which did not order the runs); run order was already ruled out by `#1004`'s A/A, and a slow first run (`11.0%` over the median of the next seven in one quiet probe, the fastest after 120 s idle in another) is not separated from the load of starting the runner.
So `mise run ab` now records other processes' load per run, waits before each timed run for the machine to be at most `10%` busy, stops after a timed run over it, and runs one untimed, ungated warm-up round.
Its A/A with those checks stopped on the load check twice (after 5 and 2 of 8 runs, at `10.3%` and `10.2%` other load); a third, at a `15%` load bar, completed at `8.9%..11.2%` other load with a median change of `-1.07%` against `±1%`, each side faster in 2 of 4 pairs and the eight loops spread `6.2%` (`2302.9..2445.3 ms`): the bar was missed, and the owner accepted that one result as an exception, not a pass.
A Valgrind instruction count of a 30-tick render counted inside its unloaded range in one loaded cloud run, and outside glibc's allocator put #951's `0.13%` cut at 10 times its three-repeat range, at 29 to 49 times the render's wall time ([`lavapipe-instruction-counts.md`](lavapipe-instruction-counts.md), `#1122`).
_Source: [the same binary on both sides of `mise run ab`](../../work/2026-11/1004_ab-timing-runner/journal.md#2026-11-23-the-same-binary-on-both-sides-of-mise-run-ab-span-b-on-lavapipe), [what spreads one binary's Span B lavapipe runs](../../work/2026-11/1018_lavapipe-ab-variance/journal.md#2026-11-24-what-spreads-one-binarys-span-b-lavapipe-runs), [the A/A check after the fix](../../work/2026-11/1018_lavapipe-ab-variance/journal.md#2026-11-24-the-aa-check-after-the-fix-stopped-by-the-load-check), [the second re-run, completed](../../work/2026-11/1018_lavapipe-ab-variance/journal.md#2026-11-25-the-second-owner-approved-aa-re-run-at-a-15-load-bar-completed-missed-the-median-bar); as this note stated [`#1004`](../../work/2026-11/distill-lavapipe-render-time-3/journal.md#2026-11-23-one-binary-against-itself-through-the-interleaved-runner-as--3-stated-it-1004) and [`#1018`](../../work/2026-11/distill-lavapipe-render-time-3/journal.md#2026-11-24-what-spreads-one-binarys-span-b-lavapipe-runs-as--3-stated-it-1018)._

## Ruled out

* **A high priority as a fix for, and the CPU clock as the cause of, `mise run ab`'s spread (`#1018`):** under 16 spinning processes a high-priority render ran `3440.6` and `3478.9 ms`, then `27598.8 ms`, so priority is no stable fix; and the effective clock, `119.2%..128.5%` of base in every run, did not order the loop times; [journal](../../work/2026-11/1018_lavapipe-ab-variance/journal.md#2026-11-24-what-spreads-one-binarys-span-b-lavapipe-runs).

## Open questions

1. What spreads one binary's Span B lavapipe loop by `9.6%` on a quiet machine, and `6.2%` across the completed A/A's eight runs at `0.089..0.112` other load (`#1018`): load and clock did not explain the quiet-run `9.6%`, the `6.2%` was not traced, and the pairs `mise run ab` needs at that spread are in [`lavapipe-ab-pair-count.md`](lavapipe-ab-pair-count.md) (on Span B: about 20 for ±2%, no recommendation for ±1%).
   A change that cuts instructions can be gated on a count instead, which this spread does not reach ([`lavapipe-instruction-counts.md`](lavapipe-instruction-counts.md)).
