# Agents and harnesses

This repository is worked by more than one agent harness — DeepSeek Harness, Claude Code, Antigravity and Codex today, some of them hosted in T3 Code, and whichever one the next contributor brings — as well as by people.
The policy below is the same for all of them because it is a policy of the repository; the notes under it are capability facts about one harness on one host, which is why they are dated and kept apart.
Nothing here is a fact about Stunt Island.

## Policy (any agent)

* **The gate, `mise run` and the one-writer rule are in [AGENTS.md](../AGENTS.md#working-economically)**; worktree placement and reaping are under [Worktrees](../AGENTS.md#worktrees).
* **Worktree-per-writer is an opt-in mode** for at least two genuinely independent tickets: disjoint files, separately verifiable, no shared file.
  Each writer branches from the Lead's current `HEAD`, commits only on its own branch, and at most two writers plus the Lead work at once; the Lead integrates in the same session, in dependency order, with the full gate at the tip.
  The contract is [the retro-hardening plan](../work/2026-10/retro-hardening/retro-hardening-2026-10-25.md).
  Unattended runs use about two implementers the same way, except each opens its own PR; a dependent item starts after its parent merges, or is stacked and armed after it.
* **Route implementers by `model-tier:` and `model-context:` labels, then by fit** ([`triage-labels.md`](agents/triage-labels.md#model-roles)); the labels advise, and a model Neil names wins.
  Each harness's model and starting effort for a tier, and which models are `wide`, are in [`harness/models.md`](harness/models.md).
  An issue goes to its tier's model on an available harness, and a `wide` one to a `wide` model for the tier (or the tier's model with its harness's long-context option), except:
  * `light`, `wide` or not, goes first to Ember (`opencode-go/muse-ember-1.1`) through [opencode](harness/opencode.md) where it is available, else to dsh; with neither, `light` + `wide` goes to `Haiku` if the material fits in about 100K tokens, else `Opus` at `medium`.
  * `medium` goes first to DeepSeek Flash (`opencode-go/deepseek-v4.1-flash`) through opencode, else dsh, when its issue has a dsh-ready plan ([`loop-and-bounds.md`](../.agents/skills/running-unattended/loop-and-bounds.md#a-detailed-plan-before-dsh)), otherwise to `Opus` at `medium`, with no Haiku first attempt (the trial below ended).
  * Neither opencode nor dsh takes `heavy`: a tier outranks dsh-first.
  * "dsh" in a brief, plan or routing rule anywhere in the repository means this route: opencode's `light` or `medium` model first, dsh `deepseek-flash` only where opencode is unavailable (Neil, 2026-12-18); for blind sheets, the `medium` model only ([graders](howto/blind-grade-open-models.md)).

  An issue with no tier, or two, routes as the tier its work fits ([the label meanings](agents/triage-labels.md#model-roles)), so dsh takes it only where the spec is clear and the task needs no judgment over evidence (prefix-cache hit rate is not the test).
  Otherwise subagents use the session model (`inherit`) and the same provider's `light` model only for simple bounded work: surveys, mapping tables, mechanical edits, grading against a calibrated rubric (opencode's `light` model never grades blind sheets), and browser UI; never escalate above the session model or switch provider families outside this routing.
* **Where an unattended run uses OpenCode Go models, they are paid-only** ([`harness/models.md`](harness/models.md#notes)): never use `-free` variants.
  Ember (`opencode-go/muse-ember-1.1`) suits basic implementation and orchestration, DeepSeek Flash (`opencode-go/deepseek-v4.1-flash`) bugfixing, debugging, basic planning and long-horizon work, and Haiku (`opencode-go/claude-haiku-5-5#high`) is the default reviewer in those runs when the Claude Code `Opus` reviewer agent is unavailable.
  Those model preferences are soft guidance, not hard rules; the paid-only rule and the Opus reviewer default below stand.
* **Haiku first on `light`, then `Opus` at `medium`** (Haiku-first adopted 2026-11-27 for cost: a failed Haiku attempt costs little next to the `medium` model, [prices](harness/models.md#notes)).
  A Haiku builder stops and reports instead of pushing on when the gate fails twice, the change needs a file or a decision the plan does not name, or its context passes about 100K tokens, where Haiku's price jumps.
  A stopped attempt, or a Haiku-built PR whose review finds more than wording, is redone from the plan by a fresh `Opus` session at `medium`, not patched; the redo's PR says `escalated: from Haiku (<reason>: <clause>)`, and a `light` issue also moves up to `medium` (the bump in [`loop-and-bounds.md`](../.agents/skills/running-unattended/loop-and-bounds.md) step 6).
  An issue with an escalated Haiku attempt goes to `Opus` at `medium` or above on every later claim, whatever its tier says.
  `heavy` work gets no Haiku-first attempt, though its simple bounded steps may use `Haiku` subagents as above, because its hard part is the diagnosis, where a cheaper model's plausible wrong answer costs more than it saves.
* **A PR body names its route** in one line ([`worker-brief.md`](../.agents/skills/running-unattended/worker-brief.md) step 6), `Route: built by <model> · <tier label or no tier> · escalated: no | from <model> (<reason>: <clause>) · refactor: none | small | reviewed`, where `<reason>` is `gate`, `unplanned`, `context` or `review` and `<clause>` says what was missing, an escalation repeats the reason the stopped attempt reported (for `review`, the clause is the review comment URL), and a model Neil named is written `(named)` after it, so rework can be counted per tier and per reason from merged PRs (`refactor:` records the higher-tier refactor commit below, `small` or second-`reviewed`, and is `none` when there was none): rework rate = (escalated PRs + PRs needing a fix or revert within 14 days of merge) / PRs merged, where the 14 days is this policy's choice of window.
  `built by` names the primary substantive implementation model: the model whose substantive implementation forms the merged base of the PR.
  The coordinator, committer, pusher or PR opener does not change it, so a worker-built PR committed by a coordinator still names the worker's model.
  Bounded review fixes (defined below) do not change it.
  A full rewrite supersedes the base: the rewriting model becomes primary, with the stopped attempt still recorded by `escalated:` where that rule applies.
  If severable substantive contributions from several models survive, the base builder is primary and each later substantive contributor is an additional builder.
  Additional substantive builders are distinct models whose substantive implementation (code, tests or substantive doc claims) survives in the merged diff, beyond bounded fixes.
  Name each additional builder in plain prose in the PR body, as a separate sentence such as "Also substantively built by Ember (the parser tests).".
  Never write a second `Route:` line for an additional builder, and never put an additional builder inside `built by`.
  A discarded stopped attempt is not an additional builder; `escalated:` already records it.
  Builder participation tallies each distinct substantive implementation model once per PR: the primary from `Route:` plus each prose additional builder.
  Aggregate builder-participation totals can therefore exceed the number of PRs.
  That tally does not change the rework-rate denominator (PRs merged, above) or the Haiku-first attempt tally below.
  Review is *bounded* when it is clean with no findings, or a short confirmation under the Review bullet below (a fix confined to the body at an unchanged SHA, or a wording fix at the same or a new SHA).
  Review is also bounded when its fixes are in-scope nits changing under about 30 lines with no output, behaviour, test-expectation, public-signature, CLI-flag or file-path change (the Review bullet's about-30-line nit rule below; the refactor *small* test below is a separate rule).
  Bounded review leaves `built by` unchanged, needs no separate credit, and does not by itself change `refactor:`.
  Review is *material* when its findings bring fixes to code, tests or substantive doc claims beyond that bound, including a behaviour or test-expectation change.
  Credit material review work to the reviewer's model in plain prose in the PR body, as a separate sentence such as "Material review by Opus: ...".
  Set `refactor: small` or `reviewed` when a higher-tier refactor commit was actually applied (below); material review alone leaves `refactor:` as the refactor rule gives (`none` when no such commit ran).
  If a fresh session on the reviewer's model itself authors a substantive fix or refactor commit, that model is also an additional substantive builder in prose, tallied once per PR.
  A reviewer who reviewed but did not author the fixes gets material-review credit, not builder participation.
  Model names are free-form text before the first `·` (the regex in `python/scripts/pr_lint.py` accepts any non-`·` text): write the actual model, with variant or effort where useful, as in existing bodies (`dsh deepseek-flash`, `Opus`).
  Write `(named)` after the model when Neil named it (above; [`worker-brief.md`](../.agents/skills/running-unattended/worker-brief.md) step 6).
  Do not write a role (`coordinator`, `worker`, `reviewer`) or a harness name by itself when the model is known.
  `note attribution:` is informational: a missing Claude Code attribution footer prints `note attribution: ... not an attribution line` as a listed note, never a failure (`python/scripts/pr_lint.py`; `python/stunt_reel/pr_body.py`), and it is unrelated to a `Route:` failure, which does fail unless `--hand` is passed for Neil's own PR.
  A normal template body produced by another harness therefore shows the note without failing.
  Filled examples, each followed by its scenario caption:
  `Route: built by Ember · model-tier:medium · escalated: no · refactor: none` — a worker built it; the coordinator may commit, push and open the PR without changing `built by`.
  `Route: built by Opus · model-tier:heavy · escalated: no · refactor: none` — with a plain-prose body sentence such as "Also substantively built by Ember (the parser tests)." if a second model authored substantive implementation that survived.
  `Route: built by dsh (deepseek-flash, high) (named) · model-tier:medium · escalated: no · refactor: none` — Neil named the model.
  `Route: built by Opus · model-tier:medium · escalated: from Haiku (unplanned: the plan names no test for a yawed camera) · refactor: none` — a Haiku attempt stopped; the redo model is primary.
  `Route: built by dsh · model-tier:medium · escalated: no · refactor: small` — a higher-tier small refactor commit was applied.
  `Route: built by Opus · model-tier:medium · escalated: from Haiku (context: it reached the context limit) · refactor: reviewed` — escalation plus a reviewed refactor commit (the redo tier, since `heavy` work gets no Haiku-first attempt).
  `Route: built by dsh · no tier · escalated: no · refactor: none` — no tier label; a bounded review (clean, wording fixes, or under-bound nit fixes) changes nothing above, and a material review is credited in a prose sentence such as "Material review by Opus: ..." with `refactor: none` unchanged unless a refactor commit ran.
  Haiku-first on `medium` was a trial counted by attempts, with rework = (escalated attempts + Haiku-built PRs fixed or reverted within 14 days of merge) / attempts and a stop at over 30% after 10 attempts; it ended on 2026-12-01, when the retro's count of `Route:` lines on merged PRs #1173 to #1471 found 16 of 25 `medium` attempts escalated (7 of 10 at the tenth, #1409), against 1 of 12 on `light`.
  The bar was passed before anyone counted, because the rule named no one to count it, so the unattended run's Shutdown summary now tallies Haiku first attempts and escalations per tier ([`loop-and-bounds.md`](../.agents/skills/running-unattended/loop-and-bounds.md) Shutdown step 4).
  `light` stays Haiku-first, and a revert of a Haiku-built `light` PR for a fault its review should have caught moves that tier's first review from the `reviewer` agent to a `heavy` reviewer.
  Find a stopped attempt by searching `Released claim:` comments for `Haiku stopped`, and an escalated one by its `Route:` line.
* **`medium` effort on a `heavy` build is a trial for the next unattended run:** build one `heavy` issue with a verified plan on `Opus` at `medium`, `Opus` at `high` keeping the plan and the `reviewer` agent doing the review, and compare review rounds and cost with the `Opus` builds at `high` (#1288 on `Opus`: about $10.5 at list price).
* **Review.**
  * One first review per PR, by the `Opus` [reviewer agent](../.claude/agents/reviewer.md) at `medium` effort, whoever built it; it also takes re-reviews by default.
    This one-reviewer rule is provisional, a hypothesis from one run (2026-11-28) whose `reviewer` agent ran `Sonnet` at `high`: Hydrogen alone caught defects on 5 PRs, Sonnet alone on 5 (two PRs in both counts), and each was falsely clean on 2.
    Older evidence the other way: on #160 a Sonnet review missed four real bugs that an Opus review then found, among them a preflight that built despite `--no-build`.
    * A missing issue or plan requirement blocks unless the PR body has a `Waived:` line (Neil, 2026-12-08).
    A first review checks in one pass every item the changed text names in touched docs and README tables, and the PR body's counts, `Route:` and `Waived:` lines and links; it recomputes each quoted figure from its source and cites a primary source for each external factual claim.
    A re-review checks only the delta and regressions, reopening untouched context only for an obvious rule violation the first review missed.
  * An ADR or research PR (its diff touches `docs/adr/` or `research/`) also gets a first review from Antigravity `Gemini 4 Hydrogen` when its quota allows, by the same instruction and verdict line with `Antigravity` as `<Reviewer>`.
    Hydrogen's quota is shared with re-reviews, so a retro Hydrogen re-review of an already-reviewed PR runs last, after every first review in the queue (the quota ran out after seven retro re-reviews on 2026-11-28).
  * A *`heavy` reviewer* is the `heavy` model of an available harness in [`harness/models.md`](harness/models.md): on Claude Code, the `reviewer` agent dispatched at `high` effort, since its own `medium` makes it the `medium` tier (untested: no run has shown a per-dispatch `effort` overriding the agent's own; where it does not, use a general-purpose subagent with `model: opus` at `high`); elsewhere, an Antigravity or Codex worker.
    Only the refactor commit's review below and a reverted Haiku-built `light` PR above call for one.
  * A `light` PR's review brief carries the plan comment, since the review checks the diff against an exact plan.
  * When a worker's last PR for an item merges, its thread sends the coordinator the next ready-for-agent issue in priority order, which starts within the [`claude-projects.md`](harness/claude-projects.md#concurrency) cap (Neil, 2026-12-08).
  * An in-scope nit whose fix changes under about 30 lines is fixed in the same PR, and only a larger or out-of-scope nit becomes a follow-up issue (Neil, 2026-12-08; [`pr-and-filing.md`](../.agents/skills/running-unattended/pr-and-filing.md) step 2).
  * Re-reviews prefer Antigravity when Gemini quota allows, otherwise the `reviewer` agent; they cover only what changed since the last reviewed commit and run once after every finding is fixed.
  * A body-only fix at an unchanged SHA, or a wording-only fix that needs a comment (a rule 5 PR or one that changes the PR body), gets only a short confirmation comment (from the original reviewer session or a lightweight check), with no fresh worktree or `.venv`: at the same SHA, confirm the reviewed diff is unchanged and reread only the revised text; at a new wording-only SHA, read only the diff of that change from an existing `review-*` worktree (never the implementer's).
    The confirmation uses the same verdict-comment first line at the reviewed SHA, so the merge bar reads it; written to `build/scratch/review-<sha7>.md` and posted after the push when the reviewed commit is not the PR head.
    Fresh worktrees and full re-reviews are for commits where code, tests or substantive doc claims changed.
  * Outside rule 5 PRs, a wording-only fix that needs no comment skips re-review by replying with the new text; the coordinator's own small fix ([`coordinator.md`](../.agents/skills/running-unattended/coordinator.md#roles)) is re-reviewed at its SHA.
  * On a PR whose diff touches a path rule 5 names, any fix, rebase or merge, wording-only included, is committed locally and re-reviewed at its SHA before the push (for a body-only or wording-only fix, the short confirmation above is that re-review), and a rebase or merge needs a fresh `clean` comment at the new head; for a conflict only in `research/MAP.md`, that re-review only confirms `mise run knowledge-map -- --check` and a diff showing only `main`'s files ([`pr-and-filing.md`](../.agents/skills/running-unattended/pr-and-filing.md) step 1).
* **A higher-tier first review also improves the code** (adopted 2026-11-27, so the cheaper builder's work gets the stronger model's refactors as well as its fixes).
  When the first review runs on a model a tier above the builder's (the `reviewer` agent's first review of a PR built by a `light` model, Haiku or dsh, whatever its issue's tier; Hydrogen is `light` too, so its review is never a tier above), it marks each item of its `Alternatives` section `apply`, for a refactor or improvement worth its cost on this PR, or `owner`, for one that needs Neil's choice or reaches past the diff.
  After every finding is fixed, a fresh session on the reviewer's model applies the `apply` items from the review comment as one `refactor:` commit and sets the PR's `Route:` line, which stays `refactor: none` when no item is marked `apply` or every one is dropped; the reviewer itself still never edits the branch, and an item found wrong on contact is dropped with a reply on the PR saying why.
  A review is same-tier unless its model is documented a tier above the builder's ([`harness/models.md`](harness/models.md)); where the relationship is not documented, treat it as equal.
  A same-tier review, including a Haiku review of an Ember or DeepSeek Flash builder, marks each alternative `owner` or leaves it unmarked, never `apply`.
  A coordinator that receives an `apply` mark from a same-tier review ignores the mark, notes it as policy-blocked, dispatches no refactor worker and leaves `Route:` at `refactor: none`.
  `owner` and unmarked alternatives are never sent to the PR's worker as fix requests; an obviously useful out-of-scope one may be filed as a new ticket, or proposed with its draft issue text for the coordinator to file.
  The commit is *small* when it changes no behaviour (no output, test expectation, public signature, CLI flag or file path), touches neither `crates/stunt-core/src/contracts/` nor a path rule 5 names, and changes at most about 40 lines; renames, dead-code removal and calls to an existing helper usually are.
  The refactor session judges *small* and states the changed-line count in its PR reply.
  A small commit needs only the gate; any other gets a fresh review of that commit's diff by another agent before merge, the `reviewer` agent, or a `heavy` reviewer when it touches `crates/stunt-core/src/contracts/` or a rule 5 path, under the re-review rules above, so on a rule 5 PR it is reviewed at its SHA before the push.
  Applied items are not findings: applying them never escalates a Haiku attempt and is not itself rework, though a later fix or revert of the refactor commit counts as rework like any other.
* **An unattended run has a coordinator and workers.**
  The coordinator runs on the current session's model, reads no diffs or issue bodies (workers read them and report), appends every item transition to `build/scratch/run-state.md`, and hands off, at a break between items once its context passes about 120k tokens (and without waiting for a break at 200k), rather than relying on compaction: it starts a fresh coordinator from that file's content (a cloud session's new container cannot read the gitignored file, so the content goes in the new session's prompt), or runs Shutdown where it cannot start one.
  In a cloud session either waits until no worker is in flight, or until every in-flight item has a pushed branch (a rule 5 item only after its review and push), since an unpushed commit is lost with the container; any other item is released and listed under Needs you.
  When a person has asked CodeRabbit for a review, it checks once, at the 20-minute timeout.
  The skill lists the `orca orchestration` flags the coordinator and workers need, so nobody loads `--help` or the orchestration guide into context.
  The contract is [`coordinator.md`](../.agents/skills/running-unattended/coordinator.md); the reasons are in #509.
* **A Claude implementer ends when its PR opens** (for a diff that changes a path rule 5 names, when it commits: the coordinator pushes after the fresh review, and a spec or plan is reviewed before its commit), or earlier if its context passes about 150k tokens; a fresh worker starts from the PR and the review comment to make the fixes, while dsh workers may keep their session.
  Before asking for review, the implementer scans its own diff for the `AGENTS.md` § 3 rule 5 words and checks every quoted figure against its source.
* **Prototypes stop once measured:** no PR polish, review or docs until one is chosen; run parallel prototypes only for decisions that are hard to undo.
  Measuring is optional — compare cost with `ccusage` blocks and sessions joined to roles; the quality guard is that no merged PR needs a fix or revert afterwards.
* **Subagent-driven development reviews once per PR.**
  `superpowers:subagent-driven-development` runs one fresh-context review of the finished branch before the PR — the `reviewer` agent; a fix wave goes straight to the gate.
  Size each task so its implementer finishes within about 150 turns.
* **A lead runs a subagent in the foreground when its next step waits on the result** (adopted 2026-12-01).
  On Claude Code a background subagent was seen to wake its lead twice, once with its report and once with a task notification, and the second turn rereads the lead's whole context to do nothing: the 2026-12-01 retro ([cost readouts](https://github.com/neilsh/stunt-reel/issues/1480#issuecomment-7303116861)) estimated about $0.08 to $0.15 a wake at a 150K to 220K Opus context, or roughly 10 to 20% of a queue session that ran 50 subagents in the background.
  Background is for work the lead carries on beside, such as two independent subagents at once, at the cost of blocking the lead until a foreground one returns.
* **A subagent leaves nothing running when it reports.**
  It runs the gate in the foreground where the harness offers a verified long-running path, and stops any background job or monitor before its report: on #578 a Haiku implementer's leftover monitors woke it after its report, and it reported three more times.
  The 600 s figure for Claude Code is unverified as a maximum ([`harness/claude-code.md`](harness/claude-code.md)).
  Where no verified long-running path is documented, it runs the scoped command for what the branch touches, or the harness's documented background mechanism, following [Gate duration and harness timeouts](quality-gate.md#gate-duration-and-harness-timeouts).
* **Approvals the user need not give.**
  * A fresh subagent reviews each spec or plan and the author revises it before presenting it, so the user sees the revised version.
  * A [startable](agents/issue-tracker.md#conventions) issue labelled `status:ready-for-agent` goes straight to a plan, or to implementation when it needs none; brainstorming is for the rest.
  * A tentative plan for a `model-tier:light` or small issue skips `status:plan-review`: once a fresh-context review of the plan comment finds no open decision, it goes straight to `status:ready-for-agent`; medium and larger plans still wait for Neil's review (Neil, 2026-12-08).
  * Changes to `.github/workflows/`, `manifests/`, `python/stunt_reel/cloud_assets.py` and `.claude/cloud-setup.sh` merge on green CI and a clean reviewer-agent verdict, with no code-owner approval: `CODEOWNERS` only requests the owner's review and the `main` ruleset requires no approving review (Neil, 2026-12-14).
* **A `light` or `medium` plan ends with a dsh-ready brief** (Neil, 2026-12-09).
  The planner closes it with a `## Implementer brief (dsh-ready)` section at the detail of [A detailed plan before dsh](../.agents/skills/running-unattended/loop-and-bounds.md#a-detailed-plan-before-dsh), each step marked `dsh` or `Claude, not dsh` with a one-line reason; a step that waits on a choice is marked `Claude, open: <the choice>`, and an open choice that is the owner's sends the plan to `status:plan-review`.
  The brief does not change the issue's tier: a `medium` issue with one already goes to dsh first (above).
* **A Claude Project** (a coordinator and one thread per issue) follows [`harness/claude-projects.md`](harness/claude-projects.md).
* No harness enforces any of this for you: `mise.toml` and `gate.py` enforce the gate, and the rest is reviewed.

## DeepSeek Harness

What it confines, asks and gives you on this host is on its own page, [`harness/deepseek.md`](harness/deepseek.md).

## Claude Code

What it confines, asks and gives you, and what ships in `.claude/settings.json`, is on its own page, [`harness/claude-code.md`](harness/claude-code.md), including the Desktop app's Auto-fix and isolated-subagent behaviour.

Windows Low-integrity labels and ACL failures on checkouts and the shared cache, including the low-integrity virtualenv, are in [Windows ACL and integrity labels](windows-acl.md#a-low-integrity-checkout-or-shared-cache).

## Antigravity

What it confines, the shell it gives you and where its settings live, on `local-windows` and on an Ubuntu 24.04 cloud VM, are on its own page, [`harness/antigravity.md`](harness/antigravity.md).

## Codex

Routed by [`harness/models.md`](harness/models.md), with its settings in `~/.codex/config.toml`; what it asks beyond the network retry below is not yet observed here.
Observed on `local-windows`, 2026-11-28:

* **The shell it gives you:** its session logs show each command run as `powershell.exe -Command "…"`, without `-NoProfile`, so the [Windows PowerShell 5.1](harness/powershell.md) rules apply.
* **What it confines:** in one triage session, `gh repo view` (GraphQL) and then `gh api` (REST) each failed with `connectex: An attempt was made to access a socket in a way forbidden by its access permissions`, and the same `gh api` worked on a retry 9 s later, presumably after network approval.
  That reads as the sandbox, not the cloud proxy's GraphQL refusal: retry with network approval, since the local `gh` speaks GraphQL.

## T3 Code

Observed on `local-windows`, 2026-11-22, with Claude as the thread's provider:

* **What it is:** A desktop app that runs a provider's agent (Claude through the Agent SDK, dsh, Antigravity, Codex and others) in a thread, and adds its own MCP tools for delegating to child threads of any enabled provider, scheduling and pull requests; [`t3.md`](../.agents/skills/running-unattended/t3.md) is how an unattended run uses them.
* **What it confines and asks:** Each thread has a permission mode (Supervised, Auto-accept edits, Auto, Full access); a child inherits its parent's and cannot exceed it.
  In a Claude thread, the `SessionStart` hook printed `environment: local-windows` as it does in Claude Code, and the thread had `T3CODE_THREAD_ID` set.
* **Where it works:** A new thread's worktree goes under the T3 home's `worktrees` folder (`~/.t3/worktrees/<project>/<name>`) unless [`harness-setup.md` § T3 Code](harness-setup.md#t3-code) moves it, on a `t3/` branch; it reaches the data root by configuration like any worktree ([ADR 0036](adr/0036-worktrees-reach-shared-state-by-configuration.md)).
* **Settings:** Host settings live in the T3 home (`~/.t3`) and cannot be committed; a `t3.json` at the repository root would ship worktree checkout options, and none exists.

Observed on `local-windows`, 2026-12-16, launching five `dsh` sibling threads from an `opencode` thread:

* **Sibling launch:** `t3_thread_launch` creates a top-level thread, not a parent-linked child; without `workspaceStrategy` it defaults to the project root checkout, not the caller's worktree, and it sends the launcher no completion notice.
  Choose `workspaceStrategy` deliberately, confirm the runtime mode before launching, and reconcile siblings by reading them with `t3_thread_read`; a lower-mode thread's `t3_thread_send` to a higher-mode parent fails with `runtime_mode_escalation_denied`.
* **Provider options:** the thread mode and a provider's options are separate: a DeepSeek Harness launch with `modelSelection` but no `options` gets `workspace-write` even on a Full access thread ([`harness/deepseek.md`](harness/deepseek.md)).
* **Tool surface:** launched DeepSeek Harness threads may expose only `orchestrator_capabilities` and `delegate_task`; when `tool_search` returns `unknown tool`, use the `T3_ACP_MCP_CALL` fallback in [`harness/deepseek.md`](harness/deepseek.md), and avoid dumping `env` or calling `t3 thread start` under a workspace-write sandbox.

## Windows PowerShell 5.1

Any harness that shells out through the host's Windows PowerShell 5.1 meets its pitfalls (no `utf8NoBOM`, BOM-less UTF-8 reads, `;` for `&&`, quoting, bodies and one-offs from a file); they are on their own page, [`harness/powershell.md`](harness/powershell.md).

## Adding another harness

Add a section when you have used the harness here, and state what it confines, what shell it gives you, what it asks before running a command, where its settings live, and whether those settings can be committed.
Do not assume a behaviour because a different harness has it.
Give a harness its own `docs/harness/<tool>.md`, as DeepSeek Harness has, when its section outgrows a screen.

## Where the settings live

| Harness | Settings | Ship with the checkout? |
| --- | --- | --- |
| DeepSeek Harness | `~/.dsh` on this host | no — host-local |
| Claude Code | [.claude/settings.json](../.claude/settings.json), `.claude/skills` (link to `.agents/skills/`) plus `~/.claude/settings.json` | repo files yes, user file no |
| Antigravity | [`.agents/environment.json`](../.agents/environment.json), [`.agents/skills/`](../.agents/skills/) plus `~/.gemini/antigravity` and cloud `/home/antigravity/env-setup.sh` | repo files yes, user files no |
| Codex | `~/.codex/config.toml` on this host | no — host-local |
| T3 Code | `~/.t3` on this host, plus the thread provider's own settings | no — host-local |
| opencode (headless) | [`tools/opencode/headless.json`](../tools/opencode/headless.json) via the wrapper ([`harness/opencode.md`](harness/opencode.md)), plus `~/.config/opencode` and `~/.local/share/opencode` | headless config yes, user files no |

A checkout cannot ship the DeepSeek Harness policy, so [`harness/deepseek.md`](harness/deepseek.md) and this page are the repository's record of what it should be.
