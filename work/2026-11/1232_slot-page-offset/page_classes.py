"""Classify each pinned page by its log row's slot words against the row before it.

Usage: uv run python page_classes.py <data root> [film ...]

The video log of the same build and archive has one row per emulated frame; a page's row is
its emu_frame. Classes, with (c, k) the page row's words and c' the previous row's slot_clock:
  stale     the row repeats the previous row's words (no slot pass ran between the two reads)
  one       c - k == c' (one pass ran between the reads, the case ADR 0057 models)
  extra     c - k > c' (more than one pass ran between the reads)
  other     anything else
Also checks the page's own words equal its log row's, and that the stream picture at the page's
frame equals the page on rows 0..184. Writes page-classes-<film>.csv beside this script.
"""

from __future__ import annotations

import csv
import json
import sys
from collections import Counter
from pathlib import Path

import numpy as np

from stunt_reel.parity_artifacts import load_video_capture
from stunt_reel.video_check import load_stream

ROWS = 185
HERE = Path(__file__).parent


def classify(prev: tuple[int, int], cur: tuple[int, int]) -> str:
    if cur == prev:
        return "stale"
    if cur[0] - cur[1] == prev[0]:
        return "one"
    if cur[0] - cur[1] > prev[0]:
        return "extra"
    return "other"


def main() -> None:
    root = Path(sys.argv[1])
    films = sys.argv[2:] or ["location", "intro"]
    for film in films:
        vdir = root / "captures-video" / f"vault-{film}"
        log = load_video_capture(vdir).log
        row = {f: i for i, f in enumerate(log.frame)}
        stream = load_stream(vdir)
        frames_dir = root / "captures" / f"vault-{film}" / "frames"
        meta = json.loads((frames_dir / "meta.json").read_text(encoding="utf-8"))
        rows_out = []
        words_equal = picture_equal = 0
        for page in meta["frames"]:
            f = page["emu_frame"]
            i = row.get(f)
            if i is None or i == 0 or page.get("slot_clock") is None:
                continue
            cur = (log.slot_clock[i], log.slot_ticks[i])
            prev = (log.slot_clock[i - 1], log.slot_ticks[i - 1])
            words_equal += cur == (page["slot_clock"], page["slot_ticks"])
            idx = np.fromfile(frames_dir / page["frame_file"], dtype=np.uint8).reshape(200, 320)
            picture_equal += f in stream.pictures and np.array_equal(idx[:ROWS], stream.pictures[f][:ROWS])
            cls = classify(prev, cur)
            adr = cur[0] - cur[1] + 1  # ADR 0057 render_tick
            prev_rule = prev[0] + 1  # the previous row's pass's clock, keyed +1
            rows_out.append(
                {
                    "film_tick": page["film_tick"],
                    "emu_frame": f,
                    "slot_clock": cur[0],
                    "slot_ticks": cur[1],
                    "prev_clock": prev[0],
                    "prev_ticks": prev[1],
                    "class": cls,
                    "adr_render_tick": adr,
                    "prev_row_render_tick": prev_rule,
                }
            )
        out = HERE / f"page-classes-{film}.csv"
        with out.open("w", newline="", encoding="utf-8") as fh:
            w = csv.DictWriter(fh, fieldnames=list(rows_out[0]))
            w.writeheader()
            w.writerows(rows_out)
        n = len(rows_out)
        print(f"{film}: {n} pages with a previous log row; words equal the log row's on {words_equal}, "
              f"stream picture equal on {picture_equal}")
        print(f"  classes {sorted(Counter(r['class'] for r in rows_out).items())}")
        diff = Counter(r["prev_row_render_tick"] - r["adr_render_tick"] for r in rows_out)
        print(f"  previous-row rule minus ADR 0057 render_tick: {sorted(diff.items())}")
        log_cls = Counter(
            classify((log.slot_clock[i - 1], log.slot_ticks[i - 1]), (log.slot_clock[i], log.slot_ticks[i]))
            for i in range(1, len(log.frame))
            if log.film_tick[i] > 0
        )
        print(f"  every log row with film_tick > 0: {sorted(log_cls.items())}")


if __name__ == "__main__":
    main()
