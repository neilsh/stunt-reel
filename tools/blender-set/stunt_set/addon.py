"""Blender operators that shell out to `stuntreel` for `.SET` round trips."""

import json
import subprocess
import tempfile
from pathlib import Path

import bpy
from bpy_extras.io_utils import ExportHelper, ImportHelper

from . import convert, events
from .convert import build_doc, doc_changes, merge_prop

_IMPORT_FILTER = "*.SET;*.set"


def _preferences(context: bpy.types.Context) -> bpy.types.AddonPreferences:
    """Return the add-on preferences registered under this package."""
    return context.preferences.addons[__package__].preferences


def _run(command: list[str]) -> None:
    """Run a `stuntreel` command, raising CalledProcessError with captured output."""
    subprocess.run(command, check=True, capture_output=True, text=True)  # noqa: S603


def _plain(value: object) -> object:
    """Convert a Blender ID-property value into plain Python containers."""
    if hasattr(value, "to_dict"):
        return value.to_dict()
    if hasattr(value, "to_list"):
        return value.to_list()
    return value


def _object_extras(obj: bpy.types.Object) -> dict:
    """Return an object's custom properties as a plain dict, without private keys."""
    return {
        key: _plain(obj[key])
        for key in obj.keys()  # noqa: SIM118
        if not key.startswith("_")
    }


def _import_baseline(obj: bpy.types.Object) -> tuple[tuple, list] | None:
    """Return the location and rotation stored at import, or None for an older import."""
    flat = obj.get("_stuntreel_import")
    if flat is None or len(flat) != 12:
        return None
    rows = [list(flat[row * 4 : row * 4 + 4]) for row in range(3)]
    return (rows[0][3], rows[1][3], rows[2][3]), [row[:3] for row in rows]


def _scene_header(scene: bpy.types.Scene) -> dict | None:
    """Return the imported scene's set header, when it carries one."""
    extras = scene.get("stuntreel_set")
    if extras is None:
        return None
    extras = _plain(extras)
    if not isinstance(extras, dict):
        return None
    header = _plain(extras.get("header"))
    return header if isinstance(header, dict) else None


class StuntSetPreferences(bpy.types.AddonPreferences):
    """Paths the operators need: the CLI executable and the game data."""

    bl_idname = __package__

    stuntreel: bpy.props.StringProperty(
        name="stuntreel executable",
        description="Command that reads and writes .SET files",
        default="stuntreel",
    )
    res_dir: bpy.props.StringProperty(
        name="RES directory",
        description="Directory holding the game's .RES archives",
        subtype="DIR_PATH",
    )
    sidata_dir: bpy.props.StringProperty(
        name="SIDATA directory",
        description="Optional SIDATA directory, used to export the island too",
        subtype="DIR_PATH",
    )

    def draw(self, _context: bpy.types.Context) -> None:
        """Show the three paths."""
        self.layout.prop(self, "stuntreel")
        self.layout.prop(self, "res_dir")
        self.layout.prop(self, "sidata_dir")


class StuntSetImport(bpy.types.Operator, ImportHelper):
    """Import a Stunt Island .SET as a glTF scene."""

    bl_idname = "import_scene.stunt_set"
    bl_label = "Import Stunt Island set (.SET)"
    bl_options = {"UNDO"}  # noqa: RUF012
    filter_glob: bpy.props.StringProperty(default=_IMPORT_FILTER, options={"HIDDEN"})

    def execute(self, context: bpy.types.Context) -> set[str]:
        prefs = _preferences(context)
        source = Path(self.filepath).resolve()
        with tempfile.TemporaryDirectory(prefix="stuntreel-set-") as tmp:
            glb = Path(tmp) / "set.glb"
            command = [
                prefs.stuntreel,
                "set",
                "export-glb",
                str(source),
                "--res",
                prefs.res_dir,
            ]
            if prefs.sidata_dir:
                command += ["--sidata", prefs.sidata_dir]
            command += ["--out", str(glb)]
            try:
                _run(command)
            except subprocess.CalledProcessError as error:
                self.report({"ERROR"}, error.stderr or str(error))
                return {"CANCELLED"}
            bpy.ops.import_scene.gltf(filepath=str(glb))
        try:
            vocab = subprocess.run(  # noqa: S603
                [prefs.stuntreel, "set", "vocab", "--json"],
                check=True,
                capture_output=True,
                text=True,
            )
            context.scene["stuntreel_set_vocab"] = vocab.stdout
        except (subprocess.CalledProcessError, OSError) as error:
            self.report({"WARNING"}, f"Could not load the rule vocabulary: {error}")
        extras = _plain(context.scene.get("stuntreel_set"))
        if isinstance(extras, dict) and isinstance(extras.get("events"), list):
            events.load_events(context.scene, extras["events"])
        for obj in context.scene.objects:
            if "stuntreel_slot" in obj and "_stuntreel_import" not in obj:
                matrix = obj.matrix_world
                obj["_stuntreel_import"] = [
                    matrix[row][col] for row in range(3) for col in range(4)
                ]
        context.scene["stuntreel_set_path"] = str(source)
        return {"FINISHED"}


class StuntSetExport(bpy.types.Operator, ExportHelper):
    """Export the scene's Stunt Island props to a .SET."""

    bl_idname = "export_scene.stunt_set"
    bl_label = "Export Stunt Island set (.SET)"
    filename_ext = ".SET"

    def execute(self, context: bpy.types.Context) -> set[str]:
        prefs = _preferences(context)
        source = context.scene.get("stuntreel_set_path")
        if not source:
            self.report({"ERROR"}, "No imported .SET path in this scene; import one first")
            return {"CANCELLED"}
        base = Path(source).resolve()
        out = Path(self.filepath).resolve()
        with tempfile.TemporaryDirectory(prefix="stuntreel-set-") as tmp:
            dump_path = Path(tmp) / "base.json"
            edits_path = Path(tmp) / "edits.json"
            try:
                _run(
                    [
                        prefs.stuntreel,
                        "set",
                        "dump",
                        str(base),
                        "--out",
                        str(dump_path),
                    ]
                )
            except subprocess.CalledProcessError as error:
                self.report({"ERROR"}, error.stderr or str(error))
                return {"CANCELLED"}
            base_doc = json.loads(dump_path.read_text(encoding="utf-8"))
            props_by_slot: dict[int, dict] = {}
            for obj in context.scene.objects:
                slot = obj.get("stuntreel_slot")
                if slot is None:
                    continue
                props_by_slot[int(slot)] = merge_prop(
                    _object_extras(obj),
                    obj.matrix_world.translation,
                    obj.matrix_world.to_3x3(),
                    _import_baseline(obj),
                )
            event_list = convert.export_events(
                loaded=bool(context.scene.get(events.EVENTS_LOADED)),
                events=events.scene_events(context.scene),
            )
            doc = build_doc(base_doc, _scene_header(context.scene), props_by_slot, event_list)
            edits_path.write_text(json.dumps(doc, indent=2), encoding="utf-8")
            try:
                _run(
                    [
                        prefs.stuntreel,
                        "set",
                        "apply",
                        str(base),
                        str(edits_path),
                        str(out),
                    ]
                )
            except subprocess.CalledProcessError as error:
                self.report({"ERROR"}, error.stderr or str(error))
                return {"CANCELLED"}
        changes = doc_changes(base_doc, doc)
        self.report({"INFO"}, f"Wrote {out.name}: {len(changes)} changed field(s)")
        return {"FINISHED"}


_CLASSES = (StuntSetPreferences, StuntSetImport, StuntSetExport)


def _menu_import(_self: bpy.types.Menu, _context: bpy.types.Context) -> None:
    """Add the import operator to File > Import."""
    _self.layout.operator(StuntSetImport.bl_idname, text="Stunt Island set (.SET)")


def _menu_export(_self: bpy.types.Menu, _context: bpy.types.Context) -> None:
    """Add the export operator to File > Export."""
    _self.layout.operator(StuntSetExport.bl_idname, text="Stunt Island set (.SET)")


def register() -> None:
    """Register the add-on's classes and menu entries."""
    events.register()
    for cls in _CLASSES:
        bpy.utils.register_class(cls)
    bpy.types.TOPBAR_MT_file_import.append(_menu_import)
    bpy.types.TOPBAR_MT_file_export.append(_menu_export)


def unregister() -> None:
    """Remove the menu entries and classes :func:`register` added."""
    bpy.types.TOPBAR_MT_file_export.remove(_menu_export)
    bpy.types.TOPBAR_MT_file_import.remove(_menu_import)
    for cls in reversed(_CLASSES):
        bpy.utils.unregister_class(cls)
    events.unregister()
