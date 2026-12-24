"""Attribute the other-group actor pixels at an aircraft's outline (#1499).

Usage: coverage.py <command> <stores dir> <film> <capture frames dir> <ticks>

Stores are named `<panel>-<tag>-<film>` (`render.sh`); the default render is `base-<film>`,
its face-ordinal render `face-<film>`.

- `edges`: the spike's split of the other-group actor pixels into crease, crease with another
  actor, silhouette ("over") and unexplained, with the converse silhouette set ("under"),
  and each crease pixel's direction to the face the capture shows, every qualifying
  neighbour counted.
- `sides`: each over and under pixel's side, slope, screen quadrant, face kind (`base-kind-`:
  walked Gouraud 200, walked flat 150, anything else, outlines included, 100) and whether it is
  covered by an outline only (`base-nol-`, the default render without outline quads).
- `cross`: how many walked-polygon fragments the span-membership render (`base-xc-`) puts
  outside their span, over the over pixels and over all walked pixels.
- `score <tag>...`: for each variant store `base-<tag>-`, over and under pixels fixed,
  control pixels broken, and the other-group actor count.
"""
import sys
from collections import Counter
from pathlib import Path

import numpy as np
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import LAYER_FIRST_ACTOR, RenderStore, read_page

N8 = [(dy, dx) for dy in (-1, 0, 1) for dx in (-1, 0, 1) if (dy, dx) != (0, 0)]
N4 = [(0, 1), (0, -1), (1, 0), (-1, 0)]
CENTRE = (160, 92)
KIND = {200: 'gouraud', 150: 'flat'}  # base-kind- store: walked Gouraud, walked flat, else 100


def group(v):
    """#1434's colour group of palette indices."""
    return np.where(v < 32, v // 16, 2 + (v - 32) // 32)


def shift(a, dy, dx, fill):
    """`a` moved so out[y, x] = a[y + dy, x + dx], `fill` off the page."""
    out = np.full_like(a, fill)
    h, w = a.shape
    ys = slice(max(0, -dy), min(h, h - dy)); xs = slice(max(0, -dx), min(w, w - dx))
    yt = slice(max(0, dy), min(h, h + dy)); xt = slice(max(0, dx), min(w, w + dx))
    out[ys, xs] = a[yt, xt]
    return out


class Frames:
    def __init__(self, stores, film, capdir):
        self.stores, self.film = Path(stores), film
        self.base = RenderStore(self.stores / f"base-{film}")
        self.ref = Reference(Path(capdir), self.base)
        g = self.base.record.geometry
        self.W, self.R = g.width, g.plane_rows()
        self.by = {f.film_tick: f for f in self.ref.capture.frames}

    def plane(self, a):
        return np.frombuffer(bytes(a), np.uint8)[: self.W * self.R].astype(int).reshape(self.R, self.W)

    def page(self, name, tick):
        """(indices, layers) of store `name` at film tick `tick`."""
        f = self.by[tick]
        p = read_page(RenderStore(self.stores / f"{name}-{self.film}"), f.render_tick)
        return self.plane(p.indices), self.plane(p.layers)

    def capture(self, tick):
        f = self.by[tick]
        return self.plane(self.ref.matched_frame(f, f.render_tick).capture_indices())


def sets(ours, lay, fid, cap):
    """The spike's classes: dict of boolean masks over, under, crease, crease_other, unexplained."""
    act = lay >= LAYER_FIRST_ACTOR
    gc, go = group(cap), group(ours)
    other = act & (gc != go)
    crease = np.zeros_like(act); crease_other = np.zeros_like(act); bg = np.zeros_like(act)
    for dy, dx in N8:
        na = shift(act, dy, dx, False); nl = shift(lay, dy, dx, -1); nf = shift(fid, dy, dx, -1)
        ng = shift(go, dy, dx, -1)
        hit = other & na & (ng == gc) & ~((nl == lay) & (nf == fid))
        crease |= hit & (nl == lay)
        crease_other |= hit & (nl != lay)
        bg |= other & ~na & (ng == gc) & (shift(lay, dy, dx, -1) >= 0)
    crease_other &= ~crease
    over = other & ~crease & ~crease_other & bg
    unexplained = other & ~crease & ~crease_other & ~over
    under = np.zeros_like(act)
    for dy, dx in N4:
        na = shift(act, dy, dx, False); ng = shift(go, dy, dx, -1)
        under |= ~act & na & (ng == gc) & (gc != go)
    return dict(over=over, under=under, crease=crease, crease_other=crease_other, unexplained=unexplained, act=act)


def edges(fr, ticks):
    tot = Counter()
    for t in ticks:
        ours, lay = fr.page("base", t); fid, _ = fr.page("face", t); cap = fr.capture(t)
        s = sets(ours, lay, fid, cap)
        c = Counter({k: int(v.sum()) for k, v in s.items() if k != "act"})
        c["other-group"] = int((s["act"] & (group(cap) != group(ours))).sum())
        go, gc = group(ours), group(cap)
        for y, x in zip(*np.nonzero(s["crease"])):
            dirs = []
            for dy, dx in N8:
                yy, xx = y + dy, x + dx
                if 0 <= yy < fr.R and 0 <= xx < fr.W and lay[yy, xx] == lay[y, x] and fid[yy, xx] != fid[y, x] and go[yy, xx] == gc[y, x]:
                    dirs.append((dy, dx))
            for dy, dx in dirs:
                c[f"dir {'up' if dy < 0 else 'down' if dy > 0 else ''}{'left' if dx < 0 else 'right' if dx > 0 else ''}"] += 1 / len(dirs)
        print(t, {k: round(v, 1) for k, v in sorted(c.items())})
        tot.update(c)
    print("TOTAL", {k: round(v, 1) for k, v in sorted(tot.items())})


def boundary_slope(mask, y, x, rows=3):
    """'steep' or 'shallow': how far the mask's boundary column moves over +-rows rows near (y, x)."""
    h, w = mask.shape
    xs = []
    for yy in range(max(0, y - rows), min(h, y + rows + 1)):
        row = np.nonzero(mask[yy, max(0, x - 8): x + 9])[0]
        if row.size:
            xs.append((yy, row.min() if mask[y, max(0, x - 1)] == 0 else row.max()))
    if len(xs) < 2:
        return "short"
    (y0, x0), (y1, x1) = xs[0], xs[-1]
    return "steep" if abs(x1 - x0) <= abs(y1 - y0) else "shallow"


def sides(fr, ticks):
    tot = Counter()
    for t in ticks:
        ours, lay = fr.page("base", t); fid, _ = fr.page("face", t); cap = fr.capture(t)
        kind, _ = fr.page("base-kind", t); nol, nlay = fr.page("base-nol", t)
        s = sets(ours, lay, fid, cap)
        act = s["act"]; nact = nlay >= LAYER_FIRST_ACTOR
        c = Counter()
        for name in ("over", "under"):
            m = s[name]
            for y, x in zip(*np.nonzero(m)):
                # the actor's side of the pixel: for over, the off-actor neighbours; for under, the actor ones
                off = [d for d in N4 if 0 <= y + d[0] < fr.R and 0 <= x + d[1] < fr.W and act[y + d[0], x + d[1]] == (name == "under")]
                side = "".join(sorted({(0, 1): "R", (0, -1): "L", (1, 0): "B", (-1, 0): "T"}[d] for d in off)) or "-"
                if name == "under":  # name the face's side: the actor lies on the other side
                    side = side.translate(str.maketrans("RLBT", "LRTB"))
                c[f"{name} side {''.join(sorted(side))}"] += 1
                c[f"{name} quadrant {'L' if x < CENTRE[0] else 'R'}{'T' if y < CENTRE[1] else 'B'}"] += 1
                c[f"{name} slope {boundary_slope(act, y, x)}"] += 1
                if name == "over":
                    c[f"over kind {KIND.get(kind[y, x], 'outline/other')}"] += 1
                    c[f"over outline-only {not nact[y, x]}"] += 1
                else:
                    ks = {kind[y + d[0], x + d[1]] for d in N4 if 0 <= y + d[0] < fr.R and 0 <= x + d[1] < fr.W and act[y + d[0], x + d[1]]}
                    c[f"under kind {'gouraud' if 200 in ks else 'flat' if 150 in ks else 'outline/other'}"] += 1
        # control: our silhouette pixels (actor with an off-actor 4-neighbour) that agree with the capture
        edge = act & ~np.logical_and.reduce([shift(act, dy, dx, False) for dy, dx in N4])
        agree = edge & (group(cap) == group(ours))
        c["control silhouette agree"] = int(agree.sum())
        c["control kind gouraud"] = int((agree & (kind == 200)).sum()); c["control kind flat"] = int((agree & (kind == 150)).sum())
        c["control outline-only"] = int((agree & ~nact).sum())
        print(t, dict(sorted(c.items())))
        tot.update(c)
    print("TOTAL", dict(sorted(tot.items())))


def cross(fr, ticks):
    tot = Counter()
    for t in ticks:
        ours, lay = fr.page("base", t); fid, _ = fr.page("face", t); cap = fr.capture(t)
        xc, xlay = fr.page("base-xc", t)
        s = sets(ours, lay, fid, cap)
        act = s["act"]
        kind, _ = fr.page("base-kind", t)
        walked = act & (kind >= 150) & ((xc == 200) | (xc == 100))
        c = Counter(walked=int(walked.sum()), walked_outside=int((walked & (xc == 100)).sum()),
                    over_walked=int((s["over"] & walked).sum()), over_outside=int((s["over"] & walked & (xc == 100)).sum()),
                    control_walked=0, control_outside=0)
        edge = act & ~np.logical_and.reduce([shift(act, dy, dx, False) for dy, dx in N4])
        agree = edge & (group(cap) == group(ours))
        c["control_walked"] = int((agree & walked).sum()); c["control_outside"] = int((agree & walked & (xc == 100)).sum())
        print(t, dict(c))
        tot.update(c)
    print("TOTAL", dict(tot))


def score(fr, ticks, tags):
    for tag in tags:
        tot = Counter()
        per = []
        for t in ticks:
            ours, lay = fr.page("base", t); fid, _ = fr.page("face", t); cap = fr.capture(t)
            v, vlay = fr.page(f"base-{tag}", t)
            s = sets(ours, lay, fid, cap)
            act, vact = s["act"], vlay >= LAYER_FIRST_ACTOR
            gc, go, gv = group(cap), group(ours), group(v)
            ok_b, ok_v = gc == go, gc == gv
            near = np.zeros_like(act)
            edge = act & ~np.logical_and.reduce([shift(act, dy, dx, False) for dy, dx in N4])
            for dy, dx in N8 + [(0, 0)]:
                near |= shift(edge, dy, dx, False)
            c = Counter()
            for name in ("over", "under", "crease"):
                c[f"{name} fixed"] = int((s[name] & ok_v).sum()); c[f"{name} n"] = int(s[name].sum())
            c["control broken"] = int((near & ok_b & ~ok_v).sum())
            c["near fixed"] = int((near & ~ok_b & ok_v).sum())
            c["other-group"] = int((vact & (gc != gv)).sum())
            c["frame net"] = int((ok_v & ~ok_b).sum()) - int((ok_b & ~ok_v).sum())
            c["actor px"] = int(vact.sum())
            tot.update(c); per.append((t, c["near fixed"] - c["control broken"]))
        fixed = tot["over fixed"] + tot["under fixed"]
        print(f"{tag} {fr.film}: over {tot['over fixed']}/{tot['over n']} under {tot['under fixed']}/{tot['under n']} "
              f"crease {tot['crease fixed']}/{tot['crease n']} | silhouette fixed {fixed} control broken {tot['control broken']} "
              f"near net {tot['near fixed'] - tot['control broken']} | other-group {tot['other-group']} actor px {tot['actor px']} "
              f"frame net {tot['frame net']} | frames gaining {sum(n > 0 for _, n in per)}/{len(per)} {per}")


if __name__ == "__main__":
    cmd, stores, film, capdir, ticks = sys.argv[1:6]
    fr = Frames(stores, film, capdir)
    ticks = [int(t) for t in ticks.split(",")]
    {"edges": lambda: edges(fr, ticks), "sides": lambda: sides(fr, ticks), "cross": lambda: cross(fr, ticks),
     "score": lambda: score(fr, ticks, sys.argv[6:])}[cmd]()
