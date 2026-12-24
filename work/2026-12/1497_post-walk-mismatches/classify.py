"""Classify each mismatched actor pixel: other ramp (capture draws another material or background),
face-level lighting offset (its face's median capture-minus-ours k != 0), or ramp phase (k == 0);
each split into edge (a 4-neighbour in another face or off the actor) and interior.

#1434's classify.py, which prints the same classes, plus each class's pixels off by one index ("d1")."""
import sys
from collections import Counter
from pathlib import Path
import numpy as np
from stunt_reel.parity_artifacts import RenderStore, read_page, LAYER_FIRST_ACTOR
from stunt_reel.matched_frames import Reference

def group(v):
    return np.where(v < 32, v // 16, 2 + (v - 32) // 32)

def run(basedir, facedir, capdir, ticks, verbose=False):
    base = RenderStore(Path(basedir)); face = RenderStore(Path(facedir))
    ref = Reference(Path(capdir), base)
    g = base.record.geometry; W, R = g.width, g.plane_rows()
    by = {f.film_tick: f for f in ref.capture.frames}
    P = lambda a: np.frombuffer(bytes(a), np.uint8)[: W * R].astype(int).reshape(R, W)
    out = {}
    for t in ticks:
        f = by[t]
        pb = read_page(base, f.render_tick)
        cap = P(ref.matched_frame(f, f.render_tick).capture_indices()); ours = P(pb.indices)
        fid = P(read_page(face, f.render_tick).indices); lay = P(pb.layers)
        act = lay >= LAYER_FIRST_ACTOR
        key = np.where(act, lay * 256 + fid, -1)
        edge = np.zeros_like(act)
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            nb = np.roll(np.roll(key, dy, 0), dx, 1)
            edge |= nb != key
        edge &= act
        same = group(cap) == group(ours)
        k = np.zeros_like(cap)
        for kk in np.unique(key[act]):
            m = act & (key == kk) & same
            if m.any():
                k[key == kk] = int(np.median((cap - ours)[m]))
        mm = act & (cap != ours)
        c = Counter()
        for name, sel in (("other-ramp", mm & ~same), ("lighting k!=0", mm & same & (k != 0)), ("ramp-phase k=0", mm & same & (k == 0))):
            c[name + " edge"] = int((sel & edge).sum()); c[name + " interior"] = int((sel & ~edge).sum())
            c[name + " d1"] = int((sel & (np.abs(cap - ours) == 1)).sum())
        out[t] = (int(act.sum()), int(mm.sum()), c)
        print(f"{t:5d} actor {act.sum():5d} mism {mm.sum():5d} | " + " | ".join(f"{n} {v}" for n, v in c.items()))
    return out

if __name__ == "__main__":
    run(sys.argv[1], sys.argv[2], sys.argv[3], [int(t) for t in sys.argv[4].split(",")])
