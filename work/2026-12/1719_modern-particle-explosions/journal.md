# Journal: particle explosions in the modern look

## 2026-12-04: lit sphere particles replace the explosion cels, kept out of solids

- **Question**: do lit, noise-textured 3D sphere particles (mockup G, Neil's pick, with faceted spheres H as a switch) read as a fireball in a clip, driven only by the animate word, with the age held after the word falls, never showing through or passing through a solid object, the explosion light coming from the fire, and the Mode 13h look untouched?
- **Method**: the spike is commit `6ad7e29` on `main` `ca8f1e3`, kept here as [`switches/DBG_PARTICLES.diff`](switches/DBG_PARTICLES.diff) (it adds `crates/stunt-core/src/scene/blast.rs` and `crates/stunt-render/src/particles.rs`); the landing commit reverts it.
  Switches: `DBG_PARTICLES=off|spheres|faceted|spheres-over|only-fire|only-smoke|only-sparks` (default `spheres`), `DBG_PARTICLE_SOLIDS=off`, `DBG_PARTICLE_AGE=word`, `DBG_PARTICLE_LIGHT=cel`.
  Stills: `stuntreel --headless --software-only --look modern --bloom --width 1280 --height 960 --tick-range T..=T -o` with `--sidata <data root>/corpus/siarchive/Developer/FreeFlight/SIDATA`, on the films in `corpus/stuntisl/VAULT` and the archives their captures played (`captures/vault-<film>/archives`), canonical lavapipe in a cloud session.
  Clips: the same with `--tick-range 840..=900` (CTRY) and `2700..=2760` (INTRO), `--fps 50 --video`, one per variant, joined 2x2 with ffmpeg `xstack` and slowed to a third.
  `mise run parity -- --software-only --films ctry,intro` at `ca8f1e3` and at `6ad7e29`.
- **Result**:
  - *Mode 13h*: `cmp` finds `frames.zst`, `layers.zst`, `palettes.zst` and `shapes.zst` byte-identical at both commits for both films (8 files); SSIM 0.9748 (CTRY) and 0.9657 (INTRO), delta 0 against `expected/lavapipe.toml`.
    Rendering CTRY 868 and INTRO 2730 twice gives byte-identical PNGs.
  - *The look*: [`images/ctry-868-particle-variants.png`](images/ctry-868-particle-variants.png), [`images/intro-2730-particle-variants.png`](images/intro-2730-particle-variants.png) and [`images/intro-2742-particle-variants.png`](images/intro-2742-particle-variants.png) show `spheres`, `faceted`, `spheres-over` and `off` (main's cels); [`images/intro-2722-particle-layers.png`](images/intro-2722-particle-layers.png) shows fire, smoke and sparks alone.
    Each explosion is 60 fire spheres bursting from the anchor under drag (closed form), rising, swelling, cooling white to soot and shrinking with the square root of their fade; 30 smoke spheres born from age 0.25 to 0.6, rising and spreading, shrinking away from age 0.7; and 24 additive spark streaks on ballistic arcs, gone by age 0.25 to 0.5.
    Fire emits along a heat ramp, limb-darkened and modulated by seeded 3D value noise taken at the sphere's normal, its core past `--bloom`'s bright pass; soot and smoke (a palette grey) take the sun and sky fill.
    The faceted variant is a one-subdivision icosphere (80 faces) with face normals, so each facet takes one noise value; smooth is two subdivisions (320 faces).
    The clips stay out of git, as #1144's did, in the project's files with the stills: `/mnt/project-files/1719-modern-particle-explosions/` (`ctry-2x2-third-speed.mp4`, `intro-2x2-third-speed.mp4`).
  - *Age*: the traced words are in [`ctry-words.txt`](ctry-words.txt) and [`intro-words.txt`](intro-words.txt) (tick, selector, word, frame, whether the archive holds the cel; traced at `8c5ba1f`).
    The held age is the word over 65536 while it rises, then rises on at the last rising step's rate or the rate that reaches 1 a tick after the fall's last, whichever is faster, all read through `FilmTimeline::sample` up to 64 ticks either way: CTRY rises 2048 a tick to 47104 at 874, so the age reaches 1 at 883; INTRO slot 16 peaks at 51200 at 2736 and its age is 0.97 at 2743.
    [`images/intro-2742-particle-age.png`](images/intro-2742-particle-age.png): with the held age INTRO 2742 is smoke; with `DBG_PARTICLE_AGE=word` the fireball has re-ignited white-hot, as the mockups predicted.
  - *Solids*: spheres draw opaque, depth-tested and depth-writing, so nearer geometry hides them: INTRO's wings and struts cross the fireball, and CTRY's hill edge cuts it.
    The emitter is lifted to a quarter of the cel's side above `World::ground_plane` at the anchor, particles launch only into the half-space above the plane, and each sphere is held its radius above it; each sphere is pushed out of every leaf collision box or cube of the placements, and every other actor's extent box through its matrix, within 1.5 sides of the anchor, three rounds of solids then ground; the slot's own actor and any actor within 0.5 m of the anchor (CTRY's `0x7F37`, what blows up) are left out.
    [`images/intro-2730-particle-solids.png`](images/intro-2730-particle-solids.png): with `DBG_PARTICLE_SOLIDS=off` the fireball's lower half is cut flat by the ground and engulfs the vehicle under it; with the rules on it stands on the ground beside and over the vehicle.
    [`images/ctry-868-particle-solids.png`](images/ctry-868-particle-solids.png) differs little: CTRY has no solid near the anchor but the object that blows up.
    A unit test in `particles.rs` checks every sphere's centre stays its radius above the ground and outside each solid of a synthetic set at six ages, and that without the rules some sphere sinks.
  - *Light*: #1733's point light now comes from the fire: at the fire spheres' centroid weighted by heat and area, its strength 0.35 of #1733's gain at a full fireball (`LIGHT_SHARE`), coloured by the mean heat; a cel the particles replace gives no light of its own, and other sprites' cel lights are merged in by strength over distance.
    The light sits a few metres up, so it lights a wider patch of ground than a cel at the anchor did (INTRO 2722, 2730).
  - *Blinking*: the capture's `CTRY.ALL` (126,328 bytes) holds every explosion cel, so `main` draws CTRY 851 to 884 without a gap; the demo's `corpus/stisldem/VAULT/CTRY.ALL` (71,216 bytes) holds 3 of the 12, and with it `main`'s cels and #1733's light blink while the particles, which follow the word and not the archive, do not: `/mnt/project-files/1719-modern-particle-explosions/ctry-demo-archive-third-speed.mp4`.
- **Verdict**: recommended: `spheres` (G) replacing the cels, the held age, the solid rules and the light from the fire.
  G reads as one fireball, as the mockup did; H's facets match the flat-shaded scenery and are a matter of taste, so it stays a switch for Neil to judge from the clips; `spheres-over` doubles the fire with the cels' flat art.
  Productionising, with GPU tests and the seams below, is [#1741](https://github.com/neilsh/stunt-reel/issues/1741).
- **Lives in**: this folder; nothing is adopted on `main` yet.
- **Notes**: seams the rules leave (plan rule S4), seen in the clips: CTRY 856 to 880, the hill's edge cuts the fireball's lower half, which these renders cannot tell apart from spheres sunk in a terrain slope above the anchor's plane (`y = 0` there while the hill rises); placements with no collision list are not kept out, and none was seen near either anchor.
  A first version faded smoke with alpha: overlapping see-through spheres showed each other's seams, so smoke now stays opaque and shrinks away.
  The first light, at full strength, washed INTRO's ground out to the explosion's whole reach; 0.35 is a judgement by eye.
  Sparks read weakly on INTRO's sand (additive yellow on yellow).
  `SMOKE.BIN`'s smoke column (`0x3A80`, selector `0x10`) is not an explosion by the rule here (selector `0x16` and more than one frame) and has no particles.
  The mockups and their scripts are in `/mnt/project-files/1719-particle-brainstorm/`.
