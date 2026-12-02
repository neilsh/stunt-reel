"""A run's share of a film's terrain loss and its window-context split, from terrain_split.py's CSV.

Usage: run_share.py <terrain_split.py CSV> <lo-hi> [<lo-hi> ...]
"""
import csv
import sys

rows = list(csv.DictReader(open(sys.argv[1])))
total = sum(float(r['terrain_report']) for r in rows)
print(f"film: frames {len(rows)} terrain loss sum {total:.4f}")
WCTX = ['w_actor', 'w_prop', 'w_sky', 'w_ocean', 'w_patch-edge', 'w_shade-edge', 'w_flat']
for span in sys.argv[2:]:
    lo, hi = map(int, span.split('-'))
    rs = [r for r in rows if lo <= int(r['film_tick']) <= hi]
    s = sum(float(r['terrain_report']) for r in rs)
    print(f"{lo}-{hi}: frames {len(rs)} share {s / total * 100:.1f}% sum {s:.4f} "
          + ' '.join(f"{w[2:]} {sum(float(r[w]) for r in rs) / s * 100:.0f}%" for w in WCTX))
