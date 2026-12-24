"""For pairs of tree nodes, the node where their paths from the root part, and the child each takes (#1602).

Usage: mise exec -- uv run python -I <this dir>/paths.py <this dir> <PLAYONE.EXE> <MAP.BIN> 0x7620,0x78c6,...
"""
import sys; sys.path.insert(0, sys.argv[1]); from fullwalk import *; from stunt_reel.scene_tree import _word, _signed
seg, patches = load(sys.argv[2], sys.argv[3])
targets=[int(t,16) for t in sys.argv[4].split(',')]
names={0:'POS',2:'1NODE',4:'2NODE',6:'XPLANE',8:'ZPLANE',10:'LEAF',12:'GROUND',14:'GLEAF',16:'HSLOPE',18:'VSLOPE',20:'LIST',22:'POSXZ'}
paths={}
sys.setrecursionlimit(100000)
def dfs(n,path):
    if n in targets and n not in paths: paths[n]=list(path)
    k=_word(seg,n)
    def go(ch,lab):
        if ch: path.append((n,names[k],lab)); dfs(ch,path); path.pop()
    if k in (4,6,8,16,18): go(_word(seg,n+2),'ptr/greater'); go(_word(seg,n+4),'next/lesser')
    elif k in (0,2): go(_word(seg,n+8),'next')
    elif k==22: go(_word(seg,n+6),'next')
    elif k==14: go(_word(seg,n+2),'next')
    elif k==12: go(_word(seg,n+0x0C),'ptr'); go(_word(seg,n+0x0E),'next')
    elif k==20:
        c=n+2
        while (ch:=_word(seg,c)): go(ch,'item'); c+=2
dfs(0,[])
ts=[t for t in targets if t in paths]
# common prefix
import itertools
for a,b in itertools.combinations(ts,2):
    pa,pb=paths[a],paths[b]; i=0
    while i<min(len(pa),len(pb)) and pa[i]==pb[i]: i+=1
    n=pa[i][0] if i<len(pa) else None
    print(hex(a),hex(b),'part at',hex(pa[i][0]),pa[i][1],pa[i][2],'vs',pb[i][2] if i<len(pb) else None, '| other non-POS nodes after split: a',[(hex(x),t) for x,t,l in pa[i+1:] if t in('XPLANE','ZPLANE','HSLOPE','VSLOPE')][:3],'b',[(hex(x),t) for x,t,l in pb[i+1:] if t in('XPLANE','ZPLANE','HSLOPE','VSLOPE')][:3])
print('missing', [hex(t) for t in targets if t not in paths])
