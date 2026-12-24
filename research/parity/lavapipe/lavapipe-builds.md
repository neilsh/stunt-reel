---
summary: "Ubuntu's lavapipe 25.2.8 drew identical index planes on a Ryzen under WSL 2 and a cloud Xeon (20,621 ticks); mesa-dist-win 25.2.8 and 26.2.6 differ from it by at most 33 and 359 pixels a tick."
sidebar_label: "Lavapipe builds"
---
# Parity: Lavapipe Builds Against Each Other

* **Scope**: how far different Mesa builds of lavapipe, and one build on two machines, draw different index planes; split from [`lavapipe.md`](lavapipe.md) sections 6 and 7, which holds the clipper mechanism, the adopted fix and the GPU comparison.
  The three builds are Ubuntu's `mesa-vulkan-drivers` 25.2.8 (`llvmpipe (LLVM 20.1.2, 256 bits)`, the canonical lavapipe), and mesa-dist-win 25.2.8 (`llvmpipe (LLVM 21.1.7, 256 bits)`) and 26.2.6 (`llvmpipe (LLVM 23.1.4, 256 bits)`) on the RTX 4070 laptop, set up by [`render-on-lavapipe.md`](../../../docs/howto/render-on-lavapipe.md).
  Section numbers below ("section 2", "section 3 (e)") are those of [`lavapipe.md`](lavapipe.md) unless a sentence says otherwise.
* **Sources**: the 2026-11-21 spike of #908 and #649's 2026-11-24 run, named in each finding.
* **Evidence tier**: stated at the start of each finding.

## One build on two machines

`[Bounded Observation]`, 2026-11-21, `crates` tree `9d08971`, all seven reference films, every tick.
Ubuntu 24.04's `mesa-vulkan-drivers` `25.2.8-0ubuntu0.24.04.5` (`llvmpipe (LLVM 20.1.2, 256 bits)`) drew the same index plane on every one of the 20,621 ticks on an AMD Ryzen 7 7745HX under WSL 2 as on a Claude cloud container's Intel Xeon (compared by per-tick SHA-256, the sorted tick hashes hashed again per film and per 200 ticks), so on this tree one pinned package gave local-windows and the cloud the same pixels.
mesa-dist-win 25.2.8 (`LLVM 21.1.7`) on the Ryzen differs from it on 5 to 201 ticks per film, by at most 33 pixels on a tick (BALLOON 1084) and at most 0.3 pixels per tick on average; it and the Ubuntu package each repeat their own planes exactly on a second run.
Against the RTX 4070 on that machine both differ by the same per-tick means to one decimal (CTRY 6.3, INTRO 8.9, LAND 26.2, BALLOON 8.9, TRAINTNL 5.2, BOMB 11.6, LOCATION 29.8), matching the reversed-depth column of [`lavapipe-depth-ties.md`](lavapipe-depth-ties.md); both were measured with the 0.5 m near plane, which #905 has since moved to 0.1 m.
Their `mean_ssim_scored` lies within 0.0005 of the GPU's on every film, and within 0.000003 of each other.
Seven films took 1 m 43 s on mesa-dist-win and 2 m 34 s to 2 m 37 s on the Ubuntu package under WSL on the Ryzen (49.8 s on the GPU), and 251 s on the cloud's 4 vCPUs; under WSL the data root must lie on the Linux filesystem (CTRY 4.4 s there, 36 s read from `/mnt/e`).
Ubuntu's archive does not keep every version: `25.2.8-0ubuntu0.24.04.4`, which section 2 names, is gone, and a fresh 24.04.5 install came with `.2`, so an exact pin fails at install once Ubuntu supersedes it.
_Source: [Four renderer builds on one crates tree, two machines](../../../work/2026-11/908_backend-agreement/journal.md#2026-11-21-four-renderer-builds-on-one-crates-tree-two-machines)._

## Three lavapipe builds on one tree

`[Bounded Observation]`, 2026-11-24, `main` `37587968`, `crates` tree `d897adcc`, all seven reference films, every tick, on the RTX 4070 laptop: mesa-dist-win 25.2.8 (`llvmpipe (LLVM 21.1.7, 256 bits)`) and 26.2.6 (`llvmpipe (LLVM 23.1.4, 256 bits)`), the canonical lavapipe under WSL 2 (`llvmpipe (LLVM 20.1.2, 256 bits)`) and the GPU, compared by `mise run parity-residue`.

Ticks whose index planes differ, of each film's ticks, and the most pixels differing on one tick:

| Film | Ticks | 25.2.8 vs 26.2.6 | canonical vs 25.2.8 | canonical vs 26.2.6 | GPU vs canonical | GPU vs 26.2.6 |
|---|---|---|---|---|---|---|
| CTRY | 1,320 | 114, 11 | 10, 2 | 118, 11 | 1,218, 14 | 1,215, 13 |
| INTRO | 3,807 | 558, 44 | 24, 4 | 562, 44 | 2,064, 25 | 2,136, 53 |
| LAND | 1,123 | 150, 8 | 1, 1 | 150, 8 | 1,042, 31 | 1,043, 31 |
| BALLOON | 1,179 | 608, 81 | 32, 7 | 613, 81 | 1,114, 17 | 1,119, 83 |
| TRAINTNL | 1,222 | 345, 5 | 10, 3 | 347, 5 | 1,149, 20 | 1,147, 19 |
| BOMB | 3,719 | 1,406, 74 | 23, 5 | 1,407, 74 | 3,288, 77 | 3,287, 82 |
| LOCATION | 8,251 | 1,367, 359 | 108, 8 | 1,406, 359 | 7,548, 359 | 7,549, 321 |

Per tick on average, 26.2.6 differs from the canonical lavapipe by 0.1 to 2.7 pixels (BOMB the most) and the GPU from either by 2.2 to 8.4.
To the seven decimals the runs print, every film's `mean_ssim_scored` on 26.2.6 lies within 0.0000125 of the canonical lavapipe's (INTRO) and within 0.0000269 of the GPU's (BALLOON), and 25.2.8's within 0.0000015 of the canonical's (BALLOON, whose run prints the delta from unrounded scores as -0.0000016).
So on this tree moving from 25.2.8 to 26.2.6 changed no film's printed score by more than 0.0000121, under a hundredth of the 0.002 bound, and on each film drew fewer differing pixels per tick than the GPU draws against any of the three builds; the `lavapipe` rows' adapter check (section 4) reads `not comparable: other adapter` on every film for both mesa-dist-win builds.

Of the 17,001 pixels 25.2.8 and 26.2.6 draw differently, 98.5% are edge pixels (a 4-neighbour of another index on either build) and 59.0% stand alone; 68.5% keep one layer on both.
The largest regions:

* **LOCATION 780 and 722** (359 and 321 pixels): a band of actor layer 16 at index 0 against the terrain at 76, rows 80 to 91, to the screen's right edge; one build draws the actor and the other the terrain, the opposite way at the two ticks, and the GPU agrees with 26.2.6 at 780 and with 25.2.8 at 722.
  No pixel of either band is one the clipper breaks (a sentinel build marking non-finite `shade`); not traced further.
* **BALLOON 144** (81): 78 are one component of actor layer 17, 168 on 25.2.8 and the GPU against 169 on 26.2.6.
  Compared by coordinate in the saved stores, all 78 are pixels the sentinel marks on 25.2.8 and none are on 26.2.6.
  `[Supported Inference]` so 25.2.8 draws them by the ratio `shade·w / w` (section 3 (e)) and 26.2.6 by its own interpolated `shade`, finite there, which rounds one index higher; no `shade` was read out.
  Which pixels the clipper breaks moves with the build, as section 2 found at CTRY 422: BALLOON 145 has 4,043 such pixels on 25.2.8 and none on 26.2.6, yet the two draw it identically.
* **BOMB 3446 to 3730**: the same 15-pixel row on each of the 285 ticks (4,275 of BOMB's 10,029 differing pixels), actor layer 17 at index 56 on 25.2.8 against a prop at 14 on 26.2.6, and the GPU agrees with 26.2.6 on 13 of the 15, on every tick; the sentinel marks none of it at BOMB 3600, the one tick of the run it rendered; not traced further.
* **BOMB 2274 and INTRO 3044** (74 and 44): 36 and 42 groups of at most 7 edge pixels, each within one actor's layer, consistent with edge pixels the two builds give to different polygons of one actor.

_Source: [Three lavapipe builds and the GPU pixel by pixel on one crates tree](../../../work/2026-11/649_lavapipe-builds/journal.md#2026-11-24-three-lavapipe-builds-and-the-gpu-pixel-by-pixel-on-one-crates-tree)._

## Ruled out

* **The clipper's NaN path as the cause of LOCATION 722's and 780's band, BOMB 3600's row and INTRO 3044's edge pixels**, four of the ticks where 25.2.8 and 26.2.6 differ most: a sentinel build marks none of their differing pixels on either build; it rendered no other tick of BOMB 3446 to 3730's row and not BOMB 2274 (above); [journal](../../../work/2026-11/649_lavapipe-builds/journal.md#2026-11-24-three-lavapipe-builds-and-the-gpu-pixel-by-pixel-on-one-crates-tree).
* **Unpacking the canonical Ubuntu lavapipe on Debian 12** (#806): `libvulkan_lvp.so` in `mesa-vulkan-drivers` `25.2.8-0ubuntu0.24.04.5` and `libLLVM.so.20.1` in `libllvm20` `1:20.1.2-0ubuntu1~24.04.3` import `GLIBC_2.38` symbols (`__isoc23_strtol`, `__isoc23_strtoul`, `__isoc23_strtoll`, `__isoc23_strtoull` and `__isoc23_sscanf`, plus `__isoc23_scanf`, `fmod` and `fmodf` in `libLLVM.so.20.1`), and `libLLVM` asks for `GLIBCXX_3.4.32`; Debian 12 has glibc 2.36, below that, and its GCC 12 libstdc++ provides up to `GLIBCXX_3.4.30`, below `libLLVM`'s request; the Vulkan loader loads the driver into the renderer's process, so it cannot load on Debian 12; running the renderer under a separate, newer glibc was not tried ([2026-11-23 journal](../../../work/2026-11/806_antigravity-lavapipe/journal.md#2026-11-23-the-canonical-ubuntu-lavapipe-cannot-load-on-debian-12)); Antigravity's cloud VM later moved to Ubuntu 24.04.5 LTS (glibc 2.39, observed 2026-12-01), where `.claude/cloud-setup.sh --antigravity` now installs the canonical package directly via `sudo apt-get` ([2026-12-01 journal](../../../work/2026-11/806_antigravity-lavapipe/journal.md#2026-12-01-antigravity-cloud-vm-upgraded-to-ubuntu-24045-lts)).

## Open questions

1. Whether CI's runners draw the planes of the first section above, which two CPUs of different vendors did; 26.2.6 scores within 0.0000125 of the canonical lavapipe on `crates` `d897adcc`, at the seven decimals printed (the second section above).
   What sets the two largest regions the second section above leaves unattributed, LOCATION 722 and 780's actor-against-terrain band and BOMB 3446 to 3730's actor-against-prop row: a depth readout there, as the diagnostic of [`lavapipe-depth-ties.md`](lavapipe-depth-ties.md) did, would tell a depth tie from an edge rule.
