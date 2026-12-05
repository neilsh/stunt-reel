"""Pure conversions between `.SET` prop JSON, glTF and Blender transforms.

No Blender import: every function takes and returns plain sequences, so the
mapping can be tested without bpy.
"""

from __future__ import annotations

import math

type Vec3 = tuple[float, float, float]
type Mat3 = list[list[float]]

_TAU = 2.0 * math.pi

# Blender = C @ glTF; C is a rotation, so its inverse is its transpose.
_C_GLTF_TO_BLENDER: Mat3 = [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]]


def bam_to_radians(word: int) -> float:
    """Convert a 16-bit BAM angle to radians, dropping its low four bits."""
    return ((word & 0xFFFF) & 0xFFF0) / 65536.0 * _TAU


def radians_to_bam(rad: float) -> int:
    """Convert radians to the nearest 16-unit BAM step, as a signed i16."""
    steps = round(rad / _TAU * 65536.0 / 16.0)
    word = (steps * 16) & 0xFFFF
    return word - 0x10000 if word >= 0x8000 else word


def _matmul(a: Mat3, b: Mat3) -> Mat3:
    """Multiply two 3x3 matrices."""
    return [[sum(a[row][k] * b[k][col] for k in range(3)) for col in range(3)] for row in range(3)]


def _transpose(m: Mat3) -> Mat3:
    """Transpose a 3x3 matrix."""
    return [[m[col][row] for col in range(3)] for row in range(3)]


def _rot_x(angle: float) -> Mat3:
    """Right-handed rotation about X, column vectors."""
    cos, sin = math.cos(angle), math.sin(angle)
    return [[1.0, 0.0, 0.0], [0.0, cos, -sin], [0.0, sin, cos]]


def _rot_y(angle: float) -> Mat3:
    """Right-handed rotation about Y, column vectors."""
    cos, sin = math.cos(angle), math.sin(angle)
    return [[cos, 0.0, sin], [0.0, 1.0, 0.0], [-sin, 0.0, cos]]


def _rot_z(angle: float) -> Mat3:
    """Right-handed rotation about Z, column vectors."""
    cos, sin = math.cos(angle), math.sin(angle)
    return [[cos, -sin, 0.0], [sin, cos, 0.0], [0.0, 0.0, 1.0]]


def prop_to_gltf(prop: dict) -> tuple[Vec3, Mat3]:
    """Return a prop's glTF translation in meters and rotation matrix."""
    translation: Vec3 = (
        -prop["position_x"] / 65536.0,
        -prop["position_y"] / 65536.0,
        prop["position_z"] / 65536.0,
    )
    roll = bam_to_radians(prop["roll"])
    pitch = bam_to_radians(prop["pitch"])
    yaw = bam_to_radians(prop["yaw"])
    rotation = _matmul(_matmul(_rot_y(yaw), _rot_x(-pitch)), _rot_z(roll))
    return translation, rotation


def gltf_to_blender_vec(v: Vec3) -> Vec3:
    """Map a glTF vector to Blender's axes."""
    return (v[0], -v[2], v[1])


def blender_to_gltf_vec(v: Vec3) -> Vec3:
    """Map a Blender vector to glTF's axes."""
    return (v[0], v[2], -v[1])


def gltf_to_blender_mat(m: Mat3) -> Mat3:
    """Conjugate a glTF rotation matrix into Blender's axes."""
    return _matmul(_matmul(_C_GLTF_TO_BLENDER, m), _transpose(_C_GLTF_TO_BLENDER))


def blender_to_gltf_mat(m: Mat3) -> Mat3:
    """Conjugate a Blender rotation matrix into glTF's axes."""
    inverse = _transpose(_C_GLTF_TO_BLENDER)
    return _matmul(_matmul(inverse, m), _C_GLTF_TO_BLENDER)


def prop_to_blender(prop: dict) -> tuple[Vec3, Mat3]:
    """Return a prop's Blender location in meters and rotation matrix."""
    translation, rotation = prop_to_gltf(prop)
    return gltf_to_blender_vec(translation), gltf_to_blender_mat(rotation)


def _rotation_to_bam(m: Mat3) -> tuple[int, int, int]:
    """Decompose R = Ry(yaw) @ Rx(-pitch) @ Rz(roll) into signed BAM words."""
    sin_pitch = m[1][2]
    cos_pitch = math.hypot(m[0][2], m[2][2])
    pitch = math.atan2(sin_pitch, cos_pitch)
    if cos_pitch < 1e-9:
        roll = 0.0
        yaw = math.atan2(-m[0][1], m[0][0]) if sin_pitch > 0.0 else math.atan2(m[0][1], m[0][0])
    else:
        roll = math.atan2(m[1][0], m[1][1])
        yaw = math.atan2(m[0][2], m[2][2])
    return radians_to_bam(roll), radians_to_bam(pitch), radians_to_bam(yaw)


def blender_to_prop_fields(location: Vec3, matrix: Mat3) -> dict:
    """Return the prop position and orientation fields for a Blender transform."""
    translation = blender_to_gltf_vec(location)
    roll, pitch, yaw = _rotation_to_bam(blender_to_gltf_mat(matrix))
    return {
        "position_x": round(-translation[0] * 65536.0),
        "position_y": round(-translation[1] * 65536.0),
        "position_z": round(translation[2] * 65536.0),
        "roll": roll,
        "pitch": pitch,
        "yaw": yaw,
    }


# Single-precision epsilon; a coordinate crosses f32 twice (glTF, then Blender).
_F32_EPS = 2.0**-23


def merge_prop(
    original: dict,
    location: Vec3,
    matrix: Mat3,
    baseline: tuple[Vec3, Mat3] | None = None,
    tol_m: float = 1e-4,
    tol_rad: float = 1e-4,
) -> dict:
    """Copy *original*, rewriting a position axis only if it moved and the angles only if turned.

    *baseline* is the object's location and rotation as imported; when given, a change is any
    difference from it beyond *tol_m* or *tol_rad*. Without it, the comparison is against
    *original*'s own transform, with *tol_m* widened to the f32 rounding of each coordinate.
    """
    merged = dict(original)
    if baseline is None:
        old_location, old_matrix = prop_to_blender(original)
        tols = [max(tol_m, 8.0 * _F32_EPS * abs(old_location[axis])) for axis in range(3)]
    else:
        old_location, old_matrix = baseline
        tols = [tol_m] * 3
    fields = blender_to_prop_fields(location, matrix)
    moved = [abs(location[axis] - old_location[axis]) > tols[axis] for axis in range(3)]
    if moved[0]:
        merged["position_x"] = fields["position_x"]
    if moved[2]:
        merged["position_y"] = fields["position_y"]
    if moved[1]:
        merged["position_z"] = fields["position_z"]
    if any(
        abs(matrix[row][col] - old_matrix[row][col]) > tol_rad
        for row in range(3)
        for col in range(3)
    ):
        merged["roll"] = fields["roll"]
        merged["pitch"] = fields["pitch"]
        merged["yaw"] = fields["yaw"]
    return merged


def _deep_copy(value: object) -> object:
    """Copy JSON-like dicts and lists recursively."""
    if isinstance(value, dict):
        return {key: _deep_copy(item) for key, item in value.items()}
    if isinstance(value, list):
        return [_deep_copy(item) for item in value]
    return value


def build_doc(
    base_doc: dict,
    header: dict | None,
    props_by_slot: dict[int, dict],
    events: list[dict] | None = None,
) -> dict:
    """Copy *base_doc* with the header, event and prop fields the caller supplies replaced."""
    doc = _deep_copy(base_doc)
    if header is not None:
        for key in doc.get("header", {}):
            if key in header:
                doc["header"][key] = header[key]
    if events is not None:
        doc["events"] = _deep_copy(events)
    for index, prop in enumerate(doc.get("props", [])):
        replacement = props_by_slot.get(prop.get("slot"))
        if replacement is None:
            continue
        for key in prop:
            if key in replacement:
                doc["props"][index][key] = replacement[key]
    return doc


def export_events(*, loaded: bool, events: list[dict]) -> list[dict] | None:
    """Return *events* to export, or None to keep the base set's when the scene never loaded them."""
    return events if loaded else None


def doc_changes(a: dict, b: dict) -> list[str]:
    """Return the dotted paths whose leaf values differ between two documents."""
    changes: list[str] = []
    _collect_changes(a, b, "", changes)
    return changes


def _collect_changes(a: object, b: object, path: str, out: list[str]) -> None:
    """Append the differing leaf paths under *path*."""
    if isinstance(a, dict) and isinstance(b, dict):
        for key in a:
            child = f"{path}.{key}" if path else key
            if key in b:
                _collect_changes(a[key], b[key], child, out)
            else:
                out.append(child)
        out.extend(f"{path}.{key}" if path else key for key in b if key not in a)
    elif isinstance(a, list) and isinstance(b, list):
        for index in range(max(len(a), len(b))):
            child = f"{path}[{index}]"
            if index < len(a) and index < len(b):
                _collect_changes(a[index], b[index], child, out)
            else:
                out.append(child)
    elif a != b:
        out.append(path)
