"""Match a capture-video recording against its pinned frame capture on each side of a segment join.

Run from the repository root:

    mise exec -- uv run python work/2026-12/2443_capture-video-failures/junction_check.py \
        <data root>/captures/<film>/frames <video dir> <rows in the first segment>

Each pinned page (rows 0..184) is compared with video rows r-1..r+2, where
r = emu_frame - capture_start_frame - 1, and the best pixel-equal fraction is kept. It prints the
pages, median, minimum and exact count on each side of the join.
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

import numpy as np

_ROWS = 185


def main() -> None:
    """Print the match figures before and after the join."""
    pages_dir, video_dir, first_rows = Path(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3])
    pages = json.loads((pages_dir / "meta.json").read_text())["frames"]
    meta = json.loads((video_dir / "meta.json").read_text())
    start, count = meta["capture_start_frame"], meta["rows"]
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(video_dir / "capture.avi"), "-f", "rawvideo",
         "-pix_fmt", "rgb24", "-"],
        capture_output=True, check=True,
    ).stdout
    video = np.frombuffer(raw, np.uint8).reshape(count, 200, 320, 3)
    found = []
    for page in pages:
        row = page["emu_frame"] - start - 1
        if not 0 <= row < count:
            continue
        index = np.fromfile(pages_dir / page["frame_file"], np.uint8).reshape(200, 320)
        palette = np.array(json.loads((pages_dir / page["palette_file"]).read_text()), np.uint8)
        picture = palette[index][:_ROWS]
        best = max(
            float((video[k][:_ROWS] == picture).all(axis=2).mean())
            for k in range(max(row - 1, 0), min(row + 3, count))
        )
        found.append((row, best))
    for side, keep in (("before", lambda r: r < first_rows), ("after", lambda r: r >= first_rows)):
        scores = np.array([best for row, best in found if keep(row)])
        print(
            f"{side}: {len(scores)} pages, median {np.median(scores):.4f}, "
            f"min {scores.min():.4f}, exact {(scores == 1).sum()}"
        )


if __name__ == "__main__":
    main()
