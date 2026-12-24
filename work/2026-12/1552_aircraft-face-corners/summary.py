"""Sum compare.py's per-frame JSON lines (#1552): summary.py <compare output> [min agreement]

Frames whose drawing frame agrees with the capture on fewer than `min agreement` (default 0.9)
of its replayed pixels are listed and left out of the second total.
"""
import json
import sys
from collections import Counter


def main(path, floor=0.9):
    rows = [json.loads(l) for l in open(path) if l.startswith("{")]
    alls, good = Counter(), Counter()
    for r in rows:
        share = r["agree"] / max(r["drawn"], 1)
        ok = share >= floor
        print(f"{r['film']:8} {r['tick']:5} frame {r['frame']:5} agree {r['agree']}/{r['drawn']} ({share:.3f})"
              f"{'' if ok else '  below the floor'}")
        nums = {k: v for k, v in r.items() if isinstance(v, int) and k not in ("tick", "frame")}
        alls.update(nums)
        if ok:
            good.update(nums)
    for name, t in (("all frames", alls), (f"frames at or above {floor}", good)):
        print(f"== {name}")
        for k in sorted(t):
            print(f"  {k}: {t[k]}")


if __name__ == "__main__":
    main(sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 0.9)
