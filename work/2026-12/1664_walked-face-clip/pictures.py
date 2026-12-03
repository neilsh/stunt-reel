"""Draw capture, before and after crops of the paired frames' aircraft (#1664).

Usage: pictures.py <stores dir>/<tag> <captures dir> <out dir>

For each paired frame: the capture, the `clip0` store (before the clip) and the `clip1` store
(after), cropped to the actors' box six pixels wider each way, scaled four times, side by side,
all through the capture's palette, as `<film>-<tick>-walked-face-clip.png`.
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "1552_aircraft-face-corners"))
from classes import Film  # noqa: E402
from stunt_reel.parity_artifacts import LAYER_FIRST_ACTOR  # noqa: E402
from stunt_reel.parity_probe import write_png  # noqa: E402

FRAMES = {"bomb": [1277, 2850], "location": [1233], "land": [12]}
SCALE, PAD, GAP = 4, 6, 2


def main(tagdir, capdir, out):
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    for film, ticks in FRAMES.items():
        fm = Film(tagdir, film, capdir)
        for tick in ticks:
            f = fm.by[tick]
            palette = np.array(fm.ref.matched_frame(f, f.render_tick).capture_palette(), np.uint8)
            cap = fm.capture(tick)
            before, lb = fm.page("clip0", tick)
            after, la = fm.page("clip1", tick)
            ys, xs = np.nonzero((lb >= LAYER_FIRST_ACTOR) | (la >= LAYER_FIRST_ACTOR))
            y0, y1 = max(ys.min() - PAD, 0), min(ys.max() + PAD + 1, cap.shape[0])
            x0, x1 = max(xs.min() - PAD, 0), min(xs.max() + PAD + 1, cap.shape[1])
            panels = [palette[p[y0:y1, x0:x1]].repeat(SCALE, 0).repeat(SCALE, 1) for p in (cap, before, after)]
            gap = np.full((panels[0].shape[0], GAP * SCALE, 3), 255, np.uint8)
            img = np.concatenate([panels[0], gap, panels[1], gap, panels[2]], axis=1)
            write_png(out / f"{film}-{tick}-walked-face-clip.png", img.shape[1], [r.tobytes() for r in img])
            print(film, tick, (x0, y0, x1, y1))


if __name__ == "__main__":
    main(*sys.argv[1:4])
