# Antigravity

What Antigravity confines, asks and gives you, locally and on a cloud VM; the [policy for every agent](../harness.md#policy-any-agent) is in `docs/harness.md`.

Observed on `local-windows`, 2026-11-13:

* **What it confines:** File tools write inside the active workspace and the conversation's artifact directory under `~/.gemini/antigravity/brain/<conversation-id>` (reads can also reach installed skills under `~/.gemini/`).
  With an Orchestrator selected (seen with `Orchestrator (Argon)`, whose planner Antigravity marks as leaving soon), planning and `[plan review]` turns run on the planner with editing tools (`edit_file`, `write_file`) refused until `exit_plan_mode` hands the plan to the executor's (`Hydrogen`) turn.
* **The shell it gives you:** Each `run_command` call starts a fresh Windows PowerShell process in the workspace root (`$env:` assignments and `Set-Location` do not persist across calls), so the [Windows PowerShell 5.1](powershell.md) rules apply.
  Commands that run past `WaitMsBeforeAsync` continue as background tasks and wake the turn on completion; `schedule` sets one-shot timers without shell polling.
* **Approvals and settings:** Project skills under [`.agents/skills/`](../../.agents/skills/) and [`AGENTS.md`](../../AGENTS.md) ship with the checkout.
  Model selection, sandbox mode, and command allowlists live in `~/.gemini/antigravity` on the host and cannot be committed.

Observed on a Debian 12 cloud VM, 2026-11-18 ([`cloud-antigravity.md`](../../.agents/skills/working-in-an-environment/cloud-antigravity.md)):

* **What it confines:** Runs as non-root `antigravity` (`uid=1000`) with `/` read-only (`RUSTUP_HOME=/usr/local/rustup`, `/usr/local/bin/uv` `0.13.8`); writable storage includes `/home/antigravity` (19 GB XFS, persists across sleep/wake) and `/tmp` (overlay, resets on sleep/wake).
* **The shell and setup:** Each `run_command` starts a fresh non-interactive `bash` sourcing `~/.bashrc` via `BASH_ENV`.
  [`.agents/environment.json`](../../.agents/environment.json) runs `bash .claude/cloud-setup.sh --antigravity`, and project-local `/home/antigravity/env-setup.sh` fetches archives and builds the game trees; `.claude/settings.json` `SessionStart` hooks do not run.
* **Proxy and plugins:** Outbound HTTPS goes through `agy-plugin-proxy` (`gh` GraphQL commands work; `gdrive` reads Drive resources).
