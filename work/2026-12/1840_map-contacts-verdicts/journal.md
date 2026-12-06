# Journal

## 2026-12-06: which films depend on exact island features

**Question**: which films need exact island features, by the verdicts of `stuntreel map-contacts` (#1840).

**Method**: `mise run map-contacts -- --vault-only --out <scratch>` on `main` at commit `0d99863` for the ten vault films; the 407 community films from `corpus/siarchive/Films` were run on `main` after PR 1855 over the film list `catalog/map-contacts/films.txt`, with the thresholds 1 m touch, 10 m near, 32 px framed and 20 m ground run.
The figures are the CSV `films.csv` each run writes; the community CSV is the one summarised, its statistics recomputed from it in Python: verdict counts 350, 28, 26, 3, and over the 350 `contact` films the median 38, nearest-rank 90th percentile 427, maximum 8631, 63 films at 5 or fewer and 142 at 20 or fewer.

**Result**: the vault verdicts are 7 `contact` and 3 `framed`; the first run (before PR 1844's near-row fix) differed only in near counts.
The tables are (the community one in [`community-films.md`](community-films.md)) the CSV columns, with film paths taken from the film list's order and checked against the CSV's film names.

**Verdict**: adopted as a record; no code relied on it yet.

**Lives in**: [`island-feature-dependence.md`](../../../research/parity/surveys/island-feature-dependence.md).

## 2026-12-06: what kind of scenery the community films touch

**Question**: how much more island detail the clean-room stand-in island (#1846) needs for the community films, by the kind of scenery each film touches.

**Method**: a full `stuntreel map-contacts` run on `main` over all 407 community films in 4 parallel shards, merged; per film, the placements with `solid_ticks` or `box_ticks` above 0, split by kind with the rules in [`community-film-kinds.md`](community-film-kinds.md), recomputed in Python from `contacts.csv`, `placements.csv` and `ground.csv`.
The verdicts match the earlier run: 350, 28, 26, 3.

**Result**: 350 films touch island scenery; 53 touch only flat kinds, 71 only flat kinds and big solids, and 279 a low or 3 to 40 m solid; 266 collide with a solid (18,239 film and placement rows, 8,484 distinct placements); 49 have a ground run over ground above 5 m.
The full CSVs hold positions and shape ids, so they stay out of the repository.

**Verdict**: adopted as a record; it sizes the layered stand-in island Neil chose (roads and flat ground, then big solids, then town blocks and trees, then terrain).

**Lives in**: [`community-film-kinds.md`](community-film-kinds.md).
