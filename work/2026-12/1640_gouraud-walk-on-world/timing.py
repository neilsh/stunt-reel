"""#1640 cost: time LOCATION's whole render at DBG_WORLD_WALK=0 and 1, alternating, twice each."""
import os, sys, time, shutil
from pathlib import Path
from stunt_reel import parity_pipeline, dataroot
REPO = Path(__file__).resolve().parents[2]
film = sys.argv[1]
out = REPO / "build/scratch/timing" / film
with parity_pipeline.reference_job(dataroot.data_root(), film) as job:
    for rep in range(2):
        for mode in ("0", "1"):
            d = out / f"v{mode}-{rep}"
            shutil.rmtree(d, ignore_errors=True)
            log = out / f"walk-{mode}-{rep}.log"
            log.parent.mkdir(parents=True, exist_ok=True)
            log.unlink(missing_ok=True)
            env = dict(os.environ, DBG_WORLD_WALK=mode, DBG_WORLD_WALK_LOG=str(log))
            t = time.monotonic()
            parity_pipeline.render_film(job, d, env, software_only=True)
            print(f"{film} mode {mode} rep {rep}: {time.monotonic()-t:.1f} s", flush=True)
