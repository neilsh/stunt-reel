# Provenance

Which values an open-model row may take from the game, and how a new one is approved.
Part of the [open-models brief](README.md); which values are game-derived and not relicensed is [`NOTICE.md` § Game-derived data](../../NOTICE.md#game-derived-data), which this page does not restate.

## The rule

Open-model rows (the `data/open/` tables, the `assets/packs/` tables and `[[recipe]]` rows) hold boxes, counts, colours chosen by eye, and the game-derived values `NOTICE.md` § Game-derived data lists.
Any other value read from a game shape's faces or vertices needs Neil's approval and a line in that section before it merges.

Such values include:

- a dump of its faces (`stuntreel export-gltf` and a face or mesh dump), or any extent or fraction read from one;
- a face or vertex colour copied into a row;
- a piece's corners or a part's size measured off the faces.

A kind-based family selects its style with `kind` and keeps `seed` as a row field.
It may add family-specific parameters such as `front`, `style`, `features`, `paint` and `trim`; their names and values are chosen by eye, and never give a part's place or size ([#2559](https://github.com/neilsh/stunt-reel/issues/2559)).
A `building` row's `at` and `second.at`, each building's place on its lot, are an exception, approved by Neil and listed in [`NOTICE.md`](../../NOTICE.md) ([#3701](https://github.com/neilsh/stunt-reel/issues/3701), [#3736](https://github.com/neilsh/stunt-reel/issues/3736)).
A blind-grade `too-close` verdict (a copy of the game shape's masses, roofs and colours) or `same-lettering` verdict (its words) fails a row; `too-close` is waived only by Neil's recorded answer, `same-lettering` by a written reason.

Draft a row instead by kind and box: name what the object is, pick its pieces' kinds, place them by eye in fractions of the box, and choose each colour by eye from the prop sheet.

## Asking for an exception

A family that needs a face-read value asks Neil on a decision card before the pull request merges (#2507); the pull request body links his answer, and the diff adds the `NOTICE.md` line that lists the value.

## Review

The [reviewer](../../.claude/agents/reviewer.md) reads the pull request body and the work folder for how each new or changed row value was made; a face-read value without the approval and the `NOTICE.md` line is `blocking`.

## Evidence

- The rule: generator retro R2 (#2507), accepted by Neil on 2026-12-12; the sand3d tree rows measured off faces were deleted under it (PR 2526).
- What the check of the existing families found: the `stunt-gen/` tree values and the sand3d house, tower and boat rows. The sand3d rows have since been deleted (the pack itself for #2647); the tree values remain listed in `NOTICE.md`. _Source: [#2507 provenance check](../../work/2026-12/2507_open-model-provenance/README.md#provenance-check)._
