# Plan: productionise particle explosions in the modern look

**Issue:** [#1741](https://github.com/neilsh/stunt-reel/issues/1741).
**Base:** `main` `742b4ce`; one PR, one implementer, a cloud container on lavapipe.
**Start:** [`DBG_PARTICLES.diff`](../1719_modern-particle-explosions/switches/DBG_PARTICLES.diff) from the #1719 spike, which still applies cleanly; the 1719 folder is frozen and stays untouched.
**Owner's decisions (Neil, 2026-12-03 Pacific):** `textured-facets` (blend 4) is the default, `spheres` (G) and `faceted` (H) stay selectable; explosions never show through or pass through a solid object; Mode 13h stays byte-identical.

## Design decisions

1. **Flag `--explosions <textured-facets|spheres|faceted|cels>`**, with `--look modern` only.
   The CLI default is `textured-facets`; `ModernEffects::default()` takes `Explosions::Cels`, as `antialias` is off in `Default` and on from the CLI, so the existing GPU-test literals keep their pixels.
   `cels` (not `off`) stays: it pins byte-identity with today's modern look, is the "main" panel in comparison clips and is an escape hatch.
   The spike's other blends and its `DBG_PARTICLE_*` switches go; solids, the held age and the fire light are always on.
2. **Blasts are opt-in on the scene.**
   `FilmScene::with_blasts(self) -> Self`; `frame_spanned` fills `SceneFrame::blasts` only when set, and `stunt-cli` turns it on when the look is modern and explosions are not `cels`.
   Parity (Mode 13h) never builds a `BlastDraw`, so its bytes and CPU cost hold trivially.
3. **No seam contract changes.**
   `BlastDraw` lives in `stunt-core/src/scene/`, not `contracts/`; `blast.rs` is plain math, so `stunt-core` stays pure (`[I7]`).
4. **The sprite seam is fixed by draw order.**
   Spheres are opaque (no blend, no far-to-near sort) and draw right after the base and decal passes, before the props, actors and sprites, so a sprite behind a sphere is hidden and a nearer one draws over it.
   Sparks stay last (additive, no depth write); a spark adding over a nearer sprite is recorded as a leftover seam.
5. **Age cache: a per-scene word track built once.**
   `FilmScene` holds `blast_words: OnceLock<BlastWords>`: for each slot whose shape is an explosion, the animate word at each integer tick within `BLAST_AGE_TICKS` of where it is present.
   `blast_age` keeps its closure signature, the closure reading the track; at a fractional tick the age lerps between the neighbouring integer ticks' ages, equal to the spike's at integer ticks and never rewinding.
   A frame then samples the timeline 0 extra times instead of about 300 per explosion.
6. **Where facts go.**
   Facts about the films go in [`sod-animate.md`](../../../research/playone-exe/sod-animate.md) § 2 (INTRO's explosion slots; the explosion slot stands where what blows up stood).
   The modern look's own rules go in a new `## Explosions` section of [`render-the-modern-look.md`](../../../docs/howto/render-the-modern-look.md), as #1697 and #1715 did; CPU timing in [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md); dated evidence in this folder's journal and `images/`.
   No ADR, matching #1697, #1715 and #1478.

## The INTRO check, as planned (read-only `stuntreel film-slots` on `INTRO.FLM`)

- The explosions are slot 10 (`0x0106`, size 4, from 2698) and slot 16 (`0x0107`, size 8, 2710 to about 2743, peak 51200 at 2736), both at (−3450.69, −0.3, 2488.1).
- Slot 10 was shape `0x7F04` until about 2690, moving +x about 0.06 m a tick, reaching the anchor and then becoming the explosion: what blows up is the slot's own former shape, no longer drawn.
- Near the anchor at 2730: slot 19 (`0x0101`, 1.44 m, arrived between 2690 and 2700, then at rest), slot 24 (`0x0101`, 2.06 m, at rest), slot 12 (`0x4150`, 2.10 m, moving +x about 2.9 m/s) and slot 14 (`0x3A26`, 2.32 m, moving with 12).
- CTRY: slot 11 (`0x0107`) sits on slot 0 (`0x7F37`) at 0.00 m, at rest from 840 to 890.
- If the vehicle under the fireball is slot 12, a passer-by, it is not what blows up: it stays solid, the lift stands, and the departure from the capture is documented.

## Steps

0. **Baselines.** Release binary and `mise run parity -- --software-only --films ctry,intro` outputs at `742b4ce`, kept for `cmp`.
1. **Apply the spike** and keep its release binary as the uncached timing baseline.
2. **Core opt-in and age cache** (`scene/{blast.rs,film.rs,mod.rs}`): `with_blasts`, the word track, the fractional lerp; replace `blast`'s nine arguments with a struct.
   Tests: on a synthetic CTRY word list the cached age equals `blast_age` over `timeline.sample` at every integer tick 851 to 885; the age never falls across fractional ticks; no `with_blasts`, no blasts; a slot whose shape changes counts as new.
3. **The INTRO and CTRY check.** A diagnostic-look render with labels at INTRO 2730 names the actor under the fireball; an `#[ignore]` corpus test prints, per blast tick of CTRY 851–885 and INTRO 2698–2745, the blast slot, each actor within three sizes (distance, extent-box distance, at rest, excluded) and the solids by source.
   The table goes in the journal.
4. **Exclusion rule and solids** (`scene/blast.rs`, `film.rs`).
   Left out of a blast's solids: its own slot; any actor whose origin is within 0.5 m; any actor at rest whose extent box, grown by a quarter of the cel's side, holds the anchor.
   A moving actor is never left out.
   Seams closed: a box or cube whose nested list holds a plane becomes a solid; a placement or prop with no collision list adds its extent box unless that box holds the anchor; the ground is `World::ground_plane` sampled on a grid round the anchor, not one plane.
   Tests: an at-rest box holding the anchor is left out (the test #1719 lacked), the same box moving is kept, a 0.4 m actor with no extent is left out, a box 3 m away is kept, an INTRO-like fixture; the grid on a slope; the nested plane; the extent fallback.
5. **Renderer** (`particles.rs`, `lib.rs`, `renderer/mod.rs`, `scene_renderer.rs`, `pipeline.rs`, `mode13h.wgsl`).
   `pub enum Explosions` and `ModernEffects::explosions` replace `Settings::from_env`; one sphere mesh per mode; the particle pipelines move into `particles.rs`, so `pipeline.rs` gains one field and one call away from #1740's hunks.
   The guarantee: each sphere marches its closed-form path from the emitter in chords tested against every solid grown by its radius and stops before the first hit; `settle` then runs; a final check shrinks a sphere to its clearance or drops it.
   Sparks end at their first hit.
   Tests: over seeded random solid sets (stacks, a box over the ground hold, a thin wall, slopes) at 12 ages, every sphere and spark chord is outside every solid and above the ground; the spike's determinism, icosphere and light tests stay.
6. **CLI** (`config/{mod.rs,tests.rs}`, `main.rs`): the flag beside `--sun-shadows`, refused without the modern look, modern defaulting to `textured-facets`, `with_blasts` in `main.rs`.
7. **GPU tests** (`tests/gpu/modern_particles.rs`), 320x240, one explosion each: a nearer wall keeps its pixels; a wall beside the anchor seen from its far side equals the wall alone; nothing of the blast below a level eye's horizon; the fire lights a facing wall with no cel; Mode 13h byte-identical with blasts on or off; `cels` equals the page without blasts; a nearer sprite keeps its pixels; a tick renders identically twice.
   Run with `STUNT_REQUIRE_GPU=1 mise run test-gpu -- -- modern_particles` on lavapipe.
8. **Mode 13h and timing.** `cmp` the eight `.zst` files of the parity run against the baseline and check SSIM delta 0.
   CPU cost of the cache: instruction counts (cachegrind) and `--report-timing` wall clock, spike against branch, on INTRO 2700..=2760 and CTRY 840..=900; GPU timing is filed as an `env:local-only` follow-up with the exact command.
9. **Clips and stills for Neil**: the capture beside `textured-facets`, `spheres` and `faceted` (and `cels`) for CTRY 840..=900 and INTRO 2700..=2760, at real speed and a third, in the project's files; stills at CTRY 868 and INTRO 2730 and 2742 committed in `images/`.
10. **Docs and research** as in decision 6; the README `outcome`; follow-up issues (GPU timing, `SMOKE.BIN` particles, sparks on bright ground).
11. **Gate and PR**: `mise run check`, a fresh review of the docs, research and plan, the PR, `mise run merge-bar`.

## Risks

- **#1740** edits `pipeline.rs`, `scene_renderer.rs`, `renderer/mod.rs`, `mode13h.wgsl` and the how-to's lamp paragraphs; keep our hunks away from theirs, and merge `origin/main` if it lands first.
- **Conservative solids** may hollow or thin a fireball beside props; judge from the census and the stills, and tell Neil.
- **The terrain grid and the placement scan** cost CPU; measure them in step 8.
- **Fractional-tick ages** differ slightly from the spike's between integer ticks.

**Model tier:** `medium` with `model-context:wide`: the decisions are set, but the patch is 2,072 lines over four crates, a shader, GPU tests, timing and clips.
