# Journal: low-integrity cargo shim and uv build cache

## 2026-12-16: cargo shim and uv isolated-build failures share the primary Low label

- **Question**: why does `mise run lint-rust` fail opening `target/check/debug/.cargo-build-lock` with `Access is denied` while direct cargo can work (#2677), and why does uv's isolated build backend fail to find a usable temporary directory (#2685)?
- **Method**: on `a6841445`, read-only `icacls` of the primary checkout and the shared cache, a minimal PEP 517 project with uv 0.13.1 and 0.13.9 run isolated, with `--no-build-isolation`, and with `UV_CACHE_DIR` on a Medium path; inside the backend, `whoami /groups` and writes to `tempfile.mkstemp()`, the cwd and the wheel directory.
  Then `mise run doctor` and `uv sync --locked --all-groups` with `UV_NO_BUILD_ISOLATION=1`, `hatchling==1.33.0` and `editables==0.6` installed in `.venv`.
- **Result**: `icacls` showed `Mandatory Label\Low Mandatory Level:(OI)(CI)(NW)` on `E:\git\stunt-reel`, inherited by `.cache\cargo`, `.cache\cargo\bin`, `.cache\uv` and `.cache\uv\builds-v0`; `.cache\cargo\bin\cargo.exe` and `.venv\Scripts\ruff.exe` showed `Mandatory Label\Low Mandatory Level:(I)(NW)`.
  `mise run doctor` reported `missing cargo: ... cannot use shared shim ... (Mandatory Label\Low Mandatory Level); repair: docs/windows-acl.md` and exited 1.
  Under the isolated build, uv 0.13.1 and 0.13.9 ran the backend at `Mandatory Label\Low Mandatory Level`; `tempfile.mkstemp()` failed `FileNotFoundError: No usable temporary directory found`, the cwd write failed `PermissionError`, and only the wheel-directory write (also under `builds-v0`) succeeded.
  With `--no-build-isolation` the backend reported `Mandatory Label\Medium Mandatory Level` and all three writes succeeded; with `UV_CACHE_DIR` on a Medium path the isolated backend reported Medium and succeeded.
  `uv run python -m ruff check ...` failed to initialize `.ruff_cache` with `Access is denied`.
  With `UV_NO_BUILD_ISOLATION=1` and the two build packages in `.venv`, `uv sync --locked --all-groups` succeeded, and a later `uv sync` removed the build-only packages.
  The #2677 `.cargo-build-lock` failure itself was reported on 2026-12-15 and not re-run in this session; the shim's Low label and the doctor diagnostic were observed here.
- **Verdict**: both failures have one cause: the primary checkout's Low mandatory label is inherited by the shared caches, and Windows runs a Low-labeled executable at Low integrity, which cannot write Medium directories or the OS temporary directory.
  The #2685 hypothesis of a uv 0.13.1-only sandbox bug or a harness-shell interaction is ruled out: uv 0.13.9 behaved the same, and a fresh Medium cache restored Medium integrity and writes.
- **Lives in**: [`Windows ACL and integrity labels`](../../../docs/windows-acl.md#a-low-integrity-checkout-or-shared-cache).

## 2026-12-17: mise runs the shared rustup shim from the shared cache

- **Question**: with `CARGO_HOME` naming the shared cache in mise's own environment, which shared `bin` executable does mise invoke, and does the per-task `CARGO_HOME` in `mise.toml` trigger that path on its own (#2677)?
- **Method**: on `local-windows`, read-only runs with `CARGO_HOME` naming `<primary>/.cache/cargo` in mise's own environment (`mise exec -- cargo --version`), a read of mise's rust install entry for this checkout, and `mise run fmt-check-rust` with `CARGO_HOME` naming an outside cache while the shared `bin` still carried the Low label, and `mise run fmt-check-rust` with the per-task `CARGO_HOME` (`vars.cargo_home`, the shared cache) in effect, on review worktree 895bd7c.
- **Result**: mise invoked `<primary>/.cache/cargo/bin/rustup.exe`, which reported `could not create temp file ...\.rustup\tmp\...: Access is denied` before cargo ran.
  Mise's rust install entry for this checkout resolved through `E:\packages\cargo\bin`.
  `mise run fmt-check-rust` passed with `CARGO_HOME` naming that outside cache.
  It also passed with its per-task `CARGO_HOME` in effect — the shared cache, `vars.cargo_home` (`mise.toml:107`) — while the shared `bin` still carried the Low labels (observed on review worktree 895bd7c, 2026-12-17).
- **Verdict**: adopted: doctor probes `rustup.exe` as well as `cargo.exe` in the shared `bin`, because mise runs the rustup shim on that path.
  Ruled out: the per-task `CARGO_HOME` in `mise.toml` (ADR 0013) triggers the rustup shim on its own — it is the shared cache via `vars.cargo_home`, and `mise run fmt-check-rust` exited 0 with it in effect while the shared `bin` carried the Low labels (observed on review worktree 895bd7c, 2026-12-17), and also exited 0 with `CARGO_HOME` naming an outside cache.
- **Lives in**: [`Windows ACL and integrity labels`](../../../docs/windows-acl.md#a-low-integrity-checkout-or-shared-cache).
