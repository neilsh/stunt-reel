"""Render ticks with STUNT_DBG_FACE_DUMP set, printing stuntreel's stderr (FACE lines) to a file."""
import os, subprocess, sys
from pathlib import Path
from stunt_reel import dataroot, parity_pipeline
film, ticks, out, log = sys.argv[1], [int(t) for t in sys.argv[2].split(",")], Path(sys.argv[3]), sys.argv[4]
def run(argv, env=None, timeout=None, **kw):
    e = dict(os.environ, **(env or {}), STUNT_DBG_FACE_DUMP="1")
    with open(log, "w") as fh:
        subprocess.run(argv, env=e, stderr=fh, stdout=subprocess.DEVNULL, check=True)
with parity_pipeline.reference_job(dataroot.data_root(), film) as job:
    parity_pipeline.render_film(job, out, ticks=ticks, software_only=True, run=run)
