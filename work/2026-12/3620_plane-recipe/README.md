---
title: "The new generator can draw only 22 of the 52 planes"
started: 2026-12-25
issue: 3620
outcome: "The stunt-gen plane recipe draws all 52 planes and the web toy, and the old builder is deleted (#3618)."
---

# The new generator can draw only 22 of the 52 planes

The plan is the section "PR 1: the recipe draws every plane" of [the plan on #3618](https://github.com/neilsh/stunt-reel/issues/3618#issuecomment-8069329300).

## State

The `plane` recipe draws all 52 rows.
The row move (#3621, PR #3654) put them in `data/open/packs/stunt-gen/plane.toml`, so the default order draws every plane with it.
Neil [approved the five sample planes](https://github.com/neilsh/stunt-reel/issues/3620#issuecomment-8075941405) (PR #3631), and the sample pack is deleted.

## Handoff to the row move (#3621)

- The approved F-86 wing is `along = 0.7`, `chord = [0.28, 0.1]`, `sweep = 0.44`; the F-15C row (`0x7F17`) has `fin_spread = 0.12`, and the row move must carry both.
- With all 52 rows in a `stunt-gen` pack, the only pack gate that fails is `only_the_listed_kinds_name_a_sheen`, as the plan expects.
- A wing insignia is not split by the wing's diagonals: the split broke the star up on the swept wing.

## The toy (#3622) and the old builder (#3623)

- The web plane toy draws with the recipe.
- `open_model_plane` is deleted.
  The plane descriptions are in [`crates/stunt-gen/src/recipes/plane/`](../../../crates/stunt-gen/src/recipes/plane/), and the paint shading the other stunt-core models use is in `world/open_model_paint.rs`.
- Every actor shape of the default order hashes the same before and after the removal, so no picture changed.
