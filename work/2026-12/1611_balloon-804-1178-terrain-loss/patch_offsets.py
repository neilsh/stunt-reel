"""Which way the capture's terrain edges sit from ours on a run, by side of the projection centre.

Usage: patch_offsets.py <render store with report.json> <lo> <hi> <capture frames dir>
For each pixel that both pages draw as terrain, away from actors and props, where the indices
differ and our index changes to a 4-neighbour: the capture's index equals our neighbour's above or
below, so the region on that side reaches a row further in the capture (down: the region above
grows down; both: either; sideways: only a left or right neighbour matches). Counts that growth
direction per edge kind (patch: between ramps, shade: within one ramp, #1551's rule) and per
quadrant about the centre (160, 92), with the pixels where either page holds the frame's flat
ground index (the most common terrain index in rows 120-184) apart as `-ground`; also how many mismatches no one-pixel growth explains.
"""
import sys
from collections import Counter
from pathlib import Path

import numpy as np

sys.path.insert(0, 'work/2026-12/1551_terrain-loss-split')
import terrain_split as ts
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import RenderStore, read_report

W, H, V, CX, CY = 320, 200, 185, 160, 92
d = Path(sys.argv[1]); lo, hi = int(sys.argv[2]), int(sys.argv[3])
rep = read_report(d / 'report.json'); st = RenderStore(d); ref = Reference(Path(sys.argv[4]), st)
# growth direction of the capture's region -> the neighbour offset (dy, dx) it comes from
DIRS = {'down': (-1, 0), 'up': (1, 0), 'right': (0, -1), 'left': (0, 1)}
cnt = Counter()
for mm in ref.from_report(rep):
    t = mm.film_tick
    if not lo <= t <= hi:
        continue
    cap = np.frombuffer(mm.capture_indices(), np.uint8)[:W * H].reshape(H, W).astype(np.int16)
    f = st.frame(t)
    o = np.frombuffer(f.indices, np.uint8)[:W * H].reshape(H, W).astype(np.int16)
    l = np.frombuffer(f.layers, '<u2')[:W * H].reshape(H, W)
    terr = (l == 2) & ~((cap >= 224) & (cap <= 239)) & (cap != 208)
    terr[V:] = False
    away = ~ts.dilate(l >= 3)
    big, small = ts.index_edges(o, l == 2)
    sel = l[120:V] == 2
    ground = Counter(o[120:V][sel].tolist()).most_common(1)[0][0] if sel.any() else -1
    cand = terr & away & (o != cap) & (big | small)
    ys, xs = np.nonzero(cand)
    for y, x in zip(ys, xs):
        kind = 'patch' if big[y, x] else 'shade'
        if ground in (o[y, x], cap[y, x]):
            kind += '-ground'
        quad = ('top' if y < CY else 'bottom') + '-' + ('left' if x < CX else 'right')
        hits = [g for g, (dy, dx) in DIRS.items()
                if 0 <= y + dy < V and 0 <= x + dx < W and l[y + dy, x + dx] == 2 and o[y + dy, x + dx] == cap[y, x]]
        v = [h for h in hits if h in ('down', 'up')]
        g = v[0] if len(v) == 1 else ('none' if not hits else 'both' if v else 'sideways')
        cnt[(kind, quad, g)] += 1
        cnt[(kind, 'all', g)] += 1
        cnt[(kind.split('-')[0] + '-any', 'all', g)] += 1
G = ['down', 'up', 'both', 'sideways', 'none']
for kind in ('patch-any', 'patch', 'patch-ground', 'shade-any', 'shade', 'shade-ground'):
    for quad in ('all', 'top-left', 'top-right', 'bottom-left', 'bottom-right'):
        n = sum(cnt[(kind, quad, g)] for g in G)
        if n:
            print(f"{kind:5} {quad:12} n {n:6} " + ' '.join(f"{g} {cnt[(kind, quad, g)] / n * 100:4.0f}%" for g in G))
