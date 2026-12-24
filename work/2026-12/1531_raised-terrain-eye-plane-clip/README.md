---
title: "Check raised terrain and ground decals for the eye-plane pivot"
started: 2026-12-01
issue: 1531
outcome: "The world restage now cuts the world draw's ground, base and decal lists at the eye plane and PLAYONE's four side planes (ADR 0063, amended); against main six film means rise by up to 0.0009 (land) and traintnl falls by 0.0001, within noise."
---

# Check raised terrain and ground decals for the eye-plane pivot

Counted the base and decal triangles crossing `w = near` on every film, then cut them as #1496 cuts the ground; the sweep adopted the cut on every flat-coloured triangle of both lists.
The owner saw `intro` 2432's grass edge turn ragged under that cut; the trace points at its crossings, a tenth of a metre ahead of the eye (inferred, mechanism untested), so the cut also takes `PLAYONE`'s side planes, which the owner chose.
The findings are in [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane) and [ADR 0063](../../../docs/adr/0063-the-ground-is-cut-at-the-eye-plane-before-it-is-snapped.md), the runs in the [journal](journal.md).

## Handoff

Done in one PR.
