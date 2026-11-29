"""Fit the stream's per-frame write time to its size, from the probe's per-frame log.

Usage: frame_writes.py frame-writes-gpu.txt. Each line is `bytes write_ns same changed_4k_bytes`
(`DBG_PROBE_1227_LOG`): the packed stream's size, the `write_buffer` call's wall time, 1 when the
stream equals the last frame's, and the bytes of its 4 KiB chunks that differ from the last
frame's at the same offset.
"""

from __future__ import annotations

import statistics
import sys
from pathlib import Path


def main() -> int:
    lines = Path(sys.argv[1]).read_text(encoding="utf-8").split("\n")
    rows = [tuple(int(x) for x in line.split()) for line in lines if line.strip()]
    size = [r[0] for r in rows]
    ns = [r[1] for r in rows]
    n = len(rows)
    print(f"frames {n}, bytes {sum(size)}, mean {sum(size) / n / 1024:.1f} KiB, "
          f"median {statistics.median(size) / 1024:.1f} KiB, largest {max(size)} B")
    print(f"write total {sum(ns) / 1e6:.1f} ms, median {statistics.median(ns) / 1e3:.1f} us")
    mean_b, mean_t = sum(size) / n, sum(ns) / n
    slope = sum((b - mean_b) * (t - mean_t) for b, t in zip(size, ns, strict=True)) / sum(
        (b - mean_b) ** 2 for b in size
    )
    print(f"least squares: {mean_t - slope * mean_b:.0f} ns a call + {1 / slope:.2f} B/ns")
    for low in range(0, 4096, 512):
        rates = [b / t for b, t in zip(size, ns, strict=True)
                 if low * 1024 <= b < (low + 512) * 1024 or (low == 3584 and b >= low * 1024)]
        if rates:
            print(f"  {low}..{low + 512} KiB: {len(rates)} frames, median {statistics.median(rates):.2f} B/ns")
    same = [r for r in rows if r[2]]
    print(f"frames equal to the last: {len(same)}, their write {sum(r[1] for r in same) / 1e6:.1f} ms")
    print(f"bytes in changed 4 KiB chunks: {sum(r[3] for r in rows) / sum(size):.3f} of all")
    return 0


if __name__ == "__main__":
    sys.exit(main())
