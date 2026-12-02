import sys, glob
import numpy as np
from pathlib import Path
from stunt_reel import references, dataroot
from stunt_reel.bench.planes import RenderTree, load_capture, paired_render_ticks
GREEN=195
bands=[(18,30),(30,50),(50,80),(80,120),(120,185)]
root=dataroot.data_root_flag(None)
with references.open_reference(root,"location") as ref:
    cap=load_capture(ref); pair=paired_render_ticks(ref)
    for st in sorted(glob.glob(sys.argv[1])):
        tree=RenderTree(Path(st)); acc={b:[0,0] for b in bands}
        for ft in sorted(t for t in cap.keys() if 4335<=t<=4478):
            rt=pair.get(ft,ft)
            try: oi=tree.load(rt).idx.astype(int)
            except Exception: continue
            ci=cap[ft].idx.astype(int)
            for b in bands:
                c=ci[b[0]:b[1],:280]; o=oi[b[0]:b[1],:280]
                m=(c!=GREEN)|(o!=GREEN)
                acc[b][0]+=((c==o)&m).sum(); acc[b][1]+=m.sum()
        print(f"{Path(st).name:24s}"+"  ".join(f"{b[0]}-{b[1]}:{acc[b][0]/acc[b][1]:.3f}" for b in bands))
