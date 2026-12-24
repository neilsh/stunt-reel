"""Tests for ``stunt_reel.hashing``."""

from __future__ import annotations

import hashlib
from typing import TYPE_CHECKING

from stunt_reel.hashing import file_sha256

if TYPE_CHECKING:
    from pathlib import Path


def test_file_sha256_matches_hashlib_across_the_chunk_boundary(tmp_path: Path) -> None:
    """A file larger than one 1 MiB read streams to the same digest as hashing it whole."""
    data = bytes(range(256)) * (4096 + 3)  # a little over 1 MiB, not a chunk multiple
    path = tmp_path / "blob.bin"
    path.write_bytes(data)
    assert file_sha256(path) == hashlib.sha256(data).hexdigest()


def test_file_sha256_of_an_empty_file(tmp_path: Path) -> None:
    path = tmp_path / "empty.bin"
    path.write_bytes(b"")
    assert file_sha256(path) == hashlib.sha256(b"").hexdigest()
