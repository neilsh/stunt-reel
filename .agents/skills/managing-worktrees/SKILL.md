---
name: managing-worktrees
description: "Use when creating, removing or reaping worktrees, running `mise run reap`/`clean`, fixing a branch another worktree holds, or a worktree task needs the corpus, a capture or the data root (`STUNT_DATA_ROOT`)."
---

# Managing worktrees

Game files and captures live outside every checkout, in one shared data root; a worktree only reads them.
Machine setup: [`docs/harness-setup.md`](../../../docs/harness-setup.md); writer modes: [`docs/harness.md`](../../../docs/harness.md#policy-any-agent); fixing a worktree's branch: [`docs/howto/fix-a-branch-another-worktree-holds.md`](../../../docs/howto/fix-a-branch-another-worktree-holds.md).

## Steps

1. **Find the data root.**
   It is `STUNT_DATA_ROOT` when set, else `stunt-reel.data` beside the primary checkout, never `corpus/` in a worktree.
   Done when you have its absolute path.
2. **Find a capture.**
   A film's frame capture and archive are `<data root>/captures/<film slug>/frames` and `.../archives`; its video capture is `<data root>/captures-video/<film slug>/` ([ADR 0024](../../../docs/adr/0024-captures-are-filed-by-film-then-kind.md), [ADR 0028](../../../docs/adr/0028-a-film-has-one-capture-of-each-kind.md)).
   A parity reference's slug/hash are pinned in [`research/parity/references.toml`](../../../research/parity/references.toml) (`CTRY.FLM` is `vault-ctry`).
   Done when you name it.
3. **Judge completeness.**
   A capture is complete only once its `meta.json` exists: a new capture is written beside the old, becoming visible when it lands ([ADR 0022](../../../docs/adr/0022-captures-are-add-only-beside-a-read-only-corpus.md)).
   A reference must match its pin: a replaced one fails parity until a reviewed commit repins it.
   To restore one without a repin: recapture with `capture-ref --out <data root>/bench/<film>/<name>`, set `meta.json`'s `captured_on`/`checkout` to the pinned capture's, confirm `mise run capture-digest -- --dir <dir>` prints the pin, then `mise run capture-swap -- <film> <dir>`; LOCATION recapture may not reproduce its pin (#1238).
   Done when `capture-digest -- --dir <dir>` prints the pin after `capture-swap`.
4. **New worktree.**
   Make it under `.claude/worktrees/` or `.agents/worktrees/` inside the primary checkout.
   It needs no setup ([ADR 0036](../../../docs/adr/0036-worktrees-reach-shared-state-by-configuration.md)).
   Done when the first `mise run` task works.
5. **Review worktree.**
   `mise run review-worktree -- <PR number | SHA>` makes it under the primary checkout from anywhere; never by hand with a relative path: that nests it in a workspace reap skips.
   Done when the last output line, an absolute path, exists.
6. **Remove one.**
   A worktree made since ADR 0036 goes with its maker (T3 Code's, by its cleanup policy: [`harness-setup.md`](../../../docs/harness-setup.md#t3-code)), except a detached `review-*` worktree, which only `mise run reap -- --reviews` lists and, with `--yes` under reap's free-space bar, removes once nothing under it or in its git dir has changed for one hour.
   One linked by older `init`, or an Orca workspace, goes through `mise run reap` from the primary checkout: dry run, then `--yes`.
   A branch with patches `main` lacks and no merged PR is never a candidate, `--force` included.
   `--yes` removes every candidate it finds, not only the one you meant.
   When the drive is short of space (reap's bar) you may run it unasked, reporting what it removed; otherwise, and always with `--force`, ask first.
   Done when the dry run lists it and the real run removes it.
7. **Shared stashes.**
   Leave stashes intact by default.
   Done when the stash list is unchanged and uncertain work is preserved as [shared-stashes.md](shared-stashes.md) describes.

## Quick reference

| Need | Command or path |
|---|---|
| `--film corpus/...` argument | resolves against the data root |
| Reap dry run, then real | `mise run reap`, `mise run reap -- --yes` |
| Reap with room on the drive | add `--force` (waits under 20 GB free; `--min-free-gb N`) |
| Reap refuses: "stale reap" | the primary checkout's reap script or module is not `origin/main`'s; update it (`--allow-stale-script` overrides, `--force` does not) |
| Squash-merged, cherry-picked, leftovers, `target/` | `gh` PRs; `--cherry`; `--prune`; `--targets` |
| Work at risk | `--stash-dirty`, `--discard-untracked` |
| Shared stashes | step 7 |
| Clear build outputs of a kept checkout | `mise run clean -- --yes` |
