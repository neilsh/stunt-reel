---
title: "Distill docs/quality-gate.md"
started: 2026-12-19
outcome: "The page states the gate, CI and the Windows test flakes as current truth; its dated observations and investigation narrative moved to journal.md, and running the gate under a harness deadline moved to how-to guides"
---
# Distill `quality-gate.md`

[`docs/quality-gate.md`](../../../docs/quality-gate.md) was 23,345 bytes, over its 20,480-byte budget (`mise run doc-health`).
Its dated observations (gate durations on one host, the #1910 timing and SIGILL runs) and the narrative of the Windows `PermissionError` and concurrent-gate investigations moved, verbatim, to [`journal.md`](journal.md), each cited from the finding it supports.
The routes for running the gate under a capped harness call moved to [Run the gate under a harness deadline](../../../docs/howto/run-the-gate-under-a-harness-deadline.md), and verifying the Pages attestation to [Verify a site release](../../../docs/howto/verify-a-site-release.md).
The page's remaining text is undated reference on the gate, the hooks and CI, which is why it stays near its budget rather than at three quarters of it.
