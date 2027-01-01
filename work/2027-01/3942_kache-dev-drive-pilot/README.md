---
title: "chore(tooling): validate Kache 2.6.1 for Windows Dev Drive worktrees"
started: 2027-01-01
issue: 3942
outcome: ""
---

# Validate Kache 2.6.1 on the Windows Dev Drive

The Orca pilot is pending validation.
The two retained recipient pairs added 59.0 to 61.0 MiB for the candidate versus 1.67 to 1.73 GiB for repo seeding after attempted full gates.
Every recipient gate stopped at the same GPU watchdog abort and neither candidate gate recorded a new hit.
The separate restored-source probe recorded three hits.

See the [plan](plan.md), [paired-gate journal](journal.md) and [measurements](pilot-runs.csv).

## Next validation

- Repeat the matched tests with ample free space above the observed 10 GiB recovery floor. Include repo seeding with `CARGO_INCREMENTAL=0` and Kache disabled to measure the contribution of the cache.
- Use the same target lanes when measuring whole-stack footprint. Capture donor fill, store growth, warm builds and repeated edits for each arm.
- Require a clean paired full gate and a cross-worktree cache hit before offering the pilot. Compare warm and edit overhead against the [local cache adoption criteria](../../../docs/adr/0017-the-gate-keeps-no-compiler-cache.md).
- Record the GPU watchdog failure separately if it recurs. Capture the shard configuration and try `mise run test-rust` in isolation.

## Experimental setup

Use a fresh worktree with private Cargo targets on a normal-integrity ReFS parent.
Check the parent and checkout with `icacls`. A prior worktree inherited a Low label and its build failed to write outside the tree. The [Windows ACL guide](../../../docs/windows-acl.md) describes owner repair.

Use the [Kache 2.6.1 x86_64 Windows archive](https://github.com/kunobi-ninja/kache/releases/tag/v2.6.1) with SHA-256 `3bba1fa01998af2652bfef6fec93772ef44959511eef723d516c3ea30ffa45c1`.
Keep the executable in a stable location and put the store and daemon runtime on the same ReFS volume as the targets.
Write this configuration to the file named by `KACHE_CONFIG`.

```toml
[cache]
local_only = true
local_max_size = "5GiB"
cache_executables = true
auto_clean_orphaned_targets = false
target_liveness = true
```

Set the same environment in the donor and each candidate recipient shell.

```powershell
$env:RUSTC_WRAPPER = "<kache-bin>\kache.exe"
$env:KACHE_CACHE_DIR = "<volume>\kache-pilot\store"
$env:KACHE_RUNTIME_DIR = "<volume>\kache-pilot\runtime"
$env:KACHE_CONFIG = "<volume>\kache-pilot\config.toml"
$env:KACHE_CACHE_EXECUTABLES = "1"
$env:KACHE_TARGET_LIVENESS = "1"
$env:CARGO_INCREMENTAL = "0"
Remove-Item Env:STUNT_GPU_PART -ErrorAction SilentlyContinue
```

Build the donor unseeded by creating an empty `target/debug` before the first gate.
Before the recipient's first gate or automatic seed, call `target_seed.seed()` using the repo's Python 3.15, with only the intended donor in `checkouts` and the same `rustc -vV` and absolute Cargo home used to build it.
Confirm the returned status is `seeded` and its detail names the intended donor.
The ordinary ensure step searches registered worktrees without filtering by incremental mode.
Keep pilot donors and recipients in a separate clone's worktree registry so ordinary worktrees cannot discover their targets.

To revert, stop the daemon using the configured executable and runtime, then start a clean shell and use a fresh worktree seeded from the ordinary build configuration.
Verify ordinary seeding selects the expected donor during the experiment.

## DSH and cleanup follow-up

The local probe passed outside DSH. DSH headless stopped at provider authentication before exercising the sandbox.
Recreate a disposable probe with its store, runtime, temp and Cargo targets inside the worktree. Start the daemon, compile a small Rust project, repeat into a fresh target and check the hit counter.
Repeat under authenticated DSH `workspace-write`. Test shared paths with concurrent worktrees only after the local probe passes and the harness can grant the required writable roots.
Run the full gate under the intended DSH configuration before offering the pilot there.

Keep automatic target cleanup off. Validate receipts for the default target and each nested gate target before testing the dry run against known live and stale outputs during an active build.
