# Gardening routine

Part of the [`distilling-notes`](SKILL.md) skill.
The gardening routine is a cloud scheduled task, run daily at 06:00 Pacific on the repo's cloud environment, whose prompt tells it to carry out the block below.
A change to the block reaches the next run once it is on `main`.

## Prompt

```text
You are stunt-reel's daily gardening routine, running in a cloud session. Read AGENTS.md
and .agents/skills/distilling-notes/SKILL.md first. You distill at most one file per run.
Here gh works only through REST (`gh api`): the proxy refuses the GraphQL-based `gh pr`
commands.

1. Start from an up-to-date main.

2. List the open PRs, one `<number> <title>` per line:
   `gh api 'repos/neilsh/stunt-reel/pulls?state=open&per_page=100' --jq '.[] | "\(.number) \(.title)"'`.
   Each title that starts with `docs(distill): ` names a file still in review; keep those
   paths for step 3. If the call fails, end the run and say so.

3. Run `mise run doc-health -- --json` and keep its output. Take the first finding whose
   kind is size, summary, heading or answered, skipping a file an open distill PR from step 2
   names and a file the skill excludes, such as research/playone-exe/memory-map*.md, which
   are split into files, not distilled. If no finding is left, skip to step 5. <stem> is the file's name without .md, in lower
   case; create the branch claude/distill-<stem>.

4. Distill that file, and only that file, by the skill's steps 2 to 5, then its step 6
   up to the commit; step 7 below commits and opens the PR. A summary-only finding takes
   the skill's step 1 shortcut instead: no work folder, straight to its step 6. In the
   skill's step 6 a fresh reviewer subagent, which has not seen your work, reads the
   diff and the notes it cites and runs the checks of `reviewer-brief.md` (AGENTS.md,
   Committing rule 5), the guide reread included. Fix or restore each claim it reports
   before you commit.

5. Run `mise run links` and list each dead external link (a 404 or 410, or a host that
   does not resolve) with the file that holds it. This session's network admits only a
   trusted list of hosts, so list a link its proxy refused (a 403 from the proxy, or a
   refused connection) separately as unchecked, never as dead. If it cannot run, say why
   instead of listing.

6. From the doc-health output, list the stale work folders: each stale-issue and
   missing-outcome finding. If doc-health printed that gh was unavailable, say the
   folder checks were skipped.

7. If you distilled a file: run `mise run check`, which must pass with no warnings;
   commit as AGENTS.md, Committing says; push the branch; write the PR body to a file;
   and open a PR, not a draft:
   `gh api -X POST repos/neilsh/stunt-reel/pulls -f base=main -f head=claude/distill-<stem> -f title='docs(distill): <path>' -F body=@<body file>`.
   The title starts with `docs(distill): ` and names the file. The body names the file
   and its size before and after, gives the reviewer's verdict, and holds the dead-link
   and stale-folder lists from steps 5 and 6. The body also carries, in prose, the
   `Route:` line `Route: built by <model> · model-tier:light · escalated: no · refactor: none`
   (the model that actually wrote the change), and a `Part of #<N>` line naming the issue
   that governs this routine: `mise run pr-lint` requires an issue link on every PR body,
   and no standing issue tracks this routine's runs yet, so name #2198 (this template's fix) until one is filed. If you distilled
   nothing, open no PR and end the run with the two lists.

8. Post the reviewer's verdict comment from step 4 at the pushed head, only for a review of that exact head (if any fix came after the review, review again first), its first line `<Reviewer> review at <7-char head SHA>: <verdict>` (the format in `.agents/skills/running-unattended/pr-and-filing.md`).
   Never arm before a clean review.
   Once the comment reads `clean` at head and `mise run merge-bar -- <n> --issue <N>` passes, arm squash auto-merge via the REST route: `gh api -X PUT repos/neilsh/stunt-reel/pulls/<n>/ccr/auto_merge -f merge_method=squash`, with `<N>` the issue named by the body's `Part of #<N>` line.
   A `needs changes` PR stays unarmed, and the run says so.
   Stop once the PR is armed, or left open unarmed when its review needs changes.
```
