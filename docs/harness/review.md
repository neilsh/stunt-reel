# Review policy

Review and higher-tier refactor rules for every harness; routing, `Route:` lines and the rest of the repository policy live in [`harness.md`](../harness.md#policy-any-agent).

## Review

* One first review per PR, by the `Opus` [reviewer agent](../../.claude/agents/reviewer.md) at `medium` effort, whoever built it; it also takes re-reviews by default.
  This one-reviewer rule is provisional.
  _Source: [one-reviewer evidence and #160](../../work/2026-12/distill-harness/journal.md#2026-11-28-one-reviewer-rule-hydrogen-quota-and-codex-sandbox-observations)._
* A missing issue or plan requirement blocks unless the PR body has a `Waived:` line (Neil, 2026-12-08).
* A first review checks in one pass every item the changed text names in touched docs and README tables, and the PR body's counts, `Route:` and `Waived:` lines and links; it recomputes each quoted figure from its source and cites a primary source for each external factual claim.
* A re-review checks only the delta and regressions, reopening untouched context only for an obvious rule violation the first review missed.
* An ADR or research PR (its diff touches `docs/adr/` or `research/`) also gets a first review from Antigravity `Gemini Helium` (`medium`) when its quota allows, by the same instruction and verdict line with `Antigravity` as `<Reviewer>`.
  Antigravity's quota is shared with re-reviews, so a retro `Gemini Helium` re-review of an already-reviewed PR runs last, after every first review in the queue.
  _Source: [2026-11-28 quota runout](../../work/2026-12/distill-harness/journal.md#2026-11-28-one-reviewer-rule-hydrogen-quota-and-codex-sandbox-observations)._
* A *`heavy` reviewer* is the `heavy` model of an available harness in [`models.md`](models.md): on Claude Code, the `reviewer` agent dispatched at `high` effort, since its own default is `medium` effort rather than `high` (untested: no run has shown a per-dispatch `effort` overriding the agent's own; where it does not, use a general-purpose subagent with `model: opus` at `high`); elsewhere, an Antigravity or Codex worker.
  Only the refactor commit's review below and a reverted Haiku-built `light` PR ([`harness.md`](../harness.md#policy-any-agent)) call for one.
* A `light` PR's review brief carries the plan comment, since the review checks the diff against an exact plan.
* When a worker's last PR for an item merges, its thread sends the coordinator the next ready-for-agent issue in priority order, which starts within the [`claude-projects.md`](claude-projects.md#concurrency) cap (Neil, 2026-12-08).
* An in-scope nit whose fix changes under about 30 lines is fixed in the same PR, and only a larger or out-of-scope nit becomes a follow-up issue (Neil, 2026-12-08; [`pr-and-filing.md`](../../.agents/skills/running-unattended/pr-and-filing.md) step 2).
* Re-reviews prefer Antigravity when Gemini quota allows, otherwise the `reviewer` agent; they cover only what changed since the last reviewed commit and run once after every finding is fixed.
* A finding is a *body finding* when it is only about the PR body's wording or a figure there that has gone stale: mark it `body`, list the exact fix, and leave the verdict as the other findings make it.
  The author fixes it before arming, with no re-review and no confirmation (retro, 2026-12-23).
  A body claim about behaviour that is false, or a missing `Waived:`, `Route:`, `Fixes` line or `## Blind grades` entry, still blocks.
* Any other body-only fix at an unchanged SHA, or a wording-only fix that needs a comment (a rule 5 PR or one that changes the PR body), gets only a short confirmation comment (from the original reviewer session or a lightweight check), with no fresh worktree or `.venv`: at the same SHA, confirm the reviewed diff is unchanged and reread only the revised text; at a new wording-only SHA, read only the diff of that change from an existing `review-*` worktree (never the implementer's).
  The confirmation uses the same verdict-comment first line at the reviewed SHA, so the merge bar reads it; written to `build/scratch/review-<sha7>.md` and posted after the push when the reviewed commit is not the PR head.
  Fresh worktrees and full re-reviews are for commits where code, tests or substantive doc claims changed.
* Outside rule 5 PRs, a wording-only fix that needs no comment skips re-review by replying with the new text; the coordinator's own small fix ([`coordinator.md`](../../.agents/skills/running-unattended/coordinator.md#roles)) is re-reviewed at its SHA.
* On a PR whose diff touches a path rule 5 names, any fix, rebase or merge, wording-only included, is committed locally and re-reviewed at its SHA before the push (for a body-only or wording-only fix, the short confirmation above is that re-review), and a rebase or merge needs a fresh `clean` comment at the new head; for a conflict only in `research/MAP.md`, that re-review only confirms `mise run knowledge-map -- --check` and a diff showing only `main`'s files ([`pr-and-filing.md`](../../.agents/skills/running-unattended/pr-and-filing.md) step 1).

## A higher-tier first review also improves the code

Adopted so a cheaper builder's work gets the stronger model's refactors as well as its fixes.
_Source: [2026-11-27 adoption](../../work/2026-12/distill-harness/journal.md#2026-11-27-haiku-first-on-light-and-higher-tier-refactor-adoption)._

When the first review runs on a model a tier above the builder's (the `reviewer` agent's first review — `Opus` at `medium`, documented above `light` and `medium` builders in [`models.md`](models.md#notes) — of a PR built by `Haiku`, `Sonnet`, `Ember`, `SubQ Savant 1.5`, `DeepSeek Flash` or `dsh`, or `opencode-go/deepseek-v4.1-flash#high` over a `light` opencode builder, `Ember` or `SubQ Savant 1.5`; `Gemini Helium` at `medium` is `light`, so its review is never a tier above), it marks each item of its `Alternatives` section `apply`, for a refactor or improvement worth its cost on this PR, or `owner`, for one that needs Neil's choice or reaches past the diff.
After every finding is fixed, a fresh session on the reviewer's model applies the `apply` items from the review comment as one `refactor:` commit and sets the PR's `Route:` line, which stays `refactor: none` when no item is marked `apply` or every one is dropped; the reviewer itself still never edits the branch, and an item found wrong on contact is dropped with a reply on the PR saying why.
A review is same-tier unless its model is documented a tier above the builder's ([`models.md`](models.md)); where the relationship is not documented, treat it as equal.
A same-tier review, including a `DeepSeek Flash` review of another `DeepSeek Flash` builder, marks each alternative `owner` or leaves it unmarked, never `apply`.
A coordinator that receives an `apply` mark from a same-tier review ignores the mark, notes it as policy-blocked, dispatches no refactor worker and leaves `Route:` at `refactor: none`.
`owner` and unmarked alternatives are never sent to the PR's worker as fix requests; an obviously useful out-of-scope one may be filed as a new ticket, or proposed with its draft issue text for the coordinator to file.
The commit is *small* when it changes no behaviour (no output, test expectation, public signature, CLI flag or file path), touches neither `crates/stunt-core/src/contracts/` nor a path rule 5 names, and changes at most about 40 lines; renames, dead-code removal and calls to an existing helper usually are.
The refactor session judges *small* and states the changed-line count in its PR reply.
A small commit needs only the gate; any other gets a fresh review of that commit's diff by another agent before merge, the `reviewer` agent, or a `heavy` reviewer when it touches `crates/stunt-core/src/contracts/` or a rule 5 path, under the re-review rules above, so on a rule 5 PR it is reviewed at its SHA before the push.
Applied items are not findings: applying them never escalates a Haiku attempt and is not itself rework, though a later fix or revert of the refactor commit counts as rework like any other.
