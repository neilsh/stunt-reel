"""Each named page's picture run in its film's stream, with the slot words on every row of it.

Usage: uv run python stream_runs.py <data root> [film:tag,tag ...]

For every pinned page: the stream picture at its emu_frame (rows 0..184 equal to the page?), the
frames the same picture spans (its run), the words on each row of the run, and the frames where
slot_clock changed nearby. A film-wide summary compares the named pages' run features with all
pages': where in its run the page falls, and the first row's words against the page's.
"""

from __future__ import annotations

import json
import sys
from collections import Counter
from pathlib import Path

import numpy as np

from stunt_reel.parity_artifacts import load_video_capture
from stunt_reel.video_check import load_stream

ROWS = 185
DEFAULT = {"location": [2003, 2080], "intro": [1343, 1508, 2696]}


def main() -> None:
    root = Path(sys.argv[1])
    want = DEFAULT
    if len(sys.argv) > 2:
        want = {}
        for arg in sys.argv[2:]:
            film, ticks = arg.split(":")
            want[film] = [int(t) for t in ticks.split(",")]
    for film, tags in want.items():
        vdir = root / "captures-video" / f"vault-{film}"
        cap = load_video_capture(vdir)
        log = cap.log
        row = {f: i for i, f in enumerate(log.frame)}
        stream = load_stream(vdir)
        pics = stream.pictures
        meta = json.loads((root / "captures" / f"vault-{film}" / "frames" / "meta.json").read_text())
        frames_dir = root / "captures" / f"vault-{film}" / "frames"

        def same(a: int, b: int) -> bool:
            return a in pics and b in pics and np.array_equal(pics[a][:ROWS], pics[b][:ROWS])

        def run_of(f: int) -> tuple[int, int]:
            lo = hi = f
            while same(lo - 1, f):
                lo -= 1
            while same(hi + 1, f):
                hi += 1
            return lo, hi

        def words(f: int) -> tuple[int, int, int]:
            i = row[f]
            return log.film_tick[i], log.slot_clock[i], log.slot_ticks[i]

        position = Counter()
        named_rows = []
        for page in meta["frames"]:
            f = page["emu_frame"]
            if f not in pics or f not in row or page.get("slot_clock") is None:
                continue
            idx = np.fromfile(frames_dir / page["frame_file"], dtype=np.uint8).reshape(200, 320)
            equal = np.array_equal(idx[:ROWS], pics[f][:ROWS])
            lo, hi = run_of(f)
            first = words(lo)
            # where the page falls in its run, and whether the run's first row carries the page's words
            key = (f - lo, first[1:] == (page["slot_clock"], page["slot_ticks"]))
            position[key] += 1
            if page["film_tick"] in tags:
                named_rows.append((page, equal, lo, hi))
        print(f"== {film}: page position in its stream run (frames after run start, first row has page's words): "
              f"{sorted(position.items())}")
        for page, equal, lo, hi in named_rows:
            f = page["emu_frame"]
            print(f"-- {film} tag {page['film_tick']} emu_frame {f} words ({page['slot_clock']},{page['slot_ticks']}) "
                  f"stream equal rows0..184: {equal}; run {lo}..{hi} ({hi - lo + 1} frames); held in run: "
                  f"{sorted(x for x in range(lo, hi + 1) if x in stream.held)}")
            prev_lo, _ = run_of(lo - 1)
            next_lo, next_hi = (hi + 1, run_of(hi + 1)[1])
            for g in range(prev_lo - 2, next_hi + 3):
                if g not in row:
                    continue
                tick, clock, ticks = words(g)
                mark = "<page" if g == f else ""
                runid = "prev" if prev_lo <= g < lo else "PAGE" if lo <= g <= hi else "next" if next_lo <= g <= next_hi else ""
                held = "held" if g in stream.held else ""
                print(f"   frame {g} tick {tick} slot ({clock},{ticks}) state {clock - ticks} {runid} {held} {mark}")


if __name__ == "__main__":
    main()
