# Journal: the stock propeller's arm on TRAINTNL and INTRO (#1641)

## 2026-12-02: the stock propellers gate their blade on bank word 0x12 like LOCATION's rotor

- **Question**: which branch of the aircraft's stream draws the solid propeller the `propeller-solid` sheets show at TRAINTNL 683 and 1123 and INTRO 3301.
- **Method**: `main` at `fc49d38`; `target/release/stuntreel sod-trace` on shape `0x7F04` from the TRAINTNL capture's `TRAINTNL.ALL` and `0x7F1A` from the INTRO capture's `INTRO.ALL` (the slot-0 aircraft at those ticks, by `stuntreel film-slots`), each the shape's whole stream.
- **Result**:
  - `0x7F04`: `PUSHCENTRE; MOVECENTRE 0168; PUSHRELMAT; ROTZ 0014` (`0x1D06..0x1D0E`), then `BVGT 0012 0FA0 000A` at `0x1D12`; below the threshold it falls through to `GOSUB` `0x1E72`, the solid blade.
  - `0x7F1A`: `ROTZ 0014` at `0x1C96`, then `BVGT 0012 1770 000A` at `0x1C9A`.
  - So the propeller turns by `ROTZ` on word `0x14` and picks its arm by `BVGT` on word `0x12`, the rotor's pattern (`angle-bank.md` § 4), with threshold `0x0FA0` (var 10 moving 16 or more since the previous frame) on `0x7F04` and `0x1770` (24 or more) on `0x7F1A`.
  - Which arm is the solid blade and which the flecks is read from the forced-arm renders of the next entry, not from the stream.
- **Verdict**: control; the solid propeller is the slow arm, drawn because word `0x12` is 0 on every page of a capture without previous-frame words.
- **Lives in**: [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4.

## 2026-12-02: the recorded words leave all three pages at span 0

- **Question**: do TRAINTNL's and INTRO's recorded previous-frame words give the three pages bank span 1 (the line arm under #1353's rule), and what does each arm score per page.
- **Method**: `main` at `fc49d38`, canonical lavapipe in a cloud session (`llvmpipe (LLVM 20.1.2, 256 bits)` in every report), `--software-only`.
  - Words: `mise run cloud-assets -- fetch captures-video-traintnl captures-video-intro`, then `mise run video-derive -- prev-words <film> --out <data root>/bench/<film>/prev-words`: TRAINTNL 112 of 112 pages derived and INTRO 347 of 347, 0 without a log row and 0 whose own words differ from the log (copies' digests `19b573a0…` and `e8ac732a…`); not promoted.
  - Forced arms: a temporary switch `DBG_PROP_ARM` (not committed) in `Vm::bvgt` that takes `BVGT`'s branch on operand `0x12` at 1 and never takes it at 2; `mise run parity -- --films traintnl,intro --software-only` without it and at 1 and 2, against the pinned captures; the unforced render equals the forced solid one on every page.
  - An uncommitted script joined each scored page's SSIM under each arm with its words, its class (the page's ticks word after the previous emulated frame's, `+gap` when `slot_clock - slot_ticks` is not the previous frame's clock) and `CapturedFrame::bank_span`; it wrote [`pages.csv`](pages.csv) (`better` is `same` when the arms differ by under 0.0001).
  - LOCATION's split was counted the same way from #1167's [`arm-gain.csv`](../../2026-11/1167_rotor-arm/arm-gain.csv) forced-arm SSIMs and #1353's [`pages.csv`](../../2026-11/1353_rotor-arm-per-page/pages.csv) words.
- **Result**:
  - All three pages take span 0 (solid): 683 and 1123 are one-pass rows with ticks word 1 after another with 1, 3301 one with 1 after 2.
    TRAINTNL has 1 span-1 page of 112, where the arms do not differ; INTRO 35 of 209 scored, where the line arm would change the film mean by -0.0000384.
    So promoting the words changes neither film's targets.
  - The line arm scores higher on all three: 683 0.924782 to 0.930282, 1123 0.922007 to 0.929925, 3301 0.949707 to 0.956373; the pictures ([683](images/traintnl-683-propeller-arm-solid-vs-line-fc49d38.png), [1123](images/traintnl-1123-propeller-arm-solid-vs-line-fc49d38.png), [3301](images/intro-3301-propeller-arm-solid-vs-line-fc49d38.png); capture, solid, line) show the line arm as the capture's short flecks.
  - In the "1 after 1" class the line arm scores higher on 22 TRAINTNL pages and the solid on 4 (44 equal), on INTRO 36 and 19 (15 equal), on LOCATION's scored pages 14 and 16 (214 equal); #1167 counted LOCATION's labelled pictures in this class 108 solid to 103 line.
  - "1 after 0" leans solid: INTRO 34 to 1, TRAINTNL 3 to 1, LOCATION 27 to 2.
  - The line arm on every page moves TRAINTNL from 0.9605414 to 0.9608230 (+0.0002816) and INTRO from 0.9568537 to 0.9572541 (+0.0004004).
    Drawing the "1 after 1" class line, with every other page as today, is estimated at +0.0004698 on TRAINTNL, +0.0007985 on INTRO and -0.0001095 on LOCATION, from the per-page SSIMs; its worst page falls by 0.009222 (TRAINTNL) and 0.007699 (INTRO).
  - 3301's "1 after 2" class is rare: its line arm scores higher on 1 TRAINTNL and 2 INTRO pages (none solid), and on LOCATION's scored pages 2 line, 1 solid, 9 equal; the "1 after 1" rule above does not reach it.
- **Verdict**: negative; no change. The words cannot name the arm on 683 and 1123, 3301's class has too few pages to call, and a per-class line rule would be heuristic, under the heuristic film-mean bar on every film, falling on LOCATION, and would need both captures promoted to carry the words.
- **Lives in**: [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4.1 and Open questions.
