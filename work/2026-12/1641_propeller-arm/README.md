---
title: "TRAINTNL 683 and 1123 and INTRO 3301 draw a solid propeller where the capture shows flecks or none"
started: 2026-12-02
issue: 1641
outcome: "Explained, no change: the propellers of `0x7F04` and `0x7F1A` pick their arm by `BVGT` on bank word `0x12` like LOCATION's rotor, and the recorded previous-frame words leave all three pages at bank span 0 (solid): 683 and 1123 in the "1 after 1" class, whose arm the words cannot name, and 3301 in the "1 after 2" class, too rare to call."
---

# TRAINTNL 683 and 1123 and INTRO 3301 draw a solid propeller where the capture shows flecks or none

The question: which branch draws the solid propeller on the three `propeller-solid` pages, which rule decides what `PLAYONE` draws there, and whether a change can reach the capture's picture.
[`journal.md`](journal.md) holds the stream reading and the forced-arm measurement; [`pages.csv`](pages.csv) has one line per scored TRAINTNL and INTRO page with its words, class, span and SSIM under each arm, and `images/` the three pages (capture, solid arm, line arm).

Handoff: the finding is in [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4 and § 4.1, and the open part is its Open question 3 (which slot pass composed a page when the words do not say).
The derived-word copies of the two captures are at `<data root>/bench/traintnl/prev-words` and `<data root>/bench/intro/prev-words` in this session's container only; they were not promoted, since they change neither film's target pages.
