"""Refit the graded faces' vertex levels through PLAYONE's walk (walk.py), not the fan's weights.

Args: <fit dir> <captures dir> <outliers.txt>. <fit dir>/<film> holds base, face and c<k><x|y|h>
stores (corners.py's, with h the column's high byte; a corner the polygon lacks reads row 255).
For each face outliers.txt (#1498's) lists, on the pixels vfit.py fits (inside the face, the
capture in our colour group), finds the face's screen corners, then fits 8.8 corner levels to our
render and to the capture by coordinate descent (steps of 1, 1/4 and 1/16 level, within the face's
32-entry ramp, as PLAYONE clamps), minimising the squared index difference of the walk's output.
Prints each face's levels, delta and RMS, then each corner's class (classes.py picks out the
outlier vertices): "level" when the walk
fit puts it more than one level from ours, the capture fit's RMS is at most 0.5 index and at least
3 fitted pixels lie within 2 pixels of the corner; otherwise "poor fit" (RMS above 0.5),
"unsupported" (fewer than 3 pixels near) or "agrees" (within one level).
"""
import re
import sys
from collections import Counter
from pathlib import Path
import numpy as np
from stunt_reel.parity_artifacts import RenderStore, read_page, LAYER_FIRST_ACTOR
from stunt_reel.matched_frames import Reference
import walk

FIT = Path(sys.argv[1]); CAPS = Path(sys.argv[2])
CAPDIR = {"bomb": "vault-bomb", "location": "vault-location", "land": "vault-land", "intro": "vault-intro"}
listed = []
for line in open(sys.argv[3]):
    m = re.match(r"\s+(\w+) (\d+) ordinal (\d+) .*beyond \[(.*)\]", line)
    if m:
        listed.append((m.group(1), int(m.group(2)), int(m.group(3)), [float(v) for v in m.group(4).split(",")]))


def group(v):
    return np.where(v < 32, v // 16, 2 + (v - 32) // 32)


def ramp(v):
    return (v // 16) * 16 if v < 32 else 32 + ((v - 32) // 32) * 32, 16 if v < 32 else 32


def predict(poly_xy, levels, pix):
    poly = list(zip(poly_xy, (int(round(l * 256)) for l in levels)))
    return np.array([walk.walk_value(poly, p) >> 8 for p in pix])


def fit(poly_xy, pix, obs, lo, hi, start, restarts=40):
    """The best of a descent from `start` and from `restarts` seeded random starts."""
    rng = np.random.default_rng(1530)
    best = descend(poly_xy, pix, obs, lo, hi, start)
    for _ in range(restarts):
        if best[1] == 0:
            break
        trial = descend(poly_xy, pix, obs, lo, hi, list(rng.uniform(lo, hi, len(start))))
        best = min(best, trial, key=lambda r: r[1])
    return best


def descend(poly_xy, pix, obs, lo, hi, start):
    lv = list(start)
    err = lambda l: float(((predict(poly_xy, l, pix) - obs) ** 2).sum())
    best = err(lv)
    for step in (1.0, 0.25, 1 / 16):
        moved = True
        while moved:
            moved = False
            for k in range(len(lv)):
                for d in (step, -step):
                    t = lv.copy(); t[k] = min(max(t[k] + d, lo), hi)
                    e = err(t)
                    if e < best - 1e-9:
                        lv, best, moved = t, e, True
    return lv, float(np.sqrt(best / len(obs)))


stores = {}
for film, tick, ordinal, beyond in listed:
    if film not in stores:
        d = FIT / film
        s = {n.name: RenderStore(n) for n in d.iterdir()}
        stores[film] = (s, Reference(CAPS / CAPDIR[film] / "frames", s["base"]))
    s, ref = stores[film]
    g = s["base"].record.geometry; W, R = g.width, g.plane_rows()
    P = lambda a: np.frombuffer(bytes(a), np.uint8)[: W * R].astype(int).reshape(R, W)
    f = {fr.film_tick: fr for fr in ref.capture.frames}[tick]; rt = f.render_tick
    pb = read_page(s["base"], rt)
    cap = P(ref.matched_frame(f, rt).capture_indices()); ours = P(pb.indices); lay = P(pb.layers)
    fid = P(read_page(s["face"], rt).indices)
    act = lay >= LAYER_FIRST_ACTOR
    key = np.where(act, lay * 256 + fid, -1)
    inner = act.copy()
    for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
        inner &= np.roll(np.roll(key, dy, 0), dx, 1) == key
    keys = [k for k in np.unique(key[act]) if k % 256 == ordinal + 1]
    kk = max(keys, key=lambda k: int(((key == k) & inner).sum()))  # vfit's face: the largest
    face = key == kk
    m = inner & face & (group(cap) == group(ours))
    corners = []
    for k in range(6):
        c = {a: Counter(P(read_page(s[f"c{k}{a}"], rt).indices)[face].tolist()).most_common(1)[0][0] for a in "xyh"}
        if c["y"] == 255:
            break
        corners.append((c["h"] * 256 + c["x"], c["y"]))
    if not corners or any(x >= W or y >= R for x, y in corners):
        print(f"{film} {tick} ordinal {ordinal}: not walked (the switch reads {corners[:1]}), so not refitted")
        continue
    ys, xs = np.nonzero(m)
    pix = list(zip(xs.tolist(), ys.tolist()))
    base, size = ramp(int(np.median(ours[m])))
    lo, hi = base, base + size - 1 / 256
    near = [sum(1 for x, y in pix if max(abs(x - cx), abs(y - cy)) <= 2) for cx, cy in corners]
    start = []
    for cx, cy in corners:
        i = min(range(len(pix)), key=lambda j: (pix[j][0] - cx) ** 2 + (pix[j][1] - cy) ** 2)
        start.append(min(max(ours[pix[i][1], pix[i][0]] + 0.5, lo), hi))
    lo_o, r_o = fit(corners, pix, ours[m], lo, hi, start)
    lo_c, r_c = fit(corners, pix, cap[m], lo, hi, lo_o)
    delta = [c - o for c, o in zip(lo_c, lo_o)]
    fmt = lambda v: "[" + " ".join(f"{x:6.2f}" for x in v) + "]"
    print(f"{film} {tick} ordinal {ordinal}: {len(pix)} px, corners {corners}, ramp {base}..{base + size - 1}")
    print(f"   walk fit ours {fmt(lo_o)} rms {r_o:.2f} | capture {fmt(lo_c)} rms {r_c:.2f} | delta {fmt(delta)} | px within 2 {near}")
    print(f"   fan fit (vfit) beyond 1.5: {beyond}")
    for k, d in enumerate(delta):
        cls = ("agrees" if abs(d) <= 1 else "unsupported" if near[k] < 3 else "poor fit" if r_c > 0.5 else "level")
        clamp = " at the ramp's base" if lo_c[k] <= lo + 1e-9 else (" at the ramp's top" if lo_c[k] >= hi - 1e-9 else "")
        print(f"   corner {k}: delta {d:+.2f} -> {cls}{clamp}")
