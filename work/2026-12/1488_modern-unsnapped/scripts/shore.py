import json, sys
from pathlib import Path
from stunt_reel.parity_artifacts.store import RenderStore
cap = Path('/home/user/stunt-reel.data/captures/vault-location/frames')
meta = json.load(open(cap/'meta.json'))
files = {f['film_tick']: f['frame_file'] for f in meta['frames']}
stores = {name: RenderStore(Path(p)) for name, p in [('snapped','/tmp/claude-0/store-snapped'),('unsnapped','/tmp/claude-0/store-unsnapped')]}
W=320; ROWS=185
def lowest(idx, col):
    for y in range(ROWS-1, -1, -1):
        if idx[y*W+col] != 208:
            return y
print("| tick | capture | snapped (today) | unsnapped |")
print("|---|---|---|---|")
for t in (6469,6480,6524,6535,6546):
    c = (cap/files[t]).read_bytes()
    row = [f"{lowest(c,40)}, {lowest(c,80)}"]
    for name in ('snapped','unsnapped'):
        fr = stores[name].frame(t)
        row.append(f"{lowest(fr.indices,40)}, {lowest(fr.indices,80)}")
    print(f"| {t} | " + " | ".join(row) + " |")
