"""The game archives Claude Code cloud sessions fetch from the private R2 bucket (ADR 0039).

``manifests/cloud-assets.toml`` names each archive: the folder of the data root it holds
(``into``), which files under it (include and exclude globs, matched case-insensitively), and,
once packed, its bucket key, sha256 and size. This module reads and writes that file and builds
the archives' tars so the same files give the same bytes on any machine.
"""

from __future__ import annotations

import compression.zstd
import contextlib
import dataclasses
import datetime as dt
import hashlib
import io
import json
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
from dataclasses import dataclass, field
from pathlib import Path, PurePosixPath
from typing import TYPE_CHECKING

from stunt_reel import parity_layout, references
from stunt_reel.dataroot import REPO_ROOT

if TYPE_CHECKING:
    from collections.abc import Callable, Collection, Mapping, Sequence

    from stunt_reel.link import Runner

__all__ = [
    "CURL_ARGV",
    "HASHES_FILE",
    "KEY_PAIR_ENV",
    "MANIFEST_PATH",
    "PIN_FILE",
    "REQUIRED_ENV",
    "REST_HOST",
    "WRANGLER_VERSION",
    "Archive",
    "CloudAssetsError",
    "CurlRunner",
    "Manifest",
    "MissingCredentials",
    "Provenance",
    "ProvenanceEntry",
    "archive_named",
    "check_hashes",
    "check_manifest_sources",
    "check_references",
    "curl_config",
    "default_names",
    "fetch",
    "manifest_text",
    "pack",
    "put",
    "read_hash_record",
    "read_manifest",
    "select_files",
    "status",
    "tar_bytes",
    "upload",
    "verify",
    "verify_cache",
    "with_archive",
    "write_hash_record",
]

#: zstd level of every archive (spec decision 5).
ZSTD_LEVEL = 19

#: The archive whose `references` table pins the reference captures it holds.
CAPTURES = "captures"

#: The cloud environment variable a download needs (docs/cloud-sessions.md).
REQUIRED_ENV = ("R2_ACCOUNT_ID",)

#: The R2 key pair: both set, curl signs S3 requests; neither, fetch reads R2's REST API at
#: :data:`REST_HOST` and the cloud environment's Bearer network secret authorizes it.
KEY_PAIR_ENV = ("R2_ACCESS_KEY_ID", "R2_SECRET_ACCESS_KEY")

#: Cloudflare's REST API host, which serves R2 objects to an Admin Read token.
REST_HOST = "api.cloudflare.com"

#: The file in each folder fetch unpacked that names the key it came from (ADR 0042).
PIN_FILE = parity_layout.PIN_FILE

#: The file in each folder fetch unpacked recording the sha256 of every extracted file (#2608).
HASHES_FILE = ".cloud-assets-hashes"

#: curl reads the whole request, the key pair included, from the config on standard input.
CURL_ARGV = ("curl", "--silent", "--show-error", "--fail", "--config", "-")

#: The wrangler release upload runs: the newest 4.x at least two weeks old on 2026-11-06.
WRANGLER_VERSION = "4.152.0"

#: Where fetch downloads, under the data root, before it checks and unpacks.
DOWNLOAD_DIRNAME = ".cloud-assets"

#: The committed file that pins every archive.
MANIFEST_PATH: Path = REPO_ROOT / "manifests" / "cloud-assets.toml"

_HEADER = (
    "# Game data for cloud sessions, in the private R2 bucket "
    "(work/2026-11/cloud-assets/spec.md, ADR 0039).\n"
    "# `mise run cloud-assets -- pack` rewrites the key, sha256, bytes and references lines,\n"
    "# preserving the [provenance] record, which records where the material was acquired from,\n"
    "# on what permission basis, and when (`acquired_on` is never a pack or upload date).\n"
    "# `on_demand = true` leaves an archive out of a command given no names (the session-start\n"
    "# fetch, verify, pack, upload): only naming it covers it (ADR 0039).\n"
)


class CloudAssetsError(RuntimeError):
    """An archive cannot be packed, uploaded or fetched; the message says which and why."""


@dataclass(frozen=True)
class Archive:
    """One archive: the data-root folder it holds, which files, and its pin once packed."""

    name: str
    into: str
    include: tuple[str, ...]
    exclude: tuple[str, ...]
    key: str | None = None
    sha256: str | None = None
    bytes: int | None = None
    #: For ``captures``: the capture digest of each ``references.toml`` row it holds.
    references: Mapping[str, str] = field(default_factory=dict)
    #: True: a command given no names leaves it out; only naming it fetches or verifies it.
    on_demand: bool = False


@dataclass(frozen=True)
class ProvenanceEntry:
    """One provenance record: where material came from, its permission basis, and when acquired.

    ``acquired_on`` is ``"unknown"`` when no acquisition date is documented, else ``YYYY-MM-DD``.
    """

    source: str
    permission_basis: str
    acquired_on: str


@dataclass(frozen=True)
class Provenance:
    """The manifest's ``[provenance]`` record (#2609), independent of the storage ``version``.

    The collection fields cover every archive; ``exceptions`` holds a complete per-archive
    record for an archive whose source, permission wording and acquisition date are safe to
    publish in this file.
    """

    schema_version: int
    source: str
    permission_basis: str
    acquired_on: str
    exceptions: Mapping[str, ProvenanceEntry] = field(default_factory=dict)


@dataclass(frozen=True)
class Manifest:
    """``manifests/cloud-assets.toml``: the bucket, the version prefix and the archives by name."""

    bucket: str
    version: str
    archives: Mapping[str, Archive]
    #: The ``[provenance]`` record, or ``None`` in a synthetic manifest that carries none.
    provenance: Provenance | None = None


def _strings(path: Path, name: str, entry: dict[str, object], key: str) -> tuple[str, ...]:
    """The list of strings at *key* in *entry*, empty when absent; raises CloudAssetsError otherwise."""
    value = entry.get(key, [])
    if not isinstance(value, list) or not all(isinstance(item, str) for item in value):
        raise CloudAssetsError(f"{path}: [{name}] {key} is not a list of strings")
    return tuple(value)


def _archive(path: Path, name: str, entry: dict[str, object]) -> Archive:
    """*entry*, the manifest table [*name*], as an Archive; raises CloudAssetsError on a bad field."""
    into = entry.get("into")
    if not isinstance(into, str):
        raise CloudAssetsError(f"{path}: [{name}] names no into folder")
    key, sha256, size = entry.get("key"), entry.get("sha256"), entry.get("bytes")
    references = entry.get("references", {})
    on_demand = entry.get("on_demand", False)
    if (
        not isinstance(on_demand, bool)
        or not isinstance(key, str | None)
        or not isinstance(sha256, str | None)
        or not isinstance(size, int | None)
        or not isinstance(references, dict)
        or not all(isinstance(v, str) for v in references.values())
    ):
        raise CloudAssetsError(
            f"{path}: [{name}] has a malformed key, sha256, bytes, references or on_demand"
        )
    return Archive(
        name,
        into,
        _strings(path, name, entry, "include"),
        _strings(path, name, entry, "exclude"),
        key,
        sha256,
        size,
        dict(references),
        on_demand,
    )


def _is_valid_acquired_on(value: object) -> bool:
    """Whether *value* is ``"unknown"`` or a valid ``YYYY-MM-DD`` calendar date."""
    if value == "unknown":
        return True
    if not isinstance(value, str) or len(value) != 10 or value[4:5] != "-" or value[7:8] != "-":
        return False
    try:
        parsed = dt.date.fromisoformat(value)
    except ValueError:
        return False
    return parsed.isoformat() == value


def _provenance_entry(path: Path, where: str, entry: object) -> ProvenanceEntry:
    """*entry* at ``[where]`` as a complete ProvenanceEntry; unknown or missing fields fail."""
    allowed = {"source", "permission_basis", "acquired_on"}
    if not isinstance(entry, dict):
        raise CloudAssetsError(f"{path}: [{where}] provenance is not a table")
    unknown = sorted(set(entry) - allowed)
    if unknown:
        raise CloudAssetsError(
            f"{path}: [{where}] provenance has unknown keys {', '.join(unknown)}"
        )
    source, basis, acquired_on = (
        entry.get(name) for name in ("source", "permission_basis", "acquired_on")
    )
    if not isinstance(source, str) or not source.strip():
        raise CloudAssetsError(f"{path}: [{where}] provenance source is missing or empty")
    if not isinstance(basis, str) or not basis.strip():
        raise CloudAssetsError(f"{path}: [{where}] provenance permission_basis is missing or empty")
    if not isinstance(acquired_on, str) or not _is_valid_acquired_on(acquired_on):
        raise CloudAssetsError(
            f'{path}: [{where}] provenance acquired_on must be "unknown" or a YYYY-MM-DD date'
        )
    return ProvenanceEntry(source, basis, acquired_on)


def _provenance(path: Path, entry: object, archives: Mapping[str, Archive]) -> Provenance:
    """*entry*, the manifest's ``[provenance]`` table, as a Provenance against *archives*."""
    allowed = {"schema_version", "source", "permission_basis", "acquired_on", "exceptions"}
    if not isinstance(entry, dict):
        raise CloudAssetsError(f"{path}: [provenance] is not a table")
    unknown = sorted(set(entry) - allowed)
    if unknown:
        raise CloudAssetsError(f"{path}: [provenance] has unknown keys {', '.join(unknown)}")
    schema_version = entry.get("schema_version")
    if (
        isinstance(schema_version, bool)
        or not isinstance(schema_version, int)
        or schema_version != 1
    ):
        raise CloudAssetsError(f"{path}: [provenance] schema_version must be the integer 1")
    collection = _provenance_entry(
        path,
        "provenance",
        {name: entry.get(name) for name in ("source", "permission_basis", "acquired_on")},
    )
    raw_exceptions = entry.get("exceptions", {})
    if not isinstance(raw_exceptions, dict):
        raise CloudAssetsError(f"{path}: [provenance.exceptions] is not a table")
    exceptions = {}
    for name, raw in raw_exceptions.items():
        if name not in archives:
            raise CloudAssetsError(
                f"{path}: [provenance.exceptions.{name}] names no archive in the manifest"
            )
        exceptions[name] = _provenance_entry(path, f"provenance.exceptions.{name}", raw)
    return Provenance(
        1, collection.source, collection.permission_basis, collection.acquired_on, exceptions
    )


def read_manifest(path: Path = MANIFEST_PATH) -> Manifest:
    """The manifest at *path*.

    Raises:
        CloudAssetsError: the file is missing, not TOML, or a field has the wrong type.
    """
    try:
        document = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as err:
        raise CloudAssetsError(f"cannot read {path}: {err}") from err
    bucket, version = document.get("bucket"), document.get("version")
    if not isinstance(bucket, str) or not isinstance(version, str):
        raise CloudAssetsError(f"{path} names no bucket or version")
    archives = {
        name: _archive(path, name, entry)
        for name, entry in document.items()
        if isinstance(entry, dict) and name != "provenance"
    }
    provenance = (
        None
        if "provenance" not in document
        else _provenance(path, document["provenance"], archives)
    )
    return Manifest(bucket, version, archives, provenance)


def _list(values: Sequence[str]) -> str:
    """*values* as a TOML inline array of strings."""
    return "[" + ", ".join(json.dumps(v) for v in values) + "]"


def manifest_text(manifest: Manifest) -> str:
    """The whole file for *manifest*; :func:`read_manifest` reads it back unchanged."""
    lines = [_HEADER.rstrip("\n"), f"bucket = {json.dumps(manifest.bucket)}"]
    lines.append(f"version = {json.dumps(manifest.version)}")
    if manifest.provenance is not None:
        provenance = manifest.provenance
        lines += [
            "",
            "[provenance]",
            f"schema_version = {provenance.schema_version}",
            f"source = {json.dumps(provenance.source)}",
            f"permission_basis = {json.dumps(provenance.permission_basis)}",
            f"acquired_on = {json.dumps(provenance.acquired_on)}",
        ]
        for name in sorted(provenance.exceptions):
            entry = provenance.exceptions[name]
            key = name if name.replace("-", "").replace("_", "").isalnum() else json.dumps(name)
            lines += [
                "",
                f"[provenance.exceptions.{key}]",
                f"source = {json.dumps(entry.source)}",
                f"permission_basis = {json.dumps(entry.permission_basis)}",
                f"acquired_on = {json.dumps(entry.acquired_on)}",
            ]
    for archive in manifest.archives.values():
        lines += [
            "",
            f"[{archive.name}]",
            f"into = {json.dumps(archive.into)}",
            f"include = {_list(archive.include)}",
            f"exclude = {_list(archive.exclude)}",
        ]
        if archive.on_demand:
            lines.append("on_demand = true")
        if archive.key is not None:
            lines.append(f"key = {json.dumps(archive.key)}")
        if archive.sha256 is not None:
            lines.append(f"sha256 = {json.dumps(archive.sha256)}")
        if archive.bytes is not None:
            lines.append(f"bytes = {archive.bytes}")
        if archive.references:
            pairs = ", ".join(
                f"{name} = {json.dumps(digest)}"
                for name, digest in sorted(archive.references.items())
            )
            lines.append(f"references = {{ {pairs} }}")
    return "\n".join(lines) + "\n"


def _matches(path: str, patterns: Sequence[str]) -> list[bool]:
    """Whether the POSIX *path* matches each of *patterns*, ignoring case."""
    posix = PurePosixPath(path)
    return [posix.full_match(pattern, case_sensitive=False) for pattern in patterns]


def select_files(
    base: Path, archive: Archive, *, folders: Collection[str] | None = None
) -> list[str]:
    """The files under *base* that *archive* holds: sorted POSIX paths relative to *base*.

    *folders*, when given, keeps only paths whose top folder it names (lowercase), before the
    includes are checked.

    Raises:
        CloudAssetsError: an include glob matches no kept file, which means the tree is not
            the one the manifest describes.
    """
    found = sorted(p.relative_to(base).as_posix() for p in base.rglob("*") if p.is_file())
    if folders is not None:
        found = [path for path in found if path.split("/", 1)[0].lower() in folders]
    used = [False] * len(archive.include)
    chosen = []
    for path in found:
        if path.lower() in {PIN_FILE, HASHES_FILE}:
            continue  # fetch's pin and hash record of a cloud tree (ADR 0042), not game data
        included = _matches(path, archive.include)
        used = [a or b for a, b in zip(used, included, strict=True)]
        if any(included) and not any(_matches(path, archive.exclude)):
            chosen.append(path)
    for pattern, hit in zip(archive.include, used, strict=True):
        if not hit:
            raise CloudAssetsError(f"{archive.name}: no file under {base} matches {pattern}")
    return chosen


def tar_bytes(base: Path, members: Sequence[str]) -> bytes:
    """An uncompressed tar of *members* (POSIX paths under *base*), in the order given.

    Each member's metadata is fixed (mtime 0, owner 0, mode 0644, no user names), so the bytes
    depend only on the names and contents.
    """
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w", format=tarfile.PAX_FORMAT) as tar:
        for name in members:
            data = (base / name).read_bytes()
            info = tarfile.TarInfo(name)
            info.size = len(data)
            info.mtime = 0
            info.mode = 0o644
            info.uid = info.gid = 0
            info.uname = info.gname = ""
            tar.addfile(info, io.BytesIO(data))
    return out.getvalue()


def with_archive(manifest: Manifest, archive: Archive) -> Manifest:
    """*manifest* with *archive* replacing the archive of its name, in the same position."""
    archives = {
        name: archive if name == archive.name else a for name, a in manifest.archives.items()
    }
    return dataclasses.replace(manifest, archives=archives)


def default_names(manifest: Manifest) -> list[str]:
    """The archives a command given no names covers: every one that is not on demand."""
    return [name for name, archive in manifest.archives.items() if not archive.on_demand]


def archive_named(manifest: Manifest, name: str) -> Archive:
    """*manifest*'s archive *name*; raises CloudAssetsError naming the known ones."""
    try:
        return manifest.archives[name]
    except KeyError:
        known = ", ".join(manifest.archives)
        raise CloudAssetsError(f"no archive named {name}; the manifest has {known}") from None


def _reference_digests(data_root: Path, repo: Path) -> dict[str, str]:
    """The capture digest of every ``references.toml`` row, each checked against its row."""
    found = {}
    for film in references.reference_films(repo):
        pointer = references.read_reference(repo, film)
        # The folder open_reference hashes before parity trusts a capture.
        frames = data_root / parity_layout.frames_path(pointer.slug)
        if not frames.is_dir():
            raise CloudAssetsError(f"{film}: its reference capture {frames} is absent")
        digest = references.capture_digest(frames)
        if digest != pointer.sha256:
            raise CloudAssetsError(
                f"{film}: the capture {frames} has hash {digest[:12]}, but "
                f"{parity_layout.REFERENCES_FILE.as_posix()} records {pointer.sha256[:12]}; "
                f"{references.restore_route(pointer.slug)}"
            )
        found[film] = digest
    return found


def _reference_folders(repo: Path) -> set[str]:
    """The lowercase capture folder of every ``references.toml`` film."""
    return {
        references.read_reference(repo, film).slug.lower()
        for film in references.reference_films(repo)
    }


def pack(
    manifest: Manifest, name: str, data_root: Path, out_dir: Path, *, repo: Path = REPO_ROOT
) -> Archive:
    """Packs archive *name* from *data_root* into *out_dir*; the archive with its new pin.

    The file is named after the key's last part. For ``captures``, every reference capture
    must hash to its ``references.toml`` row, the pin records those digests, and only the
    reference films' folders are packed.

    Raises:
        CloudAssetsError: no such archive, its folder is missing, an include matches nothing,
            or a reference capture differs from its row.
    """
    archive = archive_named(manifest, name)
    base = data_root / archive.into
    if not base.is_dir():
        raise CloudAssetsError(f"{name}: its folder {base} does not exist")
    pinned = _reference_digests(data_root, repo) if name == CAPTURES else {}
    folders = _reference_folders(repo) if name == CAPTURES else None
    members = select_files(base, archive, folders=folders)
    data = compression.zstd.compress(tar_bytes(base, members), level=ZSTD_LEVEL)
    digest = hashlib.sha256(data).hexdigest()
    key = f"{manifest.version}/{name}-{digest[:16]}.tar.zst"
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / PurePosixPath(key).name).write_bytes(data)
    return dataclasses.replace(archive, key=key, sha256=digest, bytes=len(data), references=pinned)


def check_references(manifest: Manifest, repo: Path = REPO_ROOT) -> list[str]:
    """One message per ``references.toml`` row the ``captures`` pin does not record as-is.

    Empty while ``captures`` has no key, which is before its first pack; once it has one, a
    missing ``references`` table reports every row.
    """
    captures = manifest.archives.get(CAPTURES)
    if captures is None or captures.key is None:
        return []
    recorded = captures.references
    messages = []
    for film in references.reference_films(repo):
        wanted = references.read_reference(repo, film).sha256
        held = recorded.get(film)
        if held != wanted:
            state = "lacks it" if held is None else f"records {held[:12]}"
            messages.append(
                f"{film}: {parity_layout.REFERENCES_FILE.as_posix()} pins {wanted[:12]} but the "
                f"captures archive {state}; run `mise run cloud-assets -- pack captures`"
            )
    return messages


def _folder_key(folder: str) -> str:
    """*folder* as one comparable spelling: forward slashes, no ``./`` or trailing ``/``, lower case."""
    return PurePosixPath(folder.replace("\\", "/")).as_posix().lower()


#: Game trees the SessionStart hook's ``mise run game-builds`` makes in a cloud session, by the
#: archives it builds each from: the tree's files come from the first one.
BUILT_TREES: dict[str, tuple[str, ...]] = {
    "builds/unpatched": ("corpus-stuntisl",),
    "builds/patch3": ("corpus-stuntisl", "corpus-patches"),
}


def check_manifest_sources(manifest: Manifest, repo: Path = REPO_ROOT) -> list[str]:
    """One message per file a reference film's ``.ALL`` manifest reads that no archive holds.

    A cloud session rebuilds a film's archive from its committed manifest (ADR 0032), so each
    ``[[source]]`` file must be one the archive whose ``into`` is the manifest's ``game_root``
    selects; for a :data:`BUILT_TREES` root, the first archive it is built from, with every
    archive it needs in *manifest*.
    """
    by_folder = {_folder_key(a.into): a for a in manifest.archives.values() if not a.on_demand}
    messages = []
    for film in references.reference_films(repo):
        relative = parity_layout.manifest_path(references.read_reference(repo, film).slug)
        path = repo / relative
        if not path.is_file():
            continue
        record = tomllib.loads(path.read_text(encoding="utf-8"))
        game = str(record["game_root"])
        built = BUILT_TREES.get(_folder_key(game))
        if built is None:
            archive = by_folder.get(_folder_key(game))
            if archive is None:
                messages.append(f"{film}: no archive holds {game}, the game tree {relative} reads")
                continue
        else:
            missing = [name for name in built if name not in manifest.archives]
            if missing:
                messages.append(
                    f"{film}: {game}, the game tree {relative.as_posix()} reads, is built from"
                    f" {', '.join(missing)}, which the manifest lacks"
                )
                continue
            archive = manifest.archives[built[0]]
        for source in record.get("source", []):
            name = source["file"]
            if not any(_matches(name, archive.include)) or any(_matches(name, archive.exclude)):
                messages.append(
                    f"{film}: {relative.as_posix()} reads {name}, which {archive.name} leaves out"
                )
    return messages


class MissingCredentials(CloudAssetsError):  # noqa: N818 - names what is unset, as the CLI says
    """:data:`REQUIRED_ENV` or half of :data:`KEY_PAIR_ENV` is unset; the command line exits 2."""


#: Runs curl's argv with the given standard input to completion, capturing text output.
type CurlRunner = Callable[[Sequence[str], str], subprocess.CompletedProcess[str]]


def _curl(argv: Sequence[str], stdin: str) -> subprocess.CompletedProcess[str]:
    """Runs curl's *argv* with *stdin*; raises CloudAssetsError when curl cannot start."""
    try:
        return subprocess.run(  # noqa: S603 - argv is CURL_ARGV; the request is on stdin
            list(argv), input=stdin, capture_output=True, text=True, check=False
        )
    except OSError as err:
        raise CloudAssetsError(f"cannot run {argv[0]}: {err}") from err


def _quoted(value: str) -> str:
    """*value* as a double-quoted curl config string."""
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"') + '"'


def curl_config(
    url: str, output: Path, key_pair: tuple[str, str] | None, *, upload: Path | None = None
) -> str:
    """The curl config that downloads *url* to *output*, signed with *key_pair* when given.

    With *upload*, it PUTs that file to *url* instead, and *output* receives R2's reply.
    """
    options = [("url", url)]
    if key_pair is not None:
        key_id, secret = key_pair
        options += [
            ("aws-sigv4", "aws:amz:auto:s3"),
            ("user", f"{key_id}:{secret}"),
            # R2 rejects a signed request without it; curl signs the header it is given.
            ("header", "x-amz-content-sha256: UNSIGNED-PAYLOAD"),
        ]
    if upload is not None:
        options.append(("upload-file", str(upload)))
    options.append(("output", str(output)))
    return "".join(f"{name} = {_quoted(value)}\n" for name, value in options)


def _redacted(text: str, secrets: Sequence[str]) -> str:
    """*text* with each non-empty string of *secrets* replaced by ``***``."""
    for secret in secrets:
        if secret:
            text = text.replace(secret, "***")
    return text


def _credentials(env: Mapping[str, str]) -> tuple[str, tuple[str, str] | None]:
    """The account id, and the key pair or ``None`` when a network secret signs instead."""
    pair = [name for name in KEY_PAIR_ENV if env.get(name)]
    missing = [name for name in REQUIRED_ENV if not env.get(name)]
    if len(pair) == 1:
        missing += [name for name in KEY_PAIR_ENV if name not in pair]
    if missing:
        raise MissingCredentials(
            f"{', '.join(missing)} not set; set them in the cloud environment "
            "(docs/cloud-sessions.md)"
        )
    key_id, secret = (env.get(name, "") for name in KEY_PAIR_ENV)
    return env[REQUIRED_ENV[0]], ((key_id, secret) if pair else None)


def _download(
    manifest: Manifest,
    archive: Archive,
    key: str,
    data_root: Path,
    env: Mapping[str, str],
    run: CurlRunner,
) -> bytes:
    """The bytes at *key*, checked against *archive*'s size and sha256."""
    account, key_pair = _credentials(env)
    part = data_root / DOWNLOAD_DIRNAME / f"{PurePosixPath(key).name}.part"
    part.parent.mkdir(parents=True, exist_ok=True)
    if key_pair is None:
        # The proxy signs no SigV4 for a host outside amazonaws.com, so this mode reads R2's
        # REST API, whose Bearer token the proxy attaches
        # (docs/howto/set-up-the-cloud-environment.md).
        url = f"https://{REST_HOST}/client/v4/accounts/{account}/r2/buckets/{manifest.bucket}/"
        url += f"objects/{key}"
    else:
        url = f"https://{account}.r2.cloudflarestorage.com/{manifest.bucket}/{key}"
    try:
        result = run(CURL_ARGV, curl_config(url, part, key_pair))
        if result.returncode != 0:
            detail = _redacted(result.stderr.strip(), key_pair or ()) or "no message"
            hint = ""
            if "403" in detail and key_pair is None:
                hint = f"; check the cloud environment's Bearer network secret for {REST_HOST}"
            elif "403" in detail:
                hint = f"; check that the token can read the bucket {manifest.bucket}"
            raise CloudAssetsError(
                f"{archive.name}: curl could not download {key} "
                f"(exit {result.returncode}): {detail}{hint}"
            )
        data = part.read_bytes()
    finally:
        part.unlink(missing_ok=True)
        with contextlib.suppress(OSError):
            part.parent.rmdir()
    digest = hashlib.sha256(data).hexdigest()
    if len(data) != archive.bytes or digest != archive.sha256:
        raise CloudAssetsError(
            f"{archive.name}: {key} has {len(data)} bytes and sha256 {digest[:12]}, but the "
            f"pin is {archive.bytes} bytes and sha256 {(archive.sha256 or '')[:12]}"
        )
    return data


def _file_hashes(folder: Path, skip: Collection[str]) -> dict[str, str]:
    """The sha256 of every file under *folder*, keyed by POSIX path, skipping *skip* names (lowercase)."""
    skipped = {name.lower() for name in skip}
    hashes = {}
    for path in sorted(folder.rglob("*")):
        if not path.is_file():
            continue
        rel = path.relative_to(folder).as_posix()
        if rel.lower() in skipped:
            continue
        hashes[rel] = hashlib.sha256(path.read_bytes()).hexdigest()
    return hashes


def write_hash_record(folder: Path, record_name: str, *, skip: Collection[str] = ()) -> None:
    """Writes the sha256 of every file under *folder* to *folder*/*record_name*, one sorted line each."""
    hashes = _file_hashes(folder, skip)
    text = "".join(f"{digest} {rel}\n" for rel, digest in sorted(hashes.items()))
    (folder / record_name).write_text(text, encoding="utf-8", newline="\n")


def read_hash_record(folder: Path, record_name: str) -> dict[str, str] | None:
    """The per-file sha256 record *folder*/*record_name* holds, or ``None`` when absent or empty.

    Raises:
        CloudAssetsError: the record cannot be read or holds a malformed line.
    """
    record = folder / record_name
    try:
        text = record.read_text(encoding="utf-8")
    except FileNotFoundError, NotADirectoryError:
        return None
    except OSError as err:
        raise CloudAssetsError(f"cannot read {record}: {err}") from err
    if not text.strip():
        return None
    hashes: dict[str, str] = {}
    for line in text.splitlines():
        digest, space, rel = line.partition(" ")
        path = PurePosixPath(rel)
        if (
            not space
            or not rel
            or len(digest) != 64
            or any(ch not in "0123456789abcdef" for ch in digest)
            or path.is_absolute()
            or ".." in path.parts
            or "\\" in rel
            or rel in hashes
        ):
            raise CloudAssetsError(f"{record}: malformed hash record line {line!r}")
        hashes[rel] = digest
    return hashes


def check_hashes(folder: Path, record_name: str) -> str | None:
    """Why *folder* disagrees with its per-file hash record, or ``None`` when every recorded file matches.

    A missing, empty or malformed record, an absent recorded file and one whose sha256 differs
    each return a message naming the record or file.
    """
    record = folder / record_name
    try:
        hashes = read_hash_record(folder, record_name)
    except CloudAssetsError as err:
        return str(err)
    if hashes is None:
        return f"{record} is absent: no per-file hash record"
    for rel, digest in sorted(hashes.items()):
        path = folder / rel
        if not path.is_file():
            return f"{path} is missing"
        actual = hashlib.sha256(path.read_bytes()).hexdigest()
        if actual != digest:
            return f"{path} differs from its recorded sha256"
    return None


def _held_pin(into: Path) -> str | None:
    """The key *into*'s :data:`PIN_FILE` records, or ``None`` when fetch did not write *into*."""
    try:
        held = (into / PIN_FILE).read_text(encoding="utf-8").strip()
    except FileNotFoundError, NotADirectoryError:
        return None
    except OSError as err:
        raise CloudAssetsError(f"cannot read {into / PIN_FILE}: {err}") from err
    return held or None


def _cache_problem(into: Path, archive: Archive) -> str | None:
    """Why *into* does not match *archive*'s pin and hash record, or ``None`` when it does."""
    held = _held_pin(into)
    if held is None:
        return f"{into / PIN_FILE} is absent"
    if held != archive.key:
        return f"{into} holds {held}, not the pin {archive.key}"
    return check_hashes(into, HASHES_FILE)


def _delete_pin_last(folder: Path) -> None:
    """Deletes *folder*, its pin and hash record last, so a delete that stops keeps the pin."""
    if folder.is_symlink() or folder.is_junction():
        raise OSError(f"{folder} is a link")
    for child in folder.iterdir():
        if child.name.lower() in {PIN_FILE, HASHES_FILE}:
            continue
        if child.is_dir() and not (child.is_symlink() or child.is_junction()):
            shutil.rmtree(child)
        else:
            child.unlink()
    shutil.rmtree(folder)


def _move_nested_pinned(into: Path, new: Path, moved: list[Path]) -> None:
    """Moves each folder below *into* that holds its own :data:`PIN_FILE` to the same place in *new*.

    Such a folder is another archive's (an ``on_demand`` one nested in *into*'s folder), so a
    fetch replacing *into* keeps it rather than deleting what that archive's fetch wrote. Each
    folder moved is appended to *moved* as it goes, for :func:`_restore_nested` to undo.

    Raises:
        CloudAssetsError: *new* already holds a nested folder's path.
    """
    for pin in sorted(into.rglob(PIN_FILE), key=lambda p: len(p.parts)):
        inner = pin.parent
        if inner == into or any(inner.is_relative_to(m) for m in moved):
            continue
        target = new / inner.relative_to(into)
        if target.exists():
            raise CloudAssetsError(f"{target} is in both {into}'s archive and {inner}'s")
        target.parent.mkdir(parents=True, exist_ok=True)
        inner.rename(target)
        moved.append(inner)


def _restore_nested(into: Path, new: Path, moved: list[Path]) -> None:
    """Moves each folder of *moved* back from *new* to its place under *into*, as far as it can."""
    for inner in moved:
        with contextlib.suppress(OSError):
            inner.parent.mkdir(parents=True, exist_ok=True)
            (new / inner.relative_to(into)).rename(inner)


def _extract(archive: Archive, data: bytes, into: Path, *, replace_unmarked: bool) -> None:
    """Unpacks *data* with its :data:`PIN_FILE` and :data:`HASHES_FILE` into ``<into>.new/``, then moves it to *into*.

    A folder in an existing *into* that holds its own pin file moves into ``<into>.new/`` first,
    and back again if a later step fails. *into* is then deleted just before the rename, its pin
    file last (ADR 0042): a delete that stops partway leaves the old pin for the next fetch to replace, and a failed
    rename leaves *into* absent for the next fetch to fill. A leftover ``<into>.new/`` is
    deleted only when it holds a pin file, or with *replace_unmarked*.
    """
    new = into.with_name(f"{into.name}.new")
    if new.exists():
        if _held_pin(new) is None and not replace_unmarked:
            raise CloudAssetsError(
                f"{archive.name}: {new} exists without {PIN_FILE}, so fetch did not make it; "
                "move it away and fetch again"
            )
        shutil.rmtree(new)  # left by an interrupted earlier fetch
    new.mkdir(parents=True)
    step = f"unpack {archive.key}"
    moved: list[Path] = []
    try:
        # Written first, so a .new this fetch leaves behind is known as its own.
        (new / PIN_FILE).write_text(f"{archive.key}\n", encoding="utf-8", newline="\n")
        with tarfile.open(fileobj=io.BytesIO(compression.zstd.decompress(data))) as tar:
            tar.extractall(new, filter="data")
        write_hash_record(new, HASHES_FILE, skip=(PIN_FILE, HASHES_FILE))
        if into.exists():
            step = f"keep the archive folders nested in {into}"
            _move_nested_pinned(into, new, moved)
            step = f"delete {into} to replace it"
            _delete_pin_last(into)
        step = f"rename {new} to {into}"
        new.rename(into)
    except (tarfile.TarError, compression.zstd.ZstdError, OSError, CloudAssetsError) as err:
        _restore_nested(into, new, moved)
        shutil.rmtree(new, ignore_errors=True)
        raise CloudAssetsError(f"{archive.name}: cannot {step}: {err}") from err


def fetch(
    manifest: Manifest,
    names: Sequence[str],
    data_root: Path,
    env: Mapping[str, str],
    *,
    run: CurlRunner = _curl,
    replace_unmarked: bool = False,
) -> list[str]:
    """Puts each archive of *names* (every archive not on demand when empty) in its folder.

    A folder whose :data:`PIN_FILE` names the pinned key is skipped only when every file of its
    :data:`HASHES_FILE` record exists and matches its recorded sha256; a missing file, mismatch
    or pin without a record (a legacy pin) is replaced from a fresh download and recorded again.
    One naming another key is replaced too (ADR 0042). A folder without a pin file is never
    touched, since fetch did not write it, unless *replace_unmarked*, for a data root that fetch
    alone filled (a cloud session's). Returns one line per archive: ``fetched``, ``replaced`` or
    ``skipped``.

    Raises:
        MissingCredentials: a download is needed and :data:`REQUIRED_ENV` or half of
            :data:`KEY_PAIR_ENV` is unset.
        CloudAssetsError: no such archive, one not packed yet, curl failed, the bytes differ
            from the pin, or a member would land outside its folder.
    """
    lines = []
    for name in names or default_names(manifest):
        archive = archive_named(manifest, name)
        into = data_root / archive.into
        held = _held_pin(into)
        existed = into.exists()
        problem: str | None = None
        if existed and held == archive.key:
            problem = check_hashes(into, HASHES_FILE)
            if problem is None:
                lines.append(
                    f"skipped {name}: {into} holds its pin and every recorded file matches"
                )
                continue
        if existed and held is None and not replace_unmarked:
            lines.append(f"skipped {name}: {into} exists without {PIN_FILE}, so fetch leaves it")
            continue
        if archive.key is None or archive.sha256 is None or archive.bytes is None:
            raise CloudAssetsError(
                f"{name} has no pin in {MANIFEST_PATH.name}; run `mise run cloud-assets -- pack` "
                "on the primary machine and commit it"
            )
        data = _download(manifest, archive, archive.key, data_root, env, run)
        _extract(archive, data, into, replace_unmarked=replace_unmarked)
        if existed:
            if problem is not None:
                lines.append(f"replaced {name}: {into} held its pin but {problem}")
            else:
                lines.append(f"replaced {name}: {into} held {held or f'no {PIN_FILE}'}")
        else:
            lines.append(f"fetched {name} -> {into}")
    return lines


def verify(
    manifest: Manifest,
    names: Sequence[str],
    env: Mapping[str, str],
    *,
    run: CurlRunner = _curl,
) -> tuple[list[str], bool]:
    """Downloads and unpacks each archive of *names* (all not on demand when empty) into a temp directory.

    Signs and checks the download as :func:`fetch` does, then unpacks it, never reading or
    writing the data root. The directory is deleted afterwards, pass or fail. Returns one
    line per archive (``verified`` or the failing step and its error) and whether all passed.

    Raises:
        MissingCredentials: :data:`REQUIRED_ENV` or half of :data:`KEY_PAIR_ENV` is unset.
        CloudAssetsError: no such archive.
    """
    lines = []
    ok = True
    for name in names or default_names(manifest):
        archive = archive_named(manifest, name)
        if archive.key is None or archive.sha256 is None or archive.bytes is None:
            lines.append(f"FAILED {name}: no pin in {MANIFEST_PATH.name}")
            ok = False
            continue
        step = "download"
        with tempfile.TemporaryDirectory(prefix="cloud-assets-verify-") as tmp:
            scratch = Path(tmp)
            try:
                data = _download(manifest, archive, archive.key, scratch, env, run)
                step = "unpack"
                unpacked = scratch / "unpacked"
                unpacked.mkdir()
                with tarfile.open(fileobj=io.BytesIO(compression.zstd.decompress(data))) as tar:
                    tar.extractall(unpacked, filter="data")
            except MissingCredentials:
                raise
            except (CloudAssetsError, tarfile.TarError, compression.zstd.ZstdError, OSError) as err:
                lines.append(f"FAILED {name}: {step}: {err}")
                ok = False
                continue
        lines.append(f"verified {name}: {archive.key}")
    return lines, ok


def verify_cache(
    manifest: Manifest, names: Sequence[str], data_root: Path
) -> tuple[list[str], bool]:
    """Checks each archive of *names* (all not on demand when empty) in the data root, without downloading.

    Re-hashes every recorded file of each folder against its :data:`PIN_FILE` and
    :data:`HASHES_FILE`, reading the data root and modifying nothing, with no credentials or
    network. Returns one line per archive (``verified``, or ``FAILED`` naming the absent folder,
    invalid pin or record, or missing or mismatched file) and whether all passed.

    Raises:
        CloudAssetsError: no such archive.
    """
    lines = []
    ok = True
    for name in names or default_names(manifest):
        archive = archive_named(manifest, name)
        if archive.key is None or archive.sha256 is None or archive.bytes is None:
            lines.append(f"FAILED {name}: no pin in {MANIFEST_PATH.name}")
            ok = False
            continue
        into = data_root / archive.into
        if not into.exists():
            lines.append(f"FAILED {name}: {into} is absent")
            ok = False
            continue
        problem = _cache_problem(into, archive)
        if problem is not None:
            lines.append(f"FAILED {name}: {problem}")
            ok = False
            continue
        lines.append(f"verified {name}: {archive.key}")
    return lines, ok


def _run(argv: Sequence[str], cwd: Path) -> subprocess.CompletedProcess[str]:
    """Runs *argv* in *cwd*, its program found on PATH; raises CloudAssetsError when absent."""
    # `npx` is `npx.cmd` on Windows, which subprocess finds only by its full path.
    program = shutil.which(argv[0])
    if program is None:
        raise CloudAssetsError(f"cannot find {argv[0]} on PATH; install Node.js")
    return subprocess.run(  # noqa: S603 - argv is the pinned wrangler put built here
        [program, *argv[1:]], cwd=cwd, capture_output=True, text=True, check=False
    )


def _packed_file(archive: Archive, out_dir: Path) -> tuple[str, Path]:
    """*archive*'s key and its packed file, which must hash to the pin."""
    stale = f"run `mise run cloud-assets -- pack {archive.name}` and commit the pin"
    if archive.key is None or archive.sha256 is None:
        raise CloudAssetsError(f"{archive.name} has no pin; {stale}")
    path = out_dir / PurePosixPath(archive.key).name
    if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest() != archive.sha256:
        raise CloudAssetsError(
            f"{path} is absent or differs from the pin of {archive.name}; {stale}"
        )
    return archive.key, path


def upload(
    manifest: Manifest, names: Sequence[str], out_dir: Path, *, run: Runner = _run
) -> list[str]:
    """Puts each packed archive of *names* at its key with the pinned wrangler.

    With no names, every archive that is not on demand.

    Runs with the owner's ``wrangler login``; a key names its content, so a second upload
    writes the same bytes.

    Raises:
        CloudAssetsError: no such archive, one unpacked or whose file differs from its pin,
            or wrangler failed.
    """
    lines = []
    for name in names or default_names(manifest):
        key, path = _packed_file(archive_named(manifest, name), out_dir)
        target = f"{manifest.bucket}/{key}"
        argv = ["npx", "--yes", f"wrangler@{WRANGLER_VERSION}", "r2", "object", "put", target]
        result = run([*argv, "--file", str(path), "--remote"], REPO_ROOT)
        if result.returncode != 0:
            detail = (result.stderr or result.stdout).strip() or "no message"
            raise CloudAssetsError(f"{name}: wrangler could not put {target}: {detail}")
        lines.append(f"uploaded {name} -> {target}")
    return lines


def put(
    manifest: Manifest,
    names: Sequence[str],
    out_dir: Path,
    env: Mapping[str, str],
    *,
    run: CurlRunner = _curl,
) -> list[str]:
    """PUTs each packed archive of *names* at its pinned key, signed with the R2 key pair.

    A cloud session's upload (ADR 0071), where :func:`upload` needs the owner's
    ``wrangler login``. The bucket's lock refuses a put over a locked object.

    Raises:
        MissingCredentials: ``R2_ACCOUNT_ID`` or a half of the key pair is unset.
        CloudAssetsError: no names, no such archive, one unpacked or whose file differs from
            its pin, or curl failed.
    """
    if not names:
        raise CloudAssetsError("put needs archive names")
    missing = [n for n in (*REQUIRED_ENV, *KEY_PAIR_ENV) if not env.get(n)]
    if missing:
        raise MissingCredentials(
            f"{', '.join(missing)} not set; set them in the cloud environment "
            "(docs/howto/set-up-the-cloud-environment.md)"
        )
    account = env[REQUIRED_ENV[0]]
    key_pair = (env[KEY_PAIR_ENV[0]], env[KEY_PAIR_ENV[1]])
    lines = []
    for name in names:
        key, path = _packed_file(archive_named(manifest, name), out_dir)
        url = f"https://{account}.r2.cloudflarestorage.com/{manifest.bucket}/{key}"
        reply = out_dir / f"{path.name}.reply"
        try:
            result = run(CURL_ARGV, curl_config(url, reply, key_pair, upload=path))
        finally:
            reply.unlink(missing_ok=True)
        if result.returncode != 0:
            detail = _redacted(result.stderr.strip(), key_pair) or "no message"
            hint = ""
            if "403" in detail:
                hint = f"; check that the token can write the bucket {manifest.bucket}"
            raise CloudAssetsError(
                f"{name}: curl could not put {manifest.bucket}/{key} "
                f"(exit {result.returncode}): {detail}{hint}"
            )
        lines.append(f"put {name} -> {manifest.bucket}/{key}")
    return lines


def status(manifest: Manifest, data_root: Path, out_dir: Path) -> list[str]:
    """One line per archive: its pinned key, what its folder holds, and its packed file.

    An on-demand archive not packed yet reads ``on demand, not packed``; no archive fails here.
    """
    lines = []
    for archive in manifest.archives.values():
        into = data_root / archive.into
        held = _held_pin(into)
        if not into.exists():
            folder = f"{into} absent"
        elif held is None:
            folder = f"{into} present without {PIN_FILE}"
        elif held == archive.key:
            folder = f"{into} holds the pin"
        else:
            folder = f"{into} holds {held}, not the pin"
        if archive.key is None:
            state = "on demand, not packed" if archive.on_demand else "not packed"
            lines.append(f"{archive.name}: {state}; {folder}")
            continue
        path = out_dir / PurePosixPath(archive.key).name
        if not path.is_file():
            packed = "no packed file"
        elif hashlib.sha256(path.read_bytes()).hexdigest() == archive.sha256:
            packed = "packed file matches the pin"
        else:
            packed = "packed file differs from the pin"
        lines.append(f"{archive.name}: {archive.key}; {folder}; {packed}")
    return lines
