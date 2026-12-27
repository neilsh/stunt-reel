---
summary: "One command encoder a frame (#3740): no slowdown on an RTX 4070 with sun shadows and ambient occlusion, pages unchanged."
---

# One command encoder a frame

The sun maps and the occlusion passes are recorded on the frame's own command encoder, so a frame submits once (#3740).
It was merged because it was not slower on that GPU `[Bounded Observation]`.

## Method

RTX 4070 laptop on AC, modern look with `--sun-shadows --ambient-occlusion`, 1280x960, PNG writing skipped by a local probe.
The builds are `f8dd37b8c` and the same with the change, 300 ticks a run, 12 rounds in rotating order, the old build twice as a control.
The loop includes reading each page back.
Only headless renders were timed, not a window.
The script is in [the plan](https://github.com/neilsh/stunt-reel/issues/3740).

## Figures

Median ms a frame, with the range of the 12 runs:

| Film and ticks | old | one encoder | old again |
|---|--:|--:|--:|
| `LOCATION` 3680-3979 | 13.05 (12.79-17.31) | 12.74 (12.64-13.21) | 13.00 (12.75-13.76) |
| `INTRO` 2300-2599 | 12.35 (12.14-15.21) | 12.17 (11.85-17.23) | 12.33 (12.14-14.98) |

All 600 pages were byte-identical between the two builds.
The difference is within the runs' range, so no speed gain is claimed.

A window of the branch build drew, resized, and drew again after being minimised.

## Ruled out

* **That one submit is slower on an RTX 4070:** not seen in the headless runs of these two spans.
  Lavapipe is not settled: the plan's trial at 320x200 read `LOCATION` 37.0 ms on both `main` runs and 38.1 with one encoder, and `INTRO` 30.7 and 32.7 on `main` and 33.0 with one encoder.

## Open questions

* Is it slower on an integrated GPU? Neither the Radeon 610M nor any other was timed.
