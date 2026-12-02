"""Render the seven spike stills with two binaries and compare sha256."""
import hashlib, subprocess, sys
from pathlib import Path
from stunt_reel import dataroot, parity_pipeline, all_archive
from stunt_reel.parity_pipeline import REPO_ROOT, SIDATA, RENDER_FLAGS

BINS = {"main": sys.argv[1], "branch": sys.argv[2]}
OUT = Path(sys.argv[3]); OUT.mkdir(parents=True, exist_ok=True)
LOOK = sys.argv[4] if len(sys.argv) > 4 else "mode13h"
STILLS = [("ctry", 300), ("intro", 1340), ("land", 200), ("balloon", 540), ("traintnl", 1145), ("bomb", 300), ("location", 2050)]
root = dataroot.data_root()
for film, tick in STILLS:
    with parity_pipeline.reference_job(root, film) as job:
        link = all_archive.link_build_in(REPO_ROOT, build=False)
        archive = all_archive.resolve_all(job.flm, REPO_ROOT, job.slug, link_build=link, pinned=job.all_sha256, data=job.root)
        digests = {}
        for name, binary in BINS.items():
            png = OUT / f"{film}-{tick}-{LOOK}-{name}.png"
            argv = [binary, "--headless", str(job.flm), "--all", str(archive), "--tick-range", f"{tick}..={tick}",
                    "--sidata", str(dataroot.corpus_of(job.root) / SIDATA), "--look", LOOK, "--software-only", "-o", str(png), *RENDER_FLAGS]
            subprocess.run(argv, check=True, capture_output=True)
            digests[name] = hashlib.sha256(png.read_bytes()).hexdigest()
        same = "identical" if digests["main"] == digests["branch"] else "DIFFERENT"
        print(f"{film} {tick}: main {digests['main'][:16]} branch {digests['branch'][:16]} {same}")
