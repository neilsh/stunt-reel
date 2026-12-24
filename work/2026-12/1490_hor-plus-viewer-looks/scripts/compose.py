import sys
from pathlib import Path
from PIL import Image, ImageChops
out=Path(sys.argv[1]); img=Path(sys.argv[2]); img.mkdir(parents=True, exist_ok=True)
films=[("ctry",300),("intro",1340),("land",200),("balloon",540),("traintnl",1145),("bomb",300),("location",2050)]
for film,tick in films:
    wide=Image.open(out/f"{film}-{tick}-modern-1280x720-branch.png").convert("RGB")
    four=Image.open(out/f"{film}-{tick}-modern-960x720-branch.png").convert("RGB")
    mid=wide.crop((160,0,1120,720))
    diff=ImageChops.difference(mid,four).convert("L").point(lambda v:255 if v>0 else 0)
    n=sum(1 for v in diff.getdata() if v)
    print(f"{film} {tick}: middle 960x720 of the 16:9 page differs from the 4:3 page in {n} of 691200 pixels")
for film,tick in [("location",2050),("ctry",300)]:
    a=Image.open(out/f"{film}-{tick}-modern-1280x720-main.png").convert("RGB")
    b=Image.open(out/f"{film}-{tick}-modern-1280x720-branch.png").convert("RGB")
    s=0.5
    a=a.resize((640,360)); b=b.resize((640,360))
    c=Image.new("RGB",(640,724),(0,0,0)); c.paste(a,(0,0)); c.paste(b,(0,364))
    c.save(img/f"{film}-{tick}-hor-plus-before-after.png", optimize=True)
