# Journal

## 2026-12-29: Impacts on a shape change

- **Question**: which impacts does "a slot that draws another shape than the tick before is no impact" drop, and is any a real crash?
- **Method**: a temporary log of each impact's shape before it, over 101 films (the 94 scored community films and the 7 reference films), on `7820dd5f` plus the slice; the rows with a shape change are in [impacts-on-a-shape-change.csv](impacts-on-a-shape-change.csv).
- **Result**: 589 impacts, 62 of them on a shape change.
  16 of those fell 0.52 to 1.9 m in the tick, among them aircraft swapped for their wreck after a steep dive (`szilla-sz2`, the `twars2` slot 0 rows).
  46 fell under 0.5 m; some of those lose velocity at 60 to 99 m/s (`collage4-gavin`, `boz-city`, `laborday-flagday2`), so a shallow fast crash can be among them.
  Frames after the dropped impacts at `collage4-gavin` 10598, `amcrisis-ac2` 9500, `egalloc-egalloc6` 2042 and `bomb` 3362 showed no visible difference from main; `twars2-j` 8097, after the one at 8085, loses its green dust cloud.
- **Verdict**: adopted with the plan's condition: a shape change stops an impact only when the slot fell under 0.5 m, since some of the changes are real crashes.
- **Lives in**: [Dust and debris](../../../docs/modern-look-particles.md#dust-and-debris).
