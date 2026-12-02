"""Scored pages of the seven films that gain 0.05 SSIM or more at a retime of -2..+2.

Usage: python gainers.py build/parity/report (after mise run parity and its four --retime runs)."""
import json, sys
from pathlib import Path
R = Path(sys.argv[1])
films = ["ctry","intro","land","balloon","traintnl","bomb","location"]
offs = [-2,-1,0,1,2]
print("film tick  " + " ".join(f"{o:+d}".rjust(6) for o in offs) + "  best gain")
tot = {}
for f in films:
    s = {}
    for o in offs:
        name = f"{f}_current" + ("" if o == 0 else f"_retime{o:+d}")
        for r in json.loads((R/name/"report.json").read_text(encoding="utf-8"))["per_frame"]:
            if r["scored"]:
                s.setdefault(r["film_tick"], {})[o] = r["ssim"]
    n = 0; base = 0; full = 0
    for t in sorted(s):
        row = s[t]
        if 0 not in row: continue
        base += 1; full += len(row) == len(offs)
        best = max((v, o) for o, v in row.items())
        gain = best[0] - row[0]
        if gain >= 0.05:
            n += 1
            cells = " ".join((f"{row[o]:.3f}" if o in row else "   -  ").rjust(6) for o in offs)
            print(f"{f:9s}{t:5d}  {cells}  {best[1]:+d} {gain:+.3f}")
    tot[f] = (n, base, full)
print("film: (gainers >= 0.05, pages scored at 0, of them scored at all five offsets)", tot)
