import subprocess,sys,re,statistics as st,os
e=os.environ;res={}
for r in range(5):
  for f in('ACC','BACK'):
    for v in(sys.argv[1:3] if r%2==0 else sys.argv[2:0:-1]):
      o=subprocess.run(['node','run.cjs',os.getcwd()+'/'+v,e['KIT'],e['BASE'],e['PEOPLE'],e[f],'5'],capture_output=True,text=True).stdout
      rows=[[int(x) for x in re.findall(r'\d+',l)] for l in o.splitlines()]
      res.setdefault((f,v),[]).append((rows[0],[st.median(x[k] for x in rows[1:]) for k in range(4)]))
for k,rs in sorted(res.items()):
  for n,i in(('first',0),('later',1)):
    tot=[r[i][0]+r[i][3]-r[i][2] for r in rs]
    print(*k,n,'scene',st.median(r[i][0] for r in rs),'plan',st.median(r[i][3]-r[i][2] for r in rs),'total med',st.median(tot),'range',min(tot),max(tot))
