"""Isolated-pixel count on actor interior pixels (both horizontal or both vertical neighbours equal each other and not the pixel), capture vs ours."""
import sys
from pathlib import Path
import numpy as np
from stunt_reel.parity_artifacts import RenderStore, read_page, LAYER_FIRST_ACTOR
from stunt_reel.matched_frames import Reference
B = Path(sys.argv[1]); film = sys.argv[2]
base = RenderStore(B / f"base-{film}"); face = RenderStore(B / f"face-{film}")
ref = Reference(Path(sys.argv[3]), base)
g = base.record.geometry; W, R = g.width, g.plane_rows()
by = {f.film_tick: f for f in ref.capture.frames}
P = lambda a: np.frombuffer(bytes(a), np.uint8)[: W * R].astype(int).reshape(R, W)
for t in map(int, sys.argv[4].split(",")):
    f = by[t]; rt = f.render_tick; pb = read_page(base, rt)
    cap = P(ref.matched_frame(f, rt).capture_indices()); ours = P(pb.indices); lay = P(pb.layers); fid = P(read_page(face, rt).indices)
    key = np.where(lay >= LAYER_FIRST_ACTOR, lay * 256 + fid, -1)
    inner = key >= 0
    for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
        inner &= np.roll(np.roll(key, dy, 0), dx, 1) == key
    def iso(a):
        l, r, u, d = np.roll(a, 1, 1), np.roll(a, -1, 1), np.roll(a, 1, 0), np.roll(a, -1, 0)
        return (((l == r) & (a != l)) | ((u == d) & (a != u))) & inner
    print(f"{film} {t} interior {inner.sum()} isolated capture {iso(cap).sum()} ours {iso(ours).sum()}")
