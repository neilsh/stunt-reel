"""Project the canopy's register points at balloon 749 PLAYONE's way and list those near the end wall.

Usage: python wall_corners.py tape-749-canopy.txt
The input is the `DBG_TAPE_DUMP` log of the canopy draw (switches/); each screen word is
trunc(256 * x' / z') + 160 and trunc(256 * y' / z') + 92 (sod-vm-spans.md, 0x9CF1).
"""

import re
import sys


def project(point: tuple[int, int, int]) -> tuple[int, int, float, float]:
    x, y, z = point
    return 160 + int(256 * x / z), 92 + int(256 * y / z), 160 + 256 * x / z, 92 + 256 * y / z


for line in open(sys.argv[1]):
    m = re.match(r"TAPE face (\d+) regs \[(.*?)\] pts (\[.*?\]) (\[.*?\]) (\[.*?\])", line)
    if not m:
        continue
    pts = [tuple(int(v) for v in m[i].strip("[]").split(",")) for i in (3, 4, 5)]
    screen = [project(p) for p in pts if p[2] > 0]
    if len(screen) == 3 and any(218 <= c <= 232 and 55 <= r <= 125 for c, r, _, _ in screen):
        print(m[1], m[2], [(c, r, round(fx, 2), round(fy, 2)) for c, r, fx, fy in screen])
