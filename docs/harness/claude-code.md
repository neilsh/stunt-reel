# Claude Code

What Claude Code confines, asks and gives you in this repository and on this host; the [policy for every agent](../harness.md#policy-any-agent) is in `docs/harness.md`.

[.claude/settings.json](../../.claude/settings.json) is committed, so this harness's settings *can* ship with the checkout and be reviewed in a PR, unlike DeepSeek Harness's.
Its `permissions.allow` block covers `mise run *`, the git and `gh` commands a [`running-unattended`](../../.agents/skills/running-unattended/SKILL.md) run uses (branch, commit, push to a branch, open a PR, arm or disarm squash auto-merge, file and edit issues) and the `orca orchestration` commands, so a worker in a fresh checkout or Orca workspace runs most of the loop without a permission prompt.
The git and `gh` rules are written for the Bash tool; the same commands through the PowerShell tool, a cloud session's REST auto-merge route and a rebase onto a stack parent still ask.
Its `permissions.deny` block is a best-effort backstop for what that skill forbids, matched on common spellings: a push to `main`, a force push, skipping hooks, `gh pr merge --admin`, staging everything, `mise run reap -- --force` and `git worktree remove`.
The server-side guard is the `main` ruleset on GitHub (required status checks and linear history; no force push or deletion), not this list.
A rule matches the whole command, commit message included, so a message containing ` -a `, ` -n `, `--all` or `--no-verify` is refused too: reword it.
Anything else still asks per command unless `.claude/settings.local.json` allows it.
[`CLAUDE.md`](../../CLAUDE.md) is a stub that imports `AGENTS.md`, because Claude Code reads `CLAUDE.md` and this repo's guide has the other name.
`.claude/skills` is likewise a committed symlink to `../.agents/skills`, because Claude Code looks for project skills in `.claude/skills/`, not `.agents/skills/`.
A checkout made without symlink support (`core.symlinks=false`, common on Windows without Developer Mode) gets a one-line text file there instead, and Claude Code sees no project skills.

Glob and search from a named folder: Claude Code's Glob ignores `.gitignore` and `.ignore`, so from the root it walks every worktree under `.claude/worktrees/` (about 200,000 files each through their data-root links) and can time out.
Pass `path`, or `ls` the root.

A branch another worktree holds is fixed as in [Fix a branch another worktree holds](../howto/fix-a-branch-another-worktree-holds.md).

Not yet documented: its timeout behaviour, and its sandboxing beyond the integrity label ([Windows ACL and integrity labels](../windows-acl.md#a-low-integrity-checkout-or-shared-cache)).
The 600 s figure in [`docs/harness.md`](../harness.md) is unverified until observed, and timeout guidance for the gate is in [Gate duration and harness timeouts](../quality-gate.md#gate-duration-and-harness-timeouts).
Fill that in from observation, not from vendor documentation — this page records what we have seen.

## Desktop app: Auto-fix and isolated subagents

Observed 2026-11-08.

* **The user turns on Auto-fix for a PR `gh stack submit` opened.**
  `mcp__ccd_pr__set_monitor` attaches only to a PR the app is sure this session opened, and refused it for each of #309, #310, #312 and #313; ask the user rather than retry.
* **An isolated subagent starts from `origin/HEAD`, not the session's `HEAD`.**
  Worktree isolation cuts its `worktree-agent-*` branch from the remote default branch as last fetched; all five subagents on 2026-11-08 started there.
  A brief whose work needs the Lead's unmerged commits, a worktree-per-writer task among them, names the Lead's commit and has the subagent run `git switch -c <branch> <commit>`, and the subagent reports `<branch>` as the one holding its work.
  That worktree and branch outlive it and go as [`managing-worktrees`](../../.agents/skills/managing-worktrees/SKILL.md) step 6 says.
* **A session that hands the rest of its work to a session it starts stays quiet.**
  The app wakes it whenever that session ends a turn.
  It answers each progress note in one line with no tool calls and checks the result once, when the session reports it done.
  Observed 2026-11-15: the #576 planning session spent 16 Opus turns at about 190k tokens of context relaying its build session, 6 of them re-running `git log`.
* **A started session's brief asks for its whole answer in its wrap-up recap.**
  The note that wakes the starting session quotes the recap, then the final message, cut at 400 characters ("first 400 of 1176 characters"), so an answer in the recap needs no read of the session's events.
  Observed 2026-11-15: the #576 planning session called `list_events` 5 times, twice paging back, for two started sessions' reports its notes had cut off.
* **A started session's branch and PR state comes from `gh`.**
  A turn the user drives in that session sends no note, so its notes go stale.
  Observed 2026-11-15: the #576 planning session told the user two spike branches were unpushed after the user had them opened as #580 and #581.
