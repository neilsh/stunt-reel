"""Tests for the PLAYONE kit zip builder and its no-credential fetch (ADR 0067)."""

from __future__ import annotations

import hashlib
import subprocess
from typing import TYPE_CHECKING

import pytest

from stunt_reel import public_assets
from stunt_reel.cloud_assets import CloudAssetsError, read_hash_record

if TYPE_CHECKING:
    from collections.abc import Sequence
    from pathlib import Path

    from stunt_reel.cloud_assets import CurlRunner


def _source(tmp_path: Path) -> Path:
    """A synthetic demo folder: each kit file holds its own name."""
    source = tmp_path / "stisldem"
    for name in public_assets.KIT_FILES:
        (source / name).parent.mkdir(parents=True, exist_ok=True)
        (source / name).write_bytes(name.encode())
    (source / "DRIVER1.BIN").write_bytes(b"left out")
    return source


def _readme(tmp_path: Path) -> Path:
    readme = tmp_path / "README.md"
    readme.write_text("# kit\n", encoding="utf-8")
    return readme


def test_build_zip_is_reproducible_and_ordered(tmp_path: Path) -> None:
    source, readme = _source(tmp_path), _readme(tmp_path)
    first = public_assets.build_zip(source, readme)
    (source / "PLAYONE.EXE").touch()  # a new mtime must not change the bytes
    assert public_assets.build_zip(source, readme) == first
    assert list(public_assets.names_in(first)) == [*public_assets.KIT_FILES, "README.md"]


def test_build_zip_names_a_missing_file(tmp_path: Path) -> None:
    source = _source(tmp_path)
    (source / "VDATA.BIN").unlink()
    with pytest.raises(CloudAssetsError, match=r"VDATA\.BIN"):
        public_assets.build_zip(source, _readme(tmp_path))


def test_manifest_text_round_trips(tmp_path: Path) -> None:
    pin = public_assets.Pin(
        "b", "https://pub.example/", "v1/k.zip", "ab", 3, 1, "src", "basis", "unknown"
    )
    path = tmp_path / "public-assets.toml"
    path.write_text(public_assets.manifest_text(pin), encoding="utf-8")
    assert public_assets.read_pin(path) == pin
    assert pin.url == "https://pub.example/v1/k.zip"


def test_committed_pin_carries_a_complete_provenance_record() -> None:
    pin = public_assets.read_pin()
    assert pin.schema_version == 1
    assert pin.source.strip()
    assert pin.permission_basis.strip()
    assert pin.acquired_on == "unknown"
    assert public_assets.MANIFEST_PATH.read_text(encoding="utf-8") == public_assets.manifest_text(
        pin
    )


def _pin_text(extra: str = "", *, replace: tuple[str, str] = ("", "")) -> str:
    old, new = replace
    return (
        'bucket = "b"\nbase_url = "https://pub.example"\nkey = "v1/k.zip"\nsha256 = "ab"\n'
        "bytes = 3\nschema_version = 1\n"
        'source = "src"\npermission_basis = "basis"\nacquired_on = "unknown"\n'
        f"{extra}"
    ).replace(old, new)


@pytest.mark.parametrize(
    ("text", "match"),
    [
        (_pin_text(replace=('source = "src"\n', "")), "source"),
        (_pin_text(replace=('permission_basis = "basis"\n', "")), "permission_basis"),
        (_pin_text(replace=('acquired_on = "unknown"\n', "")), "acquired_on"),
        (_pin_text(replace=("schema_version = 1", "schema_version = 2")), "schema_version"),
        (_pin_text(replace=("schema_version = 1", 'schema_version = "1"')), "schema_version"),
        (_pin_text(replace=('source = "src"', 'source = ""')), "non-empty"),
        (_pin_text(replace=('permission_basis = "basis"', 'permission_basis = ""')), "non-empty"),
        (
            _pin_text(replace=('acquired_on = "unknown"', 'acquired_on = "2026-02-30"')),
            "acquired_on",
        ),
        (
            _pin_text(replace=('acquired_on = "unknown"', 'acquired_on = "12 Dec 2026"')),
            "acquired_on",
        ),
        (_pin_text(extra='licence = "MIT"\n'), "unknown keys"),
    ],
)
def test_read_pin_rejects_an_incomplete_provenance_record(
    tmp_path: Path, text: str, match: str
) -> None:
    path = tmp_path / "public-assets.toml"
    path.write_text(f"[playone-dist]\n{text}", encoding="utf-8")
    with pytest.raises(CloudAssetsError, match=match):
        public_assets.read_pin(path)


def _pin_and_runner(
    data: bytes,
) -> tuple[public_assets.Pin, list[str]]:
    pin = public_assets.Pin(
        "b", "https://pub.example", public_assets.key_for(data),
        hashlib.sha256(data).hexdigest(), len(data), 1, "src", "basis", "2026-01-02",
    )  # fmt: skip
    return pin, []


def _runner(data: bytes, calls: list[str]) -> CurlRunner:
    def run(argv: Sequence[str], stdin: str) -> subprocess.CompletedProcess[str]:
        calls.append(stdin)
        out = stdin.split('output = "')[1].split('"', maxsplit=1)[0]
        with open(out, "wb") as f:  # noqa: PTH123 - mirrors curl writing its output
            f.write(data)
        return subprocess.CompletedProcess(argv, 0, "", "")

    return run


def test_fetch_unpacks_without_credentials_then_skips(tmp_path: Path) -> None:
    data = public_assets.build_zip(_source(tmp_path), _readme(tmp_path))
    pin, calls = _pin_and_runner(data)
    root = tmp_path / "root"
    line = public_assets.fetch(pin, root, {}, run=_runner(data, calls))
    assert line.startswith("fetched")
    assert (root / "playone-dist" / "VAULT" / "INTRO.ALL").read_bytes() == b"VAULT/INTRO.ALL"
    assert "\nuser = " not in calls[0]  # no key pair is sent
    assert public_assets.fetch(pin, root, {}, run=_runner(data, calls)).startswith("skipped")
    assert len(calls) == 1
    assert read_hash_record(root / "playone-dist", public_assets.HASHES_FILE) == {
        name: hashlib.sha256((root / "playone-dist" / name).read_bytes()).hexdigest()
        for name in [*public_assets.KIT_FILES, "README.md"]
    }


@pytest.mark.parametrize("change", ["modify", "delete", "legacy", "tamper-record"])
def test_fetch_replaces_a_cache_that_fails_its_record_once(tmp_path: Path, change: str) -> None:
    data = public_assets.build_zip(_source(tmp_path), _readme(tmp_path))
    pin, calls = _pin_and_runner(data)
    root = tmp_path / "root"
    into = root / "playone-dist"
    public_assets.fetch(pin, root, {}, run=_runner(data, calls))
    target = into / "VAULT" / "INTRO.ALL"
    if change == "modify":
        target.write_bytes(b"tampered")
    elif change == "delete":
        target.unlink()
    elif change == "legacy":
        (into / public_assets.HASHES_FILE).unlink()
    else:
        (into / public_assets.HASHES_FILE).write_text("not a hash record\n", encoding="utf-8")
    line = public_assets.fetch(pin, root, {}, run=_runner(data, calls))
    assert line.startswith("replaced")
    assert len(calls) == 2
    assert target.read_bytes() == b"VAULT/INTRO.ALL"
    record = read_hash_record(into, public_assets.HASHES_FILE)
    assert record is not None
    assert record["VAULT/INTRO.ALL"] == hashlib.sha256(b"VAULT/INTRO.ALL").hexdigest()


def test_fetch_rejects_bytes_that_differ_from_the_pin(tmp_path: Path) -> None:
    data = public_assets.build_zip(_source(tmp_path), _readme(tmp_path))
    pin, calls = _pin_and_runner(data)
    with pytest.raises(CloudAssetsError, match="but the pin"):
        public_assets.fetch(pin, tmp_path / "root", {}, run=_runner(data + b"x", calls))
    assert not (tmp_path / "root" / "playone-dist").exists()


def test_fetch_leaves_a_folder_it_did_not_write(tmp_path: Path) -> None:
    data = public_assets.build_zip(_source(tmp_path), _readme(tmp_path))
    pin, calls = _pin_and_runner(data)
    (tmp_path / "root" / "playone-dist").mkdir(parents=True)
    assert public_assets.fetch(pin, tmp_path / "root", {}, run=_runner(data, calls)).startswith(
        "skipped"
    )
    assert calls == []


def test_download_reads_the_site_without_r2_variables(tmp_path: Path) -> None:
    data = public_assets.build_zip(_source(tmp_path), _readme(tmp_path))
    pin, calls = _pin_and_runner(data)
    assert public_assets.download(pin, tmp_path, {}, run=_runner(data, calls)) == data
    assert f'url = "https://pub.example/{pin.key}"' in calls[0]


def test_download_reads_the_private_bucket_with_a_key_pair(tmp_path: Path) -> None:
    data = public_assets.build_zip(_source(tmp_path), _readme(tmp_path))
    pin, calls = _pin_and_runner(data)
    env = {"R2_ACCOUNT_ID": "acct", "R2_ACCESS_KEY_ID": "id", "R2_SECRET_ACCESS_KEY": "s"}
    public_assets.download(pin, tmp_path, env, run=_runner(data, calls))
    assert f'url = "https://acct.r2.cloudflarestorage.com/b/{pin.key}"' in calls[0]
    assert 'user = "id:s"' in calls[0]


def test_download_reads_the_rest_api_with_only_an_account(tmp_path: Path) -> None:
    data = public_assets.build_zip(_source(tmp_path), _readme(tmp_path))
    pin, calls = _pin_and_runner(data)
    public_assets.download(pin, tmp_path, {"R2_ACCOUNT_ID": "acct"}, run=_runner(data, calls))
    assert "api.cloudflare.com/client/v4/accounts/acct/r2/buckets/b/objects/" in calls[0]
    assert "\nuser = " not in calls[0]


def test_download_keeps_the_key_pair_out_of_a_curl_error(tmp_path: Path) -> None:
    pin = public_assets.Pin(
        "b", "https://pub.example", "v1/k.zip", "ab", 3, 1, "src", "basis", "unknown"
    )
    env = {
        "R2_ACCOUNT_ID": "acct",
        "R2_ACCESS_KEY_ID": "keyid42",
        "R2_SECRET_ACCESS_KEY": "sekret9",
    }

    def run(argv: Sequence[str], _stdin: str) -> subprocess.CompletedProcess[str]:
        return subprocess.CompletedProcess(argv, 22, "", "bad user keyid42:sekret9")

    with pytest.raises(CloudAssetsError) as err:
        public_assets.download(pin, tmp_path, env, run=run)
    assert "keyid42" not in str(err.value)
    assert "sekret9" not in str(err.value)
