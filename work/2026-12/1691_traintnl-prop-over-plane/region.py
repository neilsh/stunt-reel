import sys,struct
from compression import zstd
cap=open(sys.argv[1],'rb').read()
for d in sys.argv[2:]:
    f=zstd.decompress(open(f"{d}/frames.zst","rb").read()); s=zstd.decompress(open(f"{d}/shapes.zst","rb").read())
    l=zstd.decompress(open(f"{d}/layers.zst","rb").read())
    prop=[];act=[]
    for y in range(90,103):
        for x in range(156,181):
            i=y*320+x
            if cap[i]!=f[i]:
                S=struct.unpack_from('<H',s,2*i)[0]
                (prop if S else act).append((x,y,cap[i],f[i],S))
    print(d,"prop",len(prop),prop,"\n actor",len(act))
