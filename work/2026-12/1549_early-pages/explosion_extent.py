"""Extent of the non-background area (rows 0..178, above the HUD clock) of a captured page and of our render around it.

Usage: uv run python explosion_extent.py <capture dir> <render store> <film tick> <first>-<last>
The background is each picture's most common palette index; a picture's extent is the bounding
box and count of the pixels whose index differs from it."""
import sys
from collections import Counter
from pathlib import Path

from stunt_reel.parity_artifacts import RenderStore
from stunt_reel.parity_artifacts.capture import read_capture

ROWS = 179  # above the HUD clock (rows 179..183)

def extent(plane, width):
    pix = plane[: width * ROWS]
    bg = Counter(pix).most_common(1)[0][0]
    xs = [i % width for i, p in enumerate(pix) if p != bg]
    ys = [i // width for i, p in enumerate(pix) if p != bg]
    return f"x {min(xs)}..{max(xs)} y {min(ys)}..{max(ys)} area {len(xs)}"

cap_dir, store_dir, tick = Path(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3])
lo, hi = (int(v) for v in sys.argv[4].split("-"))
capture = read_capture(cap_dir)
frame = next(f for f in capture.frames if f.film_tick == tick)
raw = (cap_dir / frame.frame_file).read_bytes()
print(f"capture {tick}: {extent(raw, len(raw) // 200)}")
store = RenderStore(store_dir)
for t in range(lo, hi + 1):
    s = store.frame(t)
    width = len(s.indices) // 200
    print(f"ours store tick {t}: {extent(s.indices, width)}")
