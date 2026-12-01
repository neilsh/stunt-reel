"""Per tick: actor pixels, mismatches by |capture - ours| (1, 2, 3+), and the signed ±1/±2 split."""
import sys
from pathlib import Path
import numpy as np
from stunt_reel.parity_artifacts import RenderStore, read_page, LAYER_FIRST_ACTOR
from stunt_reel.matched_frames import Reference

store = RenderStore(Path(sys.argv[1]))
ref = Reference(Path(sys.argv[2]), store)
g = store.record.geometry
W, R = g.width, g.plane_rows()
by = {f.film_tick: f for f in ref.capture.frames}
for t in map(int, sys.argv[3].split(",")):
    f = by[t]
    page = read_page(store, f.render_tick)
    cap = np.frombuffer(ref.matched_frame(f, f.render_tick).capture_indices(), np.uint8)[: W * R].astype(int)
    ours = np.frombuffer(bytes(page.indices), np.uint8)[: W * R].astype(int)
    lay = np.frombuffer(bytes(page.layers), np.uint8)[: W * R]
    act = lay >= LAYER_FIRST_ACTOR
    d = (cap - ours)[act]
    mm = d != 0
    a = np.abs(d)
    print(f"{t:5d} actor {act.sum():5d} mism {mm.sum():5d} |d|=1 {(a==1).sum():4d} (+1 {(d==1).sum()}, -1 {(d==-1).sum()}) |d|=2 {(a==2).sum():4d} (+2 {(d==2).sum()}, -2 {(d==-2).sum()}) |d|>=3 {(a>=3).sum():4d}")
