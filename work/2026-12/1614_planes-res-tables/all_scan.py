import sys
from pathlib import Path
sys.path.insert(0,'python')
from stunt_reel.all_archive import archive_chunks
n=0
for p in sorted(Path(sys.argv[1]).rglob('*')):
    if p.suffix.upper()!='.ALL': continue
    ids=[i for i,_ in archive_chunks(p.read_bytes())]
    m=[hex(i) for i in ids if 0x7F02<=i<=0x7F38]; t=[hex(i) for i in ids if 0x7F39<=i<=0x7F6F]
    n+=1; print(p.relative_to(sys.argv[1]), len(ids), 'models',len(m),'tables',t)
print(n)
