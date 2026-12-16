"""The ``SHA256SUMS`` manifest the Pages build publishes beside the site (#2611).

:func:`write_manifest` hashes every file under the deployed site directory except the manifest
itself and writes the hashes in ``sha256sum`` format, one ``<hex>  <relative posix path>`` line
per file sorted by relative path so the manifest is deterministic.
"""

from __future__ import annotations

import hashlib
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterable
    from pathlib import Path

__all__ = ["MANIFEST_NAME", "manifest_entries", "manifest_text", "sha256_file", "write_manifest"]

#: The manifest's name at the site root; it never covers itself.
MANIFEST_NAME = "SHA256SUMS"

#: Bytes read per chunk when hashing; large site assets are streamed.
_CHUNK = 1 << 20


def sha256_file(path: Path) -> str:
    """The lowercase hex SHA-256 of *path*'s bytes."""
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while chunk := stream.read(_CHUNK):
            digest.update(chunk)
    return digest.hexdigest()


def manifest_entries(root: Path) -> list[tuple[str, str]]:
    """Each file under *root* except the manifest itself as (relative posix path, sha256), sorted."""
    resolved = root.resolve()
    entries = [
        (path.relative_to(resolved).as_posix(), sha256_file(path))
        for path in resolved.rglob("*")
        if path.is_file()
    ]
    return sorted((relative, digest) for relative, digest in entries if relative != MANIFEST_NAME)


def manifest_text(entries: Iterable[tuple[str, str]]) -> str:
    """The ``sha256sum``-format lines for (relative path, sha256) *entries*."""
    return "".join(f"{digest}  {relative}\n" for relative, digest in entries)


def write_manifest(root: Path) -> tuple[Path, int]:
    """Write ``SHA256SUMS`` at *root* covering every other file; returns its path and count."""
    if not root.is_dir():
        raise NotADirectoryError(f"{root} is not a directory")
    entries = manifest_entries(root)
    target = root / MANIFEST_NAME
    target.write_bytes(manifest_text(entries).encode("utf-8"))
    return target, len(entries)
