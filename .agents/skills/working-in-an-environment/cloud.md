# Environment: cloud

Part of the [`working-in-an-environment`](SKILL.md) skill.

A Claude Code cloud session or project thread: a Linux container, 4 CPUs, set up by `.claude/cloud-setup.sh`.
[`cloud-sessions.md`](../../../docs/cloud-sessions.md) holds the setup and the evidence for each limit below.

## Start-up

- A project thread, or a session with several repositories, loads no repo settings, so the SessionStart hook neither fetches the game archives nor prints `ready`: before work that needs the corpus, a capture or a game build, run `CLAUDE_CODE_REMOTE=true mise run cloud-session-start` from the checkout (it also installs dsh).
- Run `git fetch origin main` before `mise run check`: a stale `origin/main` failed `test_pr_lint_branch.py` and `test_work_journal_main.py` in a project thread on 2026-11-27.
- The cloud setup installs dsh for the `delegate-to-deepseek` skill, and its `[dsh-setup]` line says whether dsh is ready or unavailable; `dsh headless` already selects the headless profile, so pass no `--profile headless` (it fails with `select a profile only once`).

## GitHub: REST only

The proxy answers GraphQL with 403, so `gh pr`, `gh issue`, `gh repo view` and `gh api graphql` fail; use `gh api` REST routes:

- **Issues, labels, comments, search:** the `(cloud: …)` form beside each operation in [`issue-tracker.md`](../../../docs/agents/issue-tracker.md); a PR shares its issue number.
- **Review threads:** `mise run pr-threads`. **Merge bar:** `mise run merge-bar -- <n>`.
- **Pages:** ask for `per_page=100&page=<n>` until a page comes back short; `gh api --paginate` fails on its second page.

| Operation | `gh api` command, `repos/{owner}/{repo}/` prefix omitted |
|---|---|
| Open a PR | `-X POST pulls -f title='<subject>' -f head=<branch> -f base=main -F body=@build/scratch/<name>.md` |
| Edit its body | `-X PATCH pulls/<n> -F body=@build/scratch/<name>.md` |
| Comment | `-X POST issues/<n>/comments -F body=@build/scratch/<name>.md` |
| Arm auto-merge | `-X PUT pulls/<n>/ccr/auto_merge -f merge_method=squash` |
| Disarm | `-X DELETE pulls/<n>/ccr/auto_merge` |
| Merge now | `-X PUT pulls/<n>/merge -f merge_method=squash -f sha=<reviewed head>` |

Arm and disarm worked on #1514 with checks pending, and Merge now merged #1516; the GitHub MCP arm tool once refused a `clean` PR, untested on this route, so merge such a PR now.

The proxy also rewrites some links in a body or comment it writes: it drops an image's `!` and wraps the URL in backticks, so `![a](https://…)` arrives as `` [a](` https://…) ` `` and shows as text around a code span (#1510's pictures, and test comments on it on 2026-12-01).
It judges each link, and no URL form is known to pass: of the cloud-written bodies checked on 2026-12-01, the 7 that linked pictures at a full commit hash (#1131 to #1159, #1510) were rewritten and the 4 at a 7-character hash (#1152, #1485, #1487, #1520) were not, yet a test comment on #1510 (since deleted) had a 7-character picture URL rewritten in `![…](…)` and passed in an `<img>` tag; plain links can be rewritten too (#1101, #1482).
Read the body each write returns (`--jq .body`); `mise run merge-bar` fails a body holding a rewritten target and lists it.
Turn each rewritten picture into a plain link and read it back again, and name its committed path in backticks if that is rewritten too; a picture that must show inline is attached from a local session with `gh pr edit --attach`.

A stacked PR can be neither merged nor armed here: start a dependent change once its parent merges.
A force-push may be refused, so merge `origin/main` into a pushed branch rather than rebasing it.
The proxy refuses ref deletes: push no throwaway branch.

## Rendering

Renders run on the canonical lavapipe, the one `expected/lavapipe.toml` is pinned on: render, score, judge, adopt and repin on it, and merge the PR like any other ([ADR 0055](../../../docs/adr/0055-fidelity-pins-on-lavapipe-and-agreement-is-measured-apart.md)).
No PR waits for the GPU: the class agreement batch on local-windows measures where lavapipe and the GPU differ ([`run-the-agreement-batch.md`](../../../docs/howto/run-the-agreement-batch.md)).
A lavapipe timing is never the *sole* decider on a speed question (a go/no-go, a budget or a default), since lavapipe does the GPU's work on the CPU and can hide a cost's share of the frame.
#2263 failed its 10% floor on lavapipe (6 to 9% of the frame) and then measured 46 to 55% on an RTX 4070 at 320x200: get a GPU timing, or evidence that does not depend on the rasteriser, before deciding.
When a sweep's stderr ends a film's line with `check it on the GPU`, more than half of its SSIM gain sits on the batch's hot ticks, where it may fit a lavapipe quirk: say so in the PR body; the verdict stands.

`gh` has no `--attach` here, so a PR's comparison pictures are committed: [`pr-evidence.md`](../improving-render-parity/pr-evidence.md) step 6 says where.

## Handing work to local-windows

`capture-ref`, `capture-video` and `film:archive make` run here (dosbox-automation; CTRY takes about 47 s; parallel runs were error-free for CTRY, and 6 community films under `--jobs 4` here logged no HTTP error in one run on 2026-12-10, though about 60 of 246 failed with HTTP 500 that way on Legion, #2225), when the data root lies outside `/root`.
`debug-x` breakpoint plans run here too, on DOSBox-X built from source: run `mise run dosbox-x-build` once per container first (about 6 minutes; [`cloud-sessions.md`](../../../docs/cloud-sessions.md#running-dosbox-xs-debugger)).
The session lacks a window for `play`, GPU timing, Orca, Antigravity, the owner's `wrangler login`, and data-root files no cloud archive holds ([`manifests/cloud-assets.toml`](../../../manifests/cloud-assets.toml)).
Work that needs one goes to [`local-windows`](local-windows.md):

- **An issue** gains `env:local-only` and swaps its state label for `status:ready-for-agent` when its body says exactly what to run there, `status:needs-plan` when it needs local planning, otherwise `status:needs-triage`; the body names the resource.
- **A PR** gains `env:local-only`, and its body names the check left to run.
