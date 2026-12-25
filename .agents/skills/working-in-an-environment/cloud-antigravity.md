# Environment: cloud-antigravity

Part of the [`working-in-an-environment`](SKILL.md) skill.

An Antigravity cloud session: a non-root (`uid=1000`, `antigravity`) Ubuntu 24.04.5 LTS (`noble`, glibc 2.39) VM with 2 vCPUs, 7.8 GiB RAM, a writable `/` overlay (98 GB) and passwordless `sudo`, observed 2026-12-01 (previously Debian 12 `bookworm` with a read-only `/`, observed 2026-11-18).

## Bootstrap and shell

- [`.agents/environment.json`](../../../.agents/environment.json) runs `bash .claude/cloud-setup.sh --antigravity`, installing `mise` into `~/.local/bin/mise`, pointing `RUSTUP_HOME` to `~/.local/share/mise/rustup` and `CARGO_HOME` to `~/.local/share/mise/cargo` (overriding `/opt/rustup` and `/opt/cargo`), installing the locked toolchain and `.venv`, the ALSA headers (`libasound2-dev`), and installing the canonical Ubuntu 24.04 lavapipe (`mesa-vulkan-drivers`, `libllvm20`, `libvulkan1` at the versions `.claude/cloud-setup.sh` and CI pin) via `sudo apt-get`.
- Each `run_command` starts a fresh non-interactive login `bash` sourcing `~/.profile` and `~/.bashrc`, where `--antigravity` strips the interactive-only guard, puts `~/.local/share/mise/shims` and `~/.local/bin` ahead of preinstalled tools, and exports `RUSTUP_HOME`, `CARGO_HOME`, `MISE_AUTO_INSTALL`, `MISE_USE_VERSIONS_HOST`, `MISE_LOCKED`, `STUNT_DATA_ROOT` and `STUNT_GPU_TEST_DEADLINE_S` (`180`).
  The base image's `/opt/pipx/bin/uv` (`0.13.9`) stays further down `PATH`, so `mise run init` or `ensure` may warn about it while `mise run check` passes.
- `.claude/settings.json` `SessionStart` hooks do not run here (`CLAUDE_CODE_REMOTE` is unset); project-local `/home/antigravity/env-setup.sh` fetches the pinned archives from Google Drive via `gdrive` into `$STUNT_DATA_ROOT` (`~/stunt-reel.data`) and runs `mise run game-builds` and `mise run film:archive -- superset`.

## GitHub

`gh` (`2.103.3`) runs through `agy-plugin-proxy` with GraphQL enabled (`gh pr create` and `gh pr checks` worked on #799, 2026-11-18).
The VM clones with a single-branch refspec (`+refs/heads/main:refs/remotes/origin/main`), so a detached review worktree for another PR's branch needs that head fetched: `mise run review-worktree -- <PR number>` fetches `pull/<n>/head` and a full 40-character SHA is fetched by name, but the task is untested on the VM; if its fetch fails, run `git fetch origin <branch>` and pass the SHA.
Image uploads with `gh --attach` through `agy-plugin-proxy` are untested here; commit comparison pictures as [`pr-evidence.md`](../improving-render-parity/pr-evidence.md) step 6 directs if uploads are blocked.

## Rendering

Renders run on the canonical Ubuntu 24.04 lavapipe (`mesa-vulkan-drivers` `25.2.8-0ubuntu0.24.04.5` with `libllvm20` `1:20.1.2-0ubuntu1~24.04.3`), reporting `"llvmpipe (LLVM 20.1.2, 256 bits)"` — the same adapter string and package CI and Claude cloud pin (`#806`, observed 2026-12-01).
`mise run parity`, sweeps and `expected/lavapipe.toml` repins cannot run here until the current `captures` archive pinned in `manifests/cloud-assets.toml` is synced to Google Drive (the adapter string and exact package versions are verified); until then they go to a Claude cloud session or `local-windows` WSL, following [`cloud.md` § Rendering](cloud.md#rendering).
On 2 vCPUs, `modern_page::a_wide_page_widens_the_viewer_looks_view_and_keeps_its_middle` in `mise run test-gpu` takes about 80 s in an unoptimized debug build, past the 60 s default watchdog; `--antigravity` sets `STUNT_GPU_TEST_DEADLINE_S=180` in `~/.bashrc` so `mise run test-gpu` and `mise run check` pass without overriding it.

## Handing work to local-windows

This VM runs `dosbox-automation`, so `capture-ref` and `film:archive make` are available when `$STUNT_DATA_ROOT` is outside `/root`.
Work that needs an RTX 4070 GPU, its agreement-batch `expected/gpu.toml` repin, DOSBox-X (`debug-x`: `mise run dosbox-x-build` is untried on this VM), interactive `play`, Orca, dsh, `wrangler login`, or unarchived corpus files goes to [`local-windows`](local-windows.md) with the `env:local-only` label.
Until the `captures` pin is on Drive, a repin of `expected/lavapipe.toml` goes to a Claude cloud session or `local-windows` WSL, on the canonical lavapipe ([§ Rendering](#rendering)).
