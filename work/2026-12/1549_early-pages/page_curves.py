"""SSIM and the top loss classes of named pages at retimes -2..+3.

Usage: python page_curves.py build/parity/report film:tick [film:tick ...]
(after mise run parity and its --retime runs -2, -1, 1, 2 and 3)."""
import json, sys
from pathlib import Path

R = Path(sys.argv[1])
cache = {}
def report(film, o):
    name = f"{film}_current" + ("" if o == 0 else f"_retime{o:+d}")
    if (film, o) not in cache:
        cache[film, o] = {r["film_tick"]: r for r in json.loads((R / name / "report.json").read_text(encoding="utf-8"))["per_frame"]}
    return cache[film, o]
for arg in sys.argv[2:]:
    film, tick = arg.split(":"); tick = int(tick)
    print(film, tick)
    for o in (-2, -1, 0, 1, 2, 3):
        r = report(film, o).get(tick)
        if r is None or not r["scored"]:
            print(f"  {o:+d}  -"); continue
        top = sorted(r["loss_by_class"].items(), key=lambda x: -x[1])[:3]
        print(f"  {o:+d}  ssim {r['ssim']:.3f}  " + "  ".join(f"{k} {v:.3f}" for k, v in top))
