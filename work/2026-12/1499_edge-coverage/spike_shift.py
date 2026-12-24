"""#1499 spike: other-group pixels (over our actor mask ∪ capture-differs-at-our-silhouette) after shifting our render by (dx,dy)."""
import sys
from pathlib import Path
import numpy as np
from stunt_reel.parity_artifacts import RenderStore, read_page, LAYER_FIRST_ACTOR
from stunt_reel.matched_frames import Reference
def group(v): return np.where(v < 32, v // 16, 2 + (v - 32) // 32)
base = RenderStore(Path(sys.argv[1])); ref = Reference(Path(sys.argv[2]), base)
g = base.record.geometry; W, R = g.width, g.plane_rows()
by = {f.film_tick: f for f in ref.capture.frames}
P = lambda a: np.frombuffer(bytes(a), np.uint8)[: W * R].astype(int).reshape(R, W)
for t in [int(x) for x in sys.argv[3].split(",")]:
    f = by[t]; pb = read_page(base, f.render_tick)
    cap = P(ref.matched_frame(f, f.render_tick).capture_indices()); ours = P(pb.indices); act = P(pb.layers) >= LAYER_FIRST_ACTOR
    res = {}
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            o = np.roll(np.roll(ours, dy, 0), dx, 1); a = np.roll(np.roll(act, dy, 0), dx, 1)
            res[(dx, dy)] = int((a & (group(o) != group(cap))).sum())
    best = min(res, key=res.get)
    print(t, "unshifted", res[(0, 0)], "best", best, res[best], " ".join(f"{k}:{v}" for k, v in res.items()))
