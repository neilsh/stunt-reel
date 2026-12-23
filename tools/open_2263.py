"""Repeat the two #2263 runs behind the missed renderer_open and peak RSS lines.

Branch only, not for merge.
``mise exec -- uv run --no-project python tools/open_2263.py``
"""

import argparse
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pilot_2263 as pilot

CASES = (("1280x720", 3500), ("1280x720", 4300))
KEEP = ("[stuntreel] timing ", "[stuntreel] memory ", "[pilot] adapter ")


def main() -> None:
    """Build, alternate off and on, print every run's open time and memory lines."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--reps", type=int, default=10)
    parser.add_argument("--software-only", action="store_true")
    args = parser.parse_args()
    args.ticks = pilot.SKIP + 2
    primary = pilot.primary_checkout()
    data = Path(os.environ.get("STUNT_DATA_ROOT") or f"{primary}.data")
    pilot.OUT.mkdir(parents=True, exist_ok=True)
    lines = ["earlier full run, renderer_open ms and peak MiB per round"]
    for size, start in CASES:
        for arm in pilot.ARMS:
            seen = []
            for log in sorted(pilot.OUT.glob(f"r*-{size}-t{start}-{arm}.log")):
                text = log.read_text(encoding="utf-8").splitlines()
                seen += [x for x in text if " renderer_open " in x or "memory peak" in x]
            lines.append(f"  {size} t{start} {arm}: " + "; ".join(x.split(" ", 1)[1] for x in seen))
    binary = pilot.build(primary)
    opens: dict = {}
    for rep in range(args.reps):
        for size, start in CASES:
            for arm in pilot.ARMS if rep % 2 == 0 else pilot.ARMS[::-1]:
                result, pages = pilot.run(binary, data, size, start, args, f"o{rep}", arm)
                pilot.shutil.rmtree(pages)
                log = pilot.OUT / f"o{rep}-{size}-t{start}-{arm}.log"
                kept = [
                    x for x in log.read_text(encoding="utf-8").splitlines() if x.startswith(KEEP)
                ]
                lines.append(f"\nrep {rep} {size} t{start} {arm}")
                lines += [f"  {x}" for x in kept]
                opens.setdefault((size, start, arm), []).append((result["open"], result["rss"]))
    lines.append("\nsummary: open ms min/median/max, peak MiB median")
    for (size, start, arm), runs in opens.items():
        ms = sorted(r[0] for r in runs)
        rss = pilot.statistics.median(r[1] for r in runs)
        lines.append(
            f"  {size} t{start} {arm}: {ms[0]:.0f}/{pilot.statistics.median(ms):.0f}/{ms[-1]:.0f}, {rss:.1f}"
        )
    report = "\n".join(lines) + "\n"
    (pilot.OUT / "open-report.txt").write_text(report, encoding="utf-8")
    sys.stdout.write(report)


if __name__ == "__main__":
    main()
