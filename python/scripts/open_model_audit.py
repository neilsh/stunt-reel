"""The increment of the open-model sheet audit: which prop ids draw differently since a revision.

Usage::

    uv run python python/scripts/open_model_audit.py select (--since REV | --all) [--at REV] --out DIR
    uv run python python/scripts/open_model_audit.py draw DIR/manifest.json

``select`` compares the pack tables, prop rows, shape boxes, palette anchors, model code and
committed assets of two revisions and writes ``DIR/manifest.json``: each selected id with its reasons.
``draw`` draws the selected ids' blind sheets in batches, from a checkout at the manifest's
``at`` revision: ``DIR/grader/`` holds only the sheets a grader may see, ``DIR/coordinator/``
the keys and labelled copies.
Grading and filing follow ``docs/howto/blind-grade-open-models.md``.
"""

from __future__ import annotations

import argparse
import ast
import csv
import importlib
import json
import random
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from collections import Counter
from dataclasses import dataclass
from io import BytesIO
from pathlib import Path, PurePosixPath
from typing import Any, NamedTuple

from stunt_reel import dataroot, open_props
from stunt_reel.open_packs import pack_files

#: The sibling scripts whose pack resolution and drawing this one reuses.
# Loaded dynamically because ``python/scripts`` scripts may not import one another (ADR 0061).
prop_sheet: Any = importlib.import_module("prop_sheet")
blind_sheet: Any = importlib.import_module("blind_sheet")

#: The checkout audited and drawn.
REPO_ROOT = dataroot.REPO_ROOT

#: The script holding the default pack order, read at each revision.
ORDER_SCRIPT = "python/scripts/prop_sheet.py"
ASSETS = "assets/packs/"
STUNT_GEN_SRC = "crates/stunt-gen/src/"
RECIPES = "crates/stunt-gen/src/recipes/"
#: The stunt-gen files that name recipes to register or re-export them.
REGISTRIES = (f"{STUNT_GEN_SRC}lib.rs", f"{STUNT_GEN_SRC}recipe.rs")
#: Every file or folder under this prefix is ``generated`` model code.
GENERATOR_CODE = "crates/stunt-core/src/world/open_model"
#: The part of it that builds only generator meshes; the rest also assembles table winners' shapes.
GENERATOR_ONLY = f"{GENERATOR_CODE}_gen/"
#: Changed paths no reason fully covers, listed in the manifest: renderer and model-assembly code,
#: and the open-model tables the census does not compare.
OUT_OF_SCOPE = (
    "crates/stunt-cli/src/shape_views",
    "crates/stunt-core/",
    "crates/stunt-gen/Cargo.toml",
    "crates/stunt-render/",
    "crates/stunt-scene/",
    "data/open/features.toml",
    "data/open/hills.toml",
    "data/open/prop_assets.toml",
)
#: The ``shapes.csv`` columns the loader reads: box, colour family and triangle budget.
SHAPE_COLUMNS = (
    "min_x",
    "min_y",
    "min_z",
    "max_x",
    "max_y",
    "max_z",
    "lift",
    "family",
    "tris",
    "near",
)
#: Suffixes of model files and of bookkeeping beside them; any other changed file in a model
#: folder is taken to be a texture or a side file of its models.
MODEL_OR_NOTE = frozenset({".glb", ".gltf", ".obj", ".md", ".tsv", ".toml", ".txt"})
#: The pack name of a prop no pack covers.
BOX = "box"

#: Why an id is selected.
WINNER, ROW, PACK, SOURCE, SHARED, FULL = "winner", "row", "pack", "source", "shared", "full"

#: Ids drawn by one batch: 15 sheets, one grader's limit.
BATCH = 150
ROWS = 10
TILE = 160


class AuditError(Exception):
    """A request the audit refuses."""


class Winner(NamedTuple):
    """The pack drawing a prop, and its model there."""

    pack: str
    model: str

    @property
    def from_table(self) -> bool:
        """Whether a table pack draws it."""
        return self.pack not in (prop_sheet.GENERATED, BOX)


@dataclass(frozen=True)
class Snapshot:
    """One revision's open-model tables and the winner of every prop."""

    open_dir: Path
    order: tuple[str, ...]
    winners: dict[int, Winner]
    #: Each table pack's ``[pack]`` table.
    pack_tables: dict[str, Any]
    #: The winning ``[[asset]]`` or ``[[recipe]]`` row per pack and id, without ``id``/``ids``.
    rows: dict[tuple[str, int], dict[str, Any]]
    composites: dict[tuple[str, str], dict[str, Any]]
    #: Per id, its ``[[prop]]`` row, ``[[plane]]`` row and ``shapes.csv`` columns.
    by_id: dict[int, tuple[Any, ...]]
    letters_dir: str | None
    #: ``palette.toml``'s anchors, which every open model's colours snap to.
    anchors: list[Any]


@dataclass(frozen=True)
class Edits:
    """What changed between two revisions, by the winners it can reach."""

    #: Changed paths under ``assets/packs/``, relative to it.
    assets: frozenset[str]
    #: Each recipe whose own code changed, ``True`` when only through a module it imports.
    recipes: dict[str, bool]
    #: Whether stunt-gen code no single recipe owns changed.
    shared: bool
    #: Whether ``generated`` model code changed.
    generator: bool


def _git_bytes(*args: str) -> bytes:
    """``git args``'s output in :data:`REPO_ROOT`, or an :class:`AuditError`."""
    done = subprocess.run(  # noqa: S603
        ["git", "-C", str(REPO_ROOT), *args],  # noqa: S607
        capture_output=True,
        check=False,
    )
    if done.returncode != 0:
        raise AuditError(f"git {' '.join(args)}: {done.stderr.decode(errors='replace').strip()}")
    return done.stdout


def _git(*args: str) -> str:
    """:func:`_git_bytes` as stripped text."""
    return _git_bytes(*args).decode("utf-8").strip()


def _paths(*args: str) -> list[str]:
    """The NUL-separated paths ``git args`` prints."""
    return [path for path in _git_bytes(*args).decode("utf-8").split("\0") if path]


def _shallow_hint() -> str:
    """What to add to an error a shallow clone may cause."""
    if _git("rev-parse", "--is-shallow-repository") == "true":
        return " (the clone is shallow: run git fetch --unshallow)"
    return ""


def resolve(rev: str) -> str:
    """``rev``'s full commit SHA."""
    try:
        return _git("rev-parse", "--verify", "--quiet", f"{rev}^{{commit}}")
    except AuditError:
        raise AuditError(f"no commit {rev!r}{_shallow_hint()}") from None


def require_ancestor(since: str, at: str) -> None:
    """Refuses unless ``since`` is an ancestor of ``at``."""
    try:
        _git("merge-base", "--is-ancestor", since, at)
    except AuditError:
        raise AuditError(f"{since} is not an ancestor of {at}{_shallow_hint()}") from None


def default_order(source: str) -> tuple[str, ...]:
    """The ``DEFAULT_PACKS`` tuple ``source``, the text of ``prop_sheet.py``, assigns."""
    assigned: dict[str, ast.expr] = {}
    for node in ast.parse(source).body:
        if isinstance(node, ast.Assign):
            targets, value = node.targets, node.value
        elif isinstance(node, ast.AnnAssign) and node.value is not None:
            targets, value = [node.target], node.value
        else:
            continue
        assigned.update({t.id: value for t in targets if isinstance(t, ast.Name)})
    order = assigned.get("DEFAULT_PACKS")
    if not isinstance(order, ast.Tuple):
        raise AuditError(f"{ORDER_SCRIPT} assigns no DEFAULT_PACKS tuple")
    items = [assigned.get(e.id, e) if isinstance(e, ast.Name) else e for e in order.elts]
    return tuple(str(ast.literal_eval(item)) for item in items)


def winners_of(open_dir: Path, order: tuple[str, ...]) -> dict[int, Winner]:
    """Every prop of ``open_dir`` with the pack and model that draw it under ``order``."""
    props = prop_sheet.read_props(open_dir)
    packs = prop_sheet.read_packs(open_dir / "packs", order)
    quads = {prop.id for prop in props if prop.sprite or prop.flat}
    winners: dict[int, Winner] = {}
    for cell in prop_sheet.mapped_cells(packs, props):
        pack = cell.source
        if pack not in order:
            generated = pack != BOX or (prop_sheet.GENERATED in order and cell.prop_id in quads)
            pack = prop_sheet.GENERATED if generated else BOX
        winners[cell.prop_id] = Winner(pack, cell.model)
    return winners


def _toml(path: Path) -> dict[str, Any]:
    """``path``'s TOML, or nothing when there is no such file."""
    return tomllib.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}


def _by_id(open_dir: Path) -> dict[int, tuple[Any, ...]]:
    """Each id's prop row, plane row and ``shapes.csv`` columns."""
    props = {row["id"]: row for _, row in open_props.read_rows(open_dir)}
    planes = {row["id"]: row for row in _toml(open_dir / "planes.toml").get("plane", [])}
    shapes: dict[int, tuple[str | None, ...]] = {}
    path = open_dir / "shapes.csv"
    if path.is_file():
        with path.open(encoding="utf-8", newline="") as handle:
            for row in csv.DictReader(handle):
                shapes[int(row["id"], 16)] = tuple(row.get(column) for column in SHAPE_COLUMNS)
    return {i: (props.get(i), planes.get(i), shapes.get(i)) for i in props}


def load_snapshot(rev: str, into: Path) -> Snapshot:
    """``rev``'s :class:`Snapshot`, its ``data/open`` extracted under ``into``."""
    archive = _git_bytes("archive", "--format=tar", rev, "data/open")
    with tarfile.open(fileobj=BytesIO(archive)) as tar:
        tar.extractall(into, filter="data")
    open_dir = into / "data" / "open"
    order = default_order(_git("show", f"{rev}:{ORDER_SCRIPT}"))
    winners = winners_of(open_dir, order)
    pack_tables: dict[str, Any] = {}
    rows: dict[tuple[str, int], dict[str, Any]] = {}
    composites: dict[tuple[str, str], dict[str, Any]] = {}
    for name in order:
        for path in pack_files(open_dir / "packs", name):
            data = _toml(path)
            if "template" in data:
                raise AuditError(f"{rev} predates the [[recipe]] rows ({path.name}); use --all")
            if "pack" in data:
                pack_tables[name] = data["pack"]
            for row in [*data.get("asset", []), *data.get("recipe", [])]:
                if row.get("dress") is True:
                    continue
                compared = {k: v for k, v in row.items() if k not in ("id", "ids", "off_size")}
                for ident in row.get("ids", [row.get("id")]):
                    rows.setdefault((name, ident), compared)
            composites.update({(name, c["name"]): c for c in data.get("composite", [])})
    letters = _toml(open_dir / "prop_assets.toml").get("letters", {}).get("dir")
    anchors = _toml(open_dir / "palette.toml").get("anchors", [])
    return Snapshot(
        open_dir, order, winners, pack_tables, rows, composites, _by_id(open_dir), letters, anchors
    )


def _named(text: str, roots: str, modules: set[str]) -> set[str]:
    """The ``modules`` that ``text`` names by a path from one of ``roots``, or bare beside a glob
    of one; all of them when it renames ``crate`` or ``recipes``."""
    # A ``;`` in a comment ends no ``use`` group.
    text = re.sub(r"//[^\n]*", lambda comment: comment[0].replace(";", ""), text)
    group = r"\{(?:[^;]*?(?<![:\w]))?"
    renamed = rf"\b(?:crate|recipes)(?:::{group}self)?\s+as\s+\w+\s*[;,}}]"
    if re.search(renamed, text):
        return set(modules)
    globbed = re.search(rf"\b(?:{roots})::(?:{group})?\*", text)
    return {
        module
        for module in modules
        if re.search(rf"\b(?:{roots})::(?:{group})?{module}\b", text)
        # Bare, a name ``text`` declares with ``mod`` is its own submodule.
        or (
            globbed
            and re.search(rf"(?<![:\w]){module}::", text)
            and not re.search(rf"\bmod\s+{module}\b", text)
        )
    }


def _recipe_imports(rev: str) -> tuple[dict[str, set[str]], set[str]]:
    """Each module of ``rev``'s recipes folder with the sibling modules it names, and the modules
    that stunt-gen files outside them name, :data:`REGISTRIES` aside."""
    texts: dict[str, str] = {}
    borrowed: set[str] = set()
    outside: list[tuple[str, str]] = []
    for path in _paths("ls-tree", "-r", "-z", "--name-only", rev, "--", STUNT_GEN_SRC):
        if path in REGISTRIES:
            continue
        inside = path.startswith(RECIPES)
        module = path[len(RECIPES) :].split("/")[0].removesuffix(".rs") if inside else "mod"
        text = _git("show", f"{rev}:{path}")
        if module == "mod":
            outside.append((path, text))
        else:
            texts[module] = texts.get(module, "") + text
    modules = set(texts)
    imports = {
        module: _named(text, "crate|recipes|super", modules - {module})
        for module, text in texts.items()
    }
    for path, text in outside:
        # ``super`` is the crate root in a top-level module; deeper, ``super::super`` reaches it.
        top = "/" not in path.removeprefix(STUNT_GEN_SRC).removesuffix("/mod.rs")
        borrowed |= _named(text, f"crate|recipes|{'super' if top else 'super::super'}", modules)
    return imports, borrowed


def read_edits(changed: list[str], rev: str, recipes: set[str]) -> Edits:
    """What ``changed`` can reach, ``recipes`` naming the recipes either revision's rows call."""
    imports, borrowed = _recipe_imports(rev)
    own: dict[str, bool] = {}
    shared = False
    for path in changed:
        if not path.startswith(STUNT_GEN_SRC):
            continue
        module = path[len(RECIPES) :].split("/")[0].removesuffix(".rs")
        if not path.startswith(RECIPES) or module not in recipes:
            shared = True
            continue
        own[module] = False
        reached, todo = {module}, [module]
        while todo:
            target = todo.pop()
            for importer, targets in imports.items():
                if target in targets and importer not in reached:
                    reached.add(importer)
                    todo.append(importer)
                    own.setdefault(importer, True)
    return Edits(
        assets=frozenset(p[len(ASSETS) :] for p in changed if p.startswith(ASSETS)),
        recipes=own,
        shared=shared or not borrowed.isdisjoint(own),
        generator=any(p.startswith(GENERATOR_CODE) for p in changed),
    )


def _model_names(winner: Winner, row: dict[str, Any]) -> list[str]:
    """The models the winning table row can draw: every one of a ``split`` row."""
    return list(row.get("models", [])) if row.get("split") else [winner.model]


def _asset_reasons(new: Snapshot, winner: Winner, row: dict[str, Any], edits: Edits) -> list[bool]:
    """One entry per way a changed asset reaches the winner, ``True`` when only by its folder."""
    files: set[str] = set()
    for model in _model_names(winner, row):
        if model.startswith("composite:"):
            composite = new.composites.get((winner.pack, model.removeprefix("composite:")), {})
            files.update(p["model"] for p in composite.get("placements", []))
        else:
            files.add(model)
    named = files | {row.get("texture")}
    folders = {PurePosixPath(model).parent for model in files}
    found: list[bool] = []
    for path in edits.assets:
        changed = PurePosixPath(path)
        folder = changed.parent
        if path in named:
            found.append(False)
        elif changed.suffix.lower() not in MODEL_OR_NOTE and (
            folder in folders or (folder.name == "Textures" and folder.parent in folders)
        ):
            found.append(True)
    return found


def _composites(snap: Snapshot, pack: str, models: list[str]) -> list[dict[str, Any] | None]:
    """The composite rows ``models`` name in ``pack``."""
    return [
        snap.composites.get((pack, model.removeprefix("composite:")))
        for model in models
        if model.startswith("composite:")
    ]


def reasons_for(
    ident: int, old: Snapshot, new: Snapshot, moved: dict[int, Winner], edits: Edits
) -> dict[str, bool]:
    """Why ``ident`` draws differently, each reason ``True`` when it is only a conservative guess.

    ``moved`` holds ``new``'s winners under ``old``'s pack order.
    """
    reasons: dict[str, bool] = {}

    def add(reason: str, *, conservative: bool = False) -> None:
        reasons[reason] = conservative and reasons.get(reason, True)

    before, after = old.winners.get(ident), new.winners.get(ident)
    if before != after:
        add(WINNER)
    if before is None or after is None:
        return reasons
    key = (after.pack, ident)
    row = new.rows.get(key, {}) if after.from_table else {}
    if old.by_id[ident] != new.by_id[ident]:
        add(ROW)
    if after.from_table and before.pack == after.pack:
        models = _model_names(after, row)
        if old.rows.get(key, {}) != row or _composites(old, after.pack, models) != _composites(
            new, after.pack, models
        ):
            add(ROW)
    if after.from_table and old.pack_tables.get(after.pack) != new.pack_tables.get(after.pack):
        add(PACK, conservative=True)
    if old.anchors != new.anchors or (old.order != new.order and moved[ident] != after):
        add(SHARED, conservative=True)
    if after.model.startswith("recipe:"):
        recipe = after.model.removeprefix("recipe:")
        if recipe in edits.recipes:
            add(SOURCE, conservative=edits.recipes[recipe])
        if edits.shared:
            add(SHARED, conservative=True)
    elif after.from_table:
        for by_folder in _asset_reasons(new, after, row, edits):
            add(SOURCE, conservative=by_folder)
    if edits.generator and (after.pack == prop_sheet.GENERATED or row.get("split")):
        add(SOURCE, conservative=True)
    if (
        after.pack == prop_sheet.GENERATED
        and after.model.startswith("letter:")
        and (
            old.letters_dir != new.letters_dir
            or any(path.startswith(f"{new.letters_dir}/") for path in edits.assets)
        )
    ):
        add(SOURCE, conservative=True)
    return reasons


def _increment(
    since: str, at: str, work: Path
) -> tuple[Snapshot, dict[int, dict[str, bool]], list[str]]:
    """``at``'s snapshot, the reasons of each id that changed since ``since``, and the changed
    paths no reason fully covers."""
    require_ancestor(since, at)
    if not _git("ls-tree", "-d", "--name-only", since, "data/open/packs"):
        raise AuditError(
            f"{since} has no data/open/packs/, so no increment can be computed from it; use --all"
        )
    old = load_snapshot(since, work / "since")
    new = load_snapshot(at, work / "at")
    changed = _paths("diff", "--name-only", "--no-renames", "-z", since, at)
    recipes = {
        row["recipe"] for snap in (old, new) for row in snap.rows.values() if "recipe" in row
    }
    edits = read_edits(changed, at, recipes)
    moved = new.winners
    if old.order != new.order:
        present = tuple(
            name
            for name in old.order
            if name == prop_sheet.GENERATED or pack_files(new.open_dir / "packs", name)
        )
        moved = winners_of(new.open_dir, present)
    found = {
        ident: reasons
        for ident in sorted(old.winners.keys() | new.winners.keys())
        if (reasons := reasons_for(ident, old, new, moved, edits))
    }
    outside = [
        path
        for path in changed
        if path.startswith(OUT_OF_SCOPE) and not path.startswith(GENERATOR_ONLY)
    ]
    return new, found, sorted(outside)


def _hex(ident: int) -> str:
    """The prop id as the open-model tables spell it."""
    return f"0x{ident:04X}"


def select(since: str | None, at: str, *, pack_drawn: bool) -> dict[str, Any]:
    """The manifest of the increment from ``since`` to ``at``; every mapped id when ``since``
    is ``None``; with ``pack_drawn``, ids no table pack draws are set aside as ``carried``."""
    at = resolve(at)
    since = resolve(since) if since is not None else None
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        if since is None:
            new = load_snapshot(at, work / "at")
            found = {ident: {FULL: False} for ident in sorted(new.winners)}
            outside: list[str] = []
        else:
            new, found, outside = _increment(since, at, work)
    selected: dict[int, dict[str, bool]] = {}
    triage: dict[str, list[str]] = {}
    carried: list[str] = []
    for ident, reasons in found.items():
        winner = new.winners.get(ident)
        if winner is None or (winner.pack == BOX and since is not None):
            triage[_hex(ident)] = sorted(reasons)
        elif pack_drawn and not winner.from_table:
            carried.append(_hex(ident))
        else:
            selected[ident] = reasons
    return {
        "since": since,
        "at": at,
        "tool": resolve("HEAD"),
        "selected": {_hex(i): sorted(reasons) for i, reasons in selected.items()},
        "conservative": Counter(
            reason for reasons in selected.values() for reason, guess in reasons.items() if guess
        ),
        "by_pack": Counter(new.winners[i].pack for i in selected),
        "triage": triage,
        "carried": carried,
        "unchanged": [_hex(i) for i in sorted(new.winners) if i not in found],
        "out_of_scope": outside,
    }


def _write_manifest(path: Path, manifest: dict[str, Any]) -> None:
    """Writes ``manifest`` to ``path`` as JSON."""
    path.write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8")


def _select_command(args: argparse.Namespace) -> int:
    """Writes ``--out``'s manifest and prints its counts."""
    if (args.out / "coordinator").exists():
        raise AuditError(f"{args.out} already holds drawn batches; pick a new --out")
    manifest = select(args.since, args.at, pack_drawn=args.pack_drawn)
    args.out.mkdir(parents=True, exist_ok=True)
    path = args.out / "manifest.json"
    _write_manifest(path, manifest)
    by_pack = ", ".join(f"{count} {pack}" for pack, count in manifest["by_pack"].most_common())
    print(f"{len(manifest['selected'])} ids selected ({by_pack or 'none'})")
    for reason, count in manifest["conservative"].most_common():
        print(f"{count} of them by a conservative {reason!r}")
    print(
        f"{len(manifest['triage'])} for triage (removed, or drawn only as their box), "
        f"{len(manifest['carried'])} carried, "
        f"{len(manifest['out_of_scope'])} changed paths out of scope -> {path}"
    )
    return 0


def _require_checkout(at: str) -> None:
    """Refuses unless the checkout draws exactly ``at``."""
    head = resolve("HEAD")
    if head != at:
        raise AuditError(f"HEAD is {head}, not the manifest's {at}")
    if dirty := _git("status", "--porcelain", "--untracked-files=no"):
        raise AuditError(f"the working tree has changes:\n{dirty}")
    extra = _paths(
        "ls-files", "-z", "--others", "--exclude-standard", "--", "data/open", "assets/packs",
        "crates",
    )  # fmt: skip
    if extra:
        raise AuditError("untracked files the binary would read: " + ", ".join(extra))


def _batches(manifest: dict[str, Any], size: int | None, seed: int | None) -> dict[str, Any]:
    """The manifest's recorded batches, planned from ``size`` and ``seed`` when it has none."""
    plan: dict[str, Any] | None = manifest.get("draw")
    if plan is not None:
        if size not in (None, plan["batch_size"]) or seed not in (None, plan["seed"]):
            raise AuditError(
                f"the manifest records batches of {plan['batch_size']} with seed {plan['seed']}; "
                "rerun without other --batch or --seed values"
            )
        return plan
    size = size or BATCH
    ids = sorted(manifest["selected"])
    batches = [
        {
            "batch": number + 1,
            "seed": random.SystemRandom().randrange(2**32) if seed is None else seed + number,
            "ids": ids[start : start + size],
        }
        for number, start in enumerate(range(0, len(ids), size))
    ]
    return {"batch_size": size, "seed": seed, "batches": batches}


def _draw_command(args: argparse.Namespace) -> int:
    """Draws every batch with no key yet, then copies each batch's blind sheets to ``grader/``."""
    manifest: dict[str, Any] = json.loads(args.manifest.read_text(encoding="utf-8"))
    _require_checkout(manifest["at"])
    if not manifest["selected"]:
        print("no ids selected; nothing to draw")
        return 0
    manifest["draw"] = _batches(manifest, args.batch, args.seed)
    _write_manifest(args.manifest, manifest)
    out = args.manifest.resolve().parent
    built = False
    for batch in manifest["draw"]["batches"]:
        name = f"batch-{batch['batch']:02d}"
        coordinator = out / "coordinator" / name
        # blind-sheet writes the key last, so a batch with one is finished.
        if not (coordinator / "key.csv").is_file():
            argv = [
                "draw",
                "--ids",
                ",".join(batch["ids"]),
                "--rows",
                str(ROWS),
                "--tile",
                str(TILE),
                "--seed",
                str(batch["seed"]),
                "--out",
                str(coordinator),
            ]
            for option, value in (("--archive", args.archive), ("--sidata", args.sidata)):
                if value is not None:
                    argv += [option, str(value.resolve())]
            if built:
                argv.append("--no-build")
            code: int = blind_sheet.main(argv)
            if code != 0:
                return code
            built = True
        grader = out / "grader" / name
        shutil.rmtree(grader, ignore_errors=True)
        grader.mkdir(parents=True)
        for sheet in sorted(coordinator.glob("blind-*.png")):
            shutil.copy2(sheet, grader / sheet.name)
        print(f"{name}: {len(batch['ids'])} ids -> {grader}")
    return 0


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    """The parsed ``select`` or ``draw`` command line."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    commands = parser.add_subparsers(dest="command", required=True)

    choose = commands.add_parser("select", help="list the ids to regrade")
    baseline = choose.add_mutually_exclusive_group(required=True)
    baseline.add_argument("--since", help="the last audited commit")
    baseline.add_argument("--all", action="store_true", help="every mapped id: a new baseline")
    choose.add_argument("--at", default="HEAD", help="the revision audited (default: HEAD)")
    choose.add_argument("--out", type=Path, required=True, help="folder for manifest.json")
    choose.add_argument(
        "--pack-drawn",
        action="store_true",
        help="select only ids a table pack draws; generated and box ids keep their grades",
    )

    draw = commands.add_parser("draw", help="draw the manifest's blind sheets")
    draw.add_argument("manifest", type=Path, help="the manifest.json written by select")
    draw.add_argument("--batch", type=int, default=None, help=f"ids per batch (default: {BATCH})")
    draw.add_argument("--seed", type=int, default=None, help="first batch's seed (default: random)")
    draw.add_argument("--archive", type=Path, default=None, help="archive holding the shapes")
    draw.add_argument("--sidata", type=Path, default=None, help="folder holding ANCHORPT.DAT")

    args = parser.parse_args(argv)
    if args.command == "draw" and args.batch is not None and args.batch < 1:
        parser.error("--batch must be at least 1")
    return args


def main(argv: list[str] | None = None) -> int:
    """Selects or draws the increment, returning the process exit code."""
    args = parse_args(argv)
    command = _select_command if args.command == "select" else _draw_command
    try:
        return command(args)
    except (AuditError, KeyError, OSError, TypeError, ValueError) as err:
        print(f"open_model_audit: {err}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
