---
summary: "Per film, which island features it touches, passes near, frames or walks on, by stuntreel map-contacts: 350 of 407 community and 7 of 10 vault films touch a placement; counts only, no shape names."
---

# Which Films Touch Island Features

`[Bounded Observation]`.
A film that touches an island placement may need that placement to be where the original put it; a film that touches none can run on any island.
The verdicts below measure the touch, not the need.
This note holds each film's verdict and counts, never a position, shape id or shape name, so it carries no game geometry ([`NOTICE.md`](../../../NOTICE.md)).
Film paths are listed as the corpus names them.

## Method

`stuntreel map-contacts` (issue #1840; run through `mise run map-contacts`) builds the island once and samples each film's timeline with no renderer.
Placements that are stand-ins, tap-anchored or without a shape extent are skipped.
At each tick the subjects are the camera eye and every drawable actor with a nonzero shape id, as its shape's extent box through its world matrix; an actor with no drawn extent falls back to a point box (the `point_ticks` column of the tool's CSV).
Each subject is tested against the remaining placements' extent boxes and collision solids.
A subject touches a placement within 1 m of its collision solid or its extent box, and passes near within 10 m of the extent box.
A placement is framed when an estimate from its bounding sphere gives at least 32 px: the sphere's centre must be in front of the camera and within 189 px of the page centre (half the 320x200 diagonal), the size is capped at 320 px, and an eye inside the sphere counts as 320 px.
The estimate ignores occlusion and does no drawing.
A ground run is a maximal consecutive stretch of ticks with a subject within 1 m of the ground, the camera eye included; ground height is 0 where no terrain plane is near, so a camera or an off-map actor can make a run.
The per-film counts are placements, not ticks: each placement counts once however many ticks it is touched.
The Ground path column is the sum of the film's ground runs; the `ground` verdict needs one run of at least 20 m.

## Verdicts

The verdict is the first that holds, in this order:

| Verdict | Holds when |
|---|---|
| `contact` | An actor or the camera touches at least one placement. |
| `ground` | Nothing is touched, and one ground run's path is at least 20 m. |
| `framed` | Neither of those, and at least one placement is framed. |
| `free` | None of those: no contact, long ground run or framed placement. It can still pass near placements or have short ground runs. |

## Results

Community films: 407 from `corpus/siarchive/Films`, run on `main` after PR 1855 on 2026-12-06 with the thresholds above, which Neil confirmed.
No film errored.

| Verdict | Films |
|---|---:|
| `contact` | 350 |
| `ground` | 28 |
| `framed` | 26 |
| `free` | 3 |

Of the 350 `contact` films, the contact-placement count has median 38, 90th percentile 427 (nearest rank) and maximum 8631.
63 of them touch 5 placements or fewer, and 142 touch 20 or fewer.

Retail vault films: the ten films of `corpus/stuntisl/VAULT`, run on `main` at commit `0d99863` (after PR 1844's near-row fix) with the same thresholds.
Seven are `contact`, three `framed`.
An earlier run before the near-row fix gave the same verdicts and lower near counts for `BOMB.FLM` (90 against 91) and `HIGHWAY.FLM` (62 against 103).

### Retail vault films

| Film | sha256 | Ticks | Verdict | Contact | Near | Framed | Ground runs | Ground path (m) |
|---|---|---:|---|---:|---:|---:|---:|---:|
| `BALLOON.FLM` | `e09ef7b1` | 1192 | framed | 0 | 1 | 58 | 1 | 0.14 |
| `BOMB.FLM` | `c989bd08` | 3730 | contact | 44 | 91 | 384 | 9 | 163.56 |
| `CTRY.FLM` | `5944bc24` | 1342 | contact | 4 | 14 | 126 | 2 | 71.69 |
| `HIGHWAY.FLM` | `7e35947c` | 1122 | contact | 54 | 103 | 102 | 15 | 914.61 |
| `INTRO.FLM` | `8dc8dd61` | 3822 | contact | 2 | 4 | 263 | 38 | 861.49 |
| `LAND.FLM` | `f05bed9b` | 1136 | contact | 7 | 10 | 210 | 9 | 321.49 |
| `LOCATION.FLM` | `577e8ae2` | 8266 | contact | 13 | 298 | 2464 | 6 | 0.09 |
| `PLANES.FLM` | `963ba7c1` | 1240 | framed | 0 | 0 | 8 | 1 | 0.00 |
| `TOD.FLM` | `ec02ea6b` | 1417 | framed | 0 | 0 | 37 | 0 | 0.00 |
| `TRAINTNL.FLM` | `43ea1c5f` | 1243 | contact | 54 | 138 | 174 | 9 | 1095.54 |

### Community films

The 407-row table, one row per film under `siarchive/Films/`, is kept in the work folder to keep this note under its size budget.

_Source: [Community films table](../../../work/2026-12/1840_map-contacts-verdicts/community-films.md)._

_Source: [2026-12-06: which films depend on exact island features](../../../work/2026-12/1840_map-contacts-verdicts/journal.md#2026-12-06-which-films-depend-on-exact-island-features)._

## Open model recall

`stuntreel map-contacts --open-models DIR` (issue #1894) replays each film's contacts against the clean-room open-model island: a subject-tick (the camera or one actor at one tick) touching a flat placement counts as reproduced when its footprint comes within 1 m of an open model road, rail, runway, lot or water strip in `x` and `z`, height ignored; one touching a placement that is not flat counts as reproduced only within 1 m of an open model `[[box]]`.
A flat placement is one under 0.05 m tall; a subject-tick touching any taller placement counts as solid only, and one that only passes near counts in neither.
The figure counts footprint overlap with height ignored and leaves out the roads a film's own cars lay down, so it is neither an upper nor a lower bound on what a render shows.

Run on all 407 `siarchive/Films/` films and the 10 `stuntisl/VAULT` films at commit `5e306e4`, layer 0 the #1846 file and layer 1 the #1894 file:

| | Layer 0 | Layer 1 |
|---|---:|---:|
| Flat subject-ticks reproduced (of 18,330,677) | 5,246,050 (28.6 %) | 11,199,000 (61.1 %) |
| Solid subject-ticks reproduced (of 9,858,629) | 169,075 (1.7 %) | 169,075 (1.7 %) |
| Films with flat recall of 50 % or more (of 311 with flat contacts) | 103 | 206 |
| Films with flat recall of 90 % or more | 66 | 152 |

Layer 1 adds no solid, so solid recall is unchanged; big solids are layer 2.

_Source: [per-film recall table](../../../work/2026-12/1894_island-layer1/recall.csv), [#1894 work folder](../../../work/2026-12/1894_island-layer1/README.md)._

## Ruled out

None yet.

## Open questions

1. Whether a verdict of `contact` on a few placements (63 films touch 5 or fewer) needs those placements exact, or only an object of their size nearby: the counts do not say.
2. The community table has not been re-run on `0d99863`; the vault re-run is the only one at that commit.
