"""Per top shape: split its disagreeing pixels into near-miss (capture's index within 1 px in ours) and real, and the near-miss direction."""
import json,sys,collections
import numpy as np
from compression import zstd
from pathlib import Path
from stunt_reel import references, parity_layout
from stunt_reel.bench.planes import RenderTree, load_capture, paired_render_ticks
from stunt_reel.dataroot import REPO_ROOT
film=sys.argv[1]; shapes=[int(s) for s in sys.argv[2].split(',')]; nframes=int(sys.argv[3]) if len(sys.argv)>3 else 12
rdir=REPO_ROOT/parity_layout.render_dir(film)
rj=json.loads((rdir/"render.json").read_text())
ticks=[t["tick"] for t in rj["ticks"]]
raw=(rdir/"shapes.zst").read_bytes()
chunks=rj["planes"]["shapes.zst"]["chunks"]; ich=rj["chunks"]
pos={}; k=0
for c,ic in zip(chunks,ich):
    for j in range(ic["ticks"]): pos[ticks[k]]=(c,j); k+=1
cache={}
def shape_plane(t):
    c,j=pos[t]
    key=c["offset"]
    if key not in cache:
        cache.clear()
        d=zstd.decompress(raw[c["offset"]:c["offset"]+c["length"]])
        cache[key]=np.frombuffer(d,dtype="<u2")
    return cache[key][j*64000:(j+1)*64000].reshape(200,320).astype(int)-1
loss=collections.defaultdict(dict)
for l in open(f"build/scratch/dump-{film}.csv"):
    t,sc,w,ss,v=l.strip().split(',')
    if sc=="true": loss[int(w)][int(t)]=float(v)
tree=RenderTree(rdir)
from stunt_reel import dataroot
root=dataroot.data_root_flag(None)
with references.open_reference(root, film) as ref:
    cap=load_capture(ref); pair=paired_render_ticks(ref)
    for s in shapes:
        worst=sorted(loss[s],key=lambda t:-loss[s][t])[:nframes]
        tot=collections.Counter(); dirs=collections.Counter()
        for ft in worst:
            rt=pair.get(ft,ft)
            pl=tree.load(rt); sp=shape_plane(rt)
            ci=cap[ft].idx.astype(int); oi=pl.idx.astype(int)
            H=185
            m=(sp[:H]==s)
            m[:2]=m[-2:]=False; m[:,:2]=m[:,-2:]=False
            diff=m&(ci[:H]!=oi[:H])
            tot["own"]+=m.sum(); tot["diff"]+=diff.sum()
            ys,xs=np.nonzero(diff)
            for y,x in zip(ys,xs):
                c=ci[y,x]
                nb={(dx,dy) for dx,dy in ((0,-1),(0,1),(-1,0),(1,0),(-1,-1),(-1,1),(1,-1),(1,1)) if oi[y+dy,x+dx]==c}
                if not nb: tot["real"]+=1; continue
                tot["near"]+=1
                # capture content offset relative to ours is (-dx,-dy) for a matching neighbour (dx,dy)
                L=(1,0) in nb; R=(-1,0) in nb   # ours at x+1 matches -> capture's edge a column left
                U=(0,1) in nb; D=(0,-1) in nb
                if L and R: dirs["col tie"]+=1
                elif L: dirs["cap col left"]+=1; dirs["cap col toward centre" if x>=160 else "cap col away"]+=1
                elif R: dirs["cap col right"]+=1; dirs["cap col toward centre" if x<160 else "cap col away"]+=1
                if U and D: dirs["row tie"]+=1
                elif U: dirs["cap row up"]+=1; dirs["cap row toward centre" if y>=92 else "cap row away"]+=1
                elif D: dirs["cap row down"]+=1; dirs["cap row toward centre" if y<92 else "cap row away"]+=1
        own=tot["own"]
        print(f"{film} {s}: {len(worst)} worst frames {min(worst)}..{max(worst)}, own px {own}, differ {tot['diff']/own:.1%}, of them near-miss {tot['near']/max(1,tot['diff']):.0%}; "
              f"rows toward:away {dirs['cap row toward centre']}:{dirs['cap row away']}, cols toward:away {dirs['cap col toward centre']}:{dirs['cap col away']}, right:left {dirs['cap col right']}:{dirs['cap col left']}, down:up {dirs['cap row down']}:{dirs['cap row up']}, ties col {dirs['col tie']} row {dirs['row tie']}")
