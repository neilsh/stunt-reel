# Journal

## 2026-12-25: the push on LAND's hangar wall

The plan is [a comment on #3532](https://github.com/neilsh/stunt-reel/issues/3532#issuecomment-8059301223).
All runs on lavapipe in a cloud container.

LAND tick 408, a crop: the original game, then the modern look before and after.

![LAND 408: original, before, after](images/land-408-hangar-wall.png)

* At 960x720 the wall is one green at ticks 226, 302, 396, 399, 402, 405, 408, 412 and 419; with the push at 0 the branch's stills equal `main`'s on those ticks and 397.
* The classic look: `mise run parity` on `main` (7318f14) and on the branch, then `mise run parity-residue`, gives 0 differing ticks on all seven films.
* LOCATION: ticks 934, 1400, 2334, 2800, 3267, 3733, 5133 and 6533 are unchanged; 5590 to 5610 differ by 281 to 474 pixels a frame along the road, with no broken outline seen at 5590, 5600, 5604 and 5610.
* `renderer_open`, `--report-timing`, three runs each (seconds, noisy): LOCATION 1.63 to 1.98 on `main`, 1.83 to 1.93 on the branch; INTRO 1.43 to 1.56, then 1.62 to 1.68.
* LOCATION's detail windows' `plan`, one run each: 89 ms to 174 ms, and 286 ms to 552 ms.
* The first version of the search added about 0.35 s to LOCATION's open; skipping cells of one colour and sorting a packed cell key brought it to the figures above.

## 2026-12-25: props drawn after a placed sprite

Such props go through the stream and get no push (plan, decision 4).
A temporary print in `stream_world` counted un-baked props in the sprite steps, rendering every 10th tick of the seven films in the modern look.

* With the default smoke and explosions, no film had a sprite step.
* With `--smoke cels --explosions cels`, LAND and LOCATION, the two films with ties, had none; CTRY had steps holding un-baked props, at ticks 860, 870 and 880 among them.
* CTRY 860, 870 and 880 at 960x720 with those options are identical on `main` and on the branch.
