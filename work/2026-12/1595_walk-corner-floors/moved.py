"""Our walked corners with the walk's floors (tag b) against without (tag a), per frame (#1595).

moved.py <scratch dir> <a> <b> <captures>: counts each corner's column and row change.
"""
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "1552_aircraft-face-corners"))
from classes import Film  # noqa: E402
from ours import corners  # noqa: E402

FRAMES = {"bomb": [958, 1277, 1585, 1904, 2850, 3158], "location": [134, 1233], "land": [12], "intro": [1002]}
root, a, b, cap = sys.argv[1:5]
tot = Counter()
for film, ticks in FRAMES.items():
    fa, fb = Film(Path(root) / a, film, cap), Film(Path(root) / b, film, cap)
    for t in ticks:
        ca, cb = corners(fa, t), corners(fb, t)
        c = Counter()
        for k, (pa, _) in ca.items():
            if k not in cb or len(cb[k][0]) != len(pa):
                c["unpaired faces"] += 1
                continue
            for (xa, ya), (xb, yb) in zip(pa, cb[k][0]):
                c[f"dx {xb - xa:+d}"] += 1
                c[f"dy {yb - ya:+d}"] += 1
                c["corners"] += 1
        print(film, t, dict(sorted(c.items())))
        tot.update(c)
print("all", dict(sorted(tot.items())))
