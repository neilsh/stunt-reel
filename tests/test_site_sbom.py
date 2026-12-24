"""Tests for validating the CycloneDX SBOM cargo-sbom emits (#2611)."""

from __future__ import annotations

import json

import pytest

from stunt_reel.site_sbom import SbomError, validate


def _sbom(**overrides: object) -> str:
    document: dict[str, object] = {
        "bomFormat": "CycloneDX",
        "specVersion": "1.6",
        "version": 1,
        "components": [{"name": "serde", "version": "1.0.0"}],
        "metadata": {
            "component": {
                "name": "workspace",
                "type": "application",
                "components": [
                    {"name": "stunt-core", "version": "0.1.0"},
                    {"name": "stunt-player-wasm", "version": "0.1.0"},
                ],
            }
        },
    }
    document.update(overrides)
    return json.dumps(document)


def test_a_workspace_cyclonedx_document_passes() -> None:
    document = validate(_sbom(), ["stunt-core", "stunt-player-wasm"])
    assert document["bomFormat"] == "CycloneDX"


def test_a_missing_workspace_component_fails() -> None:
    with pytest.raises(SbomError, match="missing workspace components: stunt-open-assets"):
        validate(_sbom(), ["stunt-core", "stunt-open-assets"])


def test_a_non_cyclonedx_document_fails() -> None:
    with pytest.raises(SbomError, match="not a CycloneDX document"):
        validate(_sbom(bomFormat="SPDX"))


def test_a_document_without_components_fails() -> None:
    with pytest.raises(SbomError, match="no components"):
        validate(_sbom(components=[]))


def test_invalid_json_fails() -> None:
    with pytest.raises(SbomError, match="invalid JSON"):
        validate("not json")
