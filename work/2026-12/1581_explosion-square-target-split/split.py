import tomllib,sys
for f in sys.argv[1:]:
    d=tomllib.load(open(f,'rb'))
    rng={'intro':[(1487,1516),(2716,2744)],'ctry':[(851,885)]}
    base=d['variant'][0]
    for v in d['variant'][1:]:
        for film,rs in rng.items():
            b={fr['tick']:fr for fr in base['film'][film]['frames'] if fr.get('scored')}
            ds=[];di=[]
            for fr in v['film'][film]['frames']:
                t=fr['tick']
                if t in b and any(lo<=t<=hi for lo,hi in rs):
                    ds.append(fr['ssim']-b[t]['ssim']); di.append(fr['index']-b[t]['index'])
            print(f, v['values'], film, len(ds), 'dSSIM %.4f dIdx %.4f'%(sum(ds)/len(ds),sum(di)/len(di)))
