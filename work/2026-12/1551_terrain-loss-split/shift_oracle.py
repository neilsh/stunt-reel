import csv, sys
S = ["0,-1", "0,1", "-1,0", "1,0"]
for f in sys.argv[1:]:
    base = {r["film_tick"]: r for r in csv.DictReader(open(f"build/scratch/ts-{f}.csv"))}
    sh = {s: {r["film_tick"]: r for r in csv.DictReader(open(f"build/scratch/ts-{f}-{s}.csv"))} for s in S}
    n = len(base); tb = sum(float(r["terrain_py"]) for r in base.values())
    gain_ssim = 0; terr_after = 0; picks = {}
    for t, r in base.items():
        best = ("0,0", float(r["ssim_py"]), float(r["terrain_py"]))
        for s in S:
            q = sh[s][t]
            if float(q["ssim_py"]) > best[1] + 0.002:
                best = (s, float(q["ssim_py"]), float(q["terrain_py"]))
        picks[best[0]] = picks.get(best[0], 0) + 1
        gain_ssim += best[1] - float(r["ssim_py"]); terr_after += best[2]
    print(f"{f}: best one-pixel page shift per frame (>0.002 SSIM): mean SSIM +{gain_ssim/n:.4f}, terrain {tb/n:.5f} -> {terr_after/n:.5f} ({100*(tb-terr_after)/tb:.0f}% of terrain); picks {picks}")
