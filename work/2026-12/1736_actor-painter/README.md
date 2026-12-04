---
title: "Paint actor shapes in list order inside their true-depth footprint in the parity look"
started: 2026-12-04
issue: 1736
outcome: "adopts as a prototype: a per-actor list-order painter with facing-order SORT (DBG_ACTOR_PAINT=3) raises all seven films (three under the noise floor) and drops no frame past 0.005; production is an ADR for the owner"
---

# Paint actor shapes in list order inside their true-depth footprint in the parity look

A prototype of [#1736](https://github.com/neilsh/stunt-reel/issues/1736): paint each actor shape in display-list order, each `OP_SORT`'s branches in the order its facing flag picks, while keeping true depth between the actor and other objects.
It was swept on the seven reference films and adopts on the heuristic film-mean branch ([journal](journal.md)); the switch is kept as a diff, not committed under `crates/`.

## Handoff

- **Result**: [`switches/DBG_ACTOR_PAINT.diff`](switches/DBG_ACTOR_PAINT.diff) with `DBG_ACTOR_PAINT=3` raises every reference film's mean SSIM on lavapipe (`balloon` +0.0051, `intro` +0.0044, `traintnl` +0.0037; `ctry`, `bomb` and `location` by less than the 0.002 noise floor), with no frame down by more than 0.005, and draws `intro` 2410's fuselage, `traintnl` 705's top-wing decal and `traintnl` 1189's underside panel as the capture shows them.
  It costs +35% render loop time on `intro` 2380-2440 on lavapipe.
- **The form** (variant 1 of the plan, no stencil; the parity look with a perspective camera only): per draw, an actor's visible triangles sorted by list place (outline after fill, `SORT` ranges swapped where the flag is clear), drawn `Greater` against the scene with no depth write, decal runs through the `[I5]` bias; then its base and decal slices again, depth only.
  The stencil footprint (variant 2) was not built: variant 1 passed the gate, and the case that would separate them (another object between an actor's earlier-near and later-far polygons) was not seen.
- **Next, the owner's**: an ADR that amends ADR 0056 (its "`OP_SORT` is unchanged" and unranked `ZLINETO` lines, for actor shapes), [`SPEC.md`](../../../docs/SPEC.md) § 2.1 (painting inside a shape) and `[I5]`'s Phase 2 with ADR 0046 (an actor's decals painted at their list place); then a production change through [`changing-seam-contracts`](../../../.agents/skills/changing-seam-contracts/SKILL.md) (the prototype adds `SodModelIr::dbg_painted` and `dbg_sorts`), with a lavapipe repin.
  Filed as [#1751](https://github.com/neilsh/stunt-reel/issues/1751).
- **Open in the prototype**: a `Lit` actor whose new pose keeps its layout keeps the `SORT` gates of its first decode; `REJVEC` and `REJ2D` flags and faces off the register tape take the float test; per-draw cost on a GPU is unmeasured.
