# Clearing `status:plan-review`

How to clear a batch of [`status:plan-review`](triage-labels.md#state-roles) issues with the maintainer, and the rules that make parallel sessions agree.
Tracker operations are in [issue-tracker.md](issue-tracker.md); label meanings are in [triage-labels.md](triage-labels.md).
T3 launch settings and harness limits live in [`docs/harness.md`](../harness.md) and [`docs/harness/deepseek.md`](../harness/deepseek.md), not here.

## Before starting

Run `mise run labels -- audit` to see label drift before moving anything.
Read the tracker's open issues and build the roster from the live tracker, not from a summary.

When the workflow is new, or a cluster has an unfamiliar shape, run a pilot session first and review its packets before launching the rest.
Choose one owner per issue: a multi-area issue belongs to one session, and other sessions cross-reference it.
Partition by workload, not only by `area:` label: a repetitive cluster (such as the `#2095` row-fixes) gets one pattern-batch session and a thin tail gets merged into one session.

Use one orchestrator per batch, with read-only explorers (Ember or another model the maintainer names) verifying each issue.
The maintainer names the orchestrator and explorer models; record any substitution when the named provider is unavailable.
Every session stays read-only until the maintainer approves a specific move in that session, then applies only that approved move.
Use a pattern batch only after the maintainer approves the pattern once; a deviating issue returns for an individual decision.

## Daily digest
* *Cadence*: once a day, a digest thread started by the coordinator from a scheduled trigger at a fixed morning time in the maintainer's time zone builds the roster from the live tracker (`status:plan-review` issues, plus `status:needs-plan` issues as titles and labels only) and posts one card per cluster in the project chat via the coordinator.
* *Clustering*: the `model-tier:light` + `model-context:wide` role in [`models.md`](../harness/models.md) (today `opencode-go/muse-ember-1.1` through opencode, dsh `deepseek-flash` as fallback) reads each `status:plan-review` issue's body and comments, and each `status:needs-plan` issue's title, labels and parent link only, and proposes clusters of at most five related issues (shared code path, note, parent tracker or `area:`).
  The "partition by workload" rule above still applies, so a repetitive family is one cluster.
  Bodies and comments of `needs-plan` issues stay out of the input: with them the full roster ran about 1 MB (about 250K tokens), past the point where Haiku's price steps up (see [`models.md`](../harness/models.md)), and clustering needs only titles, labels and parent links.
  Check `bash tools/opencode/setup.sh --smoke`, then `command -v dsh`.
  If both are unavailable or fail (rate limit, bad JSON), fall back to Haiku when the clustering input fits about 100K tokens, else Opus at medium, and say which ran in the digest's report.
  A thread without dsh may run `CLAUDE_CODE_REMOTE=true mise run cloud-session-start` once; if that prints `dsh unavailable`, do not retry (the install is tracked in [#2597](https://github.com/neilsh/stunt-reel/issues/2597)).
* *Grouping check*: before dispatching, the digest thread checks the proposal against labels and parent links: no cluster over five, no issue in two clusters, each cluster's `area:` set sensible, blockers and sub-issue parents kept together.
  It fixes the grouping itself and does not ask the maintainer about it.
* *Stale-path pre-check*: before a cluster's subagent verifies an issue, the digest thread greps each plan's cited paths against `origin/main` and flags any that no longer exist, so the subagent starts from a short list of dead citations.
  The pack and recipe renames ([#2638](https://github.com/neilsh/stunt-reel/issues/2638), [#2657](https://github.com/neilsh/stunt-reel/issues/2657)) left plans citing removed or moved files such as `data/open/packs/parts.toml` and `templates/tree.rs` (now `recipes/tree/mod.rs`): in the test-fire, 9 of 12 `plan-review` issues had stale paths or unfolded amendments.
  A flagged plan is verified against the renamed paths or sent to `status:needs-plan`, not approved as written.
* *Per-cluster subagent*: one reviewer or planner subagent per cluster, at the highest `model-tier:` among its `status:plan-review` issues (`light` < `medium` < `heavy`, per [triage-labels.md Model roles](triage-labels.md#model-roles); `needs-plan` issues carry no tier, and a cluster with none routes as the tier its work fits), on a `wide` model if any issue has `model-context:wide`, so shared code and notes are read once.
  A model the maintainer names overrides this default.
  A `light` cluster routes to Ember; a `medium` one to Flash only with a dsh-ready plan, else Opus at `medium` ([harness.md](../harness.md), model routing).
  Subagents run in the foreground, in parallel across clusters, and stay read-only until the maintainer approves a move; a `needs-plan` issue's plan comment is the one planner action carved out of that.
  Each issue still gets its own packet from [Per-issue verification](#per-issue-verification).
* *Opus check*: before a cluster's card posts, a fresh `Opus` reviewer (not the cluster's subagent) checks its packets and recommended picks, and the digest thread fixes what it finds.
* *Card*: one card per cluster with a recommended pick per issue.
  In cards and replies, refer to an option by its label, never by its number.
  `request_decision` takes one question and 2-4 options (label up to 40 bytes, consequence up to 200 bytes), so a cluster of several issues does not get one question per issue.
  Make each option a bundle: the label names the bundle (for example `2592 ready; rest needs-plan (rec.)`) and the consequence lists the pick for each issue in it, with the recommended bundle first.
  Add an option that lets the maintainer split one issue out, and a decision reserved to the maintainer is named as such in its consequence.
  Use `post_widget` instead when it lists a card type that takes one pick per issue, and in that case the cards carry the same picks.
  Items under "Reserved to the maintainer" are marked as the maintainer's call.
  Each issue stays individually approvable, so a move is applied only after the maintainer answers for that issue.
* *Folding amendments*: a cluster subagent stays read-only until a move is approved, so a pick of "fold, review, then ready" is not one step.
  After the maintainer approves it, the digest thread (or a planner it starts, at the issue's tier) folds the unfolded amendments into a revised `## Tentative plan` comment, a fresh-context reviewer checks that plan, and only then does the thread move the issue to `status:ready-for-agent` ([Amendment-only plans](#amendment-only-plans)).
  The card's consequence says this, so "ready" never reads as immediate.
* *Dedupe*: an issue whose card is unanswered is carried into the next digest with its recommendation re-verified, not posted as a new question; an issue that changed state since is dropped.
* *Size*: no card cap; a roster over about 30 issues splits by `area:` across two days.
* *Waiting on you*: the digest adds a short "Waiting on you" section listing only sample PRs awaiting a go and clean-reviewed PRs with auto-merge unset; issues at `status:plan-review` stay off it.
  The coordinator, or whoever else records a go or change request on a sample, relays it as [Three sample rows first](../open-models/README.md#three-sample-rows-first) says.

## Per-issue verification

Each packet opens with a one-line "What this ticket entails" summary, then the verification verdict, open decisions, and the recommended move.
Leave room for the maintainer to reframe the outcome, such as turning a ticket into a pilot or asking about current practice.

Verify against `origin/main` and the live tracker:

- Cited paths and lines still exist and say what the plan claims; read each cited line before citing it.
- Paths the plan touches have not changed materially since the plan's date; age alone does not invalidate a plan.
- Blockers and prerequisites named in the body or plan are still open or closed as assumed; replace stale blocker text in the body when moving an issue.
- Parent and tracker context is current.
- Quoted counts and populations match their source (for example a committed catalogue or census).
- Evidence links actually resolve on GitHub; a waived or project-thread-only evidence item is named as such.
- Labels are canonical; report off-catalog labels with their proposed canonical replacement instead of silently swapping them.
- Comments after the plan text are either folded into the operative plan or recorded as unfurled amendments.
- Numeric and acceptance values are independently recomputed by the orchestrator or a second model before they enter a folded plan.

Before a move, decide every choice the plan leaves open: scope cuts, lever choice, multi-PR splits, tier changes, or parking.
Present those choices to the maintainer with a recommendation; never bundle unapproved moves.

## Amendment-only plans

A plan whose later `## Plan review amendments` or `## Confirmed maintainer decision` comments were never folded into its plan text is not ready-for-agent.
Before sending it back to `status:needs-plan`, have an explorer test whether the amendments fold into the plan text straightforwardly.
When they do, fold them into a revised plan, get a fresh-context review of that plan, apply the review findings, and then move the issue to `status:ready-for-agent` if no maintainer decision remains.
When the fold is not straightforward, or still leaves a scope or design choice, move the issue to `status:needs-plan` for a folded rewrite.
An issue with no `## Tentative plan` comment follows the same test: use its parent plan or decision comments when they form an actionable plan, otherwise `status:needs-plan`.
An individual review finding, including a wrong recomputed number, does not count as approval: apply the fix and recheck before posting.

## Exits and labels

Use the normal exits in [triage-labels.md](triage-labels.md#state-roles):

- `status:ready-for-agent`: the plan is approved; set a `priority:` when approving (default `p2` or `p3` by tier), and never leave a newly approved issue unprioritized.
- `status:needs-plan`: the plan needs a folded rewrite or more investigation.
- `status:needs-info`: a fact only the maintainer or owner can supply.
- Park with `priority:deferred`: `priority:deferred` is not a state label, so an open leaf keeps exactly one `status:` label (use `status:needs-triage` when no approved plan exists).
- Close the issue when already implemented ("completed"), rejected ("not planned"), or a duplicate ("duplicate", linking the original); include the reason.

Every move gets a comment whose first line is exactly:

```text
> *This was generated by AI during triage.*
```

The comment states the reason, the decisions the maintainer made, the label changes, and any link to a follow-up.
Apply the label changes after posting the comment, and verify an open leaf issue has exactly one `status:` label.
An open leaf issue (not a parent and not `type:tracking`) carries exactly one `status:` label; a non-tracking parent carries zero or one `status:` label; a `type:tracking` parent carries only `type:tracking` and an optional `priority:` (or `priority:deferred`).
Remove `model-tier:` and `model-context:` labels when moving an issue to `status:needs-triage`, `status:needs-info`, or `status:needs-plan`; the planner sets them with the new plan.
Never silently keep an off-catalog label: propose the canonical replacement in the comment and remove it only when the replacement carries the same meaning or the maintainer approves.

Reserved to the maintainer: multi-PR splits and filing sub-issues, `type:fidelity` repins, `env:` routing changes, model-tier upgrades not already named by the plan, ADR changes, and "not planned" closes.
If a session's issue touches a reserved decision, record the maintainer's call; do not infer it.

## Sibling sessions and reconciliation

Sessions launched with `t3_thread_launch` are top-level T3 threads, not parent-linked children, so the launcher gets no completion notification.
Give each session its roster, its ownership boundaries, and a pointer to this document; keep launch settings in the harness docs.
Each session ends with a completion report in its own thread: every moved issue, final labels, comment links, and open decisions.
The coordinating session or maintainer reconciles those reports against the live tracker with `t3_thread_read` and the tracker query, and follows up any session left mid-flight.
Do not rely on `t3_thread_send` between sessions whose permission modes differ; a lower-mode session's send to a higher-mode parent is refused, so post the report in the session thread and let the parent read it.
