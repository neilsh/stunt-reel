"""The Rust workspace's merged CycloneDX JSON SBOM the Pages build publishes (#2611).

:func:`write_sbom` runs ``cargo-sbom`` over the workspace for one CycloneDX 1.6 JSON document,
checks that it lists every workspace package as a component, and writes it to the site root.
"""

from __future__ import annotations

import json
import subprocess
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Iterable, Sequence
    from pathlib import Path

__all__ = [
    "FORMAT",
    "SbomError",
    "generate",
    "validate",
    "workspace_packages",
    "write_sbom",
]

#: cargo-sbom's output format name for CycloneDX 1.6 JSON.
FORMAT = "cyclone_dx_json_1_6"


class SbomError(Exception):
    """cargo-sbom failed or its output is not a valid CycloneDX document for the workspace."""


def _run(argv: Sequence[str], what: str) -> str:
    """Run *argv* in the current directory and return its stdout, raising SbomError on failure."""
    result = subprocess.run(  # noqa: S603 - the argv is fixed commands the Pages build runs
        argv,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=False,
    )
    if result.returncode != 0:
        detail = result.stderr.strip() or "no diagnostic"
        raise SbomError(f"{what} exited {result.returncode}: {detail}")
    return result.stdout


def workspace_packages(project: Path) -> list[str]:
    """The package names of the Cargo workspace under *project*, from ``cargo metadata``."""
    text = _run(
        [
            "cargo",
            "metadata",
            "--no-deps",
            "--locked",
            "--format-version",
            "1",
            "--manifest-path",
            str(project / "Cargo.toml"),
        ],
        "cargo metadata",
    )
    try:
        metadata = json.loads(text)
    except json.JSONDecodeError as err:
        raise SbomError(f"cargo metadata emitted invalid JSON: {err}") from err
    return sorted(str(package["name"]) for package in metadata.get("packages", []))


def generate(project: Path, command: Sequence[str] = ("cargo-sbom",)) -> str:
    """Return cargo-sbom's CycloneDX JSON for the workspace under *project*."""
    return _run(
        [
            *command,
            "--output-format",
            FORMAT,
            "--project-directory",
            str(project),
        ],
        command[0],
    )


def _component_names(component: dict[str, Any]) -> set[str]:
    """The names of *component* and its nested components."""
    names = {str(component["name"])} if isinstance(component.get("name"), str) else set()
    nested = component.get("components", [])
    if isinstance(nested, list):
        for child in nested:
            if isinstance(child, dict):
                names |= _component_names(child)
    return names


def validate(text: str, required: Iterable[str] = ()) -> dict[str, Any]:
    """Parse *text* as CycloneDX JSON and check it is non-empty and lists every *required* name."""
    try:
        document = json.loads(text)
    except json.JSONDecodeError as err:
        raise SbomError(f"cargo-sbom emitted invalid JSON: {err}") from err
    if not isinstance(document, dict) or document.get("bomFormat") != "CycloneDX":
        raise SbomError("cargo-sbom output is not a CycloneDX document")
    components = document.get("components")
    if not isinstance(components, list) or not components:
        raise SbomError("cargo-sbom output lists no components")
    root = document.get("metadata", {}).get("component", {})
    names = _component_names(root) if isinstance(root, dict) else set()
    names |= {
        str(component["name"])
        for component in components
        if isinstance(component, dict) and isinstance(component.get("name"), str)
    }
    missing = sorted(set(required) - names)
    if missing:
        raise SbomError(f"SBOM is missing workspace components: {', '.join(missing)}")
    return document


def write_sbom(
    project: Path,
    out: Path,
    command: Sequence[str] = ("cargo-sbom",),
) -> dict[str, Any]:
    """Generate, validate and write the workspace SBOM to *out*; returns the parsed document."""
    required = workspace_packages(project)
    if not required:
        raise SbomError(f"no workspace packages found under {project}")
    text = generate(project, command)
    document = validate(text, required)
    if not text.endswith("\n"):
        text += "\n"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(text.encode("utf-8"))
    return document
