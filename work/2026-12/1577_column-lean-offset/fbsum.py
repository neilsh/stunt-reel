"""Sum frame_bias.py output: columns -1 : +1 and in-place share, rows up : down.

Usage: fbsum.py <frame_bias output>...
"""

import sys

for path in sys.argv[1:]:
    t = [0] * 10
    n = 0
    for line in open(path):
        if line.startswith("#") or not line.strip():
            continue
        v = line.split()
        nums = [int(v[i]) for i in (1, 2, 3, 4, 6, 7, 8, 9)]
        t = [a + b for a, b in zip(t, nums)]
        n += 1
    cn, cl, c0, cr, rn, ru, r0, rd = t[:8]
    single = cl + c0 + cr
    print(f"{path.split('/')[-1]}: frames {n}; cols -1 {cl} 0 {c0} +1 {cr} (-1:+1 {cl / max(1, cr):.2f}, "
          f"in place {c0 / max(1, single):.0%}, net {(cl - cr) / max(1, single):+.4f}); "
          f"rows up {ru} down {rd} ({ru / max(1, rd):.2f})")
