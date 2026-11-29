---
title: "The rotor's arm per page: take word 0x12's arm from the capture's slot words"
started: 2026-11-29
issue: 1353
outcome: "A page whose slot words, against the previous emulated frame's, are neither stale nor one pass on is drawn with word `0x12` over the tick before (bank span 1), which reproduces #1167's `W` on the 174 scored LOCATION pages its arm table covers and raises LOCATION by +0.0028714 on Windows lavapipe with no scored frame falling by more than 0.025."
---

# The rotor's arm per page: take word 0x12's arm from the capture's slot words

The question: does drawing each LOCATION page with the arm its slot words and the previous emulated frame's name (#1167's `W`) hold the 0.025 per-frame guard on the words the capture records, and what does it score.
[`journal.md`](journal.md) holds the check of the recorded words against `W` and the measurement; [`pages.csv`](pages.csv) has one line per pinned page and [`judge.txt`](judge.txt) the judge's output.

Handoff: the rule is `CapturedFrame::bank_span` and the finding is in [`angle-bank.md` § 4.1](../../../research/playone-exe/angle-bank.md#41-the-arm-the-reference-recording-draws).
The promoted LOCATION capture (`ab4f7017…`) is in the data root's capture store; the one it replaced (`088ab90c…`) is kept at `<data root>/bench/location/pinned-088ab90c`.
For the owner: upload the `captures` bundle `manifests/cloud-assets.toml` now pins (`mise run cloud-assets -- upload captures`), and review the `references.toml` row and the ADR 0057 amendment.
