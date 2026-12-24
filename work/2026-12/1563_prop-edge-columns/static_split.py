import sys
for f in sys.argv[1:]:
    rows=[l.split() for l in open(f) if not l.startswith('#')]
    st=[0]*4; mv=[0]*4; ns=nm=0
    for i,r in enumerate(rows):
        same=any(0<=j<len(rows) and rows[j][1:5]==r[1:5] for j in (i-1,i+1))
        v=[int(x) for x in r[1:5]]
        if same: st=[a+b for a,b in zip(st,v)]; ns+=1
        else: mv=[a+b for a,b in zip(mv,v)]; nm+=1
    s=lambda c: f'n={c[0]} -1={c[1]} ({c[1]/max(1,c[0]):.1%}) +1={c[3]} ({c[3]/max(1,c[0]):.1%})'
    print(f.split('/')[-1], 'static', ns, s(st), '| other', nm, s(mv))
