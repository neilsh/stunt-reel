"""For each shape in a shades census with 2+ SHADES lists: each list's first slot and count, and any slots two lists share.

Args: <census file> (lines "<id> s=<lists> gv=<gvpolys>"). Run from the repository root after a release build."""
import subprocess, sys
ids=[l.split()[0] for l in open(sys.argv[1]) if not (' s=1 ' in l or ' s=0 ' in l)]
for sid in ids:
    out=subprocess.run(['target/release/stuntreel','sod-trace','--archive','target/linked/superset/SUPERSET.ALL','--shape',sid],capture_output=True,text=True).stdout.splitlines()
    lists=[]
    for i,l in enumerate(out):
        p=l.split()
        if len(p)<2: continue
        if p[1]=='SHADES':
            first=int(p[2],16); cnt=int(p[3],16)
            lists.append((p[0],first//2,cnt))
    ov=[]
    for a in range(len(lists)):
        for b in range(a+1,len(lists)):
            A=set(range(lists[a][1],lists[a][1]+lists[a][2])); B=set(range(lists[b][1],lists[b][1]+lists[b][2]))
            if A&B: ov.append((lists[a][0],lists[b][0],len(A&B)))
    print(sid, [(o,f,c) for o,f,c in lists], 'overlaps', ov)
