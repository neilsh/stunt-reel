"""Per traced BOMB hero frame: mean (ours - PLAYONE) column and row offset over hull registers, and the share with
PLAYONE's pixel left of ours. Run from work/2026-12/1532_bomb-hero-projection with the dump dir."""
import math, sys
from pathlib import Path
import numpy as np
sys.path.insert(0, ".")
from ours import SHAPE_REGISTERS, object_point, offset, our_terms, read_dump, read_traces, vertex_for
from split import pair
ticks, shape = read_dump(Path(sys.argv[1]))
frames = read_traces()
ref = frames[1]
hull = [r for r in SHAPE_REGISTERS if vertex_for(object_point(ref, r), shape)[1] < 1e-3]
allc = []
for frame, i, _, _ in pair(frames, ticks):
    terms = our_terms(ticks[i], shape)
    o = frame["origin"]
    dc, dr, left, right = [], [], 0, 0
    for r in hull:
        reg = frame["regs"][r]["v"]
        ex = [256 * (reg[a] + o[a]) / (reg[2] + o[2]) for a in (0, 1)]
        ou = offset(terms, vertex_for(object_point(frame, r), shape)[0])
        dc.append(ou[0] - ex[0]); dr.append(ou[1] - ex[1])
        pc, oc = math.trunc(ex[0]), math.trunc(ou[0])
        left += pc < oc; right += pc > oc
    allc += dc
    print(f"{frame['tick']}: cols {np.mean(dc):+.3f} rows {np.mean(dr):+.3f}; PLAYONE's column left {left} right {right} of {len(hull)}")
print(f"all: cols {np.mean(allc):+.3f}")
