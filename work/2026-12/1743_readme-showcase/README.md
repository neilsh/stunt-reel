---
title: "README shows a stitched showcase of several films"
started: 2026-12-04
issue: 1743
outcome: "The root README.md shows a 25 s stitched showcase of five clips from INTRO, LOCATION, TRAINTNL and BOMB (capture, Classic, sharp Modern with every extra, Diagnostic) as its poster linked to the committed 1.4 MiB mp4, replacing #1369's CTRY-only clip; `composite-video` gained `--sharp` and `--modern-extras` for it (#1744)."
---

# README shows a stitched showcase of several films

Issue #1743: the root [`README.md`](../../../README.md) clip from #1369 showed only the `CTRY.FLM` flyover, and its Modern panel was a 320x200 render scaled up with every modern-look extra off.
Neil asked for a few stitched clips across the films, each showing the original capture, Classic, Modern and Diagnostic, at a reasonable file size.

## Purpose

Both files illustrate the project for a README reader: captured screens of the original player beside this project's Mode 13h, modern and diagnostic renders of the same moments.
They hold only what the screen showed, nothing extracted from game files, and follow [`NOTICE.md`](../../../NOTICE.md#illustrative-comparison-images-and-videos): each clip holds at most 6 s of captured footage, the capture shows only beside our renders, and the committed clip is 1.4 MiB.

## Choosing the clips

A first pass picked eight spans from the captures alone for motion and variety.
Neil then asked for spans where the modern look is distinct, so all seven films were rendered and each 5 s window was scored by the mean absolute RGB difference between the Modern and Classic panels (at 160x100).
The difference is mostly sky haze, tint and wall shading: INTRO's jet over the coast scored highest (24.8), while BALLOON, CTRY and LOCATION's stadium barely differ, so they were left out.
Neil chose to render Modern at the panel's own size with every modern-look switch on ("sharper plus all extras"), and to wait for the lit-sphere explosions of #1741, which landed in #1747.

## Files

Rendered from `main` at `b8ca02b` (#1747's explosions) on lavapipe, per film, with:

`mise run composite-video -- --film <film> --held --software-only --views capture,mode13h,modern,diagnostic --columns 2 --scale 2 --sharp --modern-extras bloom,detail,grade,sun-shadows,vignette`

Each composite is 1280x800 at the recording's 70.0863 fps; its timeline reads film tick 4 at 0 s, at 50 ticks a second (the capture panel's clock confirms it to about 0.06 s).
The clips were cut from those at 25 fps, joined with hard cuts and encoded at 960x600 (Lanczos, libx264 `-preset veryslow -crf 36`, `-movflags +faststart`, no audio).
At 1280x800 the same clips took 5.0 MB at crf 28 and 1.7 MB only at a blocky crf 40, because the modern ground grain and ocean glint cost bits.

| Clip | Film | Ticks | Length | Shows |
|---|---|---|---|---|
| 1 | INTRO | 2650 to 2950 | 6.0 s | a helicopter's fireball, then a jet over the sea and coast |
| 2 | LOCATION | 3550 to 3800 | 5.0 s | the skyscraper city |
| 3 | TRAINTNL | 354 to 604 | 5.0 s | the tunnel hill and rails |
| 4 | LOCATION | 1410 to 1620 | 4.2 s | the red suspension bridge |
| 5 | BOMB | 2654 to 2904 | 5.0 s | a biplane over the town |

- [`intro-2650-readme-showcase.mp4`](images/intro-2650-readme-showcase.mp4): 960x600, 25.2 s, 1,499,451 bytes.
  Panels, left to right and top to bottom: capture, Classic (Mode 13h), Modern, Diagnostic.
- [`intro-2735-readme-showcase.png`](images/intro-2735-readme-showcase.png): the poster, the clip's frame at INTRO tick 2735 (the capture's clock reads 00:54.70), the fireball's peak; 960x600.

## README

GitHub plays a video inline only from a `user-attachments` URL, which only an upload through the web or `gh` 2.103's `--attach` makes; a cloud session can do neither.
So the README shows the poster linked to the committed mp4; an uploaded URL can replace the poster later, as #1369's did.
