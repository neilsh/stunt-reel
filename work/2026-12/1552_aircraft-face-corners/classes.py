"""The actor mismatch classes of #1497 and #1499 on one store set (#1552).

Usage: classes.py <stores dir>/<tag> <captures dir>

For each of the ten frames: actor pixels, mismatches, ramp phase (face median 0), shade-index
choice (median not 0), other colour group, and #1499's silhouette split of the other group
(over, under, crease, crease with another actor, unexplained). Stores are render.sh's.
"""
import sys
from collections import Counter
from pathlib import Path

import numpy as np

import importlib.util  # noqa: E402

_spec = importlib.util.spec_from_file_location("coverage1499", Path(__file__).resolve().parent.parent / "1499_edge-coverage" / "coverage.py")
_cov = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_cov)
group, sets = _cov.group, _cov.sets
from stunt_reel.matched_frames import Reference  # noqa: E402
from stunt_reel.parity_artifacts import LAYER_FIRST_ACTOR, RenderStore, read_page  # noqa: E402

TICKS = {"bomb": [958, 1277, 1585, 1904, 2850, 3158], "location": [134, 1233], "land": [12], "intro": [1002]}


class Film:
    """One film's stores under `<tag>/<film>/<panel>` and its capture."""

    def __init__(self, tagdir, film, capdir):
        self.dir = Path(tagdir) / film
        self.base = RenderStore(self.dir / "base")
        self.ref = Reference(Path(capdir) / f"vault-{film}" / "frames", self.base)
        g = self.base.record.geometry
        self.W, self.R = g.width, g.plane_rows()
        self.by = {f.film_tick: f for f in self.ref.capture.frames}

    def plane(self, a):
        return np.frombuffer(bytes(a), np.uint8)[: self.W * self.R].astype(int).reshape(self.R, self.W)

    def page(self, panel, tick):
        f = self.by[tick]
        p = read_page(RenderStore(self.dir / panel), f.render_tick)
        return self.plane(p.indices), self.plane(p.layers)

    def capture(self, tick):
        f = self.by[tick]
        return self.plane(self.ref.matched_frame(f, f.render_tick).capture_indices())


def classes(ours, lay, fid, cap):
    """Boolean masks of each class over the actor (and `under` beside it)."""
    act = lay >= LAYER_FIRST_ACTOR
    key = np.where(act, lay * 256 + fid, -1)
    same = group(cap) == group(ours)
    k = np.zeros_like(cap)
    for kk in np.unique(key[act]):
        m = act & (key == kk) & same
        if m.any():
            k[key == kk] = int(np.median((cap - ours)[m]))
    mm = act & (cap != ours)
    s = sets(ours, lay, fid, cap)
    out = {"actor": act, "mismatch": mm, "ramp phase": mm & same & (k == 0),
           "shade choice": mm & same & (k != 0), "other group": mm & ~same}
    out.update({n: s[n] for n in ("over", "under", "crease", "crease_other", "unexplained")})
    out["ramp phase d1"] = out["ramp phase"] & (np.abs(cap - ours) == 1)
    return out


def main(tagdir, capdir):
    tot = Counter()
    for film, ticks in TICKS.items():
        fm = Film(tagdir, film, capdir)
        for t in ticks:
            ours, lay = fm.page("base", t)
            fid, _ = fm.page("face", t)
            c = {n: int(m.sum()) for n, m in classes(ours, lay, fid, fm.capture(t)).items()}
            tot.update(c)
            print(film, t, c)
    print("TOTAL", dict(tot))


if __name__ == "__main__":
    main(*sys.argv[1:3])
