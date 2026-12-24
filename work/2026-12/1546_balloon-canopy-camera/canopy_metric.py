import sys, numpy as np
from pathlib import Path
from stunt_reel.parity_artifacts.capture import read_capture
from stunt_reel.parity_artifacts.store import RenderStore
cap_dir=Path('/home/user/stunt-reel.data/captures/vault-balloon/frames')
cap=read_capture(cap_dir); tick=int(sys.argv[1])
fr=[f for f in cap.frames if f.film_tick==tick][0]
C=np.frombuffer((cap_dir/fr.frame_file).read_bytes(),np.uint8).reshape(200,320)[:185]
def cen(m):
    ys,xs=np.nonzero(m); return (round(xs.mean(),1), round(ys.mean(),1)) if len(xs) else None
for d in sys.argv[2:]:
    O=np.frombuffer(RenderStore(Path(d)).frame(tick).indices,np.uint8).reshape(-1,320)[:185]
    eq=(O==C).mean()
    can=np.isin(C,[16,48]); cao=np.isin(O,[16,48])
    iou=(can&cao).sum()/(can|cao).sum()
    stripe=((C==16)&(O==16)).sum()/((C==16)|(O==16)).sum()
    fig=lambda M: np.isin(M,list(range(160,180)))
    print(Path(d).name, 'idx-eq %.3f canopyIoU %.3f darkIoU %.3f'%(eq,iou,stripe), 'fig', cen(fig(C)), cen(fig(O)), 'dark', cen(C==16), cen(O==16))
