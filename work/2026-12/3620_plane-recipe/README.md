---
title: "The new generator can draw only 22 of the 52 planes"
started: 2026-12-25
issue: 3620
outcome: ""
---

# The new generator can draw only 22 of the 52 planes

The plan is the section "PR 1: the recipe draws every plane" of [the plan on #3618](https://github.com/neilsh/stunt-reel/issues/3618#issuecomment-8069329300).

## State

The `plane` recipe draws all 52 rows, and no default row draws with it.
Neil [approved the five sample planes](https://github.com/neilsh/stunt-reel/issues/3620#issuecomment-8075941405) (PR #3631), and the sample pack is deleted.

## Handoff to the row move (#3621)

- The approved F-86 wing is `along = 0.7`, `chord = [0.28, 0.1]`, `sweep = 0.44`; the F-15C row (`0x7F17`) has `fin_spread = 0.12`, and the row move must carry both.
- With all 52 rows in a `stunt-gen` pack, the only pack gate that fails is `only_the_listed_kinds_name_a_sheen`, as the plan expects.
- A wing insignia is not split by the wing's diagonals: the split broke the star up on the swept wing.
