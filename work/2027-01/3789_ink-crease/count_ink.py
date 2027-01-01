from pathlib import Path
from PIL import Image, ImageChops
import numpy as np
R=Path("build/scratch/ink")
labs=["base","c030","c040","c050","c060"]
def load(p): return np.asarray(Image.open(p).convert("RGB")).astype(int)
for f in sorted((R/"noink").glob("*/cel/*.png")):
    n=f.parts[-3]; t=f.stem
    off=load(f); row=[]
    for l in labs:
        on=load(R/l/n/"cel"/f"{t}.png")
        row.append(int(((off-on).sum(2)>6).sum()))
    print(f"{n:24}{t:>6}", *[f"{v:7}" for v in row])
