---
summary: "How a film drawn with open models is judged: contact recall, contact-kind agreement (actor-in-rock) and framing Jaccard against the game's placements; SSIM/IoU stay for .ALL films only."
---

# Judging Open-Model Films

`[Bounded Observation]`.
A film with no `.ALL` plays on the kit island with our open models (issue #1928), whose shapes and colours differ from the game's by design.
Pixel parity (SSIM, IoU) against a PLAYONE capture therefore applies only to films drawn with their own `.ALL`; `[I6]` and its thresholds are unchanged for those.
An open-model film is judged instead by whether its actors touch, pass inside and are framed with the same placements as in the game (Neil, 2026-12-07, #1953).

## The measure

`stuntreel map-contacts --score-open-models data/open` (task `mise run open-model-score`) samples each film's timeline with no renderer, as `map-contacts` does, and tests every subject-tick (the camera eye and each drawn actor) twice:

- **Game**: the actor's decoded box against each placement's extent box and collision solids, as [`map-contacts`](../surveys/island-feature-dependence.md) classifies them: `near` (within 10 m), `box` (within 1 m of the extent box, clear of every solid), `solid` (within 1 m of a solid).
- **Ours**: the actor's open-model box (`OpenModels::lookup` for scenery, which holds the shape's lift, through the same world matrix, which takes the lift out as it does for the game box; the game box when it has none) against each placement's twin, the open-model box of its shape at its position (`lookup` for scenery: the `props/` row, else the `shapes.csv` box with its lift).
  The twin is solid throughout unless its row is not `solid` or is `pass_through` (a tunnel), when it is box-only.
  A shape with no open model has no twin.

Per film it reports, in `open-model-score.csv`:

| Field | Meaning |
|---|---|
| `recall` | Of the subject-ticks that touch (`box` or `solid`) some placement in the game, the share whose subject also touches the twin of one of those placements. |
| `actor_in_rock` | Placements whose strongest game kind over the film, over all subjects, is `box` and ours `solid`: a subject comes within 1 m of the game's extent box without touching a solid, but touches our model's. |
| `missed_solid` | Placements solid-touched in the game whose twin is only `near`, not touched, or missing (no open model). |
| `framing_jaccard` | Mean over ticks of the Jaccard index of the placements whose bounding sphere the camera frames (`framed_px_with_focal`, any size, the camera inside it included) in the game and in ours; ticks framing none on both sides are left out; empty under `--skip-framed`. |
| `g<game>_o<ours>` | The 4x4 placement confusion over `none`, `near`, `box`, `solid`. |

Sets, not screen order or size, are compared for framing; size can be added if sets prove too coarse.
No per-film pass threshold is set yet: thresholds follow a full corpus sweep.

## Limits

- The island is retail `SCENERY.scn` with FreeFlight `SIDATA`, the same one `map-contacts` uses; the kit island from `PLAYONE.EXE` is not yet loaded here.
- Placements are axis-aligned boxes about their positions, unrotated, on both sides.
- A twin's whole box counts as solid, so a game shape with open space inside its extent (an arch, a tunnel not marked `pass_through`) shows as `actor_in_rock` even if our drawn mesh would leave the gap.
- Where `shapes.csv` holds the shape's own decoded box, the twin's extent equals the game's, so framing differs only through `props/` rows and shapes with no open model (no twin).
- Placements ours touches and the game does not (`gnone_osolid`, `gnone_obox`) are in the confusion counts but in no headline field.
- `gnone_onone` is always 0: only placements some subject came near on either side are counted.

## Ruled out

- A mis-picked `flat:fill:sand` row as the sand patch at CTRY tick 1000 (#2022, `[Bounded Observation]`): `0x039F` and `0x03A0` are sand in the game's shapes too, and swapping each `ground-fill.toml` row to water in turn changes that patch only for `0x0370`, whose five faces (`sod-trace`: 195, 74, 72, 14, 196) hold no light sand (88–91, which the `flat:fields` sand quarter and `0x039F`/`0x03A0` draw), 72 and 74 being darker browns of the census's sand family; the shared `flat:fields` sand quarter was the cause, and `0x0370` now draws as `flat:farm`.
- A `load_glb` fault in `kenney/Nature Kit/Models/GLTF format/tree_default.glb`, reported as drawing as a box when an earlier row gave it to 0x0508 (#2028; 0x0508 moved to `tree:lowpoly:round:olive:middark` (#2327) and now draws a `stunt-gen` `tree` row (#3341), and no row names it): `load_glb` reads it as 114 triangles spanning 0.76 x 1.71 x 0.65 m, a tree's shape, so the loader is not the cause.

## First run

Vault, the first five films by upper-case name, at the commit that added the task (`mise run open-model-score -- --vault-only --limit 5`):

| Film | Recall | Actor-in-rock | Missed solid | Framing |
|---|---|---|---|---|
| BALLOON | no contact | 0 | 0 | 1.000 |
| BOMB | 9,511 / 9,511 (100%) | 44 | 0 | 1.000 |
| CTRY | 840 / 878 (95.7%) | 3 | 1 | 1.000 |
| HIGHWAY | 7,626 / 7,628 (99.97%) | 54 | 0 | 1.000 |
| INTRO | 21,251 / 21,285 (99.8%) | 2 | 0 | 1.000 |

In these four contact films recall is 95.7% or more; framing reads 1.000 because the twins mostly share the game's extents, so it is weak evidence yet.
The open problem is `actor_in_rock`, placements a subject passes in the game that our solid boxes would block.
