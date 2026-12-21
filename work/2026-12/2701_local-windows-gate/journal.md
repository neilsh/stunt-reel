# Journal: local-windows gate verification

## 2026-12-20: a fresh Orca worktree reaches a passing full gate after the owner repair

- **Question**: after the owner repair and #2831, does a fresh `local-windows` Orca worktree reach a trustworthy local gate result with no manual bootstrap, and do the 8 `test_worktree_reap.py` tests pass there (#2832)?
- **Method**: on `c4cd2ef3b` (`main`), in the Orca workspace `E:\orca\workspaces\stunt-reel\verify-a-fresh-local-windows-worktree-reaches-a`, which Orca made with its `.venv` and `target/` already built (`init` therefore found nothing to build: this run does not exercise `init`'s own `uv sync` from an empty `.venv`).
  Read-only `icacls` on the primary checkout, its `.venv`, `.cache` and `.cache/uv`; `mise run doctor`, `init`, `queue` and `doctor` again in the worktree; then, with no other gate or GPU work running, `STUNT_GPU_SHARDS=1 mise run check -- --full` in a background shell with a two-hour limit, and `mise run test-py -- tests/test_worktree_reap.py`.
  Free disk on E: was 9.1 GB before the gate and 5.5 GB after.
- **Result**:
  - Preflight: no checked path carries a Low label (the checkout root and `.venv`, `.cache` and `.cache/uv` carry `Mandatory Label\Medium Mandatory Level:(OI)(CI)(NW)`; `.cache/cargo/bin` is absent).
    `mise run doctor` run from the primary checkout exits 2 with `Project virtual environment directory E:\git\stunt-reel\.venv cannot be used because it is not a valid Python environment (no Python executable was found)`: its `.venv` holds only `Scripts/` (no `python.exe`).
    This is not a label failure and no agent repaired it.
  - Worktree: `doctor` exit 0 (`ok checkout`, `ok cargo: E:\packages\cargo\bin\cargo.EXE`; `missing blender` and `missing vulkan-icd` are reported and do not fail it), `init` exit 0 (0.6 s; it warns that `core.hooksPath` names the primary checkout's `.githooks` and that a scoop `uv` 0.13.9 precedes mise's pinned 0.13.1), `queue` exit 0 (71 s; it warns of 9.1 GB free, under its 10 GB bar), `doctor` exit 0.
  - Full gate ([`full-gate.txt`](full-gate.txt), the gate's summary lines): scope `full (--full)`, PASS 11/11 steps in 370 s, exit 0.
    Elapsed seconds: `fmt-check-py` 1, `lint-py` 1, `check-layers` 2, `fmt-check-rust` 8, `lint-rust` 36, `check-rust-matrix` 45, `typecheck` 56, `doc` 31, `check-wasm` 68, `test-py` 265, `test-rust` 370.
    It noted `7 adapter-test skip(s): no usable adapter here`, so those GPU tests did not run on this host (no lavapipe ICD).
    A process listing for `cargo`, `rustc`, `stunt` and `pytest` right after the gate showed none; that listing, the `icacls` output and the `init` and `queue` timings above were observed in the session and not logged.
  - `tests/test_worktree_reap.py`: `144 passed in 100.44s`, exit 0, in this `orca/workspaces` checkout, so the 8 that failed before #2831 pass here ([`reap-tests.txt`](reap-tests.txt), a re-run after the gate's own `test-py` step, whose pytest output the gate did not keep).
  - No `modern::*` or `modern_particles` hang, no `.cargo-build-lock` denial, no `.ruff_cache` failure, no step near the 1800 s limit; no failing step, so nothing to file.
- **Verdict**: control, on one host and one run, decided by the gate's `PASS 11/11` and the reap file's `144 passed`: with no Low label on the checked paths and `.venv` and `target/` pre-built by Orca, a fresh worktree needed no manual step and the full gate passed, and the 8 reap tests pass in an `orca/workspaces` checkout.
  Not shown: that `mise run init` builds a `.venv` from empty (Orca had built it), that the GPU tests pass (7 skipped), or that the intermittent `modern::*` hang is gone (one run).
  Open: the primary checkout's `.venv` is unusable, so the plan's preflight `mise run doctor` from the primary fails; it needs the owner's `mise run init` there (a rebuild, not an ACL change).
- **Lives in**: this entry; the repair steps stay in [`Windows ACL and integrity labels`](../../../docs/windows-acl.md#owner-repair).
