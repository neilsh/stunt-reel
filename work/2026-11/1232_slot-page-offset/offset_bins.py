"""Best offset from ADR 0057's render_tick per bin of film ticks, from stream-curves-<film>.csv.gz.

Usage: uv run python offset_bins.py <film> [bin ticks, default 50] [lo-hi tick spans ...]

Only peaked rows count: the best offset's SSIM exceeds every other offset's by 0.01 or more.
Stale rows (no slot pass between the row and the one before it) are left out, since they date
one tick later by the stale-row finding. Prints bins where the rows preferring +1 or more
outnumber those preferring 0.
"""

from __future__ import annotations

import csv
import gzip
import sys
from collections import Counter, defaultdict
from pathlib import Path

OFFSETS = range(-3, 6)


def main() -> None:
    film = sys.argv[1]
    width = int(sys.argv[2]) if len(sys.argv) > 2 else 50
    path = Path(__file__).parent / f"stream-curves-{film}.csv.gz"
    with gzip.open(path, "rt", encoding="utf-8") as fh:
        rows = list(csv.DictReader(fh))
    bins: dict[int, Counter] = defaultdict(Counter)
    total = Counter()
    for r in rows:
        if r["class"] == "stale":
            continue
        s = sorted(((float(r[f"s{d:+d}"]), d) for d in OFFSETS), reverse=True)
        if s[0][0] - s[1][0] < 0.01:
            continue
        b = int(r["film_tick"]) // width * width
        best = s[0][1]
        key = "0" if best == 0 else "+" if best > 0 else "-"
        bins[b][key] += 1
        total[key] += 1
    print(f"{film}: peaked non-stale rows by best offset {dict(total)}")
    for b in sorted(bins):
        c = bins[b]
        if c["+"] > c["0"]:
            print(f"  ticks {b}..{b + width - 1}: +{c['+']} 0:{c['0']} -{c['-']}")
    for span in sys.argv[3:]:
        lo, hi = (int(x) for x in span.split("-"))
        by_k: dict[str, Counter] = defaultdict(Counter)
        for r in rows:
            if r["class"] == "stale" or not lo <= int(r["film_tick"]) <= hi:
                continue
            s = sorted(((float(r[f"s{d:+d}"]), d) for d in OFFSETS), reverse=True)
            if s[0][0] - s[1][0] >= 0.01:
                by_k[r["slot_ticks"]][s[0][1]] += 1
        for k in sorted(by_k):
            print(f"  ticks {lo}..{hi}, slot_ticks {k}: best offset {sorted(by_k[k].items())}")


if __name__ == "__main__":
    main()
