"""Our screen corners of one actor face at each rendered tick, read from the DBG_CORNER renders.

Args: <stores dir> <capture frames dir> <ordinal> [corners]. Stores under <stores dir>: base, face
(DBG_VWEIGHT=face: each polygon draws its ordinal + 1) and c<k><x|y> (DBG_CORNER=<k><x|y>: each
walked polygon draws corner k's column or row). Prints, per stored tick, the face's pixel count
and its corners as the modal value over the face's pixels, then each capture frame in the stored
span with the render tick it is paired with (meta.json's slot words, ADR 0057).
"""
import sys
from collections import Counter
from pathlib import Path
import numpy as np
from stunt_reel.parity_artifacts import RenderStore, read_page, LAYER_FIRST_ACTOR
from stunt_reel.matched_frames import Reference

B = Path(sys.argv[1])
ordinal = int(sys.argv[3]) if len(sys.argv) > 3 else 13
n = int(sys.argv[4]) if len(sys.argv) > 4 else 4
base = RenderStore(B / "base"); face = RenderStore(B / "face")
cs = {(k, a): RenderStore(B / f"c{k}{a}") for k in range(n) for a in "xy"}
g = base.record.geometry; W, R = g.width, g.plane_rows()
P = lambda a: np.frombuffer(bytes(a), np.uint8)[: W * R].astype(int).reshape(R, W)


def face_mask(t):
    pb = read_page(base, t)
    lay = P(pb.layers); fid = P(read_page(face, t).indices)
    m = (lay >= LAYER_FIRST_ACTOR) & (fid == ordinal + 1)
    if m.any():  # the hero: the actor layer holding most of the face's pixels
        top = Counter(lay[m].tolist()).most_common(1)[0][0]
        m &= lay == top
    return m


def corners(t):
    m = face_mask(t)
    if not m.any():
        return 0, None
    out = []
    for k in range(n):
        xy = []
        for a in "xy":
            v = P(read_page(cs[(k, a)], t).indices)[m]
            xy.append(Counter(v.tolist()).most_common(1)[0][0])
        out.append(tuple(xy))
    return int(m.sum()), out


if __name__ == "__main__":
    capdir = Path(sys.argv[2])
    for t in base.ticks():
        px, c = corners(t)
        print(f"OURS tick {t} px {px} " + (" ".join(f"({x},{y})" for x, y in c) if c else "-"))
    ref = Reference(capdir, base)
    lo, hi = min(base.ticks()), max(base.ticks())
    for f in ref.capture.frames:
        if any(abs(f.render_tick - t) <= 1 for t in base.ticks()):
            print(f"CAPTURE film_tick {f.film_tick} render_tick {f.render_tick} held {base.holds(f.render_tick)}")
