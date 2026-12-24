"""Picture the frame each film's span clip changes most (#1664).

Usage: films.py <tree> <captures dir> <out dir> <film>...

`<tree>/<film>/clip0` and `clip1` are a whole film's parity renders before and after the clip
(`base` is `clip0`). For each film, the matched frame with the most pixels whose index changed
is drawn as capture, before and after, cropped to the changed pixels twelve pixels wider each
way, four times, through the capture's palette, as `<film>-<tick>-walked-face-clip.png`.
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "1552_aircraft-face-corners"))
from classes import Film  # noqa: E402
from stunt_reel.parity_probe import write_png  # noqa: E402

SCALE, PAD, GAP = 4, 12, 2


def main(tree, capdir, out, films):
    out = Path(out)
    for film in films:
        fm = Film(tree, film, capdir)
        best = None
        for tick in sorted(fm.by):
            try:
                a, _ = fm.page("clip0", tick)
                b, _ = fm.page("clip1", tick)
            except Exception:  # noqa: BLE001 - a tick the render did not draw
                continue
            n = int((a != b).sum())
            if best is None or n > best[0]:
                best = (n, tick, a, b)
        n, tick, before, after = best
        f = fm.by[tick]
        palette = np.array(fm.ref.matched_frame(f, f.render_tick).capture_palette(), np.uint8)
        cap = fm.capture(tick)
        ys, xs = np.nonzero(before != after)
        y0, y1 = max(ys.min() - PAD, 0), min(ys.max() + PAD + 1, cap.shape[0])
        x0, x1 = max(xs.min() - PAD, 0), min(xs.max() + PAD + 1, cap.shape[1])
        panels = [palette[p[y0:y1, x0:x1]].repeat(SCALE, 0).repeat(SCALE, 1) for p in (cap, before, after)]
        gap = np.full((panels[0].shape[0], GAP * SCALE, 3), 255, np.uint8)
        img = np.concatenate([panels[0], gap, panels[1], gap, panels[2]], axis=1)
        write_png(out / f"{film}-{tick}-walked-face-clip.png", img.shape[1], [r.tobytes() for r in img])
        print(film, tick, n, "pixels changed", (x0, y0, x1, y1))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:])
