"""Score the stale-row pairing proposal on a film's pinned pages from two parity reports.

Usage: uv run python stale_rule.py <film> <report dir as paired> <report dir retimed by +1>

The proposal: a page whose log row repeats the previous row's slot words (class ``stale`` in
page-classes-<film>.csv) pairs with slot_clock + 1, which is ADR 0057's render_tick plus
slot_ticks. Only slot_ticks 0 and 1 occur among the pinned stale pages, so the retime +1
report covers every changed page. Prints each changed page and the film's mean as scored and
under the proposal, over the frames the as-paired report scores.
"""

from __future__ import annotations

import csv
import statistics
import sys
from pathlib import Path

from stunt_reel.parity_artifacts import read_report


def per_frame(directory: Path) -> dict[int, float]:
    report = read_report(directory / "report.json")
    return {f.film_tick: f.ssim for f in report.per_frame if f.scored}


def main() -> None:
    film, base_dir, plus_dir = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    classes = list(csv.DictReader((Path(__file__).parent / f"page-classes-{film}.csv").open(encoding="utf-8")))
    shift = {int(r["film_tick"]): int(r["slot_ticks"]) for r in classes if r["class"] == "stale"}
    if any(k > 1 for k in shift.values()):
        raise SystemExit("a stale page has slot_ticks above 1; this script only reads retime +1")
    base, plus = per_frame(base_dir), per_frame(plus_dir)
    proposed = dict(base)
    for tick, k in sorted(shift.items()):
        if k == 1 and tick in base:
            proposed[tick] = plus[tick]
            print(f"{film} {tick}: as paired {base[tick]:.4f}, slot_clock + 1 {plus[tick]:.4f}, "
                  f"change {plus[tick] - base[tick]:+.4f}")
    print(f"{film}: stale pages {len(shift)}, of which slot_ticks 1: {sum(k == 1 for k in shift.values())}")
    print(f"{film}: mean over {len(base)} scored frames as paired {statistics.fmean(base.values()):.7f}, "
          f"proposal {statistics.fmean(proposed.values()):.7f}, "
          f"change {statistics.fmean(proposed.values()) - statistics.fmean(base.values()):+.7f}")


if __name__ == "__main__":
    main()
