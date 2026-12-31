# Agents and harnesses

This repository is worked by more than one agent harness — DeepSeek Harness, Claude Code, Antigravity and Codex today, some of them hosted in T3 Code, and whichever one the next contributor brings — as well as by people.
The policy below applies to all of them; host capability notes are dated on their linked pages and kept apart.
Nothing here is a fact about Stunt Island.

## Policy (any agent)

* **Gate, `mise run` and one-writer rule:** see [AGENTS.md](../AGENTS.md#working-economically); worktree placement and reaping are under [Worktrees](../AGENTS.md#worktrees).
* **Worktree-per-writer is opt-in** for at least two independent tickets (disjoint files, separately verifiable, no shared file).
  Each writer branches from the Lead's current `HEAD`, commits only on its own branch, and at most two writers plus the Lead work at once; the Lead integrates in the same session, in dependency order, with the full gate at the tip ([retro-hardening plan](../work/2026-10/retro-hardening/retro-hardening-2026-10-25.md)).
  Unattended runs use about two implementers the same way, each opening its own PR; dependent items start after their parent merges or stack and are armed after it.
* **Route implementers by `model-tier:` and `model-context:` labels, then by fit** ([`triage-labels.md`](agents/triage-labels.md#model-roles)); the labels advise, and a model Neil names wins.
  Models, starting efforts and `wide` caps live in [`harness/models.md`](harness/models.md).
  An issue goes to its tier's model on an available harness, and a `wide` one to a `wide` model (or the tier's model with long-context), except:
  * `light`, `wide` or not, goes first to Ember (`opencode-go/muse-ember-1.1`) through [opencode](harness/opencode.md) where available (with `opencode-go/subq-savant-1.5` as an untested `light`+`wide` option), else dsh; with neither, `light` + `wide` goes to `Haiku` if it fits in about 100K tokens, else `Sonnet` at `medium`.
  * `medium` goes first to DeepSeek Flash (`opencode-go/deepseek-v4.1-flash`) through opencode, else dsh, when its issue has a dsh-ready plan ([`loop-and-bounds.md`](../.agents/skills/running-unattended/loop-and-bounds.md#a-detailed-plan-before-dsh)); otherwise `Sonnet` at `medium` (**retest**: moved from `Opus` at `medium` on 2026-12-30), with no Haiku first attempt.
  * Neither opencode nor dsh takes `heavy`: a tier outranks dsh-first.
  * "dsh" anywhere in a brief, plan or routing rule means this route: opencode's `light` or `medium` model first, dsh `deepseek-flash` only where opencode is unavailable (Neil, 2026-12-18); for blind sheets, the `medium` model only ([graders](howto/blind-grade-open-models.md)).

  An issue with no tier, or two, routes as the tier its work fits ([label meanings](agents/triage-labels.md#model-roles)), so dsh takes it only where the spec is clear and needs no judgment over evidence (prefix-cache hit rate is not the test).
  Otherwise subagents use `inherit` and the same provider's `light` model only for simple bounded work (surveys, mapping tables, mechanical edits, grading against a calibrated rubric — never blind sheets on opencode's `light` model — and browser UI); never escalate above the session model or switch provider families outside this routing.
* **OpenCode Go models in unattended runs (Orca and T3) are paid-only:** never use `-free` variants ([`harness/models.md`](harness/models.md#notes) lists the soft model preferences; the paid-only rule and the `Opus` reviewer default stand).
* **Haiku first on `light`, then `Sonnet` at `medium`.**
  _Source: [2026-11-27 adoption](../work/2026-12/distill-harness/journal.md#2026-11-27-haiku-first-on-light-and-higher-tier-refactor-adoption); **retest**: redo target moved from `Opus` at `medium` to `Sonnet` at `medium` on 2026-12-30._
  A Haiku builder stops and reports instead of pushing on when the gate fails twice, the change needs a file or decision the plan does not name, or its context passes about 100K tokens (where Haiku's price jumps, [prices](harness/models.md#notes)).
  A stopped attempt, or a Haiku-built PR whose review finds more than wording, is redone from the plan by a fresh `Sonnet` session at `medium`, not patched; the redo's PR says `escalated: from Haiku (<reason>: <clause>)`, a `light` issue moves up to `medium` ([`loop-and-bounds.md`](../.agents/skills/running-unattended/loop-and-bounds.md) step 6), and an issue with an escalated Haiku attempt stays on `Sonnet` at `medium` or above on every later claim, whatever its tier says.
  `heavy` work gets no Haiku-first attempt (its hard part is the diagnosis, where a cheaper model's plausible wrong answer costs more than it saves), though its simple bounded steps may use `Haiku` subagents as above.
  Haiku-first on `medium` ended after passing its 30% escalation bar after 10 attempts (**retain**, historical); `light` stays Haiku-first, and a revert of a Haiku-built `light` PR for a fault review should have caught moves that tier's first review from the `reviewer` agent to a `heavy` reviewer.
  The unattended Shutdown summary tallies Haiku first attempts and escalations per tier ([`loop-and-bounds.md`](../.agents/skills/running-unattended/loop-and-bounds.md) Shutdown step 4); find stopped attempts in `Released claim:` comments (`Haiku stopped`) and escalated ones by `Route:`.
  _Source: [2026-12-01 ended `medium` trial](../work/2026-12/distill-harness/journal.md#2026-12-01-haiku-first-on-medium-ended-and-foreground-subagent-cost-readout)._
* **A PR body names its route** in one line ([`worker-brief.md`](../.agents/skills/running-unattended/worker-brief.md) step 6), `Route: built by <model> · <tier label or no tier> · escalated: no | from <model> (<reason>: <clause>) · refactor: none | small | reviewed`, where `<reason>` is `gate`, `unplanned`, `context` or `review` and `<clause>` says what was missing (repeating the stopped attempt's report; for `review`, the review comment URL), a model Neil named is followed by `(named)`, and `refactor:` is `small`, second-`reviewed`, or `none` (when no higher-tier refactor commit ran), so rework can be counted per tier and per reason from merged PRs.
  Rework rate = (escalated PRs + PRs needing a fix or revert within 14 days of merge) / PRs merged (14 days is this policy's window).
  * `built by` names the primary substantive implementation model whose code forms the merged base.
    The coordinator, committer, pusher or PR opener does not change it, nor do bounded review fixes.
    A full rewrite supersedes the base: the rewriting model becomes primary, with the stopped attempt kept in `escalated:`.
  * When severable substantive contributions from multiple models survive, the base builder is primary and each later model whose substantive implementation (code, tests or substantive doc claims) survives beyond bounded fixes is an additional builder.
    Name each in plain prose as a separate sentence (e.g. "Also substantively built by Ember (the parser tests).").
    Never write a second `Route:` line or put an additional builder inside `built by`; a discarded stopped attempt is not an additional builder (`escalated:` records it).
  * Builder participation tallies each distinct substantive implementation model once per PR (primary plus prose additional builders), so totals can exceed PRs merged without changing the rework-rate denominator or Haiku-first attempt tally.
  * Review is *bounded* when clean, a short confirmation (body-only at an unchanged SHA, or wording-only), or in-scope nits under about 30 lines with no output, behaviour, test-expectation, public-signature, CLI-flag or file-path change ([`harness/review.md`](harness/review.md) holds both the about-30-line nit rule and the separate refactor *small* test).
    Bounded review leaves `built by` unchanged, needs no separate credit, and does not change `refactor:`.
  * Review is *material* when findings bring code, test or substantive doc fixes beyond that bound, including behaviour or test-expectation changes.
    Credit it in plain prose as a separate sentence (e.g. "Material review by Opus: ...").
    Material review alone leaves `refactor:` unchanged (`none` unless a higher-tier refactor commit ran).
    A fresh session on the reviewer's model that authors a substantive fix or refactor commit is also an additional builder in prose, tallied once per PR; a non-authoring material reviewer gets only material-review credit.
  * Model names before the first `·` are free-form text (`python/scripts/pr_lint.py` accepts any non-`·` text); write the actual model (with variant/effort where useful, e.g. `dsh deepseek-flash`, `Opus`) and `(named)` when Neil named it.
    Do not write a role (`coordinator`, `worker`, `reviewer`) or a harness name alone when the model is known.
  * `note attribution:` is informational: when the last non-blank line does not match a Claude Code attribution footer, `pr_lint.py` prints `note attribution: ... not an attribution line`, never a failure (`python/stunt_reel/pr_body.py`), so another harness's normal template body shows it without failing; it is unrelated to `Route:` failures (which fail unless `--hand` is passed for Neil's own PR).
  * Filled examples:
    `Route: built by Ember · model-tier:medium · escalated: no · refactor: none` — worker-built; coordinator may commit, push and open the PR without changing `built by`.
    `Route: built by Opus · model-tier:heavy · escalated: no · refactor: none` — add a prose sentence such as "Also substantively built by Ember (the parser tests)." if another model authored surviving substantive implementation.
    `Route: built by dsh (deepseek-flash, high) (named) · model-tier:medium · escalated: no · refactor: none` — Neil named the model.
    `Route: built by Sonnet · model-tier:medium · escalated: from Haiku (unplanned: the plan names no test for a yawed camera) · refactor: none` — Haiku stopped; redo model is primary.
    `Route: built by dsh · model-tier:medium · escalated: no · refactor: small` — higher-tier small refactor commit applied.
    `Route: built by Sonnet · model-tier:medium · escalated: from Haiku (context: it reached the context limit) · refactor: reviewed` — escalation plus reviewed refactor commit (redo tier, since `heavy` gets no Haiku-first attempt).
    `Route: built by dsh · no tier · escalated: no · refactor: none` — no tier label; bounded review changes nothing, and material review is credited in prose with `refactor: none` unchanged unless a refactor commit ran.
* **`medium` effort on a `heavy` build is a trial** (**retain**: still `Opus` at `medium`) for the next unattended run: build one `heavy` issue with a verified plan on `Opus` at `medium` (`Opus` at `high` keeps the plan, `reviewer` agent reviews), and compare review rounds and cost with `Opus` at `high` (#1288 on `Opus`: about $10.5 at list price).
* **Review and higher-tier refactors** are in [`harness/review.md`](harness/review.md): one first review per PR by the `Opus` reviewer agent at `medium` effort (**retain**, provisional), `Waived:` for missing requirements, Antigravity `Gemini Helium` (`medium`) first review on ADR/research PRs when quota allows (**retest**: moved from `Gemini 4 Hydrogen` on 2026-12-30), `heavy` reviewer rules, under-30-line nit fixes in the same PR, short confirmation vs full re-review, rule 5 pre-push re-review, and higher-tier `apply`/`owner` refactor commits.
* **An unattended run has a coordinator and workers** ([`coordinator.md`](../.agents/skills/running-unattended/coordinator.md)): the coordinator runs on the session model, reads no diffs or issue bodies, logs transitions in `build/scratch/run-state.md`, and hands off past about 120k tokens (or at 200k without waiting for a break).
  Cloud handoffs wait for in-flight workers or pushed branches (rule 5 items only after review and push); anything else is released under Needs you.
  CodeRabbit reviews requested by a person are checked once at the 20-minute timeout.
* **A Claude implementer ends when its PR opens** (or at commit on rule 5 paths — the coordinator pushes after review — or past about 150k tokens; a spec or plan is reviewed before its commit); a fresh worker handles review fixes, while dsh workers may keep their session.
  Before requesting review, scan the diff for `AGENTS.md` § 3 rule 5 words and check every quoted figure against its source.
* **Prototypes stop once measured:** no PR polish, review or docs until chosen; parallel prototypes only for hard-to-undo decisions.
  Cost comparison (`ccusage`) is optional; quality guard is no merged PR needing a later fix or revert.
* **Subagent-driven development** (`superpowers:subagent-driven-development`) runs one fresh `reviewer`-agent review of the finished branch before the PR; a fix wave goes straight to the gate, and tasks are sized under about 150 turns.
* **Run subagents in the foreground** when the next step waits on the result; on Claude Code a background subagent was seen waking its lead twice (report then task notification), rereading full context for nothing, so background is for parallel work the lead carries on beside.
  _Source: [2026-12-01 wake-cost readout](../work/2026-12/distill-harness/journal.md#2026-12-01-haiku-first-on-medium-ended-and-foreground-subagent-cost-readout)._
* **A subagent leaves nothing running when it reports:** run the gate in the foreground where a verified long-running path exists, and stop any background job or monitor before reporting; where none is documented, run the scoped command or the harness's documented background mechanism ([Run the gate under a harness deadline](howto/run-the-gate-under-a-harness-deadline.md)).
  The 600 s figure for Claude Code is unverified as a maximum ([`harness/claude-code.md`](harness/claude-code.md)).
  _Source: [leftover monitors observation](../work/2026-12/distill-harness/journal.md#2026-12-19-leftover-monitors-observation-date-of-578-not-stated-in-source)._
* **Approvals the user need not give:**
  * A fresh subagent reviews each spec or plan and the author revises it before presenting it.
  * A [startable](agents/issue-tracker.md#conventions) `status:ready-for-agent` issue goes straight to a plan or implementation; brainstorming is for the rest.
  * A tentative plan for a `model-tier:light` or small issue skips `status:plan-review` once a fresh review finds no open decision; medium and larger plans still wait for Neil (Neil, 2026-12-08).
  * Changes to `.github/workflows/`, `manifests/`, `python/stunt_reel/cloud_assets.py` and `.claude/cloud-setup.sh` merge on green CI and a clean reviewer verdict with no code-owner approval (`CODEOWNERS` only requests review; `main` ruleset requires none; Neil, 2026-12-14).
* **A `light` or `medium` plan ends with a `## Implementer brief (dsh-ready)` section** (Neil, 2026-12-09) at the detail of [`loop-and-bounds.md`](../.agents/skills/running-unattended/loop-and-bounds.md#a-detailed-plan-before-dsh), each step marked `dsh` or `Claude, not dsh` with a one-line reason, or `Claude, open: <choice>` (owner choices go to `status:plan-review`).
  The brief does not change the issue's tier.
* **A Claude Project** (coordinator plus one thread per issue) follows [`harness/claude-projects.md`](harness/claude-projects.md).
* No harness enforces any of this: the mise tasks and `gate.py` enforce the gate, and the rest is reviewed.

## DeepSeek Harness

Host observations and policy record are on [`harness/deepseek.md`](harness/deepseek.md).

## Claude Code

Host observations and `.claude/settings.json` (including Desktop Auto-fix and isolated subagents) are on [`harness/claude-code.md`](harness/claude-code.md).
Windows Low-integrity labels and ACL failures are in [Windows ACL and integrity labels](windows-acl.md#a-low-integrity-checkout-or-shared-cache).

## Antigravity

Local and cloud-VM notes live on [`harness/antigravity.md`](harness/antigravity.md).

## Codex

Routed by [`harness/models.md`](harness/models.md); settings live in `~/.codex/config.toml`; what it asks beyond the network retry below is not yet observed here.
In one `local-windows` triage session, commands ran via `powershell.exe -Command "…"` without `-NoProfile` ([Windows PowerShell 5.1](harness/powershell.md)), and `gh repo view` and `gh api` failed with `connectex … forbidden by its access permissions` before `gh api` succeeded 9 s later, presumably after network approval; that reads as the sandbox rather than a GraphQL refusal — retry with network approval, since local `gh` speaks GraphQL.
_Source: [2026-11-28 Codex observation](../work/2026-12/distill-harness/journal.md#2026-11-28-one-reviewer-rule-hydrogen-quota-and-codex-sandbox-observations)._

## T3 Code

Host observations (modes, worktrees, sibling launches, provider options and tool surface) are on [`harness/t3-code.md`](harness/t3-code.md).

## Windows PowerShell 5.1

PowerShell 5.1 pitfalls (encoding, `;` for `&&`, quoting, bodies from files) are on [`harness/powershell.md`](harness/powershell.md).

## Adding another harness

Add a section when you have used the harness here: state what it confines, its shell, what it asks before running a command, where its settings live, and whether they can be committed.
Do not assume behaviour from another harness; give it a `docs/harness/<tool>.md` when its section outgrows a screen.

## Where the settings live

| Harness | Settings | Ship with the checkout? |
| --- | --- | --- |
| DeepSeek Harness | `~/.dsh` on this host | no — host-local |
| Claude Code | [`.claude/settings.json`](../.claude/settings.json), `.claude/skills` (link to `.agents/skills/`), `~/.claude/settings.json` | repo files yes, user file no |
| Antigravity | [`.agents/environment.json`](../.agents/environment.json), [`.agents/skills/`](../.agents/skills/), `~/.gemini/antigravity`, cloud `/home/antigravity/env-setup.sh` | repo files yes, user files no |
| Codex | `~/.codex/config.toml` on this host | no — host-local |
| T3 Code | `~/.t3` on this host, plus thread provider settings | no — host-local |
| opencode (headless) | [`tools/opencode/headless.json`](../tools/opencode/headless.json) via wrapper ([`harness/opencode.md`](harness/opencode.md)), `~/.config/opencode`, `~/.local/share/opencode` | headless config yes, user files no |

A checkout cannot ship the DeepSeek Harness policy, so [`harness/deepseek.md`](harness/deepseek.md) and this page record what it should be.
