---
title: "Check raised terrain and ground decals for the eye-plane pivot"
started: 2026-12-01
issue: 1531
outcome: "Class-2 base triangles cross the eye plane on every film, so the world restage now cuts the world draw's base and decal lists as it cuts the ground (ADR 0063, amended); 102 scored frames' SSIM moves, `traintnl` rises by 0.00015 and the other six film means are level to four places."
---

# Check raised terrain and ground decals for the eye-plane pivot

Counted the base and decal triangles crossing `w = near` on every film, then cut them as #1496 cuts the ground; the sweep adopted the cut on every flat-coloured triangle of both lists.
The findings are in [`truncated-vertices.md` § 2](../../../research/parity/truncated-vertices.md#2-the-slide-plane) and [ADR 0063](../../../docs/adr/0063-the-ground-is-cut-at-the-eye-plane-before-it-is-snapped.md), the runs in the [journal](journal.md).

## Handoff

Done in one PR.
