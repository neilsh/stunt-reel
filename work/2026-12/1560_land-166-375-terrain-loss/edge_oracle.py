"""Terrain loss removed by pasting the capture's indices into ours near one kind of edge."""
import sys, numpy as np
from collections import Counter
from pathlib import Path
sys.path.insert(0,'work/2026-12/1551_terrain-loss-split')
import terrain_split as ts
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import RenderStore, read_report
W,H,V=320,200,185
d=Path(sys.argv[1]); lo,hi=int(sys.argv[2]),int(sys.argv[3])
rep=read_report(d/'report.json'); st=RenderStore(d); ref=Reference(Path(sys.argv[4]),st)
def sky(a): return (a>=224)&(a<=239)
def tloss(cap,cpal,o,opal,l,overlay):
    cap_sky=sky(cap)
    terr=((l==2)&~cap_sky)[ts.ROWMAP]
    wins=ts.windows(ts.lum(cap,cpal)[ts.ROWMAP],ts.lum(o,opal)[ts.ROWMAP],overlay[ts.ROWMAP])
    tot=0.0
    for x,y,s in wins:
        tot+=(1-s)*terr[y:y+11,x:x+11].sum()/121
    return tot/len(wins)
def band(rowsets,r):
    m=np.zeros((H,W),bool)
    for x,ys in rowsets:
        for y in ys:
            m[max(0,y-r):min(V,y+r+1),x]=True
    return m
KINDS=['ground-top','skyline','actor','prop','rest']
tot=Counter(); out=[]
for mm in ref.from_report(rep):
    t=mm.film_tick
    if not lo<=t<=hi: continue
    cap=np.frombuffer(mm.capture_indices(),np.uint8)[:W*H].reshape(H,W)
    cpal=np.array(mm.capture_palette(),np.float32)
    if cpal.max()<=63: cpal=cpal*255/63
    f=st.frame(t)
    o=np.frombuffer(f.indices,np.uint8)[:W*H].reshape(H,W)
    l=np.frombuffer(f.layers,'<u2')[:W*H].reshape(H,W)
    opal=np.frombuffer(f.palette,np.uint8).reshape(256,3).astype(np.float32)
    overlay=np.zeros((H,W),bool); overlay[185:]=True
    if not st.credits(t): overlay|=cap==255
    sel=(l[120:V]==2); g=Counter(o[120:V][sel].tolist()).most_common(1)[0][0]
    gt=[];sk=[]
    for x in range(W):
        ys=[]
        for a in (cap,o):
            w=np.where(a[:V,x]==g)[0]
            if len(w): ys.append(int(w[0]))
        gt.append((x,ys))
        ys=[]
        for a in (cap,o):
            w=np.where(~sky(a[:V,x])&(a[:V,x]!=208))[0]
            if len(w): ys.append(int(w[0]))
        sk.append((x,ys))
    near_actor=ts.dilate(l>=16); near_prop=ts.dilate(l==3)
    masks={'ground-top':band(gt,1)&~near_actor&~near_prop,'skyline':band(sk,1)&~near_actor&~near_prop,'actor':near_actor,'prop':near_prop&~near_actor}
    masks['rest']=~(masks['ground-top']|masks['skyline']|masks['actor']|masks['prop'])
    base=tloss(cap,cpal,o,opal,l,overlay)
    row=[t,base]
    tot['base']+=base
    for k in KINDS:
        o2=o.copy(); o2[masks[k]]=cap[masks[k]]
        dl=base-tloss(cap,cpal,o2,opal,l,overlay)
        tot[k]+=dl; row.append(dl)
    o2=o.copy(); m=masks['ground-top']|masks['skyline']; o2[m]=cap[m]
    dl=base-tloss(cap,cpal,o2,opal,l,overlay); tot['gt+sky']+=dl; row.append(dl)
    out.append(row)
    print(t,f"base {base:.5f} "+' '.join(f"{k} {v/base*100:4.0f}%" for k,v in zip(KINDS+['gt+sky'],row[2:])))
b=tot['base']
print('RUN', ' '.join(f"{k} {tot[k]/b*100:.1f}%" for k in KINDS+['gt+sky']), f"base sum {b:.4f}")
