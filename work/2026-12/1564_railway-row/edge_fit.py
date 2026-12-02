import sys, glob
import numpy as np
from pathlib import Path
from stunt_reel import references, dataroot
from stunt_reel.bench.planes import RenderTree, load_capture, paired_render_ticks
sys.path.insert(0,"build/scratch")
GREEN=195; BAL=11
def fit(idx):
    out={}
    for side in ("L","R"):
        ys=[];xs=[]
        for y in range(30,185):
            row=idx[y]; cols=np.nonzero(row==BAL)[0]
            if len(cols)==0: continue
            x=cols[0] if side=="L" else cols[-1]
            if side=="L" and x>0 and row[x-1]==GREEN: ys.append(y); xs.append(x-0.5)
            if side=="R" and x<319 and row[x+1]==GREEN: ys.append(y); xs.append(x+0.5)
        b,a=np.polyfit(ys,xs,1); out[side]=(a,b)
    (aL,bL),(aR,bR)=out["L"],out["R"]
    yv=(aR-aL)/(bL-bR); return bL,bR,yv
stores=sorted(glob.glob(sys.argv[1]))
root=dataroot.data_root_flag(None)
with references.open_reference(root,"location") as ref:
    cap=load_capture(ref); pair=paired_render_ticks(ref)
    for st in stores:
        tree=RenderTree(Path(st)); agree=[];track=[];rl=[];rr=[];dv=[]
        for ft in sorted(t for t in cap.keys() if 4335<=t<=4478):
            rt=pair.get(ft,ft)
            try: oi=tree.load(rt).idx.astype(int)
            except Exception: continue
            ci=cap[ft].idx.astype(int)
            agree.append((ci[:185]==oi[:185]).mean())
            m=((ci[20:185]!=GREEN)|(oi[20:185]!=GREEN))
            track.append((ci[20:185]==oi[20:185])[m].mean())
            c=fit(ci); o=fit(oi); rl.append(o[0]/c[0]); rr.append(o[1]/c[1]); dv.append(o[2]-c[2])
        print(f"{Path(st).name:28s} n{len(agree)} idx {np.mean(agree):.4f} track {np.mean(track):.4f} slopeL {np.mean(rl):.4f} slopeR {np.mean(rr):.4f} dVP {np.mean(dv):+.2f}")
