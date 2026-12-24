"""Where a traced frame's replay disagrees with the capture (#1594).

Usage: disagree.py <stores dir>/<tag> <captures dir> <film> <tick> <trace.jsonl>[,...]

For every traced frame (a trace's last left out, as #1552's compare.py does) prints its tick, the
replayed pixels that agree with the capture, and the disagreeing ones split into the capture's
index one off in the same colour group, further off in the same group, and another group; then
the best whole-replay shift within 2 pixels and its agreement.
"""
import json
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "1552_aircraft-face-corners"))
from classes import Film  # noqa: E402
from compare import replay, walk  # noqa: E402,F401
from tracefile import frames  # noqa: E402

_cov = sys.modules["classes"]._cov


def readable(path):
    """`path`, or a copy without the shade-pass hits before its first column-pass hit (a run armed
    mid-polygon), which #1552's reader refuses."""
    lines = open(path).read().splitlines(keepends=True)
    keep, seen = [], False
    for line in lines:
        r = json.loads(line)
        probe = r.get("probe") if r.get("type") == "hit" else None
        if probe in ("gv-cols", "gv16-cols"):
            seen = True
        if probe in ("gv-levels", "gv16-levels") and not seen:
            continue
        keep.append(line)
    if len(keep) == len(lines):
        return path
    with tempfile.NamedTemporaryFile("w", suffix=".jsonl", delete=False) as out:
        out.writelines(keep)
    return out.name


def main(tagdir, capdir, film, tick, paths):
    tick = int(tick)
    fm = Film(tagdir, film, capdir)
    cap = fm.capture(tick)
    h, w = cap.shape
    grp = _cov.group
    for p in paths.split(","):
        for fr in frames(readable(p))[:-1]:
            rep = replay(fr["polys"])
            if not rep:
                continue
            best = None
            for dx in range(-2, 3):
                for dy in range(-2, 3):
                    on = [((x + dx, y + dy), v) for (x, y), (v, _) in rep.items() if 0 <= x + dx < w and 0 <= y + dy < h]
                    a = sum(cap[y, x] == v for (x, y), v in on)
                    if best is None or a > best[0]:
                        best = (a, dx, dy)
            on = [((x, y), v) for (x, y), (v, _) in rep.items() if 0 <= x < w and 0 <= y < h]
            agree = d1 = dn = og = 0
            for (x, y), v in on:
                c = int(cap[y, x])
                if c == v:
                    agree += 1
                elif grp(c) == grp(v):
                    d1 += abs(c - v) == 1
                    dn += abs(c - v) > 1
                else:
                    og += 1
            print(f"{film} {tick} frame {fr['tick']}: {agree}/{len(on)} agree ({agree / len(on):.1%}); "
                  f"one off {d1}, further {dn}, other group {og}; best shift ({best[1]:+d},{best[2]:+d}) {best[0]}")


if __name__ == "__main__":
    main(*sys.argv[1:6])
