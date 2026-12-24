"""Best stream offset of non-stale ticks-0 and ticks-1 rows by 250-tick bin, from #1232's curves."""
import csv, gzip, sys
from collections import Counter
from pathlib import Path

src = Path(sys.argv[1])  # work/2026-11/1232_slot-page-offset
for film in ("location", "intro"):
    n, m = Counter(), Counter()
    with gzip.open(src / f"stream-curves-{film}.csv.gz", "rt", encoding="utf-8") as fh:
        for r in csv.DictReader(fh):
            if r["class"] == "stale":
                continue
            key = (int(r["film_tick"]) // 250 * 250, int(r["slot_ticks"]))
            n[key] += 1
            m[key] += r["best"] == "-1"
    print(f"== {film}: bin start, ticks word, rows best at -1 / rows")
    for k in sorted(n):
        if k[1] in (0, 1):
            print(f"  {k[0]:5d} ticks{k[1]}  {m[k]:4d}/{n[k]:4d}")
