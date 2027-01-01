# Kache 2.6.1 on the Dev Drive

## 2026-12-31: First builds in fresh Windows worktrees

**Question**: How do the repository's target seed, kache 2.6.1, and both together compare for local build time and disk use?

**Method**: Benchmark worktrees were pinned to `b3f34ad98` on the Windows `E:` ReFS Dev Drive, using Rust 1.100.1 and the same populated Cargo home as the gate.
The standalone x64 Windows kache archive matched SHA-256 `3bba1fa01998af2652bfef6fec93772ef44959511eef723d516c3ea30ffa45c1` from the [v2.6.1 release](https://github.com/kunobi-ninja/kache/releases/tag/v2.6.1).
The wrapper ran with an isolated local-only store and its daemon on `E:`, with a 5 GiB store budget and low-space eviction disabled for the measurement.
Kache's doctor confirmed ReFS file identities, clone support between the target and store, and a reachable daemon.

```powershell
cargo +1.100.1 test --locked --offline --workspace --exclude stunt-cli --exclude stunt-score --all-features --no-run
```

The first full-workspace attempts failed in the MSVC librarian while building `zstd-sys`, including with a workspace-local temp directory.
Each measured arm used the command above, which compiles test binaries without running them.
The seed-only arm used the repo's `target_seed.seed()` with a specified plain donor.
The wrapper-only arm started with an empty target and a warmed store, with kache's own seeding available.
The combined arm used `target_seed.seed()` with the kache-built donor and kept the wrapper active.
The two wrapped arms shared one cache and ran in the order wrapper-only, then combined.
First-build time includes the explicit clone where applicable.
The warm build immediately repeated the command, and the edit build appended a comment to `crates/stunt-gltf/src/lib.rs` before rebuilding.
The ordinary build used the default incremental settings for the dev/test profile.

The disk scan read each file's ReFS retrieval pointers and counted the union of allocated data clusters across the relevant target directories, cache and daemon runtime.
This counts each cloned block or hardlinked file extent once, excludes filesystem metadata and resident file data, and avoids unrelated writes affecting volume free-space deltas.
The scan ran after each arm's first build and before its warm and edit builds.

**Result**: One observation per arm, from [runs.csv](runs.csv).

| Setup | First build (s) | Warm repeat (s) | One edit (s) | Recipient-only data (GiB) | Donor + recipient + cache (GiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Repository seed | 67.410 | 0.314 | 2.434 | 1.107 | 4.107 |
| Kache | 17.314 | 0.369 | 3.825 | 0.788 | 3.265 |
| Repository seed + kache | 18.420 | 0.513 | 3.988 | 0.556 | 3.035 |

The explicit seed took 5.371 s with the plain donor and 5.433 s with the kache-built donor.
Priming the plain donor took 106.084 s, and filling the empty kache store took 113.103 s, both with a warm dependency download cache.
Kache alone reported 21 hits for 24 cacheable calls, 26 seeded units, and 277.5 MiB restored with 14.5 KiB copied.
The combined arm reported two cacheable calls, both hits, and 11 seeded units.
The first-build disk totals count the store and runtime together with the donor, so extents shared with the store contribute once.
The kache daemon also started and stopped in a separate probe from the normal workspace sandbox using a private runtime directory.

**Verdict**: Kache merits a trial for first builds on ReFS.
The wrapper-only arm had the shortest first build in this sample.
The combined arm used the fewest blocks, and the seed-only arm had the fastest edit.
The benchmark covers test compilation and one edit, with the full local gate and concurrent worktrees still to measure before adopting a new default.

**Lives in**: The local policy remains in [ADR 0017](../../../docs/adr/0017-the-gate-keeps-no-compiler-cache.md) and the worktree seed is described in [ADR 0030](../../../docs/adr/0030-new-worktrees-seed-target-by-block-clone.md).

## 2026-12-31: Rebuild after a dependency version change

**Method**: Restore the source edit, rebuild at the original lockfile, run `cargo update --offline -p zip --precise 9.10.0`, and time the same test build.
The update changed one dependency, from zip 9.10.1 to 9.10.0.
The wrapper-only arm ran before the combined arm and warmed the shared store for the older version.
Each lockfile was restored afterward.

**Result**: The rebuild took 18.005 s with the repo seed, 20.150 s with the wrapper, and 3.334 s with both and the newly warmed shared store.
Across the source restoration and lockfile experiment together, allocated data in the individual recipient targets grew by 0.359 GiB, 0.255 GiB and 0.188 GiB respectively.
Those per-target figures count shared extents within each target once and do not measure additional physical disk across targets.
Under this wrapper-only setup, `kache clean --units --dry-run` found no intact tracked target and suggested recording a Cargo command with `KACHE_TARGET_LIVENESS=1`.

**Verdict**: A dependency change can have a substantially different cost after another worktree has warmed that version.
This comparison provides no measurement of automatic pruning.

## 2026-12-31: File types in the combined arm's added disk space

**Method**: Repeat the kache donor, the wrapper-only first build and warm/edit runs, and the combined first build at `b3f34ad98` with the same commands and package exclusions.
Identify test `.exe` files from Cargo's executable list and match their `.pdb` files by stem.
Group libraries with their metadata and identify incremental state by the `incremental` and `incremental.*` directory components.
For each category, count the union of the recipient's ReFS file-data extents outside the donor, store and daemon runtime's extents.
Check the category sum against the difference between the combined union and the donor, store and runtime union.

**Result**: The [repeat scan](artifact-blocks.csv) attributed 591.34 MiB, compared with 568.86 MiB in the original scan.

| File type | Added MiB |
| --- | ---: |
| Incremental state | 418.62 |
| Test executables | 105.45 |
| Test debug symbols | 65.63 |
| Libraries and library metadata | 1.22 |
| Other build data, executables and symbols | 0.42 |

The test rows cover 26 executables and 26 matching PDBs.
No added data blocks appeared in multiple categories.
The original worktrees and store had already been deleted, so the file-type totals describe the repeat.

**Verdict**: Incremental state contributed about 71% of the new worktree's unique build data in the repeat, and test executables and symbols contributed about 29%.

## 2026-12-31: Builds with incremental compilation disabled

**Question**: How do first builds, warm repeats, edit rebuilds and ReFS disk use change for each setup with `CARGO_INCREMENTAL=0`?

**Method**: Repeat the three-arm test-compilation benchmark at `b3f34ad98` with Rust 1.100.1 and the same local-only kache 2.6.1 configuration.
Set `CARGO_INCREMENTAL=0` for both fresh donors and every build in every arm.
Use the same workspace command, package exclusions, seeded paths and one-file edit as the incremental-enabled run.
Scan ReFS file-data extents after the first build of each recipient, before repeating the command and applying the edit.
Compare one observation per setup with the original [incremental-enabled run](runs.csv).

**Result**: Each pair reads incremental enabled → disabled.
The [disabled-incremental measurements](no-incremental-runs.csv) include the raw byte counts.

| Setup | First build (s) | Warm repeat (s) | One edit (s) | Recipient-only data (MiB) | Donor + recipient + cache (GiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Repository seed | 67.410 → 57.667 | 0.314 → 0.348 | 2.434 → 1.893 | 1,133.90 → 201.22 | 4.107 → 1.512 |
| Kache | 17.314 → 56.780 | 0.369 → 0.260 | 3.825 → 2.987 | 807.12 → 314.61 | 3.265 → 1.671 |
| Repository seed + kache | 18.420 → 49.938 | 0.513 → 0.242 | 3.988 → 1.996 | 568.86 → 164.44 | 3.035 → 1.529 |

The plain donor took 150.454 s with incremental compilation disabled, compared with 106.084 s enabled.
The kache donor took 134.706 s with it disabled, compared with 113.103 s enabled.
The target directories for both donors and all three recipients held zero incremental-state files with the setting disabled.
In the kache-only arm, the `stunt_gen` test executable took 54.0 s to compile with it disabled.
Kache had recorded 12.2 s for that compile with seeded incremental state in the enabled run.

For the same zip lockfile change, the seed-only rebuild took 18.005 → 18.296 s, kache alone took 20.150 → 18.997 s, and the combined setup took 3.334 → 16.358 s.
In each setting, the combined setup ran after the kache-only setup populated the shared store for the older version.

**Verdict**: Disabling incremental compilation halved the combined donor, recipient and cache footprint, and added 31.5 s to that setup's first build.
The seed-only setup used the least total space with incremental disabled in this sample.

## 2026-12-31: Disabling kache's incremental imports

**Question**: Does `seed_incremental = false` retain the first-build savings while keeping local incremental compilation enabled?

**Method**: Repeat the kache-only and combined arms at `b3f34ad98` with Rust 1.100.1, the same workspace test-compile command, package exclusions, fresh worktrees, one-file edit and ReFS block scan as the original run.
Keep `CARGO_INCREMENTAL=1`, set `seed_incremental = false` in the isolated kache configuration, and compare each arm with [runs.csv](runs.csv).
Fill a fresh local-only store with the same setting; only the kache-only and combined arms were measured, because the setting does not affect the seed-only arm.
The combined arm seeded from the kache-built donor before its first build.

**Result**: Each pair reads incremental imports enabled to disabled.
The [settings measurements](kache-settings-runs.csv) include the raw byte counts.

| Setup | First build (s) | Warm repeat (s) | One edit (s) | Recipient-only data (MiB) | Donor + recipient + cache (GiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Kache | 17.314 to 55.516 | 0.369 to 0.289 | 3.825 to 3.519 | 807.12 to 1,149.43 | 3.265 to 3.591 |
| Repository seed + kache | 18.420 to 64.128 | 0.513 to 0.269 | 3.988 to 3.032 | 568.86 to 948.86 | 3.035 to 3.395 |

The kache donor took 89.954 s to fill with incremental imports disabled, compared with 113.103 s in the original run.
The combined arm spent 4.564 s seeding and 59.564 s building.

**Verdict**: Disabling kache's incremental imports removed the first-build advantage while keeping incremental compilation enabled.
The kache-only first build rose 38.2 s, the combined setup rose 45.7 s, and the combined recipient added 380.0 MiB more unique data.
In this sample warm repeats were similar and the one-file edit was slightly faster for the combined setup, but the setting is not a candidate for the local default while incremental compilation is on.

**Lives in**: The local policy remains in [ADR 0017](../../../docs/adr/0017-the-gate-keeps-no-compiler-cache.md) and the worktree seed is described in [ADR 0030](../../../docs/adr/0030-new-worktrees-seed-target-by-block-clone.md).

## 2026-12-31: Caching test executables with incremental compilation disabled

**Question**: With `CARGO_INCREMENTAL=0`, does enabling kache's executable cache recover the first-build time lost when incremental compilation is disabled and reduce the space added by a fresh worktree?

**Method**: Repeat the kache-only and combined arms at `b3f34ad98` with Rust 1.100.1, the same workspace test-compile command, package exclusions, fresh worktrees, one-file edit and ReFS block scan as the non-incremental run.
Set `CARGO_INCREMENTAL=0`, `KACHE_CACHE_EXECUTABLES=1` and `cache_executables = true`, and compare each arm with [no-incremental-runs.csv](no-incremental-runs.csv).
Fill a fresh local-only store with executable caching enabled; the combined arm seeded from that kache-built donor before its first build.

**Result**: Each pair reads executable caching disabled to enabled, both with `CARGO_INCREMENTAL=0`.
The [settings measurements](kache-settings-runs.csv) include the raw byte counts.

| Setup | First build (s) | Warm repeat (s) | One edit (s) | Recipient-only data (MiB) | Donor + recipient + cache (GiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Kache | 56.780 to 34.185 | 0.260 to 0.592 | 2.987 to 7.507 | 314.61 to 3.02 | 1.671 to 1.407 |
| Repository seed + kache | 49.938 to 14.081 | 0.242 to 0.508 | 1.996 to 2.755 | 164.44 to 1.66 | 1.529 to 1.416 |

The kache donor took 148.987 s to fill with executable caching enabled, compared with 134.706 s in the non-incremental run.
The combined arm spent 2.498 s seeding and 11.583 s building.
The seed-only arm is unaffected by this setting; its non-incremental figures were 57.667 s, an edit of 1.893 s, 201.22 MiB recipient-only data and 1.512 GiB total.

**Verdict**: With incremental compilation disabled, executable caching cut the kache-only first build by 22.6 s and the combined setup by 35.9 s.
It reduced the new worktree's added blocks from 314.61 MiB to 3.02 MiB for kache alone and from 164.44 MiB to 1.66 MiB for the combined setup.
It lengthened the donor fill by 14.3 s and increased the warm repeat and one-file edit times in both arms.
The combined setup with executable caching was faster on the first build and one-file edit, and used less disk, than the incremental-enabled combined arm in the earlier run; this is one observation per setup, and repeated edits, lockfile changes, the full gate and concurrent worktrees remain unmeasured.

## 2027-01-01: Gate, edit-loop, concurrency and worktree-integrity validation

**Question**: Does the candidate setup (`CARGO_INCREMENTAL=0`, executable caching enabled, repo seed plus kache) hold up in the real local gate, repeated edits, concurrent worktrees, cleanup and an agent-accessible worktree?

**Method**: Probe at `b3f34ad98` with Rust 1.100.1, a local-only kache 2.6.1 store on `E:`, `KACHE_CACHE_EXECUTABLES=1` and `cache_executables = true`.
The first fresh worktree under `E:\git\stunt-reel\.agents\worktrees` inherited `Mandatory Label\Low` from its parent; its `.venv` and build outputs were Low as well.
Its gate failed with `lib.exe` `LNK1104` writing a temp file outside the Low tree and 21 `test-py` failures, so that path was discarded after recording the failure.
The clean run used fresh worktrees under the current workspace's `.agents\worktrees`, whose parent has no Low label, with `TEMP` on the same normal-integrity volume.
The donor ran `mise run check -- --full` with an empty `target/debug` so auto-seeding stayed off.
Recipient A was seeded from the donor with `target_seed.seed()` and then ran the gate with `STUNT_GPU_PART=0/1` to skip the GPU runtime hang observed on the donor.
Recipient B and C were seeded from the donor and ran `mise run test-rust -- --no-run` at the same time against the shared store.
Recipient A's warm compile and two successive comment edits to `crates/stunt-gltf/src/lib.rs` timed the same test-compile command.
`kache clean --units --dry-run` checked cleanup on recipient B.

**Result**: The donor gate compiled every Rust lane and passed 10 of 12 steps; `test-rust` aborted its GPU shard after 107 s and `test-py` failed one `tasklist` timeout test.
Recipient A's gate passed 11 of 12 steps, including every Rust lane, in 364.6 s; its one `test-py` failure was `test_main_fails_when_the_gpu_binary_lists_no_tests`, because the `STUNT_GPU_PART=0/1` override leaked into the test.
Rust lanes fell from 100 s to 34 s for lint-rust, 79 s to 36 s for check-rust-matrix, 90 s to 32 s for check-wasm and 32 s to 20 s for doc.
The recipient's warm test-compile took 1.79 s, and the two edits took 13.31 s and 13.65 s.
Concurrent B and C test-compiles both passed in 18.0 s and 20.2 s.
Seeding took 6.37 s, 7.29 s and 6.94 s for A, B and C.
The donor target, store and runtime shared 2.66 GB of ReFS blocks; seeding A added 12.7 MB, A's first gate brought the union to 2.93 GB, and the concurrent B and C targets with the grown store totalled 3.19 GB.
The store alone grew from 2.45 GB after the donor gate to 2.63 GB after A's gate.
`kache clean --units --dry-run` reported no intact tracked target and said to capture one with `KACHE_TARGET_LIVENESS=1`.
The [validation measurements](gate-validation.csv) record the timings and byte counts.

**Verdict**: The candidate passed the Rust lanes in recipient A and completed both concurrent test compiles.
It is still not ready to become the local default: the run did not produce a clean full-gate PASS on this host, no DSH `workspace-write` sandbox build was run from this Orca session, worktrees under the Low-labelled `.agents` parent fail and need owner ACL repair or a different parent, and target cleanup needs `KACHE_TARGET_LIVENESS=1` verification.
The existing seed-only default remains unchanged.
