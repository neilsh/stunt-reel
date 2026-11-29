"""Local corpus conformance sweep for the Kaitai schemas.

Compiles every ``research/formats/**/*.ksy`` schema and parses the matching
files under ``corpus/``. Corpus membership comes from one of three rules: a
dotted schema filename selects the fixed-name asset it names
(``anchorpt.dat.ksy`` matches only ``ANCHORPT.DAT``), ``CORPUS_SELECTORS``
resolves formats whose extension does not match their content (compiled
``.BIN`` SOD models next to ``MAP.BIN``, and the ``.TKE`` copies of the ``FILM``
stream next to the ``.FLM`` films), and everything else falls back to
``meta/file-extension``. A schema under ``memory/`` describes a runtime record
rather than a file, so it declares no extension and is compiled but not swept.

Local-only by design: ``corpus/`` is gitignored and absent in CI, so this
sweep is never part of ``mise run check``; run it with
``mise run verify-corpus``.

``flm_slice`` is driven by ``CASE_PROVIDERS``, which turns one film into one
parser invocation per slice and supplies the inter-slice slot masks as
constructor arguments, because those masks cannot cross a Kaitai ``repeat``.

``KNOWN_ANOMALIES`` pins the reviewed corpus defects, keyed by schema id,
corpus-relative path, and exact problem text. ``--strict`` therefore fails
only on anomalies missing from that table (a new defect) or on table entries
that no longer fire (a stale expectation, including changed field values,
because the text is compared verbatim).

Exit codes:
    0: every schema candidate parsed; anomalies are reported but not fatal.
    1: missing compiler, compile/load failure, parse failure, or any anomaly
       when ``--strict`` is passed.
"""

from __future__ import annotations

import argparse
import importlib
import io
import itertools
import re
import struct
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import TYPE_CHECKING, Any

from stunt_reel import flm_walk
from stunt_reel.dataroot import data_path_arg, require_corpus_or_report
from stunt_reel.kaitai import (
    REQUIRED_KSC_VERSION,
    compile_schemas,
    compiler_version,
    load_generated_module,
    version_matches,
)
from stunt_reel.scratch import scratch_dir

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Iterator, Sequence

SCHEMA_ROOT = Path("research") / "formats"
_KAITAISTRUCT: Any = importlib.import_module("kaitaistruct")
_ID_PATTERN = re.compile(r"^[ \t]*id:[ \t]*['\"]?([A-Za-z0-9_]+)['\"]?[ \t]*$", re.MULTILINE)
_EXT_PATTERN = re.compile(
    r"^[ \t]*file-extension:[ \t]*['\"]?([A-Za-z0-9_]+)['\"]?[ \t]*$", re.MULTILINE
)

# Suffixes the corpus gives several unrelated formats (fonts, SOD models, terrain, sprites).
# A schema for one of them selects by filename (`map.bin.ksy`) or by a CORPUS_SELECTORS entry.
SHARED_SUFFIXES = frozenset({"bin", "dat"})


@dataclass
class SchemaSpec:
    """One schema under test, with the corpus files it describes.

    ``filename`` is set when the schema file name carries a dot before the
    ``.ksy`` suffix, in which case it selects that single corpus asset by
    name; otherwise ``extension`` selects every corpus file with that suffix.
    ``extension`` is None for a runtime-record schema, which has no corpus
    files and is only compiled.
    """

    schema_id: str
    extension: str | None
    path: Path
    filename: str | None = None


@dataclass
class SweepResult:
    """Aggregated sweep outcome for one schema."""

    spec: SchemaSpec
    total: int = 0
    parsed: int = 0
    files_total: int = 0
    files_parsed: int = 0
    errors: list[str] = field(default_factory=list)
    anomalies: list[tuple[str, str]] = field(default_factory=list)


def discover_schemas() -> list[SchemaSpec]:
    """Return every `.ksy` schema with the rule that selects its corpus files.

    Every schema outside ``memory/`` must declare ``meta/file-extension``; a
    memory schema describes a runtime record, declares none, and is compiled
    but not swept.
    """
    specs: list[SchemaSpec] = []
    for path in sorted(SCHEMA_ROOT.rglob("*.ksy")):
        text = path.read_text(encoding="utf-8")
        id_match = _ID_PATTERN.search(text)
        if id_match is None:
            raise SystemExit(f"{path}: schema must declare meta id")
        ext_match = _EXT_PATTERN.search(text)
        if ext_match is None and not path.is_relative_to(SCHEMA_ROOT / "memory"):
            raise SystemExit(f"{path}: schema must declare meta file-extension")
        stem = path.name.removesuffix(".ksy")
        filename = stem.upper() if "." in stem else None
        specs.append(
            SchemaSpec(
                id_match.group(1),
                ext_match.group(1) if ext_match else None,
                path,
                filename,
            )
        )
    _check_suffix_selection(specs)
    return specs


def _check_suffix_selection(specs: list[SchemaSpec]) -> None:
    """Refuse a schema that would sweep files of another format by suffix alone."""
    declared = [spec.extension.lower() for spec in specs if spec.extension is not None]
    for spec in specs:
        if spec.extension is None or spec.filename is not None:
            continue
        if spec.schema_id in CORPUS_SELECTORS:
            continue
        suffix = spec.extension.lower()
        if suffix in SHARED_SUFFIXES or declared.count(suffix) > 1:
            raise SystemExit(
                f"{spec.path}: .{suffix} files hold several formats; name the schema "
                f"for its file (NAME.{suffix}.ksy) or add a CORPUS_SELECTORS entry"
            )


def _is_compiled_sod(path: Path) -> bool:
    """Select `.BIN` files carrying the 0x000C SOD magic."""
    if path.suffix.lower() != ".bin":
        return False
    with path.open("rb") as handle:
        return handle.read(2) == b"\x0c\x00"


def _is_flm_stream(path: Path) -> bool:
    """Select `.FLM` films plus the `.TKE` files that carry the same FILM stream."""
    return path.suffix.lower() in {".flm", ".tke"}


CORPUS_SELECTORS: dict[str, Callable[[Path], bool]] = {
    "sod": _is_compiled_sod,
    "flm_slice": _is_flm_stream,
}


def _class_name(schema_id: str) -> str:
    """Return the generated Python class name for a schema id."""
    return "".join(part.capitalize() for part in schema_id.split("_"))


def _touch_public_fields(node: Any) -> None:
    """Access every public attribute, forcing lazy Kaitai instances to parse."""
    for name in dir(type(node)):
        if name.startswith("_"):
            continue
        value = getattr(node, name)
        if isinstance(value, list):
            for item in value:
                if isinstance(item, _KAITAISTRUCT.KaitaiStruct):
                    _touch_public_fields(item)
        elif isinstance(value, _KAITAISTRUCT.KaitaiStruct):
            _touch_public_fields(value)


def _probe_res(root: Any, size: int) -> list[str]:
    offsets = [int(value) for value in root.offsets]
    problems: list[str] = []
    if any(later < earlier for earlier, later in itertools.pairwise(offsets)):
        problems.append("offset table is not monotonic")
    if any(offset > size for offset in offsets):
        problems.append("offset beyond end of file")
    if offsets[-1] != size:
        problems.append(f"last offset {offsets[-1]} != file size {size}")
    expected_items = int(root.ofs_data) // 4 - 2
    if int(root.item_count) != expected_items:
        problems.append(
            f"item_count {int(root.item_count)} != (ofs_data / 4) - 2 = {expected_items}"
        )
    return problems


def _probe_all(root: Any, size: int) -> list[str]:
    offsets = [int(value) for value in root.offsets]
    problems: list[str] = []
    expected = int(root.num_chunk_ids) + 1
    if len(offsets) != expected:
        problems.append(f"{len(offsets)} offsets, expected {expected}")
    header_size = int(root.len_header)
    if offsets and offsets[0] != header_size:
        problems.append(f"offsets[0] {offsets[0]} != header size {header_size}")
    if any(later < earlier for earlier, later in itertools.pairwise(offsets)):
        problems.append("offset table is not monotonic")
    if any(offset > size for offset in offsets):
        problems.append("offset beyond end of file")
    if offsets and offsets[-1] != size:
        problems.append(f"last offset {offsets[-1]} != file size {size}")
    return problems


def _probe_consumed(root: Any, size: int) -> list[str]:
    consumed = int(root._io.pos())
    return [] if consumed == size else [f"parsed {consumed} of {size} bytes"]


SET_PROP_SLOTS = 40
"""Authored prop slots in a set; a record's leading word is its slot, 0-based."""


def _probe_set(root: Any, size: int) -> list[str]:
    """Check the prop-record rules of `set.md` section 3.1 on one set."""
    problems = _probe_consumed(root, size)
    props = [bytes(prop) for prop in root.props]
    slots = [int.from_bytes(prop[:2], "little") for prop in props]
    if slots and slots[0] != 0:
        problems.append("first prop slot word is not 0")
    if any(later <= earlier for earlier, later in itertools.pairwise(slots)):
        problems.append("prop slot words do not strictly increase")
    if any(slot >= SET_PROP_SLOTS for slot in slots):
        problems.append(f"prop slot word outside 0..{SET_PROP_SLOTS - 1}")
    spills = [
        f"slot {slot}"
        for (slot, prop), (following, nxt) in itertools.pairwise(zip(slots, props, strict=True))
        if following == slot + 1 and prop[0x3E:0x40] != nxt[2:4]
    ]
    if spills:
        problems.append("trailing word differs from the next slot's flags at " + ", ".join(spills))
    return problems


def _probe_map_area(root: Any, size: int) -> list[str]:
    problems = _probe_consumed(root, size)
    outliers = [
        f"patch {index} num_verts {int(patch.num_verts)}"
        for index, patch in enumerate(root.patches)
        if int(patch.in_use) and not 3 <= int(patch.num_verts) <= 8
    ]
    if outliers:
        problems.append("vertex count outside 3..8 at " + ", ".join(outliers))
    return problems


def _probe_scenery(root: Any, size: int) -> list[str]:
    problems = _probe_consumed(root, size)
    if len(root.words) < 2:
        problems.append("fewer than two words")
    elif int(root.words[1]) not in {0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22}:
        problems.append(f"root opcode {int(root.words[1])} is not a known SP type")
    return problems


PROBES: dict[str, Callable[[Any, int], list[str]]] = {
    "res": _probe_res,
    "all": _probe_all,
    "spr": _probe_consumed,
    "sio": _probe_consumed,
    "set": _probe_set,
    "anchorpt": _probe_consumed,
    "map_area": _probe_map_area,
    "sod": _probe_consumed,
    "scenery": _probe_scenery,
    "flm_slice": _probe_consumed,
}


# Reviewed corpus defects, keyed by ``(schema id, corpus-relative path,
# problem text)``. Every entry needs evidence for why the file, not the
# schema, is wrong:
#
# - ``map_area``: patch 22 of ``OBJECTS/Dean/MAP.BIN`` counts 2 vertices, where
#   the other five copies count 3; ``SD.EXE`` compiles the count as given
#   (``map.md`` section 2.3), so the community edit, not the schema, is wrong.
# - ``res``: the three ``SITools/GameReady/`` archives are community
#   ``MAKERES`` output whose item tables decode as ``[label, SOD, ...]`` with
#   ``item_count = N - 1``, matching retail archives, but whose files carry
#   undeclared bytes after the last declared item.
# - ``all``: ``BRIEFING.ALL`` declares a final chunk at 367223 in a 364544-byte
#   file; the trailing chunks are audio IDs 0xCA91..0xCA93, so the copy is
#   truncated by 2679 bytes.
# - ``flm_slice``: the walker reproduces ``FlmPlayer::decode_slice``, so a
#   rejection means the film breaks the opcode grammar that 561 other films
#   satisfy. ``CORSAIR``, ``JASON``, and ``PITTS`` carry class-3 tags (``0xF0``,
#   ``0xCC``, ``0xFD``) that no documented opcode defines; ``MOVIE``, ``ROD``,
#   ``SR71FLM``, and ``TUTORIAL`` run out of bytes inside an opcode payload.
# - ``spr``: the SpriteMaker samples are ``PCX2SPR`` output, which puts the pixels
#   at byte 4 (``MACLOGO`` and ``DSTAR`` match their ``.PCX`` sources there byte for
#   byte), where the game reads an encoding word (``spr.md`` section 2.3).
KNOWN_ANOMALIES: dict[tuple[str, str, str], str] = {
    **{
        (
            "spr",
            f"siarchive/SITools/SpriteMaker/{name}",
            "PCX2SPR layout: pixels from byte 4, a zero word after them",
        ): "community PCX2SPR sample"
        for name in ("dethstar.spr", "DSTAR.SPR", "MACLOGO.SPR")
    },
    (
        "res",
        "siarchive/SITools/GameReady/F-14 Test-80.RES",
        "last offset 11404 != file size 11475",
    ): "MAKERES archive with 71 undeclared trailing bytes",
    (
        "res",
        "siarchive/SITools/GameReady/Tardis-82.RES",
        "last offset 10352 != file size 10359",
    ): "MAKERES archive with 7 undeclared trailing bytes",
    (
        "res",
        "siarchive/SITools/GameReady/Terrain Test-83.RES",
        "last offset 6218 != file size 6520",
    ): "MAKERES archive with 302 undeclared trailing bytes",
    (
        "all",
        "siarchive/Films/MultiFLM/UFOAct2/BRIEFING.ALL",
        "offset beyond end of file; last offset 367223 != file size 364544",
    ): "truncated copy, final audio chunks 0xCA91..0xCA93 missing",
    (
        "map_area",
        "siarchive/SITools/OBJECTS/Dean/MAP.BIN",
        "vertex count outside 3..8 at patch 22 num_verts 2",
    ): "patch 22 underruns the 3-vertex minimum",
    (
        "flm_slice",
        "siarchive/Films/FLMOnly/CORSAIR.FLM",
        "slice walk failed: unsupported opcode 0xf0 at 17119",
    ): "class-3 opcode outside the documented grammar",
    (
        "flm_slice",
        "siarchive/Films/FLMOnly/JASON.FLM",
        "slice walk failed: unsupported opcode 0xcc at 91738",
    ): "class-3 opcode outside the documented grammar",
    (
        "flm_slice",
        "siarchive/Films/FLMOnly/MOVIE.FLM",
        "slice walk failed: truncated opcode 0x1a at 15743",
    ): "stream truncated mid-opcode",
    (
        "flm_slice",
        "siarchive/Films/FLMOnly/PITTS.FLM",
        "slice walk failed: unsupported opcode 0xfd at 37540",
    ): "class-3 opcode outside the documented grammar",
    (
        "flm_slice",
        "siarchive/Films/FLMOnly/ROD.FLM",
        "slice walk failed: truncated opcode 0x1a at 12287",
    ): "stream truncated mid-opcode",
    (
        "flm_slice",
        "siarchive/Films/FLMOnly/SR71FLM.FLM",
        "slice walk failed: truncated opcode 0x41 at 79100",
    ): "stream truncated mid-opcode",
    (
        "flm_slice",
        "siarchive/Films/FLMOnly/TUTORIAL.FLM",
        "slice walk failed: truncated opcode 0x1a at 24063",
    ): "stream truncated mid-opcode",
}


@dataclass(frozen=True)
class ParseCase:
    """One parser invocation: constructor args plus the exact bytes to parse."""

    label: str
    args: tuple[Any, ...]
    data: bytes


def _flm_cases(data: bytes) -> Iterator[ParseCase]:
    """Turn one film into one case per slice, carrying the slot masks."""
    views = flm_walk.walk_film(data)
    return (
        ParseCase(
            f"slice {view.index} @ 0x{view.start:04X}",
            (view.moves, view.rotates, view.animates),
            data[view.start : view.end],
        )
        for view in views
    )


class OtherLayout(Exception):  # noqa: N818 - a verdict on the file, not a sweep failure
    """The file is another tool's layout, which the schema does not describe."""


def _span_rows_fill(data: bytes, width: int, height: int) -> bool:
    """True when ``height`` span-coded rows from byte 6, every span inside ``width``, end at the end of ``data``."""
    at = 6
    for _ in range(height):
        while True:
            if at >= len(data):
                return False
            count = data[at]
            at += 1
            if count == 0:
                break
            if at + 2 > len(data) or struct.unpack_from("<H", data, at)[0] + count > width:
                return False
            at += 2 + count
    return at == len(data)


def _spr_cases(data: bytes) -> Iterator[ParseCase]:
    """One case for the file, or OtherLayout for ``PCX2SPR`` output (``spr.md`` section 2.3).

    ``PCX2SPR`` output has a non-zero word at byte 4, ``width * height + 6`` bytes and a zero
    last word; a span-coded image of that size whose rows fill the file is kept as an image.
    """
    if len(data) >= 6:
        width, height, word = struct.unpack_from("<3H", data)
        if (
            word
            and len(data) == width * height + 6
            and data[-2:] == bytes(2)
            and not _span_rows_fill(data, width, height)
        ):
            raise OtherLayout("PCX2SPR layout: pixels from byte 4, a zero word after them")
    return iter((ParseCase("image", (), data),))


CASE_PROVIDERS: dict[str, Callable[[bytes], Iterator[ParseCase]]] = {
    "flm_slice": _flm_cases,
    "spr": _spr_cases,
}


def _corpus_files(spec: SchemaSpec, corpus_dir: Path) -> list[Path]:
    """Return the corpus files one schema describes, sorted by path."""
    if spec.extension is None:
        return []
    suffix = f".{spec.extension.lower()}"
    selector = CORPUS_SELECTORS.get(spec.schema_id)
    if spec.filename is not None:
        return sorted(
            path
            for path in corpus_dir.rglob("*")
            if path.is_file() and path.name.upper() == spec.filename
        )
    if selector is not None:
        return sorted(path for path in corpus_dir.rglob("*") if path.is_file() and selector(path))
    return sorted(
        path for path in corpus_dir.rglob("*") if path.is_file() and path.suffix.lower() == suffix
    )


def sweep(spec: SchemaSpec, parser: Any, corpus_dir: Path, verbose: bool = False) -> SweepResult:
    """Parse every corpus file matching one schema and collect errors/anomalies."""
    result = SweepResult(spec)
    files = _corpus_files(spec, corpus_dir)
    result.files_total = len(files)
    probe = PROBES.get(spec.schema_id)
    provider = CASE_PROVIDERS.get(spec.schema_id)
    for path in files:
        rel = path.relative_to(corpus_dir).as_posix()
        cases: Iterable[ParseCase]
        if provider is None:
            cases = (ParseCase(path.name, (), path.read_bytes()),)
        else:
            try:
                cases = provider(path.read_bytes())
            except flm_walk.FlmWalkError as exc:
                result.anomalies.append((rel, f"slice walk failed: {exc}"))
                continue
            except OtherLayout as exc:
                result.anomalies.append((rel, str(exc)))
                continue
        result.files_parsed += 1
        for case in cases:
            result.total += 1
            try:
                root = parser(*case.args, _KAITAISTRUCT.KaitaiStream(io.BytesIO(case.data)))
                _touch_public_fields(root)
                if probe is not None:
                    problems = probe(root, len(case.data))
                    if problems:
                        result.anomalies.append((rel, "; ".join(problems)))
                result.parsed += 1
                if verbose:
                    print(f"  ok {rel} {case.label}")
            except Exception as exc:  # noqa: BLE001 - the failure is recorded in the result
                result.errors.append(f"{path}: {type(exc).__name__}: {exc}")
    return result


def _run(args: argparse.Namespace, specs: Sequence[SchemaSpec]) -> int:
    results: list[SweepResult] = []
    with scratch_dir(prefix="stunt-kaitai-corpus-") as tmp:
        compile_schemas([spec.path for spec in specs], tmp)
        print(f"corpus:   {args.corpus.resolve()}")
        print(f"schemas:  {len(specs)}")
        for spec in specs:
            if spec.extension is None:
                continue
            generated = Path(tmp) / f"{spec.path.stem}.py"
            if not generated.exists():
                generated = Path(tmp) / f"{spec.schema_id}.py"
            module = load_generated_module(generated, f"stunt_kaitai_{spec.schema_id}")
            parser_cls: Any = getattr(module, _class_name(spec.schema_id))
            results.append(sweep(spec, parser_cls, args.corpus, args.verbose))

    errors = 0
    anomalies = 0
    known = 0
    fired: set[tuple[str, str, str]] = set()
    print()
    for spec in specs:
        if spec.extension is None:
            print(f"[{spec.schema_id}] compile-only (runtime record, no file)")
    for result in results:
        schema_id = result.spec.schema_id
        unknown = [item for item in result.anomalies if (schema_id, *item) not in KNOWN_ANOMALIES]
        pinned = len(result.anomalies) - len(unknown)
        suffix = ""
        if schema_id in CASE_PROVIDERS:
            suffix = f" in {result.files_parsed}/{result.files_total} files"
        if result.anomalies:
            suffix += f", {len(result.anomalies)} anomalies"
        suffix += f" ({pinned} known)" if pinned else ""
        print(f"[{schema_id}] {result.parsed}/{result.total} parsed{suffix}")
        for path, problem in result.anomalies:
            key = (schema_id, path, problem)
            if key in KNOWN_ANOMALIES:
                fired.add(key)
                print(f"  known: {path}: {problem} [{KNOWN_ANOMALIES[key]}]")
            else:
                print(f"  anomaly: {path}: {problem}")
        for error in result.errors:
            print(f"  error: {error}")
        errors += len(result.errors)
        anomalies += len(result.anomalies)
        known += pinned

    swept = {result.spec.schema_id for result in results}
    stale = sorted(key for key in KNOWN_ANOMALIES if key[0] in swept and key not in fired)
    for schema_id, path, problem in stale:
        print(f"  stale: {schema_id}: {path}: {problem}")

    total = sum(result.total for result in results)
    parsed = sum(result.parsed for result in results)
    print(
        f"\nsummary: {parsed}/{total} files parsed, {anomalies} anomalies "
        f"({known} known, {anomalies - known} unknown), {len(stale)} stale, {errors} errors"
    )
    return 1 if errors or (args.strict and (anomalies - known or stale)) else 0


def main(argv: Sequence[str] | None = None) -> int:
    """CLI entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--corpus",
        type=data_path_arg,
        help="the corpus to sweep (default: the data root's, which must exist)",
    )
    parser.add_argument(
        "--schema", action="append", dest="schemas", help="limit the sweep to one schema id"
    )
    parser.add_argument("--strict", action="store_true", help="fail on corpus anomalies")
    parser.add_argument("--verbose", action="store_true")
    args = parser.parse_args(argv)

    if args.corpus is None:
        # The data root's corpus is the one the task promises to sweep; its absence is an error.
        args.corpus = require_corpus_or_report("verify_schemas_corpus")
        if args.corpus is None:
            return 2
    corpus_dir: Path = args.corpus
    if not corpus_dir.is_dir():
        print(f"corpus directory not found: {corpus_dir} (local sweep skipped)")
        return 0

    version = compiler_version()
    if version is None:
        print("Kaitai Struct Compiler not found on PATH; run 'mise install'", file=sys.stderr)
        return 1
    if not version_matches(version):
        print(
            f"expected Kaitai Struct Compiler {REQUIRED_KSC_VERSION}, got '{version}'",
            file=sys.stderr,
        )
        return 1

    specs = discover_schemas()
    if args.schemas:
        wanted = set(args.schemas)
        specs = [spec for spec in specs if spec.schema_id in wanted]
    if not specs:
        print("no schemas matched", file=sys.stderr)
        return 1

    print(f"compiler: {version}")
    try:
        return _run(args, specs)
    except RuntimeError as exc:
        print(str(exc), file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
