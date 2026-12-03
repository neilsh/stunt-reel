"""What drawing each labelled page with its labelled arm would score (#1679).

Usage: label_gain.py <bench dir> — the directory holding `labels-<film>.csv` (from `label_arms.py`)
and `report<a>/<film>/report.json` for the unforced render (a = 0), forced line (1) and forced
solid (2). Per film it prints `mean_ssim_scored` today and with each labelled scored page taking
its labelled arm's SSIM, how many labelled pages today's render draws with the other arm, the
pages that would fall by more than 0.005, and the largest fall.
"""

import csv
import json
import sys
from pathlib import Path

bench = Path(sys.argv[1])
for film in ("location", "traintnl", "intro"):
    ssim = {}
    for arm in (0, 1, 2):
        report = json.loads((bench / f"report{arm}" / film / "report.json").read_text())
        ssim[arm] = {r["film_tick"]: r["ssim"] for r in report["per_frame"] if r.get("scored")}
    labels = {int(r["film_tick"]): r["label"] for r in csv.DictReader(open(bench / f"labels-{film}.csv"))}
    base = ssim[0]
    new = dict(base)
    moved = []
    for tick, label in labels.items():
        if tick in base and label in ("solid", "line"):
            new[tick] = ssim[1 if label == "line" else 2][tick]
            if abs(new[tick] - base[tick]) > 1e-7:
                moved.append((tick, new[tick] - base[tick]))
    mean0 = sum(base.values()) / len(base)
    mean1 = sum(new.values()) / len(new)
    falls = sorted((d, t) for t, d in moved if d < -0.005)
    print(
        f"{film}: scored {len(base)}, mean {mean0:.7f} -> {mean1:.7f} ({mean1 - mean0:+.7f}); "
        f"{len(moved)} pages move, {sum(d > 0 for _, d in moved)} up; "
        f"falls over 0.005: {[(t, round(d, 4)) for d, t in falls]}; "
        f"largest gain {max((d for _, d in moved), default=0):+.4f}"
    )
