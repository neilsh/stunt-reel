---
title: "Adopt the per-actor list-order painter with facing-order SORT in the parity look"
started: 2026-12-04
issue: 1751
outcome: "adopted: actor shapes painted in list order with facing-order SORT in the parity look (ADR 0066), reproducing #1736's figures; lavapipe repinned"
---

# Adopt the per-actor list-order painter with facing-order SORT in the parity look

Production adoption of #1736's prototype painter, decided by the owner on 2026-12-04 ([comment](https://github.com/neilsh/stunt-reel/issues/1751#issuecomment-7419647137)): the parity look only, with no GPU timing first.
The [plan](plan.md) splits it into a docs-only ADR (ADR 0066) and the production change with a lavapipe repin.

## Handoff

- **PR 1**: ADR 0066 and this plan; `docs/adr/` paths need the owner's merge.
- **PR 2** (branch `claude/project-thread-03iw4n-pr2`): Tasks 2.0 to 2.17 are committed; the [journal](journal.md) holds the identity check (the port stores the prototype's frames on `intro` 2380-2440), the sweep (every film rises, as #1736's figures to five places), the cost (+26.2% loop on lavapipe; the per-draw sort was not the cost) and the repin.
  Left: Task 2.18's fresh review, `mise run pr-lint`, merging `origin/main` after PR 1 lands, the push and the PR body's **Evidence** (sweep lines and the five pictures under `images/`).
- **Follow-ups, not filed**: an `env:local-only` GPU timing of `intro` 2380-2440 (`mise run ab -- --adapter gpu`, not a gate); attributing the painter's lavapipe cost (depth-only pass, overdraw, unwelded vertices); the small new-`1` against prototype-`3` frame differences, put down to the prototype's ranked tapped props (`[Hypothesis]`).
