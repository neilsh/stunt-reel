---
title: "The modern look has no bloom around the sun or bright surfaces"
started: 2026-12-01
issue: 1479
outcome: "`--look modern --bloom` lets the sun's glow and near-white surfaces bleed light through a Jimenez dual-filter chain in the #1474 post chain (bright pass on Rec. 709 luma from 0.86 to 0.90 with the vignette undone, levels down to 32 rows, intensity 0.5), adding about a third to a lavapipe frame's `loop` at 1280x960; off by default, refused without `--look modern`, and pixels it does not reach are byte-identical."
---

# The modern look has no bloom around the sun or bright surfaces

[#1479](https://github.com/neilsh/stunt-reel/issues/1479) asks for an opt-in `--bloom` finish limited to the sun glow and near-white surfaces; the plan is the issue's `## Tentative plan` comment.
It extends [#1474](https://github.com/neilsh/stunt-reel/issues/1474)'s `PostChain` (`renderer/post.rs`, `shaders/post.wgsl`): with `ModernEffects::bloom` on, a bright-pass downsample, further downsamples and additive tent upsamples run before `fs_finish`, which adds the first level after FXAA.
The how-to's account is [`render-a-film.md`](../../../docs/howto/render-a-film.md) § Watch it lit and fogged.

## Pictures

[`images/balloon-100-ctry-700-location-3600-bloom-comparison.png`](images/balloon-100-ctry-700-location-3600-bloom-comparison.png) is `--look modern --headless --software-only --tick-range T..=T -o` on lavapipe from the tree committed as `80d3da3`, without `--bloom` on the left and with it on the right:

- `BALLOON.FLM` tick 100, the only one of the 13 stills surveyed below with the sun in view, at 640x480, a 2x crop of the sun at 1280x960, and with `--grade --vignette`;
- `CTRY.FLM` tick 700 (the biplane's white wing panels) at 640x480 and a 4x crop of the wings at 1280x960;
- `LOCATION.FLM` tick 3600 at 640x480;
- a synthetic view with the sun near the top-left corner, `--grade --vignette` on both sides, drawn by a throwaway GPU test (not committed).

The 640x480 pairs of `CTRY.FLM` tick 300, tick 700 with `--grade --vignette`, and `LAND.FLM` tick 100, left out to keep the sheet under the repository's 500 KB file limit, are not in git: `/mnt/project-files/1479-bloom/`.
`BALLOON`, `LOCATION` and `LAND` were rendered against `target/linked/superset/SUPERSET.ALL` (`mise run superset-all -- --with-palettes`), since their own archives are not in the cloud corpus.

Of 13 stills surveyed at 640x480 (`CTRY` 300, 700, 1100; `INTRO` 900, 1200; `BOMB` 5, 300; `LOCATION` 2850, 3600; `LAND` 100, 300; `BALLOON` 100, 300), six hold pixels over the lower threshold: `BALLOON` 100 (7,377), `CTRY` 700 (1,449), `CTRY` 300 (349), `LOCATION` 3600 (224), `LAND` 100 (27) and 300 (11).
Of the others, the two checked with `cmp`, `CTRY` 1100 and `BOMB` 300, are byte-identical with and without `--bloom`; the hangar's lit walls at `BOMB` 300 reach 0.82 and take nothing.

## Cost

`--report-timing`'s `loop` on `BALLOON.FLM` tick 100, `--look modern --headless --software-only --width 1280 --height 960 -o`, release build, lavapipe in a cloud session, three runs each (in ms):

| | Runs | Median |
|---|---|---|
| default (FXAA) | 153.9, 165.9, 151.5 | 153.9 |
| `--bloom` | 204.5, 183.0, 218.0 | 204.5 |

The median adds 51 ms, 33%, more than the plan expected (less than FXAA's 20%); the runs are single frames and spread by up to 35 ms, so this is a smoke figure ([Time a headless render](../../../docs/howto/time-a-headless-render.md)) on a CPU rasteriser, not a gate.

## Off is the old page

Without `--bloom`, pages equal `main`'s (`84dd7d0`, built in release) byte for byte on `CTRY.FLM` tick 700, compared with `cmp` on the written PNGs: `--look modern` at 640x480 (FXAA on), and `--look modern --no-antialias --grade --vignette --detail` at 1280x960.
The Mode 13h and diagnostic looks at 640x480 matched too.
