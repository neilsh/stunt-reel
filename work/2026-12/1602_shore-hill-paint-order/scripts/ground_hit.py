"""Where the ray through a pixel centre meets the ground plane y = 0 (#1602); rows as in shore.py, centred on row 92.5.

Usage: mise exec -- uv run python -I <this file> " <eye>" " <camera quaternion>" <yfov> 92.5 <columns> <rows>
"""
import sys, math, numpy as np
eye=tuple(map(float,sys.argv[1].split(','))); q=list(map(float,sys.argv[2].split(','))); yfov=float(sys.argv[3]); cy=float(sys.argv[4])
def qrot(q,v):
    x,y,z,w=q; u=np.array([x,y,z]); return v+2*np.cross(u,np.cross(u,v)+w*v)
E=np.array([-eye[0],-eye[1],eye[2]]); th=math.tan(yfov/2)
for c in map(int,sys.argv[5].split(',')):
  for r in map(float,sys.argv[6].split(',')):
    nx=(c+0.5)/320*2-1; ny=(cy-(r+0.5))/100
    d=qrot(q,np.array([nx*th*1.6, ny*th, -1.0]))
    if d[1]>=0: print(c,r,'sky'); continue
    t=-E[1]/d[1]; P=E+t*d; print(c,r,'DOS x %.1f z %.1f dist %.0f'%(-P[0],P[2],t))
