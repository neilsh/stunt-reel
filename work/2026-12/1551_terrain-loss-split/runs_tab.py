import csv
RUNS = {
 "land": [(12,155),(166,375),(386,507),(518,617),(628,760),(771,1071)],
 "traintnl": [(12,199),(210,276),(287,617),(628,716),(727,1002),(1013,1101),(1112,1233)],
 "balloon": [(12,254),(265,452),(463,595),(606,793),(804,1178)],
}
CTX = ["actor","prop","sky","ocean","patch-edge","shade-edge","flat"]
for f, runs in RUNS.items():
    b = {int(r["film_tick"]): r for r in csv.DictReader(open(f"build/scratch/ts-{f}.csv"))}
    a = {int(r["film_tick"]): r for r in csv.DictReader(open(f"build/scratch/ts12-{f}.csv"))}
    tot = sum(float(r["terrain_report"]) for r in b.values())
    print(f"== {f} (terrain mean {tot/len(b):.5f})")
    for lo, hi in runs:
        ts = [t for t in b if lo <= t <= hi]
        lb = sum(float(b[t]["terrain_report"]) for t in ts); la = sum(float(a[t]["terrain_report"]) for t in ts)
        ctx = {c: sum(float(b[t]["w_"+c]) for t in ts) for c in CTX}
        top = ", ".join(f"{c} {100*v/max(lb,1e-9):.0f}%" for c, v in sorted(ctx.items(), key=lambda kv: -kv[1])[:3])
        print(f"  {lo:4d}-{hi:4d} {len(ts):3d} frames  share {100*lb/tot:5.1f}%  12-bit {100*(la-lb)/max(lb,1e-9):+5.0f}%  windows: {top}")
    for t in {"land":[540,606],"traintnl":[243,254],"balloon":[298]}[f]:
        print(f"  tick {t}: ssim {b[t]['ssim']} -> {a[t]['ssim']}, terrain {b[t]['terrain_report']} -> {a[t]['terrain_report']}")
