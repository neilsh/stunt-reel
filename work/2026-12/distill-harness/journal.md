# Distillation journal: `docs/harness.md`

Dated trials, observations and anecdotes moved verbatim from [`docs/harness.md`](../../../docs/harness.md) at commit `feab9c1` for [#2737](https://github.com/neilsh/stunt-reel/issues/2737).

## 2026-11-22: T3 Code observations on `local-windows`

Observed on `local-windows`, 2026-11-22, with Claude as the thread's provider:

* **What it is:** A desktop app that runs a provider's agent (Claude through the Agent SDK, dsh, Antigravity, Codex and others) in a thread, and adds its own MCP tools for delegating to child threads of any enabled provider, scheduling and pull requests; [`t3.md`](../../../.agents/skills/running-unattended/t3.md) is how an unattended run uses them.
* **What it confines and asks:** Each thread has a permission mode (Supervised, Auto-accept edits, Auto, Full access); a child inherits its parent's and cannot exceed it.
  In a Claude thread, the `SessionStart` hook printed `environment: local-windows` as it does in Claude Code, and the thread had `T3CODE_THREAD_ID` set.
* **Where it works:** A new thread's worktree goes under the T3 home's `worktrees` folder (`~/.t3/worktrees/<project>/<name>`) unless [`harness-setup.md` § T3 Code](../../../docs/harness-setup.md#t3-code) moves it, on a `t3/` branch; it reaches the data root by configuration like any worktree ([ADR 0036](../../../docs/adr/0036-worktrees-reach-shared-state-by-configuration.md)).
* **Settings:** Host settings live in the T3 home (`~/.t3`) and cannot be committed; a `t3.json` at the repository root would ship worktree checkout options, and none exists.

**Lives in**: [`docs/harness/t3-code.md`](../../../docs/harness/t3-code.md).

## 2026-11-27: Haiku-first on `light` and higher-tier refactor adoption

* **Haiku first on `light`, then `Opus` at `medium`** (Haiku-first adopted 2026-11-27 for cost: a failed Haiku attempt costs little next to the `medium` model, [prices](../../../docs/harness/models.md#notes)).
* **A higher-tier first review also improves the code** (adopted 2026-11-27, so the cheaper builder's work gets the stronger model's refactors as well as its fixes).

**Lives in**: [`docs/harness.md`](../../../docs/harness.md#policy-any-agent) and [`docs/harness/review.md`](../../../docs/harness/review.md).

## 2026-11-28: One-reviewer rule, Hydrogen quota and Codex sandbox observations

From `Review.` in `docs/harness.md`:

This one-reviewer rule is provisional, a hypothesis from one run (2026-11-28) whose `reviewer` agent ran `Sonnet` at `high`: Hydrogen alone caught defects on 5 PRs, Sonnet alone on 5 (two PRs in both counts), and each was falsely clean on 2.
Older evidence the other way: on #160 a Sonnet review missed four real bugs that an Opus review then found, among them a preflight that built despite `--no-build`.

Hydrogen's quota is shared with re-reviews, so a retro Hydrogen re-review of an already-reviewed PR runs last, after every first review in the queue (the quota ran out after seven retro re-reviews on 2026-11-28).

From `Codex` in `docs/harness.md`:

Observed on `local-windows`, 2026-11-28:

* **The shell it gives you:** its session logs show each command run as `powershell.exe -Command "…"`, without `-NoProfile`, so the [Windows PowerShell 5.1](../../../docs/harness/powershell.md) rules apply.
* **What it confines:** in one triage session, `gh repo view` (GraphQL) and then `gh api` (REST) each failed with `connectex: An attempt was made to access a socket in a way forbidden by its access permissions`, and the same `gh api` worked on a retry 9 s later, presumably after network approval.
  That reads as the sandbox, not the cloud proxy's GraphQL refusal: retry with network approval, since the local `gh` speaks GraphQL.

**Lives in**: [`docs/harness/review.md`](../../../docs/harness/review.md) and [`docs/harness.md`](../../../docs/harness.md#codex).

## 2026-12-01: Haiku-first on `medium` ended and foreground subagent cost readout

Haiku-first on `medium` was a trial counted by attempts, with rework = (escalated attempts + Haiku-built PRs fixed or reverted within 14 days of merge) / attempts and a stop at over 30% after 10 attempts; it ended on 2026-12-01, when the retro's count of `Route:` lines on merged PRs #1173 to #1471 found 16 of 25 `medium` attempts escalated (7 of 10 at the tenth, #1409), against 1 of 12 on `light`.
The bar was passed before anyone counted, because the rule named no one to count it, so the unattended run's Shutdown summary now tallies Haiku first attempts and escalations per tier ([`loop-and-bounds.md`](../../../.agents/skills/running-unattended/loop-and-bounds.md) Shutdown step 4).
`light` stays Haiku-first, and a revert of a Haiku-built `light` PR for a fault its review should have caught moves that tier's first review from the `reviewer` agent to a `heavy` reviewer.
Find a stopped attempt by searching `Released claim:` comments for `Haiku stopped`, and an escalated one by its `Route:` line.

* **A lead runs a subagent in the foreground when its next step waits on the result** (adopted 2026-12-01).
  On Claude Code a background subagent was seen to wake its lead twice, once with its report and once with a task notification, and the second turn rereads the lead's whole context to do nothing: the 2026-12-01 retro ([cost readouts](https://github.com/neilsh/stunt-reel/issues/1480#issuecomment-7303116861)) estimated about $0.08 to $0.15 a wake at a 150K to 220K Opus context, or roughly 10 to 20% of a queue session that ran 50 subagents in the background.
  Background is for work the lead carries on beside, such as two independent subagents at once, at the cost of blocking the lead until a foreground one returns.

**Lives in**: [`docs/harness.md`](../../../docs/harness.md#policy-any-agent).

## 2026-12-16: T3 Code sibling launch of `dsh` threads

Observed on `local-windows`, 2026-12-16, launching five `dsh` sibling threads from an `opencode` thread:

* **Sibling launch:** `t3_thread_launch` creates a top-level thread, not a parent-linked child; without `workspaceStrategy` it defaults to the project root checkout, not the caller's worktree, and it sends the launcher no completion notice.
  Choose `workspaceStrategy` deliberately, confirm the runtime mode before launching, and reconcile siblings by reading them with `t3_thread_read`; a lower-mode thread's `t3_thread_send` to a higher-mode parent fails with `runtime_mode_escalation_denied`.
* **Provider options:** the thread mode and a provider's options are separate: a DeepSeek Harness launch with `modelSelection` but no `options` gets `workspace-write` even on a Full access thread ([`harness/deepseek.md`](../../../docs/harness/deepseek.md)).
* **Tool surface:** launched DeepSeek Harness threads may expose only `orchestrator_capabilities` and `delegate_task`; when `tool_search` returns `unknown tool`, use the `T3_ACP_MCP_CALL` fallback in [`harness/deepseek.md`](../../../docs/harness/deepseek.md), and avoid dumping `env` or calling `t3 thread start` under a workspace-write sandbox.

**Lives in**: [`docs/harness/t3-code.md`](../../../docs/harness/t3-code.md).

## 2026-12-19: Leftover monitors observation (date of #578 not stated in source)

From `docs/harness.md` at `feab9c1`:

It runs the gate in the foreground where the harness offers a verified long-running path, and stops any background job or monitor before its report: on #578 a Haiku implementer's leftover monitors woke it after its report, and it reported three more times.

**Lives in**: [`docs/harness.md`](../../../docs/harness.md#policy-any-agent).
