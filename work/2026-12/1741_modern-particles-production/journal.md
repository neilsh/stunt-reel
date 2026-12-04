# Journal: particle explosions in production

## 2026-12-04: Particle explosions in production

- **Question**: can #1719's spike become the modern look's explosions, with Neil's blend 4 (`textured-facets`) as the default and G (`spheres`) and H (`faceted`) as switches, while no particle shows inside or through a solid object, Mode 13h stays byte-identical, and the age lookup is cached and timed; and is the vehicle under INTRO's fireball what blows up?
- **Method**: built on `main` `742b4ce` by the [plan](plan.md).
  INTRO check: `stuntreel film-slots` on `INTRO.FLM` and `CTRY.FLM` over the blast spans, each slot's shape, position and motion near the anchor.
  Parity: `mise run parity -- --software-only --films ctry,intro` at `742b4ce` and on the branch, and `cmp` of the eight `.zst` stores.
  Timing: release builds of `742b4ce` (main), of the spike's patch on it, and of the branch, each run under `valgrind --tool=callgrind --toggle-collect='*frame_spanned*' --toggle-collect='*particles_ruled*'` (the scene build of each frame, and the particles; the spike's particles are inlined under another name and were not counted) on `CTRY 840..=900` and `INTRO 2700..=2760` at 160x120, `--look modern --software-only --fps 50 --video`, in a cloud session (4 vCPUs); wall-clock loops of the same runs, three rounds each.
  Clips: each style rendered at 640x400 with `--bloom --fps 50 --video` over the same spans, and each frame of the film's video capture (`captures-video/vault-{ctry,intro}`, held as `composite_video.py --held` holds it) put beside the three styles at its `render_tick`, at the recording's rate and at a third.
- **Result**:
  - *INTRO*: the vehicle under the fireball is slot 12 (`0x4150`), a truck carrying the camera (`0x3A26`, slot 14), 2.1 m and 2.3 m from the anchor and moving +x about 2.9 m/s; what blows up is slot 10's own earlier shape `0x7F04`, which the explosion shape replaces in the same slot at 2692.
    Two `0x0101` shapes at rest lie 1.44 m and 2.06 m away.
    CTRY's blast (slot 11) sits on slot 0 (`0x7F37`) at 0.00 m, at rest from 840 to 890.
  - *Mode 13h*: the eight stores of both films are byte-identical to `742b4ce`'s, SSIM delta 0 (CTRY 0.9748, INTRO 0.9657).
  - *Instruction counts* (millions over the 61 ticks):

    | Film | main scene | spike scene | branch scene | branch particles |
    |---|---|---|---|---|
    | CTRY | 10.07 | 11.51 | 38.87 | 31.70 |
    | INTRO | 586.99 | 635.44 | 784.88 | 39.91 |

    The branch adds about 1.0 M instructions a frame on CTRY and 3.9 M on INTRO, averaged over the span.
    On INTRO `blast_solids` is 135.9 M of it and sampling the ground grid 47.0 M; on CTRY the particles are 31.7 M, the ground grid 27.1 M and the solids 1.1 M.
    The age track is built once a scene (11.9 M on INTRO), and a frame's age is a lookup in it.
    Before two cuts the branch's INTRO scene was 841.2 M: a hashed shape-extent lookup per placement and prop (622,313 lookups, 73.4 M) became an ordered map, and a view-facing prop whose placement and vertex radius put it out of reach is skipped before its box is transformed.
  - *Wall clock*: the three binaries' loops scattered 493 to 674 ms with no order between them, so no wall-clock cost resolves at this size.
  - *The look*: [`images/ctry-868-explosions.png`](images/ctry-868-explosions.png), [`images/intro-2730-explosions.png`](images/intro-2730-explosions.png) and [`images/intro-2742-explosions.png`](images/intro-2742-explosions.png) put the original beside the three styles; the clips are in the project's files, `/mnt/project-files/1741-modern-particles-production/` (`ctry-explosions-{real,third}-speed.mp4`, `intro-explosions-{real,third}-speed.mp4`).
  - *CTRY's pillar*: the first clips showed CTRY's fireball almost wholly gone.
    Rendering CTRY 868 with each kind of solid left out in turn showed the cause: two pillars (`0x03dd`, 2 m square and 5.6 m tall, placements with no collision list that now stand as their extent box), the nearer 0.9 m from the anchor, nearer than any fire sphere's radius.
    A chord that starts inside a solid grown by the radius counted as entering it at once, so every sphere whose path started that near stopped at the emitter and was pushed out to one spot beside the pillar, which hides it from the camera.
    A sphere now stops where its path first comes nearer a solid than its radius, or, when it starts nearer than that, once it comes nearer still (a ternary search of the distance along each chord, which is convex, then a bisection), and the fire reappears beside the pillar as in the spike, without entering it.
    The unit test `fire_beside_a_pillar_spreads_away_from_it` (at least a third as many fire spheres more than 1.5 m from the emitter as with no pillar) failed on the old march when run before the change (6 of 28 at age 0.2) and passes on the new.
- **Verdict**: `--explosions` defaults to `textured-facets` in the modern look, with `spheres`, `faceted` and `cels` as switches; no sphere ends within its radius of a solid or the ground and no spark crosses one, over the unit tests' 48 seeded scenes, and the GPU tests show a nearer wall and a nearer sprite hiding the fire.
  INTRO's truck is a passer-by: it stays solid, so the fireball sits above it where the original draws the cels over it.
  The CPU cost is about 1 to 4 M instructions a frame over these spans.
- **Lives in**: the rules in [`render-the-modern-look.md` § Explosions](../../../docs/howto/render-the-modern-look.md#explosions); the INTRO and CTRY slots in [`sod-animate.md` § 2](../../../research/playone-exe/sod-animate.md#2-frame-selection); the cost in [`lavapipe-render-time.md` § 3](../../../research/render-perf/lavapipe-render-time.md#3-where-loop-time-goes).
- **Notes**: departures from the plan: `march` tests the Euclidean distance along a chord, not a slab entry against the box grown by the radius, since a grown box's square corners stopped paths moving away from CTRY's pillar; the cost of the solids and the ground grid is in `FilmScene::frame_spanned` and the particles' in `ParticleGpu::prepare`, so the counts toggle on both.
  The plan's "a moving actor is never left out" holds only beyond 0.5 m: an actor within 0.5 m of the anchor is left out even when moving, as `an_actor_within_half_a_metre_is_left_out_even_when_moving` pins.
  Decision 4's "a sprite behind a sphere is hidden" holds for unplaced sprites only: a sprite the scenery walk places is drawn with no depth test (`SpritePipelines::placed`), so it draws over the fire even from behind; the GPU test's scene has no world, so its sprite is unplaced.
  Seams left: a spark adds over a nearer sprite; a placed sprite behind the fire draws over it; the ground grid is sampled again every frame though a blast's anchor rarely moves; SMOKE.BIN's smoke sprites are still cels; GPU timing waits on a machine with a GPU.
