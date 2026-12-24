"""Score every new stream picture of a film against the render at offsets from its ADR 0057 tick.

Usage: uv run python stream_curves.py <data root> <film> <render store> [lo-hi ...]

A row is scored when its stream picture differs from the previous row's on rows 0..178 (a run
start, where the frame captures keep their pages), it is not held, and it is not within the
palette lag window. Each is scored (luma SSIM, the parity windows, rows 0..184) against the
render at render_tick + d for d in -3..+5, render_tick = slot_clock - slot_ticks + 1 (ADR 0057).
Its class is page_classes.classify of the row's words against the previous row's.

Writes stream-curves-<film>.csv.gz beside this script (one line per scored row) and prints, per
class, the rows, the best-offset histogram and the mean SSIM at each offset; with lo-hi frame
windows, prints each window's rows too.
"""

from __future__ import annotations

import csv
import gzip
import statistics
import sys
from collections import Counter
from pathlib import Path

import numpy as np

from stunt_reel.bench.ssim import render_luma, window_ssim
from stunt_reel.parity_artifacts import RenderStore, load_video_capture
from stunt_reel.video_check import _lag_window, _render_luma, load_stream, working_palette

sys.path.insert(0, str(Path(__file__).parent))
from page_classes import classify  # noqa: E402

ROWS = (0, 184)
#: Rows a new picture is detected on: the 3D view above the HUD timer (rows 179..183).
CHANGE_ROWS = 179
OFFSETS = range(-3, 6)
HERE = Path(__file__).parent


def main() -> None:
    root, film, store_dir = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
    windows = [tuple(int(x) for x in w.split("-")) for w in sys.argv[4:]]
    vdir = root / "captures-video" / f"vault-{film}"
    cap = load_video_capture(vdir)
    log = cap.log
    stream = load_stream(vdir)
    store = RenderStore(store_dir)
    lag = _lag_window(cap)
    lo, hi = ROWS[0], ROWS[1] + 1
    out_rows = []
    cache: dict[int, np.ndarray] = {}

    def rl(tick: int) -> np.ndarray:
        if tick not in cache:
            cache[tick] = _render_luma(store, tick, ROWS)
            if len(cache) > 64:
                cache.pop(next(iter(cache)))
        return cache[tick]

    for i in range(1, len(log.frame)):
        f, g = log.frame[i], log.frame[i - 1]
        if log.film_tick[i] <= 0 or f in stream.held or i in lag:
            continue
        if f not in stream.pictures or g not in stream.pictures:
            continue
        pic = stream.pictures[f][lo:hi]
        if np.array_equal(pic[:CHANGE_ROWS], stream.pictures[g][:CHANGE_ROWS]):
            continue
        cur = (log.slot_clock[i], log.slot_ticks[i])
        prev = (log.slot_clock[i - 1], log.slot_ticks[i - 1])
        if cur[1] > cur[0]:
            continue
        rt = cur[0] - cur[1] + 1
        luma = render_luma(working_palette(cap.palettes, f)[pic])
        scores = {}
        for d in OFFSETS:
            if store.holds(rt + d):
                scores[d] = float(window_ssim(luma, rl(rt + d)).mean())
        if len(scores) != len(OFFSETS):
            continue
        best = max(scores, key=lambda d: (round(scores[d], 6), -abs(d)))
        out_rows.append(
            {
                "frame": f,
                "film_tick": log.film_tick[i],
                "slot_clock": cur[0],
                "slot_ticks": cur[1],
                "prev_clock": prev[0],
                "prev_ticks": prev[1],
                "class": classify(prev, cur),
                "render_tick": rt,
                "best": best,
                **{f"s{d:+d}": round(scores[d], 5) for d in OFFSETS},
            }
        )
    out = HERE / f"stream-curves-{film}.csv.gz"
    with gzip.open(out, "wt", newline="", encoding="utf-8") as fh:
        w = csv.DictWriter(fh, fieldnames=list(out_rows[0]))
        w.writeheader()
        w.writerows(out_rows)
    print(f"{film}: {len(out_rows)} run-start rows scored; render {store_dir}")
    for cls in ("one", "extra", "stale", "other"):
        sub = [r for r in out_rows if r["class"] == cls]
        if not sub:
            continue
        means = {d: statistics.fmean(r[f"s{d:+d}"] for r in sub) for d in OFFSETS}
        print(f"  {cls}: {len(sub)} rows; best offset {sorted(Counter(r['best'] for r in sub).items())}")
        print("    mean SSIM " + " ".join(f"{d:+d}:{means[d]:.4f}" for d in OFFSETS))
    rules = {
        "ADR 0057": lambda r: 0,
        "stale rows at slot_clock": lambda r: r["slot_ticks"] if r["class"] == "stale" else 0,
        "previous row's slot_clock": lambda r: r["prev_clock"] + 1 - r["render_tick"],
    }
    for cls in ("stale", "one", "extra", "all"):
        sub = [r for r in out_rows if cls in ("all", r["class"])]
        for k in sorted({r["slot_ticks"] for r in sub}):
            part = [r for r in sub if r["slot_ticks"] == k]
            print(f"  {cls} slot_ticks {k}: {len(part)} rows, best offset "
                  f"{sorted(Counter(r['best'] for r in part).items())}")
        for name, rule in rules.items():
            vals = [r.get(f"s{rule(r):+d}") for r in sub]
            vals = [v for v in vals if v is not None]
            print(f"  {cls}: rule {name!r} mean SSIM {statistics.fmean(vals):.5f} over {len(vals)} of {len(sub)} rows")
    for r in out_rows:
        if r["class"] == "stale" and r["slot_ticks"] > 0:
            curve = " ".join(f"{r[f's{d:+d}']:.3f}" for d in OFFSETS)
            print(f"  stale k>0: {r['frame']} tick {r['film_tick']} ({r['slot_clock']},{r['slot_ticks']}) "
                  f"best {r['best']:+d} | {curve}")
    for a, b in windows:
        print(f"  window frames {a}..{b}:")
        for r in out_rows:
            if a <= r["frame"] <= b:
                curve = " ".join(f"{r[f's{d:+d}']:.3f}" for d in OFFSETS)
                print(f"    {r['frame']} tick {r['film_tick']} ({r['slot_clock']},{r['slot_ticks']}) "
                      f"prev ({r['prev_clock']},{r['prev_ticks']}) {r['class']:5} rt {r['render_tick']} "
                      f"best {r['best']:+d} | {curve}")


if __name__ == "__main__":
    main()
