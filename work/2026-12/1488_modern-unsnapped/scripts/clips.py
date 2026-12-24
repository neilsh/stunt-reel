"""Modern-look clips of a span from two binaries, side by side."""
import subprocess, sys
from pathlib import Path
from stunt_reel import dataroot, parity_pipeline, all_archive
from stunt_reel.parity_pipeline import REPO_ROOT, SIDATA

main_bin, branch_bin, out_dir, film, span, size = sys.argv[1:7]
w, h = size.split("x")
OUT = Path(out_dir); OUT.mkdir(parents=True, exist_ok=True)
root = dataroot.data_root()
with parity_pipeline.reference_job(root, film) as job:
    link = all_archive.link_build_in(REPO_ROOT, build=False)
    archive = all_archive.resolve_all(job.flm, REPO_ROOT, job.slug, link_build=link, pinned=job.all_sha256, data=job.root)
    parts = []
    for name, binary in (("main", main_bin), ("branch", branch_bin)):
        mp4 = OUT / f"{film}-{name}.mp4"
        argv = [binary, "--headless", str(job.flm), "--all", str(archive), "--tick-range", span,
                "--sidata", str(dataroot.corpus_of(job.root) / SIDATA), "--look", "modern", "--software-only",
                "--width", w, "--height", h, "--video", str(mp4)]
        subprocess.run(argv, check=True, capture_output=True)
        parts.append(mp4)
    a, b = span.split("..=")
    final = OUT / f"{film}-{a}-{b}-{size}-main-left-unsnapped-right.mp4"
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(parts[0]), "-i", str(parts[1]),
                    "-filter_complex", "hstack=inputs=2", "-c:v", "libx264", "-crf", "26", "-pix_fmt", "yuv420p", str(final)], check=True)
    print(final, final.stat().st_size)
