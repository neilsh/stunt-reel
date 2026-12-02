"""Per frame: the rows (min, median, max over columns) of our ground top (index 195) and skyline."""
import sys, numpy as np
from collections import Counter
from pathlib import Path
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import RenderStore, read_report
W,H,V=320,200,185
d=Path(sys.argv[1]); rep=read_report(d/'report.json'); st=RenderStore(d); ref=Reference(Path(sys.argv[2]),st)
lo=999;hi=0
for m in ref.from_report(rep):
    t=m.film_tick
    if not 166<=t<=375: continue
    f=st.frame(t); o=np.frombuffer(f.indices,np.uint8)[:W*H].reshape(H,W)
    tops=[int(np.where(o[:V,x]==195)[0][0]) for x in range(W) if (o[:V,x]==195).any()]
    sk=[int(np.where(~((o[:V,x]>=224)&(o[:V,x]<=239))&(o[:V,x]!=208))[0][0]) for x in range(W)]
    print(t,'ground top rows',min(tops),int(np.median(tops)),max(tops),' skyline rows',min(sk),int(np.median(sk)),max(sk))
