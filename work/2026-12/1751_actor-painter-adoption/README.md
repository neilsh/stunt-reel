---
title: "Adopt the per-actor list-order painter with facing-order SORT in the parity look"
started: 2026-12-04
issue: 1751
outcome: ""
---

# Adopt the per-actor list-order painter with facing-order SORT in the parity look

Production adoption of #1736's prototype painter, decided by the owner on 2026-12-04 ([comment](https://github.com/neilsh/stunt-reel/issues/1751#issuecomment-7419647137)): the parity look only, with no GPU timing first.
The [plan](plan.md) splits it into a docs-only ADR (ADR 0066) and the production change with a lavapipe repin.

## Handoff

- **PR 1**: ADR 0066 and this plan; `docs/adr/` paths need the owner's merge.
- **PR 2**: the plan's Tasks 2.0 to 2.18, started once PR 1 merges.
