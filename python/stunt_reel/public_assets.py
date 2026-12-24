"""The handbook's free PLAYONE kit, a zip the project site serves (ADR 0067).

``manifests/public-assets.toml`` pins the zip: the private bucket it is uploaded to, the site
URL it is served under, its key, sha256 and size. :func:`build_zip` makes the same bytes from
the same files on any machine. :func:`download` reads it from the private bucket when the R2
variables are set (a cloud session, the Pages deploy), else from the site with no credentials;
:func:`fetch` unpacks it into ``<data root>/playone-dist/``, recording the sha256 of every file
it extracted beside its pin and re-verifying that record before skipping a folder.
"""

from __future__ import annotations

import hashlib
import io
import json
import shutil
import tomllib
import zipfile
from dataclasses import dataclass
from pathlib import Path, PurePosixPath
from typing import TYPE_CHECKING

from stunt_reel.cloud_assets import (
    CURL_ARGV,
    REQUIRED_ENV,
    REST_HOST,
    CloudAssetsError,
    CurlRunner,
    _credentials,
    _curl,
    _is_valid_acquired_on,
    _redacted,
    check_hashes,
    curl_config,
    write_hash_record,
)
from stunt_reel.dataroot import REPO_ROOT

if TYPE_CHECKING:
    from collections.abc import Mapping, Sequence

__all__ = [
    "HASHES_FILE",
    "INTO",
    "KIT_FILES",
    "MANIFEST_PATH",
    "PIN_FILE",
    "README_PATH",
    "Pin",
    "build_zip",
    "download",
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

#: The file fetch writes in :data:`INTO` recording the sha256 of every extracted file (#2608).
HASHES_FILE = ".public-assets-hashes"

#: Every member's zip timestamp, the earliest a zip can hold, so a rebuild is byte-identical.
_ZIP_TIME = (1980, 1, 1, 0, 0, 0)


@dataclass(frozen=True)
class Pin:
    """The kit's place in the public bucket, the bytes it must have, and its provenance (#2609).

    ``acquired_on`` is ``"unknown"`` when no acquisition date is documented, else ``YYYY-MM-DD``;
    it is never a build, pack or upload date.
    """

    bucket: str
    base_url: str
    key: str
    sha256: str
    bytes: int
    schema_version: int
    source: str
    permission_basis: str
    acquired_on: str

    @property
    def url(self) -> str:
        """The zip's URL on the project site, which needs no credentials."""
        return f"{self.base_url.rstrip('/')}/{self.key}"


def read_pin(path: Path = MANIFEST_PATH) -> Pin:
    """The pin in *path*; raises CloudAssetsError when a field is missing or mistyped.

    The provenance fields are required and validated (#2609): ``schema_version`` must be the
    integer 1, ``source`` and ``permission_basis`` non-empty strings, ``acquired_on``
    ``"unknown"`` or a valid ``YYYY-MM-DD`` date, and no unknown keys are accepted.
    """
    names = (
        "bucket",
        "base_url",
        "key",
        "sha256",
        "bytes",
        "schema_version",
        "source",
        "permission_basis",
        "acquired_on",
    )
    try:
        table = tomllib.loads(path.read_text(encoding="utf-8"))["playone-dist"]
        unknown = sorted(set(table) - set(names))
        if unknown:
            raise CloudAssetsError(f"{path}: [playone-dist] has unknown keys {', '.join(unknown)}")
        fields = [table[name] for name in names]
    except (OSError, tomllib.TOMLDecodeError, KeyError, TypeError) as err:
        raise CloudAssetsError(f"cannot read the playone-dist pin in {path}: {err!r}") from err
    bucket, base_url, key, sha256, size, schema_version, source, basis, acquired_on = fields
    texts = (bucket, base_url, key, sha256, source, basis)
    if (
        isinstance(size, bool)
        or not isinstance(size, int)
        or not all(isinstance(v, str) for v in texts)
    ):
        raise CloudAssetsError(f"{path}: playone-dist has a field of the wrong type")
    if (
        isinstance(schema_version, bool)
        or not isinstance(schema_version, int)
        or schema_version != 1
    ):
        raise CloudAssetsError(f"{path}: [playone-dist] schema_version must be the integer 1")
    if not source.strip() or not basis.strip():
        raise CloudAssetsError(
            f"{path}: [playone-dist] source and permission_basis must be non-empty"
        )
    if not _is_valid_acquired_on(acquired_on):
        raise CloudAssetsError(
            f'{path}: [playone-dist] acquired_on must be "unknown" or a YYYY-MM-DD date'
        )
    return Pin(bucket, base_url, key, sha256, size, schema_version, source, basis, acquired_on)


def manifest_text(pin: Pin) -> str:
    """The text of ``manifests/public-assets.toml`` for *pin*."""
    return (
        "# The handbook's free PLAYONE kit: uploaded to the private R2 bucket, served by the\n"
        "# project site under base_url (ADR 0067).\n"
        "# `mise run public-assets -- build` rewrites the key, sha256 and bytes lines,\n"
        "# preserving the provenance fields, which record the kit's source, its permission\n"
        "# basis and when it was acquired (`acquired_on` is never a build or upload date).\n"
        "[playone-dist]\n"
        f'bucket = "{pin.bucket}"\n'
        f'base_url = "{pin.base_url}"\n'
        f'key = "{pin.key}"\n'
        f'sha256 = "{pin.sha256}"\n'
        f"bytes = {pin.bytes}\n"
        f"schema_version = {pin.schema_version}\n"
        f"source = {json.dumps(pin.source)}\n"
        f"permission_basis = {json.dumps(pin.permission_basis)}\n"
        f"acquired_on = {json.dumps(pin.acquired_on)}\n"
    )


def build_zip(source: Path, readme: Path = README_PATH) -> bytes:
    """The kit zip: :data:`KIT_FILES` from *source*, then *readme* as ``README.md``.

    Members are deflated in a fixed order with fixed timestamps and permissions, so the same
    files give the same bytes under the same zlib; zlib-ng (Windows Python 3.15) deflates
    differently from stock zlib, so the pin, not a rebuild, is the reference. Raises CloudAssetsError when a file is missing.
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


def _source_url(pin: Pin, env: Mapping[str, str]) -> tuple[str, tuple[str, str] | None]:
    """Where :func:`download` reads *pin*: the private bucket when :data:`REQUIRED_ENV` is set."""
    if not env.get(REQUIRED_ENV[0]):
        return pin.url, None
    account, key_pair = _credentials(env)
    if key_pair is None:
        # As in cloud_assets: the agent proxy's Bearer token reads R2's REST API.
        base = f"https://{REST_HOST}/client/v4/accounts/{account}/r2/buckets/{pin.bucket}/objects"
        return f"{base}/{pin.key}", None
    return f"https://{account}.r2.cloudflarestorage.com/{pin.bucket}/{pin.key}", key_pair


def download(pin: Pin, work: Path, env: Mapping[str, str], *, run: CurlRunner = _curl) -> bytes:
    """The pinned zip's bytes, checked against *pin*; *work* holds the partial download.

    Raises:
        MissingCredentials: half of the R2 key pair is set.
        CloudAssetsError: curl failed or the bytes differ from the pin.
    """
    url, key_pair = _source_url(pin, env)
    part = work / f".{INTO}.zip.part"
    part.parent.mkdir(parents=True, exist_ok=True)
    try:
        result = run(CURL_ARGV, curl_config(url, part, key_pair))
        if result.returncode != 0:
            detail = _redacted(result.stderr.strip(), key_pair or ()) or "no message"
            raise CloudAssetsError(
                f"playone-dist: curl could not download {url} (exit {result.returncode}): {detail}"
            )
        data = part.read_bytes()
    finally:
        part.unlink(missing_ok=True)
    digest = hashlib.sha256(data).hexdigest()
    if len(data) != pin.bytes or digest != pin.sha256:
        raise CloudAssetsError(
            f"playone-dist: {pin.key} has {len(data)} bytes and sha256 {digest[:12]}, "
            f"but the pin is {pin.bytes} bytes and sha256 {pin.sha256[:12]}"
        )
    return data


def fetch(pin: Pin, data_root: Path, env: Mapping[str, str], *, run: CurlRunner = _curl) -> str:
    """Puts the pinned kit in ``<data_root>/playone-dist/``; returns one line saying what it did.

    A folder holding the pinned key and matching every file of its :data:`HASHES_FILE` record is
    kept; one holding another key, a missing or mismatched recorded file, or a pin without a
    record is deleted and downloaded once more; one without :data:`PIN_FILE` is left alone,
    since fetch did not write it. Raises CloudAssetsError when :func:`download` fails or the zip
    cannot be unpacked.
    """
    into = data_root / INTO
    held = _held_pin(into)
    if into.exists() and held == pin.key and check_hashes(into, HASHES_FILE) is None:
        return f"skipped playone-dist: {into} holds its pin and every recorded file matches"
    if into.exists() and held is None:
        return f"skipped playone-dist: {into} exists without {PIN_FILE}, so fetch leaves it"
    data = download(pin, data_root, env, run=run)
    new = into.with_name(f"{INTO}.new")
    shutil.rmtree(new, ignore_errors=True)
    new.mkdir()
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as zf:
            _check_members(zf.namelist(), into)
            zf.extractall(new)
        (new / PIN_FILE).write_text(f"{pin.key}\n", encoding="utf-8", newline="\n")
        write_hash_record(new, HASHES_FILE, skip=(PIN_FILE, HASHES_FILE))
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
