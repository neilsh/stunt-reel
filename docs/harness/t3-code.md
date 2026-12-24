# T3 Code

What T3 Code confines, asks and gives you on `local-windows`; the [policy for every agent](../harness.md#policy-any-agent) is in `docs/harness.md`.

* **What it is:** A desktop app that runs a provider's agent (Claude through the Agent SDK, dsh, Antigravity, Codex and others) in a thread, and adds its own MCP tools for delegating to child threads of any enabled provider, scheduling and pull requests; [`t3.md`](../../.agents/skills/running-unattended/t3.md) is how an unattended run uses them.
* **What it confines and asks:** Each thread has a permission mode (Supervised, Auto-accept edits, Auto, Full access); a child inherits its parent's and cannot exceed it.
  In a Claude thread, the `SessionStart` hook printed `environment: local-windows` as it does in Claude Code, and the thread had `T3CODE_THREAD_ID` set.
* **Where it works:** A new thread's worktree goes under the T3 home's `worktrees` folder (`~/.t3/worktrees/<project>/<name>`) unless [`harness-setup.md` § T3 Code](../harness-setup.md#t3-code) moves it, on a `t3/` branch; it reaches the data root by configuration like any worktree ([ADR 0036](../adr/0036-worktrees-reach-shared-state-by-configuration.md)).
* **Settings:** Host settings live in the T3 home (`~/.t3`) and cannot be committed; a `t3.json` at the repository root would ship worktree checkout options, and none exists.
  _Source: [2026-11-22 observations](../../work/2026-12/distill-harness/journal.md#2026-11-22-t3-code-observations-on-local-windows)._
* **Sibling launch:** `t3_thread_launch` creates a top-level thread, not a parent-linked child; without `workspaceStrategy` it defaults to the project root checkout, not the caller's worktree, and it sends the launcher no completion notice.
  Choose `workspaceStrategy` deliberately, confirm the runtime mode before launching, and reconcile siblings by reading them with `t3_thread_read`; a lower-mode thread's `t3_thread_send` to a higher-mode parent fails with `runtime_mode_escalation_denied`.
* **Provider options:** the thread mode and a provider's options are separate: a DeepSeek Harness launch with `modelSelection` but no `options` gets `workspace-write` even on a Full access thread ([`deepseek.md`](deepseek.md)).
* **Tool surface:** launched DeepSeek Harness threads may expose only `orchestrator_capabilities` and `delegate_task`; when `tool_search` returns `unknown tool`, use the `T3_ACP_MCP_CALL` fallback in [`deepseek.md`](deepseek.md), and avoid dumping `env` or calling `t3 thread start` under a workspace-write sandbox.
  _Source: [2026-12-16 sibling launch observations](../../work/2026-12/distill-harness/journal.md#2026-12-16-t3-code-sibling-launch-of-dsh-threads)._
