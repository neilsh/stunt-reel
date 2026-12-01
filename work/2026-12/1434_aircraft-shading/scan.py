"""For Gouraud quads: recover screen vertices from the weight renders, then predict each interior pixel
by (a) our fan-of-triangles interpolation and (b) a scanline edge-walk (PLAYONE's filler: shade
interpolated along the left and right edges, then linearly across the span), both floored from
level + 0.5; count disagreements with the capture."""
import sys
from pathlib import Path
import numpy as np
from stunt_reel.parity_artifacts import RenderStore, read_page, LAYER_FIRST_ACTOR
from stunt_reel.matched_frames import Reference

B = Path(sys.argv[1]); film = sys.argv[2]; capdir = Path(sys.argv[3]); t = int(sys.argv[4])
faces = sys.argv[5]
frac = float(sys.argv[6]) if len(sys.argv) > 6 else 0.5
base = RenderStore(B / f"base-{film}"); face = RenderStore(B / f"face-{film}")
ws = [RenderStore(B / f"w{k}-{film}") for k in range(6)]
ref = Reference(capdir, base)
g = base.record.geometry; W, R = g.width, g.plane_rows()
f = {f.film_tick: f for f in ref.capture.frames}[t]; rt = f.render_tick
P = lambda a: np.frombuffer(bytes(a), np.uint8)[: W * R].astype(int).reshape(R, W)
cap = P(ref.matched_frame(f, rt).capture_indices()); pb = read_page(base, rt); ours = P(pb.indices); lay = P(pb.layers)
fid = P(read_page(face, rt).indices)
wt = np.stack([P(read_page(s, rt).indices) for s in ws]) / 250.0
group = lambda v: np.where(v < 32, v // 16, 2 + (v - 32) // 32)
act = lay >= LAYER_FIRST_ACTOR
faces = sorted(set((fid[act] - 1).tolist())) if faces == "all" else [int(x) for x in faces.split(",")]
tot = {}
for o in faces:
    m = act & (fid == o + 1)
    if m.sum() < 10:
        continue
    ys, xs = np.nonzero(m)
    Wm = wt[:, m].T
    nz = [k for k in range(6) if Wm[:, k].sum() > 0]
    if not nz:
        continue
    n = int(max(nz) + 1)
    if n < 3 or len(set(np.round(Wm[:, :n] @ np.arange(n), 3))) < 3:
        continue
    lv, *_ = np.linalg.lstsq(Wm[:, :n], ours[m].astype(float), rcond=None)
    lv = np.round(lv)
    # screen positions: fit each fan triangle (0, i, i+1) separately (pixel centres)
    pts = {}
    for i in range(1, n - 1):
        sel = (Wm[:, [j for j in range(n) if j not in (0, i, i + 1)]].sum(axis=1) < 1e-6) if n > 3 else np.ones(len(xs), bool)
        A = Wm[sel][:, [0, i, i + 1]]
        if len(A) < 4:
            continue
        px, *_ = np.linalg.lstsq(A, xs[sel] + 0.5, rcond=None); py, *_ = np.linalg.lstsq(A, ys[sel] + 0.5, rcond=None)
        for j, v in zip((0, i, i + 1), zip(px, py)):
            pts.setdefault(j, []).append(v)
    if len(pts) < n:
        continue
    V = np.array([np.mean(pts[j], axis=0) for j in range(n)])
    L = lv + frac
    # fan prediction
    fan = np.floor(Wm[:, :n] @ L).astype(int)
    # scanline prediction
    scan = np.zeros(len(xs), int); ok = np.zeros(len(xs), bool)
    for yrow in np.unique(ys):
        yc = yrow + 0.5
        hits = []
        for a in range(n):
            b = (a + 1) % n
            (x0, y0), (x1, y1) = V[a], V[b]
            if y0 == y1 or not (min(y0, y1) <= yc < max(y0, y1)):
                continue
            u = (yc - y0) / (y1 - y0)
            hits.append((x0 + u * (x1 - x0), L[a] + u * (L[b] - L[a])))
        if len(hits) < 2:
            continue
        hits.sort()
        (xl, sl), (xr, sr) = hits[0], hits[-1]
        for idx in np.nonzero(ys == yrow)[0]:
            xc = xs[idx] + 0.5
            u = 0.0 if xr == xl else np.clip((xc - xl) / (xr - xl), 0, 1)
            scan[idx] = int(np.floor(sl + u * (sr - sl))); ok[idx] = True
    c = cap[m]; same = group(c) == group(ours[m])
    inner = same & ok
    kind = "tri" if n == 3 else "poly"
    row = np.array([inner.sum(), (ours[m] != c)[inner].sum(), (fan != c)[inner].sum(), (scan != c)[inner].sum(), (scan != fan)[inner].sum()])
    tot[kind] = tot.get(kind, 0) + row
    if "-v" in sys.argv:
        print(f"  face {o} n={n} levels {lv.astype(int).tolist()} px/ours/fan/scan/scan!=fan {row.tolist()}")
for kind, row in sorted(tot.items()):
    print(f"{film} {t} {kind:4s}: px {row[0]:4d} ours!=cap {row[1]:4d} fan!=cap {row[2]:4d} scan!=cap {row[3]:4d} scan!=fan {row[4]:4d}")
