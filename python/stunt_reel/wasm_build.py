"""Build a wasm crate with wasm-bindgen, checking the CLI against the crate pin (#2610).

:func:`pinned_version` reads the exact ``wasm-bindgen`` pin from the workspace ``Cargo.toml``;
:func:`check_bindgen_cli` compares it with what ``wasm-bindgen --version`` on PATH reports and
names the install command on a mismatch.
:func:`reproducible_env` scopes ``SOURCE_DATE_EPOCH`` and ``--remap-path-prefix`` to the film
player build: the epoch is the ``HEAD`` commit time (or a caller-set ``SOURCE_DATE_EPOCH``),
and the checkout (and a cargo home outside it) remap to fixed prefixes, so two clean builds of
one revision from different checkout paths embed the same strings.
:func:`artifact_hashes` and :func:`compare_artifacts` hash the shipped player artifacts (the
post-bindgen wasm and glue under ``site/src/wasm/player``, every generated open-assets zip and
``open-assets.json``) for the double-build comparison. The plane toy is checked for CLI
compatibility by the same build path but is outside the reproducibility claim.
"""

from __future__ import annotations

import hashlib
import re
import subprocess
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable, Mapping

__all__ = [
    "PLAYER_DIR",
    "WasmBuildError",
    "artifact_hashes",
    "bindgen_diagnostic",
    "check_bindgen_cli",
    "compare_artifacts",
    "hash_report",
    "parse_bindgen_version",
    "pinned_version",
    "remap_flags",
    "reproducible_env",
]

#: Where the film player's post-bindgen output sits below the checkout; :func:`artifact_hashes`
#: covers every file there (the shipped wasm, the JS glue and the type definitions).
PLAYER_DIR = Path("site/src/wasm/player")
#: The open-assets output folder below the checkout, beside its manifest.
OPEN_DIR = Path("site/public/open")

_VERSION = re.compile(r"\d+\.\d+\.\d+")
_EPOCH = re.compile(r"\d+")


class WasmBuildError(Exception):
    """The wasm-bindgen CLI does not match the pin, or no epoch can be derived."""


def _exact(raw: str) -> str:
    """The exact version in a Cargo requirement: ``=0.2.129`` -> ``0.2.129``."""
    version = raw.strip().lstrip("=").strip()
    if not _VERSION.fullmatch(version):
        raise WasmBuildError(f"wasm-bindgen pin {raw!r} is not an exact version")
    return version


def pinned_version(cargo_toml: Path) -> str:
    """The ``wasm-bindgen`` version ``Cargo.toml`` pins in ``[workspace.dependencies]``."""
    try:
        with cargo_toml.open("rb") as handle:
            requirement = tomllib.load(handle)["workspace"]["dependencies"]["wasm-bindgen"]
    except (OSError, tomllib.TOMLDecodeError, KeyError, TypeError) as err:
        raise WasmBuildError(f"{cargo_toml}: no workspace wasm-bindgen pin ({err})") from err
    raw = str(requirement.get("version", "")) if isinstance(requirement, dict) else str(requirement)
    return _exact(raw)


def parse_bindgen_version(output: str) -> str | None:
    """The version ``wasm-bindgen --version`` reports (``wasm-bindgen 0.2.129``), if any."""
    named = re.search(r"wasm-bindgen\s+(\d+\.\d+\.\d+)", output)
    if named:
        return str(named.group(1))
    found = _VERSION.search(output)
    return str(found.group(0)) if found else None


def bindgen_diagnostic(expected: str, found: str | None) -> str:
    """The mismatch diagnostic: what was expected, what is on PATH, and how to install it."""
    shown = found if found is not None else "no version (unparseable --version output)"
    return (
        f"wasm-bindgen CLI mismatch: Cargo.toml pins {expected}, wasm-bindgen on PATH "
        f"reports {shown}; install the pinned CLI with: "
        f"cargo install --locked wasm-bindgen-cli --version {expected}"
    )


def check_bindgen_cli(
    expected: str,
    run: Callable[..., subprocess.CompletedProcess[str]] = subprocess.run,
) -> str:
    """Assert ``wasm-bindgen`` on PATH reports *expected*; return the reported version.

    Raises WasmBuildError naming the pinpoint install command when the CLI is missing, fails,
    or reports another version.
    """
    try:
        done = run(["wasm-bindgen", "--version"], capture_output=True, text=True, check=False)
    except OSError as err:
        raise WasmBuildError(
            f"wasm-bindgen not found on PATH ({err}); Cargo.toml pins {expected}; "
            f"install it with: cargo install --locked wasm-bindgen-cli --version {expected}"
        ) from err
    found = parse_bindgen_version(done.stdout + done.stderr) if done.returncode == 0 else None
    if found != expected:
        raise WasmBuildError(bindgen_diagnostic(expected, found))
    return expected


def _is_within(path: Path, root: Path) -> bool:
    return path == root or root in path.parents


def remap_flags(root: Path, cargo_home: Path | None) -> list[str]:
    """``--remap-path-prefix`` flags mapping *root* (and an outside *cargo_home*) to fixed text."""
    checkout = root.resolve()
    prefixes: list[tuple[Path, str]] = [(checkout, "/stunt-reel")]
    if cargo_home is not None:
        home = cargo_home.resolve()
        if not _is_within(home, checkout):
            prefixes.append((home, "/cargo-home"))
    prefixes.sort(key=lambda item: len(str(item[0])), reverse=True)
    return [f"--remap-path-prefix={source}={target}" for source, target in prefixes]


def _parse_epoch(text: str) -> str:
    epoch = text.strip()
    if not _EPOCH.fullmatch(epoch):
        raise WasmBuildError(f"SOURCE_DATE_EPOCH {text!r} is not a non-negative integer")
    return epoch


def reproducible_env(
    root: Path, env: Mapping[str, str], run: Callable[..., subprocess.CompletedProcess[str]]
) -> dict[str, str]:
    """The ``SOURCE_DATE_EPOCH`` and ``RUSTFLAGS`` additions for a reproducible player build.

    The epoch is a caller-set ``SOURCE_DATE_EPOCH`` when present, else the ``HEAD`` commit
    time of *root*, so identical revisions yield identical epochs from any checkout path.
    Existing ``RUSTFLAGS`` are kept and the remap flags appended.
    """
    preset = env.get("SOURCE_DATE_EPOCH", "").strip()
    if preset:
        epoch = _parse_epoch(preset)
    else:
        try:
            done = run(
                ["git", "-C", str(root), "log", "-1", "--format=%ct", "HEAD"],
                capture_output=True,
                text=True,
                check=False,
            )
        except OSError as err:
            raise WasmBuildError(f"git unavailable to derive SOURCE_DATE_EPOCH ({err})") from err
        if done.returncode != 0 or not done.stdout.strip():
            detail = (done.stderr or done.stdout).strip()
            raise WasmBuildError(
                "cannot derive SOURCE_DATE_EPOCH from HEAD "
                f"({detail or 'empty git log output'}); set SOURCE_DATE_EPOCH to the "
                "revision's commit time"
            )
        epoch = _parse_epoch(done.stdout)
    cargo_home = Path(env["CARGO_HOME"]) if env.get("CARGO_HOME") else None
    flags = remap_flags(root, cargo_home)
    existing = env.get("RUSTFLAGS", "").strip()
    rustflags = f"{existing} {' '.join(flags)}" if existing else " ".join(flags)
    return {"SOURCE_DATE_EPOCH": epoch, "RUSTFLAGS": rustflags}


def sha256_file(path: Path) -> str:
    """The lowercase hex SHA-256 of *path*'s bytes."""
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while chunk := stream.read(1 << 20):
            digest.update(chunk)
    return digest.hexdigest()


def artifact_hashes(root: Path) -> dict[str, str]:
    """SHA-256 by checkout-relative path of the shipped player artifacts below *root*.

    Covers every file under the player output folder (post-bindgen wasm, JS glue, types),
    every generated ``open-*.zip`` and ``open-assets.json``. Raises WasmBuildError when the
    player folder has no files, so an unbuilt tree cannot compare equal by emptiness.
    """
    base = root.resolve()
    entries: dict[str, str] = {}
    player = base / PLAYER_DIR
    if player.is_dir():
        for path in sorted(player.rglob("*")):
            if path.is_file():
                entries[path.relative_to(base).as_posix()] = sha256_file(path)
    if not entries:
        raise WasmBuildError(f"{PLAYER_DIR}: no player artifacts under {root}")
    open_dir = base / OPEN_DIR
    if open_dir.is_dir():
        for path in sorted(open_dir.glob("open-*.zip")):
            if path.is_file():
                entries[path.relative_to(base).as_posix()] = sha256_file(path)
        manifest = open_dir / "open-assets.json"
        if manifest.is_file():
            entries[manifest.relative_to(base).as_posix()] = sha256_file(manifest)
    return entries


def hash_report(label: str, hashes: Mapping[str, str]) -> str:
    """One ``<label>  <relative path>  <sha256>`` line per artifact, sorted by path."""
    lines = [f"{label} {relative} {hashes[relative]}" for relative in sorted(hashes)]
    return "\n".join(lines)


def compare_artifacts(first: Mapping[str, str], second: Mapping[str, str]) -> list[str]:
    """The differences between two artifact hash maps; empty when they are identical."""
    problems = []
    for relative in sorted(set(first) | set(second)):
        if relative not in second:
            problems.append(f"{relative}: only in the first build ({first[relative]})")
        elif relative not in first:
            problems.append(f"{relative}: only in the second build ({second[relative]})")
        elif first[relative] != second[relative]:
            problems.append(
                f"{relative}: first build {first[relative]} != second build {second[relative]}"
            )
    return problems
