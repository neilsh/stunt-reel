# Journal: #1790 relit decode cache

## 2026-12-05: instruction counts, cache hits and prepare's share

Cloud session, 4 vCPUs, Ubuntu lavapipe, `--software-only`, Patch #3 films with their captures' `.ALL`.
Base is `origin/main` at `484c617` (`build/old`); new is this branch (`build/new`), both `cargo build --release -p stunt-cli`.

`mise run icount-suite -- --out <dir> --baseline build/old --new build/new`, 3 repeats each, the spans at once:

| Span | Outside the allocator | Baseline range | Verdict | Stores | CSV |
|---|---|---|---|---|---|
| `LOCATION 3680..=3709` | `-200,427,358` (`-0.5028%`) | `0.0193%` | moved down | same | [`location-3680.csv`](location-3680.csv) |
| `INTRO 2500..=2529` | `-255,489,014` (`-0.7953%`) | `0.0036%` | moved down | same | [`intro-2500.csv`](intro-2500.csv) |
| `INTRO 1350..=1379` | `-248,912,518` (`-0.8577%`) | `0.0194%` | moved down | same | [`intro-1350.csv`](intro-1350.csv) |

On `INTRO 1350..=1379`, repeat 0's top differences ([summary](intro-1350-summary.md)): SipHash's `DefaultHasher::write` `499.1 M` to `307.3 M` and the weld key's `hash_one` `58.6 M` to 0, against `+28.9 M` of Fx-keyed `insert` and `reserve_rehash`; so most of the cut is the hasher.
The remaining `307 M` of SipHash comes from other maps, not traced.

A temporary `eprintln!` in the cache lookup (not committed), `INTRO 1350..=1649`: 583 relights reached the cache, 84 hit (14%), so most relights are a pose not seen before and the cache is a small extra.

`valgrind --tool=callgrind` of the new build on `INTRO 1350..=1379`: `SceneRenderer::prepare` is `490 M` of `30.58 G` inclusive (1.6%); `ScnWalk::walk_scn`, `FilmScene::load_with_timeline` and `build_world_placed` (start-up) are 22%, 5.5% and 5.1%.
The profile's 15% `prepare` share was over 300 ticks under `perf`, where start-up weighs less, so a 30-tick suite span cannot show a 5-8% cut from `prepare` alone.
