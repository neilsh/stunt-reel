import wave, sys, glob, os, csv
import numpy as np
def load(p):
    w=wave.open(p); d=np.frombuffer(w.readframes(w.getnframes()),dtype=np.uint8).astype(float)
    return (d-128)/128, w.getframerate()
def bursts(x,sr):
    x=x-x.mean(); a=np.abs(x)
    k=max(1,int(sr*0.006)); e=np.convolve(a,np.ones(k)/k,mode='same')
    m=e.max()
    if m<=0: return []
    win=int(sr*0.03)
    peaks=[]
    for i in range(win,len(e)-win):
        if e[i]>=0.35*m and e[i]==e[i-win:i+win+1].max():
            if peaks and i-peaks[-1]<int(sr*0.04): continue
            peaks.append(i)
    out=[]
    for p in peaks:
        if out:
            q=out[-1]
            if e[q:p+1].min()>0.6*min(e[q],e[p]): 
                if e[p]>e[q]: out[-1]=p
                continue
        out.append(p)
    return out
rows=[]
for p in sorted(glob.glob('/home/user/stunt-reel/build/scratch/snd/wav/*.wav')):
    x,sr=load(p); b=bursts(x,sr)
    sp=np.median(np.diff(b))*1000/sr if len(b)>=3 else None
    rows.append((os.path.basename(p)[:-4],len(b),'' if sp is None else '%.0f'%sp))
with open('/home/user/stunt-reel/build/scratch/snd/gen/bursts.csv','w') as f:
    w=csv.writer(f); w.writerow(['id','bursts','burst_ms']); w.writerows(rows)
if __name__=='__main__':
    for r in rows:
        if r[0] in ('C50A','C50B','C50E','C31B','C302','C41D','C40F','C417','C531','C321','C420'): print(r)
