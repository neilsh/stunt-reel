"""Split the over pixels by cause and score the clip variants on the paired frames (#1664).

Usage: split.py <stores dir>/<tag> <captures dir>

Over pixels are #1552's `classes.py` set (actor pixels where the capture shows the background).
Each is split by the fragment our render leaves on it: a walked face's (`c0h` 0 or 1), by the
`span` store's code (1 fill in its walk's span, 2 fill past it, 3 outline quad in span, 4 outline
past, 5 walk not run); else our fill of a face that is not walked (actor in `nol`), or an outline
quad only. Then, for each clip store `clip1..clip3` against `clip0`: over pixels fixed (the
capture's colour group now), and over the whole page, pixels fixed and broken (capture index
gained or lost). Prints a block per frame and a JSON line of totals.
"""
import json
import sys
from collections import Counter
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "1552_aircraft-face-corners"))
from classes import Film, classes  # noqa: E402
from stunt_reel.parity_artifacts import LAYER_FIRST_ACTOR  # noqa: E402

sys.path.insert(0, str(HERE.parent / "1499_edge-coverage"))
from coverage import group  # noqa: E402

FRAMES = {"bomb": [958, 1277, 1904, 2850, 3158], "location": [1233, 134], "land": [12]}
APART = {("location", 134)}
CODE = {1: "walked fill in span", 2: "walked fill past span", 3: "walked outline in span",
        4: "walked outline past span", 5: "walked, walk not run"}


def frame(fm, tick):
    t = Counter()
    cap = fm.capture(tick)
    ours, lay = fm.page("base", tick)
    fid, _ = fm.page("face", tick)
    c0h, _ = fm.page("c0h", tick)
    span, _ = fm.page("span", tick)
    _, nlay = fm.page("nol", tick)
    over = classes(ours, lay, fid, cap)["over"]
    nact = nlay >= LAYER_FIRST_ACTOR
    for y, x in zip(*np.nonzero(over)):
        if c0h[y, x] in (0, 1):
            k = CODE.get(int(span[y, x]), f"walked, code {int(span[y, x])}")
        else:
            k = "fill not walked" if nact[y, x] else "outline only (not walked)"
        t["over"] += 1
        t[f"over {k}"] += 1
    base, _ = fm.page("clip0", tick)
    gc = group(cap)
    for k in (1, 2, 3):
        v, _ = fm.page(f"clip{k}", tick)
        t[f"clip{k} over fixed"] += int((over & (group(v) == gc)).sum())
        t[f"clip{k} page fixed"] += int(((base != cap) & (v == cap)).sum())
        t[f"clip{k} page broken"] += int(((base == cap) & (v != cap)).sum())
        t[f"clip{k} page changed"] += int((base != v).sum())
    return t


def main(tagdir, capdir):
    tot = Counter()
    for film, ticks in FRAMES.items():
        fm = Film(tagdir, film, capdir)
        for tick in ticks:
            t = frame(fm, tick)
            apart = (film, tick) in APART
            print(f"== {film} {tick}{' (left out of totals)' if apart else ''}")
            for k, v in sorted(t.items()):
                print(f"  {k}: {v}")
            if not apart:
                tot.update(t)
                for k in (1, 2, 3):
                    tot[f"clip{k} frames gaining"] += t[f"clip{k} page fixed"] > t[f"clip{k} page broken"]
    print(json.dumps(dict(sorted(tot.items()))))


if __name__ == "__main__":
    main(*sys.argv[1:3])
