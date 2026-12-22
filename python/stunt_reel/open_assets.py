"""The web player's open-assets zip: the files the open-model fit reads, checked and credited.

The worker fetches a content-named base zip and fits the open models from it (ADR 0068); a lazy
pack's own zip (the posed ``people``, #2491) is fetched and fitted with it only for a film that
needs one of its ids.
:func:`build` takes the file list ``stunt-open-assets`` prints, refuses a pack file whose pack
records no ``licence`` in ``PACK.toml`` or whose bytes are not pinned in the pack's
``HASHES.tsv``, adds each used pack's ``PACK.toml`` and the licence files above its used files,
and writes a ``CREDITS.md`` from the same data (web player plan, Assets).
"""

from __future__ import annotations

import hashlib
import io
import subprocess
import tomllib
import zipfile
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path, PurePosixPath
from typing import TYPE_CHECKING, Any

from stunt_reel.open_packs import pack_files, pack_names, read_pack

if TYPE_CHECKING:
    from collections.abc import Iterable, Mapping, Sequence

#: Where the packs sit below the checkout.
PACKS = PurePosixPath("assets/packs")

#: Fixed member timestamp, so equal files give equal bytes.
_ZIP_TIME = (1980, 1, 1, 0, 0, 0)

#: The ``PACK.toml`` tables whose keys name a pack's first-level folders.
_CREDIT_TABLES = ("kits", "packs", "items")


class OpenAssetsError(Exception):
    """A pack file has no recorded licence or no pinned hash, or a listed file is missing."""


@dataclass
class CreditEntry:
    """A kit, pack or item of a pack that the zip draws from."""

    name: str
    url: str = ""
    author: str = ""
    licence: str = ""
    version: str = ""


@dataclass
class PackCredit:
    """One pack's credit: its ``PACK.toml`` fields and the entries the zip uses."""

    pack: str
    licence: str
    source: str
    upstream: str
    files: int = 0
    entries: list[CreditEntry] = field(default_factory=list)
    notes: list[str] = field(default_factory=list)


@dataclass
class OpenAssetsZip:
    """The built zip and what it credits."""

    data: bytes
    credits: list[PackCredit]
    members: list[str]
    #: The file name's prefix: ``open-assets`` for the base zip, ``open-<pack>`` for a lazy one.
    prefix: str = "open-assets"

    @property
    def sha256(self) -> str:
        """The zip's sha256, hex."""
        return hashlib.sha256(self.data).hexdigest()

    @property
    def name(self) -> str:
        """The zip's content-named file name."""
        return f"{self.prefix}-{self.sha256[:16]}.zip"


def _pack_of(path: str) -> tuple[str, PurePosixPath] | None:
    """``(pack, path inside the pack)`` for a file under :data:`PACKS`, else ``None``."""
    parts = PurePosixPath(path).parts
    if parts[: len(PACKS.parts)] != PACKS.parts or len(parts) < len(PACKS.parts) + 2:
        return None
    return parts[len(PACKS.parts)], PurePosixPath(*parts[len(PACKS.parts) + 1 :])


def _is_licence(name: str) -> bool:
    lower = name.lower()
    return lower.startswith(("licence", "license", "ofl."))


def _hashes(pack_dir: Path) -> dict[str, str]:
    """The pack's ``HASHES.tsv``: path inside the pack to its sha256."""
    try:
        text = (pack_dir / "HASHES.tsv").read_text(encoding="utf-8")
    except OSError as err:
        raise OpenAssetsError(f"{pack_dir.name}: no HASHES.tsv ({err})") from err
    pins = {}
    for line in text.splitlines():
        cols = line.split("\t")
        if len(cols) >= 2 and not line.startswith("#"):
            pins[cols[0]] = cols[1]
    return pins


def _pack_toml(pack_dir: Path) -> dict[str, Any]:
    try:
        return tomllib.loads((pack_dir / "PACK.toml").read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as err:
        raise OpenAssetsError(f"{pack_dir.name}: unreadable PACK.toml ({err})") from err


def _licence_files(pack_dir: Path, inner: PurePosixPath) -> list[PurePosixPath]:
    """The licence files in the folders from *inner*'s up to the pack's own, inside the pack."""
    found = []
    for folder in [*inner.parents]:
        here = pack_dir / folder
        if here.is_dir():
            found += [
                folder / p.name
                for p in sorted(here.iterdir())
                if p.is_file() and _is_licence(p.name)
            ]
    return found


def _credit_entry(name: str, row: dict[str, Any]) -> CreditEntry:
    return CreditEntry(
        name=name,
        url=str(row.get("url", row.get("source", ""))),
        author=str(row.get("author", "")),
        licence=str(row.get("licence", "")),
        version=str(row.get("version", "")),
    )


def _credit(pack: str, meta: dict[str, Any], used: Sequence[PurePosixPath]) -> PackCredit:
    """*pack*'s credit for the files *used* inside it."""
    credit = PackCredit(
        pack=pack,
        licence=str(meta.get("licence", "")),
        source=str(meta.get("source", "")),
        upstream=str(meta.get("upstream", "")),
        files=len(used),
    )
    tops = {p.parts[0] for p in used if len(p.parts) > 1}
    for table in _CREDIT_TABLES:
        for name, row in sorted(meta.get(table, {}).items()):
            if name in tops and isinstance(row, dict):
                credit.entries.append(_credit_entry(name, row))
    # A table named after a folder (kenney's smoke-particles) credits that folder.
    for name in sorted(tops):
        row = meta.get(name)
        if isinstance(row, dict) and name not in _CREDIT_TABLES:
            credit.entries.append(_credit_entry(name, row))
    # sand3d credits adapted rows by shape id, the GLB's stem.
    stems = {p.stem.lower() for p in used}
    for key, row in sorted(meta.get("credits", {}).items()):
        if key.lower().removeprefix("0x") in stems and isinstance(row, dict):
            credit.notes.append(
                f'{key}: adapted from "{row.get("title", "")}" by {row.get("author", "")} '
                f"(<{row.get('url', '')}>), {row.get('licence', '')}; {row.get('changes', '')}"
            )
    if isinstance(font := meta.get("font"), dict):
        credit.notes.append(f"Glyphs extruded from {font.get('file', 'the font')}; see OFL.txt")
    return credit


def credits_markdown(packs: Iterable[PackCredit]) -> str:
    """The zip's ``CREDITS.md``: each pack, its licence and source, and the entries it uses."""
    lines = [
        "# Open-model credits",
        "",
        "Files of these packs, unmodified unless their PACK.toml says otherwise, are bundled with",
        "the Stunt Reel film player. Each pack's PACK.toml and licence files are beside them.",
        "The `data/open/` tables are the Stunt Reel project's own work (MIT OR Apache-2.0).",
        "",
    ]
    for c in packs:
        lines += [f"## {c.pack}", "", f"- Licence: {c.licence}", f"- Source: {c.source}"]
        if c.upstream:
            lines.append(f"- Upstream: <{c.upstream}>")
        lines.append(f"- Files bundled: {c.files}")
        for entry in c.entries:
            extra = ", ".join(
                x
                for x in (
                    f"by {entry.author}" if entry.author else "",
                    entry.licence,
                    f"version {entry.version}" if entry.version else "",
                )
                if x
            )
            lines.append(f"- {entry.name}: <{entry.url}>" + (f" ({extra})" if extra else ""))
        lines += [f"- {n}" for n in c.notes]
        lines.append("")
    return "\n".join(lines)


def _member(zf: zipfile.ZipFile, name: str, data: bytes) -> None:
    info = zipfile.ZipInfo(name, date_time=_ZIP_TIME)
    info.compress_type = zipfile.ZIP_DEFLATED
    info.create_system = 3
    info.external_attr = 0o644 << 16
    zf.writestr(info, data, compresslevel=9)


def build(root: Path, files: Sequence[str], prefix: str = "open-assets") -> OpenAssetsZip:
    """The zip of *files* (paths below the checkout *root*), with licences and credits, named
    with *prefix*.

    Raises OpenAssetsError when a file is missing, a pack has no ``licence``, or a pack file's
    bytes differ from its ``HASHES.tsv`` pin or have none.
    """
    by_pack: dict[str, list[PurePosixPath]] = {}
    for path in files:
        if not (root / path).is_file():
            raise OpenAssetsError(f"{path}: listed but not a file")
        if located := _pack_of(path):
            by_pack.setdefault(located[0], []).append(located[1])
    members = set(files)
    pack_credits = []
    for pack, used in sorted(by_pack.items()):
        pack_dir = root / PACKS / pack
        meta = _pack_toml(pack_dir)
        if not meta.get("licence"):
            raise OpenAssetsError(f"{pack}: PACK.toml records no licence")
        pins = _hashes(pack_dir)
        extra = {lic for inner in used for lic in _licence_files(pack_dir, inner)}
        for inner in [*used, *extra]:
            pin = pins.get(inner.as_posix())
            if pin is None:
                raise OpenAssetsError(f"{pack}/{inner}: no pin in HASHES.tsv")
            if hashlib.sha256((pack_dir / inner).read_bytes()).hexdigest() != pin:
                raise OpenAssetsError(f"{pack}/{inner}: bytes differ from HASHES.tsv")
        members |= {str(PACKS / pack / p) for p in extra} | {str(PACKS / pack / "PACK.toml")}
        pack_credits.append(_credit(pack, meta, used))
    ordered = sorted(members)
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        for name in ordered:
            _member(zf, name, (root / name).read_bytes())
        _member(zf, "CREDITS.md", credits_markdown(pack_credits).encode())
    return OpenAssetsZip(
        data=out.getvalue(),
        credits=pack_credits,
        members=[*ordered, "CREDITS.md"],
        prefix=prefix,
    )


def pack_ids(root: Path, pack: str) -> list[int]:
    """The prop ids the ``data/open/packs/<pack>`` pack's rows map, sorted."""
    packs_dir = root / "data/open/packs"
    if not pack_files(packs_dir, pack):
        raise OpenAssetsError(f"{packs_dir / pack}: no such pack table")
    try:
        table = read_pack(packs_dir, pack)
    except (OSError, tomllib.TOMLDecodeError) as err:
        raise OpenAssetsError(f"{packs_dir / pack}: unreadable pack table ({err})") from err
    ids = set()
    for kind in ("asset", "recipe"):
        for row in table.get(kind, []):
            ids.update([row["id"]] if "id" in row else [])
            ids.update(row.get("ids", []))
    return sorted(ids)


#: The command that lists the files a fit reads (``crates/stunt-open-assets``).
FIT_FILES = ["cargo", "run", "--locked", "--release", "-q", "-p", "stunt-open-assets", "--"]


@dataclass
class Split:
    """The files of the base zip, each film pack's zip and each pack's order zip (#2403)."""

    base: list[str]
    film: dict[str, list[str]]
    order: dict[str, list[str]]


def table_packs(root: Path) -> list[str]:
    """The packs below *root*'s ``data/open/packs/``, sorted."""
    return pack_names(root / "data/open/packs")


def split(
    root: Path,
    default: Iterable[str],
    without: Mapping[str, Iterable[str]],
    generated: Iterable[str],
    only: Mapping[str, Iterable[str]],
) -> Split:
    """Divide the default fit's files into the zips the page fetches.

    *default* is the default-order fit's files; *without* maps each ``film`` pack (fetched only
    for a film naming one of its ids) to the files of the default fit less that pack; *generated*
    is the fit with ``generated`` alone; *only* maps each table pack to the fit with that pack
    alone.
    The film zip holds what only its pack reads under the default order; the base holds the
    rest of the default fit, the ``generated``-alone fit, every non-film table and what the own
    fits of two or more packs read beyond those; an order zip holds what only its pack's own fit
    reads that the base and its film zip do not.
    A file sits in one zip.
    """
    default_set = set(default)
    film = {pack: sorted(default_set - set(files)) for pack, files in without.items()}
    film_all = {f for files in film.values() for f in files}
    tables = {
        str(path.relative_to(root).as_posix())
        for pack in table_packs(root)
        if pack not in without
        for path in pack_files(root / "data/open/packs", pack)
    }
    held = (default_set | set(generated) | tables) - film_all
    beyond = {pack: set(files) - held - film_all for pack, files in only.items()}
    # A page fetches the order zips of the packs it draws alone, so a file two of them read has
    # to be in the base.
    readers = Counter(f for files in beyond.values() for f in files)
    shared = {f for f, n in readers.items() if n > 1}
    order = {pack: sorted(files - shared) for pack, files in sorted(beyond.items())}
    return Split(
        base=sorted(held | shared),
        film=film,
        order={pack: files for pack, files in order.items() if files},
    )


def fit_files(root: Path, *args: str) -> list[str]:
    """The files ``stunt-open-assets *args*`` prints for the checkout *root*.

    Raises OpenAssetsError when the command fails.
    """
    done = subprocess.run(  # noqa: S603 - our own cargo
        [*FIT_FILES, *args, str(root)], capture_output=True, text=True, check=False
    )
    if done.returncode != 0:
        raise OpenAssetsError(f"stunt-open-assets {' '.join(args)}: {done.stderr.strip()}")
    return [line for line in done.stdout.splitlines() if line]


def split_checkout(root: Path, film_packs: Sequence[str]) -> Split:
    """:func:`split` of the checkout *root*, its lists read from ``stunt-open-assets``."""
    return split(
        root,
        fit_files(root),
        {pack: fit_files(root, "--without", pack) for pack in film_packs},
        fit_files(root, "--only", "generated"),
        {pack: fit_files(root, "--only", pack) for pack in table_packs(root)},
    )
