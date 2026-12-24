"""Per-face table on actor pixels: our and the capture's index stats, median k, plane-fit RMS, dither flips."""
import sys
from collections import Counter
from pathlib import Path
import numpy as np
from stunt_reel.parity_artifacts import RenderStore, read_page, LAYER_FIRST_ACTOR
from stunt_reel.matched_frames import Reference

base = RenderStore(Path(sys.argv[1])); face = RenderStore(Path(sys.argv[2]))
ref = Reference(Path(sys.argv[3]), base)
g = base.record.geometry
W, R = g.width, g.plane_rows()
by = {f.film_tick: f for f in ref.capture.frames}
minpx = int(sys.argv[5]) if len(sys.argv) > 5 else 15

def plane(a, n):
    return np.frombuffer(bytes(a), np.uint8)[: n].astype(int)

def fit(x, y, v):
    A = np.c_[np.ones_like(x), x, y].astype(float)
    c, *_ = np.linalg.lstsq(A, v.astype(float), rcond=None)
    return np.sqrt(np.mean((A @ c - v) ** 2)), c

tot = Counter()
for t in map(int, sys.argv[4].split(",")):
    f = by[t]
    pb = read_page(base, f.render_tick); pf = read_page(face, f.render_tick)
    cap = plane(ref.matched_frame(f, f.render_tick).capture_indices(), W * R).reshape(R, W)
    ours = plane(pb.indices, W * R).reshape(R, W)
    fid = plane(pf.indices, W * R).reshape(R, W)
    lay = plane(pb.layers, W * R).reshape(R, W); layf = plane(pf.layers, W * R).reshape(R, W)
    act = lay >= LAYER_FIRST_ACTOR
    print(f"== tick {t}: actor px {act.sum()}, layer planes equal {np.array_equal(lay, layf)}, mismatched {(act & (cap != ours)).sum()}")
    print(" face  layer  n  mism | ours lo-hi mean | cap lo-hi mean | same-ramp n k_med k_mean | capfit rms  oursfit rms | flips | other-ramp px")
    ys, xs = np.nonzero(act)
    keys = sorted(set(zip(lay[act].tolist(), fid[act].tolist())))
    rows = []
    for L, F in keys:
        m = act & (lay == L) & (fid == F)
        n = m.sum()
        o = ours[m]; c = cap[m]
        mm = (o != c).sum()
        same = (o // 32 == c // 32) if o.min() >= 32 else (o // 16 == c // 16)
        d = (c - o)[same]
        y, x = np.nonzero(m)
        # interior: all 4 neighbours in the same face
        inner = m.copy()
        inner[1:, :] &= m[:-1, :]; inner[:-1, :] &= m[1:, :]; inner[:, 1:] &= m[:, :-1]; inner[:, :-1] &= m[:, 1:]
        yi, xi = np.nonzero(inner)
        crms = orms = float('nan'); flips = 0
        if len(yi) >= 6:
            crms, cc = fit(xi, yi, cap[inner]); orms, oc = fit(xi, yi, ours[inner])
            # flips: interior pixel whose left and right (or up and down) neighbours agree with each other and not it
            cv = cap
            flips = int(((cv[yi, xi - 1] == cv[yi, xi + 1]) & (cv[yi, xi] != cv[yi, xi - 1])).sum() + ((cv[yi - 1, xi] == cv[yi + 1, xi]) & (cv[yi, xi] != cv[yi - 1, xi])).sum())
        kmed = float(np.median(d)) if len(d) else float('nan')
        rows.append((L, F, n, mm, o.min(), o.max(), o.mean(), c.min(), c.max(), c.mean(), same.sum(), kmed, d.mean() if len(d) else float('nan'), crms, orms, flips, n - same.sum(), len(yi)))
    for r in sorted(rows, key=lambda r: -r[3]):
        if r[2] < minpx and r[3] < minpx: continue
        L, F, n, mm, olo, ohi, om, clo, chi, cm, ns, km, kmean, crms, orms, flips, oth, ni = r
        print(f" {F:4d} {L:5d} {n:4d} {mm:4d} | {olo:3d}-{ohi:3d} {om:6.1f} | {clo:3d}-{chi:3d} {cm:6.1f} | {ns:4d} {km:+4.0f} {kmean:+5.2f} | {crms:5.2f} {orms:5.2f} (int {ni}) | {flips:3d} | {oth}")
