"""Ground-top offset (capture row - our row) split by what lies just above our ground in the capture."""
import sys, numpy as np
from collections import Counter, defaultdict
from pathlib import Path
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import RenderStore, read_report
W,H,V=320,200,185
d=Path(sys.argv[1]); lo,hi=int(sys.argv[2]),int(sys.argv[3])
rep=read_report(d/'report.json'); st=RenderStore(d); ref=Reference(Path(sys.argv[4]),st)
def sky(a): return (a>=224)&(a<=239)
agg=defaultdict(Counter)
for m in ref.from_report(rep):
    t=m.film_tick
    if not lo<=t<=hi: continue
    cap=np.frombuffer(m.capture_indices(),np.uint8)[:W*H].reshape(H,W)
    f=st.frame(t)
    o=np.frombuffer(f.indices,np.uint8)[:W*H].reshape(H,W)
    l=np.frombuffer(f.layers,'<u2')[:W*H].reshape(H,W)
    sel=(l[120:V]==2); g=Counter(o[120:V][sel].tolist()).most_common(1)[0][0]
    per=defaultdict(Counter)
    for x in range(W):
        a=np.where(cap[:V,x]==g)[0]; b=np.where(o[:V,x]==g)[0]
        if not len(a) or not len(b): continue
        a,b=int(a[0]),int(b[0])
        if min(a,b)==0 or l[max(a,b),x]!=2 or l[min(a,b)-1,x]>=3: continue
        above=int(cap[min(a,b)-1,x]); ab=o[min(a,b)-1,x]
        kind='ocean' if above==208 else ('sky' if sky(np.array(above)) else 'terrain')
        per[kind][a-b]+=1; agg[kind][a-b]+=1
    print(t,' '.join(f"{k}:{dict(sorted(v.items()))}" for k,v in per.items()))
print('ALL',{k:dict(sorted(v.items())) for k,v in agg.items()})
