"""The cloud asset archives: selection, deterministic tar, pack, fetch and upload."""

from __future__ import annotations

import compression.zstd
import dataclasses
import hashlib
import importlib.util
import io
import itertools
import os
import shutil
import subprocess
import tarfile
import tomllib
from pathlib import Path, PurePosixPath
from typing import TYPE_CHECKING, Any

import pytest

from stunt_reel import cloud_assets, parity_layout, references
from stunt_reel.cloud_assets import (
    CURL_ARGV,
    HASHES_FILE,
    KEY_PAIR_ENV,
    MANIFEST_PATH,
    PIN_FILE,
    REQUIRED_ENV,
    WRANGLER_VERSION,
    Archive,
    CloudAssetsError,
    Manifest,
    MissingCredentials,
    Provenance,
    ProvenanceEntry,
    check_manifest_sources,
    check_references,
    curl_config,
    fetch,
    manifest_text,
    pack,
    put,
    read_hash_record,
    read_manifest,
    select_files,
    status,
    tar_bytes,
    upload,
    verify,
    verify_cache,
    with_archive,
)
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.references import capture_digest

if TYPE_CHECKING:
    from collections.abc import Sequence


def _write(root: Path, files: dict[str, bytes]) -> None:
    for name, data in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)


def _stuntisl_tree(root: Path) -> None:
    _write(
        root,
        {
            "RES/GAME.RES": b"game",
            "RES/music1.xmi": b"m1",
            "RES/MUSIC2.ESS": b"m2",
            "VAULT/CTRY.FLM": b"film",
        },
    )
    # A second folder spelled in lower case on a case-preserving disk ([I8]).
    _write(root, {"res/Music1.Xmp": b"m1p"})


def test_select_files_applies_include_and_exclude_case_insensitively(tmp_path: Path) -> None:
    _stuntisl_tree(tmp_path)
    stuntisl = read_manifest().archives["corpus-stuntisl"]
    assert select_files(tmp_path, stuntisl) == ["RES/GAME.RES", "VAULT/CTRY.FLM"]


def test_select_files_leaves_out_the_pin_file(tmp_path: Path) -> None:
    base = tmp_path / "tree"
    _write(
        base,
        {"RES/GAME.RES": b"game", PIN_FILE: b"v2/key\n", HASHES_FILE: b"hash  RES/GAME.RES\n"},
    )
    assert select_files(base, read_manifest().archives["corpus-stuntisl"]) == ["RES/GAME.RES"]


def test_select_files_refuses_an_include_that_matches_nothing(tmp_path: Path) -> None:
    _write(tmp_path, {"RES/GAME.RES": b"game"})
    films = Archive("films", "corpus/x", ("VAULT/*.FLM",), ())
    with pytest.raises(CloudAssetsError, match=r"VAULT/\*\.FLM"):
        select_files(tmp_path, films)


def test_tar_bytes_is_independent_of_mtime_and_creation_order(tmp_path: Path) -> None:
    files = {"b/two.bin": b"2", "a/one.bin": b"1", "c.bin": b"3"}
    first, second = tmp_path / "first", tmp_path / "second"
    _write(first, files)
    _write(second, dict(reversed(files.items())))
    for stamp, name in enumerate(files):
        os.utime(second / name, (1_000_000 + stamp, 1_000_000 + stamp))
    members = sorted(files)
    assert tar_bytes(first, members) == tar_bytes(second, members)


def test_tar_members_use_forward_slashes_and_fixed_metadata(tmp_path: Path) -> None:
    _write(tmp_path, {"RES/GAME.RES": b"game", "VAULT/CTRY.FLM": b"film"})
    data = tar_bytes(tmp_path, ["RES/GAME.RES", "VAULT/CTRY.FLM"])
    with tarfile.open(fileobj=io.BytesIO(data)) as tar:
        infos = tar.getmembers()
        assert [i.name for i in infos] == ["RES/GAME.RES", "VAULT/CTRY.FLM"]
        for info in infos:
            assert "\\" not in info.name
            assert info.isfile()
            assert (info.mtime, info.uid, info.gid, info.uname, info.gname, info.mode) == (
                0,
                0,
                0,
                "",
                "",
                0o644,
            )
        extracted = tar.extractfile("VAULT/CTRY.FLM")
        assert extracted is not None
        assert extracted.read() == b"film"


def test_manifest_round_trips_through_its_text(tmp_path: Path) -> None:
    manifest = read_manifest(MANIFEST_PATH)
    copy = tmp_path / "cloud-assets.toml"
    copy.write_text(manifest_text(manifest), encoding="utf-8")
    assert read_manifest(copy) == manifest


def test_committed_manifest_carries_a_complete_provenance_record() -> None:
    manifest = read_manifest()
    assert "provenance" not in manifest.archives
    provenance = manifest.provenance
    assert provenance is not None
    assert provenance.schema_version == 1
    assert provenance.source.strip()
    assert provenance.permission_basis.strip()
    assert provenance.acquired_on == "unknown"
    assert set(provenance.exceptions) <= set(manifest.archives)


def _provenance_manifest(tmp_path: Path, provenance_text: str) -> Manifest:
    path = tmp_path / "m.toml"
    path.write_text(
        f'bucket = "b"\nversion = "v2"\n{provenance_text}\n[x]\ninto = "x"\n', encoding="utf-8"
    )
    return read_manifest(path)


_VALID_PROVENANCE = (
    '[provenance]\nschema_version = 1\nsource = "src"\n'
    'permission_basis = "basis"\nacquired_on = "unknown"\n'
)


def test_provenance_is_optional_in_a_synthetic_manifest(tmp_path: Path) -> None:
    assert _provenance_manifest(tmp_path, "").provenance is None


@pytest.mark.parametrize(
    ("provenance_text", "match"),
    [
        (_VALID_PROVENANCE.replace('source = "src"\n', ""), "source"),
        (_VALID_PROVENANCE.replace('permission_basis = "basis"\n', ""), "permission_basis"),
        (_VALID_PROVENANCE.replace('acquired_on = "unknown"\n', ""), "acquired_on"),
        (_VALID_PROVENANCE.replace("schema_version = 1", "schema_version = 2"), "schema_version"),
        (_VALID_PROVENANCE.replace("schema_version = 1", 'schema_version = "1"'), "schema_version"),
        (
            _VALID_PROVENANCE.replace("schema_version = 1", "schema_version = true"),
            "schema_version",
        ),
        (_VALID_PROVENANCE.replace('source = "src"', 'source = ""'), "source"),
        (
            _VALID_PROVENANCE.replace('permission_basis = "basis"', 'permission_basis = ""'),
            "permission_basis",
        ),
        (
            _VALID_PROVENANCE.replace('acquired_on = "unknown"', 'acquired_on = "2026-02-30"'),
            "acquired_on",
        ),
        (
            _VALID_PROVENANCE.replace('acquired_on = "unknown"', 'acquired_on = "2026/01/02"'),
            "acquired_on",
        ),
        (_VALID_PROVENANCE + 'licence = "MIT"\n', "unknown keys"),
        (
            _VALID_PROVENANCE
            + '[provenance.exceptions.no-such]\nsource = "s"\npermission_basis = "b"\nacquired_on = "unknown"\n',
            "no archive",
        ),
        (
            _VALID_PROVENANCE
            + '[provenance.exceptions.x]\nsource = "s"\nacquired_on = "unknown"\n',
            "permission_basis",
        ),
        (
            _VALID_PROVENANCE
            + '[provenance.exceptions.x]\nsource = "s"\npermission_basis = "b"\nacquired_on = "yesterday"\n',
            "acquired_on",
        ),
        (
            _VALID_PROVENANCE
            + '[provenance.exceptions.x]\nsource = "s"\npermission_basis = "b"\nacquired_on = "unknown"\nextra = 1\n',
            "unknown keys",
        ),
    ],
)
def test_read_manifest_rejects_an_incomplete_provenance_record(
    tmp_path: Path, provenance_text: str, match: str
) -> None:
    with pytest.raises(CloudAssetsError, match=match):
        _provenance_manifest(tmp_path, provenance_text)


def test_provenance_exceptions_round_trip_sorted_by_archive(tmp_path: Path) -> None:
    manifest = Manifest(
        "b",
        "v2",
        {
            "b": Archive("b", "b", ("**",), ()),
            "a": Archive("a", "a", ("**",), ()),
        },
        Provenance(
            1,
            "src",
            "basis",
            "2026-01-02",
            {
                "b": ProvenanceEntry("sb", "bb", "unknown"),
                "a": ProvenanceEntry("sa", "ba", "2025-12-31"),
            },
        ),
    )
    text = manifest_text(manifest)
    assert text.index("[provenance.exceptions.a]") < text.index("[provenance.exceptions.b]")
    path = tmp_path / "m.toml"
    path.write_text(text, encoding="utf-8")
    assert read_manifest(path) == manifest


def test_pack_preserves_the_provenance_record(tmp_path: Path) -> None:
    manifest = read_manifest()
    packed = pack(manifest, "corpus-stuntisl", _data_root(tmp_path), tmp_path / "out")
    updated = with_archive(manifest, packed)
    assert updated.provenance == manifest.provenance
    path = tmp_path / "m.toml"
    path.write_text(manifest_text(updated), encoding="utf-8")
    assert read_manifest(path).provenance == manifest.provenance


def test_committed_manifest_names_the_spec_archives() -> None:
    m = read_manifest()
    assert (m.bucket, m.version, sorted(n for n in m.archives if not _community(n))) == (
        "stunt-reel-internal-assets",
        "v2",
        sorted(
            [
                "captures",
                "corpus-freeflight",
                "corpus-sitools",
                "corpus-sodparse",
                "corpus-patches",
                "corpus-stisldem",
                "corpus-stuntisl",
                "corpus-patched-retail",
                "corpus-community-sets",
                "corpus-community-films",
                "corpus-community-films-all",
                CATALOG_ARCHIVE,
                *(f"captures-video-{f}" for f in VIDEO_FILMS),
            ]
        ),
    )
    assert m.archives["corpus-freeflight"].into == "corpus/siarchive/Developer/FreeFlight"


ON_DEMAND_CORPUS = (
    "corpus-patched-retail",
    "corpus-community-sets",
    "corpus-community-films",
    "corpus-community-films-all",
)
CATALOG_ARCHIVE = "catalog-shapes"
VIDEO_FILMS = ("balloon", "bomb", "ctry", "intro", "land", "location", "traintnl")


def _community(name: str) -> bool:
    """Whether *name* is a per-film community capture or video archive (#2133)."""
    return name.startswith("captures-") and name not in {f"captures-video-{f}" for f in VIDEO_FILMS}


def test_committed_community_archives_are_per_film_on_demand_and_pinned() -> None:
    community = [a for n, a in read_manifest().archives.items() if _community(n)]
    assert community
    for a in community:
        folder, slug = (
            ("captures-video", a.name.removeprefix("captures-video-"))
            if a.name.startswith("captures-video-")
            else ("captures", a.name.removeprefix("captures-"))
        )
        assert a.into == f"{folder}/{slug}"
        assert a.on_demand
        assert a.key is not None
        assert a.sha256 is not None


def test_committed_video_archives_are_on_demand_and_pinned() -> None:
    m = read_manifest()
    for film in VIDEO_FILMS:
        a = m.archives[f"captures-video-{film}"]
        slug = references.read_reference(REPO_ROOT, film).slug
        assert (a.into, a.include, a.on_demand, a.key) == (
            parity_layout.video_path(slug).as_posix(),
            ("capture.avi", "meta.json", "stream.mkv", "stream.json"),
            True,
            a.key,
        )
        assert a.key is not None
        assert a.sha256 is not None
    assert not any(
        a.on_demand
        for n, a in m.archives.items()
        if not n.startswith("captures-video-")
        and n not in (*ON_DEMAND_CORPUS, CATALOG_ARCHIVE)
        and not _community(n)
    )
    assert all(m.archives[n].on_demand for n in (*ON_DEMAND_CORPUS, CATALOG_ARCHIVE))


def test_committed_catalog_shapes_record_agrees_with_its_pin() -> None:
    record = REPO_ROOT / "manifests" / "catalog-shapes.toml"
    assert record.exists() == (read_manifest().archives[CATALOG_ARCHIVE].key is not None)
    if record.exists():
        data = tomllib.loads(record.read_text(encoding="utf-8"))
        assert data["failed_films"] == []
        assert data["catalogued_films"] == data["expected_films"]


def test_committed_manifest_is_what_manifest_text_writes() -> None:
    text = MANIFEST_PATH.read_text(encoding="utf-8")
    assert manifest_text(read_manifest()) == text


def test_check_manifest_sources_ignores_an_on_demand_archive(tmp_path: Path) -> None:
    repo = _manifest_repo(tmp_path, "captures-video/x", "A.BIN")
    video = Archive("v", "captures-video/x", ("**",), (), on_demand=True)
    manifest = dataclasses.replace(read_manifest(), archives={"v": video})
    assert any("no archive holds" in m for m in check_manifest_sources(manifest, repo))


def test_bare_pack_skips_an_on_demand_archive() -> None:
    video = Archive("v", "captures-video/x", ("capture.avi",), (), on_demand=True)
    plain = Archive("p", "p", ("**",), ())
    manifest = Manifest("b", "v2", {"v": video, "p": plain})
    assert cloud_assets.default_names(manifest) == ["p"]


def _entry(tmp_path: Path, extra: str) -> Archive:
    path = tmp_path / "m.toml"
    path.write_text(f'bucket = "b"\nversion = "v2"\n[x]\ninto = "x"\n{extra}\n', encoding="utf-8")
    return read_manifest(path).archives["x"]


def test_on_demand_defaults_false_and_parses_true(tmp_path: Path) -> None:
    assert _entry(tmp_path, "").on_demand is False
    assert _entry(tmp_path, "on_demand = true").on_demand is True
    with pytest.raises(CloudAssetsError, match="on_demand"):
        _entry(tmp_path, 'on_demand = "yes"')


def test_on_demand_round_trips_through_the_manifest_text(tmp_path: Path) -> None:
    path = tmp_path / "m.toml"
    path.write_text(manifest_text(read_manifest(MANIFEST_PATH)), encoding="utf-8")
    assert read_manifest(path).archives["captures-video-ctry"].on_demand is True


def test_only_an_on_demand_archive_folder_lies_in_another() -> None:
    # Alternative selections of one folder (corpus-community-films and its -all superset)
    # share it: fetching either replaces the folder whole. A folder inside another's survives
    # its replacement only through its own pin file, which an on-demand fetch writes.
    archives = read_manifest().archives.values()
    for one, other in itertools.permutations(archives, 2):
        inner, outer = PurePosixPath(one.into.lower()), PurePosixPath(other.into.lower())
        if inner != outer and inner.is_relative_to(outer):
            assert one.on_demand, f"{inner} lies in {outer} but is fetched at session start"


def test_module_exports_its_error() -> None:
    assert issubclass(cloud_assets.CloudAssetsError, RuntimeError)


def _data_root(tmp_path: Path) -> Path:
    root = tmp_path / "data"
    _stuntisl_tree(root / "corpus" / "stuntisl")
    _write(
        root / "captures",
        {
            "vault-ctry/frames/frames/0001.png": b"png",
            "vault-ctry/frames/meta.json": b"{}",
            "vault-ctry/frames.lock": b"",
            "vault-ctry/archives/CTRY.ALL": b"all",
        },
    )
    return root


def _repo(tmp_path: Path, ctry_sha256: str) -> Path:
    repo = tmp_path / "repo"
    _write(
        repo,
        {
            "research/parity/references.toml": (
                f'[ctry]\nfilm = "vault-ctry"\nsha256 = "{ctry_sha256}"\n'
            ).encode()
        },
    )
    return repo


def _frames_digest(data_root: Path) -> str:
    return capture_digest(data_root / "captures" / "vault-ctry" / "frames")


def test_pack_names_the_key_after_the_compressed_hash(tmp_path: Path) -> None:
    data_root, out = _data_root(tmp_path), tmp_path / "out"
    m = read_manifest()
    a = pack(m, "corpus-stuntisl", data_root, out)
    assert a.key is not None
    data = (out / PurePosixPath(a.key).name).read_bytes()
    assert a.sha256 == hashlib.sha256(data).hexdigest()
    assert a.key == f"{m.version}/corpus-stuntisl-{a.sha256[:16]}.tar.zst"
    assert a.bytes == len(data)
    base = data_root / "corpus" / "stuntisl"
    stuntisl = m.archives["corpus-stuntisl"]
    assert compression.zstd.decompress(data) == tar_bytes(base, select_files(base, stuntisl))


def test_pack_captures_records_each_reference_digest(tmp_path: Path) -> None:
    data_root = _data_root(tmp_path)
    digest = _frames_digest(data_root)
    repo = _repo(tmp_path, digest)
    a = pack(read_manifest(), "captures", data_root, tmp_path / "out", repo=repo)
    assert a.references == {"ctry": digest}


def test_pack_captures_leaves_out_a_capture_that_is_not_a_reference(tmp_path: Path) -> None:
    data_root = _data_root(tmp_path)
    _write(data_root / "captures", {"vault-x/frames/frames/0001.png": b"stray"})
    repo = _repo(tmp_path, _frames_digest(data_root))
    a = pack(read_manifest(), "captures", data_root, tmp_path / "out", repo=repo)
    assert a.key is not None
    data = (tmp_path / "out" / PurePosixPath(a.key).name).read_bytes()
    with tarfile.open(fileobj=io.BytesIO(compression.zstd.decompress(data))) as tar:
        names = tar.getnames()
    assert names == [
        "vault-ctry/archives/CTRY.ALL",
        "vault-ctry/frames/frames/0001.png",
        "vault-ctry/frames/meta.json",
    ]


def test_pack_captures_refuses_an_include_only_a_stray_capture_matches(tmp_path: Path) -> None:
    data_root = _data_root(tmp_path)
    (data_root / "captures" / "vault-ctry" / "archives" / "CTRY.ALL").unlink()
    _write(data_root / "captures", {"vault-x/archives/X.ALL": b"stray"})
    repo = _repo(tmp_path, _frames_digest(data_root))
    with pytest.raises(CloudAssetsError, match=r"\*/archives/\*\*"):
        pack(read_manifest(), "captures", data_root, tmp_path / "out", repo=repo)


def test_pack_captures_refuses_a_capture_that_differs_from_its_reference(tmp_path: Path) -> None:
    data_root = _data_root(tmp_path)
    repo = _repo(tmp_path, "0" * 64)
    with pytest.raises(CloudAssetsError, match="ctry") as raised:
        pack(read_manifest(), "captures", data_root, tmp_path / "out", repo=repo)
    assert "mise run capture:pin -- digest --dir" in str(raised.value)
    assert not (tmp_path / "out").exists()


def test_pack_refuses_an_unknown_archive(tmp_path: Path) -> None:
    with pytest.raises(CloudAssetsError, match="no-such"):
        pack(read_manifest(), "no-such", _data_root(tmp_path), tmp_path / "out")


def test_with_archive_replaces_one_archive_in_place() -> None:
    m = read_manifest()
    packed = dataclasses.replace(m.archives["corpus-stisldem"], key="v1/k", sha256="s", bytes=1)
    updated = with_archive(m, packed)
    assert list(updated.archives) == list(m.archives)
    assert updated.archives["corpus-stisldem"] == packed
    assert updated.archives["captures"] == m.archives["captures"]


def test_check_references_reports_a_promoted_reference_not_repacked(tmp_path: Path) -> None:
    repo = _repo(tmp_path, "1" * 64)
    m = read_manifest()
    captures = dataclasses.replace(
        m.archives["captures"], key="v1/captures-0", references={"ctry": "2" * 64}
    )
    [message] = check_references(with_archive(m, captures), repo)
    assert "ctry" in message
    assert "pack" in message


def test_check_references_reports_a_reference_the_archive_lacks(tmp_path: Path) -> None:
    repo = _repo(tmp_path, "1" * 64)
    m = read_manifest()
    captures = dataclasses.replace(
        m.archives["captures"], key="v1/captures-0", references={"intro": "1" * 64}
    )
    [message] = check_references(with_archive(m, captures), repo)
    assert "ctry" in message


def _manifest_repo(tmp_path: Path, game_root: str, source: str) -> Path:
    repo = tmp_path / "repo"
    _write(
        repo,
        {
            "research/parity/references.toml": (
                f'[land]\nfilm = "vault-land"\nsha256 = "{"1" * 64}"\n'
            ).encode(),
            "manifests/all/vault-land.toml": (
                f'game_root = "{game_root}"\n\n[[source]]\nfile = "{source}"\n'
            ).encode(),
        },
    )
    return repo


def test_check_manifest_sources_reports_a_source_the_archive_excludes(tmp_path: Path) -> None:
    repo = _manifest_repo(tmp_path, "corpus/stuntisl", "RES/MUSIC1.ESS")
    [message] = check_manifest_sources(read_manifest(), repo)
    assert "RES/MUSIC1.ESS" in message
    assert "corpus-stuntisl" in message


def test_check_manifest_sources_accepts_a_selected_source(tmp_path: Path) -> None:
    repo = _manifest_repo(tmp_path, "corpus/stuntisl", "RES/MUSIC1.XMA")
    assert check_manifest_sources(read_manifest(), repo) == []


def test_check_manifest_sources_accepts_another_spelling_of_the_game_root(
    tmp_path: Path,
) -> None:
    repo = _manifest_repo(tmp_path, "./corpus/stuntisl/", "RES/MUSIC1.XMA")
    assert check_manifest_sources(read_manifest(), repo) == []


def test_check_manifest_sources_reports_a_game_tree_no_archive_holds(tmp_path: Path) -> None:
    repo = _manifest_repo(tmp_path, "corpus/elsewhere", "RES/GAME.RES")
    [message] = check_manifest_sources(read_manifest(), repo)
    assert "corpus/elsewhere" in message


def test_check_manifest_sources_reads_a_built_tree_from_its_corpus(tmp_path: Path) -> None:
    assert (
        check_manifest_sources(
            read_manifest(), _manifest_repo(tmp_path, "builds/patch3", "RES/GAME.RES")
        )
        == []
    )
    repo = _manifest_repo(tmp_path / "x", "builds/patch3", "RES/MUSIC1.XMI")
    [message] = check_manifest_sources(read_manifest(), repo)
    assert "corpus-stuntisl" in message


def test_check_manifest_sources_reports_a_built_tree_missing_its_patch(tmp_path: Path) -> None:
    m = read_manifest()
    without = dataclasses.replace(
        m, archives={k: v for k, v in m.archives.items() if k != "corpus-patches"}
    )
    [message] = check_manifest_sources(
        without, _manifest_repo(tmp_path, "builds/patch3", "RES/GAME.RES")
    )
    assert "corpus-patches" in message


def test_committed_manifest_holds_every_reference_films_sources() -> None:
    assert check_manifest_sources(read_manifest()) == []


def test_committed_manifest_agrees_with_references_toml() -> None:
    assert check_references(read_manifest()) == []


ENV = {"R2_ACCOUNT_ID": "ACCT", "R2_ACCESS_KEY_ID": "KEYID", "R2_SECRET_ACCESS_KEY": "SECRET"}


def _packed(
    tmp_path: Path, files: dict[str, bytes], *, sha256: str | None = None
) -> tuple[Manifest, bytes]:
    """The committed manifest with corpus-stuntisl pinned to a tar.zst of *files*."""
    source = tmp_path / "source"
    _write(source, files)
    data = compression.zstd.compress(tar_bytes(source, sorted(files)))
    digest = hashlib.sha256(data).hexdigest()
    m = read_manifest()
    pinned = dataclasses.replace(
        m.archives["corpus-stuntisl"],
        key=f"v1/corpus-stuntisl-{digest[:16]}.tar.zst",
        sha256=sha256 or digest,
        bytes=len(data),
    )
    return with_archive(m, pinned), data


def _evil(tmp_path: Path) -> tuple[Manifest, bytes]:
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w") as tar:
        info = tarfile.TarInfo("../evil")
        info.size = 1
        tar.addfile(info, io.BytesIO(b"x"))
    data = compression.zstd.compress(out.getvalue())
    m, _ = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    digest = hashlib.sha256(data).hexdigest()
    pinned = dataclasses.replace(m.archives["corpus-stuntisl"], sha256=digest, bytes=len(data))
    return with_archive(m, pinned), data


class FakeCurl:
    """Writes *payload* where the config's ``output`` names, or fails as told."""

    def __init__(self, payload: bytes = b"", returncode: int = 0, stderr: str = "") -> None:
        self.payload = payload
        self.returncode = returncode
        self.stderr = stderr
        self.calls: list[tuple[list[str], str]] = []

    def __call__(self, argv: Sequence[str], stdin: str) -> subprocess.CompletedProcess[str]:
        self.calls.append((list(argv), stdin))
        if self.returncode == 0:
            [line] = [x for x in stdin.splitlines() if x.startswith("output = ")]
            raw = line.removeprefix("output = ")[1:-1]
            Path(raw.replace('\\"', '"').replace("\\\\", "\\")).write_bytes(self.payload)
        return subprocess.CompletedProcess(list(argv), self.returncode, "", self.stderr)


def test_fetch_extracts_a_matching_archive_into_place(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game", "VAULT/CTRY.FLM": b"film"})
    data_root = tmp_path / "data"
    lines = fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    into = data_root / "corpus" / "stuntisl"
    assert lines == [f"fetched corpus-stuntisl -> {into}"]
    assert (into / "RES" / "GAME.RES").read_bytes() == b"game"
    assert (into / "VAULT" / "CTRY.FLM").read_bytes() == b"film"
    assert (into / PIN_FILE).read_text(encoding="utf-8") == f"{m.archives['corpus-stuntisl'].key}\n"
    assert read_hash_record(into, HASHES_FILE) == {
        "RES/GAME.RES": hashlib.sha256(b"game").hexdigest(),
        "VAULT/CTRY.FLM": hashlib.sha256(b"film").hexdigest(),
    }
    assert not (data_root / "corpus" / "stuntisl.new").exists()
    assert not list(data_root.rglob("*.part"))


def test_fetch_never_touches_a_folder_it_did_not_write(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    _write(into, {"RES/GAME.RES": b"local"})
    run = FakeCurl(data)
    lines = fetch(m, ["corpus-stuntisl"], data_root, {}, run=run)
    assert run.calls == []
    assert lines == [
        f"skipped corpus-stuntisl: {into} exists without {PIN_FILE}, so fetch leaves it"
    ]
    assert sorted(p.name for p in into.rglob("*")) == ["GAME.RES", "RES"]
    assert (into / "RES" / "GAME.RES").read_bytes() == b"local"


def test_fetch_replace_leaves_sibling_folders_alone(tmp_path: Path) -> None:
    old, old_data = _packed(tmp_path / "old", {"RES/GAME.RES": b"v1"})
    new, new_data = _packed(tmp_path / "new", {"RES/GAME.RES": b"v2"})
    data_root = tmp_path / "data"
    fetch(old, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(old_data))
    _write(data_root / "corpus", {"stuntisl.old/KEEP.TXT": b"mine"})
    [line] = fetch(new, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(new_data))
    assert line.startswith("replaced corpus-stuntisl")
    assert (data_root / "corpus" / "stuntisl.old" / "KEEP.TXT").read_bytes() == b"mine"


def test_fetch_whose_delete_stops_keeps_the_old_pin_to_replace_again(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    old, old_data = _packed(tmp_path / "old", {"RES/GAME.RES": b"v1"})
    new, new_data = _packed(tmp_path / "new", {"RES/GAME.RES": b"v2"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    fetch(old, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(old_data))
    old_key = old.archives["corpus-stuntisl"].key
    real_rmtree = shutil.rmtree

    def locked_res(path: Path, ignore_errors: bool = False) -> None:
        if Path(path).name == "RES":
            raise PermissionError("locked")
        real_rmtree(path, ignore_errors=ignore_errors)

    monkeypatch.setattr(shutil, "rmtree", locked_res)
    with pytest.raises(CloudAssetsError, match="cannot delete"):
        fetch(new, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(new_data))
    monkeypatch.undo()
    assert (into / PIN_FILE).read_text(encoding="utf-8").strip() == old_key
    lines = fetch(new, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(new_data))
    assert lines == [f"replaced corpus-stuntisl: {into} held {old_key}"]
    assert (into / "RES" / "GAME.RES").read_bytes() == b"v2"


def test_fetch_refuses_a_leftover_new_folder_it_did_not_make(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    data_root = tmp_path / "data"
    _write(data_root / "corpus" / "stuntisl.new", {"KEEP.TXT": b"mine"})
    with pytest.raises(CloudAssetsError, match="did not make it"):
        fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    assert (data_root / "corpus" / "stuntisl.new" / "KEEP.TXT").read_bytes() == b"mine"


def test_fetch_counts_an_empty_pin_file_as_none(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    _write(into, {PIN_FILE: b"", "RES/GAME.RES": b"local"})
    run = FakeCurl(data)
    lines = fetch(m, ["corpus-stuntisl"], data_root, {}, run=run)
    assert run.calls == []
    assert lines == [
        f"skipped corpus-stuntisl: {into} exists without {PIN_FILE}, so fetch leaves it"
    ]


def test_fetch_whose_rename_fails_leaves_the_folder_to_fetch_again(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    old, old_data = _packed(tmp_path / "old", {"RES/GAME.RES": b"v1"})
    new, new_data = _packed(tmp_path / "new", {"RES/GAME.RES": b"v2"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    fetch(old, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(old_data))

    def locked(_self: Path, _target: Path) -> Path:
        raise PermissionError("locked")

    monkeypatch.setattr(Path, "rename", locked)
    with pytest.raises(CloudAssetsError, match="cannot rename"):
        fetch(new, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(new_data))
    monkeypatch.undo()
    assert not into.exists()
    assert not into.with_name("stuntisl.new").exists()
    lines = fetch(new, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(new_data))
    assert lines == [f"fetched corpus-stuntisl -> {into}"]
    assert (into / "RES" / "GAME.RES").read_bytes() == b"v2"


def test_fetch_skips_a_folder_holding_its_pin_without_a_request(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    data_root = tmp_path / "data"
    fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    run = FakeCurl(data)
    lines = fetch(m, ["corpus-stuntisl"], data_root, {}, run=run)
    assert run.calls == []
    into = data_root / "corpus/stuntisl"
    assert lines == [
        f"skipped corpus-stuntisl: {into} holds its pin and every recorded file matches"
    ]


@pytest.mark.parametrize(
    ("change", "reason"),
    [
        ("modify", "differs from its recorded sha256"),
        ("delete", "is missing"),
    ],
)
def test_fetch_replaces_a_cache_whose_recorded_file_is_tampered(
    tmp_path: Path, change: str, reason: str
) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    target = into / "RES" / "GAME.RES"
    if change == "modify":
        target.write_bytes(b"tampered")
    else:
        target.unlink()
    run = FakeCurl(data)
    [line] = fetch(m, ["corpus-stuntisl"], data_root, ENV, run=run)
    assert len(run.calls) == 1
    assert line.startswith("replaced corpus-stuntisl:")
    assert reason in line
    assert target.read_bytes() == b"game"
    assert read_hash_record(into, HASHES_FILE) == {
        "RES/GAME.RES": hashlib.sha256(b"game").hexdigest()
    }


def test_fetch_replaces_a_legacy_pin_without_a_hash_record(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    (into / HASHES_FILE).unlink()
    run = FakeCurl(data)
    [line] = fetch(m, ["corpus-stuntisl"], data_root, ENV, run=run)
    assert len(run.calls) == 1
    assert "replaced corpus-stuntisl:" in line
    assert "no per-file hash record" in line
    assert read_hash_record(into, HASHES_FILE) == {
        "RES/GAME.RES": hashlib.sha256(b"game").hexdigest()
    }


def test_fetch_replaces_a_folder_it_wrote_for_another_pin(tmp_path: Path) -> None:
    old, old_data = _packed(tmp_path / "old", {"RES/GAME.RES": b"v1", "RES/GONE.RES": b"x"})
    new, new_data = _packed(tmp_path / "new", {"RES/GAME.RES": b"v2"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    fetch(old, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(old_data))
    lines = fetch(new, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(new_data))
    assert lines == [f"replaced corpus-stuntisl: {into} held {old.archives['corpus-stuntisl'].key}"]
    assert (into / "RES" / "GAME.RES").read_bytes() == b"v2"
    assert not (into / "RES" / "GONE.RES").exists()
    assert (into / PIN_FILE).read_text(encoding="utf-8").strip() == new.archives[
        "corpus-stuntisl"
    ].key
    assert sorted(p.name for p in (data_root / "corpus").iterdir()) == ["stuntisl"]


def test_fetch_replaces_an_unmarked_folder_only_when_told(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    _write(into, {"RES/GAME.RES": b"v1 fetched before pin files"})
    lines = fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data), replace_unmarked=True)
    assert lines == [f"replaced corpus-stuntisl: {into} held no {PIN_FILE}"]
    assert (into / "RES" / "GAME.RES").read_bytes() == b"game"


def test_fetch_removes_a_leftover_new_folder_first(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    data_root = tmp_path / "data"
    _write(data_root / "corpus" / "stuntisl.new", {"STALE.TXT": b"old", PIN_FILE: b"v1/k\n"})
    fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    into = data_root / "corpus" / "stuntisl"
    assert sorted(p.name for p in into.iterdir()) == [HASHES_FILE, PIN_FILE, "RES"]
    assert not (data_root / "corpus" / "stuntisl.new").exists()


def test_fetch_refuses_a_hash_mismatch_and_extracts_nothing(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"}, sha256="f" * 64)
    data_root = tmp_path / "data"
    with pytest.raises(CloudAssetsError, match="sha256"):
        fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    assert not (data_root / "corpus" / "stuntisl").exists()
    assert not (data_root / "corpus" / "stuntisl.new").exists()
    assert not list(data_root.rglob("*.part"))


def test_verify_passes_and_leaves_no_trace(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    before = sorted(tmp_path.rglob("*"))
    lines, ok = verify(m, ["corpus-stuntisl"], ENV, run=FakeCurl(data))
    assert ok
    assert lines == [f"verified corpus-stuntisl: {m.archives['corpus-stuntisl'].key}"]
    assert sorted(tmp_path.rglob("*")) == before


def test_verify_reports_a_hash_mismatch(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"}, sha256="f" * 64)
    lines, ok = verify(m, ["corpus-stuntisl"], ENV, run=FakeCurl(data))
    assert not ok
    [line] = lines
    assert line.startswith("FAILED corpus-stuntisl: download:")
    assert "sha256" in line


def test_verify_reports_an_unpack_failure(tmp_path: Path) -> None:
    m, data = _evil(tmp_path)
    lines, ok = verify(m, ["corpus-stuntisl"], ENV, run=FakeCurl(data))
    assert not ok
    assert lines[0].startswith("FAILED corpus-stuntisl: unpack:")
    assert not (tmp_path / "evil").exists()


def test_verify_needs_credentials(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    with pytest.raises(MissingCredentials):
        verify(m, ["corpus-stuntisl"], {}, run=FakeCurl(data))


def test_verify_cache_passes_on_a_matching_cache_without_modifying_it(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game", "VAULT/CTRY.FLM": b"film"})
    data_root = tmp_path / "data"
    fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    before = {
        p.relative_to(data_root).as_posix(): p.read_bytes()
        for p in data_root.rglob("*")
        if p.is_file()
    }
    lines, ok = verify_cache(m, ["corpus-stuntisl"], data_root)
    assert ok
    assert lines == [f"verified corpus-stuntisl: {m.archives['corpus-stuntisl'].key}"]
    after = {
        p.relative_to(data_root).as_posix(): p.read_bytes()
        for p in data_root.rglob("*")
        if p.is_file()
    }
    assert after == before


def test_verify_cache_names_a_mismatched_or_missing_file(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    target = into / "RES" / "GAME.RES"
    target.write_bytes(b"tampered")
    lines, ok = verify_cache(m, ["corpus-stuntisl"], data_root)
    assert not ok
    [line] = lines
    assert line.startswith("FAILED corpus-stuntisl:")
    assert "GAME.RES" in line
    assert "differs from its recorded sha256" in line
    target.unlink()
    lines, ok = verify_cache(m, ["corpus-stuntisl"], data_root)
    assert not ok
    assert "GAME.RES" in lines[0]
    assert "is missing" in lines[0]


def test_verify_cache_fails_on_a_missing_folder_pin_or_record(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    data_root = tmp_path / "data"
    lines, ok = verify_cache(m, ["corpus-stuntisl"], data_root)
    assert not ok
    assert "absent" in lines[0]
    into = data_root / "corpus" / "stuntisl"
    fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    (into / HASHES_FILE).unlink()
    lines, ok = verify_cache(m, ["corpus-stuntisl"], data_root)
    assert not ok
    assert HASHES_FILE in lines[0]
    assert "no per-file hash record" in lines[0]
    (into / PIN_FILE).unlink()
    lines, ok = verify_cache(m, ["corpus-stuntisl"], data_root)
    assert not ok
    assert PIN_FILE in lines[0]


def test_verify_cache_fails_on_an_unpinned_archive_and_skips_on_demand(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    data_root = tmp_path / "data"
    fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    unpinned = _unpinned()
    lines, ok = verify_cache(unpinned, ["corpus-stuntisl"], data_root)
    assert not ok
    assert "no pin" in lines[0]
    lines, ok = verify_cache(_with_on_demand(m), [], data_root)
    assert ok
    assert len(lines) == 1


def test_verify_cache_cli_needs_no_credentials(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    for name in (*REQUIRED_ENV, *KEY_PAIR_ENV):
        monkeypatch.delenv(name, raising=False)
    script = _script()
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    monkeypatch.setattr(script.cloud_assets, "read_manifest", lambda: m)
    data_root = tmp_path / "data"
    fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    assert script.main(["--data-root", str(data_root), "verify", "--cache", "corpus-stuntisl"]) == 0
    out = capsys.readouterr().out
    assert "verified corpus-stuntisl" in out
    (data_root / "corpus" / "stuntisl" / "RES" / "GAME.RES").write_bytes(b"tampered")
    assert script.main(["--data-root", str(data_root), "verify", "--cache", "corpus-stuntisl"]) == 1
    out = capsys.readouterr().out
    assert "FAILED corpus-stuntisl" in out
    assert "GAME.RES" in out


def test_fetch_refuses_a_member_outside_its_folder(tmp_path: Path) -> None:
    m, data = _evil(tmp_path)
    data_root = tmp_path / "data"
    with pytest.raises(CloudAssetsError, match="corpus-stuntisl"):
        fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(data))
    assert not (data_root / "corpus" / "stuntisl").exists()
    assert not (data_root / "corpus" / "stuntisl.new").exists()
    assert not (data_root / "corpus" / "evil").exists()


def test_fetch_refuses_an_archive_not_yet_packed(tmp_path: Path) -> None:
    run = FakeCurl()
    with pytest.raises(CloudAssetsError, match="pack"):
        fetch(_unpinned(), ["corpus-stisldem"], tmp_path / "data", ENV, run=run)
    assert run.calls == []


def _with_on_demand(m: Manifest) -> Manifest:
    """*m* reduced to corpus-stuntisl plus an unpinned on-demand archive."""
    video = Archive("v", "captures-video/v", ("capture.avi",), (), on_demand=True)
    return dataclasses.replace(
        m, archives={"corpus-stuntisl": m.archives["corpus-stuntisl"], "v": video}
    )


def test_bare_fetch_and_verify_skip_an_on_demand_archive(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    m = _with_on_demand(m)
    lines = fetch(m, [], tmp_path / "data", ENV, run=FakeCurl(data))
    assert lines == [f"fetched corpus-stuntisl -> {tmp_path / 'data' / 'corpus' / 'stuntisl'}"]
    verified, ok = verify(m, [], ENV, run=FakeCurl(data))
    assert ok
    assert len(verified) == 1


def test_fetch_naming_an_unpinned_on_demand_archive_raises(tmp_path: Path) -> None:
    m, _ = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    run = FakeCurl()
    with pytest.raises(CloudAssetsError, match="no pin"):
        fetch(_with_on_demand(m), ["v"], tmp_path / "data", ENV, run=run)
    assert run.calls == []


def test_status_lists_an_unpinned_on_demand_archive_as_not_packed(tmp_path: Path) -> None:
    m, _ = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    lines = status(_with_on_demand(m), tmp_path / "data", tmp_path / "out")
    assert lines[1] == f"v: on demand, not packed; {tmp_path / 'data' / 'captures-video/v'} absent"


def test_bare_upload_skips_a_pinned_on_demand_archive(tmp_path: Path) -> None:
    m, out = _packed_on_disk(tmp_path)
    pinned = dataclasses.replace(m.archives["corpus-stuntisl"], name="v", on_demand=True)
    m = dataclasses.replace(
        m, archives={"corpus-stuntisl": m.archives["corpus-stuntisl"], "v": pinned}
    )
    calls: list[list[str]] = []

    def run(argv: Sequence[str], _cwd: Path) -> subprocess.CompletedProcess[str]:
        calls.append(list(argv))
        return subprocess.CompletedProcess(list(argv), 0, "", "")

    assert len(upload(m, [], out, run=run)) == 1
    assert len(calls) == 1
    assert len(upload(m, ["v"], out, run=run)) == 1


def test_fetch_needs_the_account_id(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    env = {"R2_ACCESS_KEY_ID": "KEYID", "R2_SECRET_ACCESS_KEY": "SECRET"}
    with pytest.raises(MissingCredentials, match="R2_ACCOUNT_ID"):
        fetch(m, ["corpus-stuntisl"], tmp_path / "data", env, run=FakeCurl(data))


@pytest.mark.parametrize("present", ["R2_ACCESS_KEY_ID", "R2_SECRET_ACCESS_KEY"])
def test_fetch_refuses_half_a_key_pair(tmp_path: Path, present: str) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    env = {"R2_ACCOUNT_ID": "ACCT", present: "X"}
    (absent,) = {"R2_ACCESS_KEY_ID", "R2_SECRET_ACCESS_KEY"} - {present}
    run = FakeCurl(data)
    with pytest.raises(MissingCredentials, match=absent):
        fetch(m, ["corpus-stuntisl"], tmp_path / "data", env, run=run)
    assert run.calls == []


def test_fetch_without_a_key_pair_uses_the_rest_api_for_the_proxy_token(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    run = FakeCurl(data)
    lines = fetch(m, ["corpus-stuntisl"], tmp_path / "data", {"R2_ACCOUNT_ID": "ACCT"}, run=run)
    [(_, stdin)] = run.calls
    key = m.archives["corpus-stuntisl"].key
    assert lines == [f"fetched corpus-stuntisl -> {tmp_path / 'data' / 'corpus/stuntisl'}"]
    assert (
        'url = "https://api.cloudflare.com/client/v4/accounts/ACCT/r2/buckets/'
        f'stunt-reel-internal-assets/objects/{key}"'
    ) in stdin
    assert "Authorization" not in stdin
    assert "aws-sigv4" not in stdin
    assert "user =" not in stdin
    assert "x-amz-content-sha256" not in stdin


def test_fetch_without_a_key_pair_points_a_403_at_the_network_secret(tmp_path: Path) -> None:
    m, _ = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    stderr = "curl: (22) The requested URL returned error: 403"
    with pytest.raises(CloudAssetsError, match=r"Bearer network secret for api\.cloudflare\.com"):
        fetch(
            m,
            ["corpus-stuntisl"],
            tmp_path / "data",
            {"R2_ACCOUNT_ID": "ACCT"},
            run=FakeCurl(returncode=22, stderr=stderr),
        )


def test_fetch_passes_the_key_pair_only_on_standard_input(tmp_path: Path) -> None:
    m, data = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    run = FakeCurl(data)
    fetch(m, ["corpus-stuntisl"], tmp_path / "data", ENV, run=run)
    [(argv, stdin)] = run.calls
    key = m.archives["corpus-stuntisl"].key
    assert argv == ["curl", "--silent", "--show-error", "--fail", "--config", "-"]
    assert "SECRET" not in " ".join(argv)
    assert 'user = "KEYID:SECRET"' in stdin
    assert 'aws-sigv4 = "aws:amz:auto:s3"' in stdin
    assert 'header = "x-amz-content-sha256: UNSIGNED-PAYLOAD"' in stdin
    assert (
        f'url = "https://ACCT.r2.cloudflarestorage.com/stunt-reel-internal-assets/{key}"' in stdin
    )


def test_fetch_reports_a_403_without_the_secret(tmp_path: Path) -> None:
    m, _ = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    key = m.archives["corpus-stuntisl"].key
    assert key is not None
    stderr = 'curl: (22) The requested URL returned error: 403\nuser = "KEYID:SECRET"'
    data_root = tmp_path / "data"
    with pytest.raises(CloudAssetsError) as err:
        fetch(m, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(returncode=22, stderr=stderr))
    message = str(err.value)
    assert key in message
    assert "403" in message
    assert "bucket" in message
    assert "SECRET" not in message
    assert "KEYID" not in message
    assert not list(data_root.rglob("*.part"))


def test_curl_config_escapes_quotes_and_backslashes() -> None:
    text = curl_config("https://x/y", Path("out.part"), ("id", r'se"c\ret'))
    assert r'user = "id:se\"c\\ret"' in text


class FakeRunner:
    """Records each argv and succeeds or fails as told."""

    def __init__(self, returncode: int = 0, stderr: str = "") -> None:
        self.returncode = returncode
        self.stderr = stderr
        self.calls: list[list[str]] = []

    def __call__(self, argv: Sequence[str], _cwd: Path) -> subprocess.CompletedProcess[str]:
        self.calls.append(list(argv))
        return subprocess.CompletedProcess(list(argv), self.returncode, "", self.stderr)


def _unpinned() -> Manifest:
    """The committed manifest with every pin cleared, as before the first pack."""
    m = read_manifest()
    archives = {
        name: dataclasses.replace(a, key=None, sha256=None, bytes=None, references={})
        for name, a in m.archives.items()
    }
    return dataclasses.replace(m, archives=archives)


def _packed_on_disk(tmp_path: Path) -> tuple[Manifest, Path]:
    data_root, out = _data_root(tmp_path), tmp_path / "out"
    m = _unpinned()
    a = pack(m, "corpus-stuntisl", data_root, out)
    return with_archive(m, a), out


def test_upload_runs_the_pinned_wrangler_put(tmp_path: Path) -> None:
    m, out = _packed_on_disk(tmp_path)
    key = m.archives["corpus-stuntisl"].key
    assert key is not None
    path = out / PurePosixPath(key).name
    run = FakeRunner()
    lines = upload(m, ["corpus-stuntisl"], out, run=run)
    assert run.calls == [
        [
            "npx",
            "--yes",
            f"wrangler@{WRANGLER_VERSION}",
            "r2",
            "object",
            "put",
            f"stunt-reel-internal-assets/{key}",
            "--file",
            str(path),
            "--remote",
        ]
    ]
    assert lines == [f"uploaded corpus-stuntisl -> stunt-reel-internal-assets/{key}"]


def test_upload_refuses_an_unpacked_archive(tmp_path: Path) -> None:
    run = FakeRunner()
    with pytest.raises(CloudAssetsError, match="pack"):
        upload(read_manifest(), ["corpus-stisldem"], tmp_path, run=run)
    assert run.calls == []


def test_upload_refuses_a_packed_file_that_differs_from_its_pin(tmp_path: Path) -> None:
    m, out = _packed_on_disk(tmp_path)
    key = m.archives["corpus-stuntisl"].key
    assert key is not None
    (out / PurePosixPath(key).name).write_bytes(b"repacked since")
    run = FakeRunner()
    with pytest.raises(CloudAssetsError, match="pack"):
        upload(m, ["corpus-stuntisl"], out, run=run)
    assert run.calls == []


def test_upload_reports_a_failed_put(tmp_path: Path) -> None:
    m, out = _packed_on_disk(tmp_path)
    with pytest.raises(CloudAssetsError, match="not logged in"):
        upload(m, ["corpus-stuntisl"], out, run=FakeRunner(1, "not logged in"))


def test_put_signs_a_put_of_the_packed_file_at_its_key(tmp_path: Path) -> None:
    m, out = _packed_on_disk(tmp_path)
    key = m.archives["corpus-stuntisl"].key
    assert key is not None
    run = FakeCurl()
    lines = put(m, ["corpus-stuntisl"], out, ENV, run=run)
    [(argv, config)] = run.calls
    assert argv == list(CURL_ARGV)
    assert (
        f'url = "https://ACCT.r2.cloudflarestorage.com/stunt-reel-internal-assets/{key}"' in config
    )
    # curl's config quoting doubles a backslash, so a Windows path is written escaped.
    escaped = str(out / PurePosixPath(key).name).replace("\\", "\\\\")
    assert f'upload-file = "{escaped}"' in config
    assert 'user = "KEYID:SECRET"' in config
    assert lines == [f"put corpus-stuntisl -> stunt-reel-internal-assets/{key}"]
    assert sorted(p.name for p in out.iterdir()) == [PurePosixPath(key).name]


def test_put_needs_the_key_pair(tmp_path: Path) -> None:
    m, out = _packed_on_disk(tmp_path)
    run = FakeCurl()
    with pytest.raises(MissingCredentials, match="R2_ACCESS_KEY_ID"):
        put(m, ["corpus-stuntisl"], out, {"R2_ACCOUNT_ID": "ACCT"}, run=run)
    assert run.calls == []


def test_put_refuses_a_packed_file_that_differs_from_its_pin(tmp_path: Path) -> None:
    m, out = _packed_on_disk(tmp_path)
    key = m.archives["corpus-stuntisl"].key
    assert key is not None
    (out / PurePosixPath(key).name).write_bytes(b"repacked since")
    run = FakeCurl()
    with pytest.raises(CloudAssetsError, match="pack"):
        put(m, ["corpus-stuntisl"], out, ENV, run=run)
    assert run.calls == []


def test_put_reports_a_failed_put_without_the_secret(tmp_path: Path) -> None:
    m, out = _packed_on_disk(tmp_path)
    run = FakeCurl(returncode=22, stderr="403 for SECRET")
    with pytest.raises(CloudAssetsError, match=r"403 for \*\*\*.*can write") as err:
        put(m, ["corpus-stuntisl"], out, ENV, run=run)
    assert "SECRET" not in str(err.value)


def test_status_reports_destination_and_packed_file(tmp_path: Path) -> None:
    m, out = _packed_on_disk(tmp_path)
    data_root = tmp_path / "data"
    lines = status(m, data_root, out)
    key = m.archives["corpus-stuntisl"].key
    assert lines[0] == (
        f"corpus-stuntisl: {key}; {data_root / 'corpus/stuntisl'} present without {PIN_FILE}; "
        "packed file matches the pin"
    )
    stisldem = lines[1]
    assert stisldem.startswith("corpus-stisldem: not packed;")
    assert "absent" in stisldem


def _script() -> Any:
    path = Path(__file__).resolve().parent.parent / "python" / "scripts" / "cloud_assets.py"
    spec = importlib.util.spec_from_file_location("cloud_assets_script", path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_main_exits_2_without_credentials(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    for name in (*REQUIRED_ENV, *KEY_PAIR_ENV):
        monkeypatch.delenv(name, raising=False)
    script = _script()
    m, _ = _packed(tmp_path, {"RES/GAME.RES": b"game"})
    monkeypatch.setattr(script.cloud_assets, "read_manifest", lambda: m)
    empty = tmp_path / "empty"
    empty.mkdir()
    assert script.main(["--data-root", str(empty), "fetch", "corpus-stuntisl"]) == 2
    assert "R2_ACCOUNT_ID" in capsys.readouterr().err


def test_main_exits_1_on_an_unknown_archive(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assert _script().main(["--data-root", str(tmp_path), "status", "no-such"]) == 1
    assert "no-such" in capsys.readouterr().err


def test_check_references_reports_a_packed_captures_without_references(tmp_path: Path) -> None:
    repo = _repo(tmp_path, "1" * 64)
    m = read_manifest()
    captures = dataclasses.replace(m.archives["captures"], key="v1/captures-0", references={})
    [message] = check_references(with_archive(m, captures), repo)
    assert "ctry" in message


def test_expand_names_matches_a_pattern_in_manifest_order() -> None:
    def archive(name: str) -> Archive:
        return Archive(name, name, ("**",), (), on_demand=True)

    names = ["captures", "captures-a", "captures-video-a", "captures-b"]
    manifest = Manifest("b", "v2", {n: archive(n) for n in names})
    expand = _script().expand_names
    assert expand(manifest, ["captures-?"]) == ["captures-a", "captures-b"]
    assert expand(manifest, ["captures", "captures*"]) == names
    with pytest.raises(cloud_assets.CloudAssetsError, match="no archive matches"):
        expand(manifest, ["none-*"])


def test_fetch_keeps_a_nested_archive_folder_when_it_replaces_the_outer(tmp_path: Path) -> None:
    old, old_data = _packed(tmp_path / "old", {"RES/GAME.RES": b"v1"})
    new, new_data = _packed(tmp_path / "new", {"RES/GAME.RES": b"v2"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    fetch(old, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(old_data))
    _write(into / "film", {PIN_FILE: b"v2/film-1\n", "frames/meta.json": b"{}"})
    _write(into / "loose", {"x": b"session"})
    fetch(new, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(new_data))
    assert (into / "RES" / "GAME.RES").read_bytes() == b"v2"
    assert (into / "film" / "frames" / "meta.json").read_bytes() == b"{}"
    assert not (into / "loose").exists()


def test_fetch_whose_delete_fails_puts_a_nested_archive_folder_back(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    old, old_data = _packed(tmp_path / "old", {"RES/GAME.RES": b"v1"})
    new, new_data = _packed(tmp_path / "new", {"RES/GAME.RES": b"v2"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    fetch(old, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(old_data))
    _write(into / "film", {PIN_FILE: b"v2/film-1\n", "frames/meta.json": b"{}"})

    def locked(_folder: Path) -> None:
        raise PermissionError("locked")

    monkeypatch.setattr(cloud_assets, "_delete_pin_last", locked)
    with pytest.raises(CloudAssetsError, match="cannot delete"):
        fetch(new, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(new_data))
    assert (into / "film" / "frames" / "meta.json").read_bytes() == b"{}"
    assert not into.with_name("stuntisl.new").exists()


def test_fetch_refuses_a_nested_folder_the_outer_archive_also_holds(tmp_path: Path) -> None:
    old, old_data = _packed(tmp_path / "old", {"RES/GAME.RES": b"v1"})
    new, new_data = _packed(tmp_path / "new", {"RES/GAME.RES": b"v2"})
    data_root = tmp_path / "data"
    into = data_root / "corpus" / "stuntisl"
    fetch(old, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(old_data))
    _write(into / "RES", {PIN_FILE: b"v2/res-1\n"})
    with pytest.raises(CloudAssetsError, match="is in both"):
        fetch(new, ["corpus-stuntisl"], data_root, ENV, run=FakeCurl(new_data))
    assert (into / "RES" / PIN_FILE).exists()
    assert (into / "RES" / "GAME.RES").read_bytes() == b"v1"


def test_main_refuses_put_without_names(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    assert _script().main(["--data-root", str(tmp_path), "put"]) == 1
    assert "put needs archive names" in capsys.readouterr().err


@pytest.mark.parametrize(
    "record",
    [
        None,
        'failed_films = ["a"]\nexpected_films = 2\ncatalogued_films = 1\n',
        "failed_films = []\nexpected_films = 2\ncatalogued_films = 3\n",
        "expected_films = 2\ncatalogued_films = 2\n",
    ],
)
def test_pack_refuses_a_shape_catalog_without_a_complete_record(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, record: str | None
) -> None:
    catalog = tmp_path / "catalog" / "shapes"
    catalog.mkdir(parents=True)
    if record is not None:
        (catalog / "provenance.toml").write_text(record, encoding="utf-8")
    monkeypatch.setattr(cloud_assets, "pack", lambda *_args: pytest.fail("packed"))
    with pytest.raises(cloud_assets.CloudAssetsError, match="catalog-shapes"):
        _script()._pack(read_manifest(), [CATALOG_ARCHIVE], tmp_path)


def test_pack_takes_a_shape_catalog_with_a_complete_record(tmp_path: Path) -> None:
    (tmp_path / "provenance.toml").write_text(
        "failed_films = []\nexpected_films = 2\ncatalogued_films = 2\n", encoding="utf-8"
    )
    _script()._check_catalog(tmp_path)
