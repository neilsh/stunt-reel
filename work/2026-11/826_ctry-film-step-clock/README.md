---
title: "research: date CTRY's padded-archive viewpoint pages by the film step's clock"
started: 2026-11-28
issue: 826
outcome: "Varying lag, not carried view state: the slot words a capture logs carry the film step's own clock reading (DOSBox-X, 817 of 817 frames), and dated by them #348's own and padded CTRY captures are a tick apart on all 23 viewpoint pages and at the same tick at all 88 other shared tags; paired by those words the arms' curves fit shift 0 wherever the fit decides. The tag pairing t - 1 put one page of each viewpoint pair a tick off; the render_tick pairing follows the words. The frame's far, word-table and register calls read no other clock as far as resolved, and nothing in CTRY reads bank word 0x10. Recorded in film-load.md § 5."
---

# research: date CTRY's padded-archive viewpoint pages by the film step's clock

The second folder for #826; the first, [`826_ctry-padded-viewpoint`](../826_ctry-padded-viewpoint/README.md), is frozen with PR #1057's partial result.
This one dates each captured page of #348's own and padded CTRY captures by the slot words the capture harness now logs (ADR 0057), ties those words to the film step's reading of the clock on DOSBox-X (plan `tools/dosbox-x/plans/slot-clock.toml`), and reads the frame's far, word-table and register calls for other clock reads.
The experiments are in the [journal](journal.md); the findings in [`film-load.md`](../../../research/playone-exe/film-load.md) § 5, [`capture-dosbox-automation.md`](../../../research/playone-exe/capture-dosbox-automation.md) open question 15 and [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 5.

## Handoff

Done: the issue's questions.
Left, in `film-load.md` open question 1: what sets each frame's lag after a later start, and the calls through an object's words, the deferred-call queue's handlers and the XMS driver, unread for a clock read; in `capture-dosbox-automation.md` question 15, whether the words date the cross-setting pages of the other films.
Scratch (not committed): recaptures in `<data root>/scratch/826/cap/<own | padding>-2`, DOSBox-X runs in `<data root>/scratch/826/runs-slot/`, scored reports in `build/scratch/826/`.
