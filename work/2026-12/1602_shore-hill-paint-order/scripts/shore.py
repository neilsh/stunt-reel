"""Per column: the last hill row above flat ground, and the flat props on the ground ray before the hill, with walk order (#1602).

Rows assume a projection centred on row 92.5 of the 185-row view and the glTF camera's rotation and yfov.
Usage, from the repository root: mise exec -- uv run python -I <this dir>/shore.py <this dir> <PLAYONE.EXE> <MAP.BIN>
  " <eye x,y,z DOS>" " <target x,y,z DOS>" " <camera quaternion x,y,z,w from export-gltf --film>" <yfov> <film .ALL> <columns>
"""
import sys, math, os, subprocess, numpy as np
sys.path.insert(0, sys.argv[1]); from fullwalk import *; import glb
seg, patches = load(sys.argv[2], sys.argv[3])
img = xref.load(open(sys.argv[2],'rb').read()).data
eye=tuple(map(float,sys.argv[4].split(','))); tgt=tuple(map(float,sys.argv[5].split(',')))
q=list(map(float,sys.argv[6].split(','))); yfov=float(sys.argv[7]); cy=92.5
archive=sys.argv[8]; cols=list(map(int,sys.argv[9].split(',')))
o = full_walk(seg, eye, tgt)
rec = {(frozenset(p.anchors), p.colour): p.index for p in patches}
def anc(k):
    x,y,z = st.image_anchor(img,k); return np.array([-x,-y,z],float)
polys=[]
for i,e in enumerate(o):
    if e['kind'] in('gleaf','coarse'):
        n=e['normal']; f=n[0]*math.floor(eye[0])+n[1]*math.floor(eye[1])+n[2]*math.floor(eye[2])-e['dist']
        if f<0: polys.append((i,e,rec.get((frozenset(e['anchors']),e['colour']&0xFF)),[anc(a) for a in e['anchors']], n[0]==0 and n[2]==0 and e['dist']==0))
def qrot(q,v):
    x,y,z,w=q; u=np.array([x,y,z]); return v+2*np.cross(u,np.cross(u,v)+w*v)
E=np.array([-eye[0],-eye[1],eye[2]]); th=math.tan(yfov/2)
def ray(c,r):
    nx=(c+0.5)/320*2-1; ny=(cy-(r+0.5))/100
    d=qrot(q,np.array([nx*th*1.6, ny*th, -1.0])); return d/np.linalg.norm(d)
def hit(d):
    best=None
    for i,e,rc,vs,fl in polys:
        for k in range(1,len(vs)-1):
            a,b,cc=vs[0],vs[k],vs[k+1]; e1=b-a; e2=cc-a; p=np.cross(d,e2); det=e1@p
            if abs(det)<1e-9: continue
            t_=E-a; u=(t_@p)/det; qq=np.cross(t_,e1); v=(d@qq)/det; t=(e2@qq)/det
            if u>=0 and v>=0 and u+v<=1 and t>0 and (best is None or t<best[0]): best=(float(t),i,rc,fl)
    return best
cache={}
def bounds(obj):
    if obj in cache: return cache[obj]
    os.makedirs('build/scratch/shapes', exist_ok=True); p=f'build/scratch/shapes/{obj:04X}.glb'
    if not os.path.exists(p):
        r=subprocess.run(['target/release/stuntreel','export-gltf','--archive',archive,'--shape',hex(obj),'--out',p],capture_output=True)
        if r.returncode: cache[obj]=None; return None
    j,b=glb.load(p); P=np.concatenate([glb.acc(j,b,pr['attributes']['POSITION']) for m in j['meshes'] for pr in m['primitives']])
    cache[obj]=(P[:,0].min(),P[:,0].max(),P[:,2].min(),P[:,2].max(),float(P[:,1].max()-P[:,1].min())); return cache[obj]
objs=[(i,e) for i,e in enumerate(o) if e['kind']=='object' and e['pos'][1]==0]
for c in cols:
    prev=None
    for r in range(0,185):
        h=hit(ray(c,r))
        if prev and h and not prev[3] and prev[2] is not None and (h[3] or h[0]<prev[0]*0.7):
            hill=prev; break
        if prev and not h and not prev[3]:
            hill=prev; break
        prev=h
    else:
        continue
    d=ray(c,r); dxz=np.array([-d[0],d[2]]); dxz/=np.linalg.norm(dxz)
    found={}
    for t in np.arange(10,min(hill[0],6000),4):
        px,pz=eye[0]+dxz[0]*t, eye[2]+dxz[1]*t
        for i,e in objs:
            x,y,z=e['pos']
            if abs(x-px)>260 or abs(z-pz)>260: continue
            bd=bounds(e['obj'])
            if bd is None or bd[4]>0.1: continue
            lx=-(px-x); lz=pz-z
            if bd[0]<=lx<=bd[1] and bd[2]<=lz<=bd[3]: found[i]=(e['obj'],round(float(t)))
    far=max(found.items(),key=lambda kv:kv[1][1]) if found else None
    s=f'col {c} foot row {r-1}: hill rec {hill[2]} order {hill[1]} dist {hill[0]:.0f}; below: {"flat patch" if (h and h[3]) else "other"}'
    if far: s+=f'; farthest flat prop {far[1][0]:04X} order {far[0]} dist {far[1][1]} -> {"prop later" if far[0]>hill[1] else "hill later"}; all props {sorted((k,"%04X"%v[0]) for k,v in found.items())}'
    print(s)
