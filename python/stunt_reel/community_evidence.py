"""Provenance pins and the community-evidence sidecar (#2624).

The pins are read from the measured checkout, never hardcoded: the lavapipe adapter from
``research/parity/expected/lavapipe.toml`` through :mod:`stunt_reel.references`, and the Mesa
package version from ``LAVAPIPE_VERSION`` in ``.claude/cloud-setup.sh``. A sidecar in a batch
report directory records where a score was measured, so ``collect`` in
``python/scripts/community_parity.py`` can tell a current score from a stale one.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import shlex
import subprocess
import tempfile
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

from stunt_reel import parity_layout, references
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.hashing import file_sha256
from stunt_reel.parity_pipeline import LAVAPIPE_DRIVER_COMMAND

if TYPE_CHECKING:
    from collections.abc import Mapping

__all__ = [
    "CAPTURE_PIN_FILE",
    "COMMUNITY_EVIDENCE_FILE",
    "PIN_FILES",
    "CommunityEvidenceError",
    "EvidenceKeys",
    "clean_pin_files",
    "evidence_keys",
    "installed_mesa_package_version",
    "measured_commit",
    "pinned_lavapipe_adapter",
    "pinned_mesa_package_version",
    "read_evidence_sidecar",
    "sibling_all_paths",
    "write_evidence_sidecar",
]

#: The pin file fetch writes into each fetched folder (``cloud_assets.PIN_FILE``).
CAPTURE_PIN_FILE = parity_layout.PIN_FILE
#: The sidecar an evidence-mode score writes beside its ``report.json``.
COMMUNITY_EVIDENCE_FILE = "community-evidence.json"
#: The pin files evidence mode and ``collect`` refuse a run over when they differ from HEAD.
PIN_FILES: tuple[str, ...] = (
    "research/parity/references.toml",
    "research/parity/expected/lavapipe.toml",
    ".claude/cloud-setup.sh",
)

#: Runs a command vector and answers its exit code and combined text output.
GitRunner = Callable[[list[str]], tuple[int, str]]
#: Runs the installed-package probe and answers its exit code and text output.
ProbeRunner = GitRunner

_MESA_ASSIGNMENT = re.compile(r"^LAVAPIPE_VERSION=(\S+)$", re.MULTILINE)

#: The archives whose keys an evidence sidecar records, by role.
CORPUS_ARCHIVE = "corpus-community-films-all"
FREEFLIGHT_ARCHIVE = "corpus-freeflight"


class CommunityEvidenceError(RuntimeError):
    """A pin or sidecar is missing, ambiguous or malformed; the message says which."""


@dataclass(frozen=True)
class EvidenceKeys:
    """The manifest keys an evidence score records: the corpus and freeflight archives and,
    per film slug, its ``captures-<slug>`` archive."""

    corpus_key: str
    freeflight_key: str
    capture_keys: Mapping[str, str]


def evidence_keys(keys: Mapping[str, str | None]) -> EvidenceKeys:
    """The :class:`EvidenceKeys` of an archive-name to key mapping.

    Raises CommunityEvidenceError when a named archive has no key.
    """
    corpus = keys.get(CORPUS_ARCHIVE)
    freeflight = keys.get(FREEFLIGHT_ARCHIVE)
    missing = [
        name
        for name, key in ((CORPUS_ARCHIVE, corpus), (FREEFLIGHT_ARCHIVE, freeflight))
        if not key
    ]
    if missing:
        raise CommunityEvidenceError(f"the manifest pins no key for {', '.join(missing)}")
    capture_keys = {
        name.removeprefix("captures-"): key
        for name, key in keys.items()
        if name.startswith("captures-") and not name.startswith("captures-video-") and key
    }
    return EvidenceKeys(corpus or "", freeflight or "", capture_keys)


def pinned_lavapipe_adapter(repo: Path = REPO_ROOT) -> str:
    """The one adapter every ``lavapipe`` expected row of *repo* names.

    Raises CommunityEvidenceError when no row exists, the rows disagree, or the rows cannot
    be read.
    """
    try:
        adapters = set()
        for film in references.reference_films(repo):
            expected = references.read_reference(repo, film).expected.get("lavapipe")
            if expected is not None:
                adapters.add(expected.adapter)
    except references.ReferenceCaptureError as err:
        raise CommunityEvidenceError(str(err)) from err
    if len(adapters) != 1:
        names = ", ".join(sorted(adapters)) or "none"
        raise CommunityEvidenceError(
            f"the lavapipe expected rows of {repo} name adapters {names}; evidence mode "
            "needs the one adapter they all name"
        )
    return adapters.pop()


def pinned_mesa_package_version(setup: Path) -> str:
    """The ``LAVAPIPE_VERSION`` *setup* assigns; exactly one assignment is required."""
    try:
        text = setup.read_text(encoding="utf-8")
    except OSError as err:
        raise CommunityEvidenceError(f"cannot read {setup}: {err}") from err
    found: list[str] = _MESA_ASSIGNMENT.findall(text)
    if len(found) != 1:
        raise CommunityEvidenceError(
            f"{setup}: LAVAPIPE_VERSION is assigned {len(found)} time(s); evidence mode "
            "needs exactly one"
        )
    return found[0]


def _run_probe(argv: list[str]) -> tuple[int, str]:
    """*argv*'s exit code and stdout; a command that cannot start answers ``(127, "")``."""
    try:
        done = subprocess.run(  # noqa: S603 - fixed argument vectors
            argv, capture_output=True, text=True, check=False
        )
    except OSError:
        return 127, ""
    return done.returncode, done.stdout


def installed_mesa_package_version(run: ProbeRunner = _run_probe) -> str | None:
    """The installed ``mesa-vulkan-drivers`` version, or ``None`` when it cannot be read."""
    code, text = run(shlex.split(LAVAPIPE_DRIVER_COMMAND))
    text = text.strip()
    return text if code == 0 and text else None


def measured_commit(repo: Path = REPO_ROOT, run: GitRunner = _run_probe) -> str | None:
    """The full ``HEAD`` commit of *repo*, or ``None`` when git cannot name it."""
    code, text = run(["git", "-C", str(repo), "rev-parse", "HEAD"])
    text = text.strip()
    return text if code == 0 and text else None


def clean_pin_files(repo: Path = REPO_ROOT, run: GitRunner = _run_probe) -> bool:
    """Whether none of :data:`PIN_FILES` differs from *repo*'s HEAD (modified, staged or
    untracked). ``False`` when git cannot report."""
    code, text = run(["git", "-C", str(repo), "status", "--porcelain", "--", *PIN_FILES])
    return code == 0 and not text.strip()


def sibling_all_paths(flm: Path) -> list[Path]:
    """The ``.ALL`` files beside *flm* with its stem, any case, sorted by name."""
    try:
        siblings = list(flm.parent.iterdir())
    except OSError:
        return []
    return sorted(
        (
            path
            for path in siblings
            if path.is_file()
            and path.suffix.lower() == ".all"
            and path.stem.lower() == flm.stem.lower()
        ),
        key=lambda path: path.name,
    )


def sibling_all_sha256(flm: Path) -> str | None:
    """The SHA-256 of *flm*'s one sibling ``.ALL``; ``None`` when there is not exactly one."""
    paths = sibling_all_paths(flm)
    if len(paths) != 1:
        return None
    return file_sha256(paths[0])


def write_evidence_sidecar(path: Path, document: Mapping[str, object]) -> None:
    """Write *document* as JSON at *path* through a temporary file in its directory."""
    text = json.dumps(document, sort_keys=True, indent=2) + "\n"
    path.parent.mkdir(parents=True, exist_ok=True)
    handle, tmp = tempfile.mkstemp(prefix=path.name + ".", dir=path.parent)
    try:
        with os.fdopen(handle, "w", encoding="utf-8", newline="\n") as out:
            out.write(text)
        Path(tmp).replace(path)
    except BaseException:
        Path(tmp).unlink(missing_ok=True)
        raise


_SIDECAR_FIELDS = (
    "schema",
    "commit",
    "crates",
    "adapter",
    "mesa_package_version",
    "corpus_key",
    "freeflight_key",
    "capture_key",
    "capture_sha256",
    "flm_sha256",
    "all_sha256",
    "report_sha256",
)


def read_evidence_sidecar(path: Path) -> dict[str, object]:
    """The sidecar at *path*, checked to hold ``schema = 1`` and every field as a string.

    Raises CommunityEvidenceError when it is absent, not JSON, or a field is missing or of
    another type.
    """
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except OSError as err:
        raise CommunityEvidenceError(f"no evidence sidecar at {path}: {err}") from err
    except ValueError as err:
        raise CommunityEvidenceError(f"{path} is not JSON: {err}") from err
    if not isinstance(document, dict):
        raise CommunityEvidenceError(f"{path} is not a JSON object")
    if document.get("schema") != 1:
        raise CommunityEvidenceError(f"{path} does not hold schema 1")
    for field in _SIDECAR_FIELDS[1:]:
        if not isinstance(document.get(field), str) or not document[field]:
            raise CommunityEvidenceError(f"{path} holds no usable {field}")
    return document


def report_sha256(report: Path) -> str:
    """The SHA-256 of the bytes of *report*."""
    return hashlib.sha256(report.read_bytes()).hexdigest()
