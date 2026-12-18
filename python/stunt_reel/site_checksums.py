"""The ``SHA256SUMS`` manifest the Pages build publishes beside the site (#2611).

:func:`write_manifest` hashes every file under the deployed site directory except the manifest
itself and writes the hashes in ``sha256sum`` format, one ``<hex>  <relative posix path>`` line
per file sorted by relative path so the manifest is deterministic.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from stunt_reel.hashing import file_sha256

if TYPE_CHECKING:
    from collections.abc import Iterable
    from pathlib import Path

__all__ = ["MANIFEST_NAME", "manifest_entries", "manifest_text", "write_manifest"]

#: The manifest's name at the site root; it never covers itself.
MANIFEST_NAME = "SHA256SUMS"


def manifest_entries(root: Path) -> list[tuple[str, str]]:
    """Each file under *root* except the manifest itself as (relative posix path, sha256), sorted."""
    resolved = root.resolve()
    entries = [
        (path.relative_to(resolved).as_posix(), file_sha256(path))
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
