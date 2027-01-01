# Kache Dev Drive pilot validation

## 2027-01-01: Paired full-gate pilot validation

**Question**: Does repo seeding with Kache 2.6.1, `CARGO_INCREMENTAL=0` and `KACHE_CACHE_EXECUTABLES=1` reproduce the reduced test-compile savings during full gates, work under DSH `workspace-write`, and support safe cleanup?

**Method**: The two-arm investigation ran at `b3f34ad98` on the `E:` ReFS Dev Drive with Rust 1.100.1.
The worktree parent had no Low integrity label.
The fresh local-only store was budgeted at 5 GiB, with executable caching and target liveness enabled and automatic target cleanup disabled.
The candidate donor ran the full gate unseeded, using an empty `target/debug` to prevent automatic seeding.
The seed-only control used the existing workspace target as its donor.
The two retained recipient pairs ran in opposite orders and were explicitly seeded from their respective donors.
Each attempted `mise run check -- --full` with `STUNT_GPU_PART` unset.
The disk scan counted unique ReFS clusters against each arm's reference stack.
The control reference included `debug`, `matrix` and `check` in the existing donor; the candidate reference included its donor, store and runtime.
Warm runs and two successive edits to `crates/stunt-gltf/src/lib.rs` were measured in the discarded first pair.
The separate hit check timed a rebuild after a comment edit and another rebuild after restoring the file.
The cleanup probe ran `kache clean --units --dry-run` at baseline, after downgrading zip 9.10.1 to 9.10.0 and rebuilding, and around an edit build.
A disposable worktree-local probe exercised daemon startup, compilation and a fresh-target rebuild outside DSH.

**Result**: See the [measurements](pilot-runs.csv).
The candidate donor gate passed all 12 steps in 1274.8 s.
All four recipient gates passed 11 of 12 steps and hit the same GPU watchdog abort in `bloom::a_cloud_over_the_sun_takes_its_glow` during `test-rust`.
Standalone `mise run test-gpu` passed 474 tests in each arm (955.5 s control and 960.7 s candidate).
The cause of the watchdog abort remains open.
In pairs 2 and 3 respectively, candidate Clippy took 109 s and 81 s versus 57 s and 56 s for control.
WASM took 116 s and 93 s versus 68 s and 67 s for control.
The Rust matrix took 39 s and 46 s versus 40 s and 34 s for control.
The original attempt also had a `fmt-check-py` failure that passed in isolation.

After the gate attempts, control added 1,856,032,768 bytes in pair 2 and 1,793,548,288 bytes in pair 3.
The candidate added 63,979,520 and 61,845,504 bytes against its donor, store and runtime.
In pair 3, seeding added 0 bytes in 11.4 s for control and 4,726,784 bytes in 6.7 s for the candidate.
The store shrank from 2,061,230,080 bytes at the donor scan to 338,112,512 bytes before the last recipient seed as free space dropped below the recovery floor.
The two candidate gates recorded zero new hits.
The repo seed covers `debug`, `check` and `matrix`.
WASM uses its own unseeded target.
In the separate edit and restore probe, the restored-source rebuild added three cache hits (318 to 321) in 2.0 s.

In discarded pair 1, the warm runs took 1.5 s for control and 1.2 s for the candidate.
Successive edits took 4.8 s and 4.4 s for control versus 10.1 s and 10.7 s for the candidate.
Treat those timings as exploratory.
Explicit seeding failed on the system Python and automatic seeding selected the candidate donor for the control recipient.
The retained pairs lack matched warm and edit timings and a measured control donor fill.

The cleanup dry run reported 12 outdated units (125,963,931 bytes) after the zip downgrade and eight units (122,473,472 bytes) around the edit build.
The default target and nested `matrix`, `check` and `wasm` targets all reported `no receipt yet; everything kept` with the tested wrapper invocation.
Live-target protection remains unverified.
DSH headless stopped at provider authentication because `DEEPSEEK_API_KEY` was unavailable in the harness.
Outside DSH, the worktree-local probe recorded one hit across three crates during a fresh-target rebuild, with zero failures.
The temporary probe worktree was removed.

**Verdict**: The two retained pairs reproduced the reduction in added ReFS data after attempted gates, from 1.67–1.73 GiB per control recipient to 59.0–61.0 MiB per candidate recipient under the recorded accounting scopes.
A comparison of total footprint using the same target lanes and separately measured store growth is still due.
Orca pilot eligibility is pending a clean paired full gate, first-build savings with a verified cross-worktree hit and a measured warm and edit comparison.
DSH execution and receipt-based cleanup remain open.

**Lives in**: See the [#3942 handoff](README.md) for follow-up validation and [ADR 0017](../../../docs/adr/0017-the-gate-keeps-no-compiler-cache.md) for local compiler-cache policy.
