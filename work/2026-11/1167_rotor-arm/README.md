---
title: "The helicopter's rotor draws solid blades where the capture draws line blades"
started: 2026-11-29
issue: 1167
outcome: "On LOCATION's full-rate recording the rotor's arm follows the slot pass that composed each picture: the row's class against the previous emulated frame's words picks it on 83% of the pictures where var 10 moves, and the film-only rule tried (word `0x12` one tick back) fails the per-frame guard on six target pages with a gain under the one-film bar, so the renderer is unchanged (decision 1, option A); a per-page arm, +0.0029 on LOCATION (Windows lavapipe), is option B, #1353."
---

# The helicopter's rotor draws solid blades where the capture draws line blades

The question: which arm `PLAYONE` drew on each picture of LOCATION's recording, and which rule for word `0x12` reproduces it.
[`journal.md`](journal.md) holds the arm table's method and figures, and what each rule would score on the pinned pages.
[`arm-table.csv`](arm-table.csv) has one line per non-held stream row in the windows and [`arm-gain.csv`](arm-gain.csv) one per scored pinned page; the `.txt` files are the summaries the journal quotes.
The scripts that wrote them stay uncommitted, as the plan says.

Handoff: the finding is in [`angle-bank.md` § 4.1](../../../research/playone-exe/angle-bank.md#41-the-arm-the-reference-recording-draws).
Next: option B (a page's render takes its arm from the capture's words, amending ADR 0057's pairing and the render store's key) is [#1353](https://github.com/neilsh/stunt-reel/issues/1353), for the owner.
