"""Count the Ground polygons under the root SP_2NODE's ptr and next: flat at height 0, raised flat, sloped (#1602).

Usage, from the repository root: mise exec -- uv run python -I <this dir>/split.py <this dir> <PLAYONE.EXE> <MAP.BIN>
"""
import sys; sys.path.insert(0, sys.argv[1]); from fullwalk import *; from stunt_reel.scene_tree import _word, _signed
seg, patches = load(sys.argv[2], sys.argv[3])
def leaves(root):
    out=[]; seen=set(); st_=[root]; global kinds; kinds={}
    while st_:
        n=st_.pop()
        if not n and n!=root or n in seen: continue
        seen.add(n); k=_word(seg,n); kinds[k]=kinds.get(k,0)+1
        if k in (st.SP_2NODE,st.SP_XPLANE,st.SP_ZPLANE,st.SP_HSLOPE,st.SP_VSLOPE): st_+= [_word(seg,n+2),_word(seg,n+4)]
        elif k==st.SP_GLEAF: out.append(('g',n,leafinfo(seg,n))); st_.append(_word(seg,n+2))
        elif k==st.SP_GROUND: out.append(('c',n,leafinfo(seg,n+0x0C))); st_+=[_word(seg,n+0x0C),_word(seg,n+0x0E)]
        elif k in (st.SP_POS,st.SP_1NODE): st_.append(_word(seg,n+8))
        elif k==st.SP_POSXZ: st_.append(_word(seg,n+6))
        elif k==st.SP_LIST:
            c=n+2
            while (ch:=_word(seg,c)): st_.append(ch); c+=2
    return out
rec = {(frozenset(p.anchors), p.colour): p.index for p in patches}
for name,root in (('ptr',_word(seg,2)),('next',_word(seg,4))):
    L=[x for x in leaves(root) if x[2][2] is not None]
    flat0=[x for x in L if x[2][0][0]==0 and x[2][0][2]==0 and x[2][1]==0]
    flatr=[x for x in L if x[2][0][0]==0 and x[2][0][2]==0 and x[2][1]!=0]
    print(name,'node types',dict(sorted(kinds.items())))
    print(name,'polygons',len(L),'flat at 0:',len(flat0),'flat raised:',len(flatr),'sloped:',len(L)-len(flat0)-len(flatr))
    if name=='next': print(' flat0 recs', sorted(rec.get((frozenset(x[2][2].anchors),x[2][2].colour&0xFF)) for x in flat0))
