# Plan: trace PLAYONE's flat aircraft faces (#1628)

**Question** ([`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) open questions 3 and 5): on the paired shading frames, what does `PLAYONE` draw on the over pixels off our walked faces and on the under pixels no traced Gouraud polygon gives, and so which of our primitives (flat fill, outline quad, walked face past its span) makes each over pixel?

**Done when** the note gives the over and under split with sources; any renderer change goes in its own follow-up issue.

## What we know

- #1552's plan traces only Gouraud polygons (`GVPOLY`, `GVPOLY16` at their span builder); its replay through `walk.py` gives the capture on 92.5% to 99.0% of the pixels it covers on six frames, and #1594 paired BOMB 1277 and LOCATION 1233.
- The flat filler `0x7571` (driver slot `[0x2246]`) is called from the gateway's five sites: `0x8027` and `0x8038` in `0x8010`, `0x8052` and `0x8062` in `0x8040`, and `0x806E` in `0x8069`; each first sets `DS = 0x0D51`.
  `0x8010` loads `SI` from `[work:0x1952]` itself and `CX` from `[0x41E8]`; `0x8040` (whose one direct caller, `0xA49C`, hands it a table kept at `[slot + 0x423E]` by `0x9B87`) takes `SI` from its caller and `CX` from `[0x41E8]`; `0x8069` (whose one direct caller, `0xBF76`, is the ground leaf) takes both from its caller; `0x8038` and `0x8062` are the shadow-mode calls, colour 0.
  At the call `SI` is on a span table: `x0, x1, y0, y1`, a link word, then `y1 - y0 + 1` rows of `(left, right)`, both ends inclusive ([`sod-vm-spans.md`](../../../research/playone-exe/sod-vm-spans.md#polygon-spans-include-both-ends)); the filler clips each span to `[0x2294]..[0x2296]` and, when the link is not 0, draws the table it names in the same call (`0x7588`, `0x75C7`).
- Other driver slots draw other things: lines through `[0x2244]` (`0x7FE4`, `0x7FF4`, colour in `DI`), dots through `[0x2248]` (`0x8009`).
- `ES` at the gateway is still the caller's stream segment, which #1552's reader already uses to tie a polygon to its object.

So one break per driver call, capturing `DS:SI` (the table) and the registers (`CX` the colour, `ES` the object), gives each flat polygon's spans before the filler's clip and before later paints cover it: no corner port is needed.
A table whose link is not 0 is counted and reported, not followed.

## Steps

1. **Plan** `tools/dosbox-x/plans/aircraft-flat-spans.toml`: #1552's probes unchanged, plus `flat` breaks on the gateway's three `call [0x2246]` sites outside shadow mode (`0x8027`, `0x8052`, `0x806E`; the shadow sites `0x8038`, `0x8062` too, for the actor's shadow) capturing `mem:DS:SI:810` (200 rows).
   The Patch #3 offsets come from `patch3.md`'s mapping or the tool's refusal; a first smoke run on BOMB 1277 checks the table header (`x0 <= x1`, `y1 - y0 < 200`, the link word) and counts flat hits per frame.
2. **Cost check.** Scenery draws through the same gateway, so the flat breaks fire for every scenery polygon too, and each hit costs about one debugger slice (5 ticks of guest time), which spaces the traced frames further apart and can stop a frame pairing.
   A hit's cost is not measured (a verb answers at a slice boundary about 50 ms apart, `dosbox-x-legacy.md` § 5).
   If the smoke run's frames come more than about 10 ticks apart or none pairs at 90%, `debug-x` needs a new gate, which `plan.py` does not have (it arms only at the dialog or a tick): a probe armed when the actor-object break hits and disarmed at an address after the actor's draw returns (to be read; `0x1D92` is only the instruction after the call), so only actor polygons are traced, with tests in `python/tests/`; that is a tool change of its own, and the plan stops to weigh it then.
3. **Reader** `tracefile.py` in this folder: #1552's reader extended to keep every flat table and Gouraud polygon in hit order per object, flat ones as `{"kind": "flat", "colour": CL, "rows": {y: (l, r)}}`.
4. **Pairing.** Trace the eight paired frames (BOMB 958, 1277, 1904, 2850, 3158, LOCATION 134 and 1233, LAND 12) at #1552's and #1594's arm ticks, three to five runs each (#1594 paired LOCATION 1233 in 1 of 4 runs that drew it and BOMB 1277 in 3 of 6, and the extra hits may lower that, so fewer than eight may pair); replay each traced frame's actor objects in draw order (Gouraud by `walk.py`, flat by its spans) and pair it with the capture by the agreeing share over the pixels it paints, as #1552 did, now over flat pixels too; a frame pairs at 90% or more.
   BOMB 1585 and INTRO 1002 are tried once each if a run of these comes cheap; they are not required.
5. **Our side.** Render the eight at `main` with #1552's `DBG_CORNER.diff` switch (base and face-ordinal stores) and #1499's outline-free render (`base-nol`) to tell an over pixel covered only by an outline quad; #1552's `classes.py` gives the over, under and crease sets.
6. **Attribution** `attribute.py`: for each over pixel, whether `PLAYONE`'s paired actor paint covers it (flat, Gouraud, or nothing), and which of our primitives does (walked face, flat fill, outline only); for each under pixel, which `PLAYONE` primitive paints it and with what colour.
   An over or under pixel is attributed only on a paired frame, so an unpaired frame is never read as a missing face; a traced table no face of ours matches, and a face of ours no table matches, are counted apart.
   Match our flat faces to traced flat tables by colour and overlap within the object, and for a matched face count rows where our fill (with and without outlines) runs past or short of `PLAYONE`'s span, at each end.
7. **Record.** Journal entry with raw outputs in `raw/`; `aircraft-shading.md` section 1 gets the split and its sources, open questions 3 and 5 rewritten, ruled-out items added; `debugger-plans.md` if the gate is added; `memory-map-main.md` the gateway's `SI` table and colour if read anew.
   A renderer change the split points to becomes a follow-up issue.

## Risks

- **Pairing.** The extra hits change which ticks `PLAYONE` draws; the gate in step 2 is the fallback, and frames that will not pair are reported as such.
- **Tables wider than 200 rows** (a polygon near the camera): the header shows it, and the capture length rises for that frame.
- **Scope.** Aircraft code and research only: #1613 (terrain lines), #1624 (cut timing) and #1626 (explosion) run in parallel.
