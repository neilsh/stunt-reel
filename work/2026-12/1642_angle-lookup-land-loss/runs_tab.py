"""Compare land's terrain loss per run between two terrain_split.py CSVs (issue #1642).

Usage: runs_tab.py <base.csv> <cand.csv>
Prints each run's share of base's terrain loss, the candidate's change in percent, and the
ten frames whose terrain loss rises most from base to candidate.
"""

import csv
import sys

RUNS = [(12, 155), (166, 375), (386, 507), (518, 617), (628, 760), (771, 1071)]
b = {int(r["film_tick"]): r for r in csv.DictReader(open(sys.argv[1]))}
a = {int(r["film_tick"]): r for r in csv.DictReader(open(sys.argv[2]))}
tb = sum(float(r["terrain_report"]) for r in b.values())
ta = sum(float(a[t]["terrain_report"]) for t in b)
print(f"film: {len(b)} frames, terrain {tb / len(b):.5f} -> {ta / len(b):.5f} ({100 * (ta - tb) / tb:+.1f}%)")
for lo, hi in RUNS:
    ts = [t for t in b if lo <= t <= hi]
    lb = sum(float(b[t]["terrain_report"]) for t in ts)
    la = sum(float(a[t]["terrain_report"]) for t in ts)
    print(f"  {lo:4d}-{hi:4d} {len(ts):3d} frames  share {100 * lb / tb:5.1f}%  change {100 * (la - lb) / max(lb, 1e-9):+6.1f}%")
d = sorted(b, key=lambda t: float(b[t]["terrain_report"]) - float(a[t]["terrain_report"]))
print("  most raised by the candidate:")
for t in d[:10]:
    print(f"    {t}: terrain {float(b[t]['terrain_report']):.5f} -> {float(a[t]['terrain_report']):.5f}, ssim {b[t]['ssim']} -> {a[t]['ssim']}")
