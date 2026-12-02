"""Per frame: column-wise offset (capture row - our row) of the ground's top edge and the skyline."""
import sys, numpy as np
from collections import Counter
from pathlib import Path
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import RenderStore, read_report
W,H,V=320,200,185
d=Path(sys.argv[1]); lo,hi=int(sys.argv[2]),int(sys.argv[3])
rep=read_report(d/'report.json'); st=RenderStore(d); ref=Reference(Path(sys.argv[4]),st)
def sky(a): return (a>=224)&(a<=239)
for m in ref.from_report(rep):
    t=m.film_tick
    if not lo<=t<=hi: continue
    cap=np.frombuffer(m.capture_indices(),np.uint8)[:W*H].reshape(H,W)
    f=st.frame(t)
    o=np.frombuffer(f.indices,np.uint8)[:W*H].reshape(H,W)
    l=np.frombuffer(f.layers,'<u2')[:W*H].reshape(H,W)
    # ground index: most common our-terrain index in the lower view
    sel=(l[120:V]==2)
    g=Counter(o[120:V][sel].tolist()).most_common(1)[0][0]
    gtop=Counter(); sk=Counter()
    for x in range(W):
        for plane,ctr in ((cap,None),):
            pass
        def top_run(a):
            # top of the ground run that reaches the lowest ground pixel in the column, scanning up from the first ground row found from top
            ys=np.where(a[:V,x]==g)[0]
            return ys[0] if len(ys) else None
        def first_nonsky(a):
            ys=np.where(~sky(a[:V,x]) & (a[:V,x]!=208))[0]
            return ys[0] if len(ys) else None
        # ground top only where the pixel above is not an actor/prop in ours and capture
        a,b=top_run(cap),top_run(o)
        if a is not None and b is not None and a>0 and b>0 and l[min(a,b)-1,x]<3 and l[max(a,b),x]==2:
            gtop[int(a-b)]+=1
        a,b=first_nonsky(cap),first_nonsky(o)
        if a is not None and b is not None and l[max(a,b),x]==2 and l[min(a,b),x] in (0,1,2):
            sk[int(a-b)]+=1
    print(t,'ground',g,'gtop d(cap-ours):',dict(sorted(gtop.items())),' skyline:',dict(sorted(sk.items())))
