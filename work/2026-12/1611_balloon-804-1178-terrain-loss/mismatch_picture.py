"""Capture | ours | our terrain mismatches coloured by which way the capture's region grows, for listed ticks.

Usage: mismatch_picture.py <render store with report.json> <capture frames dir> <tick,tick,...> <out dir>
Red: an edge between ramps where the region above reaches a row lower in the capture; yellow: the
region below reaches a row higher; blue and green: the same on an edge within one ramp; magenta:
any mismatch on a prop or actor pixel. Writes <out dir>/balloon-<tick>-edges.png at twice size.
"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image
sys.path.insert(0, 'work/2026-12/1551_terrain-loss-split')
import terrain_split as ts
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import RenderStore, read_report
W,H,V=320,200,185
d=Path(sys.argv[1]); rep=read_report(d/'report.json'); st=RenderStore(d); ref=Reference(Path(sys.argv[2]),st)
ticks=[int(t) for t in sys.argv[3].split(',')]
for mm in ref.from_report(rep):
    t=mm.film_tick
    if t not in ticks: continue
    cap=np.frombuffer(mm.capture_indices(),np.uint8)[:W*H].reshape(H,W).astype(np.int16)
    cpal=np.array(mm.capture_palette(),np.float32)
    if cpal.max()<=63: cpal=cpal*255/63
    f=st.frame(t)
    o=np.frombuffer(f.indices,np.uint8)[:W*H].reshape(H,W).astype(np.int16)
    l=np.frombuffer(f.layers,'<u2')[:W*H].reshape(H,W)
    opal=np.frombuffer(f.palette,np.uint8).reshape(256,3).astype(np.float32)
    big,small=ts.index_edges(o,l==2)
    img=(opal[o]*0.35).astype(np.uint8)
    terr=(l==2)&(o!=cap)
    up=np.zeros((H,W),bool); dn=np.zeros((H,W),bool)
    up[:-1]=o[1:]==cap[:-1]; dn[1:]=o[:-1]==cap[1:]
    img[terr&dn&~up&big]=[255,0,0]   # patch, region above grows down
    img[terr&up&~dn&big]=[255,255,0] # patch, region below grows up
    img[terr&dn&~up&small]=[0,128,255] # shade, above grows down
    img[terr&up&~dn&small]=[0,255,0]   # shade, below grows up
    img[(l>=3)&(o!=cap)]=[255,0,255]
    capimg=cpal[cap].astype(np.uint8); ourimg=opal[o].astype(np.uint8)
    full=np.concatenate([capimg,ourimg,img],1)[:V]
    Image.fromarray(full).resize((full.shape[1]*2,full.shape[0]*2),Image.NEAREST).save(Path(sys.argv[4]) / f'balloon-{t}-edges.png')
    print(t)
