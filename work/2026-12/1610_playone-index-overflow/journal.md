# Journal: what `PLAYONE` does when an archive's id index fills its region

## 2026-12-02: a film needs a few free cache nodes, and an index that leaves none hangs the load

- **Question**: What does `PLAYONE` do with an archive whose id index sits just under, at and over the 10,000-byte region it shares with the cache nodes ([#1610](https://github.com/neilsh/stunt-reel/issues/1610); [`film-load.md`](../../../research/playone-exe/film-load.md) open question 4, [`superset.md`](../../../research/makeone-exe/superset.md) open question 1)?
- **Static reading** (`mise run re-tool -- disasm 0x4B90 0x4C41` and `0x4C41 0x4E10`, `callers 0x4D39`, `0x4DAD`):
  - The index build reads the chunk count once (`0x4BB5 mov cx,[7FECh]`) and keeps it in `CX` around each `rep stosw`, so a slot array written over `0x7FEC` does not change the build.
  - `0x4C0F` takes the node count from the immediate `0x7FEC` (`0x4C13 mov ax,7FECh`), not the count word: `(0x7FEC - [0x0BD8]) / 10`, unsigned.
    It is 0 for every index from 9,992 to 10,000 bytes, where `loop` runs 65,536 times writing `[di+8] = di + 10` every 10 bytes across the whole segment; from 10,002 bytes the build itself zeroes `0x7FEC` (and from 10,004 the word `0x7FEE`, the byte `0x024B` takes in `BL` and the first byte of the `.ALL` path at `0x7FEF`), the node count wraps to about 6,550, and the preload `0x4BF1` reads a count of 0.
  - Ids from `0x8000` up take slot arrays too: `0x4BBD js` skips only the `0x57DC` pointer.
  - A miss reads the chunk, then loops at `0x4CEF..0x4CFA` until a node is free, calling the evictor `0x4DAD`, which walks the MRU list from its tail past locked nodes (flag bit 15) and returns with carry set and nothing freed when every node is locked; the loop ignores the carry.
    `0x4D39` locks the most recently used node and `0x4D45` unlocks an id; two of `0x4D39`'s five callers, the pairs at `0x1D86..0x1D93` and `0x21F2..0x21FF` hold a chunk locked across a far call to `0824:0EC0`.
- **Method**: At `edea12b`, in a cloud session on dosbox-automation (headless), unpatched build, in `<data root>/bench/vault-ctry/1610/`:
  - The own `CTRY.ALL` rebuilt with `mise run make-all -- --film <data root>/corpus/stuntisl/VAULT/CTRY.FLM --name ctry-1610-unpatched --game-root <data root>/builds/unpatched --out …/own` (`cb0e26a8…`, #722's own).
  - Arms from it with `mise run pad-all -- own/CTRY.ALL -o arms/<arm>.ALL --inert N N`: N one-byte chunks from `0xF001`, each `0xF0..0xFF` high byte a new run; `pad-all` now prints each archive's index bytes, and every arm printed the target in the table (hashes in `arms.txt`).
  - Each arm staged as captures stage it (sound stubbed) and played once by a one-off script kept beside the logs: `trace_index.py` reads `DS:0x7FEC`, `0x0BD8`, `0x57C6`, `0x2272`, `0x22B8`, `0x22BA`, `0x57D0`, `0x57D8`, `0x7FEE`, the film clock `0x4896` and whether the `A000` page changed on every frame from 1,275 to 3,400 (or until the clock held for 120 frames); `long_index.py` reads the same words every 35 frames up to frame 9,000, last sample 8,975 (4,200 for the node arms, whose tick 1 is read on a sampled playing frame).
    The dialog keys are pressed on a capture's frames, so the load begins on frame 1,271 as in #722.
- **Result**:

  | Added to own (`--inert N N`) | Index bytes | Nodes | What `PLAYONE` did |
  |---|---|---|---|
  | 2,529 (#722's arm) | 8,210 | 179 | Plays: tick 1 on interrupt 911, the clock holds at 1,342, pages change to frame 3,163, as #722 |
  | 2,922; 3,171; 3,320; 3,370; 3,390; 3,400; 3,405 | 9,000; 9,500; 9,800; 9,900; 9,940; 9,960; 9,970 | 100; 50; 20; 10; 6; 4; 3 | Plays to the end: tick 1 on interrupt 911 (100 nodes) or 912, the clock holds at 1,342, the last sampled page change on frame 3,165 in each |
  | 3,410 | 9,980 | 2 | Stalls: the film starts (tick 1 on interrupt 912) and draws until frame 2,475, film tick about 850; then no page changes to frame 8,975, the last sample, while the film clock runs on to 5,488, past the film's end at 1,342 |
  | 3,415 | 9,990 | 1 | The film clock starts and runs to 5,488 by frame 8,975, but the page changes only once, on frame 1,276 |
  | 3,416; 3,419; 3,420 | 9,992; 9,998; 10,000 | 0 (`loop` 65,536 times) | Hangs at load with the timer stopped: from frame 1,275 to 8,975 every word read is fixed; `0x7FEC`, `0x0BD8`, `0x57C6`, `0x2272` and `0x7FEE` hold their own offset + 2 (`0x7FEE`, `0x0BDA`, `0x57C8`, `0x2274`, `0x7FF0`), the two tick counters `0x22B8` and `0x22BA` offset + 3, and the film clock `0x4896` reads 18,656, neither; identical in the three arms |
  | 3,421 | 10,002 | about 6,553, wrapped | Hangs at load with the timer running: `0x7FEC` reads 0, `0x0BD8` and the film clock hold offset + 2, `0x2272` stays 0, `0x22BA` counts on, no page change after frame 1,276 to frame 8,975 |
  | 3,423; 4,080 | 10,006; 11,324 | about 6,553 and 6,421, wrapped | Hangs at load with the timer running: `0x7FEC` and the path word `0x7FEE` read 0, `0x57C6` still equals `[0x0BD8]` (no node taken), `0x2272` and the film clock stay 0, no page change after frame 1,276 (10,006) or at all (11,324) to frame 8,975 |

  - `[0x0BD8]` read `0x58DC` + the printed index bytes in every arm where the build did not overwrite it.
  - No arm's pages were compared with the own archive's; the arms that play start a tick later than #722's 2,529-chunk arm or on the same interrupt, and `superset.md` § 3 records how a late start changes pages.
- **Verdict**:
  - `[Bounded Observation]`, CTRY, unpatched, one run per arm: `PLAYONE` plays the film to its end with 3 or more free nodes (index up to 9,970 bytes), stalls part way with 2, draws nothing with 1, and never starts the film in the six arms tried from 9,992 to 11,324 bytes.
    So the bound is the nodes the film needs, not the 10,000 bytes: for padding from `0xF001` on CTRY, 3,405 added chunks (3,552 in all) play and 3,410 do not.
  - `[Supported Inference]`: the 1- and 2-node stalls are the miss loop at `0x4CEF`, spinning while every node is locked, since the timer and film clock run on and only the draw stops; the fixed words in the 0-node arms fit the free-list loop's last writes, `[di+8] = di + 10` over every even word, and one more timer interrupt, after which the timer handler stops counting; why it stops was not traced.
- **Ruled out**: the count word's overwrite shortening the index build, since the build keeps its count in `CX`.
- **Open**: what the 10,002-byte and larger arms spin on (the zeroed count makes the preload run 65,536 times; the zeroed path likely makes `0x024B`'s open fail), why `0x57C6` reads `0x58DC` in the 10,002-byte arm, and how many nodes other films need.
