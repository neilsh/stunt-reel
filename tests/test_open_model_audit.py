"""Offline tests for `python/scripts/open_model_audit.py` over synthetic git repos."""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import open_model_audit  # noqa: E402
import prop_sheet  # noqa: E402

if TYPE_CHECKING:
    from collections.abc import Mapping

REPO = Path(__file__).resolve().parent.parent

ORDER = 'DEFAULT_PACKS = ("stunt-gen", "baked", "generated", "kenney")\n'
STUNT_GEN = "data/open/packs/stunt-gen"
BAKED = "data/open/packs/baked.toml"
KENNEY = "data/open/packs/kenney.toml"
PROPS = "data/open/props/actors.toml"
SHAPES = "data/open/shapes.csv"
SRC = "crates/stunt-gen/src"
GEN_CODE = "crates/stunt-core/src/world/open_model_gen/a.rs"

TREE_TOML = """\
[[recipe]]
id = 0x1100
recipe = "tree"
seed = 1
params = { lobes = 2 }
"""

BUILDING_TOML = """\
[[recipe]]
id = 0x1101
recipe = "building"
"""

WALL_TOML = """\
[[recipe]]
id = 0x1102
recipe = "wall"
"""

BAKED_TOML = """\
[pack]
keep_orientation = true

[[asset]]
id = 0x1103
models = ["baked/glb/1103.glb"]
"""

KENNEY_TOML = """\
[[asset]]
ids = [0x1104]
models = ["kit/glb/a.glb"]

[[asset]]
id = 0x1105
models = ["composite:pair"]

[[composite]]
name = "pair"
placements = [{ model = "other/glb/c.glb", min = [0, 0, 0], max = [1, 1, 1] }]
"""

LETTERS_TOML = """\
[letters]
dir = "letters/Models"
"""

#: 0x1100-0x1102 recipes, 0x1103 baked, 0x1104/5 kenney, 0x1106 generated, 0x1107 box.
PROP_ROWS = {
    **dict.fromkeys(range(4352, 4358), ""),
    0x1106: 'generator = "gen:one"\n',
    0x1107: "",
}


def props_toml(rows: dict[int, str]) -> str:
    """A ``props/actors.toml`` of ``rows``, each id with its extra lines."""
    body = "".join(f"\n[[prop]]\nid = {i:#06x}\n{extra}" for i, extra in sorted(rows.items()))
    return f'group = "actors"\n{body}'


def shapes_csv(tris: dict[int, int] | None = None, films: int = 0) -> str:
    """A ``shapes.csv`` for the prop ids, ``tris`` overriding a row's triangle count."""
    header = "id,res,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,category,films,tris,near\n"
    rows = "".join(
        f"0x{i:04X},GAME,0,0,0,1,1,1,0,gray,,{films},{(tris or {}).get(i, 10)},0\n"
        for i in PROP_ROWS
    )
    return header + rows


FILES = {
    "python/scripts/prop_sheet.py": ORDER,
    f"{STUNT_GEN}/pack.toml": "[pack]\nkeep_orientation = true\n",
    f"{STUNT_GEN}/tree.toml": TREE_TOML,
    f"{STUNT_GEN}/building.toml": BUILDING_TOML,
    f"{STUNT_GEN}/wall.toml": WALL_TOML,
    BAKED: BAKED_TOML,
    KENNEY: KENNEY_TOML,
    PROPS: props_toml(PROP_ROWS),
    SHAPES: shapes_csv(),
    "data/open/prop_assets.toml": LETTERS_TOML,
    "assets/packs/baked/glb/1103.glb": "model",
    "assets/packs/kit/glb/a.glb": "model",
    "assets/packs/kit/glb/Textures/colormap.png": "pixels",
    "assets/packs/other/glb/c.glb": "model",
    "assets/packs/letters/Models/A.glb": "model",
    f"{SRC}/lib.rs": "mod recipes;\npub use recipes::{building, tree};\n",
    f"{SRC}/recipe.rs": "use crate::recipes::building::MassesError;\nuse crate::recipes::tree;\n",
    f"{SRC}/parts/roof.rs": "// roof\n",
    f"{SRC}/recipes/mod.rs": "pub mod building;\npub mod tree;\npub mod wall;\n",
    f"{SRC}/recipes/tree.rs": "// tree\n",
    f"{SRC}/recipes/building/mod.rs": "// building\n",
    f"{SRC}/recipes/wall.rs": "use crate::recipes::building::{Mass};\n",
    GEN_CODE: "// generator\n",
    "crates/stunt-scene/src/lib.rs": "// scene\n",
}


class Repo:
    """A synthetic git checkout."""

    def __init__(self, root: Path) -> None:
        self.root = root
        root.mkdir()
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.email", "t@example.invalid")
        self.git("config", "user.name", "t")
        self.git("config", "commit.gpgsign", "false")

    def git(self, *args: str) -> str:
        done = subprocess.run(  # noqa: S603
            ["git", *args],  # noqa: S607
            cwd=self.root,
            check=True,
            capture_output=True,
            text=True,
        )
        return done.stdout.strip()

    def write(self, path: str, text: str) -> None:
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")

    def commit(self, edits: Mapping[str, str | None] | None = None) -> str:
        """Applies ``edits`` (``None`` deletes) and commits, returning the SHA."""
        for path, text in (edits or {}).items():
            if text is None:
                (self.root / path).unlink()
            else:
                self.write(path, text)
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", "x")
        return self.git("rev-parse", "HEAD")


@pytest.fixture
def repo(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Repo:
    made = Repo(tmp_path / "repo")
    made.commit(dict(FILES))
    monkeypatch.setattr(open_model_audit, "REPO_ROOT", made.root)
    return made


def manifest_of(out: Path) -> dict[str, Any]:
    manifest: dict[str, Any] = json.loads((out / "manifest.json").read_text(encoding="utf-8"))
    return manifest


def select(
    repo: Repo, edits: Mapping[str, str | None], tmp_path: Path, *extra: str
) -> dict[str, Any]:
    """The manifest of an increment over one commit of ``edits``."""
    base = repo.git("rev-parse", "HEAD")
    repo.commit(edits)
    out = tmp_path / "out"
    assert open_model_audit.main(["select", "--since", base, "--out", str(out), *extra]) == 0
    return manifest_of(out)


def selected(manifest: dict[str, Any]) -> dict[int, list[str]]:
    return {int(k, 16): sorted(v) for k, v in manifest["selected"].items()}


def test_an_unchanged_revision_selects_nothing(repo: Repo, tmp_path: Path) -> None:
    manifest = select(repo, {}, tmp_path)
    assert manifest["selected"] == {}
    assert manifest["triage"] == {}
    assert len(manifest["unchanged"]) == len(PROP_ROWS)
    assert manifest["at"] == repo.git("rev-parse", "HEAD")
    assert manifest["since"] == repo.git("rev-parse", "HEAD~1")
    assert manifest["tool"] == repo.git("rev-parse", "HEAD")


@pytest.mark.parametrize(
    ("old", "new"),
    [("seed = 1", "seed = 2"), ("lobes = 2", "lobes = 3")],
    ids=["seed", "params"],
)
def test_a_seed_or_params_edit_selects_the_row(
    repo: Repo, tmp_path: Path, old: str, new: str
) -> None:
    edits = {f"{STUNT_GEN}/tree.toml": TREE_TOML.replace(old, new)}
    assert selected(select(repo, edits, tmp_path)) == {0x1100: ["row"]}


def test_comment_and_row_order_edits_are_ignored(repo: Repo, tmp_path: Path) -> None:
    first, second = KENNEY_TOML.split("[[asset]]\nid = 0x1105")
    composite_at = second.index("[[composite]]")
    reordered = (
        "# a comment\n[[asset]]\nid = 0x1105"
        + second[:composite_at]
        + first
        + second[composite_at:]
    )
    edits = {KENNEY: reordered, PROPS: "# comment\n" + props_toml(PROP_ROWS)}
    assert selected(select(repo, edits, tmp_path)) == {}


def test_growing_a_models_list_selects_every_id_the_row_covers(repo: Repo, tmp_path: Path) -> None:
    edits = {KENNEY: KENNEY_TOML.replace('["kit/glb/a.glb"]', '["kit/glb/a.glb", "kit/glb/a.glb"]')}
    assert selected(select(repo, edits, tmp_path)) == {0x1104: ["row"]}


def test_an_id_added_to_an_ids_row_selects_only_it(repo: Repo, tmp_path: Path) -> None:
    edits = {KENNEY: KENNEY_TOML.replace("ids = [0x1104]", "ids = [0x1104, 0x1107]")}
    manifest = select(repo, edits, tmp_path)
    assert selected(manifest) == {0x1107: ["winner"]}
    assert manifest["by_pack"] == {"kenney": 1}


def test_a_composite_edit_selects_the_row_that_draws_it(repo: Repo, tmp_path: Path) -> None:
    edits = {KENNEY: KENNEY_TOML.replace("max = [1, 1, 1]", "max = [1, 2, 1]")}
    assert selected(select(repo, edits, tmp_path)) == {0x1105: ["row"]}


def test_declaring_a_rows_off_size_selects_nothing(repo: Repo, tmp_path: Path) -> None:
    table = '[off_size.thin]\nreason = "Thin."\nx = [0.5, 0.6]\n\n'
    edited = f'{table}{TREE_TOML}off_size = "thin"\n'
    assert selected(select(repo, {f"{STUNT_GEN}/tree.toml": edited}, tmp_path)) == {}


def test_a_pack_table_edit_selects_every_id_the_pack_wins(repo: Repo, tmp_path: Path) -> None:
    edits = {f"{STUNT_GEN}/pack.toml": "[pack]\nkeep_orientation = false\n"}
    manifest = select(repo, edits, tmp_path)
    assert selected(manifest) == {i: ["pack"] for i in (0x1100, 0x1101, 0x1102)}
    assert manifest["conservative"] == {"pack": 3}


def test_a_shapes_row_edit_selects_it_and_an_unread_column_does_not(
    repo: Repo, tmp_path: Path
) -> None:
    edits = {SHAPES: shapes_csv({0x1100: 99}, films=7)}
    assert selected(select(repo, edits, tmp_path)) == {0x1100: ["row"]}


def test_a_prop_row_and_a_plane_row_edit_select_their_ids(repo: Repo, tmp_path: Path) -> None:
    repo.commit({"data/open/planes.toml": "[[plane]]\nid = 0x1102\nspan = 1\n"})
    edits = {
        "data/open/planes.toml": "[[plane]]\nid = 0x1102\nspan = 2\n",
        PROPS: props_toml({**PROP_ROWS, 0x1101: 'class = "car"\n'}),
    }
    assert selected(select(repo, edits, tmp_path)) == {0x1101: ["row"], 0x1102: ["row"]}


def test_a_shadowing_row_and_a_fallback_change_the_winner(repo: Repo, tmp_path: Path) -> None:
    edits = {
        BAKED: BAKED_TOML + '\n[[asset]]\nid = 0x1104\nmodels = ["baked/glb/1103.glb"]\n',
        f"{STUNT_GEN}/wall.toml": None,
    }
    manifest = select(repo, edits, tmp_path)
    assert selected(manifest) == {0x1104: ["winner"]}
    # 0x1102 had no other pack to fall back to.
    assert manifest["triage"] == {"0x1102": ["winner"]}
    assert manifest["by_pack"] == {"baked": 1}


def test_a_removed_row_falls_back_to_the_next_pack(repo: Repo, tmp_path: Path) -> None:
    repo.commit({KENNEY: KENNEY_TOML + '\n[[asset]]\nid = 0x1103\nmodels = ["kit/glb/a.glb"]\n'})
    manifest = select(repo, {BAKED: "[pack]\nkeep_orientation = true\n"}, tmp_path)
    assert selected(manifest) == {0x1103: ["winner"]}


def test_removal_to_box_and_a_removed_prop_go_to_triage(
    repo: Repo, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    rows = {k: v for k, v in PROP_ROWS.items() if k != 0x1104}
    edits = {PROPS: props_toml({**rows, 0x1106: ""})}
    manifest = select(repo, edits, tmp_path)
    assert manifest["selected"] == {}
    assert manifest["triage"] == {"0x1104": ["winner"], "0x1106": ["row", "winner"]}
    assert "2 for triage (removed, or drawn only as their box)" in capsys.readouterr().out


def test_a_recipe_file_edit_selects_its_recipe_and_its_importers(
    repo: Repo, tmp_path: Path
) -> None:
    manifest = select(repo, {f"{SRC}/recipes/tree.rs": "// tree 2\n"}, tmp_path)
    assert selected(manifest) == {0x1100: ["source"]}
    assert manifest["conservative"] == {}


@pytest.mark.parametrize(
    "use",
    [
        "use crate::recipes::building::{Mass};",
        "use crate::recipes::{\n    building, tree::Tree,\n};",
        "use super::building::Mass;",
        "use crate::building::Mass;",
        "use crate::{\n    building::Mass, prelude::*,\n};",
    ],
    ids=["path", "grouped", "super", "reexport", "grouped-reexport"],
)
def test_a_recipe_another_recipe_imports_selects_both(repo: Repo, tmp_path: Path, use: str) -> None:
    repo.commit({f"{SRC}/recipes/wall.rs": f"{use}\n"})
    edits = {f"{SRC}/recipes/building/masses.rs": "// masses\n"}
    manifest = select(repo, edits, tmp_path)
    assert selected(manifest) == {0x1101: ["source"], 0x1102: ["source"]}
    assert manifest["conservative"] == {"source": 1}


@pytest.mark.parametrize(
    ("file", "use"),
    [
        ("parts/roof.rs", "use crate::recipes::building::Mass;"),
        ("parts/roof.rs", "use crate::{building, colour::Colour};"),
        ("solid.rs", "use super::building::Mass;"),
        ("solid.rs", "use super::{building};"),
        ("parts/mod.rs", "use super::building::Mass;"),
        ("parts/roof.rs", "use super::super::building::Mass;"),
        ("parts/roof.rs", "use crate::{\n    // one; two\n    building,\n};"),
        ("parts/roof.rs", "use crate::*;\nuse building::Mass;"),
        ("parts/roof.rs", "use crate::recipes as shapes;"),
    ],
    ids=[
        "path",
        "reexport",
        "root-super",
        "root-super-group",
        "folder-super",
        "super-super",
        "comment-in-group",
        "glob",
        "renamed",
    ],
)
def test_a_recipe_a_shared_file_imports_counts_as_shared_code(
    repo: Repo, tmp_path: Path, file: str, use: str
) -> None:
    repo.commit({f"{SRC}/{file}": f"{use}\n"})
    manifest = select(repo, {f"{SRC}/recipes/building/mod.rs": "// building 2\n"}, tmp_path)
    assert selected(manifest) == {
        0x1100: ["shared"],
        0x1101: ["shared", "source"],
        0x1102: ["shared", "source"],
    }


@pytest.mark.parametrize(
    "use",
    ["use crate::{parts::wall::strip, colour::Colour};", "use super::wall::strip;"],
    ids=["grouped-part", "sibling-part"],
)
def test_a_part_named_like_a_recipe_is_not_an_import_of_it(
    repo: Repo, tmp_path: Path, use: str
) -> None:
    repo.commit({f"{SRC}/parts/roof.rs": f"{use}\n"})
    manifest = select(repo, {f"{SRC}/recipes/wall.rs": "// wall 2\n"}, tmp_path)
    assert selected(manifest) == {0x1102: ["source"]}


@pytest.mark.parametrize(
    "path", [f"{SRC}/parts/roof.rs", f"{SRC}/recipes/mod.rs", f"{SRC}/recipes/helper.rs"]
)
def test_a_shared_stunt_gen_file_selects_every_recipe_winner(
    repo: Repo, tmp_path: Path, path: str
) -> None:
    manifest = select(repo, {path: "// changed\n"}, tmp_path)
    assert selected(manifest) == {i: ["shared"] for i in (0x1100, 0x1101, 0x1102)}
    assert manifest["conservative"] == {"shared": 3}


@pytest.mark.parametrize(
    ("path", "ids", "conservative"),
    [
        ("assets/packs/baked/glb/1103.glb", [0x1103], {}),
        ("assets/packs/other/glb/c.glb", [0x1105], {}),
        ("assets/packs/kit/glb/Textures/colormap.png", [0x1104], {"source": 1}),
        ("assets/packs/letters/Models/A.glb", [], {}),
    ],
    ids=["model", "composite-model", "texture", "unused-letters"],
)
def test_a_committed_asset_edit_selects_the_ids_drawing_it(
    repo: Repo, tmp_path: Path, path: str, ids: list[int], conservative: dict[str, int]
) -> None:
    manifest = select(repo, {path: "changed"}, tmp_path)
    assert selected(manifest) == {i: ["source"] for i in ids}
    assert manifest["conservative"] == conservative


def test_a_row_texture_edit_selects_its_row(repo: Repo, tmp_path: Path) -> None:
    textured = KENNEY_TOML.replace(
        'models = ["kit/glb/a.glb"]', 'models = ["kit/glb/a.glb"]\ntexture = "skins/red.png"'
    )
    repo.commit({KENNEY: textured, "assets/packs/skins/red.png": "red"})
    manifest = select(repo, {"assets/packs/skins/red.png": "blue"}, tmp_path)
    assert selected(manifest) == {0x1104: ["source"]}


def test_a_generator_code_edit_selects_generated_and_split_winners(
    repo: Repo, tmp_path: Path
) -> None:
    split = KENNEY_TOML.replace("ids = [0x1104]", "split = true\nids = [0x1104]")
    repo.commit({KENNEY: split})
    manifest = select(repo, {GEN_CODE: "// generator 2\n"}, tmp_path)
    assert selected(manifest) == {0x1104: ["source"], 0x1106: ["source"]}
    assert manifest["conservative"] == {"source": 2}


def test_a_letter_glyph_edit_selects_the_letter_props(repo: Repo, tmp_path: Path) -> None:
    repo.commit({PROPS: props_toml({**PROP_ROWS, 0x1106: 'generator = "letter:A"\n'})})
    manifest = select(repo, {"assets/packs/letters/Models/A.glb": "new"}, tmp_path)
    assert selected(manifest) == {0x1106: ["source"]}


def test_a_letter_folder_change_selects_the_letter_props(repo: Repo, tmp_path: Path) -> None:
    repo.commit({PROPS: props_toml({**PROP_ROWS, 0x1106: 'generator = "letter:A"\n'})})
    edits = {"data/open/prop_assets.toml": LETTERS_TOML.replace("letters/Models", "serif/Models")}
    manifest = select(repo, edits, tmp_path)
    assert selected(manifest) == {0x1106: ["source"]}
    assert manifest["out_of_scope"] == ["data/open/prop_assets.toml"]


@pytest.mark.parametrize(
    "anchors",
    ["[[1, 2, 4]]", "[[1, 2, 3], [254, 217, 99]]", "[]"],
    ids=["edited", "added", "emptied"],
)
def test_a_palette_anchor_change_selects_every_winner(
    repo: Repo, tmp_path: Path, anchors: str
) -> None:
    repo.commit({"data/open/palette.toml": "anchors = [[1, 2, 3]]\n"})
    manifest = select(repo, {"data/open/palette.toml": f"anchors = {anchors}\n"}, tmp_path)
    assert selected(manifest) == {i: ["shared"] for i in range(0x1100, 0x1107)}
    assert manifest["conservative"] == {"shared": 7}
    assert manifest["triage"] == {"0x1107": ["shared"]}
    assert manifest["out_of_scope"] == []


def test_a_palette_comment_edit_selects_nothing(repo: Repo, tmp_path: Path) -> None:
    repo.commit({"data/open/palette.toml": "anchors = [[1, 2, 3]]\n"})
    edits = {"data/open/palette.toml": "# olive\nanchors = [\n  [1, 2, 3], # one\n]\n"}
    manifest = select(repo, edits, tmp_path)
    assert manifest["selected"] == {}
    assert manifest["triage"] == {}


def test_a_default_order_change_selects_the_ids_it_moves(repo: Repo, tmp_path: Path) -> None:
    repo.commit({KENNEY: KENNEY_TOML + '\n[[asset]]\nid = 0x1106\nmodels = ["kit/glb/a.glb"]\n'})
    order = 'GENERATED = "generated"\nDEFAULT_PACKS = ("stunt-gen", "baked", "kenney", GENERATED)\n'
    manifest = select(repo, {"python/scripts/prop_sheet.py": order}, tmp_path)
    assert selected(manifest) == {0x1106: ["shared", "winner"]}


def test_renderer_and_assembly_edits_are_listed_out_of_scope(repo: Repo, tmp_path: Path) -> None:
    edits = {
        "crates/stunt-scene/src/lib.rs": "// scene 2\n",
        "data/open/hills.toml": "# hills\n",
    }
    manifest = select(repo, edits, tmp_path)
    assert manifest["selected"] == {}
    assert manifest["out_of_scope"] == [
        "crates/stunt-scene/src/lib.rs",
        "data/open/hills.toml",
    ]


def test_assembly_code_beside_the_generator_is_also_listed(repo: Repo, tmp_path: Path) -> None:
    assembly = "crates/stunt-core/src/world/open_model.rs"
    manifest = select(repo, {assembly: "// assembly\n", GEN_CODE: "// generator 2\n"}, tmp_path)
    assert selected(manifest) == {0x1106: ["source"]}
    assert manifest["out_of_scope"] == [assembly]


@pytest.mark.usefixtures("repo")
def test_all_selects_every_mapped_id(tmp_path: Path) -> None:
    out = tmp_path / "out"
    assert open_model_audit.main(["select", "--all", "--out", str(out)]) == 0
    manifest = manifest_of(out)
    assert manifest["since"] is None
    assert selected(manifest) == {i: ["full"] for i in PROP_ROWS}
    assert manifest["by_pack"] == {
        "stunt-gen": 3,
        "baked": 1,
        "kenney": 2,
        "generated": 1,
        "box": 1,
    }


@pytest.mark.usefixtures("repo")
def test_pack_drawn_keeps_generated_and_box_ids_aside(tmp_path: Path) -> None:
    out = tmp_path / "out"
    assert open_model_audit.main(["select", "--all", "--pack-drawn", "--out", str(out)]) == 0
    manifest = manifest_of(out)
    assert sorted(selected(manifest)) == list(range(0x1100, 0x1106))
    assert manifest["carried"] == ["0x1106", "0x1107"]


def test_since_must_be_an_ancestor(
    repo: Repo, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    repo.git("checkout", "-q", "-b", "side")
    side = repo.commit({"x": "x"})
    repo.git("checkout", "-q", "main")
    repo.commit({"y": "y"})
    out = str(tmp_path / "out")
    assert open_model_audit.main(["select", "--since", side, "--out", out]) == 2
    assert "not an ancestor" in capsys.readouterr().err


def test_a_shallow_clone_missing_since_names_unshallow(
    repo: Repo,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    first = repo.git("rev-parse", "HEAD")
    repo.commit({"x": "x"})
    shallow = tmp_path / "shallow"
    subprocess.run(  # noqa: S603
        ["git", "clone", "-q", "--depth", "1", repo.root.as_uri(), str(shallow)],  # noqa: S607
        check=True,
    )
    monkeypatch.setattr(open_model_audit, "REPO_ROOT", shallow)
    out = str(tmp_path / "out")
    assert open_model_audit.main(["select", "--since", first, "--out", out]) == 2
    assert "git fetch --unshallow" in capsys.readouterr().err


def test_a_pre_pack_layout_since_names_all(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo = Repo(tmp_path / "old")
    old = repo.commit({PROPS: props_toml(PROP_ROWS)})
    repo.commit(dict(FILES))
    monkeypatch.setattr(open_model_audit, "REPO_ROOT", repo.root)
    out = str(tmp_path / "out")
    assert open_model_audit.main(["select", "--since", old, "--out", out]) == 2
    assert "--all" in capsys.readouterr().err


def test_a_template_row_since_names_all(
    repo: Repo, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    old = repo.commit({f"{STUNT_GEN}/tree.toml": "[[template]]\nid = 0x1100\n"})
    repo.commit({f"{STUNT_GEN}/tree.toml": TREE_TOML})
    out = str(tmp_path / "out")
    assert open_model_audit.main(["select", "--since", old, "--out", out]) == 2
    assert "--all" in capsys.readouterr().err


class Draws:
    """A stand-in for ``blind_sheet.main`` writing the files a draw writes."""

    def __init__(self) -> None:
        self.calls: list[list[str]] = []
        self.fail_on: int | None = None

    def __call__(self, argv: list[str]) -> int:
        self.calls.append(argv)
        if self.fail_on == len(self.calls):
            return 1
        out = Path(argv[argv.index("--out") + 1])
        (out / "labelled").mkdir(parents=True, exist_ok=True)
        for name in ("blind-01.png", "labelled/blind-01.png", "key.csv"):
            (out / name).write_text(name, encoding="utf-8")
        return 0

    def option(self, call: int, name: str) -> str:
        argv = self.calls[call]
        return argv[argv.index(name) + 1]


@pytest.fixture
def draws(monkeypatch: pytest.MonkeyPatch) -> Draws:
    stub = Draws()
    monkeypatch.setattr(open_model_audit.blind_sheet, "main", stub)
    return stub


@pytest.fixture
def full(repo: Repo, tmp_path: Path) -> Path:
    """A ``--all`` manifest of the eight props."""
    assert repo.root == open_model_audit.REPO_ROOT
    out = tmp_path / "out"
    assert open_model_audit.main(["select", "--all", "--out", str(out)]) == 0
    return out / "manifest.json"


def test_draw_batches_build_once_and_split_grader_from_coordinator(
    full: Path, draws: Draws
) -> None:
    assert open_model_audit.main(["draw", str(full), "--batch", "3", "--seed", "40"]) == 0
    assert len(draws.calls) == 3
    assert ["--no-build" in call for call in draws.calls] == [False, True, True]
    assert [draws.option(i, "--seed") for i in range(3)] == ["40", "41", "42"]
    assert draws.option(0, "--ids") == "0x1100,0x1101,0x1102"
    assert (draws.option(0, "--rows"), draws.option(0, "--tile")) == ("10", "160")
    out = full.parent
    for batch in ("batch-01", "batch-02", "batch-03"):
        assert [p.name for p in (out / "grader" / batch).iterdir()] == ["blind-01.png"]
        assert (out / "coordinator" / batch / "key.csv").is_file()
    recorded = manifest_of(out)["draw"]
    assert [b["seed"] for b in recorded["batches"]] == [40, 41, 42]


def test_draw_resumes_past_a_finished_batch_with_its_seed(full: Path, draws: Draws) -> None:
    draws.fail_on = 2
    assert open_model_audit.main(["draw", str(full), "--batch", "3"]) == 1
    seed = draws.option(1, "--seed")
    draws.fail_on = None
    draws.calls.clear()
    assert open_model_audit.main(["draw", str(full)]) == 0
    assert len(draws.calls) == 2
    assert draws.option(0, "--seed") == seed
    assert ["--no-build" in call for call in draws.calls] == [False, True]


@pytest.mark.usefixtures("draws")
def test_draw_refuses_another_batch_size_on_resume(full: Path) -> None:
    assert open_model_audit.main(["draw", str(full), "--batch", "3"]) == 0
    assert open_model_audit.main(["draw", str(full), "--batch", "4"]) == 2


@pytest.mark.usefixtures("draws")
def test_select_refuses_a_folder_already_drawn(full: Path) -> None:
    assert open_model_audit.main(["draw", str(full)]) == 0
    assert open_model_audit.main(["select", "--all", "--out", str(full.parent)]) == 2


@pytest.mark.parametrize("change", ["dirty", "untracked", "head"])
def test_draw_refuses_a_tree_other_than_at(
    repo: Repo, full: Path, draws: Draws, change: str
) -> None:
    if change == "dirty":
        repo.write(SHAPES, shapes_csv({0x1100: 3}))
    elif change == "untracked":
        repo.write("data/open/packs/extra.toml", "")
    else:
        repo.commit()
    assert open_model_audit.main(["draw", str(full)]) == 2
    assert draws.calls == []


def test_an_empty_selection_draws_nothing(repo: Repo, tmp_path: Path, draws: Draws) -> None:
    select(repo, {}, tmp_path)
    assert open_model_audit.main(["draw", str(tmp_path / "out" / "manifest.json")]) == 0
    assert draws.calls == []


def rust_default_order(source: str) -> tuple[str, ...]:
    """``PackOrder::DEFAULT``'s names, as ``source``, the text of ``packs/mod.rs``, defines them.

    Fails unless every entry is a string literal or a ``&str`` constant of ``source``, and they
    number what the array's type declares.
    """
    block = re.search(
        r"^ *pub const DEFAULT: \[&str; (\d+)\] = \[(.*?)\];", source, re.DOTALL | re.MULTILINE
    )
    assert block is not None, "no PackOrder::DEFAULT array"
    constants = dict(
        re.findall(r'^(?:pub(?:\(\w+\))? )?const (\w+): &str = "([^"\\]*)";', source, re.MULTILINE)
    )
    names = []
    for item in filter(None, (part.strip() for part in block[2].split(","))):
        literal = re.fullmatch(r'"([^"\\]*)"', item)
        assert literal or item in constants, f"cannot resolve DEFAULT entry {item!r}"
        names.append(literal[1] if literal else constants[item])
    assert len(names) == int(block[1]), f"read {len(names)} of {block[1]} DEFAULT entries: {names}"
    return tuple(names)


def test_the_rust_order_reader_resolves_a_constant_from_the_rust_source() -> None:
    source = """
pub const BUILT_IN: &str = "other";
    pub const DEFAULT: [&str; 2] = [
        "first",
        BUILT_IN,
    ];
"""
    assert rust_default_order(source) == ("first", "other")


@pytest.mark.parametrize(
    ("source", "message"),
    [
        ('pub const DEFAULT: &[&str] = &["a"];', "no PackOrder::DEFAULT"),
        ('pub const DEFAULT: [&str; 2] = ["a", other::B];', "cannot resolve"),
        ('pub const DEFAULT: [&str; 2] = ["a"];', "read 1 of 2"),
    ],
    ids=["shape", "constant", "count"],
)
def test_the_rust_order_reader_fails_closed(source: str, message: str) -> None:
    with pytest.raises(AssertionError, match=message):
        rust_default_order(source)


@pytest.mark.docs
def test_the_rust_default_order_matches_the_python_one() -> None:
    """The player's default packs are the prop sheet's, in membership and precedence.

    ``stunt-scene``'s ``the_default_order_is_the_default_constant`` ties ``PackOrder::default()``
    to the constant read here.
    """
    source = (REPO / "crates/stunt-scene/src/packs/mod.rs").read_text(encoding="utf-8")
    rust = rust_default_order(source)
    python = prop_sheet.DEFAULT_PACKS
    assert rust == python, (
        f"default pack orders differ\nRust PackOrder::DEFAULT: {rust}\n"
        f"Python prop_sheet.DEFAULT_PACKS: {python}"
    )
