# Antigravity

What Antigravity confines, asks and gives you, locally and on a cloud VM; the [policy for every agent](../harness.md#policy-any-agent) is in `docs/harness.md`.

Observed on `local-windows`, 2026-11-13:

* **What it confines:** File tools write inside the active workspace and the conversation's artifact directory under `~/.gemini/antigravity/brain/<conversation-id>` (reads can also reach installed skills under `~/.gemini/`).
  With an Orchestrator selected (seen earlier with `Orchestrator (Argon)`, absent from `antigravity.json` v1.6.7 as of 2026-12-30), planning and `[plan review]` turns run on the planner with editing tools (`edit_file`, `write_file`) refused until `exit_plan_mode` hands the plan to the executor's (`Hydrogen` or `Helium`) turn.
* **The shell it gives you:** Each `run_command` call starts a fresh Windows PowerShell process in the workspace root (`$env:` assignments and `Set-Location` do not persist across calls), so the [Windows PowerShell 5.1](powershell.md) rules apply.
  Commands that run past `WaitMsBeforeAsync` continue as background tasks and wake the turn on completion; `schedule` sets one-shot timers without shell polling.
* **Approvals and settings:** Project skills under [`.agents/skills/`](../../.agents/skills/) and [`AGENTS.md`](../../AGENTS.md) ship with the checkout.
  Model selection, sandbox mode, and command allowlists live in `~/.gemini/antigravity` on the host and cannot be committed.

Observed on an Ubuntu 24.04.5 LTS cloud VM, 2026-12-01 ([`cloud-antigravity.md`](../../.agents/skills/working-in-an-environment/cloud-antigravity.md)):

* **What it confines:** Runs as non-root `antigravity` (`uid=1000`) with a writable `/` overlay (98 GB), passwordless `sudo`, 2 vCPUs, and 7.8 GiB RAM (`RUSTUP_HOME=/opt/rustup`, `CARGO_HOME=/opt/cargo`, `/opt/pipx/bin/uv` `0.13.9`).
* **The shell and setup:** Each `run_command` starts a fresh non-interactive login `bash` sourcing `~/.profile` and `~/.bashrc`.
  [`.agents/environment.json`](../../.agents/environment.json) runs `bash .claude/cloud-setup.sh --antigravity`, and project-local `/home/antigravity/env-setup.sh` fetches archives and builds the game trees; `.claude/settings.json` `SessionStart` hooks do not run.
* **Proxy and plugins:** Outbound HTTPS goes through `agy-plugin-proxy` (`gh` GraphQL commands work; `gdrive` reads Drive resources).
