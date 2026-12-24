"""Where the capture puts each of our index edges: a column (or row) either way, or in place.

Usage: edge_offsets.py <film> <shapes|all> [frames per shape] [--axis col|row]

For every pair of horizontally adjacent pixels whose index differs in our render (A left of B;
for --axis row, A above B), the capture's edge lies at offset d in {-1, 0, +1} when the
capture holds A at x-1+d and B at x+d; a pair matching at more than one d is a tie, at none a
miss. Each edge is keyed by its side of the projection centre (column 160, row 92), by what
lies on each side in our shape and layer planes, and, for a shape's own silhouette, by
whether the shape's pixel is also on a top or bottom boundary (shallow) or not (steep).
With <shapes>, it reads each shape's 12 costliest scored frames from
build/scratch/dump-<film>.csv (DBG_SHAPE_DUMP_FILE) and keys edges by that shape; with
"all", every scored frame and edges are keyed by layer pair.
"""

import collections
import json
import os
import sys

import numpy as np
from compression import zstd

from stunt_reel import dataroot, parity_layout, references
from stunt_reel.bench.planes import RenderTree, load_capture, paired_render_ticks
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.parity_artifacts import LAYER_FIRST_ACTOR, LAYER_NONE, LAYER_OCEAN, LAYER_PROP, LAYER_TERRAIN

args = [a for a in sys.argv[1:] if not a.startswith("--")]
axis = "row" if "--axis" in sys.argv and sys.argv[sys.argv.index("--axis") + 1] == "row" else "col"
args = [a for a in args if a not in ("col", "row")]
film = args[0]
nframes = int(args[2]) if len(args) > 2 else 12
H = 185  # the view; the rows below are the clock

# RENDER_DIR names another render store (a variant's), its frames still the baseline dump's.
rdir = REPO_ROOT / os.environ.get("RENDER_DIR", parity_layout.render_dir(film))
rj = json.loads((rdir / "render.json").read_text())
ticks = [t["tick"] for t in rj["ticks"]]
raw = (rdir / "shapes.zst").read_bytes()
pos = {}
k = 0
for c, ic in zip(rj["planes"]["shapes.zst"]["chunks"], rj["chunks"]):
    for j in range(ic["ticks"]):
        pos[ticks[k]] = (c, j)
        k += 1
_cache = {}


def shape_plane(t):
    c, j = pos[t]
    if c["offset"] not in _cache:
        _cache.clear()
        _cache[c["offset"]] = np.frombuffer(zstd.decompress(raw[c["offset"] : c["offset"] + c["length"]]), dtype="<u2")
    return _cache[c["offset"]][j * 64000 : (j + 1) * 64000].reshape(200, 320).astype(int) - 1


def layer_name(v):
    if v == LAYER_NONE:
        return "sky"
    if v == LAYER_OCEAN:
        return "ocean"
    if v == LAYER_TERRAIN:
        return "terrain"
    if v == LAYER_PROP:
        return "prop"
    if v >= LAYER_FIRST_ACTOR:
        return "actor"
    return "other"


def edges(ci, oi, sp, ly):
    """Per edge: (y, x of the second pixel, d label), shape and layer either side."""
    if axis == "row":
        ci, oi, sp, ly = ci.T, oi.T, sp.T, ly.T
    a, b = oi[:, 1:-2], oi[:, 2:-1]  # pairs (x-1, x) for x in 2..W-2
    e = a != b
    out = {}
    for d in (-1, 0, 1):
        ca = ci[:, 1 + d : ci.shape[1] - 2 + d]
        cb = ci[:, 2 + d : ci.shape[1] - 1 + d]
        out[d] = (ca == a) & (cb == b)
    n = out[-1].astype(int) + out[0] + out[1]
    lab = np.where(n > 1, 9, np.where(n == 0, 8, np.where(out[-1], -1, np.where(out[0], 0, 1))))
    ys, xs = np.nonzero(e)
    xs = xs + 2
    res = (ys, xs, lab[ys, xs - 2], sp[ys, xs - 1], sp[ys, xs], ly[ys, xs - 1], ly[ys, xs])
    if axis == "row":
        res = (xs, ys) + res[2:]  # back to (row, column) of the second pixel
    return res


LABEL = {-1: "-1", 0: "0", 1: "+1", 8: "miss", 9: "tie"}
root = dataroot.data_root_flag(None)
stats = collections.defaultdict(collections.Counter)
tree = RenderTree(rdir)
with references.open_reference(root, film) as ref:
    cap = load_capture(ref)
    pair = paired_render_ticks(ref)
    if args[1] == "all":
        jobs = [(None, sorted(t for t in cap if pair.get(t, t) in pos))]
    else:
        loss = collections.defaultdict(dict)
        for line in open(REPO_ROOT / f"build/scratch/dump-{film}.csv"):
            t, sc, w, _, v = line.strip().split(",")
            if sc == "true":
                loss[int(w)][int(t)] = float(v)
        jobs = [(int(s), sorted(loss[int(s)], key=lambda t: -loss[int(s)][t])[:nframes]) for s in args[1].split(",")]
    for s, frames in jobs:
        for ft in frames:
            rt = pair.get(ft, ft)
            pl = tree.load(rt)
            sp = shape_plane(rt)[:H]
            ci = cap[ft].idx[:H].astype(int)
            oi = pl.idx[:H].astype(int)
            ly = pl.layer[:H].astype(int)
            ys, xs, lab, s0, s1, l0, l1 = edges(ci, oi, sp, ly)
            centre = 160 if axis == "col" else 92
            along = xs if axis == "col" else ys
            side = np.where(along < centre, "lo", "hi")
            if s is None:
                for lb, sd, b0, b1 in zip(lab, side, l0, l1):
                    stats[(layer_name(b0), layer_name(b1), sd)][LABEL[int(lb)]] += 1
            else:
                m0, m1 = s0 == s, s1 == s
                # the shape's pixel of a silhouette edge, and whether it is on a top/bottom (left/right) boundary too
                for i in np.nonzero(m0 | m1)[0]:
                    y, x = ys[i], xs[i]
                    if m0[i] and m1[i]:
                        kind = "inside"
                    else:
                        py, px = (y, x) if m1[i] else ((y, x - 1) if axis == "col" else (y - 1, x))
                        if axis == "col":
                            nb = [sp[py - 1, px] if py > 0 else s, sp[py + 1, px] if py + 1 < H else s]
                        else:
                            nb = [sp[py, px - 1] if px > 0 else s, sp[py, px + 1] if px + 1 < 320 else s]
                        flat = any(v != s for v in nb)
                        kind = ("start" if m1[i] else "end") + ("/shallow" if flat else "/steep")
                    stats[(s, kind, side[i])][LABEL[int(lab[i])]] += 1


lo_hi = ("left of centre", "right of centre") if axis == "col" else ("above centre", "below centre")
print(f"# {film} axis={axis}: capture's edge at -1 / 0 / +1 {'columns' if axis == 'col' else 'rows'} from ours; tie, miss")
for key in sorted(stats, key=lambda k: tuple(map(str, k))):
    c = stats[key]
    tot = sum(c.values())
    if tot < 50:
        continue
    sd = lo_hi[0] if key[-1] == "lo" else lo_hi[1]
    print(f"{key[0]} {key[1]} {sd}: n={tot} -1={c['-1']} 0={c['0']} +1={c['+1']} tie={c['tie']} miss={c['miss']}  (-1:+1 {c['-1'] / max(1, c['+1']):.2f})")
