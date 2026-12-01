"""Check the M0 render's expanded fans (`base-v10-`) keep every actor pixel the unexpanded
span-membership render (`base-xc-`) puts inside its polygon's span, and count the base's actor
pixels M0 loses and gains. Run from the repository root.

Usage: expand_check.py <film> <capture frames dir> <ticks>
"""
import sys
sys.path.insert(0, "work/2026-12/1499_edge-coverage")
from coverage import Frames, LAYER_FIRST_ACTOR
import numpy as np
fr = Frames("build/scratch/1499", sys.argv[1], sys.argv[2])
for t in [int(x) for x in sys.argv[3].split(",")]:
    xc, xl = fr.page("base-xc", t); v, vl = fr.page("base-v10", t); b, bl = fr.page("base", t)
    inside = (xl >= LAYER_FIRST_ACTOR) & (xc == 200)
    print(t, "in-span fan px", int(inside.sum()), "lost in v10", int((inside & (vl < LAYER_FIRST_ACTOR)).sum()), "base actor lost in v10", int(((bl>=LAYER_FIRST_ACTOR) & (vl < LAYER_FIRST_ACTOR)).sum()), "gained", int(((bl<LAYER_FIRST_ACTOR) & (vl >= LAYER_FIRST_ACTOR)).sum()))
