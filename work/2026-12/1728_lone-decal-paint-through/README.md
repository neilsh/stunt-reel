---
title: "A shape decal over no base lets a later decal behind it paint through"
started: 2026-12-24
issue: 1728
outcome: "fixed: every decal writes a pushed-back depth before the decal pass (ADR 0080)"
---

# A shape decal over no base lets a later decal behind it paint through

The fault shows in the Modern look in the largest differences looked at in five of the seven reference films, and more than later decals paint through: smoke and the rotor blur do too ([journal](journal.md)).
A scratch switch that has lone decals write depth removes the faults named there; it is not adopted.
The fix drawn from it, a depth draw of every decal before the decal pass, is [ADR 0080](../../../docs/adr/0080-decals-write-a-pushed-back-depth-before-the-decal-pass.md).
