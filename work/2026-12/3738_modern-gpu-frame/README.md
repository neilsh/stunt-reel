---
title: "Modern-look GPU frame time on a Windows laptop"
started: 2026-12-29
issue: 3738
outcome: "Recorded 276 runs on both laptop GPUs and filed lamp, shadow-mask and shared-depth prototypes."
---

# Modern-look GPU frame time on a Windows laptop

The [journal](journal.md) records the benchmark commands, controls and figures for [#3738](https://github.com/neilsh/stunt-reel/issues/3738).
The [run summaries](runs.csv) contain one row per validated run.

## Reproduction

Copy `prof.cjs` and `instrument.js` from [the #3739 work folder](../3739_modern-cpu-frame-prep/) to `build/scratch/` and apply [`harness.patch`](harness.patch) there.
Use Node 24 with Playwright 1.60.0 and installed Chrome.
Run `mise run site` and `mise run site-preview` at the revision in the journal with the manifest-pinned kit from the local data root.
The High + AO cases use port 4323 and the WASM build with [`ao.patch`](ao.patch).

Run [`run.py`](run.py) with the group name followed by `--harness build/scratch/prof.cjs --data <data root> --output build/scratch/3738-data`.
Use two rounds for `ao`, `gpu`, `cpu` and `shaders`, three for `pacing` and one for `controls`, `trace` and `skips`.
For `shaders`, copy [`opaque-fill.json`](../3739_modern-cpu-frame-prep/opaque-fill.json) into the output directory as `opaque.json` and copy [`specialized.json`](specialized.json) there under the same name.
[`summarize.py`](summarize.py) takes the output directory and the path of the CSV to write.
