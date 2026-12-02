import sys
sys.path.insert(0,'python')
from stunt_reel.unlzexe import unpack
for p in sys.argv[1:]:
    img,_=unpack(open(p,'rb').read())
    for pat in ['26ad8bd8ffa7','2e81c26ad8bd8','b91700f3a5']:
        try: b=bytes.fromhex(pat)
        except ValueError: continue
        i=img.find(b); print(p.split('/')[-2], p.split('/')[-1], pat, hex(i) if i>=0 else None)
