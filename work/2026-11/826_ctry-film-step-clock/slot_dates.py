"""One-off for #826: date each CTRY page by the slot words the capture logged, in both arms.

Usage: python slot_dates.py CAPTURES

CAPTURES holds ``own-1`` and ``padding-1`` (the 2026-11-24 captures, without slot words) and
``own-2`` and ``padding-2`` (the 2026-11-28 recaptures, with ``slot_clock`` and ``slot_ticks``).
Checks that each recapture's pages (rows 0..184) equal the earlier capture's at every tag, then
gives each page its *state tick* ``slot_clock - slot_ticks`` (ADR 0057: the clock of the slot pass
that composed it; ``render_tick`` is one more) and, for each page in ``page-offsets.csv`` (the
pages that differ between the arms outside the HUD clock), the state-tick difference
``d = padding - own`` beside the curve shift fitted on 2026-11-24. Prints the tallies and writes
``slot-dates.csv``.
"""

from __future__ import annotations

import csv
import json
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIT = HERE.parent / "826_ctry-padded-viewpoint" / "page-offsets.csv"  # the 2026-11-24 curve fits
ARMS = ("own", "padding")
PAGE = 320 * 185
# The 23 viewpoint pages of #779 (journal 2026-11-24); the other differing pages are the
# propeller's and 837.
VIEWPOINT = {67, 265, 287, 309, 320, 507, 551, 804, 815, 903, 914, 958, 969, 980, 991, 1014,
             1047, 1145, 1167, 1189, 1212, 1267, 1311}
NEAR_FLAT = {1145, 1189, 1212}


def frames(cap: Path) -> dict[int, dict]:
    meta = json.loads((cap / "meta.json").read_text(encoding="utf-8"))
    return {f["film_tick"]: f for f in meta["frames"]}


def page(cap: Path, f: dict) -> bytes:
    return (cap / f["frame_file"]).read_bytes()[:PAGE]


def main() -> int:
    caps = Path(sys.argv[1])
    new = {a: frames(caps / f"{a}-2") for a in ARMS}
    for a in ARMS:
        old = frames(caps / f"{a}-1")
        same = sum(1 for t in old if t in new[a]
                   and page(caps / f"{a}-1", old[t]) == page(caps / f"{a}-2", new[a][t]))
        print(f"{a}: {len(new[a])} pages; tags as before {sorted(old) == sorted(new[a])}; "
              f"pages equal to the 2026-11-24 capture {same} of {len(old)}")
    state = {a: {t: f["slot_clock"] - f["slot_ticks"] for t, f in new[a].items()} for a in ARMS}
    for a in ARMS:
        lag = Counter(t - s for t, s in state[a].items())
        print(f"{a}: tag - state tick over all pages {dict(sorted(lag.items()))}")
    shared = sorted(set(new["own"]) & set(new["padding"]))
    fit = {int(r["film_tick"]): r for r in csv.DictReader(
        open(FIT, encoding="utf-8"))}
    same_page = [t for t in shared if t not in fit
                 and page(caps / "own-2", new["own"][t]) == page(caps / "padding-2", new["padding"][t])]
    print(f"shared tags {len(shared)}; pages equal outside the HUD clock and not in page-offsets "
          f"{len(shared) - len(fit)}; of them identical in rows 0..184 {len(same_page)}")
    print("d = padding - own state tick, on the tags not in page-offsets:",
          dict(sorted(Counter(state['padding'][t] - state['own'][t]
                              for t in shared if t not in fit).items())))
    rows = []
    for t in sorted(fit):
        r = fit[t]
        d = state["padding"][t] - state["own"][t]
        kind = "viewpoint" if t in VIEWPOINT else "other"
        fitted = "unscored" if r["shift"] == "" else (
            f"{int(r['shift']):+d} {'decided' if r['decided'] == '1' else 'undecided'}")
        if t in NEAR_FLAT:
            fitted += " near-flat"
        rows.append((t, kind, r["hud_equal"], new["own"][t]["slot_clock"], new["own"][t]["slot_ticks"],
                     new["padding"][t]["slot_clock"], new["padding"][t]["slot_ticks"],
                     state["own"][t], state["padding"][t], d, t - 1 - state["own"][t],
                     t - 1 - state["padding"][t], fitted))
    with open(HERE / "slot-dates.csv", "w", encoding="utf-8", newline="") as fh:
        w = csv.writer(fh, lineterminator="\n")
        w.writerow(["film_tick", "kind", "hud_equal", "own_slot_clock", "own_slot_ticks",
                    "padding_slot_clock", "padding_slot_ticks", "own_state", "padding_state", "d",
                    "own_lag_vs_t-1", "padding_lag_vs_t-1", "fitted_shift"])
        w.writerows(rows)
    for kind in ("other", "viewpoint"):
        sub = [r for r in rows if r[1] == kind]
        print(f"{kind}: {len(sub)} pages; d {dict(sorted(Counter(r[9] for r in sub).items()))}")
        print(f"  d against fitted shift: {dict(sorted(Counter((r[12], r[9]) for r in sub).items()))}")
    for r in rows:
        if r[1] == "viewpoint":
            print(f"{r[0]:5d} hud_eq={r[2]} own {r[3]}-{r[4]}={r[7]} padding {r[5]}-{r[6]}={r[8]} "
                  f"d={r[9]:+d} (t-1 minus state: own {r[10]:+d}, padding {r[11]:+d}) fit {r[12]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
