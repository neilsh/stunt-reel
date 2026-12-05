# Journal: smoke columns as particles

## 2026-12-05: Smoke column styles recorded

- **Question**: should the modern look draw `SMOKE.BIN`'s smoke column as particles, as it draws explosions (#1741), and if so as opaque spheres (the plan's B) or soft blended discs (C), against today's cels (A); and how does the column's table tell it apart from shape `0x7E49`'s, which the same clock word sweeps?
- **Method**: on `main` `b12f99ed` and this branch, in a cloud session on lavapipe.
  Census: `stuntreel film-slots` on each of the 14 `.FLM` films in the data root's corpus every 20 ticks from 0 to 11,980, looking for a slot drawing `0x3A80` or `0x010D`.
  The column: the words of `siarchive/SITools/OBJECTS/Planes/SMOKE.BIN` (288 bytes) beside its source `SMOKE.SOD`.
  Shots: copies of `stisldem/VAULT/INTRO.FLM` with slot 19's CREATE shape word `0x0101` made `0x3A80` (six CREATEs, at `0x5B31`, `0x6975`, `0x7147`, `0x81AF`, `0xE116` and `0xE911`), and of `CTRY.FLM` with slot 0's `0x7F37` made `0x3A80` (at `0x000A` and `0x0FFC`), checked with `film-slots` (`build/scratch/patch.py`, not committed); rendered with `--game corpus/stuntisl --sidata corpus/siarchive/Developer/FreeFlight/SIDATA --software-only`, INTRO 2700 to 2850 and CTRY 900 to 1050 at 480x360 and 50 fps with `--video`, once in Mode 13h and once per `--smoke` style in `--look modern`, the four laid out two by two with ffmpeg; stills of INTRO 2775 and CTRY 950 at 400x300 the same way.
- **Result**:
  - *Census*: no slot of the 14 films draws either shape, so every shot is a patched film.
  - *The column*: eleven `OP_ANIMATE`s on selector `0x10`, each a table of cels `0x1F11` to `0x1F14` starting at its own one of the four (`1F11 1F12 1F13 1F14`, `1F12 1F13 1F14 1F11`, ...), at registers 0 to 10, which `SMOKE.SOD` sets from 0 to 6,100 units up the shape's axis, sized 600, 900, 1,300, 2,100, 2,900, 3,600, 2,900, 2,100, 1,300, 900 and 600 (the macro's sizes; the stored words are half).
    `0x7E49`'s table has eight frames, so four frames holding all four smoke cels tell the column apart.
    In CTRY at 950 the column's foot is 1.88 m up and its top 10.5 m above that, its puffs 0.59 m to 3.52 m across; ten solids lie within 1.5 sides of the foot, one of them a pillar 2 m square and 5.6 m tall 0.9 m from it.
  - *B's first version* stopped each sphere's path where it came nearer a solid than its radius, as fire does: at CTRY 950 the pillar stopped most spheres near the foot, and the column drew as two clumps.
    Stopping a path only where its centre comes within a hundredth of the side of a solid gave the whole column; the unit test `nothing_rises_through_a_roof_over_the_column` fails with no reach at all (a sphere centred 8.8 m up over a roof 5 m up), and passes with the hundredth.
  - *Fade*: spheres shrinking away from 0.7 of their life left the top third of the column bare beside the cels; from 0.85 the unit test's column (`SMOKE.SOD`'s, 10.5 m tall) has spheres centred above 9.5 m.
  - *The look*: [`images/intro-2775-ctry-950-smoke-styles.png`](images/intro-2775-ctry-950-smoke-styles.png) puts Mode 13h, the cels, B and C side by side; the clips are in the project's files, `/mnt/project-files/1749-smoke/` (`intro-smoke-styles.mp4`, `ctry-smoke-styles.mp4`).
    B's opaque faceted spheres read as a pile of grey rocks, most of all low in the column where they are largest; C's discs read as smoke.
  - *Mode 13h*: on the branch, `mise run parity -- --software-only --films ctry,intro` scores CTRY 0.9763 SSIM, SSIM delta +0.0000001 to the lavapipe pin, and INTRO 0.9701, delta −0.0000001; IoU 0.9973 and 0.9913 against the pin's 0.9973292 and 0.9912612, on llvmpipe ([`parity.txt`](parity.txt)); a scene asks for its columns only with `--smoke` other than `cels`, which the parity look refuses.
- **Verdict**: B and C are built behind `--smoke particles` and `--smoke billboards`, with `cels` the default until Neil picks one from the clips; the recommendation is C, since B does not read as smoke.
- **Lives in**: the rules in [`render-the-modern-look.md` § Smoke columns](../../../docs/howto/render-the-modern-look.md#smoke-columns); the column's tables in [`sod-animate.md` § 2](../../../research/playone-exe/sod-animate.md#2-frame-selection).
- **Notes**: the plan's "a period wraps without a pop" is pinned as the stream's volume moving under 5% of its mean a half tick, over 400 ticks, in `a_column_streams_steadily_from_its_foot_to_its_top`.
