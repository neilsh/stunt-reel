"""Per column: where a drawn hill polygon gives way to a flat Ground polygon below it, with both walk-order positions (#1602).

Usage, from the repository root: mise exec -- uv run python -I <this dir>/foot.py <this dir> <PLAYONE.EXE> <MAP.BIN>
  " <eye>" " <target>" " <camera quaternion>" <yfov> 92.5 <columns>
"""
import sys, math, numpy as np
sys.path.insert(0, sys.argv[1]); from fullwalk import *
seg, patches = load(sys.argv[2], sys.argv[3])
img = xref.load(open(sys.argv[2],'rb').read()).data
eye=tuple(map(float,sys.argv[4].split(','))); tgt=tuple(map(float,sys.argv[5].split(',')))
q=list(map(float,sys.argv[6].split(','))); yfov=float(sys.argv[7]); cy=float(sys.argv[8])
cols=list(map(int,sys.argv[9].split(',')))
o = full_walk(seg, eye, tgt)
rec = {(frozenset(p.anchors), p.colour): p.index for p in patches}
def anc(k):
    x,y,z = st.image_anchor(img,k); return np.array([-x,-y,z],float)
polys=[]
for i,e in enumerate(o):
    if e['kind'] in('gleaf','coarse'):
        n=e['normal']; f=n[0]*math.floor(eye[0])+n[1]*math.floor(eye[1])+n[2]*math.floor(eye[2])-e['dist']
        if f<0: polys.append((i,e,rec.get((frozenset(e['anchors']),e['colour']&0xFF)),[anc(a) for a in e['anchors']]))
def qrot(q,v):
    x,y,z,w=q; u=np.array([x,y,z]); return v+2*np.cross(u,np.cross(u,v)+w*v)
E=np.array([-eye[0],-eye[1],eye[2]]); th=math.tan(yfov/2)
def hit(c,r):
    nx=(c+0.5)/320*2-1; ny=(cy-(r+0.5))/100
    d=qrot(q,np.array([nx*th*1.6, ny*th, -1.0])); d/=np.linalg.norm(d)
    best=None
    for i,e,rc,vs in polys:
        for k in range(1,len(vs)-1):
            a,b,cc=vs[0],vs[k],vs[k+1]; e1=b-a; e2=cc-a; p=np.cross(d,e2); det=e1@p
            if abs(det)<1e-9: continue
            t_=E-a; u=(t_@p)/det; qq=np.cross(t_,e1); v=(d@qq)/det; t=(e2@qq)/det
            if u>=0 and v>=0 and u+v<=1 and t>0 and (best is None or t<best[0]):
                best=(round(float(t)),i,rc,e['colour']&0xFF,abs(e['normal'][0])+abs(e['normal'][2])==0)
    return best
for c in cols:
    prev=None
    for r in range(0,185):
        h=hit(c,r)
        key=None if h is None else (h[1])
        if prev is not None and h is not None and prev[1]!=h[1] and (not prev[4]) and h[4]:
            print('col',c,'row',r-1,'->',r,'hill(order %d rec %s col %d dist %d)'%(prev[1],prev[2],prev[3],prev[0]),'then flat(order %d rec %s col %d dist %d)'%(h[1],h[2],h[3],h[0]), 'hill later' if prev[1]>h[1] else 'flat later')
        prev=h
