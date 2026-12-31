# PR review, merge bar, and filing issues

Part of the [`running-unattended`](SKILL.md) skill.

## Bringing a PR to mergeable and Merge bar

1. **Merge** `origin/main` (or the stack parent) into the branch before its first review, and after a review only as below, resolving any conflicts.
   Merge rather than rebase, since a force-push may be refused in auto mode and the squash merge keeps `main` linear anyway; a worker does it, since the coordinator reads no diff.
   The worker makes a design choice only when it is cheap or one option is clearly better, and records it in the PR body; otherwise it reports, and the coordinator hands the PR to a human (`status:ready-for-human`).
   An open-model PR's worker runs the blind grade ([how-to](../../../docs/howto/blind-grade-open-models.md)) and writes its `## Blind grades` section before step 2's review (a new family's three-row sample takes one cheaper grade and then a fresh Opus critique before Neil sees it, [§ Three sample rows first](../../../docs/open-models/README.md#three-sample-rows-first)); the coordinator does not.
   Then push, with one exception.
   A *rule 5 PR* is one whose diff touches a path [`AGENTS.md` § Committing](../../../AGENTS.md#committing) rule 5 names.
   Its first commit and every later fix or merge is committed locally and not pushed until step 2 has reviewed it at its local SHA; you then push it unchanged and, for the first push, open the PR.
   At a run's deadline or local disk stop, a `chore: wip` commit is the exception: it is pushed unreviewed as a **draft** PR, whose handoff comment starts `unreviewed: rule 5 review pending` ([`loop-and-bounds.md`](loop-and-bounds.md#clock-and-disk-space)), and the merge bar's `clean` review at `HEAD` still keeps it from merging.
   A merge changes the SHA, so it needs a fresh `clean` comment at the new head; for a merge commit whose tree equals an already-reviewed tree, the re-review only confirms that identity (`git diff <reviewed> <merge>` is empty).
   Bring the branch up to date by merging `origin/main` (no step needs a force-push) once, just before dispatching the first review and not repeatedly while drafting, and push as soon as it is `clean`.
   Once a PR has been reviewed, merge into it again only when it conflicts, or a required check fails for something `main` already fixes: the `main` ruleset does not require an up-to-date branch, and each merge costs a new verdict (retro, 2026-12-22).
   A conflict only in `research/MAP.md` takes either side, then `mise run knowledge-map -- --write`; the re-review at the new head then only confirms that `mise run knowledge-map -- --check` passes and that the diff against the reviewed commit shows only `main`'s files, and posts its `clean` comment (an owner-approved relaxation of rule 5 for that generated file alone).
   Any other PR pushes now: confirm local `HEAD` matches `origin/<branch>` before starting step 2.
   A work spec or plan (`spec.md`, `plan.md`, `spec-<topic>.md` or `plan-<topic>.md`) is different: its fresh review reads the uncommitted diff, in the implementer's own worktree, by a subagent the implementer dispatches there; the commit carries the `Fresh-review:` trailer ([`development.md`](../../../docs/development.md#commit-messages)), and rule 5 does not hold it back from a push.
   Before pushing any PR, run `mise run pr-lint -- build/scratch/<name>.md` in the implementer's checkout on the PR's body file and fix every failure it names: a changed `research/parity/expected/<class>.toml` whose `crates` pin is not `git rev-parse HEAD:crates` (or a `crates/` with uncommitted changes), a `YYYY-MM-DD` it adds under `work/`, `research/` or `docs/` that is later than the local day, a journal heading before its issue folder's `started` date, a body with no `Fixes`, `Closes` or `Part of #N` line, a body naming a local path (a Windows drive path, a UNC path or a home-directory path such as `/Users/`) anywhere outside a URL, or a body with no prose `Route:` line whose `model-tier`, `escalated` (an escalation says `from <model> (<reason>: <clause>)`), `(named)` mark and `refactor` values are the ones [`harness.md`](../../../docs/harness.md) gives, where an agent never passes the `--hand` flag that notes a route failure on Neil's own PR; a missing attribution line is only a `note attribution:` line, since the footer records who wrote the PR.
   A `note budget:` line names a doc the branch grows past its size budget, or a long `summary:`: put the finding in its subject's note or shorten the summary, or say in the body why the file grows.
   The lint reads the working tree, not the PR, so the coordinator does not run it: `mise run merge-bar` reports the body's `Fixes`, `Closes` or `Part of` line as its own `body` condition and the attribution line as a note; CI runs the pin and date checks on every pull request (`pytest -m docs`), on GitHub's merge commit: pins against the PR head's `crates` tree, dates against the runner's UTC day.
2. **Fresh-context review:** dispatch the `Opus` [`reviewer`](../../../.claude/agents/reviewer.md) agent at `medium` effort for the first review of every PR, and by default for re-reviews.
   An ADR or research PR (diff under `docs/adr/` or `research/`) also gets a first review from Antigravity `Gemini Helium` (`medium`) when its quota allows, with `Antigravity` as `<Reviewer>`; retro `Gemini Helium` re-reviews run last, never before first reviews.
   The one-reviewer rule is provisional ([`harness/review.md`](../../../docs/harness/review.md#review)).
   A `light` PR's brief carries the issue's plan comment.
   Have the reviewer review the diff against the merge base for `AGENTS.md` standards and `docs/SPEC.md` compliance (plus `AGENTS.md` Committing rule 5 when the diff touches a path it names).
   Each review gets its own detached worktree, made with `mise run review-worktree -- <PR number | SHA>` (a PR number fetches the PR's head from origin; a SHA is the commit the implementer reported, taken from this repository when it is there, an unpushed one from any worktree included, else a full 40-character SHA fetched from origin); it creates `.claude/worktrees/review-<PR or sha7>` in the primary checkout from any checkout or worktree, never a path relative to your own workspace, adds a suffix (`review-977b`) to a name taken, and prints the absolute path as its last line, which the reviewer's brief names; settings deny `git worktree remove`, so only `mise run reap -- --reviews` lists it and, with `--yes` when reap runs under its free-space bar, removes it once nothing under it or in its git dir has changed for one hour.
   Once the verdict is posted, the reviewer runs `mise run clean -- --yes` from that worktree: it removes `target/`, `build/` and the tool caches, never the checkout, and skips links to the data root (36 review worktrees held 5.7 GB on 2026-11-28, 2.5 to 3 GB of it `target/`).
   A verdict left as `build/scratch/review-<sha7>.md` stays unposted until the coordinator posts it, so that reviewer skips the clean and `reap` removes the worktree later.
   Never run `git checkout` or `git switch` in the implementer's checkout; if your working directory is not a `review-*` worktree, create one first.
   In a cloud session every reviewer brief starts by telling the reviewer to read [`cloud.md`](../working-in-an-environment/cloud.md), except a brief for the `reviewer` agent, which carries the cloud commands it needs.
   Before asking, the implementer scans its own diff for rule 5's over-broad words and checks every quoted figure against its source.
   Every other reviewer brief, whatever the reviewer (Claude subagent, Orca worker or T3 child), ends with this instruction, copied into the brief word for word; the `reviewer` agent's own file already holds it and this template, so its brief names only the PR or SHA, the base (`main` or the stack parent), whether it is a re-review and if so the last-reviewed SHA, and for a `light` PR the plan comment:

   > Post your verdict as a PR comment with `gh pr comment <n> --body-file build/scratch/review-<n>.md` (cloud: `gh api -X POST repos/{owner}/{repo}/issues/<n>/comments -F body=@build/scratch/review-<n>.md`), clean included; if the reviewed commit is not the PR's head (no PR yet, or an unpushed rule 5 fix or merge), post nothing: write the comment, first line included, to `build/scratch/review-<sha7>.md` in your own review worktree (`<sha7>` is the reviewed commit's 7-character SHA) and reply with that file's absolute path.
   > Its first line is exactly `<Reviewer> review at <7-char head SHA>: clean` or `<Reviewer> review at <7-char head SHA>: needs changes`, with no `:` in `<Reviewer>`; then your findings (`file:line — problem — fix`, marked `blocking`, `nit` or `body`), or "no findings" plus what you checked (files read, gates and commands run) and what you could not verify.
   > On a first review, check in one pass every item the changed text names in touched docs and README tables, and the PR body's counts, `Route:` and `Waived:` lines and links; recompute each quoted figure from its source and cite a primary source for each external factual claim.
   > On a re-review, check only the delta and regressions; reopen untouched context only for an obvious rule violation the first review missed.
   > A finding is a defect against a documented rule (`AGENTS.md`, `docs/SPEC.md` or the issue's or plan's requirements); anything else is at most an alternative, never a defect.
   > Each requirement of the linked issue and plan is listed `met`, `waived` (with a PR-body line `Waived: <requirement> — <why>`) or `missing`, and a `missing` one is blocking.
   > On a first review you may add an optional `Alternatives (non-blocking)` section after the verdict and findings: at most 3 items, each one or two lines naming the alternative, what it would gain and what it would cost, drawn only from what the review already read, with no extra exploration; omit it when nothing is worth saying, the default, and a re-review adds none.
   > When your model is documented a tier above the builder's ([`models.md`](../../../docs/harness/models.md)), mark each alternative `apply` or `owner` by its rule (A higher-tier first review also improves the code); otherwise your review is same-tier, so mark each alternative `owner` or leave it unmarked, never `apply`, and you never edit the branch yourself.
   > Alternatives never change the verdict, never appear on the first line, and are never sent to the PR's worker as fix requests; an obviously useful out-of-scope alternative may be filed as a new ticket or proposed with its draft issue text for the coordinator to file.
   > When asked for a short confirmation of a body-only fix at an unchanged SHA or a wording-only fix, reuse your existing `review-*` worktree (never the implementer's) or a lightweight check without a fresh worktree or `.venv`: at the same SHA, verify the reviewed diff is unchanged and reread only the revised text; at a new wording-only SHA, read only `git diff <last-reviewed SHA>..HEAD`.
   > A short confirmation still uses the verdict comment's exact first line at the reviewed SHA, so the merge bar reads it: post it, or write `build/scratch/review-<sha7>.md` when the reviewed commit is not the PR's head.
   > The verdict is `needs changes` when any finding is `blocking` or a `nit` that must be fixed before merge, else `clean`.
   > A finding is a *body finding* when it is only about the PR body's wording or a figure there that has gone stale: mark it `body`, list the exact fix, and leave the verdict as the other findings make it.
   > A body claim about behaviour that is false, or a missing `Waived:`, `Route:`, `Fixes` line or `## Blind grades` entry, is not a body finding and still blocks.
   > An in-scope `nit` whose fix changes under about 30 lines must be fixed before merge; only a larger or out-of-scope one is filed as a follow-up issue.
   > Reply with the comment's URL, or with the file's absolute path when you could not post, plus `alternatives: N` (with `apply: M` when any is marked `apply`) when the comment lists any, and the URL or draft of any follow-up ticket you filed or proposed.

   **Review-comment template.**
   The comment's first line is exactly `<Reviewer> review at <head SHA>: <verdict>`, then your findings or verification summary:
   - `<Reviewer>` is the reviewer's own name, with no `:` in it: `Opus`, `Sonnet`, `Antigravity`, `Codex`, or the worker's agent name.
   - `<head SHA>` is the 7-character short SHA printed by `gh pr view <n> --json headRefOid --jq '.headRefOid[0:7]'` (cloud: `gh api repos/{owner}/{repo}/pulls/<n> --jq '.head.sha[0:7]'`), read when you start reviewing and again before you post; confirm local `HEAD` matches it and review the diff of that commit against `origin/main` (or the stack parent).
     If it changed, review the new head.
     When the reviewed commit is not the PR's head (no PR yet, or an unpushed rule 5 fix or merge), there is no head to match: it is the reviewed commit's `git rev-parse --short=7 HEAD`.
   - `<verdict>` is `clean` or `needs changes`, by the verdict rule in the instruction above.
   - **Body lines:** each finding gives `file:line — problem — fix` with severity (`blocking`, `nit` or `body`); a `clean` verdict states `No findings` or lists its `body` findings, then what was checked (files, gates, commands), and anything you could not verify.
   - **Alternatives (optional):** a first review may append `Alternatives (non-blocking)` after the verdict and findings: at most 3 items, each one or two lines naming the alternative, what it would gain and what it would cost, drawn only from what the review already read; omit it when nothing is worth saying, the default.
     A finding is a defect against a documented rule (`AGENTS.md`, `docs/SPEC.md` or the issue's or plan's requirements); anything else is at most an alternative, never a defect.
     A `Requirements` list (`met`, `waived` or `missing`, one line per requirement) follows the findings in both verdicts.
     Only a review on a model documented a tier above the builder's ends each item `apply` or `owner`; a same-tier review, including `DeepSeek Flash` over another `DeepSeek Flash` builder, ends each item `owner` or leaves it unmarked, never `apply`.
     Alternatives never change the verdict, never appear on the first line, and are never sent to the PR's worker as fix requests.
     An obviously useful out-of-scope alternative may be filed as a new ticket or proposed with its draft issue text for the coordinator to file.

   ```
   Opus review at 0123456: needs changes
   - crates/x/src/y.rs:42 — doc says "all", but the test covers one case — test both variants (blocking).
   ```

   ```
   Opus review at 0123456: clean
   No findings. Checked diff against origin/main and `mise run check` (4/4); could not verify capture offsets (no data root).
   Alternatives (non-blocking)
   - Call the existing `read_at` helper instead of the new loop — removes 20 lines and their bounds checks — loses the batching the loop adds — owner.
   ```

   A reviewer that cannot post (the reviewed commit is not the PR's head: no PR yet, or an unpushed rule 5 fix or merge) replies with the absolute path of its `build/scratch/review-<sha7>.md`.
   For a `needs changes` verdict, give that path to the worker that makes the fixes, which reads the file itself; the coordinator opens it only for its first line.
   Push the commit as reviewed (step 1), with no amend and no rebase (if one is needed, review again), open the PR if it is the first push, then post the file unchanged with `gh pr comment <n> --body-file <path>` (cloud: `gh api -X POST repos/{owner}/{repo}/issues/<n>/comments -F body=@<path>`): the pushed head is the reviewed SHA, so the comment's first line stays true.
   A re-review covers only what changed since the last reviewed commit, checks regressions, runs once after every finding is fixed, and prefers Antigravity when Gemini quota allows, otherwise the `Opus` [`reviewer`](../../../.claude/agents/reviewer.md) agent; outside rule 5 PRs, a wording-only fix that needs no comment skips re-review by replying with the new text, and the coordinator's own small fix ([`coordinator.md`](coordinator.md#roles)) is re-reviewed at its SHA and, on a rule 5 PR, stays unpushed until then.
   The author fixes every `body` finding before arming, with no re-review and no confirmation comment (retro, 2026-12-23).
   Any other body-only fix at an unchanged SHA, or a wording-only fix that needs a comment (a rule 5 PR or one that changes the PR body), gets only a short confirmation comment (from the original reviewer session or a lightweight check), with no fresh review worktree or `.venv`: at the same SHA, confirm the reviewed diff is unchanged and reread only the revised text; at a new wording-only SHA, read only `git diff <last-reviewed SHA>..HEAD` from an existing `review-*` worktree (never the implementer's).
   The confirmation still uses the verdict comment's exact first line at the reviewed SHA, so the merge bar reads it, and is written to `build/scratch/review-<sha7>.md` and posted after the push when the reviewed commit is not the PR head; on a rule 5 PR it is the re-review at its local SHA before the push.
   Fresh worktrees and full re-reviews are for commits where code, tests or substantive doc claims changed.
   The coordinator may apply an exact reviewer-supplied wording fix of a few lines before asking for that confirmation.
   A fix to any other PR is pushed first and its re-review posts a comment at the new head; the merge bar reads only comments at the current head.
   Fix an in-scope nit whose fix changes under about 30 lines in the same PR: add it to the running fix round, or open one (Neil, 2026-12-08).
   File a follow-up issue only for a larger or out-of-scope nit (on 2026-11-28 three nits became follow-up issues instead).
3. **Triage threads:** CodeRabbit no longer reviews automatically, so do not wait for it.
   The coordinator runs `mise run pr-threads -- <n>` ([`issue-tracker.md`](../../../docs/agents/issue-tracker.md#review-threads-on-a-pull-request)) for the count of open threads and review-body findings ("Outside diff" and "Additional comments"); when any exist, a worker reads them and triages every finding (`receiving-code-review`):
   - **Real and in scope:** fix it.
   - **Real and out of scope:** file an issue and reply with the link.
   - **Wrong:** reply with the evidence.
     Reply and resolve inline review threads with `mise run pr-threads -- <n> --reply <id> --resolve <id> --body-file <path>`.
     Answer review-body findings — "Outside diff" and "Additional comments" (which have no thread ID) — with `gh pr comment <n> --body-file <path>` (cloud: `gh api -X POST repos/{owner}/{repo}/issues/<n>/comments -F body=@<path>`).
4. **CodeRabbit on request:** If a person's `@coderabbitai review` was posted after the latest push, schedule one check for 20 minutes after the request ([`coordinator.md`](coordinator.md#coderabbit-one-scheduled-check)); do not poll or `sleep`.
   At the check, a completed review goes to step 3; if there is none, or its status says rate-limited or paused, note that in a PR comment and proceed.
   A push after a review does not get a new one unless a person asks again; do not wait for it.
5. **Merge bar:** Arm squash auto-merge (`gh pr merge <n> --squash --auto`) on a PR based on `main` only when all of these hold.
   Never arm a PR that touches `crates/` or `tests/`: arming leaves a gap in which `main` can move.
   Once these hold and CI is green, merge it at once at the reviewed head (`gh pr merge <n> --squash --match-head-commit <sha>`).
   Leave out `--delete-branch`: on a PR that merges at once it also deletes the local worktree holding the branch, and the repo deletes the remote branch on merge anyway.
   GitHub then merges once the `main` ruleset's required checks pass and every review thread is resolved, but it reads neither the review comment nor review-body findings, so arm last, and disarm (`gh pr merge <n> --disable-auto`) before pushing a fix.
   No go-ahead from Neil is needed for this merge once CI is green and the review is clean (his standing rule, 2026-12-09 retro).
   A docs-only PR, `docs(distill)` included, is armed the moment its reviewer's `clean` comment at `HEAD` is posted and `mise run merge-bar` passes, never before the review (the order above holds); it does not wait for a person.
   If a merge or an arm is refused, post a merge decision card to Neil at once, naming the merge and its target, without routing it through the coordinator first.
   After arming, check the PR once, 30 minutes after its checks go green: if it is still open, re-run this bar and, when it still passes, merge it now at the reviewed head (cloud: the Merge now route in [`cloud.md`](../working-in-an-environment/cloud.md#github-rest-only)), since auto-merge has sat for hours with green CI (PRs 2175 and 2143).
   A stacked PR's base has no ruleset, so arming it would merge it into its parent without CI: arm it only once its parent has merged and GitHub has retargeted it to `main`.
   After a merge, the thread may resolve once the checks the `main` ruleset requires have passed on the merge commit.
   Slower non-required checks, such as the coverage report, may still be running.
   The thread still fixes anything its merge broke if it learns of it.
   When `main` is red, the thread whose merge commit has the first failing run owns the fix; any other thread that notices tells the coordinator and writes no fix, unless the coordinator names it instead.
   A test that compares a drive-less absolute path such as `/f/A.FLM`, or branches on the platform, carries the `windows` marker, so the Windows smoke job runs it.
   `gh pr merge` uses GraphQL, which a cloud session's proxy refuses: there, arm, disarm or merge through the REST routes in [`cloud.md`](../working-in-an-environment/cloud.md#github-rest-only).
   - No check has failed on `HEAD` (`mise run merge-bar`'s `ci` line), `mise run check` passed locally on that same commit, and any CodeRabbit review a person requested since the latest push has completed or had its step 4 check.
   - Every review-body finding is answered (the ruleset enforces resolved threads), and the dispatched review's comment at `HEAD` (a child session's self-review included) says `clean` (for a rule 5 PR, the comment you posted from its pre-push review): confirm its URL came from the review you dispatched at `HEAD`.
     `mise run merge-bar -- <n> --issue <N>`, with `<N>` the item's issue, reads that comment (the newest `OWNER`/`MEMBER`/`COLLABORATOR` comment whose first line is `<reviewer> review at <HEAD, 7 characters>: <verdict>`) and, in one report that arms and merges nothing: the base, CI at `HEAD` (the newest run of each check), a `Fixes`, `Closes` or `Part of #<N>` line in the body (every such line is printed), no link target the cloud proxy rewrote into inline code (each is listed), the body's attribution line (a note, never a failure), open review threads, review-body findings (listed, not failed: it cannot see your answer), draft state, and the `human paths` line below.
     It reports no pin or date result: those checks read a working tree, so CI runs them (`pytest -m docs`) and the implementer runs them before a push (`mise run pr-lint`).
     It uses GraphQL locally and REST in a cloud session.
     The bar's machine-checkable part is met only when it prints `PASS`, or when its only reason is `human paths` and the worker or reviewer has confirmed each named path is an allowed change; on `FAIL` it names each reason.
     On a missing, stale or `needs changes` review comment, dispatch a re-review at `HEAD` (step 2).
   - Every `body` finding of that review is fixed in the PR body, as the worker's report confirms.
   - **Current main:** for an open PR that touches `crates/` or `tests/`, `mise run merge-bar`'s `main` line fails when `origin/main` has commits since the merge base that touch either; check the PR against current `main` once its CI is green.
     Whatever the line says, so is a PR that adds a repo-wide test, and any PR when `main` has gained one since the merge base.
     Read those commits' diff (`git diff <merge base> origin/main -- crates tests`; subjects do not show it) for a changed struct field, shared signature or new repo-wide test.
     In a worktree made with `mise run review-worktree -- <n>`, run `git merge --no-commit --no-ff origin/main`, then `mise exec -- cargo check --locked --workspace --all-targets --all-features`, `mise exec -- cargo check --locked -p stunt-render --test gpu` (that target has `test = false`, so `--all-targets` skips it) and the repo-wide test by name when there is one; end with `git merge --abort`.
     Push nothing when it passes, so the clean review stands: rerun the bar with `--main-checked <the origin/main SHA you merged>`, which passes until another such commit lands, and merge at once.
     A PR that does not use the review-comment format fails other lines of the bar; its `main` line still binds.
     `main` went red twice within 18 hours through pairs that were each green alone (PRs 3044 with 3049, and 3185 with 3187).
   - The worker's report says each acceptance item is met; the `body` line of `mise run merge-bar --issue <N>` covers the `Fixes`, `Closes` or `Part of #<N>` line, so do not open the body.
   - **Environment:** a rendering PR is judged on lavapipe and merged under this bar in either environment; none takes `env:local-only` for a GPU check ([`cloud.md` § Rendering](../working-in-an-environment/cloud.md#rendering), [ADR 0055](../../../docs/adr/0055-fidelity-pins-on-lavapipe-and-agreement-is-measured-apart.md)).
   - **Allowed vs blocked changes:** `mise run merge-bar`'s `human paths` line reads the PR's changed file names (REST `pulls/<n>/files`), so the coordinator never lists them or the diff by hand; a path under `docs/adr/`, `crates/stunt-core/Cargo.toml` or `research/parity/references.toml` fails the bar naming it, and sends a worker or the reviewer to say whether it is a blocked change before arming; once they confirm every named path is allowed (the **Never** rule below), that failure alone does not hold the PR back.
     A draft (`gh api repos/{owner}/{repo}/pulls/<n> --jq .draft` prints `true`) goes to a human without a worker, per the **Never** rule that follows.
     Updating `research/parity/expected/<class>.toml` for an adopted parity change is **allowed** to merge (`crates` must be `git rev-parse HEAD:crates` with `crates/` clean).
     **Never** arm or merge draft PRs, PRs that repin a film's capture hash (`sha256` or `all_sha256` in `references.toml`), PRs that add a dependency to `stunt-core` (`[I7]`), or PRs that add or modify an ADR (unless an accepted ADR is already approved by the user, or its ADR changes only record a decision the owner already made, or only retarget links to follow a move, which the reviewer confirms; link text that spells the old path counts as prose, and prose naming an old path goes to a human) — hand those to a human (`status:ready-for-human`).
     A recorded decision is one the PR body quotes, with a link to where the owner made it; an ADR change that adds or alters a decision beyond that quote goes to a human (Neil, 2026-12-25).
6. **After arming:** Fast-forward the `main` ref without switching any checkout (`git fetch origin main:main`; skip it when git refuses because a checkout has `main` checked out), on local-windows run the disk check and tidy ([`loop-and-bounds.md`](loop-and-bounds.md#clock-and-disk-space)), and refresh the queue.
   When a worker's last PR for an item has merged, the thread that ran it sends the coordinator one message naming the next ready-for-agent issue in priority order; the coordinator starts that issue in a new thread within the parallel cap of [`claude-projects.md`](../../../docs/harness/claude-projects.md#concurrency) (Neil, 2026-12-08, #2026).

## Filing issues and PowerShell safety

1. **Search first:** Confirm the target repo on the session's first issue operation (`gh repo view --json nameWithOwner`; cloud: `gh api repos/{owner}/{repo} --jq .full_name`), and search existing issues (`gh issue list --state all --search "<keywords>"`; cloud: `gh api 'search/issues?q=repo:{owner}/{repo}+type:issue+<keywords>'`) to avoid duplicates ([`issue-tracker.md`](../../../docs/agents/issue-tracker.md#organizing-issues)).
2. **Always use `--body-file` on Windows PowerShell 5.1:** PowerShell double quotes (`"..."` and `@"..."@`) treat backticks (`` ` ``) as escape characters and corrupt Markdown code spans.
   Write every issue/PR body or comment to `build/scratch/<name>.md` with the harness's file-write tool (or `[IO.File]::WriteAllText` with a single-quoted `@'...'@` string, [`docs/harness/powershell.md`](../../../docs/harness/powershell.md)) and pass `--body-file build/scratch/<name>.md`.
   Use full commit-SHA permalinks on `origin/main` when linking code from an issue body.
3. **Labels:** A parent with no work of its own takes `type:tracking` alone; any other issue takes one state label, one or more primary-subsystem `area:` labels, a `type:` contract label (`type:research`, `type:fidelity` or `type:perf`) where applicable, and `env:local-only` when needed ([`triage-labels.md`](../../../docs/agents/triage-labels.md)), leaving `priority:` unset for human prioritization:
   - Label a newly filed issue `status:ready-for-agent` only when it is an unblocked out-of-scope finding that (a) names the files involved, (b) carries the evidence (`file:line`, offset, or command), (c) has a testable done condition, and (d) has no non-obvious design choice.
   - Always label blocked follow-ups split from the current ticket `status:needs-triage` (or `status:needs-plan` when ready for read-only planning, or `status:ready-for-human` when a human decision is the blocker).
   - Add `env:local-only` when the issue needs a resource only local-windows has ([`triage-labels.md`](../../../docs/agents/triage-labels.md#environment-roles)).
