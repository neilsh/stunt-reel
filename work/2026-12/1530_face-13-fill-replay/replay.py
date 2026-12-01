"""Replay PLAYONE's fill of BOMB's hero face ordinal 13 and compare it with our render and the capture.

Args: <stores dir> <capture frames dir>. Stores as corners.py's. For each capture frame below,
gate 2 replays the fill from our corners (corners.py) and our 8.8 levels and counts the pixels of
our face where the replay's index differs from our render's (0 passes). Then, on the pixels the
replay of the traced corners and levels covers, it compares the capture with that replay and with
our render, counting only pixels where the capture shows the face's colour group (32..63).
"""
import sys
from pathlib import Path
import numpy as np
from stunt_reel.parity_artifacts import read_page
from stunt_reel.matched_frames import Reference
import corners as C
import walk

capdir = Path(sys.argv[2])
# film_tick of the capture frame: (our levels, traced frame, traced corners, traced levels),
# levels in stream order (slots 18 to 21), from #1518's journal and raw/trace-*.txt.
OURS_1585 = [32 * 256 + 9, 54 * 256 + 27, 53 * 256 + 219, 32 * 256]
OURS_2850 = [32 * 256 + 10, 54 * 256 + 27, 53 * 256 + 219, 32 * 256]
TR_1588 = [32 * 256 + 9, 54 * 256 + 26, 53 * 256 + 218, 32 * 256]
TR_2852 = [32 * 256 + 10, 54 * 256 + 27, 53 * 256 + 218, 32 * 256]
CASES = {
    1585: (OURS_1585, 1588, [(150, 69), (151, 62), (159, 61), (160, 68)], TR_1588),
    1904: (OURS_1585, 1911, [(154, 69), (156, 61), (163, 61), (165, 69)], TR_1588),
    2850: (OURS_2850, 2852, [(154, 66), (156, 58), (164, 58), (166, 66)], TR_2852),
}


def grid(vals, x0, x1, y0, y1):
    rows = []
    for y in range(y0, y1 + 1):
        rows.append(f"    {y:3d} " + "".join(f"{vals[(x, y)]:3d}" if (x, y) in vals else "  ." for x in range(x0, x1 + 1)))
    return "\n".join(rows)


ref = Reference(capdir, C.base)
by = {f.film_tick: f for f in ref.capture.frames}
for tick, (ours_lv, ttick, tcorn, tlv) in CASES.items():
    f = by[tick]; rt = f.render_tick
    cap = C.P(ref.matched_frame(f, rt).capture_indices())
    ours = C.P(read_page(C.base, rt).indices)
    m = C.face_mask(rt)
    _, oc = C.corners(rt)
    opoly = list(zip(oc, ours_lv))
    pix = list(zip(*np.nonzero(m)))
    miss = sum(1 for y, x in pix if walk.walk_value(opoly, (x, y)) >> 8 != ours[y, x])
    print(f"== capture {tick} (render tick {rt}), traced frame {ttick}")
    print(f"  ours corners {oc}  traced {tcorn}")
    print(f"  gate 2: replay of our corners and levels vs our render on our face's {len(pix)} px: {miss} differ")
    rep = {p: v >> 8 for p, v in walk.fill(list(zip(tcorn, tlv))).items()}
    oursrep = {p: v >> 8 for p, v in walk.fill(opoly).items()}
    inside = [(x, y) for (x, y) in rep if 32 <= cap[y, x] < 64]
    both = [(x, y) for (x, y) in inside if m[y, x]]
    b_rep = np.array([int(cap[y, x]) - rep[(x, y)] for x, y in both])
    b_our = np.array([int(cap[y, x]) - int(ours[y, x]) for x, y in both])
    d_rep = np.array([int(cap[y, x]) - rep[(x, y)] for x, y in inside])
    print(f"  traced replay covers {len(rep)} px, {len(inside)} of them in the capture's group 32..63")
    print(f"    capture - traced replay: equal {int((d_rep == 0).sum())}, mean {d_rep.mean():+.2f}, |d|>1 {int((abs(d_rep) > 1).sum())}")
    print(f"  on the {len(both)} of those our render also draws as face 13:")
    print(f"    capture - traced replay: equal {int((b_rep == 0).sum())}, mean {b_rep.mean():+.2f}, |d|>1 {int((abs(b_rep) > 1).sum())}")
    print(f"    capture - our render:    equal {int((b_our == 0).sum())}, mean {b_our.mean():+.2f}, |d|>1 {int((abs(b_our) > 1).sum())}")
    print(f"    coverage: traced replay {len(rep)} px, ours replayed {len(oursrep)} px, our render's face {len(pix)} px, both replays {len(set(rep) & set(oursrep))}")
    xs = [x for x, _ in rep] + [x for x, _ in oursrep]; ys = [y for _, y in rep] + [y for _, y in oursrep]
    x0, x1, y0, y1 = min(xs) - 1, max(xs) + 1, min(ys) - 1, max(ys) + 1
    capv = {(x, y): int(cap[y, x]) for x in range(x0, x1 + 1) for y in range(y0, y1 + 1) if 32 <= cap[y, x] < 64}
    ourv = {(x, y): int(ours[y, x]) for y, x in pix}
    print("   capture (group 32..63 only):\n" + grid(capv, x0, x1, y0, y1))
    print("   traced replay:\n" + grid(rep, x0, x1, y0, y1))
    print("   our render (face 13):\n" + grid(ourv, x0, x1, y0, y1))
