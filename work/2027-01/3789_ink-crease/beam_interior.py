import numpy as np
from PIL import Image
R="build/scratch/ink"
L=lambda l:np.asarray(Image.open(f"{R}/{l}/twars2-t/cel/3521.png").convert("RGB")).astype(int)
off=L("noink")
blue=(off[:,:,2]>150)&(off[:,:,2]>off[:,:,0]+30)
inner=blue.copy()
for dy in (-1,0,1):
  for dx in (-1,0,1):
    inner&=np.roll(np.roll(blue,dy,0),dx,1)
for l in ["base","c030","c040","c050","c060"]:
    d=(off-L(l)).sum(2); v=d[inner]
    print(l,"inked",(v>6).sum(),"clear(>20)",(v>20).sum(),"max",v.max())
