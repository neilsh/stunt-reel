"""Keep sand3d pack modules hashable: a module must not read more than its bytes and imports."""

from __future__ import annotations

import ast
import importlib.util
import sys
import types
from pathlib import Path
lazy from collections.abc import Callable

lazy import pytest

ROOT = Path(__file__).resolve().parents[1]
PACK = ROOT / "assets/packs/sand3d"

ALLOWED_IMPORTS = {"sand3d", "math", "dataclasses", "typing", "__future__"}
FORBIDDEN_NAMES = {
    "open",
    "exec",
    "eval",
    "compile",
    "__import__",
    "globals",
    "Path",
    "os",
    "sys",
    "random",
    "time",
    "numpy",
    "importlib",
    "subprocess",
}
ROUND = {
    "cylinder",
    "cone",
    "sphere",
    "revolve",
    "tube",
    "torus",
    "dome",
    "circle",
    "ellipse",
    "slot",
    "superellipse",
    "wire",
    "sweep",
    "loft",
    "body",
}


def _at(path: Path, pack: Path, line: int, text: str) -> str:
    return f"{path.relative_to(pack).as_posix()}:{line}: {text}"


def _is_pack_module(pack: Path, name: str) -> bool:
    return (pack / name / "__init__.py").is_file() or (pack / f"{name}.py").is_file()


def _import_violations(path: Path, pack: Path, tree: ast.Module) -> list[str]:
    out: list[str] = []
    for node in ast.walk(tree):
        if isinstance(node, ast.ImportFrom):
            if node.level:
                out.append(_at(path, pack, node.lineno, "relative import"))
                continue
            tops = [(node.module or "").partition(".")[0]]
        elif isinstance(node, ast.Import):
            tops = [alias.name.partition(".")[0] for alias in node.names]
        else:
            continue
        for top in dict.fromkeys(tops):
            if top and top not in ALLOWED_IMPORTS and not _is_pack_module(pack, top):
                out.append(_at(path, pack, node.lineno, f"imports {top}"))
    return out


def _name_violations(path: Path, pack: Path, tree: ast.Module) -> list[str]:
    return [
        _at(path, pack, node.lineno, f"uses {node.id}")
        for node in ast.walk(tree)
        if isinstance(node, ast.Name) and node.id in FORBIDDEN_NAMES
    ]


def _parents(tree: ast.Module) -> dict[ast.AST, ast.AST]:
    return {child: parent for parent in ast.walk(tree) for child in ast.iter_child_nodes(parent)}


def _is_facets_call(node: ast.expr) -> bool:
    if not isinstance(node, ast.Call):
        return False
    func = node.func
    if isinstance(func, ast.Name):
        return func.id == "facets"
    return isinstance(func, ast.Attribute) and func.attr == "facets"


def _within_function(node: ast.AST, parents: dict[ast.AST, ast.AST]) -> bool:
    current = parents.get(node)
    while current is not None:
        if isinstance(current, (ast.FunctionDef, ast.AsyncFunctionDef, ast.Lambda)):
            return True
        current = parents.get(current)
    return False


def _inside_facets_with(node: ast.AST, parents: dict[ast.AST, ast.AST]) -> bool:
    child = node
    current = parents.get(child)
    while current is not None:
        if (
            isinstance(current, ast.With)
            and any(_is_facets_call(item.context_expr) for item in current.items)
            and any(child is stmt for stmt in current.body)
        ):
            return True
        child = current
        current = parents.get(current)
    return False


def _facets_violations(
    path: Path, pack: Path, tree: ast.Module, parents: dict[ast.AST, ast.AST]
) -> list[str]:
    out: list[str] = []
    for node in ast.walk(tree):
        if isinstance(node, ast.ImportFrom) and node.module == "sand3d":
            out.extend(
                _at(path, pack, node.lineno, f"imports {alias.name} by name")
                for alias in node.names
                if alias.name in ROUND or alias.name == "*"
            )
        if (
            isinstance(node, ast.Call)
            and _is_facets_call(node)
            and not _within_function(node, parents)
        ):
            out.append(_at(path, pack, node.lineno, "facets at module level"))
        if (
            isinstance(node, ast.Attribute)
            and node.attr in ROUND
            and not _inside_facets_with(node, parents)
        ):
            out.append(
                _at(path, pack, node.lineno, f"{node.attr} outside a with s3d.facets(n): block")
            )
    return out


def problems(path: Path, pack: Path) -> list[str]:
    """Every rule this module breaks, each prefixed with its pack-relative path and line."""
    tree = ast.parse(path.read_bytes(), filename=str(path))
    parents = _parents(tree)
    return [
        *_import_violations(path, pack, tree),
        *_name_violations(path, pack, tree),
        *_facets_violations(path, pack, tree, parents),
    ]


def pack_modules() -> list[Path]:
    """Every Python file under the pack, sorted."""
    return sorted(PACK.rglob("*.py"))


def test_pack_modules_stay_hashable() -> None:
    """The pack has modules and every one passes every rule."""
    modules = pack_modules()
    assert modules
    messages = [message for path in modules for message in problems(path, PACK)]
    assert not messages, "\n".join(messages)


def test_pack_modules_import_without_blender(monkeypatch: pytest.MonkeyPatch) -> None:
    """Importing a pack module calls nothing on sand3d, so it needs no Blender."""
    calls: list[str] = []

    def missing(name: str) -> Callable[..., None]:
        def record(*_args: object, **_kwargs: object) -> None:
            calls.append(name)

        return record

    stub = types.ModuleType("sand3d")
    stub.__dict__["__getattr__"] = missing
    monkeypatch.setitem(sys.modules, "sand3d", stub)
    monkeypatch.syspath_prepend(str(PACK))
    before = set(sys.modules)
    modules = pack_modules()
    assert modules
    for index, path in enumerate(modules):
        spec = importlib.util.spec_from_file_location(f"sand3d_pack_{index}", path)
        assert spec is not None
        assert spec.loader is not None
        module = importlib.util.module_from_spec(spec)
        monkeypatch.setitem(sys.modules, spec.name, module)
        spec.loader.exec_module(module)
    assert not calls, f"pack modules call sand3d during import: {calls}"
    packages = {path.relative_to(PACK).parts[0] for path in modules if path.parent != PACK}
    for name in set(sys.modules) - before:
        if name.partition(".")[0] in packages:
            monkeypatch.delitem(sys.modules, name, raising=False)


def _bad(tmp_path: Path, source: str) -> list[str]:
    (tmp_path / "parts").mkdir()
    (tmp_path / "parts/__init__.py").write_text("")
    (tmp_path / "templates").mkdir()
    path = tmp_path / "templates/bad.py"
    path.write_text(source)
    return problems(path, tmp_path)


def test_rule_a_rejects_a_foreign_import(tmp_path: Path) -> None:
    """Importing os breaks rule a."""
    messages = _bad(tmp_path, "import os\n")
    assert len(messages) == 1
    assert "imports os" in messages[0]


def test_rule_a_rejects_a_relative_import(tmp_path: Path) -> None:
    """A relative import breaks rule a."""
    messages = _bad(tmp_path, "from . import box\n")
    assert len(messages) == 1
    assert "relative import" in messages[0]


def test_rule_b_rejects_a_forbidden_name(tmp_path: Path) -> None:
    """Calling open inside a function breaks rule b."""
    messages = _bad(tmp_path, 'def f():\n    x = open("f")\n')
    assert len(messages) == 1
    assert "uses open" in messages[0]


def test_rule_c_rejects_facets_at_module_level(tmp_path: Path) -> None:
    """Calling facets outside a function breaks rule c."""
    messages = _bad(tmp_path, "import sand3d as s3d\ns3d.facets(8)\n")
    assert len(messages) == 1
    assert "facets at module level" in messages[0]


def test_rule_d_rejects_a_round_outside_a_facets_with(tmp_path: Path) -> None:
    """Calling cone outside a with facets block breaks rule d."""
    messages = _bad(
        tmp_path, 'import sand3d as s3d\ndef f():\n    return s3d.cone("c", d=1, h=1)\n'
    )
    assert len(messages) == 1
    assert "cone outside a with s3d.facets(n): block" in messages[0]


def test_a_good_module_passes(tmp_path: Path) -> None:
    """A module using only allowed imports and a facets block breaks no rule."""
    source = (
        "import math\n"
        "from dataclasses import dataclass\n"
        "import sand3d as s3d\n"
        "from parts import box\n"
        "\n"
        "def wheel(d):\n"
        "    with s3d.facets(8):\n"
        '        return s3d.cylinder("w", d=d, h=math.pi)\n'
    )
    assert _bad(tmp_path, source) == []


def test_rule_d_rejects_a_round_verb_imported_by_name(tmp_path: Path) -> None:
    """A round verb imported by name could be called where the lint can't see it."""
    messages = _bad(tmp_path, "from sand3d import cylinder\n")
    assert any("imports cylinder by name" in m for m in messages)


def test_rule_d_rejects_a_round_verb_referenced_outside_a_facets_with(tmp_path: Path) -> None:
    """Holding a round verb in a name counts as using it."""
    messages = _bad(tmp_path, "import sand3d as s3d\ndef f():\n    c = s3d.cone\n    return c()\n")
    assert any("cone outside a with s3d.facets(n): block" in m for m in messages)


def _load(monkeypatch: pytest.MonkeyPatch, relative: str) -> types.ModuleType:
    """The pack module at `relative`, imported with a stub sand3d."""
    monkeypatch.setitem(sys.modules, "sand3d", types.ModuleType("sand3d"))
    monkeypatch.syspath_prepend(str(PACK))
    spec = importlib.util.spec_from_file_location(f"sand3d_pack_{relative}", PACK / relative)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_tree_balls_spend_what_the_other_pieces_leave_biggest_first(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Each ball starts cheapest; the biggest go finer while the budget pays."""
    tree = _load(monkeypatch, "templates/tree.py")
    trunk = ("solid", "trunk", [[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1]])  # 4 triangles
    big = ("ball", 0, 1, 0, 1, 0, 1, "foliage")
    small = ("ball", 0, 0.5, 0, 0.5, 0, 0.5, "foliage")
    pieces = (trunk, small, big)
    assert tree.ball_detail(pieces, 4 + 16 + 16) == {1: 16, 2: 16}
    assert tree.ball_detail(pieces, 4 + 16 + 20) == {1: 16, 2: 20}
    assert tree.ball_detail(pieces, 4 + 20 + 80) == {1: 20, 2: 80}


def test_every_tree_ball_reaches_its_box_on_each_axis(monkeypatch: pytest.MonkeyPatch) -> None:
    """A ball's corners are a closed hull of its triangles, as far out each way on every axis, so
    stretching them to a box fills it."""
    parts = _load(monkeypatch, "parts/tree.py")
    for tris in parts.BALL_TRIS:
        points = parts.ball_points(tris)
        assert len(points) == tris // 2 + 2  # a closed hull of n corners has 2n - 4 faces
        for axis in range(3):
            span = [p[axis] for p in points]
            assert min(span) == pytest.approx(-max(span))


def test_a_varied_tree_still_reaches_0_and_1_on_each_axis(monkeypatch: pytest.MonkeyPatch) -> None:
    """The seed's nudges change the pieces, the same way each time, and `fill` restretches them."""
    tree = _load(monkeypatch, "templates/tree.py")
    trunk = ("solid", "trunk", [[0.4, 0.4, 0], [0.6, 0.4, 0], [0.5, 0.6, 0], [0.5, 0.5, 0.5]])
    crown = ("ball", 0, 1, 0, 1, 0.3, 1, "#4c6a1e")
    pieces = (trunk, crown, ("ball", 0.2, 0.6, 0.1, 0.5, 0.5, 0.9, "#4c6a1e"))
    varied = tree.fill(tree.vary(pieces, 0x0361))
    assert varied == tree.fill(tree.vary(pieces, 0x0361))
    assert varied != tree.fill(list(pieces))
    points = [p for piece in varied for p in tree.corners_of(piece)]
    for axis in range(3):
        assert min(p[axis] for p in points) == 0
        assert max(p[axis] for p in points) == 1


def _tier(half: float, z0: float, z1: float) -> tuple[object, ...]:
    """A square pine tier about (0.5, 0.5): four base corners at `z0`, its apex at `z1`."""
    lo, hi = 0.5 - half, 0.5 + half
    base = [[lo, lo, z0], [hi, lo, z0], [hi, hi, z0], [lo, hi, z0]]
    return ("solid", "#204020", [*base, [0.5, 0.5, z1]])


def test_every_other_pine_tier_turns_out_to_root_two_held_to_the_bottom_tier(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A turned tier's diamond reaches half-side x sqrt 2, but no wider than the bottom tier."""
    tree = _load(monkeypatch, "templates/tree.py")
    trunk = (
        "solid",
        "#604020",
        [[0.45, 0.45, 0], [0.55, 0.45, 0], [0.5, 0.55, 0], [0.5, 0.5, 0.2]],
    )
    narrow = (trunk, _tier(0.5, 0.1, 0.5), _tier(0.2, 0.4, 0.8), _tier(0.1, 0.7, 1))
    wide = (trunk, _tier(0.4, 0.1, 0.5), _tier(0.35, 0.4, 1))
    for pieces, half in ((narrow, 0.2 * 2**0.5), (wide, 0.4)):
        turned = tree.vary(pieces, 0x0361)[2][2]
        assert [v for p in turned[:4] for v in p[:2]] == pytest.approx(
            [0.5 + half, 0.5, 0.5, 0.5 + half, 0.5 - half, 0.5, 0.5, 0.5 - half]
        )
    assert tree.vary(narrow, 0x0361)[1][2] == narrow[1][2]  # the bottom tier keeps its square
    assert tree.vary(narrow, 0x0361)[3][2] == narrow[3][2]


def test_varied_foliage_only_shades_darker_and_wood_only_lighter(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A lighter olive lands on grass green and a darker trunk on blue-grey, so balls and crowns
    shade darker or stay, solids and leaves lighter or stay."""
    tree = _load(monkeypatch, "templates/tree.py")
    trunk = ("solid", "#604020", [[0.4, 0.4, 0], [0.6, 0.4, 0], [0.5, 0.6, 0], [0.5, 0.5, 1]])
    frond = ("leaf", "#305018", [[0, 0, 1], [1, 0, 1], [0.5, 1, 0.9]])
    ball = ("ball", 0, 1, 0, 1, 0.3, 1, "#647718")
    crown = ("crown", "#647718", [[0, 0, 0.3], [1, 0, 0.3], [0.5, 1, 0.3], [0.5, 0.5, 1]])
    pieces = (trunk, frond, ball, crown)
    changed = [0, 0, 0, 0]
    for seed in range(100):
        for k, piece in enumerate(tree.vary(pieces, seed)):
            was = tree.shade(str(pieces[k][-1 if k == 2 else 1]), 1)
            now = str(piece[-1 if k == 2 else 1])
            channels = [(int(was[i : i + 2], 16), int(now[i : i + 2], 16)) for i in (1, 3, 5)]
            darker = k >= 2
            assert all(
                (after <= before) if darker else (after >= before) for before, after in channels
            )
            changed[k] += now != was
    assert min(changed) > 50


def test_a_hull_outline_runs_bow_point_to_full_beam_to_transom(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A hull's half outline starts at the bow's point, reaches full beam and ends at the transom,
    so its hull fills the box's width and length."""
    hull = _load(monkeypatch, "parts/hull.py")
    for steps in (2, 3):
        outline = hull.half_plan(0.4, 0.7, steps)
        assert outline[0] == (0, 0)
        assert outline[-1] == (0.7, 1.0)
        assert max(u for u, _ in outline) == 1
        assert [v for _, v in outline] == sorted(v for _, v in outline)


def test_a_batten_is_the_sail_cut_between_two_heights(monkeypatch: pytest.MonkeyPatch) -> None:
    """Clipping a sail's outline keeps the part between the heights, its sides on the outline."""
    hull = _load(monkeypatch, "parts/hull.py")
    strip = hull.clip([(0, 0), (1, 0), (0, 1)], 0.4, 0.6)
    assert sorted(strip) == pytest.approx(sorted([(0, 0.4), (0.6, 0.4), (0.4, 0.6), (0, 0.6)]))
