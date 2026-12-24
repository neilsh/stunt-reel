"""Join each reference film's camera cuts (cuts.txt) to the captured pages ADR 0057 dates near them.

Usage: mise exec -- uv run python -I work/2026-12/1624_camera-cut-tick/cut_join.py

For every cut at tick C (our sampler shows the new shot from C on), prints each page whose
paired state (render_tick - 1) lies in C-3..C+3, and which shot our sampler gives it.
A page at state C-1 or C is a witness: it falls on the tick either side of the switch.
"""

from __future__ import annotations

import sys
from collections import defaultdict
from pathlib import Path

from stunt_reel import dataroot
from stunt_reel.parity_artifacts import read_capture

HERE = Path(__file__).resolve().parent


def main() -> int:
    cuts: dict[str, list[int]] = defaultdict(list)
    for line in (HERE / "cuts.txt").read_text().splitlines():
        if line and not line.startswith("#"):
            film, tick = line.split()
            cuts[film].append(int(tick))
    print("film cut page clock ticks state shot")
    for film, ticks in cuts.items():
        capture = read_capture(dataroot.data_root() / "captures" / f"vault-{film}" / "frames")
        for cut in ticks:
            for frame in capture.frames:
                state = frame.render_tick - 1
                if abs(state - cut) > 3:
                    continue
                shot = "new" if state >= cut else "old"
                mark = " witness" if state in (cut - 1, cut) else ""
                print(
                    f"{film} {cut} {frame.film_tick} {frame.slot_clock} {frame.slot_ticks} "
                    f"{state} {shot}{mark}"
                )
    return 0


if __name__ == "__main__":
    sys.exit(main())
