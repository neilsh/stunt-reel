"""Print PRODTOOL.RES items with their name, SOD header and collision list: prodtool_collision.py RES ITEM..."""
import struct,sys
d=open(sys.argv[1],'rb').read()
o0=struct.unpack_from('<I',d,4)[0]
offs=[o0]+[struct.unpack_from('<I',d,8+4*i)[0] for i in range((o0-8)//4)]+[len(d)]
names=d[offs[0]:offs[1]].split(b'\0')
def coll(s):
    cm=struct.unpack_from('<H',s,8)[0]; sc=s[6]
    out=[]
    if not cm: return sc,out
    p=cm-2
    while True:
        k=struct.unpack_from('<H',s,p)[0]
        if k==0xFFFF: break
        n={0:12,2:16,4:12}[k]
        out.append((k,struct.unpack_from('<'+'h'*((n-2)//2),s,p+2))); p+=n
    return sc,out
for item in [int(x) for x in sys.argv[2:]]:
    s=d[offs[item-1]:offs[item]] if item>=1 else b''
    try: print(item, names[item-1].decode(errors='replace'), struct.unpack_from('<HHh',s,0), coll(s))
    except Exception as e: print(item,'ERR',e)
