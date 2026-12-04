# Journal: modern-look lamps with a soft glow in a pass of their own

## 2026-12-03: a core in the main pass, the glow in a pass after it

- **Question**: can an `OP_DOT` lamp in the modern look be a small opaque core with light round it that fades into what lies behind, inside the #1693 disc and no brighter, without the dark rings that blending the glow in the main pass left (`02ca05b`)?
- **Method**: on the branch from `main` `8c5ba1f`, canonical lavapipe in a cloud session.
  The main pass discards a lamp fragment past `LAMP_CORE_RADIUS` (0.35) of the radius; a pass after the ground shadow's composite and before the post chain redraws every slice that may hold a lamp through `vs_modern_lamp` (any other vertex is moved out of the clip volume) and `fs_modern_lamp_glow`.
  Pictures: `stuntreel --headless <FLM> --all <capture ALL> --sidata <corpus>/siarchive/Developer/FreeFlight/SIDATA --look modern --bloom --width 1280 --height 960 --tick-range T..=T --software-only -o`, `land` 133 and `location` 1475, on `main` and on the branch, cropped and enlarged.
- **Result**: the plan's design needed three changes, each found in the pictures or the tests.
  - Additive glow (the plan's premultiplied colour with alpha 0) made the ring round the core whiter than the core over the 208-grey test sky, since the glow's colour already carries the white mix; and the test world drew its quad twice, doubling it.
    The glow is instead laid over the scene with premultiplied alpha, opaque by `LAMP_GLOW` (1.0) at the core's edge and falling as one less the squared offset to none at the rim, so no glow pixel is brighter than the colours it mixes.
    The doubled quad was the test helper `push_mesh` registering its node as a root twice (`allocate_node` already does); a real world's slices carry no duplicate (262 tagged slices, 262 distinct, `location` 1475).
  - A glow depth-tested at the lamp's own depth lost the half of a runway lamp's quad that the ground in front of it covers: LAND's lamps shrank to their cores.
    The glow stands `LAMP_GLOW_REACH` (0.1) of the lamp's distance nearer the eye.
  - That let a lamp that something just in front of it hides (the bridge's far-side lamps behind its deck) show a hollow ring, and so did a runway lamp a later ground slice paints over, as `PLAYONE`'s painter does.
    The glow pass now has no depth attachment and reads the main pass's depth as a texture: it draws a lamp's glow only where the depth at the lamp's centre is still the core's, which `lamp_clip` draws `LAMP_CORE_PULL` (0.01) of its distance nearer than the dot so that it differs from the ground's.
    A lamp in a decal slice, whose core writes no depth, takes no glow.
  - With these, the bridge lamps glow over the ocean with no rings and LAND's runway lamps keep a soft edge: [`images/land-133-lamp-glow-bloom.png`](images/land-133-lamp-glow-bloom.png), [`images/location-1475-lamp-glow-bloom.png`](images/location-1475-lamp-glow-bloom.png), before above and after below.
    A runway lamp the ground paints over only in part can still show a glow round a few grey core pixels (`land` 133, near (616, 240)).
    The lamps read smaller than #1693's solid discs where their glow fades over a bright ground.
- **Verdict**: adopted, for Neil to tune `LAMP_CORE_RADIUS` and `LAMP_GLOW` against the pictures.
- **Lives in**: [`render-the-modern-look.md`](../../../docs/howto/render-the-modern-look.md) and the `LAMP_*` comments in `mode13h.wgsl`.

## 2026-12-03: cost, parity and tests

- **Question**: what does the glow pass cost on lavapipe, and does anything outside the modern look move?
- **Method**: `main` `8c5ba1f` and branch release binaries, alternating, four runs each, `--look modern --bloom --width 1280 --height 960 --fps 50 --video --software-only --report-timing` over `land` 108..=157 and `location` 1450..=1499, on an otherwise idle 4-CPU container; `mise run parity -- --software-only` with the branch binary, then with `main`'s copied in under `--no-build`, and `cmp` of the store files; `STUNT_REQUIRE_GPU=1` GPU tests on lavapipe.
- **Result**: the loop medians rose 1.9% on `land` (5346 to 5448 ms), within its runs' spread (main 5053–5618 ms), and 3.0% on `location` (5627 to 5795 ms), where every branch run (5724–6112 ms) is slower than `main`'s slowest (5713 ms), so that cost is real: [`timing.csv`](timing.csv).
  Both are under the plan's 10% bar, so no lamp-free draw is skipped.
  All 28 store files of the seven films are byte-identical between the two binaries, and every film's SSIM and IoU match `expected/lavapipe.toml` to 1e-7.
  The GPU suite passes, 201 tests, with the lamp tests rewritten for the core and glow: the lamp lights no pixel past its rim and one page pixel and none brighter than its centre, the glow fades between a dark wall's luma and the core's, the wall drawn after a world lamp shows through its glow, a lamp hidden 2 m in front of it (inside `LAMP_GLOW_REACH`) changes no pixel (it fails with the centre test turned off), and a world lamp matches a shape's.
- **Verdict**: control.
- **Lives in**: this journal.
