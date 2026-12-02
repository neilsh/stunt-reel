"""Mean SSIM change at -1 and +1 by the page's word class (#1232 page-classes), seven films.

Usage: python by_words.py build/parity/report work/2026-11/1232_slot-page-offset"""
import csv, json, sys
from collections import defaultdict
from pathlib import Path
R = Path(sys.argv[1]); W = Path(sys.argv[2])
films = ["ctry","intro","land","balloon","traintnl","bomb","location"]
agg = defaultdict(lambda: [0,0.0,0.0,0,0,0])
for f in films:
    s = {}
    for o in (-1,0,1):
        name = f"{f}_current" + ("" if o == 0 else f"_retime{o:+d}")
        for r in json.loads((R/name/"report.json").read_text(encoding="utf-8"))["per_frame"]:
            if r["scored"]: s.setdefault(r["film_tick"], {})[o] = r["ssim"]
    for row in csv.DictReader(open(W/f"page-classes-{f}.csv", encoding="utf-8", newline="")):
        t = int(row["film_tick"]); x = s.get(t, {})
        if not all(o in x for o in (-1,0,1)): continue
        key = (row["class"], int(row["slot_clock"])-int(row["prev_clock"]), int(row["prev_ticks"]), int(row["slot_ticks"]))
        a = agg[key]; a[0]+=1; a[1]+=x[-1]-x[0]; a[2]+=x[1]-x[0]
        a[3]+= x[-1]-x[0] >= 0.02; a[4]+= x[1]-x[0] >= 0.02; a[5]+= max(x[-1],x[1])-x[0] < 0.02
print("class dclock prev_ticks ticks   n  mean(-1)-0  mean(+1)-0  n(-1 gains>=.02) n(+1 gains>=.02) n(0 holds)")
for k in sorted(agg):
    n,a,b,c,d,e = agg[k]
    print(f"{k[0]:6s} {k[1]:+d} {k[2]} {k[3]}  {n:4d}  {a/n:+.4f}  {b/n:+.4f}  {c:4d} {d:4d} {e:4d}")
