"""REJ (0x9567) on every floor of flag 150's modelled registers at balloon 749 (#1703, first entry).

Usage (repo root): python work/2026-12/1703_canopy-rej-integer/floor_scan.py
"""
import itertools


def rej(n, bo):
    """REJ's sign test on a 32-bit normal `n` and `b + o`, after 0xB621's shift to 15 bits."""
    cl = (max(abs(x) for x in n) >> 16).bit_length() + 1
    return sum((x >> cl) * y for x, y in zip(n, bo))


dots = []
for ux, uy, uz, vx, vy, vz in itertools.product([0, 1], [-1, 0, 1], [5, 6], [-1, 0], [-31, -30], [-2, -1]):
    n = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx]
    for bo in itertools.product((344, 357, 358), (152, 153, 154), (1353, 1354, 1355)):
        dots.append(rej(n, bo))
print(f"{len(dots)} combinations, smallest dot {min(dots):+d}, negative {sum(d < 0 for d in dots)}")
