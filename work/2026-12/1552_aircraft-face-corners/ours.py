"""Our walked polygons' screen corners per face ordinal, from render.sh's corner stores (#1552).

`corners(film, tick)` returns {(layer, ordinal): [(x, y), ...]} in stream order for every polygon
the walk draws with at least one visible pixel, read as each corner render's modal value over the
face's pixels. A polygon the walk does not draw shows 254 in every corner render (switch).
"""
from collections import Counter

import numpy as np

from classes import Film
from stunt_reel.parity_artifacts import LAYER_FIRST_ACTOR

MAX_CORNERS = 8


def corners(fm: Film, tick):
    base, lay = fm.page("base", tick)
    fid, _ = fm.page("face", tick)
    act = lay >= LAYER_FIRST_ACTOR
    planes = {(k, a): fm.page(f"c{k}{a}", tick)[0] for k in range(MAX_CORNERS) for a in "xyh"}
    out = {}
    key = np.where(act, lay * 256 + fid, -1)
    for kk in np.unique(key[act]):
        m = key == kk
        h0 = Counter(planes[(0, "h")][m].tolist()).most_common(1)[0][0]
        if h0 not in (0, 1):
            continue  # not walked (flat, outline) or unreadable
        pts = []
        for k in range(MAX_CORNERS):
            h = Counter(planes[(k, "h")][m].tolist()).most_common(1)[0][0]
            if h == 255:
                break
            x = Counter(planes[(k, "x")][m].tolist()).most_common(1)[0][0]
            y = Counter(planes[(k, "y")][m].tolist()).most_common(1)[0][0]
            x = (h << 8 | x)
            pts.append((x - 0x10000 if x & 0x8000 else x, y))
        out[(int(kk) // 256, int(kk) % 256)] = (pts, int(m.sum()))
    return out
