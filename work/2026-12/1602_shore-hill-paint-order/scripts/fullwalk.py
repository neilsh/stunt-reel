"""The eye-dependent draw order of PLAYONE's scene tree, props and Ground polygons together (#1602).

Follows ``stunt_reel.scene_tree.walk_slot`` (far side of a plane or slope first, ``SP_2NODE`` ptr then
next) and adds what it leaves out: each ``SP_GLEAF`` and each ``SP_GROUND`` coarse polygon in visit
order. A Ground polygon is drawn when ``n . floor(eye) - d < 0`` (``0x23C5..0x23EC``: ``jns`` skips the
draw); callers apply that test. Two approximations: an ``SP_1NODE`` is taken as far (its stand-in drawn,
the branch ended) when its view depth exceeds twice its ``splitdist`` (the default lens), and an
``SP_GROUND`` draws its coarse polygon when its view depth exceeds ``splitdist``, else walks its
patches; neither moves the polygons #1602 reads, which are ``SP_GLEAF``s and ``SP_LEAF`` tiles.
Run from the repository root (it imports ``python/stunt_reel``).
"""
import math, struct, sys, json
sys.path.insert(0, "python")
from stunt_reel import scene_tree as st, xref
from stunt_reel.scene_tree import _word, _signed, _s16, _slope_line

def load(exe_path, map_path):
    seg = st.tree_segment(xref.load(open(exe_path,'rb').read()).data)
    patches = st.parse_map_bin(open(map_path,'rb').read())
    return seg, patches

def leafinfo(seg, leaf):
    nx, ny, nz = (_signed(seg, leaf+4+2*i) for i in range(3))
    dist = struct.unpack_from("<i", seg, leaf+0x0A)[0]
    poly = st._polygon(seg, leaf+0x0E, "x") if _word(seg, leaf+0x0E) else None
    return (nx, ny, nz), dist, poly

def full_walk(seg, eye, target):
    depth = st.view_depth(eye, target)
    eye_hi = tuple(math.floor(c) for c in eye)
    eye_neg = tuple(math.floor(-c) for c in eye)
    order = []
    def ground(leaf, kind, node):
        n, d, poly = leafinfo(seg, leaf)
        if poly is None: return
        f = n[0]*eye[0] + n[1]*eye[1] + n[2]*eye[2] - d
        order.append(dict(kind=kind, node=node, colour=poly.colour, anchors=poly.anchors, facing=f, normal=n, dist=d))
    def walk(node, pos):
        x, y, z = pos
        while True:
            k = _word(seg, node)
            if k == st.SP_POS:
                x += _signed(seg,node+2); y += _signed(seg,node+4); z += _signed(seg,node+6); node = _word(seg,node+8)
            elif k == st.SP_POSXZ:
                x += _signed(seg,node+2); z += _signed(seg,node+4); node = _word(seg,node+6)
            elif k == st.SP_1NODE:
                obj = _word(seg,node+2); ext=_word(seg,node+4); sd=_word(seg,node+6)
                dd = depth(x,y,z)
                # default lens: far when depth/2 >> ... approximate: far if depth > 2*splitdist
                if obj and dd > 2*sd:
                    order.append(dict(kind="standin", node=node, obj=obj, pos=(x,y,z), depth=dd)); return
                node = _word(seg,node+8)
            elif k == st.SP_2NODE:
                walk(_word(seg,node+2),(x,y,z)); node=_word(seg,node+4)
            elif k in (st.SP_XPLANE, st.SP_ZPLANE, st.SP_HSLOPE, st.SP_VSLOPE):
                greater=_word(seg,node+2); lesser=_word(seg,node+4)
                if k in (st.SP_XPLANE, st.SP_ZPLANE):
                    axis = 0 if k==st.SP_XPLANE else 2
                    plane=_signed(seg,node+6)
                    rel=_s16(eye_neg[axis]+(x,y,z)[axis]); eye_greater=_s16(rel+plane)<0
                else:
                    slope,coord=_signed(seg,node+6),_signed(seg,node+8)
                    key,other=(0,2) if k==st.SP_HSLOPE else (2,0)
                    eye_greater=_slope_line(eye_hi[key],slope,coord)>=eye_hi[other]
                near,far=(greater,lesser) if eye_greater else (lesser,greater)
                order.append(dict(kind="plane", node=node, type=k, eye_greater=eye_greater, near=near, far=far))
                walk(far,(x,y,z)); node=near
            elif k == st.SP_LEAF:
                obj=_word(seg,node+2)
                if obj: order.append(dict(kind="object", node=node, obj=obj, pos=(x,y,z), depth=depth(x,y,z)))
                return
            elif k == st.SP_GROUND:
                sd=_word(seg,node+2); gx,gy,gz=(_signed(seg,node+6+2*i) for i in range(3))
                dd=depth(x+gx,y+gy,z+gz)
                if dd > sd:
                    ground(node+0x0C,"coarse",node)
                else:
                    order.append(dict(kind="gsplit", node=node, depth=dd, sd=sd))
                    p=_word(seg,node+0x0C)
                    if p: walk(p,(x,y,z))
                node=_word(seg,node+0x0E)
                if not node: return
            elif k == st.SP_GLEAF:
                ground(node,"gleaf",node); node=_word(seg,node+2)
                if not node: return
            elif k == st.SP_LIST:
                c=node+2
                while (ch:=_word(seg,c)): walk(ch,(x,y,z)); c+=2
                return
            else: raise ValueError(k)
    walk(0,(0,0,0))
    return order
