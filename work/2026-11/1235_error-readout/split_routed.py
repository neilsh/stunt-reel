"""Per film: 2+ counts as committed (routed sheets from the tie-break) and as the old procedure
(tie-break on disputed sheets only, routed from the first pass), against the old baseline."""

import json
import subprocess
from pathlib import Path

from stunt_reel.bench.grades import CLEAR, parse_grades
from stunt_reel.bench.taxonomy import load_categories
from stunt_reel.bench.workflow import _routing, disputed, merge_grades, routed

#: The commit holding the 2026-11-27 baseline this readout is compared against.
BASELINE_REF = "17b1d60c"
FILMS = ["ctry", "intro", "land", "balloon", "traintnl", "bomb", "location"]
tax = load_categories(Path("research/parity/error-categories.toml"))


def counts(grades, ids):
    return {n: sum((grades[i].grades.get(n) or 0) >= CLEAR for i in ids) for n in tax.ids}


def old_counts(film):
    text = subprocess.run(
        ["git", "show", f"{BASELINE_REF}:research/parity/readouts/{film}.json"],
        capture_output=True, text=True, check=True,
    ).stdout
    doc = json.loads(text)
    return {c["category"]: len(c["ticks_2plus"]) for c in doc["categories"]}


for film in FILMS:
    out = Path(f"build/parity/bench/{film}/errors")
    ids = (out / "ids.txt").read_text().split()
    first = parse_grades((out / "grades.txt").read_text(encoding="utf-8"), tax)
    second = parse_grades((out / "grades-2.txt").read_text(encoding="utf-8"), tax)
    tb = parse_grades((out / "grades-tiebreak.txt").read_text(encoding="utf-8"), tax)
    run = json.loads((out / "run.json").read_text())
    mismatch, threshold = _routing(run)
    con = disputed(first, second, ids)
    rou = routed(first, second, ids, mismatch, threshold)
    new = counts(merge_grades(first, tb, [*con, *rou]), ids)
    dis_only = counts(merge_grades(first, tb, con), ids)
    old = old_counts(film)
    rows = [
        f"{n} {old.get(n, 0)}->{new[n]} (disputed-only {dis_only[n]})"
        for n in tax.ids
        if old.get(n, 0) or new[n] or dis_only[n]
    ]
    print(film, f"routed={len(rou)}", "; ".join(rows))
