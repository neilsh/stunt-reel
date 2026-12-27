"""Bake one static glb per person shape from the CC0 Ultimate Modular rigs (#2079, #2124).

Runs inside Blender's Python: ``blender -b --python pose_people.py -- ARGS`` or, with the ``bpy``
wheel, ``python pose_people.py ARGS``. Usually run through ``mise run bake-people``.

ARGS: ``<poses.toml> <out-dir> [--ids 0x3B02,..] [--fit]``.

Each ``[[person]]`` row of the poses file names a rig, a pose, a prop and colours; the script
poses the rig, adds the prop modelled here (parented to a hand, head or hip bone), sets every
material to a ``data/open/palette.toml`` colour, applies the armature and writes ``<out>/<id>.glb``
with no skin and no animation. It prints each id's guard ratio against its ``data/open/shapes.csv`` box.
``--fit`` instead grid-searches each row's ``fit`` ranges, prints the best values and writes
nothing.

Baked with bpy 5.3.1; another Blender version may write different bytes.
"""

from __future__ import annotations

import itertools
import math
import sys
import tomllib
from pathlib import Path

# isort: off
import bpy  # first: the bpy wheel provides bmesh and mathutils
import bmesh
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

# isort: on

REPO = Path(__file__).resolve().parents[2]
RIGS = {
    "men": REPO / "assets/packs/quaternius/Ultimate Modular Men/GLB/Casual_2.glb",
    "women": REPO / "assets/packs/quaternius/Ultimate Modular Women/GLB/Casual.glb",
}
KNEE = 6.0  # degrees of knee bend in a standing pose, so legs never read as locked
R = math.radians


def boxes() -> dict[int, list[float]]:
    """Each shape's box from shapes.csv as [x, y (up), z] in metres."""
    out = {}
    lines = (REPO / "data/open/shapes.csv").read_text().splitlines()
    for line in lines[1:]:
        f = line.split(",")
        if not f[2]:  # a shape with no box
            continue
        lo, hi = [float(v) for v in f[2:5]], [float(v) for v in f[5:8]]
        out[int(f[0], 16)] = [hi[i] - lo[i] for i in range(3)]
    return out


def guard_ratio(box: list[float], dims: list[float], *, sort: bool = True) -> float:
    """The loader's stretch guard: largest over smallest axis scale, horizontals long to long;
    `sort=False` compares x to x and z to z, as the model is drawn at yaw 0."""

    def srt(d: list[float]) -> list[float]:
        return [max(d[0], d[2]), d[1], min(d[0], d[2])] if sort else d

    b, m = srt(box), srt(dims)
    s = [b[k] / m[k] for k in range(3)]
    return max(s) / min(s)


def update() -> None:
    bpy.context.view_layer.update()


def load(rig: str) -> bpy.types.Object:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(RIGS[rig]))
    # The packs carry a stray unskinned Icosphere.
    for o in [o for o in bpy.data.objects if o.type == "MESH" and not o.modifiers]:
        bpy.data.objects.remove(o)
    return next(o for o in bpy.data.objects if o.type == "ARMATURE")


def action_frame(arm: bpy.types.Object, name: str, frac: float) -> None:
    """Poses `arm` at `frac` (0-1) through action `name`, then drops the action."""
    a = bpy.data.actions[name]
    arm.animation_data_create()
    arm.animation_data.action = a
    f0, f1 = a.frame_range
    bpy.context.scene.frame_set(round(f0 + (f1 - f0) * frac))
    update()
    mats = {pb.name: pb.matrix.copy() for pb in arm.pose.bones}
    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.matrix_basis = Matrix()
    update()
    for pb in sorted(arm.pose.bones, key=lambda p: len(p.parent_recursive)):
        pb.matrix = mats[pb.name]
        update()


def aim(arm: bpy.types.Object, bone: str, d: Vector) -> None:
    """Turns `bone` (pose space) so it points along world direction `d`."""
    pb = arm.pose.bones[bone]
    d = (arm.matrix_world.inverted().to_3x3() @ Vector(d)).normalized()
    m = pb.matrix.copy()
    y = m.to_3x3().col[1].normalized()
    n = (y.rotation_difference(d).to_matrix() @ m.to_3x3()).to_4x4()
    n.translation = m.translation
    pb.matrix = n
    update()


def adir(side: int, out: float, fwd: float) -> Vector:
    """A limb direction: `out` degrees up from hanging, `fwd` degrees towards the front (-Y).

    `side` is +1 for the figure's left (+X), -1 for its right; a negative `out` crosses the body.
    """
    return Vector(
        (
            side * math.sin(R(out)) * math.cos(R(fwd)),
            -math.sin(R(fwd)),
            -math.cos(R(out)) * math.cos(R(fwd)),
        )
    ).normalized()


class Feet:
    """The Idle feet: this rig parents Foot bones to Root, so posed legs leave them behind."""

    def __init__(self, arm: bpy.types.Object) -> None:
        self.rest = {}
        for s in "LR":
            f = arm.pose.bones["Foot." + s].matrix.copy()
            ank = arm.pose.bones["LowerLeg." + s].tail.copy()
            self.rest[s] = (f.to_3x3(), f.translation - ank, (arm.matrix_world @ ank).z)

    def plant(self, arm: bpy.types.Object, hang: bool) -> None:
        """Carries each foot to its ankle, flat and forward; standing poses drop the body so the
        lower ankle is back at Idle height (no foot through the floor, none floating);
        `hang` leaves the body where the arms hold it."""
        if not hang:
            dz = min(
                (arm.matrix_world @ arm.pose.bones["LowerLeg." + s].tail).z - self.rest[s][2]
                for s in "LR"
            )
            b = arm.pose.bones["Body"]
            m = b.matrix.copy()
            m.translation -= arm.matrix_world.inverted().to_3x3() @ Vector((0, 0, dz))
            b.matrix = m
            update()
        for s in "LR":
            rot, off, _ = self.rest[s]
            n = rot.to_4x4()
            n.translation = arm.pose.bones["LowerLeg." + s].tail + off
            arm.pose.bones["Foot." + s].matrix = n
            update()


def pose(arm: bpy.types.Object, feet: Feet, p: dict) -> None:
    """Applies a pose row: per side `arm_l`/`arm_r` = [out, fwd] for the upper arm and
    `fore_l`/`fore_r` the same for the forearm (default: straight on); `stride`, `spread`
    in degrees; `hang` for a figure hanging by its hands; `yaw` turns the whole figure."""
    for side, s in (("l", 1), ("r", -1)):
        up = p.get("arm_" + side, [8, 0])
        aim(arm, f"UpperArm.{side.upper()}", adir(s, *up))
        aim(arm, f"LowerArm.{side.upper()}", adir(s, *p.get("fore_" + side, up)))
    st, lat, hang = p.get("stride", 0), p.get("spread", 4), p.get("hang", False)
    kb = 0 if hang else KNEE
    for side, s in (("L", 1), ("R", -1)):
        fw = st * s
        for bone, bend in (("UpperLeg.", kb), ("LowerLeg.", -kb)):
            a = R(fw + bend)
            v = Vector((s * math.sin(R(lat)), -math.sin(a), -math.cos(a) * math.cos(R(lat))))
            aim(arm, bone + side, v.normalized())
    feet.plant(arm, hang)


# ---- props: small meshes in metres, built at the origin, then placed against a bone ----------


def _obj(name: str, bm: bmesh.types.BMesh, colour: list[int]) -> bpy.types.Object:
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(material(name, colour))
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def _box(bm, size, at=(0, 0, 0)) -> None:
    g = bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=size, verts=g["verts"])
    bmesh.ops.translate(bm, vec=at, verts=g["verts"])


def _cyl(bm, r, length, at=(0, 0, 0), axis="Z", segs=10) -> None:
    g = bmesh.ops.create_cone(bm, cap_ends=True, segments=segs, radius1=r, radius2=r, depth=length)
    rot = {"X": Matrix.Rotation(R(90), 3, "Y"), "Y": Matrix.Rotation(R(90), 3, "X")}
    if axis in rot:
        bmesh.ops.rotate(bm, matrix=rot[axis], verts=g["verts"])
    bmesh.ops.translate(bm, vec=at, verts=g["verts"])


def _rod(bm, a: Vector, b: Vector, r: float, segs: int = 6) -> None:
    """A thin prism from `a` to `b`."""
    g = bmesh.ops.create_cone(
        bm, cap_ends=True, segments=segs, radius1=r, radius2=r, depth=(b - a).length
    )
    q = Vector((0, 0, 1)).rotation_difference((b - a).normalized()).to_matrix()
    bmesh.ops.rotate(bm, matrix=q, verts=g["verts"])
    bmesh.ops.translate(bm, vec=(a + b) / 2, verts=g["verts"])


def _baseball_cap(
    bm: bmesh.types.BMesh,
    *,
    rx: float = 0.124,
    ry: float = 0.138,
    rz: float = 0.120,
    tilt_deg: float = 4.0,
    segs: int = 16,
    rings: int = 4,
    bill_len: float = 0.092,
    bill_drop: float = 0.016,
    bill_thick: float = 0.010,
) -> None:
    """A low-poly domed baseball cap with a top button and curved visor, front along -Y."""
    rings_v = []
    for ri in range(rings):
        phi = (ri / rings) * (math.pi / 2)
        prof = math.cos(phi) ** 0.85
        z = rz * math.sin(phi)
        rings_v.append(
            [
                bm.verts.new(
                    (
                        rx * prof * math.sin(2 * math.pi * si / segs),
                        -ry * prof * math.cos(2 * math.pi * si / segs),
                        z,
                    )
                )
                for si in range(segs)
            ]
        )
    apex = bm.verts.new((0.0, 0.0, rz))
    base_c = bm.verts.new((0.0, 0.0, 0.0))
    for ri in range(rings - 1):
        a, b = rings_v[ri], rings_v[ri + 1]
        for si in range(segs):
            sj = (si + 1) % segs
            bm.faces.new((a[si], a[sj], b[sj], b[si]))
    top_r = rings_v[-1]
    for si in range(segs):
        sj = (si + 1) % segs
        bm.faces.new((top_r[si], top_r[sj], apex))
        bm.faces.new((rings_v[0][sj], rings_v[0][si], base_c))

    # Top button, seated slightly inside the dome apex.
    br, bh, bsegs = 0.012, 0.008, 8
    bbot = [
        bm.verts.new(
            (
                br * math.sin(2 * math.pi * i / bsegs),
                -br * math.cos(2 * math.pi * i / bsegs),
                rz - 0.003,
            )
        )
        for i in range(bsegs)
    ]
    btop = [
        bm.verts.new(
            (
                br * 0.85 * math.sin(2 * math.pi * i / bsegs),
                -br * 0.85 * math.cos(2 * math.pi * i / bsegs),
                rz + bh,
            )
        )
        for i in range(bsegs)
    ]
    btc = bm.verts.new((0.0, 0.0, rz + bh))
    bbc = bm.verts.new((0.0, 0.0, rz - 0.003))
    for i in range(bsegs):
        j = (i + 1) % bsegs
        bm.faces.new((bbot[i], bbot[j], btop[j], btop[i]))
        bm.faces.new((btop[i], btop[j], btc))
        bm.faces.new((bbot[j], bbot[i], bbc))

    # Curved visor extending forward (-Y), rooted just inside the crown rim so no seam shows.
    bcols, brows, half_arc = 6, 2, R(60)

    def bill_pt(u: float, v: float, *, top: bool) -> tuple[float, float, float]:
        th = u * half_arc
        taper = 1.0 - 0.22 * (v**1.5)
        x = rx * 0.96 * math.sin(th) * (1.0 + 0.03 * v) * taper
        y = -(ry * 0.96 * math.cos(th) + bill_len * v * (0.65 + 0.35 * math.cos(th)))
        arch = -0.014 * (u * u) * (0.35 + 0.65 * v)
        z = 0.004 + arch - bill_drop * v + (bill_thick if top else 0.0)
        return (x, y, z)

    top_g = [
        [bm.verts.new(bill_pt(-1 + 2 * i / bcols, j / brows, top=True)) for i in range(bcols + 1)]
        for j in range(brows + 1)
    ]
    bot_g = [
        [bm.verts.new(bill_pt(-1 + 2 * i / bcols, j / brows, top=False)) for i in range(bcols + 1)]
        for j in range(brows + 1)
    ]
    for j in range(brows):
        for i in range(bcols):
            bm.faces.new((top_g[j][i], top_g[j][i + 1], top_g[j + 1][i + 1], top_g[j + 1][i]))
            bm.faces.new((bot_g[j][i], bot_g[j + 1][i], bot_g[j + 1][i + 1], bot_g[j][i + 1]))
    for i in range(bcols):
        bm.faces.new((bot_g[brows][i], top_g[brows][i], top_g[brows][i + 1], bot_g[brows][i + 1]))
        bm.faces.new((bot_g[0][i + 1], top_g[0][i + 1], top_g[0][i], bot_g[0][i]))
    for j in range(brows):
        bm.faces.new((bot_g[j][0], bot_g[j + 1][0], top_g[j + 1][0], top_g[j][0]))
        bm.faces.new((bot_g[j][bcols], top_g[j][bcols], top_g[j + 1][bcols], bot_g[j + 1][bcols]))

    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bmesh.ops.rotate(bm, matrix=Matrix.Rotation(R(tilt_deg), 3, "X"), verts=list(bm.verts))


def build_prop(kind: str, size: float, colours: dict, span: float = 0.0) -> list[bpy.types.Object]:
    """Prop parts, front along -Y, in the frame `place` puts them in; `span` is the hook bar's
    gap between the hands."""
    dark, light, metal = colours["dark"], colours["light"], colours["metal"]
    parts = []
    if kind == "camera":  # shoulder video camera, lens forward, sits on the shoulder
        bm = bmesh.new()
        _box(bm, (0.12, 0.32, 0.15))
        _box(bm, (0.05, 0.08, 0.06), (0, 0.17, 0.02))  # tape magazine at the back
        parts.append(_obj("camera_body", bm, dark))
        bm = bmesh.new()
        _cyl(bm, 0.045, 0.14, (0, -0.22, 0.01), "Y")
        parts.append(_obj("camera_lens", bm, metal))
        bm = bmesh.new()
        _box(bm, (0.03, 0.16, 0.03), (0, -0.02, 0.09))  # carry handle
        parts.append(_obj("camera_handle", bm, metal))
    elif kind == "clapperboard":
        bm = bmesh.new()
        _box(bm, (0.015, 0.26, 0.2))  # held side-on, its face to the figure's right
        parts.append(_obj("clapper_slate", bm, dark))
        bm = bmesh.new()
        _box(bm, (0.02, 0.26, 0.04), (0, 0, 0.13))
        parts.append(_obj("clapper_sticks", bm, light))
    elif kind == "clipboard":  # held flat, the clip at the far end
        bm = bmesh.new()
        _box(bm, (0.2, 0.28, 0.018))
        parts.append(_obj("clipboard_board", bm, dark))
        bm = bmesh.new()
        _box(bm, (0.165, 0.225, 0.008), (0, 0.01, 0.012))
        parts.append(_obj("clipboard_sheet", bm, light))
        bm = bmesh.new()
        _box(bm, (0.08, 0.035, 0.02), (0, -0.115, 0.022))
        parts.append(_obj("clipboard_clip", bm, metal))
    elif kind == "radio_set":  # radio control transmitter: box, two sticks, aerial forward
        bm = bmesh.new()
        _box(bm, (0.18, 0.11, 0.06))
        parts.append(_obj("radio_body", bm, dark))
        bm = bmesh.new()
        for x in (-0.05, 0.05):
            _cyl(bm, 0.012, 0.035, (x, 0, 0.047), segs=6)
        _rod(bm, Vector((0.06, -0.05, 0.02)), Vector((0.06, -0.34, 0.12)), 0.007)
        parts.append(_obj("radio_metal", bm, metal))
    elif kind == "sound_kit":  # recorder bag; `place` adds the strap, headphones and mic
        bm = bmesh.new()
        _box(bm, (0.11, 0.24, 0.2))
        parts.append(_obj("recorder_bag", bm, metal))
        bm = bmesh.new()
        _box(bm, (0.012, 0.25, 0.08), (0.058, 0, 0.065))  # flap on the outer face
        parts.append(_obj("recorder_flap", bm, dark))
        bm = bmesh.new()
        for y in (-0.055, 0.055):  # reels
            _cyl(bm, 0.038, 0.015, (0, y, 0.108), segs=8)
        parts.append(_obj("recorder_reels", bm, light))
    elif kind == "boom":  # pole along +Z from the hand, `size` metres long, mic at the end
        bm = bmesh.new()
        _cyl(bm, 0.012, size, (0, 0, size / 2), segs=6)
        parts.append(_obj("boom_pole", bm, metal))
        bm = bmesh.new()
        _cyl(bm, 0.03, 0.18, (0, -0.06, size), "Y")
        parts.append(_obj("boom_mic", bm, dark))
    elif kind == "cap":
        bm = bmesh.new()
        _baseball_cap(bm)
        parts.append(_obj("cap", bm, colours["cap"]))
    elif kind == "hook":  # pickup bar in both hands, a line up to the hook a plane snags
        bm = bmesh.new()
        _cyl(bm, 0.015, span + 0.06, (0, 0, 0), "X", segs=8)  # the bar
        parts.append(_obj("hook_bar", bm, metal))
        bm = bmesh.new()
        _cyl(bm, 0.008, size, (0, 0, size / 2), segs=6)
        parts.append(_obj("hook_line", bm, dark))
        bm = bmesh.new()
        r, top = 0.08, size
        for i in range(6):  # the hook: a half circle over the top, open forward and down
            t0, t1 = R(180 - i * 36), R(180 - (i + 1) * 36)
            p0 = Vector((0, r + r * math.cos(t0), top + r * math.sin(t0)))
            p1 = Vector((0, r + r * math.cos(t1), top + r * math.sin(t1)))
            p0.y, p1.y = -p0.y, -p1.y  # forward is -Y
            _rod(bm, p0, p1, 0.016)
        parts.append(_obj("hook", bm, colours["hook"]))
    elif kind:
        sys.exit(f"unknown prop kind {kind!r}")
    return parts


def body_surface(skip: list) -> BVHTree:
    """The posed figure's mesh, without the props in `skip`, for ray casts."""
    dg = bpy.context.evaluated_depsgraph_get()
    verts, polys = [], []
    for o in bpy.data.objects:
        if o.type == "MESH" and o not in skip:
            e = o.evaluated_get(dg)
            m = e.to_mesh()
            polys += [[len(verts) + i for i in f.vertices] for f in m.polygons]
            verts += [e.matrix_world @ v.co for v in m.vertices]
            e.to_mesh_clear()
    return BVHTree.FromPolygons(verts, polys)


def on_body(body: BVHTree, origin: Vector, towards: Vector, gap: float = 0.015) -> Vector:
    """The point `gap` metres off the body where a ray from `origin` along `towards` hits it."""
    hit = body.ray_cast(origin, towards)[0]
    if hit is None:
        sys.exit(f"ray from {tuple(origin)} along {tuple(towards)} misses the body")
    return hit - towards * gap


def recorder_strap(body: BVHTree, bag: Vector, shoulder: Vector, colour: list[int]) -> list:
    """A strap from the bag's top across the chest, over the right shoulder and down the back,
    built about `bag`."""
    top = bag + Vector((0, 0, 0.1))
    low = Vector((0.11, 0, top.z + 0.03))
    high = Vector((shoulder.x * 0.75, 0, shoulder.z))
    steps = [low.lerp(high, i / 4) for i in range(5)]
    front = [on_body(body, Vector((q.x, -2, q.z)), Vector((0, 1, 0))) for q in steps]
    back = [on_body(body, Vector((q.x, 2, q.z)), Vector((0, -1, 0))) for q in steps]
    mid = (front[-1] + back[-1]) / 2
    # from just above the shoulder, under the raised right hand
    crest = on_body(body, Vector((high.x, mid.y, high.z + 0.09)), Vector((0, 0, -1)))
    path = [top, *front, crest, *reversed(back), top]
    bm = bmesh.new()
    for a, b in itertools.pairwise(path):
        _rod(bm, a - bag, b - bag, 0.014, segs=4)
    return [_obj("recorder_strap", bm, colour)]


def headphones(body: BVHTree, head: Vector, at: Vector, colours: dict) -> list:
    """A cup over each ear and a band over the hair, built about `at`; `head` is the Head bone."""
    mid = Vector((head.x, head.y + 0.03, head.z + 0.07))
    # the left ear: the right hand is at the other one
    ear = on_body(body, Vector((2, mid.y, mid.z)), Vector((-1, 0, 0)), 0.02).x - mid.x
    top = on_body(body, Vector((mid.x, mid.y, 3)), Vector((0, 0, -1)), 0.012)
    cups, band = bmesh.new(), bmesh.new()
    for s in (1, -1):
        cup = mid + Vector((s * ear, 0, 0))
        _cyl(cups, 0.055, 0.05, cup - at, "X", segs=8)
        arc = [cup, Vector((mid.x + s * ear * 0.8, mid.y, top.z - 0.025)), top]
        for a, b in itertools.pairwise(arc):
            _rod(band, a - at, b - at, 0.016, segs=4)
    return [
        _obj("headphone_cups", cups, colours["metal"]),
        _obj("headphone_band", band, colours["dark"]),
    ]


def microphone(hand: Vector, along: Vector, at: Vector, colours: dict) -> list:
    """A hand microphone pointing along `along` from `hand`, built about `at`."""
    grip, neck = hand - along * 0.04 - at, hand + along * 0.13 - at
    handle, mesh = bmesh.new(), bmesh.new()
    _rod(handle, grip, neck, 0.016)
    _rod(mesh, neck, neck + along * 0.06, 0.038, segs=8)
    return [
        _obj("mic_handle", handle, colours["dark"]),
        _obj("mic_head", mesh, colours["metal"]),
    ]


def place(arm: bpy.types.Object, kind: str, parts: list, p: dict, colours: dict) -> None:
    """Puts the prop against its bone and parents it there."""
    mw = arm.matrix_world
    bones = arm.pose.bones
    head = mw @ bones["Head"].head
    if kind == "camera":
        at = head + Vector((-0.21, -0.02, 0.06))  # beside the head, on the right shoulder
        bone = "Wrist.R"
    elif kind == "clapperboard":
        at = mw @ bones["Wrist.R"].tail + Vector((0.0, -0.14, 0.0))
        bone = "Wrist.R"
    elif kind in ("clipboard", "radio_set"):  # flat on the right hand, along the forearm
        along = mw @ bones["Wrist.R"].tail - mw @ bones["Wrist.R"].head
        along.z = 0
        at = mw @ bones["Wrist.R"].tail + along.normalized() * 0.07 + Vector((0, 0, 0.035))
        bone = "Wrist.R"
    elif kind == "sound_kit":  # recorder at the left hip, mic in the left hand
        body = body_surface(parts)
        hip = mw @ bones["UpperLeg.L"].head
        side = on_body(body, Vector((2, hip.y, hip.z - 0.02)), Vector((-1, 0, 0)), 0.05)
        at = Vector((side.x, hip.y - 0.02, hip.z - 0.02))
        wrist, hand = mw @ bones["Wrist.L"].head, mw @ bones["Wrist.L"].tail
        along = (hand - wrist).normalized()
        parts += recorder_strap(body, at, mw @ bones["UpperArm.R"].head, colours["dark"])
        parts += headphones(body, mw @ bones["Head"].head, at, colours)
        parts += microphone(hand + along * 0.06, along, at, colours)
        bone = "Hips"
    elif kind == "boom":
        at = mw @ bones["Wrist.L"].tail
        bone = "Wrist.L"
    elif kind == "cap":
        at = head + Vector((0, -0.009, p.get("cap_z", 0.165)))
        bone = "Head"
    else:  # hook: the bar through both palms, a hand's length past the wrists
        hand = [
            mw @ bones[b].tail + (mw @ bones[b].tail - mw @ bones[b].head).normalized() * 0.12
            for b in ("Wrist.L", "Wrist.R")
        ]
        at = (hand[0] + hand[1]) / 2
        bone = "Wrist.L"
    rot = Matrix.Identity(4)
    if kind == "boom":
        d = adir(1, *p["boom_dir"])
        rot = Vector((0, 0, 1)).rotation_difference(d).to_matrix().to_4x4()
    elif kind in ("clipboard", "radio_set"):
        rot = Vector((0, -1, 0)).rotation_difference(along.normalized()).to_matrix().to_4x4()
    for o in parts:
        o.matrix_world = Matrix.Translation(at) @ rot
        w = o.matrix_world.copy()
        o.parent, o.parent_type, o.parent_bone = arm, "BONE", bone
        o.matrix_world = w
    update()


# ---- colours ---------------------------------------------------------------------------------


def material(name: str, rgb: list[int]) -> bpy.types.Material:
    """A plain material whose base colour factor is `rgb` / 255 with no sRGB decode: our loader
    reads the factor as sRGB, as Kenney's kits author it (prop_assets/glb.rs)."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = (*[c / 255 for c in rgb], 1)
    bsdf.inputs["Roughness"].default_value = 0.8
    return m


# Which colour each rig material takes; a mesh suffix picks clothes (Body shirt, Legs trousers,
# Feet shoes).
SKIN = {"Skin", "Skin_Darker"}
HAIR = {"Hair", "Hair_Brown", "Hair_Blond", "Eyebrows", "Eye", "Brown"}


def recolour(row: dict) -> None:
    by_part = {"Body": row["shirt"], "Legs": row["trousers"], "Feet": row["shoes"]}
    for o in bpy.data.objects:
        if o.type != "MESH" or "_" not in o.name or o.parent_type == "BONE":
            continue
        part = o.name.rsplit("_", 1)[1]
        for slot in o.material_slots:
            src = slot.material.name.split(".")[0]
            if src in SKIN:
                c = row["skin"]
            elif src in HAIR:
                c = row["hair"]
            else:
                c = by_part.get(part, row["hair"])
            key = f"{part}_{src}_{c}"
            slot.material = bpy.data.materials.get(key) or material(key, c)


# ---- measure, bake ---------------------------------------------------------------------------


def dims() -> list[float]:
    """World extent of every mesh: [x, z (up), y] to match shapes.csv's [x, y, z]."""
    dg = bpy.context.evaluated_depsgraph_get()
    vs = []
    for o in bpy.data.objects:
        if o.type == "MESH":
            e = o.evaluated_get(dg)
            m = e.to_mesh()
            vs += [e.matrix_world @ v.co for v in m.vertices]
            e.to_mesh_clear()
    lo = [min(v[i] for v in vs) for i in range(3)]
    hi = [max(v[i] for v in vs) for i in range(3)]
    return [hi[0] - lo[0], hi[2] - lo[2], hi[1] - lo[1]]


def build(row: dict, colours: dict) -> bpy.types.Object:
    arm = load(row["rig"])
    if "run" in row:
        action_frame(arm, "Run", row["run"])
        feet = None
    else:
        action_frame(arm, "Idle", 0)
        feet = Feet(arm)
        pose(arm, feet, row)
    kind = row.get("prop", "")
    if kind:
        cols = dict(colours, cap=row.get("cap", colours["dark"]))
        mw = arm.matrix_world
        span = (mw @ arm.pose.bones["Wrist.L"].tail - mw @ arm.pose.bones["Wrist.R"].tail).length
        place(arm, kind, build_prop(kind, row.get("prop_size", 0.0), cols, span), row, cols)
    recolour(row)
    arm.rotation_euler.z = R(row.get("yaw", 0))
    update()
    return arm


def bake(arm: bpy.types.Object, out: Path) -> None:
    for o in [o for o in bpy.data.objects if o.type == "MESH"]:
        bpy.context.view_layer.objects.active = o
        for m in list(o.modifiers):
            if m.type == "ARMATURE":
                bpy.ops.object.modifier_apply(modifier=m.name)
        w = o.matrix_world.copy()
        o.parent = None
        o.matrix_world = w
    bpy.data.objects.remove(arm)
    for o in [o for o in bpy.data.objects if o.type != "MESH"]:
        bpy.data.objects.remove(o)
    bpy.ops.export_scene.gltf(
        filepath=str(out),
        export_format="GLB",
        export_animations=False,
        export_skins=False,
        export_apply=True,
        export_extras=False,
    )


def distance(a: float | list[float], b: float | list[float]) -> float:
    """How far a candidate value is from the row's own: the largest per-element difference."""
    pa, pb = (a, b) if isinstance(a, list) else ([a], [b])
    return max(abs(x - y) for x, y in zip(pa, pb, strict=True))


def fit(row: dict, colours: dict, box: list[float]) -> tuple[float, dict]:
    """The `fit` grid's best row by guard ratio, nearest the row's own values on near-ties."""
    keys = list(row["fit"])
    best = None
    for vals in itertools.product(*(row["fit"][k] for k in keys)):
        cand = dict(row, **dict(zip(keys, vals, strict=True)))
        build(cand, colours)
        d = dims()
        r = max(guard_ratio(box, d), guard_ratio(box, d, sort=False))
        score = max(r, 1.0) + 0.0005 * sum(
            distance(row[k], v) ** 2 for k, v in zip(keys, vals, strict=True) if k in row
        )
        if best is None or score < best[0]:
            best = (score, r, {k: cand[k] for k in keys})
    return best[1], best[2]


def take_ids(args: list[str]) -> set[int] | None:
    """Removes ``--ids`` (or its old spelling ``--only``) and its list from *args*."""
    ids = None
    for flag in ("--only", "--ids"):
        if flag in args:
            i = args.index(flag)
            ids = {int(x, 16) for x in args[i + 1].split(",")}
            del args[i : i + 2]
    return ids


def main(argv: list[str]) -> None:
    args = argv[argv.index("--") + 1 :] if "--" in argv else argv[1:]
    only = take_ids(args)
    do_fit = "--fit" in args
    if do_fit:
        args.remove("--fit")
    spec_path, out_dir = Path(args[0]), Path(args[1])
    spec = tomllib.loads(spec_path.read_text())
    out_dir.mkdir(parents=True, exist_ok=True)
    box = boxes()
    for row in spec["person"]:
        gid = row["id"]
        if only and gid not in only:
            continue
        if do_fit and "fit" in row:
            r, best = fit(row, spec["props"], box[gid])
            sys.stdout.write(f"FIT {gid:#06x} ratio {r:.3f} {best}\n")
            continue
        arm = build(row, spec["props"])
        d = dims()
        sys.stdout.write(
            f"BAKE {gid:#06x} guard {guard_ratio(box[gid], d):.3f}"
            f" yaw-0 {guard_ratio(box[gid], d, sort=False):.3f} dims {[round(x, 3) for x in d]}\n"
        )
        if not do_fit:
            bake(arm, out_dir / f"{gid:04x}.glb")


if __name__ == "__main__":
    main(sys.argv)
