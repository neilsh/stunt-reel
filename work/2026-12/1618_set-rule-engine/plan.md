# Plan: read `STUNT.EXE`'s in-flight rule engine

**Issue:** [#1618](https://github.com/neilsh/stunt-reel/issues/1618).
**Goal:** read the code that fires a set's rules while flying, and the code that loads a prop record into the game's actor, and settle from them zoom's scale, method 7, IF `+4`, the stale `change` bytes and `[BK-SET-02]`'s prop bytes.
**Method:** static disassembly of `build/re/stunt_mz.exe` (unpacked from `corpus/stuntisl/NEV_001/STUNT.EXE`), as in [#1608](../1608_set-event-fields/plan.md), with corpus counts on the 36 retail sets; DOSBox-X only where the code cannot say what the player sees.

## Hypothesis to test first

The editor keeps a set's events in one memory block whose handle is at DS `0xC830` (the printer's `0xCAD5`), so the rule engine reaches the same block through the same handle.
Every reader of DS `0xC830` outside the editor's printer and loader is a candidate engine routine.
The prop records are loaded into per-slot actors, so the actor offsets a `change` action writes, set against the loader's copy, give each prop byte its game meaning.

## Steps

1. **Find the engine.**
   `mise run re-tool -- xref 0xC830` and `xref 0xC7EF` (the event count) on the `--mz` image; read the readers outside `0xBF00`–`0xCF60` (the editor).
2. **Read the dispatch.**
   Per IF type, the routine that tests it and the routine that fires a rule; the AND and THEN handler tables it calls through, read from DGROUP; which bits of IF `+3` it sets and tests, and whether anything reads IF `+4`.
3. **Read `change`.**
   The handler's property-to-actor-offset table; which properties take 32 bits; how the bit properties combine the value; where zoom and method land, and what reads them in flight (the camera zoom, the method dispatch).
4. **Read the prop loader.**
   `0xCD61` onward, after the event loader: which record bytes land at which actor offsets, what it recomputes, and the actor stride; then the readers of the actor offsets holding `+0x18`, `+0x35`–`+0x3D` and the unknown flag bits.
5. **Check on the corpus.**
   Each rule the code gives (bits recomputed at load, the stale `change` words) checked over the 36 retail sets' 675 events and their props.
6. **Record.**
   Journal entry; update [`set-events.md`](../../../research/formats/auxiliary/set-events.md), [`set.md`](../../../research/formats/auxiliary/set.md) § 3.1–3.3 and `[BK-SET-02]`/`[BK-SET-03]`, [`sets.md`](../../../research/stunt-exe/sets.md), and the [`set.ksy`](../../../research/formats/auxiliary/set.ksy) docs if a field's meaning changes.
7. **Ship.**
   Fresh review, `mise run check`, PR, merge when green.

## Stop rule

What the code alone cannot settle (what the player sees after a mid-flight `change zoom`) is recorded as narrowed and left for a DOSBox-X run, rather than run here, unless it decides one of the issue's points.
