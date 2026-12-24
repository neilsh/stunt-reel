"""Count CTRY's capture sand (88, 91) that our render draws as another index, per scored frame.

Usage, from the checkout after ``mise run parity -- --films ctry --software-only``:
``mise exec -- uv run python work/2026-12/1644_ctry-coastline-sand/sand_band.py [-v]``.
"""

from __future__ import annotations

import sys
from collections import Counter
from pathlib import Path

import numpy as np

from stunt_reel import dataroot
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import RenderStore, read_report

OURS = Path("build/parity/ours/ctry_current")
REPORT = Path("build/parity/report/ctry_current/report.json")
SAND = (88, 91)
BAND = (40, 65)  # the horizon band, rows 40 to 64, of the 2026-10-23 measurement


def main() -> None:
    store = RenderStore(OURS)
    width, rows = store.record.geometry.width, store.record.geometry.plane_rows()
    reference = Reference(dataroot.data_root() / "captures/vault-ctry/frames", store)
    totals: Counter[str] = Counter()
    our_index: Counter[int] = Counter()
    our_layer: Counter[int] = Counter()
    by_row: Counter[int] = Counter()
    worst: list[tuple[int, int]] = []
    per_frame = []
    for matched in reference.from_report(read_report(REPORT)):
        cap = np.frombuffer(matched.capture_indices(), np.uint8)[: width * rows]
        cap = cap.reshape(rows, width)
        page = matched.page
        ours = np.frombuffer(page.indices, np.uint8)[: width * rows].reshape(rows, width)
        layer = np.array(page.layers[: width * rows], np.uint16).reshape(rows, width)
        cap_sand, our_sand = np.isin(cap, SAND), np.isin(ours, SAND)
        miss = cap_sand & ~our_sand
        band = np.zeros_like(miss)
        band[BAND[0] : BAND[1]] = True
        padded = np.pad(our_sand, 1)
        near = np.zeros_like(our_sand)
        for dy in range(3):
            for dx in range(3):
                near |= padded[dy : dy + rows, dx : dx + width]
        row = {
            "tick": matched.frame.film_tick,
            "capture": int(cap_sand.sum()),
            "ours": int(our_sand.sum()),
            "both": int((cap_sand & our_sand).sum()),
            "miss": int(miss.sum()),
            "miss_band": int((miss & band).sum()),
            "miss_beyond_1px": int((miss & ~near).sum()),
            "ours_only": int((our_sand & ~cap_sand).sum()),
        }
        per_frame.append(row)
        totals.update({k: v for k, v in row.items() if k != "tick"})
        totals["frames"] += 1
        worst.append((row["miss_beyond_1px"], row["tick"]))
        our_index.update(dict(zip(*np.unique(ours[miss], return_counts=True), strict=True)))
        our_layer.update(
            dict(zip(*np.unique(np.minimum(layer[miss], 16), return_counts=True), strict=True))
        )
        by_row.update(
            dict(zip(*np.unique(np.nonzero(miss)[0] // 10 * 10, return_counts=True), strict=True))
        )
    print("totals", dict(totals))
    print(
        "our index where the capture is sand and ours is not:",
        [(int(i), int(n)) for i, n in our_index.most_common(12)],
    )
    print(
        "our layer there (16 = any actor):", sorted((int(i), int(n)) for i, n in our_layer.items())
    )
    print("those pixels by 10-row band:", sorted((int(r), int(n)) for r, n in by_row.items()))
    print("frames with the most misses beyond 1 px of our sand:", sorted(worst)[-5:])
    if "-v" in sys.argv:
        print("frame with the most misses:", max(per_frame, key=lambda r: r["miss"]))


if __name__ == "__main__":
    main()
