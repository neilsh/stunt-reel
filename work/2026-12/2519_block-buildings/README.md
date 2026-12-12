---
title: "Open models: 158 block buildings draw the wrong building or look"
started: 2026-12-12
issue: 2519
outcome: "First of two PRs: the stunt-gen `building` template and its reusable parts, 61 block-building rows (58 ok, 3 waived as island-palette limits), and the 14 sand3d tower/house rows deleted; 38 off-film rows follow in a second PR."
---

# Open models: 158 block buildings draw the wrong building or look

B1 of the stunt-gen family ports ([#2514](https://github.com/neilsh/stunt-reel/issues/2514)), working the [plan](https://github.com/neilsh/stunt-reel/issues/2519#issuecomment-7648164583), the owner's [decisions](https://github.com/neilsh/stunt-reel/issues/2519#issuecomment-7648286081) and the [parts amendment](https://github.com/neilsh/stunt-reel/issues/2519#issuecomment-7648559639).

## What landed (first PR)

- `crates/stunt-gen/src/parts/`: plain functions later ports reuse.
  `wall` (rect/octagon footprints, outward wall faces), `roof` (flat, gable, hip, shed, cone, barrel), `front` (door, sign band, emblem, awning), `bands` (face paint: window rows, stripes, checks, merged into few quads), `text` (hand-typed 5x5 glyphs), `tone` (the shade helper moved out of `tree.rs`); `solid::taper_box`.
- `crates/stunt-gen/src/building.rs`: the `building` template, up to four masses on a 0.05 grid, each with a roof, colours, windows, stripes, door, sign text, emblem and awning; detail drops (panes, then strips, then windows, then text) until the row fits its budget.
  `Template::check` refuses rows off the grid, outside the box or not filling it.
- 61 `[[template]]` rows in `data/open/packs/parts.toml`: the 59 on-film ids that graded wrong, plus 0x06EA and 0x06EE, whose sand3d rows were deleted.
- Deleted (decision B1-D2): the 14 sand3d rows no other port lists, 10 in `tower.toml` (0x062C 0x07E3 0x3F45 0x3F46 0x3F47 0x400D 0x4011 0x4012 0x4013 0x4098) and 4 in `house.toml` (0x06EA 0x06ED 0x06EE 0x405D), with their assets, hashes and GLBs.

## Provenance

Every row was drafted by eye from the prop sheet (top, side and front views): mass boxes, heights, roof kinds, colours and markings.
Nothing was read from game faces or vertices, nor from sand3d piece lists.
One caveat: while finding the blocks to delete, the 0x062C piece list in `tower.toml` was seen after its row had been drafted; the row was not changed from it.

Gotcha for later drafting: the sheet's top view draws +x on the left, so boxes read off it must be mirrored (`x -> 1 - x`).

## Grades (blind, Opus sheet-grader)

| Pass | ids | ok | wrong-look | wrong-kind | unsure |
|---|---|---|---|---|---|
| Before, all 158 | 158 | 46 | 83 | 24 | 5 |
| Round 1 | 61 | 50 | 11 | 0 | 0 |
| Round 2 | 11 | 6 | 5 | 0 | 0 |
| Round 3 (5 still wrong) | 5 | 2 | 3 | 0 | 0 |
| **Standing** | **61** | **58** | **3** | **0** | **0** |

The three waived rows want colours the island palette cannot hold: 0x06C3 (grey-mauve huts snap brown), 0x06E1 and 0x408C (pale sage and mint walls snap sand).

Round 3 also graded the 9 non-building ids whose sand3d rows were deleted and now fall back to `building:tower` generators: all wrong (7 wrong-kind or wrong-look tents, gates, gravestones, a smokestack). They move to their family issues per B1-D1.

## Triage (B1-D1)

26 of the 158 ids are not block buildings and move to sibling issues: 0x0471 0x4011 0x4012 0x4013 0x401D 0x4083 0x3F45 0x3F46 0x3F47 0x400D 0x4098 to #2361; 0x3F4A 0x07E7 0x07EE 0x07E3 0x0410 to #2334; 0x05EB 0x05ED 0x0462 0x046D 0x046E to #2345; 0x4008 0x4079 to #2346; 0x4046 0x401C to #2523; 0x4066 to #2522.
That leaves 99 rows, over the 90 of B1-D5, so the port splits in two PRs.

## Next

The second PR drafts the 38 off-film rows: 0x0386 0x4097 0x063F 0x06F9 0x06C4 0x3F4C 0x0605 0x06E4 0x02C7 0x0603 0x06C0 0x0704 0x06BC 0x06FB 0x069C 0x4052 0x06FF 0x06C2 0x0383 0x02D4 0x0385 0x06C6 0x405A 0x0384 0x040F 0x0409 0x06E6 0x0751 0x06F3 0x0640 0x0381 0x0380 0x06F7 0x06E2 0x07E1 0x06EF 0x4058 0x040A.
