"""Hor+ checks: each (look, page) with main and branch binaries; sha256 and PNGs."""
import hashlib, subprocess, sys
from pathlib import Path
from stunt_reel import dataroot, parity_pipeline, all_archive
from stunt_reel.parity_pipeline import REPO_ROOT, SIDATA

BINS = {"main": sys.argv[1], "branch": sys.argv[2]}
OUT = Path(sys.argv[3]); OUT.mkdir(parents=True, exist_ok=True)
CASES = [("mode13h", 1280, 720), ("modern", 960, 720), ("diagnostic", 960, 720), ("modern", 1280, 720)]
STILLS = [("ctry", 300), ("intro", 1340), ("land", 200), ("balloon", 540), ("traintnl", 1145), ("bomb", 300), ("location", 2050)]
root = dataroot.data_root()
for film, tick in STILLS:
    with parity_pipeline.reference_job(root, film) as job:
        link = all_archive.link_build_in(REPO_ROOT, build=False)
        archive = all_archive.resolve_all(job.flm, REPO_ROOT, job.slug, link_build=link, pinned=job.all_sha256, data=job.root)
        for look, w, h in CASES:
            digests = {}
            for name, binary in BINS.items():
                png = OUT / f"{film}-{tick}-{look}-{w}x{h}-{name}.png"
                argv = [binary, "--headless", str(job.flm), "--all", str(archive), "--tick-range", f"{tick}..={tick}",
                        "--sidata", str(dataroot.corpus_of(job.root) / SIDATA), "--look", look, "--software-only", "-o", str(png),
                        "--width", str(w), "--height", str(h)]
                subprocess.run(argv, check=True, capture_output=True)
                digests[name] = hashlib.sha256(png.read_bytes()).hexdigest()
            same = "identical" if digests["main"] == digests["branch"] else "DIFFERENT"
            print(f"{film} {tick} {look} {w}x{h}: {same}", flush=True)
