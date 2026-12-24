"""Print a grid of a store plane over a box: frames (index) or layers, with capture."""
import struct, sys
from compression import zstd
cap = open(sys.argv[1], "rb").read()
x0, y0, x1, y1 = map(int, sys.argv[2].split(","))
for d in sys.argv[3:]:
    f = zstd.decompress(open(f"{d}/frames.zst", "rb").read())
    l = zstd.decompress(open(f"{d}/layers.zst", "rb").read())
    for name, get in (("index", lambda i: f[i]), ("layer", lambda i: struct.unpack_from("<H", l, 2 * i)[0])):
        print(d, name)
        print("     " + "".join(f"{x:4d}" for x in range(x0, x1 + 1)))
        for y in range(y0, y1 + 1):
            print(f"{y:4d} " + "".join(f"{get(y*320+x):4d}" for x in range(x0, x1 + 1)))
print("capture")
for y in range(y0, y1 + 1):
    print(f"{y:4d} " + "".join(f"{cap[y*320+x]:4d}" for x in range(x0, x1 + 1)))
