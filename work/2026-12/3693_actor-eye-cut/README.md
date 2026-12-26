---
title: "An actor's wall that reaches behind the camera is drawn turned in the parity look"
started: 2026-12-26
issue: 3693
outcome: "Adopted: a game actor reaching behind the eye is cut there before the snap; egalloc5 ticks 7150-7920 rise from 0.856 to 0.938 equal palette indices."
---

# An actor's wall that reaches behind the camera is drawn turned in the parity look

How should the parity look draw an actor's wall that reaches behind the camera ([#3693](https://github.com/neilsh/stunt-reel/issues/3693), part of [#3662](https://github.com/neilsh/stunt-reel/issues/3662))?
Cut it at the eye before the snap, as the world is cut: [`journal.md`](journal.md), [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane), [ADR 0063](../../../docs/adr/0063-the-ground-is-cut-at-the-eye-plane-before-it-is-snapped.md).
