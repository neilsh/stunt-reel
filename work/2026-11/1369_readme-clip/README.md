---
title: "README shows a short composite clip of a CTRY flyover"
started: 2026-11-29
issue: 1369
outcome: "The root README.md shows a 10 s composite clip of the CTRY flyover (capture, Mode 13h, modern and diagnostic panels) as a poster linked to the committed mp4; gh can upload a video to user-attachments only by posting it in an issue or PR body or comment (`--attach`), so the owner may swap in an inline URL later."
---

# README shows a short composite clip of a CTRY flyover

Issue #1369: the root [`README.md`](../../../README.md) shows no picture of what the project does, so it carries a poster still linked to a short clip of the `CTRY.FLM` flyover.

## Purpose

Both files illustrate the project for a README reader: a captured screen of the original player's `CTRY.FLM` beside this project's Mode 13h, modern and diagnostic renders of the same moments.
They hold only what the screen showed, nothing extracted from game files, and follow [`NOTICE.md`](../../../NOTICE.md#illustrative-comparison-images-and-videos): at most 10 s of captured footage, the capture only beside our render, and a committed clip of at most 2 MB.

## Files

Both were rendered from the tree of `main` at `5644e220` (which holds #1355's modern surface detail), with `mise run composite-video -- --film ctry --views capture,mode13h,modern,diagnostic --columns 2`.
That renders the whole film (27.9 s); the clip is its 12.0 s to 22.0 s, cut, scaled to 1280x800 and re-encoded with `ffmpeg` (`-ss 12 -t 10`, libx264 `-crf 26`), so it holds 10 s of captured footage.
It runs from the aircraft over open ground, past hills and a post, to a barn and trees.

- [`ctry-readme-scenery.mp4`](images/ctry-readme-scenery.mp4): 1280x800, 10 s, 1.5 MB.
  Panels, left to right and top to bottom: capture, Classic (Mode 13h), Modern, Diagnostic.
- [`ctry-925-readme-scenery.png`](images/ctry-925-readme-scenery.png): the poster, one frame of the clip at film tick 925 (the capture's own clock reads 00:18.50), scaled to 960x600, 426 KiB.

## Inline player

A committed mp4 plays only as a link in a GitHub README; GitHub plays a video inline only from a `user-attachments` URL.
`gh` and the REST API offer no upload for one: the PR body records what was tried.
The owner may drag the clip into a GitHub edit of `README.md` to get an inline URL and swap it in.
