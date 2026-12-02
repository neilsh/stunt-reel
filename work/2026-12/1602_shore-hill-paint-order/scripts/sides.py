"""Which side of each named plane or slope node the eye is on, as the walk tests it (#1602).

Usage, from the repository root: mise exec -- uv run python -I <this dir>/sides.py <this dir> <PLAYONE.EXE> <MAP.BIN> " <eye>" " <target>" 0x75e8,0x62c
"""
import sys; sys.path.insert(0, sys.argv[1]); from fullwalk import *
from stunt_reel.scene_tree import _signed
seg, patches = load(sys.argv[2], sys.argv[3])
eye = tuple(map(float, sys.argv[4].split(','))); tgt = tuple(map(float, sys.argv[5].split(',')))
want = {int(t, 16) for t in sys.argv[6].split(',')}
names = {6: 'SP_XPLANE', 8: 'SP_ZPLANE', 16: 'SP_HSLOPE', 18: 'SP_VSLOPE'}
for e in full_walk(seg, eye, tgt):
    if e['kind'] == 'plane' and e['node'] in want:
        n = e['node']
        print(f"0x{n:04X} {names[e['type']]} words {_signed(seg, n + 6)}, {_signed(seg, n + 8)}: "
              f"eye on the {'greater (ptr)' if e['eye_greater'] else 'lesser (next)'} side, so the walk visits 0x{e['far']:04X} first, then 0x{e['near']:04X}")
        want.discard(n)
