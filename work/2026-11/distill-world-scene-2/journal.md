---
title: "Journal: distill world-scene.md, second pass"
---
# Journal

## 2026-10-23: the earlier memory scans

**The earlier memory scans** (2026-10-23/24): they looked for a display-list stream of `0x995C`/`0x9A24` words in conventional memory.
The ground was never in that form, so "no resident list" was true but beside the point.
`[Bounded Observation]` for the searches, one emulator (DOSBox-X) and the dumps under `build/re/mem` and `build/scratch`: a search on 2026-10-23 (`728b9ab`) over 72 dumps (rounds 5 and 6 and `build/re/mem`), the first for handler IPs and slot aliases, found none; the second (`87b284a`) found the relocated ground stream absent from all 96, `0x995C` at no hit and `0x9A24` at two, which the log does not explain.
The notebook concluded the list lies outside the 16 dumped segments, in the EMS page frame or the 4 KiB segment tail the `0xF000`-byte dump skips (log: "item 1 needs the EMS page frame or the 4 KiB tail").
The image region `0x23200-0x24E80` they flagged as "a serialised scenery program" is the tree.
Their remarks on two other regions were static readings with no recorded measurement: `0x2D500-0x2F000` as "10-12-byte nodes with forward links that are not image addresses, consistent with a template relocated by the loader" (the source of the "loader-relocated" wording `memory.md` section 4 once carried), and `0x25xxx` as a template, "not a colour map".
Both lie inside the tree copy, image `0x22860` to its end `0x30F4C` (`[Established]`, [`scenery.md`](../../../research/formats/auxiliary/scenery.md) section 1: 29,558 words from `0x22860`), so they are tree data, not a loader template; what the `0x2E380` tables are within the tree is undecoded.
_Found 2026-10-23/24; see the [parity log](../../2026-10/parity-log/log.md) rows of those dates._

**Lives in**: [`research/playone-exe/world-scene.md`](../../../research/playone-exe/world-scene.md) `## Ruled out`.
