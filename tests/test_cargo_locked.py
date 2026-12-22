"""Every cargo invocation in mise.toml tasks and python/ passes ``--locked`` or ``--frozen``.

An unlocked cargo command can resolve dependencies or rewrite ``Cargo.lock`` (#2604). The
scanner reads mise.toml task ``run`` strings and Python AST command lists or argv constants;
it ignores comments, docstrings and log or print text. Only two invocations are exempt:
``cargo update --workspace``, which exists to rewrite a lockfile (``mise run fuzz-lock``), and
``cargo +nightly fuzz`` commands (the separate ``fuzz/`` workspace).
"""

from __future__ import annotations

import ast
import shlex
import tomllib
from pathlib import Path
from typing import Any

import pytest

REPO_ROOT = Path(__file__).resolve().parent.parent
PYTHON_ROOT = REPO_ROOT / "python"

LOCK_FLAGS = frozenset({"--locked", "--frozen"})
SHELL_OPERATORS = frozenset({"&&", "||", ";", "|", "&", "|&"})


def _allowed(args: list[str]) -> bool:
    """Whether cargo *args* carry a lock flag or are one of the two documented exemptions.

    ``--`` ends cargo's own arguments: a lock flag after it goes to the binary, not cargo.
    """
    cargo_args = args[: args.index("--")] if "--" in args else args
    if any(arg in LOCK_FLAGS for arg in cargo_args):
        return True
    if cargo_args == ["update", "--workspace"]:
        return True
    words = [arg for arg in cargo_args if not arg.startswith("-")]
    return len(words) >= 2 and words[0].startswith("+") and words[1] == "fuzz"


def _shell_tokens(command: str) -> list[str]:
    # A backslash-newline continues the command; any other newline ends it like `;`.
    command = command.replace("\r\n", "\n").replace("\\\n", " ").replace("\n", " ; ")
    lexer = shlex.shlex(command, posix=True, punctuation_chars=";&|")
    lexer.whitespace_split = True
    return list(lexer)


def _shell_offenders(command: str, where: str) -> list[str]:
    tokens = _shell_tokens(command)
    offenders: list[str] = []
    index = 0
    while index < len(tokens):
        if Path(tokens[index]).name not in {"cargo", "cargo.exe"}:
            index += 1
            continue
        args: list[str] = []
        index += 1
        while index < len(tokens) and tokens[index] not in SHELL_OPERATORS:
            args.append(tokens[index])
            index += 1
        if not _allowed(args):
            offenders.append(f"{where}: cargo {' '.join(args)}")
    return offenders


def _commands(run: Any) -> list[str]:
    if isinstance(run, str):
        return [run]
    if isinstance(run, list):
        return [command for item in run for command in _commands(item)]
    return []


def _mise_offenders(text: str) -> list[str]:
    tasks: dict[str, Any] = tomllib.loads(text)["tasks"]
    offenders: list[str] = []
    for name, task in tasks.items():
        for command in _commands(task.get("run")):
            if "cargo" in command:
                offenders.extend(_shell_offenders(command, f"mise.toml task {name}"))
    return offenders


def _is_cargo_marker(node: ast.expr) -> bool:
    """Whether an argv element resolves the cargo executable."""
    if isinstance(node, ast.Constant) and node.value == "cargo":
        return True
    if isinstance(node, ast.BoolOp):
        return any(_is_cargo_marker(value) for value in node.values)
    if isinstance(node, ast.Call):
        func = node.func
        name = (
            func.id
            if isinstance(func, ast.Name)
            else func.attr
            if isinstance(func, ast.Attribute)
            else ""
        )
        return name in {"tool", "which"} and bool(node.args) and _is_cargo_marker(node.args[0])
    return False


def _python_offenders(source: str, filename: str) -> list[str]:
    tree = ast.parse(source, filename=filename)
    offenders: list[str] = []
    for node in ast.walk(tree):
        if not isinstance(node, ast.List | ast.Tuple) or not node.elts:
            continue
        if not _is_cargo_marker(node.elts[0]):
            continue
        args = [
            element.value
            for element in node.elts[1:]
            if isinstance(element, ast.Constant) and isinstance(element.value, str)
        ]
        if not _allowed(args):
            offenders.append(f"{filename}:{node.lineno}: cargo {' '.join(args)}")
    return offenders


def test_every_mise_cargo_invocation_is_locked() -> None:
    offenders = _mise_offenders((REPO_ROOT / "mise.toml").read_text(encoding="utf-8"))
    assert offenders == [], f"pass --locked or --frozen: {offenders}"


def test_the_fmt_tasks_pass_locked_before_the_subcommand() -> None:
    """``cargo fmt`` rejects ``--locked`` after the subcommand, so it goes before it."""
    tasks: dict[str, Any] = tomllib.loads((REPO_ROOT / "mise.toml").read_text(encoding="utf-8"))[
        "tasks"
    ]
    assert tasks["fmt-rust"]["run"] == "cargo --locked fmt"
    assert tasks["fmt-check-rust"]["run"] == "cargo --locked fmt --check"


def test_every_python_cargo_invocation_is_locked() -> None:
    files = sorted(PYTHON_ROOT.rglob("*.py"))
    assert files, "no Python modules found under python/"
    offenders = [
        offender
        for path in files
        for offender in _python_offenders(
            path.read_text(encoding="utf-8"), path.relative_to(REPO_ROOT).as_posix()
        )
    ]
    assert offenders == [], f"pass --locked or --frozen: {offenders}"


def test_the_scanner_flags_an_unlocked_python_invocation() -> None:
    source = 'ARGV = ("cargo", "build", "--release", "-p", "stunt-cli")\n'
    offenders = _python_offenders(source, "synthetic.py")
    assert offenders == ["synthetic.py:1: cargo build --release -p stunt-cli"]


def test_the_scanner_flags_an_unlocked_mise_task() -> None:
    text = '[tasks.example]\nrun = "cargo doc --workspace"\n'
    assert _mise_offenders(text) == ["mise.toml task example: cargo doc --workspace"]


@pytest.mark.parametrize(
    "text",
    [
        '[tasks.example]\nrun = """\ncargo doc --workspace\ncargo fmt --locked\n"""\n',
        '[tasks.example]\nrun = "cargo doc --workspace && cargo fmt --locked"\n',
        '[tasks.example]\nrun = "cargo doc --workspace; cargo fmt --locked"\n',
        '[tasks.example]\nrun = "cargo doc --workspace |& cargo fmt --locked"\n',
    ],
)
def test_a_shell_separator_ends_a_cargo_invocation(text: str) -> None:
    assert _mise_offenders(text) == ["mise.toml task example: cargo doc --workspace"]


def test_a_line_continuation_keeps_one_cargo_invocation() -> None:
    text = r"""[tasks.example]
run = "cargo \\\n--locked fmt --check"
"""
    assert _mise_offenders(text) == []


def test_the_scanner_flags_an_unlocked_deny_and_update() -> None:
    text = '[tasks.example]\nrun = "cargo deny check && cargo update"\n'
    assert _mise_offenders(text) == [
        "mise.toml task example: cargo deny check",
        "mise.toml task example: cargo update",
    ]


def test_locked_after_a_double_dash_goes_to_the_binary() -> None:
    source = 'ARGV = ["cargo", "run", "--", "--locked"]\n'
    assert _python_offenders(source, "synthetic.py") == ["synthetic.py:1: cargo run -- --locked"]
    text = '[tasks.example]\nrun = "cargo run -- --locked"\n'
    assert _mise_offenders(text) == ["mise.toml task example: cargo run -- --locked"]


@pytest.mark.parametrize(
    "source",
    [
        'ARGV = ("cargo", "build", "--locked")\n',
        'ARGV = ["cargo", "--frozen", "build"]\n',
        'ARGV = ["cargo", "build", "--locked", "--release", "-p", "stunt-cli"]\n',
        'ARGV = ["cargo", "run", "--locked", "--", "--verbose"]\n',
        'ARGV = ["cargo", "deny", "--locked", "check"]\n',
        'ARGV = ["cargo", "update", "--workspace"]\n',
        'ARGV = ["cargo", "+nightly", "fuzz", "run"]\n',
        '"""cargo build --release"""\nprint("cargo build --release")\n',
    ],
)
def test_the_scanner_accepts_locked_and_exempt_invocations(source: str) -> None:
    assert _python_offenders(source, "synthetic.py") == []


@pytest.mark.parametrize(
    "text",
    [
        '[tasks.example]\nrun = "cargo --locked fmt --check"\n',
        '[tasks.example]\nrun = "cargo --locked fmt |& cargo --locked fmt --check"\n',
        '[tasks.example]\nrun = "cargo build --locked --release -p stunt-cli"\n',
        '[tasks.example]\nrun = "cargo deny --locked check"\n',
        '[tasks.example]\nrun = "cargo +nightly fuzz run"\n',
        '[tasks.example]\ndescription = "cargo doc --workspace"\n',
    ],
)
def test_the_mise_scanner_accepts_locked_and_exempt_invocations(text: str) -> None:
    assert _mise_offenders(text) == []
