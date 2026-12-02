"""#1640 census: render a reference film at DBG_WORLD_WALK=0,1,2 and count the pixels each moves."""
import os, sys, json
from pathlib import Path
from stunt_reel import parity_pipeline, dataroot
from stunt_reel.parity_artifacts.store import RenderStore

REPO = Path(__file__).resolve().parents[2]
film = sys.argv[1]
out = REPO / "build/scratch/census" / film
out.mkdir(parents=True, exist_ok=True)
root = dataroot.data_root()
with parity_pipeline.reference_job(root, film) as job:
    for mode in ("0", "1", "2"):
        d = out / f"v{mode}"
        log = out / f"walk-{mode}.log"
        log.unlink(missing_ok=True)
        env = dict(os.environ, DBG_WORLD_WALK=mode, DBG_WORLD_WALK_LOG=str(log))
        if not (d / "render.json").exists():
            parity_pipeline.render_film(job, d, env, software_only=True)
stores = {m: RenderStore(out / f"v{m}") for m in "012"}
rows = []
for tick in stores["0"].ticks():
    a = stores["0"].frame(tick).indices
    b = stores["1"].frame(tick).indices
    c = stores["2"].frame(tick).indices
    gour = sum(1 for x, z in zip(a, c) if x != z)
    moved = sum(1 for x, y in zip(a, b) if x != y)
    rows.append((tick, gour, moved))
n = len(rows)
frames_g = sum(1 for r in rows if r[1])
summary = {
    "film": film,
    "ticks": n,
    "frames_with_gouraud_pixels": frames_g,
    "gouraud_pixels_total": sum(r[1] for r in rows),
    "gouraud_pixels_max": max((r[1] for r in rows), default=0),
    "moved_pixels_total": sum(r[2] for r in rows),
    "moved_pixels_max": max((r[2] for r in rows), default=0),
    "frames_moved": sum(1 for r in rows if r[2]),
    "top_moved": sorted(rows, key=lambda r: -r[2])[:10],
}
print(json.dumps(summary))
(out / "rows.csv").write_text("tick,gouraud_pixels,moved_pixels\n" + "".join(f"{t},{g},{m}\n" for t, g, m in rows))
