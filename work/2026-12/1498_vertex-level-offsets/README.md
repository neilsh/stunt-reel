---
title: "Find why aircraft Gouraud vertex levels differ from PLAYONE's"
started: 2026-12-01
issue: 1498
outcome: "PLAYONE takes two steps off a SHADE* colour on ramp 0x10 but not off a Gouraud vertex; dropping that from our GVPOLY levels adopted on the evidence track (INTRO 1002 actor mismatches 1,186 to 768); shade-slot reuse and the 0x1CFB stored-matrix light ruled out; most remaining outliers are small, poorly fitted faces"
---

# Find why aircraft Gouraud vertex levels differ from PLAYONE's

The findings are in [`sod-vm-execution.md` § 8.5](../../../research/playone-exe/sod-vm-execution.md#85-polygon-colour-at-shade-time), [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) and [`terrain-shade.md`](../../../research/playone-exe/terrain-shade.md) open question 2; the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

Render stores were under `build/scratch/1498/` (not committed): `mise run frame -- --software-only` at the ten frames, and with #1497's `DBG_FACE_ID.diff` applied, `--var DBG_VWEIGHT=base,face,0,1,2,3,4,5`, each store moved to `<value>-<film>` as #1497's README says.
[`outliers.py`](outliers.py) reads a `vfit.py` output; [`shades_overlap.py`](shades_overlap.py) reads [`raw/shades-census.txt`](raw/shades-census.txt), which a `stuntreel sod-trace` loop over `0x7F00..0x7FFF` in `SUPERSET.ALL` wrote (`s=` lists, `gv=` Gouraud polygons).

Handoff: the open part of [#1498](https://github.com/neilsh/stunt-reel/issues/1498) is BOMB ordinal 13 at 1585 and 1904, two corners two to four steps darker in the capture but agreeing at 2850, and whether the other outliers are level differences at all; a live trace of `0x7F0E`'s shade words (`OP_SHADES` loop head `0x948C`, as plan `actor-light` breaks) at BOMB 1585 and 2850 against our decode would settle it, and needs DOSBox-X on local-windows.
