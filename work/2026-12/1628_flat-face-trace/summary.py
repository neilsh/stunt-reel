"""Sum attribute.py's JSON lines (#1628). Usage: summary.py raw/attribute-<tag>.txt [min share]"""
import json
import sys
from collections import Counter

floor = float(sys.argv[2]) if len(sys.argv) > 2 else 0.9
tot, kept = Counter(), []
for line in open(sys.argv[1]):
    if line.startswith("{"):
        r = json.loads(line)
        share = r["agree"] / max(r["painted"], 1)
        print(f"{r['film']} {r['tick']}: frame {r['frame']}, {r['agree']}/{r['painted']} ({share:.1%}), "
              f"Gouraud only {r['gouraud_agree']}/{r['gouraud_painted']}")
        if share >= floor:
            kept.append(f"{r['film']} {r['tick']}")
            tot.update({k: v for k, v in r.items() if isinstance(v, int) and k not in ("tick", "frame")})
print("paired at", floor, ":", ", ".join(kept))
for k in sorted(tot):
    print(f"  {k}: {tot[k]}")
