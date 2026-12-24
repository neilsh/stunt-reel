"""At each terrain pixel our render gets wrong, which patch the capture gives it, and that patch's
place in the walk's paint order against ours (#1633).

Needs a render made with the sweep switch DBG_WALK=5, which writes each terrain pixel's area + 1
(| 0x8000) into the shape plane, and the frame's ranks as the DBG_RANKS print gives them.
Usage, from the repository root:
  mise exec -- uv run python -I <this dir>/border_owner.py <film> <tick> <x0,y0,x1,y1> <store> <ranks.txt> \
      <PLAYONE.EXE> <MAP.BIN>
The last two give each area's kind: flat at height 0, flat and raised, or sloped.
"""
import sys, collections
sys.path.insert(0, "python")
from pathlib import Path
from compression import zstd
from stunt_reel import dataroot, parity_pipeline
from stunt_reel.parity_artifacts import RenderStore
from stunt_reel.parity_artifacts.render import LAYER_TERRAIN
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_probe import locate

film, tick = sys.argv[1], int(sys.argv[2])
x0, y0, x1, y1 = map(int, sys.argv[3].split(','))
store_dir = Path(sys.argv[4])
line = next(l for l in open(sys.argv[5]) if l.startswith('DBG_RANKS'))
ranks = eval(line.split('ranks ')[1])
with parity_pipeline.reference_job(dataroot.data_root(), film) as job:
    store = RenderStore(store_dir)
    held = Reference(job.capture, store)
    found, _ = locate(held.capture, [tick])
    m = held.match(found[tick])
    cap, page = m.capture_indices(), m.page
w = store.record.geometry.width
raw = zstd.decompress((store_dir / "shapes.zst").read_bytes())
shape = memoryview(raw).cast('H')
def area(i):
    s = shape[i]
    return (s & 0x7FFF) - 1 if s & 0x8000 else None
from stunt_reel import scene_tree as st, xref
img = xref.load(open(sys.argv[6], 'rb').read()).data
NEVER = {52, 53, 54, 55, 62, 63, 64, 65}  # world/map_bin.rs PATCHES_PLAYONE_NEVER_DRAWS
patches = [p for p in st.parse_map_bin(open(sys.argv[7], 'rb').read()) if p.index not in NEVER]
def kind(a):
    ys = {st.image_anchor(img, k)[1] for k in patches[a].anchors}
    return 'flat0' if ys == {0} else 'flatR' if len(ys) == 1 else 'slope'
pairs = collections.Counter()
tally = collections.Counter()
examples = []
for y in range(y0, y1):
    for x in range(x0, x1):
        i = y * w + x
        if page.layers[i] != LAYER_TERRAIN or page.indices[i] == cap[i]:
            continue
        mine = area(i)
        if mine is None:
            continue
        # A neighbouring terrain pixel of another area whose index the capture shows here.
        owner = None
        for dx, dy in ((0, -1), (0, 1), (-1, 0), (1, 0)):
            j = (y + dy) * w + (x + dx)
            a = area(j)
            if a is not None and a != mine and page.indices[j] == cap[i]:
                owner = a
                break
        if owner is None:
            tally['capture shows no neighbour patch'] += 1
            continue
        if 0 in (ranks[owner], ranks[mine]):
            # A patch facing away, or one no polygon of the walk matched, has no place.
            tally['a patch unranked'] += 1
            continue
        later = ranks[owner] > ranks[mine]
        pairs[(kind(mine), kind(owner), 'later' if later else 'earlier')] += 1
        tally['neighbour painted later' if later else 'neighbour painted earlier'] += 1
        if len(examples) < 40:
            examples.append((x, y, mine, ranks[mine], owner, ranks[owner]))
for k, v in tally.most_common():
    print(f'{v:5d} {k}')
for k, v in pairs.most_common():
    print(f'{v:5d} ours {k[0]}, capture {k[1]}, painted {k[2]}')
for e in examples[:5]:
    print('x %d y %d ours area %d rank %d; capture shows area %d rank %d' % e)
