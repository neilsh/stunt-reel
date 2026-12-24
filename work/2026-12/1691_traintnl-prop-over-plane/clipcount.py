import sys
from compression import zstd
cap=open(sys.argv[1],'rb').read()
rd=lambda d: zstd.decompress(open(f"{d}/frames.zst","rb").read())
c1,c0,c2=(rd(sys.argv[i]) for i in (2,3,4))
W=320; n=0; right0=0; right1=0; pts=[]
for i in range(320*185):
    if c2[i]==250:
        n+=1; right0+= cap[i]==c0[i]; right1+= cap[i]==c1[i]
        pts.append((i%W,i//W,cap[i],c0[i],c1[i]))
print("clipped fragments",n,"capture==unclipped",right0,"capture==clipped",right1)
for p in pts: print(p)
