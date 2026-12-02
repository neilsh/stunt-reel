import csv, sys, re
from collections import defaultdict
for f in sys.argv[1:]:
    loss = {int(r["film_tick"]): float(r["terrain_report"]) for r in csv.DictReader(open(f"build/scratch/ts-{f}.csv"))}
    tot = sum(loss.values())
    rows = {}
    for line in open(f"build/scratch/edges-{f}.txt"):
        p = line.split()
        if len(p) < 3 or p[1] not in ("terrain", "prop", "actor") or p[2] == "region":
            continue
        m = re.search(r"\| x: (\d+) (\d+) (\d+) (\d+) \| y: (\d+) (\d+) (\d+) (\d+) \| shift ([+-]\d+) ([+-]\d+) ([\d.]+) \+?([-\d.]+)", line)
        if not m: continue
        v = list(map(float, m.groups()))
        rows[(int(p[0]), p[1])] = dict(n=int(p[2]), near=int(p[4]), y=v[4:8], x=v[0:4], dx=int(v[8]), dy=int(v[9]), gain=v[11])
    def kind(r):
        lt, la, ht, ha = r["y"]
        s = lt + la + ht + ha
        if s < 40: return "few"
        up = la + ht   # capture's index one row higher than ours, on each side
        down = lt + ha
        tr = lt + ht   # toward centre both sides
        if la > 2*lt and ht > 2*ha and min(la, ht) >= 0.15*s: return "row-low (both sides)"
        if lt > 2*la and ha > 2*ht and min(lt, ha) >= 0.15*s: return "row-high (both sides)"
        if lt > 2*la and ht > 2*ha and min(lt, ht) >= 0.15*s: return "toward centre"
        if up > 2*down: return "row-low (one side)"
        if down > 2*up: return "row-high (one side)"
        return "mixed"
    agg = defaultdict(lambda: [0, 0.0])
    shifts = defaultdict(lambda: [0, 0.0])
    for t, l in loss.items():
        r = rows.get((t, "terrain"))
        k = kind(r) if r else "none"
        agg[k][0] += 1; agg[k][1] += l
        if r: 
            key = (r["dx"], r["dy"]) if r["gain"] >= 0.05 else "no shift gains 0.05"
            shifts[key][0] += 1; shifts[key][1] += l
    print(f"== {f}: terrain sum {tot:.3f} over {len(loss)} frames")
    for k, (n, l) in sorted(agg.items(), key=lambda kv: -kv[1][1]):
        print(f"  {k:24s} {n:3d} frames {100*l/tot:5.1f}% of terrain loss")
    print("  best whole-class terrain shift (gain >= 0.05):")
    for k, (n, l) in sorted(shifts.items(), key=lambda kv: -kv[1][1])[:6]:
        print(f"    {str(k):24s} {n:3d} frames {100*l/tot:5.1f}%")
