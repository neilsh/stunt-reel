"""The handbook's free PLAYONE kit, a zip in the public R2 bucket (ADR 0067).

``manifests/public-assets.toml`` pins the zip: bucket, public base URL, key, sha256 and size.
:func:`build_zip` makes the same bytes from the same files on any machine, and :func:`fetch`
downloads it with no credentials and unpacks it into ``<data root>/playone-dist/``.
"""

from __future__ import annotations

import hashlib
import io
import shutil
import tomllib
import zipfile
from dataclasses import dataclass
from pathlib import Path, PurePosixPath
from typing import TYPE_CHECKING

from stunt_reel.cloud_assets import CURL_ARGV, CloudAssetsError, CurlRunner, _curl, curl_config
from stunt_reel.dataroot import REPO_ROOT

if TYPE_CHECKING:
    from collections.abc import Sequence

__all__ = [
    "INTO",
    "KIT_FILES",
    "MANIFEST_PATH",
    "PIN_FILE",
    "README_PATH",
    "Pin",
    "build_zip",
    "fetch",
    "key_for",
    "manifest_text",
    "names_in",
    "read_pin",
]

#: The committed file that pins the kit.
MANIFEST_PATH: Path = REPO_ROOT / "manifests" / "public-assets.toml"

#: Our README, stored in the zip as ``README.md``.
README_PATH: Path = REPO_ROOT / "data" / "playone-dist" / "README.md"

#: The demo's files the kit ships, in zip order, as the handbook's Chapter 8 lists them.
KIT_FILES: tuple[str, ...] = (
    "PLAYONE.EXE",
    "PFONT.BIN",
    "VDATA.BIN",
    "VAULT/CTRY.FLM",
    "VAULT/CTRY.ALL",
    "VAULT/INTRO.FLM",
    "VAULT/INTRO.ALL",
)

#: The folder under the data root fetch unpacks into.
INTO = "playone-dist"

#: The file fetch writes in :data:`INTO` naming the key it came from.
PIN_FILE = ".public-assets-pin"

#: Every member's zip timestamp, the earliest a zip can hold, so a rebuild is byte-identical.
_ZIP_TIME = (1980, 1, 1, 0, 0, 0)


@dataclass(frozen=True)
class Pin:
    """The kit's place in the public bucket and the bytes it must have."""

    bucket: str
    base_url: str
    key: str
    sha256: str
    bytes: int

    @property
    def url(self) -> str:
        """The no-credential URL of the zip."""
        return f"{self.base_url.rstrip('/')}/{self.key}"


def read_pin(path: Path = MANIFEST_PATH) -> Pin:
    """The pin in *path*; raises CloudAssetsError when a field is missing or mistyped."""
    try:
        table = tomllib.loads(path.read_text(encoding="utf-8"))["playone-dist"]
        fields = [table[name] for name in ("bucket", "base_url", "key", "sha256", "bytes")]
    except (OSError, tomllib.TOMLDecodeError, KeyError, TypeError) as err:
        raise CloudAssetsError(f"cannot read the playone-dist pin in {path}: {err!r}") from err
    bucket, base_url, key, sha256, size = fields
    texts = (bucket, base_url, key, sha256)
    if not isinstance(size, int) or not all(isinstance(v, str) for v in texts):
        raise CloudAssetsError(f"{path}: playone-dist has a field of the wrong type")
    return Pin(bucket, base_url, key, sha256, size)


def manifest_text(pin: Pin) -> str:
    """The text of ``manifests/public-assets.toml`` for *pin*."""
    return (
        "# The handbook's free PLAYONE kit in the public R2 bucket (ADR 0067).\n"
        "# `mise run public-assets -- build` rewrites the key, sha256 and bytes lines.\n"
        "[playone-dist]\n"
        f'bucket = "{pin.bucket}"\n'
        f'base_url = "{pin.base_url}"\n'
        f'key = "{pin.key}"\n'
        f'sha256 = "{pin.sha256}"\n'
        f"bytes = {pin.bytes}\n"
    )


def build_zip(source: Path, readme: Path = README_PATH) -> bytes:
    """The kit zip: :data:`KIT_FILES` from *source*, then *readme* as ``README.md``.

    Members are deflated in a fixed order with fixed timestamps and permissions, so the same
    files always give the same bytes. Raises CloudAssetsError when a file is missing.
    """
    members = [(name, source / name) for name in KIT_FILES] + [("README.md", readme)]
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        for name, path in members:
            try:
                data = path.read_bytes()
            except OSError as err:
                raise CloudAssetsError(f"cannot read kit file {path}: {err}") from err
            info = zipfile.ZipInfo(name, date_time=_ZIP_TIME)
            info.compress_type = zipfile.ZIP_DEFLATED
            info.create_system = 3  # Unix, so the permissions below are read the same everywhere
            info.external_attr = 0o644 << 16
            zf.writestr(info, data, compresslevel=9)
    return out.getvalue()


def key_for(data: bytes) -> str:
    """The bucket key of the kit zip *data*."""
    return f"v1/playone-dist-{hashlib.sha256(data).hexdigest()[:16]}.zip"


def _held_pin(into: Path) -> str | None:
    try:
        return (into / PIN_FILE).read_text(encoding="utf-8").strip() or None
    except OSError:
        return None


def _check_members(names: Sequence[str], into: Path) -> None:
    """Raises CloudAssetsError when a member of *names* would land outside *into*."""
    for name in names:
        path = PurePosixPath(name)
        if path.is_absolute() or ".." in path.parts:
            raise CloudAssetsError(f"playone-dist: member {name} lands outside {into}")


def fetch(pin: Pin, data_root: Path, *, run: CurlRunner = _curl) -> str:
    """Puts the pinned kit in ``<data_root>/playone-dist/``; returns one line saying what it did.

    A folder holding the pinned key is kept; one holding another key is replaced; one without
    :data:`PIN_FILE` is left alone, since fetch did not write it. Raises CloudAssetsError when
    curl fails, the bytes differ from the pin, or the zip cannot be unpacked.
    """
    if not pin.base_url:
        raise CloudAssetsError(
            f"playone-dist: {MANIFEST_PATH.name} has no base_url yet; the bucket's public "
            "r2.dev URL goes there once the owner enables it"
        )
    into = data_root / INTO
    held = _held_pin(into)
    if into.exists() and held == pin.key:
        return f"skipped playone-dist: {into} holds its pin"
    if into.exists() and held is None:
        return f"skipped playone-dist: {into} exists without {PIN_FILE}, so fetch leaves it"
    part = data_root / f".{INTO}.zip.part"
    part.parent.mkdir(parents=True, exist_ok=True)
    try:
        result = run(CURL_ARGV, curl_config(pin.url, part, None))
        if result.returncode != 0:
            raise CloudAssetsError(
                f"playone-dist: curl could not download {pin.url} "
                f"(exit {result.returncode}): {result.stderr.strip() or 'no message'}"
            )
        data = part.read_bytes()
    finally:
        part.unlink(missing_ok=True)
    digest = hashlib.sha256(data).hexdigest()
    if len(data) != pin.bytes or digest != pin.sha256:
        raise CloudAssetsError(
            f"playone-dist: {pin.url} has {len(data)} bytes and sha256 {digest[:12]}, "
            f"but the pin is {pin.bytes} bytes and sha256 {pin.sha256[:12]}"
        )
    new = into.with_name(f"{INTO}.new")
    shutil.rmtree(new, ignore_errors=True)
    new.mkdir()
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as zf:
            _check_members(zf.namelist(), into)
            zf.extractall(new)
        (new / PIN_FILE).write_text(f"{pin.key}\n", encoding="utf-8", newline="\n")
        if into.exists():
            shutil.rmtree(into)
        new.rename(into)
    except (zipfile.BadZipFile, OSError) as err:
        shutil.rmtree(new, ignore_errors=True)
        raise CloudAssetsError(f"playone-dist: cannot unpack {pin.key}: {err}") from err
    except CloudAssetsError:
        shutil.rmtree(new, ignore_errors=True)
        raise
    return f"{'replaced' if held else 'fetched'} playone-dist -> {into}"


def names_in(data: bytes) -> Sequence[str]:
    """The member names of the zip *data*, in order."""
    with zipfile.ZipFile(io.BytesIO(data)) as zf:
        return zf.namelist()
