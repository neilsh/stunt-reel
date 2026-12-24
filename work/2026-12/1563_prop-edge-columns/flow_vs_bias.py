"""Does a frame's column (row) bias follow which way its picture moves?

Usage: flow_vs_bias.py <film> <frame_bias output>

Each scored frame's flow is the whole-frame shift (-8..8 px each axis) that best matches the
previous captured frame to the next one, the view's rows 6..179 and columns 8..311, over the
ticks between them. Frames are binned by the sign of the flow on the axis, and each bin sums
frame_bias.py's edges at -1, 0 and +1.
"""

import collections
import sys

import numpy as np

from stunt_reel import dataroot, references
from stunt_reel.bench.planes import load_capture

film, path = sys.argv[1], sys.argv[2]
rows = {int(r[0]): r for r in (line.split() for line in open(path)) if not r[0].startswith("#")}
R = 8
with references.open_reference(dataroot.data_root_flag(None), film) as ref:
    cap = load_capture(ref)
ticks = sorted(cap)
flow = {}
for i in range(1, len(ticks) - 1):
    a, b = cap[ticks[i - 1]].idx[:185].astype(int), cap[ticks[i + 1]].idx[:185].astype(int)
    best = (-1, 0, 0)
    core = a[6 + R : 179 - R, 8 + R : 311 - R]
    for dy in range(-R, R + 1):
        for dx in range(-R, R + 1):
            m = (b[6 + R + dy : 179 - R + dy, 8 + R + dx : 311 - R + dx] == core).mean()
            if m > best[0]:
                best = (m, dx, dy)
    span = ticks[i + 1] - ticks[i - 1]
    flow[ticks[i]] = (best[1] / span, best[2] / span, best[0])
for axis, col in (("columns", 1), ("rows", 6)):
    bins = collections.defaultdict(lambda: np.zeros(4, int))
    for t, (vx, vy, _) in flow.items():
        if t not in rows:
            continue
        v = vx if axis == "columns" else vy
        key = "content moves left/up" if v < -0.05 else "content moves right/down" if v > 0.05 else "still (|v| <= 0.05 px/tick)"
        r = rows[t]
        bins[key] += np.array([1, int(r[col + 1]), int(r[col + 2]), int(r[col + 3])])
    for key, (n, m, z, p) in sorted(bins.items()):
        print(f"{film} {axis}, {key}: frames {n}, edges -1 {m} 0 {z} +1 {p} (-1:+1 {m / max(1, p):.2f})")
