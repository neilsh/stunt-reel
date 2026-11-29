"""Print each variant's medians and ranges, and each round's loop change against the first variant.

Usage: summarize_probe.py CSV [CSV ...] (files `probe_runs.py` wrote).
"""

from __future__ import annotations

import csv
import statistics
import sys
from pathlib import Path

COLUMNS = ("loop_ms", "prepare", "restage", "pack", "write", "submit", "wait")


def main() -> int:
    for name in sys.argv[1:]:
        with Path(name).open(encoding="utf-8") as handle:
            rows = list(csv.DictReader(handle))
        variants = list(dict.fromkeys(r["variant"] for r in rows))
        print(f"{name}: frames {rows[0]['frames']}, bytes {rows[0]['bytes']}, "
              f"frames.zst hashes {len({r['frames_sha256'] for r in rows})}")
        for variant in variants:
            cells = []
            for column in COLUMNS:
                xs = [float(r[column]) for r in rows if r["variant"] == variant]
                cells.append(f"{column} {statistics.median(xs):.1f} [{min(xs):.1f}..{max(xs):.1f}]")
            print(f"  {variant}: " + "; ".join(cells))
        for rnd in sorted({int(r["round"]) for r in rows}):
            loops = {r["variant"]: float(r["loop_ms"]) for r in rows if int(r["round"]) == rnd}
            base = loops[variants[0]]
            print(f"  round {rnd}: " + ", ".join(
                f"{v} {loops[v] - base:+.1f} ms" for v in variants[1:]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
