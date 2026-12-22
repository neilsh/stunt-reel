"""Bake one static glb per person shape from the CC0 Ultimate Modular rigs (#2079, #2124).

Runs inside Blender's Python: ``blender -b --python pose_people.py -- ARGS`` or, with the ``bpy``
wheel, ``python pose_people.py ARGS``. Usually run through ``mise run bake-people``.

ARGS: ``<poses.toml> <out-dir> [--ids 0x3B02,..] [--fit]``.

Each ``[[person]]`` row of the poses file names a rig, a pose, a prop and colours; the script
poses the rig, adds the prop modelled here (parented to a hand or head bone), sets every material
to a ``data/open/palette.toml`` colour, applies the armature and writes ``<out>/<id>.glb`` with no
skin and no animation. It prints each id's guard ratio against its ``data/open/shapes.csv`` box.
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
    elif kind == "hand_mic":
        bm = bmesh.new()
        _cyl(bm, 0.016, 0.16, (0, 0, 0.0))
        parts.append(_obj("mic_handle", bm, dark))
        bm = bmesh.new()
        _cyl(bm, 0.03, 0.06, (0, 0, 0.09))
        parts.append(_obj("mic_head", bm, metal))
    elif kind == "boom":  # pole along +Z from the hand, `size` metres long, mic at the end
        bm = bmesh.new()
        _cyl(bm, 0.012, size, (0, 0, size / 2), segs=6)
        parts.append(_obj("boom_pole", bm, metal))
        bm = bmesh.new()
        _cyl(bm, 0.03, 0.18, (0, -0.06, size), "Y")
        parts.append(_obj("boom_mic", bm, dark))
    elif kind == "cap":
        bm = bmesh.new()
        g = bmesh.ops.create_cone(  # crown: a short tapered drum
            bm, cap_ends=True, segments=12, radius1=0.11, radius2=0.08, depth=0.08
        )
        bmesh.ops.translate(bm, vec=(0, 0, 0.04), verts=g["verts"])
        _cyl(bm, 0.075, 0.012, (0, -0.1, 0.0), segs=10)  # peak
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
            g = bmesh.ops.create_cone(
                bm, cap_ends=True, segments=6, radius1=0.016, radius2=0.016, depth=(p1 - p0).length
            )
            q = Vector((0, 0, 1)).rotation_difference((p1 - p0).normalized()).to_matrix()
            bmesh.ops.rotate(bm, matrix=q, verts=g["verts"])
            bmesh.ops.translate(bm, vec=(p0 + p1) / 2, verts=g["verts"])
        parts.append(_obj("hook", bm, colours["hook"]))
    elif kind:
        sys.exit(f"unknown prop kind {kind!r}")
    return parts


def place(arm: bpy.types.Object, kind: str, parts: list, p: dict) -> None:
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
    elif kind == "hand_mic":
        at = mw @ bones["Wrist.L"].tail + Vector((0, -0.01, -0.02))
        bone = "Wrist.L"
    elif kind == "boom":
        at = mw @ bones["Wrist.L"].tail
        bone = "Wrist.L"
    elif kind == "cap":
        at = head + Vector((0, 0, p.get("cap_z", 0.2)))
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
    for o in parts:
        o.matrix_world = Matrix.Translation(at) @ rot
        w = o.matrix_world.copy()
        o.parent, o.parent_type, o.parent_bone = arm, "BONE", bone
        o.matrix_world = w
    update()


# ---- colours ---------------------------------------------------------------------------------


def material(name: str, rgb: list[int]) -> bpy.types.Material:
    """A plain material whose base colour factor is `rgb` / 255 with no sRGB decode: our loader
    reads the factor as sRGB, as Kenney's kits author it (prop_assets.rs)."""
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
        place(arm, kind, build_prop(kind, row.get("prop_size", 0.0), cols, span), row)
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
