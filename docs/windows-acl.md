# Windows ACL and integrity labels

Windows sandboxes have left ACL and mandatory integrity labels on checkouts and the shared cache on this host.
This page collects the observed failures, their diagnosis, and the machine owner's repair.
An agent diagnoses them read-only and never changes ACLs or integrity labels.

## A low-integrity checkout or shared cache

Under Windows Mandatory Integrity Control, a new process gets the minimum of the user's integrity level and its executable file's, and a Low process cannot write an ordinary Medium object ([Mandatory Integrity Control](https://learn.microsoft.com/en-us/windows/win32/secauthz/mandatory-integrity-control)).

### Symptoms

- `mise run lint-rust` fails opening `target/check/debug/.cargo-build-lock` with `Access is denied` (#2677).
  Observed: when mise starts with `CARGO_HOME` naming the shared cache (`<primary>/.cache/cargo`) in its own environment, mise runs `$CARGO_HOME/bin/rustup.exe`.
  `mise.toml` already warns that a rustup shim there would run at the tree's low integrity and fail to reach `RUSTUP_HOME`.
  A Low-labeled shim therefore runs at Low integrity and cannot open the lock or write under `RUSTUP_HOME`.
  The per-task `CARGO_HOME` in `mise.toml` (ADR 0013) does not trigger that path on its own.
  _Source: [2026-12-17: mise runs the shared rustup shim from the shared cache](../work/2026-12/2677_low-integrity-cache/journal.md#2026-12-17-mise-runs-the-shared-rustup-shim-from-the-shared-cache)._
- `uv sync` or `mise run init` fails building the editable project in uv's isolated build environment with `FileNotFoundError: ... No usable temporary directory found`, or with `PermissionError` writing the project or checkout directory.
  uv creates the build environment's `python.exe` under `<primary>/.cache/uv/builds-v0`; a Low-labeled executable runs at Low integrity and cannot write the OS temp directory or checkout.
  A `.venv` script hardlinked out of the shared uv cache, such as `ruff.exe`, can similarly inherit the Low label and fail to write `.ruff_cache` or another Medium directory.
  `UV_NO_BUILD_ISOLATION=1` with `hatchling` and `editables` installed in `.venv` works around the build locally, but `uv sync` then removes those build-only packages.
- A low-labeled `.venv`: every `mise run` Python task failed with a bare `PermissionError` (`WinError 5` on `mkdir`) while PowerShell wrote the same paths.
  The checkout root carried an inheritable `Mandatory Label\Low`, which `.venv` inherited; `icacls .venv` shows it.

### Diagnosis

`icacls <path>` shows `Mandatory Label\Low Mandatory Level` on a labeled file or directory.
`whoami /groups` shows the current process token's mandatory label.
`mise run doctor` reads the shared `bin` shims' labels with `icacls` (`cargo.exe`, then `rustup.exe`) and, on a parsed Low label, reports `missing cargo: <selected cargo> cannot use shared shim <primary>/.cache/cargo/bin/cargo.exe (Mandatory Label\Low Mandatory Level); repair: docs/windows-acl.md` and exits 1 in both plain and `--cloud` modes.
It also probes the primary checkout root, `<primary>/.cache/uv` and this checkout's `.venv`, in that order, and on the first Low label reports `missing checkout: <path> carries Mandatory Label\Low Mandatory Level; repair: docs/windows-acl.md` and exits 1 in both modes.
Absent cargo, an absent shared shim or checkout path, a non-Windows host, or an `icacls` error does not fail either check.
`mise run ensure`, which the Rust-building tasks and some other `mise.toml` tasks depend on, probes the same paths on Windows (the checkout paths, then the shims) and prints `! <path> carries Mandatory Label\Low Mandatory Level; see docs/windows-acl.md (owner repair)` for the first Low one.
The label check changes no label or file, and `ensure` still exits 0 so the warning does not stop the task.
It probes only those paths, not `<primary>/.claude` or `target/`, and a worktree made under a directory with an inheritable Low label inherits it, so check `icacls` on the worktree's parent if a fresh worktree's `uv sync` fails.

### What an agent may do

Run read-only checks such as `mise run doctor` and `icacls <path>`, and point the machine's owner at this section.
An agent never changes ACLs or integrity labels and never renames the shared `cargo/bin` or cache directories itself.

### Owner repair

The machine's owner, from their own terminal with no Rust task or uv command running:

1. Record the ACL for recovery: `icacls <primary> > "$env:USERPROFILE\stunt-reel-acl-before.txt"` (a readable record that keeps the label; `icacls /save` drops it).
2. If the primary checkout root carries the label, remove it with `icacls <primary> /setintegritylevel "(OI)(CI)M"` and check a descendant such as `icacls <primary>\.cache` and `icacls <primary>\.venv`.
   If a shared cache directory still carries the label, recreate that disposable directory ([ADR 0013](adr/0013-worktrees-share-one-writable-tool-cache.md)); otherwise a recreated `bin` inherits Low again.
3. Rename `<primary>/.cache/cargo/bin` aside (for example `bin.low-integrity-<date>`) rather than deleting it, preserving it for recovery; the shared cache is disposable, but rename-aside keeps the evidence.
4. Run `mise run doctor`, then a cargo task such as `mise run lint-rust`, so mise recreates `bin`, and rerun `mise run doctor`.
5. Rebuild a low-labeled `.venv` (delete it, then `mise run init`) while no session is running Python from it; a fresh `mise run init` in a new worktree builds its `.venv` without the `hatchling`/`editables` bootstrap.
6. If the failure recurs, keep the renamed directory and the `mise run doctor` output for the prevention follow-up (#2677).

### Other ACL artifacts

Sandboxes also leave DACL entries, such as a capability-SID write grant and an `Everyone:(CI)(DENY)(DC)` delete-child deny stamp; removing the integrity label does not touch them.
Do not use `srt-win acl forget` or any uninstall without first confirming what it removes.

_Source: [2026-12-16: cargo shim and uv isolated-build failures share the primary Low label](../work/2026-12/2677_low-integrity-cache/journal.md#2026-12-16-cargo-shim-and-uv-isolated-build-failures-share-the-primary-low-label)._
_Source: [the 2026-11-01 low-integrity virtualenv research note](../work/2026-11/windows-sandbox-integrity-label/windows-sandbox-integrity-label-2026-11-01.md)._
