"""Index agreement of each cut-adjacent captured page with our render at offsets -3..+3.

Usage: mise exec -- uv run python -I work/2026-12/1624_camera-cut-tick/cut_pages.py
       FILM:TICK:STORE [...]

STORE is a render store holding the ticks around TICK (from `mise run frame`).
Prints the page's slot words, the render tick ADR 0057 pairs it with, and the
fraction of viewport pixels whose palette index matches at each offset.
"""

from __future__ import annotations

import sys
from pathlib import Path

import numpy as np

from stunt_reel import dataroot
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import ArtifactError, RenderStore, read_page


def main(argv: list[str]) -> int:
    for spec in argv:
        film, tick_s, store_dir = spec.split(":", 2)
        tick = int(tick_s)
        store = RenderStore(Path(store_dir))
        geometry = store.record.geometry
        rows = geometry.viewport_rows * geometry.width
        reference = Reference(dataroot.data_root() / "captures" / f"vault-{film}" / "frames", store)
        frame = next(f for f in reference.capture.frames if f.film_tick == tick)
        capture = np.frombuffer(
            reference.matched_frame(frame, frame.render_tick).capture_indices(), np.uint8
        )[:rows]
        cells = []
        for k in range(-3, 4):
            try:
                page = read_page(store, frame.render_tick + k)
            except ArtifactError:
                continue
            ours = np.frombuffer(page.indices, np.uint8)[:rows]
            cells.append(f"{k:+d}:{(ours == capture).mean():.3f}")
        print(
            f"{film} {tick} clock {frame.slot_clock} ticks {frame.slot_ticks} "
            f"render {frame.render_tick} | " + " ".join(cells)
        )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
