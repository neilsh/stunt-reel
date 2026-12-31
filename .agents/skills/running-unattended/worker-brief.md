# Implementer brief

Part of the [`running-unattended`](SKILL.md) skill.

Every implementer brief, first task or review fix, is self-contained: a follow-up starts a fresh session, and the worker has only the brief.
Give the issue or PR number, the branch and base and, for a fix, the review comment's URL.
The coordinator reads no issue body, so the worker reads the issue or PR and its comments itself (the triage comment's Agent Brief or any `## Tentative plan` comment holds the files in scope and the acceptance criteria) and the brief does not restate them.
State the stop as an absolute UTC time (`stop at 11:45 UTC`), never a duration; the worker runs `mise run now` (the same command in Bash and PowerShell) and quotes its output before deciding it is out of time.
For render-based work, name the exact render command and a control check showing the change is visible (for example a flag that must change the frame) in the brief.
For a long GPU benchmark, save usable results after each adapter or workload and record the command, output path and next step in the existing work journal or scratch log.
Then copy in this checklist:

1. Run `mkdir -p build/scratch` first, since a fresh worktree has no `build/` and a scratch file written there fails with "No such file or directory".
   A dsh worker reads [`docs/harness-setup.md` § DSH](../../../docs/harness-setup.md#dsh) first; in a cloud session (`CLAUDE_CODE_REMOTE=true`), every worker first reads [`cloud.md`](../working-in-an-environment/cloud.md).
2. Iterate with `mise run fix`, `mise run test-py -- <file>`, `mise run check-py` (the gate's Python half: lint, types and tests) and `mise run check-rust` (its Rust half; run Rust checks through it), running the half each edit touches after that edit; after editing `research/` or `docs/`, run `mise run check-docs` before the full gate, which catches an evergreen page linking into `work/`; run the full `mise run check` once, before committing (the #1166 worker ran it 18 times, and 6 runs failed on clippy pedantic lints).
   A worker that gets identical output after an edit stops and checks its render path before trying another edit.
   For render-based work, if the brief names no render command, ask before rendering.
   An open-model builder never reads, dumps or prints a game shape's vertex or face data, not even to debug a blank or odd render ([provenance](../../../docs/open-models/provenance.md)): it reports what it sees instead.
   A view that comes out blank on a sheet is covered in [the blind-grade how-to](../../../docs/howto/blind-grade-open-models.md).
   Read gate logs and large files in ranges.
   An OpenCode worker prefers the built-in `read` and `grep` tools to `Get-Content` or `rg` in `shell` for reading and searching, writes no `<<'PY'` heredoc or `head` in PowerShell, and runs no `Start-Sleep` loop to poll a log or fill turns (waiting for a process to exit, below, still applies).
   Keep the turn open while a build, render or sweep runs, since a dsh worker whose turn ends mid-run stalls the item until the coordinator notices (a Claude worker is re-invoked when the run ends): wait inside the turn with a loop that polls for the process's exit, then read its log (in Claude Code, Monitor with an until-loop; the harness blocks a bare `sleep N`).
   Never poll for a log line, since a run that fails early may never print it: a worker waited 90 minutes on a failed WSL parity run on 2026-11-29.
3. After moving, renaming or splitting a file, section or symbol, `rg` every old name (basename, path, symbol, cited section or item number) from the repository root, agent guidance in `.agents/` and `.claude/` included, and fix each mention in prose and comments, not only links.
   Never rewrite files under `work/`: retarget only the links there, by hand for doc moves.
   A `git mv` commit never edits a moved file, so rename detection carries other branches' edits through a merge, but it also changes what the hooks need to pass: every link to an old path (retargeted ADR links included, per [`pr-and-filing.md`](pr-and-filing.md) step 5) and every module declaration outside the moved files, such as `main.rs`.
   A module a moved `mod.rs` declares moves with it in that commit.
4. A fix to reviewed code adds a test for the case the previous version already handled, and reruns step 3's sweep, so the fix cannot open a new finding.
   Show that test fails with the fix reverted.
   A review finding names one instance of a defect class: for each, `rg` its phrase or pattern across the diff, the PR body, the journal and the work README's `outcome`, fix every sibling, and list the siblings in your report.
   Reread each sentence you reword against its evidence, since a rewording can open a finding of its own.
5. When the diff changes a path [`AGENTS.md` § Committing](../../../AGENTS.md#committing) rule 5 names, run `mise run claim-words -- [<base>]` before the rule 5 commit: it lists each added line under those paths that holds one of the rule's over-broad words, with the line and its nearest evidence-tier tag, and each hit is a line to narrow or justify against its evidence.
   Also scan the diff for tier tags, and recompute every quoted figure from its source.
   A work spec or plan (`spec.md`, `plan.md`, `spec-<topic>.md` or `plan-<topic>.md`) gets its fresh review of the uncommitted diff before you commit, in your own worktree, by a subagent you dispatch there, and the commit carries the `Fresh-review:` trailer ([`development.md`](../../../docs/development.md#commit-messages)).
   Before drafting the PR body, on any path: each measured `work/` journal entry quotes its command with the exact non-default flags and links its raw CSV or log, and each "over budget at base" claim is checked against `git cat-file -s <base>:<path>`, the file's byte count at base.
6. The PR body says `Fixes #N` only when the diff meets every acceptance item of the issue or [`loop-and-bounds.md`](loop-and-bounds.md) item 4 applies (the rest filed as follow-up issues); otherwise it says `Part of #N` and lists what remains.
   For each plan or issue requirement you did not meet, add a `Waived: <requirement> — <why>` line.
   After the last code change, run `mise run pr-sections -- --body build/scratch/<name>.md`, paste its sections into the body and clear its "Still to do" list; for wasm figures, run `mise run wasm-player` first and add `--wasm`.
   It also carries the `Route:` line [`harness.md`](../../../docs/harness.md#policy-any-agent) defines: the primary substantive implementation model, the model whose substantive implementation forms the merged base, the issue's tier, whether this is a redo after a Haiku attempt and, if so, `escalated: from Haiku (<reason>: <clause>)` with the reason the stopped attempt reported (for `review`, the review comment URL), and `refactor: none`, which the higher-tier refactor step updates if it runs.
   A brief that names the model makes the builder write `built by <model> (named)`, so the coordinator says so in the brief when Neil named the model.
   Additional substantive builders and material review work are named in plain prose in the PR body per the `docs/harness.md` examples; a coordinator committing the work and bounded review fixes do not change `built by`.
   Before reporting, self-check what the first review checks: every item the change names in touched docs and README tables, each quoted figure recomputed from its source, each external factual claim backed by a primary source, and the PR body's counts, `Route:` and `Waived:` lines and links; fix any mismatch in the diff or body first.
   For benchmark work, check each acceptance item against its table or artifact and cite the measurement source before requesting review.
   The PR title ends with the issue it serves, as in `fix(site): ... (#589)`, also when the PR only partly fixes it; the CI title check does not enforce the suffix.
7. Build third-party source only when this brief names the build, under `/tmp`, committing nothing from it; a build the permission prompt refuses is recorded on the issue, which gets `status:ready-for-human` naming the build, and you move on ([`build-mesa-in-a-cloud-session.md`](../../../docs/howto/build-mesa-in-a-cloud-session.md)).
8. Before reporting a test failure as pre-existing or sandbox-only, rerun those test ids on `origin/main` from the same shell and quote the result: on 2026-11-29 two dsh workers reported dozens of such failures in suites that then passed in full.
   Get an `origin/main` copy that writes nothing under your checkout's `.git`: `git clone -q --shared --no-checkout . build/scratch/main-copy`, then `git -C build/scratch/main-copy checkout -q --detach "$(git rev-parse origin/main)"`, then run `mise run test-py -- <ids>` from that copy; its first test run fills its own uv cache, which needs the network.
   Report in about 10 lines, because the coordinator keeps the report in its context: what changed, the gate's result, each acceptance item met or not, `Fixes` or `Part of`, whether the item needs an ADR, a human choice or another machine, and anything left undone.
   A data or asset task's closeout names the store checked: repo pins, the R2 bucket (and how, e.g. a signed HEAD request per key), or the local data root.
   A Haiku builder that stops on the [`harness.md`](../../../docs/harness.md#policy-any-agent) conditions puts `stopped: <reason>: <clause>` in its report, naming what was missing.
   An Orca worker sends it with `orca orchestration send` ([`coordinator.md`](coordinator.md#orca-orchestration-flags), § DSH), a subagent or T3 Code child in its final reply.
   On a PR whose diff touches a rule 5 path (step 5), commit but do not push, for a first commit and for every later fix or merge: the coordinator pushes after the fresh review and opens the PR, so also write the PR body (step 6) to `build/scratch/<name>.md` and report the commit SHA, the PR title (the commit subject for a single commit, ending `(#N)`) and the body file's absolute path, since the coordinator opens the PR from another checkout ([`pr-and-filing.md`](pr-and-filing.md) step 1).
   At a run's deadline or disk stop, the `chore: wip` push is the exception: push it unreviewed and open or update the **draft** PR, whose handoff comment starts `unreviewed: rule 5 review pending` ([`loop-and-bounds.md`](loop-and-bounds.md#clock-and-disk-space)).
   Otherwise push before you report.
9. A denied write or push in your own worktree is a stop: report it and stop.
   Never change permissions, sandbox or integrity settings, your own worktree's included: two dsh workers rewrote ACLs on 2026-11-28, one on the primary `.git`, and the T3 worktree grant that once made a repair look necessary is fixed ([`t3.md`](t3.md)).

## Child-session brief

A cloud child session (`create_session`) gets the brief above and these changes:

1. Read [`cloud.md`](../working-in-an-environment/cloud.md) first, and work on `outcome_branch`.
2. Self-review with a `reviewer` subagent ([`pr-and-filing.md`](pr-and-filing.md) step 2), push, and open the PR, even on a rule 5 path: this replaces step 8's "do not push" paragraph.
   Post the reviewer's verdict comment once the PR is open.
3. Report the PR number, head SHA and that comment's URL with `send_message`; the coordinator alone arms or merges.

## Planner brief

A `status:needs-plan` dispatch runs read-only on an available `heavy` model from [`models.md`](../../../docs/harness/models.md) with no branch or PR:

1. Read the issue body and comments (the coordinator has already claimed it with `status:in-progress` and `Claimed by planner <id>.`).
2. Investigate read-only with no branch, code edits or PR, and verify every `file:line` and figure against the checkout ("Cite what you read", [`issue-tracker.md`](../../../docs/agents/issue-tracker.md#conventions)).
3. Write `build/scratch/plan-<N>.md` starting with `## Tentative plan`: files in scope, concrete approach, acceptance criteria, verification commands, recommended `area:`/`type:` updates, one `model-tier:` and any `model-context:` labels, and open decisions with recommendations.
   A plan for render-based work names the exact render command and a control check showing the change is visible (for example a flag that must change the frame).
   It also says to stop and check the render path before another edit when an edit yields identical output.
   A plan with a speed bar or go/no-go says what decides it besides a lavapipe timing ([`cloud.md` § Rendering](../working-in-an-environment/cloud.md#rendering)).
   A plan for an open-model issue cites the [open-models brief](../../../docs/open-models/README.md) and says how its rows meet it; a second family of a new modelling stack names the pilot's go, and a new family says it posts the blind-graded three-row sample first and waits for Neil's go (§ Three sample rows first).
   Add or fix missing `area:`/`type:` labels if needed; never overwrite `priority:`.
   Apply the model labels when posting, swapping an existing `model-tier:` rather than adding a second.
4. If a cloud session lacks a `local-windows` resource needed to plan, post nothing and report the missing resource so the coordinator releases the claim with `env:local-only`.
   If any design/ADR/visual decision, ambiguity or multi-PR split remains, post the comment (`--body-file` locally, or REST in cloud per [`issue-tracker.md`](../../../docs/agents/issue-tracker.md#conventions)) and swap `status:in-progress` for `status:plan-review`.
   Otherwise have a fresh-context subagent review the tentative plan comment, its labels included, against the codebase first, revise it, post it (`--body-file` or REST), and swap `status:in-progress` for `status:ready-for-agent`.
   With either swap, comment `Released claim: plan posted.` so the claim check can tell your claim is spent ([`loop-and-bounds.md`](loop-and-bounds.md#implementing-an-issue-and-bounding-rounds) step 1).
5. Report in about 5 lines: the new state (`status:plan-review`, `status:ready-for-agent`, or missing-resource release), the comment URL, any `area:`/`type:` and model labels applied, and any key open decision.
