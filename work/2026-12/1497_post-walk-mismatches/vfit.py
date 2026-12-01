"""Per actor face: fit per-vertex levels to our render and to the capture from vertex-weight renders.

#1434's vfit.py for renders drawn by the edge walk: our render floors the 8.8 value as PLAYONE
does, so both fits add 0.5 and a delta within ±0.5 is agreement. Prints one line per fitted face,
then a summary by face kind: "uniform" when our fitted levels span 0.3 or less (flat faces, and
Gouraud faces whose corners share a level), "graded" otherwise, by corner count.
Args: <stores dir> <film> <capture frames dir> <ticks> [min px]. Stores: base-, face-, w0..w5-<film>.
"""
import sys
from collections import Counter
from pathlib import Path
import numpy as np
from stunt_reel.parity_artifacts import RenderStore, read_page, LAYER_FIRST_ACTOR
from stunt_reel.matched_frames import Reference

B = Path(sys.argv[1]); film = sys.argv[2]; capdir = Path(sys.argv[3]); ticks = [int(t) for t in sys.argv[4].split(",")]
minpx = int(sys.argv[5]) if len(sys.argv) > 5 else 12
base = RenderStore(B / f"base-{film}"); face = RenderStore(B / f"face-{film}")
ws = [RenderStore(B / f"w{k}-{film}") for k in range(6)]
ref = Reference(capdir, base)
g = base.record.geometry; W, R = g.width, g.plane_rows()
by = {f.film_tick: f for f in ref.capture.frames}
P = lambda a: np.frombuffer(bytes(a), np.uint8)[: W * R].astype(int).reshape(R, W)
def group(v):
    return np.where(v < 32, v // 16, 2 + (v - 32) // 32)
summary = Counter()
for t in ticks:
    f = by[t]; rt = f.render_tick
    pb = read_page(base, rt)
    cap = P(ref.matched_frame(f, rt).capture_indices()); ours = P(pb.indices); lay = P(pb.layers)
    fid = P(read_page(face, rt).indices)
    wt = np.stack([P(read_page(s, rt).indices) for s in ws]) / 120.0
    act = lay >= LAYER_FIRST_ACTOR
    key = np.where(act, lay * 256 + fid, -1)
    inner = act.copy()
    for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
        inner &= np.roll(np.roll(key, dy, 0), dx, 1) == key
    print(f"== {film} {t}: ordinal n px | ours levels (+0.5) | capture levels (+0.5) | delta | rms ours cap | mism in face")
    for kk in sorted(np.unique(key[act])):
        m = inner & (key == kk) & (group(cap) == group(ours))
        if m.sum() < minpx:
            continue
        Wm = wt[:, m].T
        nz = [k for k in range(6) if Wm[:, k].sum() > 0]
        if not nz:
            continue
        n = int(max(nz) + 1)
        A = Wm[:, :n]
        mm = int(((cap != ours) & act & (key == kk)).sum())
        if np.linalg.matrix_rank(A) < n:
            print(f"  face {kk % 256 - 1}: rank-deficient ({n} corners, {m.sum()} px)")
            summary["rank-deficient faces"] += 1
            continue
        lo, *_ = np.linalg.lstsq(A, ours[m].astype(float), rcond=None)
        lc, *_ = np.linalg.lstsq(A, cap[m].astype(float), rcond=None)
        ro = np.sqrt(np.mean((A @ lo - ours[m]) ** 2)); rc = np.sqrt(np.mean((A @ lc - cap[m]) ** 2))
        lo += 0.5; lc += 0.5
        d = lc - lo
        kind = "uniform" if lo.max() - lo.min() <= 0.3 else ("graded-tri" if n == 3 else "graded-poly")
        summary[(kind, "faces")] += 1; summary[(kind, "mism")] += mm
        for x in np.abs(d):
            summary[(kind, "<=0.5" if x <= 0.5 else "<=1.5" if x <= 1.5 else ">1.5")] += 1
        fmt = lambda v: "[" + " ".join(f"{x:6.1f}" for x in v) + "]"
        print(f"  {kk % 256 - 1:3d} n={n} px={m.sum():4d} | {fmt(lo)} | {fmt(lc)} | {fmt(d)} | {ro:4.2f} {rc:4.2f} | {mm} {kind}")
print(f"-- {film} summary (vertex |delta|: <=0.5 agree, <=1.5 one level, >1.5 more):")
for kind in ("uniform", "graded-tri", "graded-poly"):
    print(f"   {kind}: {summary[(kind, 'faces')]} faces, {summary[(kind, 'mism')]} mismatched px, vertices "
          f"{summary[(kind, '<=0.5')]} / {summary[(kind, '<=1.5')]} / {summary[(kind, '>1.5')]}")
print(f"   rank-deficient faces skipped: {summary['rank-deficient faces']}")
