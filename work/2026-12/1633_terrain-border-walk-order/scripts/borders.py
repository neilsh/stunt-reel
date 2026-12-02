"""Every pair of Ground polygons sharing an edge, and the tree node where their paths part (#1633).

A border's walk order is the parting node's: an ``SP_2NODE`` paints ``ptr`` first from any eye, a
plane or slope paints its far side first, and a ``SP_GLEAF`` / ``SP_GROUND`` chain paints in chain
order. Usage, from the repository root:
  mise exec -- uv run python -I <this dir>/borders.py <this dir> <PLAYONE.EXE> <MAP.BIN>
"""
import sys, itertools, collections
sys.path.insert(0, sys.argv[1]); sys.path.insert(0, "python")
from fullwalk import load, leafinfo
from stunt_reel import scene_tree as st
from stunt_reel.scene_tree import _word
sys.setrecursionlimit(100000)
seg, patches = load(sys.argv[2], sys.argv[3])
NAMES = {0:'POS',2:'1NODE',4:'2NODE',6:'XPLANE',8:'ZPLANE',10:'LEAF',12:'GROUND',14:'GLEAF',16:'HSLOPE',18:'VSLOPE',20:'LIST',22:'POSXZ'}
polys = {}  # leaf offset -> (path, normal, dist, poly)
seen = set()
def dfs(n, path):
    k = _word(seg, n)
    def go(ch, lab):
        if ch: path.append((n, NAMES[k], lab)); dfs(ch, path); path.pop()
    if k == 14 or k == 12:
        leaf = n if k == 14 else n + 0x0C
        nrm, d, poly = leafinfo(seg, leaf)
        if poly and leaf not in polys: polys[leaf] = (list(path), nrm, d, poly, k)
    if (n, len(path)) in seen: return
    seen.add((n, len(path)))
    if k in (4, 6, 8, 16, 18): go(_word(seg, n+2), 'ptr/greater'); go(_word(seg, n+4), 'next/lesser')
    elif k in (0, 2): go(_word(seg, n+8), 'next')
    elif k == 22: go(_word(seg, n+6), 'next')
    elif k == 14: go(_word(seg, n+2), 'chain')
    elif k == 12: go(_word(seg, n+0x0C), 'fine'); go(_word(seg, n+0x0E), 'chain')
    elif k == 20:
        c = n + 2
        while (ch := _word(seg, c)): go(ch, 'item'); c += 2
dfs(0, [])
def kind(nrm, d):
    if nrm[0] == 0 and nrm[2] == 0: return 'flat0' if d == 0 else 'flatR'
    return 'slope'
rec = {(frozenset(p.anchors), p.colour): p.index for p in patches}
def edges(poly):
    a = poly.anchors; return {frozenset((a[i], a[(i+1) % len(a)])) for i in range(len(a))}
tally = collections.Counter(); rows = []
for (la, A), (lb, B) in itertools.combinations(polys.items(), 2):
    if not (edges(A[3]) & edges(B[3])): continue
    pa, pb = A[0], B[0]; i = 0
    while i < min(len(pa), len(pb)) and pa[i] == pb[i]: i += 1
    if i < len(pa) and i < len(pb):
        part = pa[i][1]
    else:
        part = 'chain'  # one lies on the other's chain
    # An SP_GROUND draws its coarse polygon or its finer patches, never both (0x239C).
    for (lc, C), (_, D) in (((la, A), (lb, B)), ((lb, B), (la, A))):
        if C[4] == 12 and (lc - 0x0C, 'GROUND', 'fine') in D[0]:
            part = 'own-fine'
    ka, kb = sorted((kind(A[1], A[2]), kind(B[1], B[2])))
    pair = f'{ka}-{kb}'
    tally[(pair, part)] += 1
    rows.append((hex(la), hex(lb), rec.get((frozenset(A[3].anchors), A[3].colour & 0xFF)), rec.get((frozenset(B[3].anchors), B[3].colour & 0xFF)), pair, part, hex(pa[i][0]) if i < len(pa) else '-'))
print('polygons', len(polys))
for (pair, part), n in sorted(tally.items()): print(f'{pair:12s} {part:8s} {n}')
if '-v' in sys.argv:
    for r in rows: print(*r)
