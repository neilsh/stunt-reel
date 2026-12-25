# Journal

## 2026-12-25 The three planes drawn through a `plane` recipe

`0x7F02`, `0x7F06` and `0x7F22` are drawn by a trial `plane` recipe from their `planes.toml` rows, in the branch-only `plane-trial` pack.
The draft pull request is closed unmerged.

Stills, side and three-quarter views, original game, today's model, the trial:

![Stills in the mode13h look](images/stills-mode13h.png)
![Stills in the modern look](images/stills-modern.png)

One frame per plane and look from the film below, rows alternating mode13h and modern:

![Film frames](images/film-frames.png)

Gear and propeller moving, mode13h then modern: [mode13h clip](images/motion-mode13h.mp4), [modern clip](images/motion-modern.mp4).
The film is a scratch copy of the showcase film `PLANES.FLM` that holds one plane while variable 12 (gear) and variable 10 (propeller) change.

Triangles at each row's own box:

| Row | Today | Trial | Of which marks | Budget |
|---|---:|---:|---:|---:|
| `0x7F02` | 624 | 951 | 449 | 2148 |
| `0x7F06` | 636 | 905 | 451 | 2000 |
| `0x7F22` | 592 | 876 | 248 | 4086 |

`open-model-budget`, with the three rows moved into the stunt-gen pack for the measurement only:

| Figure | Before | With the trial rows |
|---|---:|---:|
| base zip bytes | 1,041,246 | 1,042,065 |
| placed island triangles | 5,891,912 | 5,891,912 |
| native peak memory bytes | 158,486,528 | 158,978,048 |
| wasm heap bytes after the fits | 164,429,824 | 164,888,576 |

Fit times are not usable: repeated runs on this shared machine gave 539 to 648 ms native and 692 to 1014 ms wasm against 466 and 676 ms before.

Found on the way:

* At main's `LIFT` of 0.5 mm, decals on a plane in a film sink into the surface: stars and code letters break up.
  The branch uses 2 cm, which leaves the modern look whole and the mode13h wing stars still ragged.
  The cause of the remaining raggedness is not established.
* The builder's P-51 stands at nine tenths of its box's height, and the trial keeps that, so one size gate is relaxed for the trial pack.

A full move of the other 49 planes would also need, in the recipe: struts, hulls, special wing patterns, gull wings, pilots, twin tails, T-tails, a pusher propeller, planes with no fuselage, fin flashes, a dome, a rider, a fin band and wingtip paint; then row checks, the web plane toy, deleting the old builder and an ADR change.
