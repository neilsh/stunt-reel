import sys, tomllib, collections
fig = tomllib.load(open(sys.argv[1], 'rb'))
var = {tuple(v['values']): v for v in fig['variant']}
base, cand = var[('0','0')], var[('1','0')]
rows = {}
for l in open(sys.argv[2]):
    if not l.startswith('ROW'): continue
    p = l.split()
    rows[(p[1], int(p[2]))] = dict(x=float(p[3]), base=float(p[5]), kmask=float(p[7]), elb=float(p[11]), elk=float(p[13]))
cls = collections.Counter(); allc = collections.Counter(); out=[]
for film, fb in base['film'].items():
    fc = {f['tick']: f for f in cand['film'][film]['frames']}
    for f in fb['frames']:
        if not f.get('scored'): continue
        c = fc.get(f['tick'])
        if not c: continue
        d = c['ssim'] - f['ssim']
        r = rows.get((film, f['tick']))
        if r is None: k = 'no-slice-row'
        elif r['kmask'] > r['base'] + 0.01: k = 'kmask-worse'
        elif r['kmask'] + 0.01 < r['base']: k = 'kmask-better'
        else: k = 'tie'
        allc[k] += 1
        if d < -0.005:
            cls[k] += 1
            out.append((d, film, f['tick'], k, r))
print('all scored:', dict(allc))
print('falls >0.005:', dict(cls), 'n=', len(out))
rise = sum(1 for film, fb in base['film'].items() for f in fb['frames'] if f.get('scored'))
for d, film, t, k, r in sorted(out)[:40]:
    print(f'{film}:{t} {d:+.4f} {k}', '' if r is None else f"x={r['x']:.2f} err_base={r['base']:.3f} err_kmask={r['kmask']:.3f} el_base={r['elb']:+.3f} el_kmask={r['elk']:+.3f}")
