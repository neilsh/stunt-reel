# Journal

## 2026-12-31: giant shadows at their place in the walk

- **Question**: does drawing a giant ground shadow (caster at least 1,500 m long) at its place in the scenery walk, over what the walk draws before it whatever the depth, match `PLAYONE` better than testing it by depth?
- **Method**: lavapipe, the film's own shapes, `main` at `ac4b76a` against this change.
  A scan of the 271 community films with an archive, every 300 ticks, found 18 with a giant shadow the walk places.
  Those films' ticks were rendered at 320x200 in both looks by both builds.
  Where a capture is held, each classic frame's top 185 rows were compared with the capture; "off" counts the pixels with a channel more than 16 from it.
  `THEM2.FLM` had no capture, so one was made (`mise run capture-video -- --film THEM2.FLM --max-frames 34000`) and its last video frame at each film tick used.
  The scripts were not kept.
- **Result**: these frames' counts change, all down; one more, `THEM2.FLM` 23499, rises (below), and no other captured classic frame's does:

  | Film | Tick | Off before | Off after |
  |---|---|---|---|
  | `laborday-ld2-fnl` | 4601 | 7130 | 2762 |
  | `laborday-ld2-fnl` | 4896 | 1543 | 697 |
  | `laborday-ld2-fnl` | 5193 | 2005 | 721 |
  | `laborday-ld2-fnl` | 5501 | 2401 | 702 |
  | `laborday-ld2-fnl` | 5798 | 2850 | 833 |
  | `laborday-flagday1` | 6094 | 1241 | 977 |
  | `laborday-arbor1` | 6700 | 547 | 455 |
  | `laborday-arbor1` | 7293 | 744 | 664 |
  | `laborday-arbor1` | 7602 | 591 | 516 |
  | `laborday-arbor1` | 10594 | 973 | 971 |
  | `collage4-elbarto` | 4500 | 266 | 233 |
  | `collage4-elbarto` | 4599 | 273 | 240 |
  | `collage4-elbarto` | 4807 | 445 | 407 |
  | `collage4-elbarto` | 4896 | 445 | 408 |
  | `collage4-elbarto` | 5194 | 277 | 240 |
  | `collage4-elbarto` | 5372 | 246 | 234 |

  At `collage4-elbarto` 4500 the modern look's grey line (`#3888`) is gone and the bridge `#3891` misses shows in both looks; at 5372 the grey peak shows.
- **Raised terrain has a place too.**
  A first build moved only the props, and `laborday-arbor1` 7293 and 7602 got worse (744 to 819, 591 to 691): a hill's foot the original draws over the shadow went under it.
  Taking the walk through the ground polygons, 0 of the world's 158 areas follow the shadow at 6700, where the original has the hill under it, and 36 at 7293 and 7602, where it has the hill over it.
- **Sprites stay over it.**
  The same build hid some of `THEM2.FLM`'s `OP_ANIMATE` sprites (1124 pixels at tick 21099, 728 at 22599, 229 at 23199), which our walk puts before the shadow.
  The capture shows them, so a sprite now stays over a giant shadow, as every other actor does.
  At tick 23499 the shadow covers a light line and the feet of far props that the capture has covered too; the count there still rises, 3095 to 3205, because the horizon is a row lower in ours.
- **Unchanged**: 24 sampled ticks each of `vault-intro`, `vault-ctry` and `vault-land` are byte-identical in both looks.
  `mise run parity -- --software-only`: all seven reference films' SSIM and IoU equal the lavapipe expected figures to seven decimals before the merge of `#3899`, and are at most 0.0000236 above them after it.
  The seven frames the plan lists (its numbers are film ticks) do not change, at the nearest captured tick; only `twars2-e3teaser` 8781 and `ufoact2-part01d` 7410 of them have a giant shadow with a place.
- **Outlines**: props drawn after the shadow first left the modern look's instanced path, which widened tree outlines in `collage4-gavin` (9,323 pixels at tick 7305 with no shadow in view); they are now instanced in the shadow's step, and that film's sampled frames do not change.
- **Lamps**: a first build left the instanced props drawn over the shadow without lamp light at night; the shadow mask now clears its cover for them too.
- **Time**: render loop, `collage4-elbarto` ticks 4500 to 4509, modern, 1280x800, three rounds: 1,096 to 1,259 ms before, 1,094 to 1,197 ms after.
  Lavapipe only; no GPU was timed.
- **Verdict**: adopted, on the community captures; the reference films do not move.
- **Lives in**: [`actor-shadow.md` § 8](../../../research/playone-exe/actor-shadow.md#8-what-a-wide-shadow-covers), [ADR 0081](../../../docs/adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md).

![laborday-ld2-fnl tick 4601: the original, before, after, in both looks](images/laborday-ld2-fnl-4601-giant-shadow.png)

![laborday-flagday1 tick 6094](images/laborday-flagday1-6094-giant-shadow.png)

![laborday-arbor1 tick 7602](images/laborday-arbor1-7602-giant-shadow.png)

![collage4-elbarto tick 4500](images/collage4-elbarto-4500-giant-shadow.png)

![collage4-elbarto tick 5372](images/collage4-elbarto-5372-giant-shadow.png)

![collage4-elbarto tick 4500, the bridge close up](images/collage4-elbarto-4500-bridge-close-up.png)
