"""Attribute the over and under aircraft pixels to PLAYONE's traced flat and Gouraud paint (#1628).

Usage: attribute.py <stores dir>/<tag> <captures dir> <film> <tick> <trace.jsonl>[,<trace.jsonl>...] [--frames]

1. Paints each traced frame's actor primitives in draw order (`tracefile.paint`: Gouraud through
   #1530's `walk.py`, flat from its span table) and scores it against the capture over the
   pixels it paints, clipped to the page; the best is the drawing frame, as #1552's `compare.py`
   pairs, now over flat pixels too. The Gouraud-only share is printed beside it.
2. Over each of our over pixels (#1552's `classes.py`): what PLAYONE's paint puts there (flat,
   Gouraud, nothing), and which of ours draws it: a walked face (`c0h` 0 or 1), our fill of
   another face (actor in the outline-free `nol` render), or only an outline quad.
3. Over each under pixel: what PLAYONE paints there and whether its index is the capture's.
4. Matches each of our non-walked faces to the traced flat table of most overlap (at least half
   of the smaller), and over its matched rows counts our face's pixels past PLAYONE's span at
   each end and PLAYONE's span pixels our face leaves, with and without our outlines.
Prints one JSON line of totals after a human-readable block.
"""
import importlib.util
import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "1552_aircraft-face-corners"))
_spec = importlib.util.spec_from_file_location("walk1530", HERE.parent / "1530_face-13-fill-replay" / "walk.py")
walk = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(walk)
from classes import Film, classes  # noqa: E402
from stunt_reel.parity_artifacts import LAYER_FIRST_ACTOR  # noqa: E402

sys.path.insert(0, str(HERE))
from tracefile import frames, paint  # noqa: E402

KIND = {"flat": "flat", "gouraud": "gouraud"}


def score(rep, cap):
    h, w = cap.shape
    on = [(x, y) for (x, y) in rep if 0 <= x < w and 0 <= y < h]
    return sum(rep[(x, y)][0] == cap[y, x] for x, y in on), len(on)


def main(tagdir, capdir, film, tick, paths, show_frames=False):
    tick = int(tick)
    fm = Film(tagdir, film, capdir)
    cap = fm.capture(tick)
    ours, lay = fm.page("base", tick)
    fid, _ = fm.page("face", tick)
    c0h, _ = fm.page("c0h", tick)
    _, nlay = fm.page("nol", tick)
    frs = [fr for p in paths.split(",") for fr in frames(p)[:-1]]
    scored = []
    for fr in frs:
        a, n = score(paint(fr["prims"], walk), cap)
        g, gn = score(paint([p for p in fr["prims"] if p["kind"] == "gouraud"], walk), cap)
        scored.append((a / max(n, 1), a, n, g, gn, fr))
        if show_frames:
            k = Counter(p["kind"] for p in fr["prims"])
            print(f"  frame {fr['tick']}: {a}/{n} painted pixels agree ({g}/{gn} Gouraud only), {dict(k)}")
    best = max(scored, key=lambda s: s[0])
    fr, prims = best[5], best[5]["prims"]
    rep = paint(prims, walk)
    links = sum(1 for p in prims if p["kind"] == "flat" and p["link"])
    norows = sum(1 for p in prims if p["kind"] == "flat" and not p["rows"])
    print(f"{film} {tick}: drawing frame {fr['tick']} ({best[1]}/{best[2]} agree, {best[1] / max(best[2], 1):.1%}; "
          f"Gouraud only {best[3]}/{best[4]}), {Counter(p['kind'] for p in prims)}, "
          f"{links} linked tables, {norows} tables without rows")
    t = Counter()
    cl = classes(ours, lay, fid, cap)
    act = lay >= LAYER_FIRST_ACTOR
    nact = nlay >= LAYER_FIRST_ACTOR

    def ours_kind(y, x):
        if c0h[y, x] in (0, 1):
            return "walked"
        return "fill" if nact[y, x] else "outline only"

    for name in ("over", "under"):
        ys, xs = np.nonzero(cl[name])
        for y, x in zip(ys, xs):
            got = rep.get((x, y))
            pk = "nothing" if got is None else prims[got[1]]["kind"]
            t[f"{name} n"] += 1
            t[f"{name} PLAYONE {pk}"] += 1
            if name == "over":
                t[f"over ours {ours_kind(y, x)}"] += 1
                t[f"over ours {ours_kind(y, x)} PLAYONE {pk}"] += 1
            elif got is not None:
                t[f"under PLAYONE {pk} gives capture"] += bool(got[0] == cap[y, x])
    # Our non-walked faces against the traced flat tables.
    faces = defaultdict(set)
    key = np.where(act, lay * 256 + fid, -1)
    for y, x in zip(*np.nonzero(act & ~np.isin(c0h, (0, 1)))):
        faces[int(key[y, x])].add((x, y))
    tables = [(i, {(x, y) for y, (lo, hi) in p["rows"].items() for x in range(lo, hi + 1)})
              for i, p in enumerate(prims) if p["kind"] == "flat" and p["rows"]]
    used = set()
    for k, px in sorted(faces.items(), key=lambda kv: -len(kv[1])):
        best_i, best_o = None, 0
        for i, tp in tables:
            if i in used:
                continue
            o = len(px & tp)
            if o > best_o:
                best_i, best_o = i, o
        t["our flat faces"] += 1
        if best_i is None or best_o * 2 < min(len(px), len(dict(tables)[best_i])):
            t["our flat faces unmatched"] += 1
            t["our flat face pixels unmatched"] += len(px)
            continue
        used.add(best_i)
        t["our flat faces matched"] += 1
        rows = prims[best_i]["rows"]
        nol_px = {(x, y) for (x, y) in px if nact[y, x]}
        for label, mine in (("with outlines", px), ("fill only", nol_px)):
            for (x, y) in mine:
                if y not in rows:
                    t[f"flat {label}: ours on a row PLAYONE lacks"] += 1
                    continue
                lo, hi = rows[y]
                if x < lo:
                    t[f"flat {label}: ours past left end"] += 1
                elif x > hi:
                    t[f"flat {label}: ours past right end"] += 1
            for y, (lo, hi) in rows.items():
                for x in range(lo, hi + 1):
                    if (x, y) not in mine and 0 <= y < cap.shape[0] and 0 <= x < cap.shape[1] and rep.get((x, y), (None, -1))[1] == best_i:
                        t[f"flat {label}: PLAYONE's shown pixels ours lacks"] += 1
    t["traced flat tables"] = len(tables)
    t["traced flat tables unmatched"] = len(tables) - len(used)
    for k in sorted(t):
        print(f"  {k}: {t[k]}")
    print(json.dumps({"film": film, "tick": tick, "frame": fr["tick"], "agree": int(best[1]), "painted": int(best[2]),
                      "gouraud_agree": int(best[3]), "gouraud_painted": int(best[4]), **t}))


if __name__ == "__main__":
    main(*sys.argv[1:6], show_frames="--frames" in sys.argv)
