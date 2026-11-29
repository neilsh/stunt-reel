---
title: "README shows a short composite clip of a CTRY flyover"
started: 2026-11-29
issue: 1369
outcome: "The root README.md shows a 10 s composite clip of the CTRY flyover (capture, Mode 13h, modern and diagnostic panels) as a poster linked to the committed mp4; GitHub offers no upload of a user-attachments video through gh or the REST API, so the owner may swap in an inline URL by hand."
---

# README shows a short composite clip of a CTRY flyover

Issue #1369: the root [`README.md`](../../../README.md) shows no picture of what the project does, so it carries a poster still linked to a short clip of the `CTRY.FLM` flyover.

## Purpose

Both files illustrate the project for a README reader: a captured screen of the original player's `CTRY.FLM` beside this project's Mode 13h, modern and diagnostic renders of the same moments.
They hold only what the screen showed, nothing extracted from game files, and follow [`NOTICE.md`](../../../NOTICE.md#illustrative-comparison-images-and-videos): at most 10 s of captured footage, the capture only beside our render, and a committed clip of at most 2 MB.

## Files

Both were rendered from the tree of `main` at `5644e220` (which holds #1355's modern surface detail), with `mise run composite-video -- --film ctry --views capture,mode13h,modern,diagnostic --columns 2`.
That renders the whole film (27.9 s); the clip is its 9.0 s to 19.0 s, cut and re-encoded with `ffmpeg` (`-ss 9 -t 10`, libx264 `-crf 24`), so it holds 10 s of captured footage.

- [`ctry-readme-flyover.mp4`](images/ctry-readme-flyover.mp4): 1920x1200, 10 s, 1.5 MB.
  Panels, left to right and top to bottom: capture, Classic (Mode 13h), Modern, Diagnostic.
- [`ctry-540-readme-flyover.png`](images/ctry-540-readme-flyover.png): the poster, one frame of the clip at film tick 540 (the capture's own clock reads 00:10.80), scaled to 1280x800, 301 KiB.

In the Mode 13h panel the ground below the horizon is one flat blue, where the capture shows green ground and hills (the README's status table notes that terrain colours do not match yet).

## Inline player

A committed mp4 plays only as a link in a GitHub README; GitHub plays a video inline only from a `user-attachments` URL.
`gh` and the REST API offer no upload for one: the PR body records what was tried.
The owner may drag the clip into a GitHub edit of `README.md` to get an inline URL and swap it in.
