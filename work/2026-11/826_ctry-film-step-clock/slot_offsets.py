"""One-off for #826: each differing CTRY page's render-offset curve, paired by its slot words.

Usage: python slot_offsets.py REPORTS

REPORTS holds ``rep-<arm>-<N>/report.json`` for arms ``own`` and ``padding`` (the 2026-11-28
recaptures, which carry ``slot_clock`` and ``slot_ticks``), each scored against one render
relabelled by N (``parity_probe.py retime --by N``, which moves each page's ``render_tick``; offset
N compares a page with the state at ``slot_clock - slot_ticks + N``). For each page in
``slot-dates.csv`` it prints each arm's best offset and the curve shift between the arms, fitted as
the 2026-11-24 ``page_offsets.py`` does (the k in -2..2 for which the padded curve at n + k best
matches the own one at n, decided when the next-best error is at least ``RATIO`` times it). A
correct dating gives shift 0. Writes ``slot-offsets.csv``.
"""

from __future__ import annotations

import csv
import json
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
OFFSETS = (-3, -2, -1, 0, 1, 2)
ARMS = ("own", "padding")
SHIFTS = (-2, -1, 0, 1, 2)
RATIO = 3.0


def agreement(reports: Path, arm: str) -> dict[int, dict[int, float]]:
    """film_tick -> offset -> index agreement, scored frames only."""
    out: dict[int, dict[int, float]] = {}
    for n in OFFSETS:
        doc = json.loads((reports / f"rep-{arm}-{n}" / "report.json").read_text(encoding="utf-8"))
        for f in doc["per_frame"]:
            if f["scored"]:
                out.setdefault(f["film_tick"], {})[n] = f["index_agreement"]
    return out


def best(ia: dict[int, float]) -> int:
    return max(ia, key=lambda n: (ia[n], -abs(n)))


def shift(own: dict[int, float], pad: dict[int, float]) -> tuple[int, dict[int, float], bool]:
    err = {}
    for k in SHIFTS:
        pairs = [(own[n], pad[n + k]) for n in OFFSETS if n + k in pad and n in own]
        err[k] = 1000 * sum(abs(a - b) for a, b in pairs) / len(pairs)
    k = min(err, key=lambda j: (err[j], abs(j)))
    nxt = min(v for j, v in err.items() if j != k)
    return k, err, nxt >= RATIO * err[k]


def main() -> int:
    reports = Path(sys.argv[1])
    ia = {a: agreement(reports, a) for a in ARMS}
    dates = list(csv.DictReader(open(HERE / "slot-dates.csv", encoding="utf-8")))
    rows = []
    tally: dict[str, Counter] = {"other": Counter(), "viewpoint": Counter()}
    bests: dict[str, Counter] = {"other": Counter(), "viewpoint": Counter()}
    for r in dates:
        t = int(r["film_tick"])
        x = {a: ia[a].get(t, {}) for a in ARMS}
        if any(len(x[a]) != len(OFFSETS) for a in ARMS):
            rows.append([t, r["kind"], r["d"], "", "", "", *([""] * len(SHIFTS)), ""])
            tally[r["kind"]]["unscored"] += 1
            continue
        b = [best(x[a]) for a in ARMS]
        k, err, ok = shift(x["own"], x["padding"])
        rows.append([t, r["kind"], r["d"], *b, k, *(f"{err[j]:.4f}" for j in SHIFTS), int(ok)])
        tally[r["kind"]][f"{k:+d} {'decided' if ok else 'undecided'}"] += 1
        for a, v in zip(ARMS, b, strict=True):
            bests[r["kind"]][v] += 1
        if r["kind"] == "viewpoint":
            print(f"{t:5d} d={int(r['d']):+d} best own {b[0]:+d} padding {b[1]:+d} shift {k:+d} "
                  f"{'decided' if ok else 'undecided'} err0 {err[0]:.2f} next "
                  f"{min(v for j, v in err.items() if j != k):.2f}")
    for kind in ("other", "viewpoint"):
        print(f"{kind}: shift {dict(sorted(tally[kind].items()))}; "
              f"best offsets (both arms) {dict(sorted(bests[kind].items()))}")
    with open(HERE / "slot-offsets.csv", "w", encoding="utf-8", newline="") as fh:
        w = csv.writer(fh, lineterminator="\n")
        w.writerow(["film_tick", "kind", "d", "best_own", "best_padding", "shift",
                    *(f"err{k:+d}" for k in SHIFTS), "decided"])
        w.writerows(rows)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
