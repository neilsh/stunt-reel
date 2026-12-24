"""Compare our walked faces' screen corners with PLAYONE's traced ones on one shading frame (#1552).

Usage: compare.py <stores dir>/<tag> <captures dir> <film> <tick> <trace.jsonl>[,<trace.jsonl>...] [--frames]

Several traces of one window pool their frames (on these ten the repeat runs caught the
same frames).

1. Replays every traced frame's Gouraud polygons in draw order through `walk.py` (#1530's port of
   PLAYONE's walk) and scores each against the capture over the pixels it draws: the frame with
   the largest share of agreeing pixels is the drawing frame.
2. Matches each of our walked faces (`ours.py`) to the drawing frame's polygon with the same
   corner count and the least summed corner distance in stream order (a match needs every
   corner within 4 pixels), and tallies each corner's column and row difference.
3. Over our mismatched actor pixels by class (`classes.py`), and the under pixels, counts those
   the full replay gives as the capture ("traced") and those a replay with our corners and
   PLAYONE's levels on the matched faces gives ("our corners"); the difference is what the
   corners explain.
Prints one JSON line of totals per frame after a human-readable block.
"""
import json
import sys
from collections import Counter
from pathlib import Path

import numpy as np

import importlib.util  # noqa: E402

_spec = importlib.util.spec_from_file_location("walk1530", Path(__file__).resolve().parent.parent / "1530_face-13-fill-replay" / "walk.py")
walk = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(walk)
from classes import Film, classes  # noqa: E402
from ours import corners as our_corners  # noqa: E402
from tracefile import frames  # noqa: E402

MATCH = 4


def replay(polys, swap=None):
    """{(x, y): (index, poly position)} painted in draw order; `swap` maps position -> corners."""
    out = {}
    for i, p in enumerate(polys):
        cs = (swap or {}).get(i, p["corners"])
        for px, v in walk.fill(list(zip(cs, p["levels"]))).items():
            out[px] = (v >> 8, i)
    return out


def score(rep, cap):
    h, w = cap.shape
    on = [(x, y) for (x, y) in rep if 0 <= x < w and 0 <= y < h]
    return sum(rep[(x, y)][0] == cap[y, x] for x, y in on), len(on)


def match(ours, polys):
    """{our key: trace position} by least summed corner distance, each polygon used once."""
    cands = []
    for key, (pts, _) in ours.items():
        for i, p in enumerate(polys):
            if p["count"] != len(pts):
                continue
            d = [max(abs(a - c), abs(b - e)) for (a, b), (c, e) in zip(pts, p["corners"])]
            if max(d) <= MATCH:
                cands.append((sum(d), key, i))
    out, used = {}, set()
    for _, key, i in sorted(cands):
        if key not in out and i not in used:
            out[key] = i
            used.add(i)
    return out


def main(tagdir, capdir, film, tick, path, show_frames=False):
    tick = int(tick)
    fm = Film(tagdir, film, capdir)
    cap = fm.capture(tick)
    ours_img, lay = fm.page("base", tick)
    fid, _ = fm.page("face", tick)
    # A trace's last frame may be cut short by its stop tick, so it is left out.
    fr_all = [fr for p in path.split(",") for fr in frames(p)[:-1]]
    scored = []
    for fr in fr_all:
        a, n = score(replay(fr["polys"]), cap)
        scored.append((a / max(n, 1), a, n, fr))
        if show_frames:
            print(f"  frame {fr['tick']}: {a}/{n} replayed pixels agree with capture {tick}")
    best = max(scored, key=lambda s: s[0])
    fr = best[3]
    polys = fr["polys"]
    print(f"{film} {tick}: drawing frame {fr['tick']} ({best[1]}/{best[2]} agree), {len(polys)} polygons, "
          f"render tick {fm.by[tick].render_tick}")
    ours = our_corners(fm, tick)
    m = match(ours, polys)
    t = Counter(faces=len(ours), matched=len(m))
    face_off = {}
    for key, i in m.items():
        pts = ours[key][0]
        tr = polys[i]["corners"]
        offs = [(a - c, b - e) for (a, b), (c, e) in zip(pts, tr)]
        face_off[key] = offs
        for dx, dy in offs:
            t["corners"] += 1
            t[f"dy {dy:+d}"] += 1
            t[f"dx {dx:+d}"] += 1
            t["corner exact"] += dx == 0 and dy == 0
        t["faces with a corner off"] += any(o != (0, 0) for o in offs)
        t["faces with a row off"] += any(dy for _, dy in offs)
    swap = {i: ours[key][0] for key, i in m.items()}
    rep_t, rep_o = replay(polys), replay(polys, swap)
    cl = classes(ours_img, lay, fid, cap)
    key_img = lay * 256 + fid
    for name in ("ramp phase", "shade choice", "over", "under", "crease"):
        ys, xs = np.nonzero(cl[name])
        for y, x in zip(ys, xs):
            want = cap[y, x]
            k = int(key_img[y, x])
            kk = (k // 256, k % 256)
            on_matched = kk in m if name != "under" else (rep_t.get((x, y), (None, -1))[1] in m.values())
            got_t = rep_t.get((x, y), (None,))[0]
            got_o = rep_o.get((x, y), (None,))[0]
            if name == "over":  # the capture shows the background: fixed when nothing traced covers it
                ft, fo = (x, y) not in rep_t, (x, y) not in rep_o
            else:
                ft, fo = got_t == want, got_o == want
            t[f"{name} n"] += 1
            t[f"{name} on matched"] += bool(on_matched)
            t[f"{name} traced"] += bool(ft)
            t[f"{name} our corners"] += bool(fo)
            t[f"{name} corners explain"] += bool(ft and not fo)
            if name != "under" and kk in face_off:
                t[f"{name} on face with corner off"] += any(o != (0, 0) for o in face_off[kk])
    for k in sorted(t):
        print(f"  {k}: {t[k]}")
    print(json.dumps({"film": film, "tick": tick, "frame": fr["tick"], "agree": int(best[1]), "drawn": int(best[2]), **t}))


if __name__ == "__main__":
    main(*sys.argv[1:6], show_frames="--frames" in sys.argv)
