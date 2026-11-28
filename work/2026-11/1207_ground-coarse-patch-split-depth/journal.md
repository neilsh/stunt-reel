# Journal

## 2026-11-28: the coarse patches draw by split depth; four reference captures were missing

`[Bounded Observation]`, the code at the commit that adds `world/ground_split.rs`, on the WSL Ubuntu 24.04 lavapipe.

- **Question**: does drawing a coarse ground patch only past its `SP_GROUND` split distance and its finer patches within it (`PLAYONE.EXE` image `0x239C`, [`world-scene.md`](../../../research/playone-exe/world-scene.md) section 2) raise any reference film's `mean_ssim_scored`?
- **Track**: evidence-backed, image offset `0x239C`; no `--target` range, since the rule is the criterion.
- **Groups found** (`SCENERY.scn` and `MAP.BIN` of the corpus's FreeFlight copy, read by a throwaway test): 12 coarse patches, each matching exactly one `SP_GROUND` node by split distance (`c >> 1`), patch count and a centre within one raw unit of the coarse polygon's mean corner.
  Records 68 and 82 share a split distance and a patch count; their centres, 1,100 units apart, tell them apart.
  All 12 verify, so none keeps the old draw.
- **Depth unit**: the gate is the `SP_1NODE` branch gate with an extent that leaves its threshold at `splitdist`, so the depth word is the high word of the depth row, as for props, and `splitdist` is not detail-scaled.
- **Method**: `mise run sweep -- --var DBG_GROUND_SPLIT=0,1 --films intro,balloon,traintnl`, the switch uncommitted, on a data root whose `intro`, `balloon` and `traintnl` captures match their `references.toml` pins.
- **Result**: the two variants score the same to four decimals on each of the three films (intro 0.9247, balloon 0.9091, traintnl 0.9221); the worst frame moved by -0.0001 and no frame fell by more than 0.005.
  This is a subset with no verdict: the adoption rule judges every reference film.
- **Blocked**: the `ctry`, `land`, `bomb` and `location` captures in the data root no longer match their pins (the sweep stops with `it was replaced, so repin it in a reviewed commit or restore it`); the pinned captures are in the R2 archive `v2/captures-289c5e30f095da44.tar.zst`, which needs the R2 key pair this session lacks.
  Which films see the groups is untested here: the 12 centres lie from raw `(3275, 0, -7)` to `(-4317, -76, -4064)`, and the three films measured show no effect.
- **Verdict**: not judged. The change is committed on its branch and not adopted; `expected/lavapipe.toml` is not repinned.
- **Lives in**: nothing yet. On adoption, `world-scene.md` section 2 loses its `#1207` gap sentence.

## 2026-11-28: the coarse patches draw by split depth, the sweep and a hole it found

`[Bounded Observation]`, the code at `2ec81435` and the sweep at the rebased tree on `origin/main` `4488532d`, on the canonical WSL Ubuntu 24.04 lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)`), every reference film's capture hashing to its `references.toml` pin (`mise run capture-digest`).

- **Question and track**: as the entry above: evidence-backed, image offset `0x239C`, no `--target`.
  Command: `mise run sweep -- --var DBG_GROUND_SPLIT=0,1 --track evidence --record work/2026-11/1207_ground-coarse-patch-split-depth --topic split-depth-ground`, the switch uncommitted in the WSL worktree.
- **First sweep** (`73fea53c`'s logic, [`sweeps/split-depth-ground-before-fix.toml`](sweeps/split-depth-ground-before-fix.toml)): `winner: DBG_GROUND_SPLIT=1 adopts (evidence, film means; 23 frames down >0.005, listed)`.
  Film means, candidate minus baseline, unrounded: ctry +0.0000069, intro +0.0000093, land 0, balloon +0.0000103, traintnl 0, bomb 0, location -0.0006735.
  The 23 frames were all LOCATION, ticks 3587 to 3774 mostly, worst 3621 at -0.0346: ocean showed in street ground the capture has.
- **Cause**: a one-group-at-a-time sweep on LOCATION (`DBG_GROUND_ONLY`, throwaway) put every fall in group 0, `MAP.BIN` record 0 (colour 14) over record 120.
  Record 120's octagon has three `-32768` anchors, so `patch_corners` rejects it and the world draws none of it; with the coarse patch gated off inside its 2,499 split distance, nothing drew there.
  The other 11 groups changed no LOCATION frame by more than 0.0001.
- **Fix** (`2ec81435`): a group verifies only when its coarse patch and every finer patch have valid anchors throughout, as the issue asks for an inconsistent group (it keeps the old draw).
  Unit test `a_group_with_an_undrawn_member_keeps_every_patch_drawn` gives the finer patch a sentinel corner the coarse quad does not use, and fails with the anchor check disabled.
- **Second sweep** ([`sweeps/split-depth-ground.toml`](sweeps/split-depth-ground.toml)): `winner: DBG_GROUND_SPLIT=1 adopts (evidence, film means)`, no frame down by more than 0.005 on any film, worst frame -0.0001.
  Film means, candidate minus baseline, unrounded: ctry +0.0000069, intro +0.0000093, land 0, balloon +0.0000103, traintnl 0, bomb 0, location +0.0000007.
  Scored SSIM to four decimals, both variants: ctry 0.9477, intro 0.9247, land 0.9418, balloon 0.9091, traintnl 0.9221, bomb 0.9216, location 0.9179.
  `mise run judge -- --recheck` on both figures files gives the winner lines above.
- **Verdict**: adopts under the evidence-backed rule (at least one film rises, no film falls by more than 0.002, no tick lost).
  The rises are about 1e-5, far below the 0.002 noise floor, so the score says the rule is not misapplied and nothing about its size.
  `expected/lavapipe.toml` repinned in `2bd161b6` on the clean `crates/` tree `6be330be`; `gpu.toml` untouched.
- **Lives in**: [`world-scene.md`](../../../research/playone-exe/world-scene.md) section 2, the `No distance cut` paragraph.
