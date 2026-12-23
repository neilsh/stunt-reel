# Journal: window start-up on Vulkan first

## 2026-12-23: window start-up timing on Legion

**Question.**

Does `Renderer::surface` open the window faster when it tries a Vulkan-only instance first (this PR's `acquire_window`) than with every backend, on the owner's Windows machine with an RTX 4070 Laptop GPU?
The stop rule in [issue #3138](https://github.com/neilsh/stunt-reel/issues/3138) is: merge only if the median saving is at least 300 ms, and Vulkan first is faster in at least 10 of 12 pairs.

**Method.**

- Branch `claude/project-thread-euccym-3138` at commit `0be54c0`, the timed code (the docs commit that records it changes only docs), in a worktree under `E:\git\stunt-reel\.claude\worktrees\`, with a throwaway probe that is not committed.
  The probe prints `[probe] surface_open <ms> on <adapter>` after `Renderer::surface`, exits after the first frame, and when `STUNT_PROBE_EVERY_BACKEND` is set uses every backend.
  It prints `[probe] Vulkan alone did not settle it` when the Vulkan attempt falls through.
- Built with `mise exec -- cargo build --release --locked -p stunt-cli` into the short target directory `E:\t3138`, because the first build failed in `zstd-sys` on the long path.
  The binary is `E:\t3138\release\stuntreel.exe`.
- Timing: `mise exec -- uv run python time_window.py E:\t3138\release\stuntreel.exe <CTRY.FLM> <CTRY.ALL> window.csv`.
  The script was kept in the device's worktree at `build\scratch\3138\time_window.py` and was never committed.
  It runs one warm-up round and 12 timed rounds, swapping the order of the two variants each round.
- Inputs: `E:\git\stunt-reel.data\playone-dist\VAULT\CTRY.FLM` and `CTRY.ALL`.
  The laptop was on mains power.
  Heavy programs were to be closed first; the device did not confirm that.
  No rerun: the script ran once to completion.

**Result.**

`open_ms` is `surface_open`; `wall_ms` is the whole process, both over 12 timed pairs with round 0 excluded.
The raw rows are in [`window.csv`](window.csv).

| Variant | open median | open range | wall median | wall range |
|---|---|---|---|---|
| every backend | 1005 ms | 847 to 1602 | 1376 ms | 1203 to 1968 |
| Vulkan first | 728 ms | 590 to 793 | 1087 ms | 961 to 1173 |

- The saving is the median of the twelve per-pair differences (every backend minus Vulkan first), not the difference of the two medians above, which is 277 ms.
- Open saving: median **359 ms**, positive in 12 of 12 pairs.
  Per-pair open savings run from 206 to 833 ms.
- Wall saving: median 360 ms, positive in 12 of 12 pairs.
- The every-backend open times fall in two clusters.
  Rounds 1 to 6 and 12 run 847 to 1025 ms, and rounds 7 to 11 run 1558 to 1602 ms.
  Vulkan first stays at 590 to 793 ms throughout.
- The median open saving is 312 ms in the lower cluster (7 pairs) and 811 ms in the upper cluster (5 pairs).
- Adapter on every row: NVIDIA GeForce RTX 4070 Laptop GPU.

**Window checks.**

These run once each, so they show what happened, not how long it took.

- No Vulkan (`VK_DRIVER_FILES` set to a path that does not exist), every backend: opened on AMD Radeon(TM) 610M, `surface_open` 2359.3 ms, exit 0.
- No Vulkan, Vulkan first: printed `Vulkan alone did not settle it`, then opened on AMD Radeon(TM) 610M, `surface_open` 1358.0 ms, exit 0.
  Both variants end the same way: the same adapter.
- Vulkan limited to the lavapipe manifest (`VK_DRIVER_FILES` set to `<data root>\tools\mesa-25.2.8\x64\lvp_icd.x86_64.json`, Mesa 25.2.8 unpacked after its SHA-256 matched): both variants ended on the same adapter, AMD Radeon(TM) 610M, exit 0.
  Vulkan first printed `Vulkan alone did not settle it` and had `surface_open` 3050.2 ms.
  Every backend had `surface_open` 1353.7 ms.
  One run each.
  The Vulkan-first run was the first launch of the newly unpacked driver.
  It was 1.7 s slower than every backend, above the plan's estimate of up to about 1 s for an extra attempt, and this single run does not separate that cost from driver loading.
  The device also ran a Vulkan-first start with loader logging, read through a filter: the loader found the lavapipe manifest, searched for `vulkan_lvp.dll`, and logged no line containing ERROR; that filter did not show llvmpipe listed as a device.
  So the listing of lavapipe as a device was not confirmed.
  Neither run presented on lavapipe: both named the AMD adapter, so the lavapipe presentation path is not exercised here.
  The plan's cloud run under Xvfb is the only evidence for it.

**Not measured here.**

One machine, one GPU and one film (CTRY).
Headless rendering is unchanged by this PR, so the only numbers here are the window's `surface_open` and wall times.

**Verdict.**

Adopted on the window timing: the stop rule is met (median open saving 359 ms, at least 300 ms; Vulkan first faster in 12 of 12 pairs, at least 10).
The margin is thin in the lower cluster, where the median saving is 312 ms.
The check with Vulkan limited to the lavapipe manifest ends on the same adapter in both variants, which meets the plan's criterion.
Its Vulkan-first open was 1.7 s slower than every backend, above the plan's estimate of up to about 1 s, and this single run does not explain why; the plan says these figures do not decide the PR.

**Lives in.**

[`research/parity/measurement/evidence-limits.md`](../../../research/parity/measurement/evidence-limits.md) § 3, the bullet "Window start-up on Vulkan first".
