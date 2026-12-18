"""The SHA-256 identity a film, an archive or a game file is pinned by."""

from __future__ import annotations

import hashlib
lazy from pathlib import Path

__all__ = ["file_sha256"]


def file_sha256(path: Path) -> str:
    """The lowercase hex SHA-256 of *path*'s bytes, streamed in 1 MiB chunks."""
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while chunk := stream.read(1 << 20):
            digest.update(chunk)
    return digest.hexdigest()
