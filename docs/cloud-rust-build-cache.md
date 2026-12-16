# Cloud Rust build cache

A Claude cloud session builds Rust from a warm cache ([#814](https://github.com/neilsh/stunt-reel/issues/814)); the gate and local worktrees keep none ([ADR 0017](adr/0017-the-gate-keeps-no-compiler-cache.md), [ADR 0030](adr/0030-new-worktrees-seed-target-by-block-clone.md)).
The cloud setup installs kache 2.5.1 into `/opt/kache/bin` from the musl release tarball whose sha256 it pins in the script: kache changes its cache keys between versions, so the pin never tracks `latest`; ADR 0017 requires a version bump to be re-measured against the same bar, and the 2.5.1 re-measurement is pending.
The `kache` and `kache-engine` binaries stay together, because the first starts its daemon from the second.
A stamp beside the binaries records the pinned version, the tarball's sha256 and each installed binary's sha256, which a verified install writes; a rerun whose stamp and binaries match skips the download.
A reinstall for a different pinned version attempts to stop any running daemon, replaces the binaries, clears the store and then writes the stamp, because entries from another version cannot hit and the removed store's `.warmed` marker lets the warm below run again.
The setup does not read `kache --version` to decide, because that output's format is unverified.
The setup and the sessions run as root, and the store is root-owned, mode 0755; whether a session ever runs a command as another user is untested.
It writes `/etc/kache/config.toml` naming the store `/opt/kache/store`, and `KACHE_CONFIG` names that file, so a build started from any directory resolves the same store.
It then warms the store with `timeout 200 cargo build --locked`, appending the build's output and exit status to `/opt/kache/warm.log`, and stops the daemon.
A `.warmed` marker in the store records a warm that finished, by success or by the timeout; the step skips when the marker is there, so a warm that failed retries on the SessionStart hook's rerun.
The step does not test `CLAUDE_CODE_REMOTE`.
In a project thread's container on 2026-12-01 the setup ran at that container's start, not before it: the install stamp, `/etc/kache` and the store were written about three minutes after boot, and `warm.log` held one warm, a 54 s build that exited 0 with `CLAUDE_CODE_REMOTE=true`.
Whether every session starts that way, or that one had no snapshot to start from, is not known from one container.

The setup also writes `/etc/profile.d/stunt-reel-kache.sh`, which exports `RUSTC_WRAPPER=/opt/kache/bin/kache`, `CARGO_INCREMENTAL=0`, `KACHE_CACHE_DIR=/opt/kache/store` and `KACHE_CONFIG=/etc/kache/config.toml` when the wrapper is installed, so a setup that failed leaves cargo to build uncached rather than failing every compile.
The session's shell takes its environment from `/etc/profile.d` once, at the session's start: the 2026-12-01 thread had `UV_NATIVE_TLS` from the harness's `ccr-agent-proxy-ca.sh` with no hook run, and a file written there later reached `bash -lc` but not the session's own commands.
So the file is meant to reach a project thread, where the SessionStart hook does not run ([`cloud-sessions.md`](cloud-sessions.md#the-sessionstart-hook)), but that the setup finishes before the harness reads `/etc/profile.d` is unverified; where `RUSTC_WRAPPER` is unset, run `CLAUDE_CODE_REMOTE=true mise run cloud-session-start` from the checkout.
Where the hook does run, it appends the same exports to `$CLAUDE_ENV_FILE`.
`CARGO_INCREMENTAL=0` turns off incremental compilation for the whole session, so an edit-and-rebuild loop is slower than one with incremental compilation on.
To bypass the cache for one command, run `RUSTC_WRAPPER= cargo build ...`; for the rest of the session, append `unset RUSTC_WRAPPER CARGO_INCREMENTAL` to `$CLAUDE_ENV_FILE` where the hook ran, or `export RUSTC_WRAPPER=` and `unset CARGO_INCREMENTAL` in each command elsewhere.

With kache 2.2.0 on ripgrep and bat, kache's hits survived a different checkout path and `CARGO_HOME` (98% and 98.6% of units); the C-heavy build scripts still missed across paths, about 28 s of bat's build ([#814](https://github.com/neilsh/stunt-reel/issues/814)).
On 2026-12-01, with kache 2.2.0, in the 4-vCPU container above, with the store its setup warmed at `d29895c`, `cargo build --locked` of this workspace into an empty target directory measured as below; wrapper calls and their results come from kache's `events.jsonl`, and the first three timings have no kept log.

| case | wall time | wrapper calls |
| --- | --- | --- |
| no wrapper, `d29895c` | 50.5 s | none (the warm's own log has 181 `Compiling` lines) |
| kache, `d29895c` | 6.9 s, then 1.7 s | 6: 4 hits and 2 compiled; then 6, all hits |
| kache, `82a3dcd` (60 commits and a day behind; 74 files under `crates/` differ), other worktree | 9.5 s | 6, all missed: the workspace crates |
| kache, `24dfb6c` (150 commits and three days behind; 105 files differ), other worktree | 9.7 s | 6, all missed: the workspace crates |
| kache, `d29895c`, other worktree, the gate's `CARGO_HOME` (`.cache/cargo`, empty) | 12 s, registry download included | 248: 247 hits, 1 compiled |
| kache, `82a3dcd` and `24dfb6c`, each with a new empty `CARGO_HOME` | 22.2 s and 21.4 s, registry download included | 248 each, all hits |

In the first three kache rows Cargo called the wrapper only for a few units and found the rest fresh in the new target directory: kache seeded it from the warmed checkout's `target/` ([ADR 0030](adr/0030-new-worktrees-seed-target-by-block-clone.md) describes that seeding), so those units were neither compiled nor looked up in the store.
A new `CARGO_HOME` changes every dependency's fingerprint, so the seed no longer applies and every unit goes through the store, which the last two rows measure.
Their 248 hits include 7 units earlier runs had stored: the 6 workspace units of the seeded runs at those commits, and one `zstd-safe` build-script run that missed under the gate's `CARGO_HOME`; with only the `d29895c` warm in the store those 7 would miss, so a tree one or three days behind would hit 241 of 248 (97.2%).
Under a second `CARGO_HOME` at the warmed commit 247 of 248 hit (99.6%).
Both are above the 90% bar #814 set, which [ADR 0017](adr/0017-the-gate-keeps-no-compiler-cache.md) records, with how these runs differ from the bar as written.
The older commits stand in for "after `main` moves": the store was warmed at the newer commit and read at the older, which changes the same workspace crates; no `Cargo.lock` changed across either gap, so a dependency bump is unmeasured.
The warm covers the `cargo build` units, not the `clippy`, `check` and test lanes, whose first run in a session fills the store.

Phase 2, an R2 store shared with Jules, is [#878](https://github.com/neilsh/stunt-reel/issues/878).


The cloud setup and the SessionStart hook that install and export it are in [`cloud-sessions.md`](cloud-sessions.md).
