"""Hash-verified setup of ``build/bpy-venv`` for the glyph and people bakes (#2606).

``assets/packs/quantico-letters/PACK.toml`` pins the bpy version under ``[tools]`` and its
wheel SHA-256 under ``[tool_sha256]``. The wheel is downloaded and checked before uv runs, so a
corrupted or substituted download fails with the package and its expected and actual digests.
"""

import hashlib
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any


class DigestMismatchError(RuntimeError):
    """A pinned distribution's SHA-256 differs from the hash recorded in ``PACK.toml``."""

    def __init__(self, package: str, expected: str, actual: str) -> None:
        super().__init__(f"{package}: sha256 mismatch: expected {expected}, actual {actual}")
        self.package = package
        self.expected = expected
        self.actual = actual


def read_pins(pack_toml: Path) -> tuple[dict[str, str], dict[str, str]]:
    """The ``[tools]`` version pins and ``[tool_sha256]`` wheel hashes from `pack_toml`.

    Raises:
        ValueError: when the bpy pin or hash is missing.
    """
    data: dict[str, Any] = tomllib.loads(pack_toml.read_text(encoding="utf-8"))
    tools = {str(k): str(v) for k, v in data.get("tools", {}).items()}
    hashes = {str(k): str(v) for k, v in data.get("tool_sha256", {}).items()}
    if "bpy" not in tools:
        raise ValueError(f"{pack_toml}: no [tools].bpy pin")
    if "bpy" not in hashes:
        raise ValueError(f"{pack_toml}: no [tool_sha256].bpy hash")
    return tools, hashes


def bpy_wheel_url(version: str) -> str:
    """The URL of the bpy wheel for Python 3.13 on manylinux x86_64 at `version`."""
    return (
        f"https://download.blender.org/pypi/bpy/bpy-{version}-cp313-cp313-manylinux_2_28_x86_64.whl"
    )


def download_verified(url: str, expected: str, package: str, directory: Path) -> Path:
    """Downloads `url` into `directory`, refusing bytes whose SHA-256 is not `expected`.

    Raises:
        DigestMismatchError: naming `package`, `expected` and the actual digest; the download
            is removed and no installer has run.
    """
    directory.mkdir(parents=True, exist_ok=True)
    out = directory / Path(urllib.parse.urlparse(url).path).name
    digest = hashlib.sha256()
    try:
        with urllib.request.urlopen(url, timeout=120) as response, out.open("wb") as handle:  # noqa: S310 - https URLs
            while chunk := response.read(1 << 20):
                digest.update(chunk)
                handle.write(chunk)
    except BaseException:
        out.unlink(missing_ok=True)
        raise
    actual = digest.hexdigest()
    if actual != expected:
        out.unlink(missing_ok=True)
        raise DigestMismatchError(package, expected, actual)
    return out


def install_venv(venv: Path, pack_toml: Path) -> Path:
    """Makes `venv` if needed, then installs the pinned and verified bpy wheel.

    The wheel is downloaded and checked against `pack_toml`'s ``[tool_sha256]`` before uv
    runs, so a digest mismatch leaves `venv` untouched.

    Returns:
        The virtualenv's Python.

    Raises:
        DigestMismatchError: when the wheel's SHA-256 differs from the recorded value.
    """
    tools, hashes = read_pins(pack_toml)
    venv.parent.mkdir(parents=True, exist_ok=True)
    created = not (venv / "bin/python").is_file()
    with tempfile.TemporaryDirectory(dir=venv.parent) as tmp:
        bpy = download_verified(bpy_wheel_url(tools["bpy"]), hashes["bpy"], "bpy", Path(tmp))
        uv = shutil.which("uv") or sys.exit("uv is not on PATH")
        python = venv / "bin/python"
        if created:
            subprocess.run([uv, "venv", "-q", "-p", "3.13", str(venv)], check=True)  # noqa: S603
        try:
            subprocess.run(  # noqa: S603 - fixed arguments
                [uv, "pip", "install", "-q", "--python", str(python), str(bpy)],
                check=True,
                env={**os.environ, "VIRTUAL_ENV": str(venv)},
            )
        except BaseException:
            if created:
                shutil.rmtree(venv, ignore_errors=True)
            raise
    return python


def ensure_bpy_venv(venv: Path, pack_toml: Path) -> Path:
    """The bpy virtualenv's Python, made with the verified pinned wheel on first use."""
    python = venv / "bin/python"
    if not python.is_file():
        install_venv(venv, pack_toml)
    return python
