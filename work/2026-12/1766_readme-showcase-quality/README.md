---
title: "README showcase plays at 1280x800 under a 5 MB clip cap"
started: 2026-12-04
issue: 1766
outcome: "NOTICE.md's committed-clip cap rose from 2 MB to 5 MB (with the prek check), and the README showcase is a 1280x800 two-pass H.264 encode whose INTRO clip runs on to the planes passing."
---

# README showcase plays at 1280x800 under a 5 MB clip cap

Issue #1766: Neil asked for better quality in the README showcase of [#1757](../1757_readme-showcase-refresh/README.md), with a 5 MB limit, and for its INTRO clip to include the planes flying past each other.

## Decisions

- Neil raised the committed-clip cap in [`NOTICE.md`](../../../NOTICE.md#illustrative-comparison-images-and-videos) from 2 MB to 5 MB; the `check-added-large-files` hook for clips in `prek.toml` follows it (`--maxkb=5120`).
- The 10 s limit on captured footage per clip is unchanged.

## Files

The same renders as #1757 (`main` at `8590c8e`, the commands of [#1743](../1743_readme-showcase/README.md#files)), with clip 1 lengthened from INTRO ticks 2650 to 2950 to 2650 to 3075 (52.92 s to 61.42 s of the composite, 8.5 s), through the jet rolling inverted and a second plane passing beneath it; the other four clips are unchanged.
Encoded at the composite's own 1280x800, libx264 two-pass `-preset veryslow -b:v 1350k`, `-movflags +faststart`, no audio.
Against the lossless cut, SSIM is 0.979 (the 960x600 crf 36 encode of #1757 scored 0.924 against the same cut, scaled up).
An AV1 encode reached 0.959 at 1.6 MB, but H.264 plays in current browsers more widely.

- [`intro-2650-readme-showcase-1280.mp4`](images/intro-2650-readme-showcase-1280.mp4): 1280x800, 27.7 s, 4647979 bytes. Panels: capture, Classic (Mode 13h), Modern, Diagnostic.
- The poster stays #1757's [`intro-2735-readme-showcase-detail8.png`](../1757_readme-showcase-refresh/images/intro-2735-readme-showcase-detail8.png), the same frame.
