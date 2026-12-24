# Plan: stand-in island layer 1, network and lots, with contact recall

**Issue:** [#1894](https://github.com/neilsh/stunt-reel/issues/1894), option A layer 1 of the community-film options (Neil, 2026-12-06).
**Goal:** community films that drive, land or roll on the island's roads, rails, runways and large flat lots find a stand-in surface there, and a measure says how many of their contacts the stand-in reproduces.

Rules carried over from #1846: no committed extractor; values come from one scratch analysis of the full-island `map-contacts` placements, kept in the project files, and are simplified before they are committed.

Each step is marked **dsh** (DeepSeek-ready) or **Claude**.

## 1. Roads and lots in the features file (dsh)

- `crates/stunt-cli/src/island_features.rs`: parse `[[road]]` (`points`, `width`, as `[[rail]]`) into `IslandFeatures::roads`, and `[[lot]]` (`ends`, `width`, as `[[runway]]`) into a new `IslandFeatures::lots: Vec<Runway>`.
  Same validation as rails and runways.
- `crates/stunt-core/src/world/stand_in.rs`: `lots` is a flat strip, drawn as a ground quad at `y = 0` in a new `LOT_COLOUR`, pushed before the street node (whether a coplanar road then shows over it is checked in the step 4 renders).
  Car roads from film tracks still append to `roads`.
- `IslandFeatures` is built as a literal in `parse_island_features` and in a `stand_in.rs` test; both gain `lots`.
- Tests: parsing both tables, the validation errors, and a world with one lot having its quad.

## 2. Contact recall in `map-contacts` (Claude)

- Add a `--stand-in-island DIR` flag to `stuntreel map-contacts`; it loads `DIR/features.toml` and turns it into stand-in targets:
  every street, road, rail, runway and lot segment becomes flat boxes (`y` 0 to 0) cut into pieces no longer than their width or 16 m, whichever is more, so diagonals stay tight;
  every `[[box]]` becomes a solid box.
- For each film, each subject-tick (the camera or an actor at one tick) with a box or solid contact on a surveyed placement counts once: as **solid** if it touches any placement that is not flat (`size_y >= FLAT_M`, the `flat` column's test), else as **flat**.
  A flat subject-tick is **matched** when the subject's footprint comes within `TOUCH_M` of a stand-in flat piece in `x` and `z`, ignoring height, since the stand-in has no relief until layer 4; a solid one is matched only by a stand-in `[[box]]`, by the 3D gap.
  Stand-in-only subject-ticks count as **extra**.
- The figure is a lower bound for what a render shows: it leaves out the roads a film's own cars lay down (`car_roads`), and the denominator leaves out placements `map-contacts` skips (tap shapes, no extent).
- `recall.csv` gets one row per film: name, `flat`, `flat_matched`, `solid`, `solid_matched`, `extra`; `contacts.json` gains the same per film under `recall`.
  These are counts per film, with no geometry, which Neil allowed committing for community films (2026-12-05); `NOTICE.md` gains a line saying so.
- Tests: a synthetic film tick touching a retail flat tile and the stand-in strip counts matched; one off the strip counts unmatched.

## 3. Layer 1 values (Claude, scratch)

From a full-island `placements.csv` and shape names, in scratch under `/mnt/project-files/1894-island-layer1/`:
- flat road, rail and runway pieces, classed by shape name (placements carry no rotation, so a diagonal piece's box is squarish and the 3:1 test misses it; the name does not), clustered by touching boxes, and traced as the skeleton of their centres on a grid (80 m for motorways, 12 m for town roads, 16 m for rails, 20 m for bridge decks), each chain's points pulled to the mean of the piece centres near them and simplified (Douglas–Peucker, 8 m); spurs under three cells are dropped. Widths are ours: motorway 16 m, town road 8 m, rail 2 m, deck 20 m.
- paved lots and aprons (the concrete, dock, parking and airfield-base placements), merged where they touch, as `[[lot]]` rectangles rounded to whole metres where a cluster of at least 4,000 m² fills 60 % of its box.
  As built, the flat patches of 200 m or more turned out to be fields and woods, not lots; they stay land and wait for layer 3.
The existing grids, runways and rails stay; a new polyline is dropped where every point lies within 8 m of an existing street, rail or runway strip.

## 4. Figures and notes (Claude)

- Run the recall over all 407 community films and the vault films, once with the #1846 file (layer 0) and once with layer 1, in 4 parallel batches.
- Record both in `research/parity/surveys/island-feature-dependence.md`: totals, the share of films above 50 % and 90 % flat recall, and which films gained most.
- `NOTICE.md`: the features file is now the island's road, rail, runway and lot layout at reduced resolution, derived once and simplified; still no shape ids, names, geometry or bytes of a game file.
- Pictures: renders of two community films that drive on new roads, before and after, as PNGs in the thread.
