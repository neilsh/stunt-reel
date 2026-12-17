# Shared stashes

Part of the [`managing-worktrees`](SKILL.md) skill.

Linked worktrees share one repository stash list (`refs/stash` in the common `.git`), so a stash made in one worktree or session is visible to, and removable from, every other.
`stash@{n}` selectors renumber when an entry is dropped, so a precomputed list of selectors goes stale mid-loop and can drop another session's entry.
Never collect selectors and drop them in a loop.
`git stash drop` rejects a raw commit SHA, so an OID is a preservation identifier, not a drop selector.
Leave shared stashes intact by default, including stashes reap created with `--stash-dirty`, which survive worktree removal in the shared repository ([ADR 0018](../../../docs/adr/0018-reaping-unlinks-the-data-root-links-first.md)).
No script, loop, or agent workflow drops or clears shared stashes.
To preserve uncertain work, record its full object ID first and, under owner coordination, optionally point a named backup branch at it (e.g. `git branch backup/stash-<date>-<short-oid> <full-oid>`); the stash itself is left alone.
Re-listing and matching OID and message before any owner-decided manual action is a human confirmation step only.
It is not atomic with a drop and is not a safeguard against another session dropping or adding an entry in between.
