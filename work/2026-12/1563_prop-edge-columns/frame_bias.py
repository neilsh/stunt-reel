"""Per scored frame: how many of our index edges the capture holds a column (row) either way.

Usage: frame_bias.py <film> [layer] [render dir]

For each scored frame, every horizontally (vertically) adjacent pair of differing indices in
our render is labelled as edge_offsets.py labels it; the line gives, per axis, the edges whose
capture edge lies at -1 and +1, and their difference over all edges ("net", negative when the
capture's edges lie left or up of ours). With [layer] (prop, terrain, actor, ...), only edges
with that layer on at least one side count.
"""

import sys

import numpy as np

from stunt_reel import dataroot, parity_layout, references
from stunt_reel.bench.planes import RenderTree, load_capture, paired_render_ticks
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.parity_artifacts import LAYER_FIRST_ACTOR, LAYER_NONE, LAYER_OCEAN, LAYER_PROP, LAYER_TERRAIN

film = sys.argv[1]
want = sys.argv[2] if len(sys.argv) > 2 and sys.argv[2] != "all" else None
H = 185
CODES = {"sky": [LAYER_NONE], "ocean": [LAYER_OCEAN], "terrain": [LAYER_TERRAIN], "prop": [LAYER_PROP]}


def labels(ci, oi, keep):
    a, b = oi[:, 1:-2], oi[:, 2:-1]
    e = (a != b) & keep[:, 1:-2] | (a != b) & keep[:, 2:-1]
    hit = {}
    for d in (-1, 0, 1):
        hit[d] = (ci[:, 1 + d : ci.shape[1] - 2 + d] == a) & (ci[:, 2 + d : ci.shape[1] - 1 + d] == b)
    n = hit[-1].astype(int) + hit[0] + hit[1]
    one = n == 1
    return int(e.sum()), int((e & one & hit[-1]).sum()), int((e & one & hit[0]).sum()), int((e & one & hit[1]).sum())


tree = RenderTree(REPO_ROOT / (sys.argv[3] if len(sys.argv) > 3 else parity_layout.render_dir(film)))
have = set(tree.ticks())
print(f"# {film} {want or 'all layers'}: tick, columns n -1 0 +1 net, rows n -1 0 +1 net")
with references.open_reference(dataroot.data_root_flag(None), film) as ref:
    cap = load_capture(ref)
    pair = paired_render_ticks(ref)
    for ft in sorted(cap):
        rt = pair.get(ft, ft)
        if rt not in have:
            continue
        pl = tree.load(rt)
        ci = cap[ft].idx[:H].astype(int)
        oi = pl.idx[:H].astype(int)
        ly = pl.layer[:H].astype(int)
        if want is None:
            keep = np.ones_like(oi, bool)
        elif want == "actor":
            keep = ly >= LAYER_FIRST_ACTOR
        else:
            keep = np.isin(ly, CODES[want])
        c = labels(ci, oi, keep)
        r = labels(ci.T, oi.T, keep.T)
        print(ft, *c, f"{(c[1] - c[3]) / max(1, c[0]):+.4f}", *r, f"{(r[1] - r[3]) / max(1, r[0]):+.4f}")
