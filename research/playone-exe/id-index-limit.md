---
summary: "What `PLAYONE.EXE` does when an archive's id index fills the 10,000-byte region it shares with the cache nodes: CTRY plays with 3 free nodes, stalls with 2 or 1, and hangs at load with none."
sidebar_label: "Id index limit"
---
# `PLAYONE.EXE`: An Id Index That Fills Its Region

* **Binary**: unpatched `PLAYONE.EXE`, image offsets; `DS:` offsets are `DGROUP`.
* **Scope**: the limit the chunk cache of [`film-load.md`](film-load.md) § 2 puts on an archive's ids, and what happens past it.

---

## 1. What `PLAYONE` Did

`[Established]` for the code; `[Bounded Observation]` for `CTRY.FLM`, unpatched build, the own `CTRY.ALL` padded with `pad-all --inert N N` (one-byte chunks from `0xF001`), one run per arm on dosbox-automation in a cloud session, 2026-12-02 ([#1610](https://github.com/neilsh/stunt-reel/issues/1610)).

* **The build keeps its count.**
  `0x4BB5` reads `0x7FEC` once and the run loop keeps it in `CX` around each `rep stosw`, so a slot array written over the count word does not shorten the build.
* **No free node from 9,992 bytes.**
  The node count is `(0x7FEC - [0x0BD8]) / 10` with `0x7FEC` an immediate (`0x4C13`), so an index of 9,992 to 10,000 bytes leaves 0 nodes and `loop` runs 65,536 times, writing `[di+8] = di + 10` every 10 bytes through the whole segment.
  From 10,002 bytes the build also zeroes the count word, from 10,004 the word `0x7FEE` (the byte `0x024B` takes in `BL` and the path's first byte at `0x7FEF`), and the node count wraps to about 6,550.
* **A miss waits for a free node.**
  It reads the chunk, then loops at `0x4CEF..0x4CFA` on the evictor `0x4DAD`, which skips locked nodes and returns with carry set, freeing nothing, when every node is locked; the loop ignores the carry.
  `0x4D39` locks the most recently used node, and two of its five callers (`0x1D86`, `0x21F2`) hold a chunk locked across a far call to `0824:0EC0` before unlocking it (`0x4D45`).

| Index bytes | Nodes | What `PLAYONE` did |
|---|---|---|
| 8,210 to 9,970 (8 arms) | 179 to 3 | Played to the end: the clock held at 1,342 |
| 9,980 | 2 | Drew until film tick about 850, then no page to frame 8,975, the last sample, while the film clock ran on past the film's end |
| 9,990 | 1 | Started the film clock but drew no page |
| 9,992, 9,998, 10,000 | 0 | Hung at load with the timer stopped; the DS words read held their offset + 2, the free-list loop's writes, or + 3 (the two tick counters), except the film clock (18,656) |
| 10,002, 10,006, 11,324 | wrapped | Hung at load with the timer running: the count word read 0, the film flag `0x2272` never set, no page drawn |

For CTRY padded this way the limit is the free nodes the film needs, not the 10,000 bytes: it plays with 3 and stalls with 2.
That the 1- and 2-node stalls are the miss loop spinning on a fully locked pool is `[Supported Inference]`: the timer and film clock run on, and only the drawing stops.

_Source: [a film needs a few free cache nodes, and an index that leaves none hangs the load](../../work/2026-12/1610_playone-index-overflow/journal.md#2026-12-02-a-film-needs-a-few-free-cache-nodes-and-an-index-that-leaves-none-hangs-the-load)._

## Ruled out

- **The count word's overwrite shortening the index build.**
  The build keeps its count in `CX` (section 1).

## Open questions

1. What do the arms whose index reaches 10,002 bytes spin on (section 1), and how many free nodes do other films need?
   The zeroed count makes the preload run 65,536 times and, from 10,004 bytes, the zeroed path likely makes `0x024B`'s open fail; neither was traced, nor why the timer stops counting in the 0-node arms.
