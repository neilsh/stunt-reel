"""Crown regions at one LOCATION tick: the capture's eight largest against two render stores.

Usage: ``mise exec -- uv run python work/2026-11/1166_sphere-disc/crowns.py TICK STORE_A STORE_B``
from the repository root, the stores being ``mise run frame -- --var``'s ``store_<n>_<value>``.
Prints one row per region: the capture's box ``(x0, y0, x1, y1)``, size and index, then each
store's same-index region under the capture region's centre, or the index it drew there instead.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path("python/scripts").resolve()))
import numpy as np  # noqa: E402
from parity_probe import Reference, RenderStore, locate  # noqa: E402

from stunt_reel import dataroot, references  # noqa: E402

TICK = int(sys.argv[1])
stores = [Path(sys.argv[2]), Path(sys.argv[3])]


def comp(a, y, x):
    """Four-connected region of a's value at (y, x): its box (x0, y0, x1, y1), area and value."""
    v = a[y, x]
    h, w = a.shape
    seen = np.zeros(a.shape, bool)
    st = [(y, x)]
    seen[y, x] = True
    xs, ys = [], []
    while st:
        cy, cx = st.pop()
        xs.append(cx)
        ys.append(cy)
        for ny, nx in ((cy + 1, cx), (cy - 1, cx), (cy, cx + 1), (cy, cx - 1)):
            if 0 <= ny < h and 0 <= nx < w and not seen[ny, nx] and a[ny, nx] == v:
                seen[ny, nx] = True
                st.append((ny, nx))
    return (min(xs), min(ys), max(xs), max(ys)), len(xs), int(v)


root = dataroot.data_root()
pages = []
cap = None
for s in stores:
    store = RenderStore(s)
    g = store.record.geometry
    with references.open_reference(root, "location") as ref:
        held = Reference(ref, store)
        found, _ = locate(held.capture, [TICK])
        m = held.match(found[TICK])
        rows = g.plane_rows()
        cap = np.frombuffer(m.capture_indices(), np.uint8).reshape(-1, g.width)[:rows]
        pages.append(np.frombuffer(bytes(m.page.indices), np.uint8).reshape(-1, g.width)[:rows])

# Capture regions over 150 px from row 40 down, largest first, not touching the sides or bottom.
h, w = cap.shape
done = np.zeros(cap.shape, bool)
cands = []
for y in range(40, h - 1, 3):
    for x in range(1, w - 1, 3):
        if done[y, x]:
            continue
        box, area, v = comp(cap, y, x)
        x0, y0, x1, y1 = box
        done[y0 : y1 + 1, x0 : x1 + 1] |= cap[y0 : y1 + 1, x0 : x1 + 1] == v
        if x0 > 0 and x1 < w - 1 and y1 < h - 1 and area > 150:
            cands.append((area, box, v, ((x0 + x1) // 2, (y0 + y1) // 2)))
cands.sort(reverse=True)
print("capture box (x0,y0,x1,y1) w x h idx | store A w x h | store B w x h")
for _area, box, v, (cx, cy) in cands[:8]:
    out = [f"{box} {box[2] - box[0] + 1}x{box[3] - box[1] + 1} i{v}"]
    for p in pages:
        if p[cy, cx] != v:
            out.append(f"centre index {p[cy, cx]}")
            continue
        b, _, _ = comp(p, cy, cx)
        out.append(f"{b} {b[2] - b[0] + 1}x{b[3] - b[1] + 1}")
    print(" | ".join(out))
