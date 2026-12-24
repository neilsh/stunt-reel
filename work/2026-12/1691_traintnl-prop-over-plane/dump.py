"""Print capture|ours index, layer and shape word for a pixel box of each render store."""
import struct, sys
from compression import zstd

cap = open(sys.argv[1], "rb").read()
x0, y0, x1, y1 = map(int, sys.argv[2].split(","))
for d in sys.argv[3:]:
    f, l, s = (zstd.decompress(open(f"{d}/{n}", "rb").read()) for n in ("frames.zst", "layers.zst", "shapes.zst"))
    print(d, "(x, y, capture, ours, layer, shape word)")
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            i = y * 320 + x
            print(" ", (x, y, cap[i], f[i], struct.unpack_from("<H", l, 2 * i)[0], struct.unpack_from("<H", s, 2 * i)[0]))
