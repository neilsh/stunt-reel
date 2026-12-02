"""Terrain loss removed on a balloon run by pasting the capture's indices into ours in one mask at a time.

Usage: balloon_oracle.py <render store with report.json> <lo> <hi> <capture frames dir> [<split tick>]
Masks: actor-fill (within 2 px of the actor layer after a 3x3 opening), ropes (within 2 px of the
actor pixels the opening removes, not near the fill), prop (within 2 px of layer 3, away from
actors), patch-edge and shade-edge (within 1 px of a terrain index edge in either page, big or
small by #1551's rule, away from actors and props), skyline (a row either side), rest.
"""
import sys
from collections import Counter
from pathlib import Path

import numpy as np

sys.path.insert(0, 'work/2026-12/1551_terrain-loss-split')
import terrain_split as ts
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import RenderStore, read_report

W, H, V = 320, 200, 185
d = Path(sys.argv[1]); lo, hi = int(sys.argv[2]), int(sys.argv[3])
split = int(sys.argv[5]) if len(sys.argv) > 5 else None
rep = read_report(d / 'report.json'); st = RenderStore(d); ref = Reference(Path(sys.argv[4]), st)


def sky(a):
    return (a >= 224) & (a <= 239)


def tloss(cap, cpal, o, opal, l, overlay):
    terr = ((l == 2) & ~sky(cap))[ts.ROWMAP]
    wins = ts.windows(ts.lum(cap, cpal)[ts.ROWMAP], ts.lum(o, opal)[ts.ROWMAP], overlay[ts.ROWMAP])
    return sum((1 - s) * terr[y:y + 11, x:x + 11].sum() / 121 for x, y, s in wins) / len(wins)


def erode(m):
    return ~ts.dilate(~m, 1)


def band(rowsets, r):
    m = np.zeros((H, W), bool)
    for x, ys in rowsets:
        for y in ys:
            m[max(0, y - r):min(V, y + r + 1), x] = True
    return m


KINDS = ['actor-fill', 'ropes', 'prop', 'patch-edge', 'shade-edge', 'skyline', 'rest']
COMBOS = {'actor+ropes': ('actor-fill', 'ropes'), 'patch+shade': ('patch-edge', 'shade-edge')}
tot = {k: Counter() for k in ('run', 'a', 'b')}
for mm in ref.from_report(rep):
    t = mm.film_tick
    if not lo <= t <= hi:
        continue
    cap = np.frombuffer(mm.capture_indices(), np.uint8)[:W * H].reshape(H, W)
    cpal = np.array(mm.capture_palette(), np.float32)
    if cpal.max() <= 63:
        cpal = cpal * 255 / 63
    f = st.frame(t)
    o = np.frombuffer(f.indices, np.uint8)[:W * H].reshape(H, W)
    l = np.frombuffer(f.layers, '<u2')[:W * H].reshape(H, W)
    opal = np.frombuffer(f.palette, np.uint8).reshape(256, 3).astype(np.float32)
    overlay = np.zeros((H, W), bool); overlay[185:] = True
    if not st.credits(t):
        overlay |= cap == 255
    act = l >= 16
    fill = ts.dilate(erode(act), 1) & act
    thin = act & ~fill
    near_fill = ts.dilate(fill); near_thin = ts.dilate(thin) & ~near_fill
    near_actor = near_fill | near_thin
    near_prop = ts.dilate(l == 3) & ~near_actor
    terr_o = l == 2
    terr_c = ~sky(cap) & (cap != 208)
    bo, so = ts.index_edges(o, terr_o); bc, sc = ts.index_edges(cap, terr_c)
    away = ~near_actor & ~near_prop
    patch = ts.dilate(bo | bc, 1) & away
    shade = ts.dilate(so | sc, 1) & away & ~patch
    sk = []
    for x in range(W):
        ys = []
        for a in (cap, o):
            w = np.where(~sky(a[:V, x]) & (a[:V, x] != 208))[0]
            if len(w):
                ys.append(int(w[0]))
        sk.append((x, ys))
    skyl = band(sk, 1) & away & ~patch & ~shade
    masks = {'actor-fill': near_fill, 'ropes': near_thin, 'prop': near_prop, 'patch-edge': patch,
             'shade-edge': shade, 'skyline': skyl}
    masks['rest'] = ~(near_actor | near_prop | patch | shade | skyl)
    for c, (a, b) in COMBOS.items():
        masks[c] = masks[a] | masks[b]
    base = tloss(cap, cpal, o, opal, l, overlay)
    keys = ['run'] + (['a' if t < split else 'b'] if split else [])
    row = {}
    for k, m in masks.items():
        o2 = o.copy(); o2[m] = cap[m]
        row[k] = base - tloss(cap, cpal, o2, opal, l, overlay)
    for key in keys:
        tot[key]['base'] += base
        tot[key]['n'] += 1
        for k, v in row.items():
            tot[key][k] += v
    print(t, f"base {base:.5f} " + ' '.join(f"{k} {v / base * 100 if base else 0:4.0f}%" for k, v in row.items()),
          'slots', sorted(Counter((l[act] - 16).tolist()).items()), flush=True)
for key, label in (('run', f'RUN {lo}-{hi}'), ('a', f'SUB {lo}-{split - 1 if split else ""}'), ('b', f'SUB {split}-{hi}')):
    b = tot[key]['base']
    if b:
        print(label, ' '.join(f"{k} {tot[key][k] / b * 100:.1f}%" for k in KINDS + list(COMBOS)),
              f"base sum {b:.4f} frames {tot[key]['n']}")
