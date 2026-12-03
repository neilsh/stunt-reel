"""Print the issue's 19 pixels (capture, then each render store's index) and count the store pixels that differ from the capture in the crop."""
import sys
from compression import zstd

ROW93 = [(x, 93) for x in (168, 169, 170, 171, 172, 173, 175, 176, 177, 178, 180)]
COL160 = [(160, y) for y in range(93, 101)]
cap = open(sys.argv[1], "rb").read()
stores = {d: zstd.decompress(open(f"{d}/frames.zst", "rb").read()) for d in sys.argv[2:]}
for name, px in (("row 93", ROW93), ("column 160", COL160)):
    print(name, "capture", [cap[y * 320 + x] for x, y in px])
    for d, f in stores.items():
        print(" ", d, [f[y * 320 + x] for x, y in px])
for d, f in stores.items():
    n = sum(cap[y * 320 + x] != f[y * 320 + x] for y in range(43, 115) for x in range(109, 213))
    print(d, "pixels differing from the capture in crop 109,43 to 213,115:", n)
