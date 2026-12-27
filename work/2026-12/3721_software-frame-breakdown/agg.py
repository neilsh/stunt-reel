import sys,subprocess,re,collections
name=sys.argv[1]; O=f'/tmp/prof/out/{name}'
log=open(O+'/log').read()
a=float(re.search(r'LOOPSTART (\S+)',log).group(1)); b=float(re.search(r'LOOPEND (\S+)',log).group(1))
out=subprocess.run(['/usr/lib/linux-tools/6.8.0-163-generic/perf','script','-i',O+'/perf.data','-F','comm,tid,time,ip,sym,dso','--time',f'{a},{b}'],capture_output=True,text=True,errors='replace').stdout
rows=[]
for l in out.splitlines():
    m=re.match(r'\s*(.+?)\s+(\d+)\s+(\d+\.\d+):\s+([0-9a-f]+)\s+(.*)\s+\((.*)\)\s*$',l)
    if m: rows.append([m.group(1).strip(),m.group(5).strip(),m.group(6),m.group(2),int(m.group(4),16)])
import bisect,glob,os
maps={}
for r in rows:
    pass
tids=collections.Counter(r[3] for r in rows if r[0]=='stuntreel')
names={}
for t,_ in tids.most_common():
    mine=[r for r in rows if r[3]==t]
    names[t]='main' if any('collect_world' in r[1] or 'run_headless' in r[1] for r in mine) else 'lvp-queue' if any(r[1] in('try_setup_line','draw_reset_vertex_ids','lvp_execute_cmd_buffer') for r in mine) else 'other-'+t
for r in rows:
    if r[0]=='stuntreel': r[0]=names[r[3]]
tot=len(rows)
print(name,'samples',tot,'cpu-s',tot/997,'wall',b-a)
def top(c,n):
    for k,v in c.most_common(n): print(f'  {100*v/tot:5.1f}%  {k}')
def th(c):
    return re.sub(r'llvmpipe-\d+','llvmpipe-N',c)
print('threads'); top(collections.Counter(th(r[0]) for r in rows),12)
def dso(d):
    return 'JIT' if '.map' in d else d.split('/')[-1]
for t,_ in collections.Counter(th(r[0]) for r in rows).most_common(3):
    print('==',t,'by dso'); top(collections.Counter(dso(r[2]) for r in rows if th(r[0])==t),8)
    print('== ',t,'symbols'); top(collections.Counter(dso(r[2])+' '+r[1][:90] for r in rows if th(r[0])==t),int(sys.argv[2]))

def stage(r):
    t,sym,d=th(r[0]),r[1],r[2]
    j='.map' in d
    if t=='main': return 'main: our app + wgpu (CPU frame preparation)'
    if t.startswith('llvmpipe'):
        if j: return 'raster threads: pixel shaders (incl. texture sampling)'
        if 'libvulkan' in d: return 'raster threads: rasterizing (coverage, fills)'
        return 'raster threads: sync and kernel'
    if t=='lvp-queue':
        if j: return 'geometry thread: vertex + setup shaders (JIT)'
        if re.search(r'try_setup_line|lp_setup_line|setup_line',sym): return 'geometry thread: line setup and binning'
        if re.search(r'^(draw_|vsplit|vbuf|llvm_|pt_|translate)|clip|pipe_stage',sym): return 'geometry thread: draw module (vertex fetch, assembly, emit)'
        if re.search(r'^lp_setup|triangle|_tri|coef|^lp_scene|bin_',sym): return 'geometry thread: triangle setup and binning'
        if 'libvulkan' in d: return 'geometry thread: other driver work (state, commands)'
        return 'geometry thread: libc, kernel'
    return 'ffmpeg (not the renderer)'
c=collections.Counter(stage(r) for r in rows)
ren=sum(v for k,v in c.items() if not k.startswith('ffmpeg'))
frames=int(re.search(r'Wrote (\d+) frames',log).group(1))
import json
json.dump({'frames':frames,'wall':b-a,'stages':{k:v/997 for k,v in c.items()}},open(O+'/stages.json','w'))
print('STAGES',name,'frames',frames,'wall/frame %.0f ms'%(1000*(b-a)/frames),'cpu/frame %.0f ms'%(ren/997*1000/frames))
for k,v in c.most_common(): print('  %5.1f%% %6.1f ms  %s'%(100*v/ren,v/997*1000/frames,k))
