"""Fit a light error dL per tick from the vertex deltas of vfit: delta - 0.5 ~= -(n . dL) / 2^25."""
import re, sys
import numpy as np
B = sys.argv[3] if len(sys.argv) > 3 else "build/scratch/1434"
shape = sys.argv[1]
vf = {}
film = None
for l in open(f"{B}/vfit-all.txt"):
    m = re.match(r"== (\w+) (\d+)", l)
    if m: film = (m.group(1), int(m.group(2))); continue
    m = re.match(r"\s+(\d+) n=(\d) px=\s*(\d+) \| \[([^\]]*)\] \| \[([^\]]*)\] \| \[([^\]]*)\]", l)
    if m and film[0] == "bomb":
        vf[(film[1], int(m.group(1)))] = ([float(x) for x in m.group(4).split()], [float(x) for x in m.group(6).split()])
for t in map(int, sys.argv[2].split(",")):
    lines = open(f"{B}/dump-bomb-{t}.txt").read().splitlines()
    s = [i for i, l in enumerate(lines) if l.startswith(f"RELIT {shape} ")]
    if not s: print(t, "no relit"); continue
    i0 = s[-1]; i1 = next(i for i in range(i0, len(lines)) if lines[i].startswith("RELIT-END"))
    blk = lines[i0:i1]
    light = blk[0].split("ShadeLight")[1]
    gv = []
    for l in blk:
        if l.startswith("GV "):
            base = int(re.search(r"base=(\d+)", l).group(1))
            lv = eval(re.search(r"levels=(\[[^\]]*\])", l).group(1))
            ns = eval(re.search(r"normals=(\[\[.*\]\])", l).group(1))
            gv.append(([base + max(0, x) for x in lv], lv, ns))
    faces = {}
    gi = 0
    order = []
    for l in blk:
        m = re.match(r"FACE (\d+) n=(\d+) idx=\d+ vp=(\[[^\]]*\])", l)
        if m:
            vp = eval(m.group(3))
            if vp: order.append((int(m.group(1)), vp))
    # match by vp sequence regardless of order (ordinals are not in GV order once decals move)
    used = set()
    for o, vp in order:
        for j, (cv, lv, ns) in enumerate(gv):
            if j not in used and cv == vp:
                faces[o] = (lv, ns); used.add(j); break
    A = []; y = []; pre = []
    for (tt, o), (lo, d) in vf.items():
        if tt != t or o not in faces: continue
        lv, ns = faces[o]
        if len(ns) != len(d): continue
        for k in range(len(d)):
            if 1 <= lv[k] <= 30:
                A.append(-np.array(ns[k], float) / 2**25); y.append(d[k] - 0.5)
    A = np.array(A); y = np.array(y)
    dL, *_ = np.linalg.lstsq(A, y, rcond=None)
    r = y - A @ dL
    print(f"bomb {t} light {light} vertices {len(y)}: rms delta {np.sqrt(np.mean(y**2)):.2f} -> {np.sqrt(np.mean(r**2)):.2f} after dL {np.round(dL).astype(int).tolist()} (|dL|/32767 = {np.linalg.norm(dL)/32767:.3f})")
