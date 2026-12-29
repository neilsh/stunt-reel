import os,re,statistics,subprocess,sys,csv
env=dict(l.split('=',1) for l in open('/tmp/p3745/env.sh').read().strip().split('; '))
spans={'POLICE 0':('POL',0,500,10),'LOC 1300':('LOC',1300,1400,4),'LOC 2350':('LOC',2350,2450,4),'SZ3 5500':('SZ',5500,5600,4),'SZ3 6180':('SZ',6180,6280,4),'SZ3 400':('SZ',400,500,4)}
res={k:{'base':[],'new':[]} for k in spans}
for r in range(5):
    for name,(f,a,b,s) in spans.items():
        ticks=list(range(a,b,s))
        for v in (['base','new'] if r%2==0 else ['new','base']):
            p=subprocess.run([f'/tmp/p3745/{v}-probe',env[f],'--player',env['P'],'--headless','--software-only','--look','modern','--force-open-models','--width','1280','--height','960','--at-ticks',','.join(map(str,ticks)),'--out-dir',f'/tmp/p3745/time/{v}'],env={**os.environ,'STUNT_NOOP':'1'},capture_output=True,text=True)
            if p.returncode: sys.exit(p.stderr[-2000:])
            n=[int(x) for x in re.findall(r'^PROBE (\d+)$',p.stderr,re.M)]
            res[name][v].append((sum(n[1:])/1e6/(len(n)-1), len(n)))
for name,d in res.items():
    b=[x for x,_ in d['base']]; n=[x for x,_ in d['new']]
    mb,mn=statistics.median(b),statistics.median(n)
    print(f"{name:9} main {mb:6.2f} ({min(b):.2f}-{max(b):.2f})  new {mn:6.2f} ({min(n):.2f}-{max(n):.2f})  {100*(mn/mb-1):+.0f}%  streamed frames {d['base'][0][1]}/{d['new'][0][1]}")
