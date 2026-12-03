import sys,struct
from compression import zstd
def ld(d):
    g=lambda n: zstd.decompress(open(f"{d}/{n}","rb").read())
    return g("frames.zst"),g("layers.zst"),g("shapes.zst")
f0,l0,s0=ld(sys.argv[1]); f1,l1,s1=ld(sys.argv[2])
n=[]
for i in range(320*185):
    L1=struct.unpack_from('<H',l1,2*i)[0]; S0=struct.unpack_from('<H',s0,2*i)[0]
    if L1>=16 and S0: n.append((i%320,i//320,S0,L1))
print("actor fragments hidden by a world prop:",len(n)); print(n[:40])
