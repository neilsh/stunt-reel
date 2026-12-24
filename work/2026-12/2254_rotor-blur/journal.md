# Journal: rotor and propeller blur in the modern look

## 2026-12-11: prototype of three blurs beside today's arms

- **Question**: can the modern look find each spinning rotor or propeller with no per-shape table, and which of a blur disc (B), a motion smear (C) or a disc with a slowed ghost (D) stops the strobe of today's arms (A) best in a clip?
- **Method**: branch `2254-rotor-blur-prototype`, switch `DBG_ROTORS=arms|disc|smear|slow` (default `arms`), `DBG_ROTORS_LOG=1` to print what is found.
  - *Finding*: `stunt_core::scene::find_spinners` decodes a shape with word `0x14` at a few values and a small turn (±2 to ±4 steps) on from each, until a pair lays the shape out alike; the vertices that move are the spinner.
    Each triangle with a moved corner gives an axis (the sum of its edges' crosses before and after the turn) and a pivot (the chord's midpoint plus the turned chord over `2 tan(θ/2)`); triangles group by a shared axis line, and a hub's sloped faces join the spinner whose hub holds them.
    In a drawn pose `pose_spinners` takes the spinners' triangles from that pose's decode: a triangle with a corner that a second decode, word `0x14` 11 steps on, holds nowhere has turned.
  - *Speed*: `SceneFrame::spin` carries var 10 and its change over the tick before; the blur fades in from 4 to 16 steps a tick (Neil's ramp).
  - *Drawing*: the spinner's triangles leave the actor's opaque draw (made degenerate after the Gouraud walk, which lays each polygon's fan down again), and a blended pass after the smoke discs draws them and the disc: depth-tested, no depth write, premultiplied over, lit by sun and fill on the face toward the eye.
    B: the blades at their true angle at 0.25 opacity and a disc of 0.3, denser at the hub and just inside the tips. C: the blades drawn once per 3° of the angle swept over the tick before (at least 8 copies), each at 1/count. D: B's disc, the ghost turning at var 10 over 8.
  - *Clips*: `stuntreel <FLM> <ALL> --sidata <data root>/corpus/siarchive/Developer/FreeFlight/SIDATA --headless --software-only --look modern --width 640 --height 400 --tick-range <span> --fps 50|30 --video`, canonical lavapipe in a cloud session, joined 2x2 with ffmpeg `xstack`, at real speed and a third.
- **Result**:
  - *Found*: `0x3E57` (LOCATION's helicopter): main rotor axis +y, radius 4.40 m, 44 triangles; tail rotor axis −x, radius 1.22 m, 8 triangles. `0x7F04` (TRAINTNL): axis +z, radius 0.33, 30 triangles. `0x7F1A` (INTRO): axis +z, radius 0.78, 130 triangles. No other shape in the three films turns on `0x14`.
  - Two decodes in different poses seldom lay `0x3E57` out alike: its facing `OP_SORT`s emit their branches in another order as the blades turn, so of the frames in LOCATION `793..=1043` a pose and its quarter turn matched in only about half. Finding the spinner once from a matching small-turn pair and taking each pose's triangles by which corners moved found the spinners on every spinning frame.
  - Var 10 runs at 20 to 40 steps a tick in all three spans, past the ramp, so every option draws its full blur there; LOCATION's rotor slows to arms near tick 1000.
  - *The look*: clips and stills in `/mnt/project-files/2254-rotor-blur/` (`<film>-<50|30>fps-<real|third>-speed.mp4`, `<film>-<tick>-options.png`); they stay out of git.
    C at 20 to 40 steps a tick sweeps 28° to 56° a tick, so a four-blade rotor shows four fans with gaps, not a disc.
- **Recommendation**: B, the issue's proposal, pending Neil's pick from the clips.

## 2026-12-11: speed over 16 ticks, and a disc with a smear

- **Question**: why did INTRO's propeller draw solid arms for a moment in every option at 30 fps (Neil), and what do B and C together look like?
- **Method**: logged `SceneFrame::spin` per frame over INTRO `3081..=3331` at 30 and 50 fps; added `DBG_ROTORS=disc-smear` (B's disc under C's smear).
- **Result**:
  - INTRO's slices hold var 10 at 17107 for ticks 3167 to 3172, then it runs at 34 steps a tick (24 before), so a one-tick change reads 0 there and the blur fell back to arms; at 30 fps the frame at tick 3111.67 also read 8.
    Averaged over the 16 ticks before, the step stays at 16 or more through the span, so no frame falls back to arms.
    The true-angle blades and the slow ghost still hold still for those 5 ticks, as var 10 does.
  - Clips with A, B, D and E (`disc-smear`) are in `/mnt/project-files/2254-rotor-blur/round2/`.

## 2026-12-11: E fainter, and a multi-layer disc

- **Question**: E with a fainter smear (Neil), and the flight-sim "multi-layer blur disc" (Neil) as F.
- **Method**: `DBG_ROTOR_SMEAR_FADE=<scale>` scales the smear's opacity at full speed; `DBG_ROTORS=layers` draws the blades below the ramp, then a disc of blurred blades (one sector per blade, a bright leading edge whose smear fades behind, turning at var 10 over 8) that gives way from 28 to 48 steps a tick to the plain disc.
  The blade count is the runs of 5° directions about the axis taken by vertices past 0.6 of the radius.
- **Result**: clips in `/mnt/project-files/2254-rotor-blur/round3/` (E at 1.0, 0.6 and 0.35) and `round4/` (A, B, E at 0.6, F).
  At these films' 20 to 40 steps a tick F shows mostly its blurred-blade disc.

## 2026-12-11: production, E with the smear at 0.5

- **Decision** (Neil, 05:41 UTC): E, B's disc under C's smear, with the smear's opacity at 0.5 at full speed; it replaces the arms in the modern look with no switch.
- **Method**: `rotors.rs` in stunt-render draws E; the spinner finder moved to `scene/spinner.rs` in stunt-core with unit tests on a synthetic shape; the options B, C, D and F and the `DBG_ROTORS*` switches left the code, kept as `switches/DBG_ROTORS.diff` (against `09f1f550`, the branch's merge base before main was merged in).
- **Finding spinners stays a double decode, not tags in the VM IR**: it needs no seam change, no per-shape table and no change to the decoder, and it found every spinning shape in the three films, on every spinning frame of LOCATION `793..=1043`; its cost is two extra decodes per spinning actor per new pose, cached by pose, and one more each frame in `Rotors::blur`.
  Tagging rotor parts in the IR (option B of the plan) would save those decodes but change the shape seam; it stays open if a later film needs it.
  Neil chose to keep the double decode (2026-12-11 07:01 UTC, the plan's decision 2).
- **Result**: clips and stills of E at 0.5 in `/mnt/project-files/2254-rotor-blur/final/`; the Mode 13h and diagnostic looks draw as before (parity below).
