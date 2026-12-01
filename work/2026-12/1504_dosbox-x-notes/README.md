---
title: "Lift page timing out of capture.md and merge the three DOSBox-X notes"
started: 2026-12-01
issue: 1504
outcome: "Landed in #1508 (page timing lifted into research/playone-exe/page-timing.md) and #1519 (the three DOSBox-X notes merged into dosbox-x-legacy.md, the other two kept here as frozen records)."
---

# Lift page timing out of capture.md and merge the three DOSBox-X notes

Item 6 of the 2026-12 docs and research restructure, in two pull requests.

1. Lift `capture.md` § 4's page-timing findings (the one-tick page lag, ADR 0057's slot-word pairing, #1232's stale reads, LOCATION's settings-dependent offsets), with their `Ruled out` and `Open questions`, into [`research/playone-exe/page-timing.md`](../../../research/playone-exe/page-timing.md), and retarget every citation of them, ADR 0057's and ADR 0021's included.
   The text moves verbatim apart from its cross-references.
2. Merge `capture.md`, `capture-speed.md` and `dosbox-x-legacy.md` into one `dosbox-x-legacy.md` under about 15 KB, relinking with `mise run move-docs`.

The second pull request moved `capture.md` and `capture-speed.md` here unchanged apart from their links ([`capture.md`](capture.md), [`capture-speed.md`](capture-speed.md)), as frozen records of what the merged note condenses; [`moves.toml`](moves.toml) maps each of their sections to the `dosbox-x-legacy.md` section that now holds it.
Links from other dated records to the two notes point at these frozen copies, so their section numbers still hold; links from current notes go to the merged note.
