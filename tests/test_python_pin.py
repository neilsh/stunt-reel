"""The scripts a task runs on bare `python` take the pinned Python, never whichever PATH finds first.

``ensure``, ``init`` and ``seed`` run ``worktree_init.py`` with a bare ``python`` while the package
it imports uses ``lazy from`` (Python 3.15), so a 3.14 first on PATH died with a ``SyntaxError``
before a line of the script ran (issue #854). The gate tasks run ``gate.py`` the same way, so it
takes the same guard before it loads a ``stunt_reel`` module (issue #884).
"""

from __future__ import annotations

import ast
import os
import re
import sys
from pathlib import Path
lazy from collections.abc import Iterator

import gate
import pytest
import python_pin

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS = ROOT / "python" / "scripts"

# The fake interpreters are a .cmd on Windows and a shell script elsewhere, so the Windows smoke
# job runs this module too.
pytestmark = pytest.mark.windows


def _fake_executable(
    folder: Path, name: str, *, version: str, status: int = 0, record: Path | None = None
) -> Path:
    """An executable *name* that answers ``--version`` with *version*, else exits *status*.

    With *record*, it appends the arguments of each other run to that file.
    """
    folder.mkdir(parents=True, exist_ok=True)
    if os.name == "nt":
        path = folder / f"{name}.cmd"
        path.write_text(
            f'@echo off\r\nif "%~1"=="--version" (\r\n  echo {version}\r\n  exit /b 0\r\n)\r\n'
            + (f'echo %* >>"{record}"\r\n' if record is not None else "")
            + f"exit /b {status}\r\n",
            encoding="ascii",
        )
    else:
        path = folder / name
        path.write_text(
            "#!/bin/sh\n"
            'if [ "$1" = "--version" ]; then\n'
            f"  echo '{version}'\n"
            "  exit 0\n"
            "fi\n"
            + (f"printf '%s\\n' \"$*\" >> '{record}'\n" if record is not None else "")
            + f"exit {status}\n",
            encoding="utf-8",
        )
        path.chmod(0o755)
    return path


def _fake_mise(folder: Path, python: Path, *, status: int = 0) -> Path:
    """An executable mise whose ``which python`` prints *python*."""
    folder.mkdir(parents=True, exist_ok=True)
    if os.name == "nt":
        path = folder / "mise.cmd"
        path.write_text(f"@echo {python}\r\n@exit /b {status}\r\n", encoding="ascii")
    else:
        path = folder / "mise"
        path.write_text(f"#!/bin/sh\necho '{python}'\nexit {status}\n", encoding="utf-8")
        path.chmod(0o755)
    return path


def test_the_floor_comes_from_requires_python(tmp_path: Path) -> None:
    pyproject = tmp_path / "pyproject.toml"
    pyproject.write_text('[project]\nrequires-python = ">=3.15"\n', encoding="utf-8")
    assert python_pin.required_python(pyproject) == (3, 15, 0)


def test_a_pyproject_without_a_floor_names_none(tmp_path: Path) -> None:
    """A checkout whose floor cannot be read is left to the import's own error."""
    assert python_pin.required_python(tmp_path / "pyproject.toml") is None
    pyproject = tmp_path / "pyproject.toml"
    pyproject.write_text("[project]\nname = 'x'\n", encoding="utf-8")
    assert python_pin.required_python(pyproject) is None
    pyproject.write_text("not toml", encoding="utf-8")
    assert python_pin.required_python(pyproject) is None


def test_the_pin_comes_from_mise_toml(tmp_path: Path) -> None:
    mise = tmp_path / "mise.toml"
    mise.write_text('[tools]\npython = "3.15.2"\n', encoding="utf-8")
    assert python_pin.pinned_version(mise) == "3.15.2"
    assert python_pin.pinned_version(tmp_path / "missing.toml") is None


def test_mise_names_the_pinned_interpreter(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """The lookup is ``mise which python``, run in the checkout so it reads that config."""
    pinned = _fake_executable(tmp_path / "installs", "python", version="Python 3.15.2")
    mise = _fake_mise(tmp_path / "bin", pinned)
    monkeypatch.setenv("PATH", str(mise.parent))
    assert python_pin.mise_python(tmp_path) == pinned


def test_a_mise_that_fails_names_no_interpreter(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pinned = _fake_executable(tmp_path / "installs", "python", version="Python 3.15.2")
    mise = _fake_mise(tmp_path / "bin", pinned, status=1)
    monkeypatch.setenv("PATH", str(mise.parent))
    assert python_pin.mise_python(tmp_path) is None
    monkeypatch.setenv("PATH", str(tmp_path / "empty"))
    assert python_pin.mise_python(tmp_path) is None


def test_an_interpreters_version_is_read_from_version_output(tmp_path: Path) -> None:
    pinned = _fake_executable(tmp_path, "python", version="Python 3.15.2")
    assert python_pin.interpreter_version(pinned) == (3, 15, 2)
    assert python_pin.interpreter_version(tmp_path / "absent") is None


def test_an_old_interpreter_runs_the_script_on_the_pin(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A 3.14 python hands the script to mise's 3.15 and returns that run's status."""
    pinned = _fake_executable(tmp_path / "installs", "python", version="Python 3.15.2", status=7)
    mise = _fake_mise(tmp_path / "bin", pinned)
    monkeypatch.setenv("PATH", str(mise.parent))
    monkeypatch.setattr(sys, "version_info", (3, 14, 7))
    assert python_pin.guard(tmp_path / "worktree_init.py", ["ensure"]) == 7


def test_a_pinned_interpreter_that_is_old_too_is_named_not_run(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """mise can name an interpreter older than the floor; running it would only fail again."""
    old = _fake_executable(tmp_path / "installs", "python", version="Python 3.14.5", status=9)
    mise = _fake_mise(tmp_path / "bin", old)
    monkeypatch.setenv("PATH", str(mise.parent))
    monkeypatch.setattr(sys, "version_info", (3, 14, 7))
    monkeypatch.setattr(sys, "executable", str(old))
    assert python_pin.guard(tmp_path / "worktree_init.py", ["init"]) == 1
    error = capsys.readouterr().err
    assert "Python 3.14.5" in error
    assert str(old) in error


def test_an_old_interpreter_with_no_pin_reports_both_versions(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """The message names the version needed and the interpreter PATH gave, never a traceback."""
    monkeypatch.setenv("PATH", str(tmp_path / "empty"))
    monkeypatch.setattr(sys, "version_info", (3, 14, 7))
    found = tmp_path / "Python314" / "python.exe"
    monkeypatch.setattr(sys, "executable", str(found))
    assert python_pin.guard(tmp_path / "worktree_init.py", ["init"]) == 1
    error = capsys.readouterr().err
    assert "cannot run worktree_init.py" in error, "the message must name the script it guards"
    assert "needs Python 3.15 or newer" in error
    assert str(python_pin.pinned_version()) in error, "the message must name mise.toml's pin"
    assert str(found) in error
    assert "SyntaxError" not in error


def test_ensure_ends_quietly_without_a_pinned_interpreter(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """ensure only makes a first build faster; it must not stop the cargo task (ADR 0036)."""
    monkeypatch.setenv("PATH", str(tmp_path / "empty"))
    monkeypatch.setattr(sys, "version_info", (3, 14, 7))
    assert python_pin.guard(tmp_path / "worktree_init.py", ["ensure"]) == 0
    assert "3.15" in capsys.readouterr().err


def test_a_new_enough_interpreter_is_left_alone(monkeypatch: pytest.MonkeyPatch) -> None:
    looked_up: list[str] = []
    monkeypatch.setattr(python_pin, "mise_python", lambda: looked_up.append("mise which"))
    assert python_pin.guard(Path("worktree_init.py"), ["ensure"]) is None
    assert looked_up == []


def test_the_guarded_scripts_parse_before_python_315() -> None:
    """Nothing a guarded entry point imports may use syntax an older interpreter cannot parse.

    ``lazy from`` is the 3.15 import that raised the SyntaxError, and ruff format writes Python
    3.14's unparenthesized ``except A, B:`` at py315: the guard exists for older interpreters, so
    it cannot report from a file they cannot read. ``gate.py`` runs on bare ``python`` too, so it
    must parse before ``python_pin.guard`` can hand it on (issue #884).
    """
    for name in ("gate.py", "python_pin.py", "worktree_init.py"):
        source = (SCRIPTS / name).read_text(encoding="utf-8")
        assert re.search(r"^\s*lazy\s+from\b", source, re.MULTILINE) is None, f"{name}: lazy from"
        assert re.search(r"^\s*except\s+[\w.]+\s*,", source, re.MULTILINE) is None, (
            f"{name}: an unparenthesized except names need Python 3.14"
        )


def test_the_gate_runs_the_guard_before_loading_the_package(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """``gate.py`` loads no ``stunt_reel`` module until the guard may have handed it on (#884)."""
    calls: list[str] = []
    monkeypatch.setattr(gate, "_guard", lambda *_argv: calls.append("guard"))
    monkeypatch.setattr(gate, "_load_gate_modules", lambda: calls.append("load"))

    assert gate._prepare(["all"]) is None
    assert calls == ["guard", "load"]


def test_a_guard_handoff_stops_before_loading_the_package(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    calls: list[str] = []

    def hand_off(_argv: list[str]) -> int:
        calls.append("guard")
        return 7

    monkeypatch.setattr(gate, "_guard", hand_off)
    monkeypatch.setattr(gate, "_load_gate_modules", lambda: calls.append("load"))

    assert gate._prepare(["all"]) == 7
    assert calls == ["guard"]


@pytest.mark.parametrize(
    "argv",
    [
        ["scope"],
        ["--base", "main", "scope"],
        ["--base=main", "scope"],
        ["--tail", "5", "scope"],
        ["--step-timeout=60", "scope"],
        ["--full", "scope"],
        ["--", "scope"],
    ],
)
def test_scope_skips_the_guard_and_the_package(
    argv: list[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    """ADR 0047: ``scope`` runs on CI's stock Python, so it takes neither the guard nor the loads.

    Flags may come before the half, so ``_prepare`` finds the positional past them.
    """
    calls: list[str] = []
    monkeypatch.setattr(gate, "_guard", lambda *_argv: calls.append("guard"))
    monkeypatch.setattr(gate, "_load_gate_modules", lambda: calls.append("load"))

    assert gate._prepare(argv) is None
    assert calls == []


@pytest.mark.parametrize("argv", [["--base", "scope", "all"], ["--base=scope", "all"]])
def test_a_flag_value_naming_scope_is_not_the_scope_half(
    argv: list[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    """``--base scope all`` counts from the ref ``scope``: the half is ``all``, so the guard runs."""
    calls: list[str] = []
    monkeypatch.setattr(gate, "_guard", lambda *_argv: calls.append("guard"))
    monkeypatch.setattr(gate, "_load_gate_modules", lambda: calls.append("load"))

    assert gate._prepare(argv) is None
    assert calls == ["guard", "load"]


@pytest.mark.parametrize(
    "argv", [["--b", "main", "scope"], ["--ta", "5", "scope"], ["--st", "60", "scope"]]
)
def test_an_abbreviated_flag_is_rejected_not_read_as_the_scope_half(
    argv: list[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    """``_is_scope_argv`` matches exact names, so the parser must not accept a prefix as that flag.

    Abbreviation off, ``--b main scope`` reaches neither the scope return nor a step: it fails the
    parse, after the guard, instead of running a spelling the scope check cannot see.
    """
    monkeypatch.setattr(gate, "_mise", lambda: pytest.fail("an abbreviated flag ran a step"))

    assert gate._is_scope_argv(argv) is False
    with pytest.raises(SystemExit) as raised:
        gate.main(argv)
    assert raised.value.code == 2


#: Calling one at import loads a ``stunt_reel`` module, which breaks ``scope`` on CI's 3.12.
_IMPORT_LOADERS = frozenset(
    {"_modules", "_load_stunt_reel", "_load_gate_modules", "uv_pin", "uv_problem"}
)


def _called_loader(call: ast.Call) -> str | None:
    """The loader *call* invokes, by its last dotted name, or None for another call."""
    func = call.func
    if isinstance(func, ast.Name):
        name = func.id
    elif isinstance(func, ast.Attribute):
        name = func.attr
    else:
        return None
    return name if name in _IMPORT_LOADERS else None


def _is_named(node: ast.expr, name: str) -> bool:
    """Whether *node* is the bare name *name* or an attribute that ends with it."""
    return (isinstance(node, ast.Name) and node.id == name) or (
        isinstance(node, ast.Attribute) and node.attr == name
    )


def _is_main_guard(test: ast.expr) -> bool:
    """Whether *test* is ``__name__ == "__main__"``, in either order."""
    if not isinstance(test, ast.Compare) or len(test.ops) != 1:
        return False
    if not isinstance(test.ops[0], ast.Eq):
        return False
    left, right = test.left, test.comparators[0]
    left_name = isinstance(left, ast.Name) and left.id == "__name__"
    right_main = isinstance(right, ast.Constant) and right.value == "__main__"
    left_main = isinstance(left, ast.Constant) and left.value == "__main__"
    right_name = isinstance(right, ast.Name) and right.id == "__name__"
    return (left_name and right_main) or (left_main and right_name)


def _import_time_nodes(node: ast.AST) -> Iterator[ast.AST]:
    """Yield *node* and the sub-nodes that run when the module is imported.

    A function, lambda or ``__main__`` body runs later, and an ``if TYPE_CHECKING:`` body is for
    the type checker alone. Their ``else`` and ``elif`` branches still run at import, so only the
    guarded body is skipped. A class body and the bodies of the other compound statements run at
    import, so they are walked too. A generator expression is walked in full: the scan cannot tell
    a bare generator from one that ``tuple``, ``list``, ``any`` or ``join`` consumes at once.
    """
    yield node
    if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
        for part in (*node.decorator_list, node.args, node.returns, *node.type_params):
            if part is not None:
                yield from _import_time_nodes(part)
    elif isinstance(node, ast.ClassDef):
        for header in (*node.decorator_list, *node.bases, *node.keywords, *node.type_params):
            yield from _import_time_nodes(header)
        for statement in node.body:
            yield from _import_time_nodes(statement)
    elif isinstance(node, ast.If):
        yield from _import_time_nodes(node.test)
        guarded = _is_named(node.test, "TYPE_CHECKING") or _is_main_guard(node.test)
        statements = node.orelse if guarded else (*node.body, *node.orelse)
        for statement in statements:
            yield from _import_time_nodes(statement)
    elif isinstance(node, (ast.For, ast.AsyncFor)):
        yield from _import_time_nodes(node.target)
        yield from _import_time_nodes(node.iter)
        for statement in (*node.body, *node.orelse):
            yield from _import_time_nodes(statement)
    elif isinstance(node, ast.While):
        yield from _import_time_nodes(node.test)
        for statement in (*node.body, *node.orelse):
            yield from _import_time_nodes(statement)
    elif isinstance(node, (ast.With, ast.AsyncWith)):
        for item in node.items:
            yield from _import_time_nodes(item.context_expr)
            if item.optional_vars is not None:
                yield from _import_time_nodes(item.optional_vars)
        for statement in node.body:
            yield from _import_time_nodes(statement)
    elif isinstance(node, (ast.Try, ast.TryStar)):
        for statement in node.body:
            yield from _import_time_nodes(statement)
        for handler in node.handlers:
            if handler.type is not None:
                yield from _import_time_nodes(handler.type)
            for statement in handler.body:
                yield from _import_time_nodes(statement)
        for statement in (*node.orelse, *node.finalbody):
            yield from _import_time_nodes(statement)
    elif isinstance(node, ast.Match):
        yield from _import_time_nodes(node.subject)
        for case in node.cases:
            yield from _import_time_nodes(case.pattern)
            if case.guard is not None:
                yield from _import_time_nodes(case.guard)
            for statement in case.body:
                yield from _import_time_nodes(statement)
    elif isinstance(node, ast.Lambda):
        yield from _import_time_nodes(node.args)
    elif not isinstance(node, (ast.Import, ast.ImportFrom)):
        for child in ast.iter_child_nodes(node):
            yield from _import_time_nodes(child)


def _gate_import_load_violations(source: str) -> list[str]:
    """The import-time loads *source* runs before ``main`` can take its guard.

    ``scope`` runs the gate on CI's stock 3.12, and the entry point takes ``python_pin.guard``
    before its own imports, so a module-level load breaks both.
    """
    violations: list[str] = []
    for node in _import_time_nodes(ast.parse(source)):
        if isinstance(node, ast.Call):
            loader = _called_loader(node)
            if loader is not None:
                violations.append(f"line {node.lineno} calls {loader}()")
        elif isinstance(node, ast.Import):
            violations.extend(
                f"line {node.lineno} imports {alias.name}"
                for alias in node.names
                if alias.name.split(".")[0] == "stunt_reel"
            )
        elif (
            isinstance(node, ast.ImportFrom)
            and node.module is not None
            and node.module.split(".")[0] == "stunt_reel"
        ):
            violations.append(f"line {node.lineno} imports from {node.module}")
    return violations


def _main_prepares(source: str) -> bool:
    """Whether ``main`` calls ``_prepare``, the guard an old interpreter needs before a load."""
    tree = ast.parse(source)
    main = next(
        (node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == "main"),
        None,
    )
    return main is not None and any(
        isinstance(node, ast.Call) and _is_named(node.func, "_prepare") for node in ast.walk(main)
    )


def _mutated_script(name: str, before: str, added: str) -> str:
    """*name*'s source with *added* inserted directly after *before*."""
    source = (SCRIPTS / name).read_text(encoding="utf-8")
    assert before in source
    return source.replace(before, f"{before}{added}", 1)


def _mutated_gate(before: str, added: str) -> str:
    """``gate.py``'s source with *added* inserted directly after *before*."""
    return _mutated_script("gate.py", before, added)


def _line_of(source: str, statement: str) -> int:
    """The 1-based line *statement* sits on in *source*."""
    return source.splitlines().index(statement) + 1


def _entry_point_load_violations(source: str) -> list[str]:
    """The ``stunt_reel`` loads *source* runs at import, before ``main`` reaches the guard.

    A function body is deferred, a ``TYPE_CHECKING`` body never runs, and a ``__main__`` body
    runs only as a script; every other import-time statement, a compound statement's body
    included, precedes the guard (#1280).
    """
    return _gate_import_load_violations(source)


def test_the_entry_point_imports_the_package_after_the_guard() -> None:
    """A ``python`` too old to parse the package must reach the guard before the package loads."""
    source = (SCRIPTS / "worktree_init.py").read_text(encoding="utf-8")
    assert _entry_point_load_violations(source) == []


def test_the_entry_point_import_check_rejects_a_try_import() -> None:
    """``try: import stunt_reel`` runs at import, before ``main`` reaches the guard (#1280)."""
    statement = "try:\n    import stunt_reel\nexcept ImportError:\n    pass"
    source = _mutated_script("worktree_init.py", "import python_pin\n", f"{statement}\n")
    violations = _entry_point_load_violations(source)
    assert f"line {_line_of(source, '    import stunt_reel')} imports stunt_reel" in violations


def test_the_entry_point_import_check_rejects_a_conditional_import() -> None:
    """A compound statement's body runs at import, so its import precedes the guard (#1280)."""
    statement = "if sys.version_info >= (3, 15):\n    from stunt_reel import x"
    source = _mutated_script("worktree_init.py", "import python_pin\n", f"{statement}\n")
    violations = _entry_point_load_violations(source)
    assert (
        f"line {_line_of(source, '    from stunt_reel import x')} imports from stunt_reel"
        in violations
    )


def test_the_entry_point_import_check_rejects_a_loader_call() -> None:
    """A loader call at module level loads the package at import, before the guard (#1280)."""
    statement = "PROBLEM = uv_pin('mise.toml')"
    source = _mutated_script("worktree_init.py", "import python_pin\n", f"{statement}\n")
    violations = _entry_point_load_violations(source)
    assert f"line {_line_of(source, statement)} calls uv_pin()" in violations


def test_the_scope_job_interpreter_parses_the_gate() -> None:
    """The ``scope`` job runs gate.py on ubuntu-latest's stock ``python3``, which is 3.12 today.

    ``gate.py`` imports ``python_pin`` before ``_prepare``, so that file must parse there too.
    """
    for name in ("gate.py", "python_pin.py"):
        source = (SCRIPTS / name).read_text(encoding="utf-8")
        ast.parse(source, filename=name, feature_version=(3, 12))


def test_gate_runs_no_load_at_import() -> None:
    """No statement that runs at import loads a ``stunt_reel`` module (#1050, #1271).

    Every top-level statement is scanned, not only those before ``_prepare``: ``scope`` runs the
    whole module on CI's 3.12 after ``_prepare`` returns None. A function body and the
    ``if __name__ == "__main__":`` body run later, and ``if TYPE_CHECKING:`` is for the checker.
    """
    source = (SCRIPTS / "gate.py").read_text(encoding="utf-8")
    assert _gate_import_load_violations(source) == []


def test_the_gate_import_check_rejects_a_load_after_a_module_statement() -> None:
    """Every top-level statement runs at import, so a load there breaks CI's 3.12 (#1271)."""
    statement = "TIMEOUT_EXIT = _modules().timeout_exit"
    source = _mutated_gate('LOG_PATH = Path("target") / "check.log"\n', f"{statement}\n")
    violations = _gate_import_load_violations(source)
    assert f"line {_line_of(source, statement)} calls _modules()" in violations


@pytest.mark.parametrize(
    ("statement", "loader"),
    [
        ("PROBLEM = uv_pin('mise.toml')", "uv_pin"),
        ("PROBLEM = uv_problem('1', None, '', [])", "uv_problem"),
    ],
)
def test_the_gate_import_check_rejects_a_module_level_uv_call(statement: str, loader: str) -> None:
    """``uv_pin`` and ``uv_problem`` call ``_modules``, so a module-level call loads the package."""
    source = _mutated_gate('LOG_PATH = Path("target") / "check.log"\n', f"{statement}\n")
    violations = _gate_import_load_violations(source)
    assert f"line {_line_of(source, statement)} calls {loader}()" in violations


@pytest.mark.parametrize(
    ("statement", "message"),
    [
        ("import stunt_reel", "imports stunt_reel"),
        ("from stunt_reel import uv", "imports from stunt_reel"),
    ],
)
def test_the_gate_import_check_rejects_a_top_level_package_import(
    statement: str, message: str
) -> None:
    """An import of the package loads it at import time, before the guard can hand the run on."""
    source = _mutated_gate("import python_pin\n", f"{statement}\n")
    violations = _gate_import_load_violations(source)
    assert f"line {_line_of(source, statement)} {message}" in violations


def test_the_gate_import_check_allows_a_type_checking_import() -> None:
    """An import under ``if TYPE_CHECKING:`` never runs, so it cannot break ``scope``."""
    source = _mutated_gate("if TYPE_CHECKING:\n", "    import stunt_reel\n")
    assert _gate_import_load_violations(source) == []


def test_the_gate_import_check_rejects_a_type_checking_else() -> None:
    """``TYPE_CHECKING`` is false at runtime, so the ``else`` of its guard runs at import."""
    statement = "    _modules()"
    source = _mutated_gate("    from types import ModuleType\n", f"else:\n{statement}\n")
    violations = _gate_import_load_violations(source)
    assert f"line {_line_of(source, statement)} calls _modules()" in violations


def test_the_gate_import_check_rejects_a_type_checking_elif() -> None:
    """An ``elif`` is a nested ``if`` in ``orelse``; its test runs when ``TYPE_CHECKING`` is false."""
    statement = "elif _modules():"
    source = _mutated_gate("    from types import ModuleType\n", f"{statement}\n    pass\n")
    violations = _gate_import_load_violations(source)
    assert f"line {_line_of(source, statement)} calls _modules()" in violations


def test_the_gate_import_check_allows_the_main_guard_body() -> None:
    """``if __name__ == "__main__":`` runs only as a script, after ``scope`` has returned."""
    statement = "    TIMEOUT_EXIT = _modules().timeout_exit"
    source = _mutated_gate('if __name__ == "__main__":\n', f"{statement}\n")
    assert _gate_import_load_violations(source) == []


def test_the_gate_import_check_rejects_a_main_guard_else() -> None:
    """The guard is false when the gate is imported, so its ``else`` runs at import."""
    statement = "    TIMEOUT_EXIT = _modules().timeout_exit"
    source = _mutated_gate("    sys.exit(main())\n", f"else:\n{statement}\n")
    violations = _gate_import_load_violations(source)
    assert f"line {_line_of(source, statement)} calls _modules()" in violations


@pytest.mark.parametrize(
    "statement",
    [
        "X = tuple(_modules() for _ in range(1))",
        "X = list(_modules() for _ in range(1))",
        "X = any(_modules() for _ in range(1))",
        "X = ''.join(str(_modules()) for _ in [1])",
    ],
)
def test_the_gate_import_check_rejects_a_consumed_generator(statement: str) -> None:
    """``tuple``, ``list``, ``any`` and ``join`` run a generator's element at import."""
    source = _mutated_gate('LOG_PATH = Path("target") / "check.log"\n', f"{statement}\n")
    violations = _gate_import_load_violations(source)
    assert f"line {_line_of(source, statement)} calls _modules()" in violations


def test_the_gate_import_check_rejects_a_generator_iterable() -> None:
    """The outermost iterable is built with the generator, so a load there runs at import."""
    statement = "GEN = (value for value in _modules())"
    source = _mutated_gate('LOG_PATH = Path("target") / "check.log"\n', f"{statement}\n")
    violations = _gate_import_load_violations(source)
    assert f"line {_line_of(source, statement)} calls _modules()" in violations


def test_the_gate_main_guards_before_loading() -> None:
    """``main`` calls ``_prepare`` before a load, so the guard precedes the package."""
    source = (SCRIPTS / "gate.py").read_text(encoding="utf-8")
    assert _main_prepares(source)
    assert not _main_prepares(source.replace("    prepared = _prepare(arguments)\n", "", 1))


def test_an_old_interpreter_runs_the_gate_on_the_pin(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A 3.14 ``python`` hands the gate's arguments to mise's 3.15 and returns its status (#884)."""
    calls = tmp_path / "calls.log"
    pinned = _fake_executable(
        tmp_path / "installs", "python", version="Python 3.15.2", status=7, record=calls
    )
    mise = _fake_mise(tmp_path / "bin", pinned)
    monkeypatch.setenv("PATH", str(mise.parent))
    monkeypatch.setattr(sys, "version_info", (3, 14, 7))
    monkeypatch.setattr(sys, "argv", ["gate.py", "scope"])
    assert gate._guard() == 7
    forwarded = calls.read_bytes().split()
    assert forwarded[0].endswith(b"gate.py")
    assert forwarded[1:] == [b"scope"]


def test_a_too_old_interpreter_with_no_pin_names_the_gates_version(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """The gate exits 1 naming the interpreter and version it needs, never a SyntaxError."""
    monkeypatch.setenv("PATH", str(tmp_path / "empty"))
    monkeypatch.setattr(sys, "version_info", (3, 14, 7))
    monkeypatch.setattr(sys, "argv", ["gate.py", "scope"])
    found = tmp_path / "Python314" / "python.exe"
    monkeypatch.setattr(sys, "executable", str(found))
    assert gate._guard() == 1
    error = capsys.readouterr().err
    assert "cannot run gate.py" in error, "the message must name the script it guards"
    assert "needs Python 3.15 or newer" in error
    assert str(python_pin.pinned_version()) in error, "the message must name mise.toml's pin"
    assert str(found) in error
    assert "SyntaxError" not in error
