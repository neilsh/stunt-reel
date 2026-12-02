"""Sums edge_offsets.py lines over shapes by edge kind and side: python shape_totals.py <edge_offsets output>."""
import re,sys,collections
agg=collections.defaultdict(collections.Counter)
for l in open(sys.argv[1]):
    m=re.match(r"(\d+) (\S+) (.*?): n=(\d+) -1=(\d+) 0=(\d+) \+1=(\d+) tie=(\d+) miss=(\d+)",l)
    if not m: continue
    s,kind,side=m.group(1),m.group(2),m.group(3)
    for i,k in enumerate(["n","-1","0","+1","tie","miss"]):
        agg[(kind,side)][k]+=int(m.group(4+i))
for key in sorted(agg):
    c=agg[key]; print(*key, dict(c), f"-1:+1 {c['-1']/max(1,c['+1']):.2f}", f"off {100*(c['-1']+c['+1'])/c['n']:.0f}%")
