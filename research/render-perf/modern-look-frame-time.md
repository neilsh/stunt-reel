---
summary: "Modern-look ms/frame per reference film on cloud lavapipe with each effect switched (#1881): sun shadows cost 16% to 44% outside LAND; road pieces sit within run spread (#2015)."
sidebar_label: "Modern-look frame time"
---
# Render Perf: Modern-Look Frame Time per Effect on Lavapipe

* **Scope**: what each modern-look effect costs a headless render's frame loop, per reference film, the baseline `mise run modern-bench -- --baseline` compares a later run against, and what the open-model road pieces cost (§ 4).
* **Sources**: `#1881`, one run of `mise run modern-bench` on 2026-12-08 at `416cadf8`, in a Claude cloud session (4 CPUs reported as Intel Xeon @ 2.30 GHz by `lscpu` in the session, not stored in the figures; the canonical lavapipe, `llvmpipe (LLVM 20.1.2, 256 bits)`); figures in [`modern-look-frame-time.json`](modern-look-frame-time.json); `#2015`, one hand run on 2026-12-08 at `22259a5` on the stand-in island (§ 4).
  * **Evidence tier**: `[Bounded Observation]` throughout; each figure holds for that tree, machine and run, and says nothing about the GPU or another machine.

## 1. How it is measured

`mise run modern-bench` renders a 300-tick span centred in each reference film's capture with `--headless --look modern --software-only`, as stills (`--at-ticks`, 320×200), once per variant: `defaults`, each opt-in effect on (`--clouds`, `--sun-shadows`, `--ambient-occlusion`) and each default effect off (`--no-detail`, `--no-grade`, `--no-bloom`, `--no-antialias`, `--no-cel`, `--no-lamp-lights`).
The figures below predate `--ambient-occlusion`, default cel shading (PR #3266, so they have `--no-vignette` in place of `--no-cel`) and default lamp light (#2489); [lamp light frame time](lamp-light-frame-time.md) measures the last on a laptop's GPUs, not on lavapipe.
It runs one untimed warm-up round, then three timed rounds in rotating order, waiting before each timed run for the machine to be at most 10% busy as `mise run ab` does ([`lavapipe-timing-noise.md`](lavapipe-timing-noise.md)).
A cell is the median `--report-timing` loop time over its span's 300 frames; the loop includes writing each still.
In this run the runner's log (not the figures file) showed other processes using 0% to 2% of the CPUs and no render was retried; in the run before it one render (`BALLOON`, `--no-bloom`) exited on `SIGSEGV` after 85 runs and passed on three reruns, so the bench now reruns a failed render once and lists it under `retries`.

## 2. Ms/frame per film and variant (`#1881`)

`[Bounded Observation]`, 2026-12-08, `416cadf8`, cloud lavapipe, 3 timed runs per cell.

| Film | Span | `defaults` | `clouds` | `sun-shadows` | `no-detail` | `no-grade` | `no-vignette` | `no-bloom` | `no-antialias` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ctry | `524..=823` | 12.6 | 14.5 | 15.9 | 11.3 | 12.3 | 13.0 | 12.0 | 12.3 |
| intro | `1766..=2065` | 11.6 | 12.7 | 13.5 | 9.7 | 11.5 | 10.7 | 9.7 | 11.1 |
| land | `423..=722` | 19.9 | 23.6 | 21.7 | 21.2 | 20.7 | 22.1 | 17.6 | 22.0 |
| balloon | `452..=751` | 35.1 | 37.8 | 43.8 | 34.4 | 34.1 | 34.7 | 35.3 | 34.9 |
| traintnl | `472..=771` | 48.6 | 50.2 | 56.2 | 46.2 | 49.4 | 48.9 | 44.8 | 49.9 |
| bomb | `1721..=2020` | 30.5 | 30.3 | 37.3 | 29.5 | 30.2 | 30.0 | 29.3 | 32.2 |
| location | `3988..=4287` | 85.0 | 90.3 | 122.4 | 85.2 | 85.1 | 87.2 | 83.2 | 87.2 |

The three runs of one cell spread (slowest over fastest) from `0.6%` to `34.4%`; `land`'s cells spread `15.5%` to `34.4%`, every other film's at most `23%`.
Outside `land`, `--sun-shadows` added `16%` (`intro`, `traintnl`) to `44%` (`location`): `26%` on `ctry`, `25%` on `balloon` and `22%` on `bomb`, each more than its two cells' run spread.
`--clouds` added `-1%` (`bomb`) to `15%` (`ctry`), and switching a default effect off moved a film `-16%` to `+6%` (`bomb`'s `--no-antialias`).
Ten of these cells moved more than both their own and `defaults`' run spreads: `--clouds` on `ctry` (`+15%`), `intro` (`+9%`), `location` (`+6%`) and `traintnl` (`+3.3%`, past its `defaults` spread of `3.3%` by `0.02` points); `--no-detail` on `intro` (`-16%`), `ctry` (`-11%`) and `traintnl` (`-5%`); `--no-bloom` on `intro` (`-16%`) and `traintnl` (`-8%`); and `intro`'s `--no-vignette` (`-8%`); the other 26 moved less than one of those spreads.
`land`'s deltas (`--sun-shadows` `+9%`, `--clouds` `+19%`, default effects off `-11%` to `+11%`) all lie within its `15.5%` to `34.4%` run spreads.

## 3. Using it as a baseline

`mise run modern-bench -- --out DIR --baseline research/render-perf/modern-look-frame-time.json` exits 1 when a cell's ms/frame rose more than `--margin` (default `20%`, about twice the `9.6%` quiet-machine spread in [`lavapipe-timing-noise.md`](lavapipe-timing-noise.md) § 1) over this run's; `--compare FILE --baseline FILE` checks two figures files without rendering.
The stored figures predate default cel shading, so none of their cells is a like-for-like baseline for a current tree.
Compare only runs on the same machine class: the figures are of one cloud VM, and 6 of `land`'s 8 cells spread more than the margin here, so a `land` flag needs a rerun before it counts.

## 4. Open-model road pieces (`#2015`)

`[Bounded Observation]`, 2026-12-08, `22259a5`, the same cloud machine class (4 CPUs, cloud lavapipe), with llvmpipe (LLVM 20.1.2, 256 bits), by hand rather than through `mise run modern-bench`, which renders the films with their own shapes.

LOCATION's `3988..=4287` span as `--at-ticks` stills at 320×200, `--look modern --software-only --headless --report-timing`, on the stand-in island (`--open-models=DIR --game builds/patch3`).
One variant used the committed `data/open`, and the other used a copy of it with the `[roads]` table removed from `prop_assets.toml`, which drops the Kenney road pieces (65,460 of the world's 1,801,029 vertices, `3.6%`).
After one untimed warm-up round, three timed rounds ran with the two variants alternating.
Each figure is that run's `--report-timing` loop time divided by its 300 frames, including writing each still.

| Variant | Runs (ms/frame) | Median | Spread |
|---|---|---:|---:|
| with road pieces | 385.7, 404.8, 364.0 | 385.7 | `11.2%` |
| without | 398.0, 367.2, 369.5 | 369.5 | `8.4%` |

The two medians differ by `4.4%`, less than either variant's own run spread, so this run cannot tell the pieces' cost from noise.
Whether that warrants merging each run of straights into one stretched piece (the option `#2015` held) is the owner's call.
Unlike § 1, these runs did not wait for the machine to be at most 10% busy; the load average when they were written up was 0.93, 1.45 and 2.89.

On the kit island (`--force-open-models --player PLAYONE.EXE`), the `[roads]` table changes nothing: the world and a still at tick 4100 came out identical with and without it (24,310,147 vertices both times), so that path draws none of the pieces.

Where a frame's CPU time goes, part by part, is in [`modern-cpu-frame.md`](modern-cpu-frame.md) (#3739).

## Ruled out

1. The kit island as a place to time the road pieces: it draws none of them (§ 4).

## Open questions

1. Why `land`'s three runs of one cell spread up to `34.4%` when the other films' spread at most `23%` on the same machine and load (`#1881`).
2. Why the kit island (`--force-open-models`) draws none of the `[roads]` pieces (`#2015`).
