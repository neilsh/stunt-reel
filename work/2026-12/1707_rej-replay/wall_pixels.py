"""Count the canopy's end-wall pixels (indices 33 to 41) at balloon 749, capture against ours (#1707).

Usage (repo root), after
`mise run frame -- --film balloon --ticks 749 --crop 200,55,235,130 --scale 8 --software-only --var DBG_REJ_REPLAY=0,1`
with `switches/DBG_REJ_REPLAY.diff` applied:
`mise exec -- uv run python work/2026-12/1707_rej-replay/wall_pixels.py`
It reads the two render stores under `build/scratch/frame/balloon/` and counts, in rows 60 to 123 and
columns 218 to 231, the capture's wall pixels, ours, those both draw, and those with the same index.
"""
from stunt_reel import dataroot, parity_pipeline, parity_probe
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.parity_artifacts import read_capture

with parity_pipeline.reference_job(dataroot.data_root(), "balloon") as job:
    found, _ = parity_probe.locate(read_capture(job.capture), [749])
    for name, label in (("store_0_0", "DBG_REJ_REPLAY=0"), ("store_1_1", "DBG_REJ_REPLAY=1")):
        store = REPO_ROOT / "build/scratch/frame/balloon" / name
        _, cap, ren, _ = parity_probe._strip_planes(job.capture, store, found[749], 749)
        c, r = cap[60:124, 218:232], ren[60:124, 218:232]
        wall_c, wall_r = (c >= 33) & (c <= 41), (r >= 33) & (r <= 41)
        for lo, hi in ((60, 100), (100, 124)):
            rows = slice(lo - 60, hi - 60)
            print(
                f"{label} rows {lo}-{hi - 1}: capture {wall_c[rows].sum()}, ours {wall_r[rows].sum()}, "
                f"both {(wall_c & wall_r)[rows].sum()}, same index {((c == r) & wall_c)[rows].sum()}"
            )
