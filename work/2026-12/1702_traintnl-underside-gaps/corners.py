"""Our walked corners per actor face (layer >= 16), from the face-id and DBG_CORNER stores."""
import struct, sys
from collections import Counter
from compression import zstd
D = "build/scratch/frame/traintnl"
def page(d):
    f = zstd.decompress(open(f"{d}/frames.zst", "rb").read())
    l = zstd.decompress(open(f"{d}/layers.zst", "rb").read())
    return f, [struct.unpack_from("<H", l, 2 * i)[0] for i in range(320 * 200)]
fid, lay = page(sys.argv[1])
planes = {}
import os
for n in os.listdir(D):
    if n.startswith("store_"):
        planes[n.split("_")[2]] = page(f"{D}/{n}")[0]
want = [int(a) for a in sys.argv[2:]]
for face in want:
    px = [i for i in range(320 * 200) if lay[i] >= 16 and fid[i] == face + 1]
    if not px:
        print(face, "no pixels"); continue
    pts = []
    for k in range(8):
        h = Counter(planes[f"{k}h"][i] for i in px).most_common(1)[0][0]
        if h in (255, 254):
            if k == 0: pts.append(f"not walked ({h})")
            break
        x = h << 8 | Counter(planes[f"{k}x"][i] for i in px).most_common(1)[0][0]
        y = Counter(planes[f"{k}y"][i] for i in px).most_common(1)[0][0]
        pts.append((x, y))
    ys = [i // 320 for i in px]; xs = [i % 320 for i in px]
    print(face, len(px), "bbox", (min(xs), min(ys), max(xs), max(ys)), pts)
