"""A new direct dependency needs its admission ledger entry in the same change (#2616).

The guard compares every first-pass manifest key against ``dependencies.toml``
in both directions. It is docs-marked, so a Rust-only gate run (which appends
the docs half) still runs it, and the Python half runs every test.
``tests/test_gate_plan.py`` holds the routing that reaches it.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS_DIR = ROOT / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import dependency_admissions as admissions  # noqa: E402

pytestmark = pytest.mark.docs

#: An admitting record a synthetic workspace can cite; a real record, so the
#: code-cited-docs check also finds it in this checkout.
ADMISSION = "docs/adr/0002-stunt-core-may-take-small-dependencies.md"
#: A dev-only admission (ADR 0010), which can never admit a runtime dependency.
DEV_ONLY = "docs/adr/0010-python-scripts-may-take-well-established-dependencies.md"
#: A dev-only admission (ADR 0058), which can never admit a Rust runtime dependency.
DEV_ONLY_RUST = (
    "docs/adr/0058-stunt-reel-is-repo-internal-tooling-that-may-take-dev-dependencies.md"
)

#: The seeded baseline: keys the ledger carried when it landed, with no admitting
#: record at the declaration site. Pinned here so a new dependency cannot take
#: the baseline exemption by adding ``baseline = true`` to the ledger alone.
BASELINE_KEYS = frozenset(
    {
        ("npm", "site/package.json", "@astrojs/markdown-remark", "runtime"),
        ("npm", "site/package.json", "@astrojs/starlight", "runtime"),
        ("npm", "site/package.json", "@types/three", "dev"),
        ("npm", "site/package.json", "astro", "runtime"),
        ("npm", "site/package.json", "astro-mermaid", "runtime"),
        ("npm", "site/package.json", "github-slugger", "runtime"),
        ("npm", "site/package.json", "katex", "runtime"),
        ("npm", "site/package.json", "lil-gui", "runtime"),
        ("npm", "site/package.json", "mermaid", "runtime"),
        ("npm", "site/package.json", "rehype-katex", "runtime"),
        ("npm", "site/package.json", "remark-math", "runtime"),
        ("npm", "site/package.json", "starlight-links-validator", "runtime"),
        ("npm", "site/package.json", "three", "runtime"),
        ("python", "pyproject.toml", "fonttools", "dev"),
        ("python", "pyproject.toml", "kaitaistruct", "dev"),
        ("python", "pyproject.toml", "mypy", "dev"),
        ("python", "pyproject.toml", "pytest", "dev"),
        ("python", "pyproject.toml", "pytest-cov", "dev"),
        ("python", "pyproject.toml", "pytest-xdist", "dev"),
        ("python", "pyproject.toml", "ruff", "dev"),
        ("python", "pyproject.toml", "shapely", "dev"),
        ("rust", "crates/stunt-cli/Cargo.toml", "clap", "runtime"),
        ("rust", "crates/stunt-cli/Cargo.toml", "flate2", "runtime"),
        ("rust", "crates/stunt-cli/Cargo.toml", "glam", "runtime"),
        ("rust", "crates/stunt-cli/Cargo.toml", "gltf", "runtime"),
        ("rust", "crates/stunt-cli/Cargo.toml", "image", "runtime"),
        ("rust", "crates/stunt-cli/Cargo.toml", "serde", "runtime"),
        ("rust", "crates/stunt-cli/Cargo.toml", "serde_json", "runtime"),
        ("rust", "crates/stunt-cli/Cargo.toml", "sha2", "runtime"),
        ("rust", "crates/stunt-cli/Cargo.toml", "toml", "runtime"),
        ("rust", "crates/stunt-cli/Cargo.toml", "winit", "runtime"),
        ("rust", "crates/stunt-core/Cargo.toml", "bytemuck", "runtime"),
        ("rust", "crates/stunt-core/Cargo.toml", "proptest", "dev"),
        ("rust", "crates/stunt-core/Cargo.toml", "serde", "runtime"),
        ("rust", "crates/stunt-core/Cargo.toml", "serde_json", "dev"),
        ("rust", "crates/stunt-core/Cargo.toml", "thiserror", "runtime"),
        ("rust", "crates/stunt-gen/Cargo.toml", "serde", "runtime"),
        ("rust", "crates/stunt-gen/Cargo.toml", "toml", "dev"),
        ("rust", "crates/stunt-gltf/Cargo.toml", "glam", "runtime"),
        ("rust", "crates/stunt-gltf/Cargo.toml", "gltf", "dev"),
        ("rust", "crates/stunt-gltf/Cargo.toml", "serde_json", "runtime"),
        ("rust", "crates/stunt-gltf/Cargo.toml", "thiserror", "runtime"),
        ("rust", "crates/stunt-parity/Cargo.toml", "schemars", "runtime"),
        ("rust", "crates/stunt-parity/Cargo.toml", "serde", "runtime"),
        ("rust", "crates/stunt-parity/Cargo.toml", "serde_json", "dev"),
        ("rust", "crates/stunt-parity/Cargo.toml", "thiserror", "runtime"),
        ("rust", "crates/stunt-plane-wasm/Cargo.toml", "serde_json", "runtime"),
        ("rust", "crates/stunt-plane-wasm/Cargo.toml", "toml", "runtime"),
        ("rust", "crates/stunt-plane-wasm/Cargo.toml", "wasm-bindgen", "runtime"),
        ("rust", "crates/stunt-player-wasm/Cargo.toml", "js-sys", "runtime"),
        ("rust", "crates/stunt-player-wasm/Cargo.toml", "thiserror", "runtime"),
        ("rust", "crates/stunt-player-wasm/Cargo.toml", "wasm-bindgen", "runtime"),
        ("rust", "crates/stunt-player-wasm/Cargo.toml", "wasm-bindgen-futures", "runtime"),
        ("rust", "crates/stunt-player-wasm/Cargo.toml", "web-sys", "runtime"),
        ("rust", "crates/stunt-player-wasm/Cargo.toml", "wgpu", "runtime"),
        ("rust", "crates/stunt-player-wasm/Cargo.toml", "zip", "dev"),
        ("rust", "crates/stunt-player/Cargo.toml", "glam", "runtime"),
        ("rust", "crates/stunt-render/Cargo.toml", "bytemuck", "runtime"),
        ("rust", "crates/stunt-render/Cargo.toml", "glam", "runtime"),
        ("rust", "crates/stunt-render/Cargo.toml", "naga", "dev"),
        ("rust", "crates/stunt-render/Cargo.toml", "pollster", "runtime"),
        ("rust", "crates/stunt-render/Cargo.toml", "thiserror", "runtime"),
        ("rust", "crates/stunt-render/Cargo.toml", "wgpu", "runtime"),
        ("rust", "crates/stunt-scene/Cargo.toml", "flate2", "runtime"),
        ("rust", "crates/stunt-scene/Cargo.toml", "glam", "runtime"),
        ("rust", "crates/stunt-scene/Cargo.toml", "gltf", "runtime"),
        ("rust", "crates/stunt-scene/Cargo.toml", "image", "runtime"),
        ("rust", "crates/stunt-scene/Cargo.toml", "serde", "runtime"),
        ("rust", "crates/stunt-scene/Cargo.toml", "thiserror", "runtime"),
        ("rust", "crates/stunt-scene/Cargo.toml", "toml", "runtime"),
        ("rust", "crates/stunt-scene/Cargo.toml", "zip", "runtime"),
        ("rust", "crates/stunt-score/Cargo.toml", "image", "dev"),
        ("rust", "crates/stunt-score/Cargo.toml", "image-compare", "dev"),
        ("rust", "crates/stunt-score/Cargo.toml", "png", "runtime"),
        ("rust", "crates/stunt-score/Cargo.toml", "serde", "runtime"),
        ("rust", "crates/stunt-score/Cargo.toml", "serde_json", "runtime"),
        ("rust", "crates/stunt-score/Cargo.toml", "sha2", "runtime"),
        ("rust", "crates/stunt-score/Cargo.toml", "thiserror", "runtime"),
        ("rust", "crates/stunt-score/Cargo.toml", "zstd", "runtime"),
    }
)


def _write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def _workspace(tmp_path: Path) -> Path:
    """A minimal first-pass repository: two Rust crates, Python and site manifests."""
    _write(
        tmp_path / "Cargo.toml",
        '[workspace]\nresolver = "3"\nmembers = ["crates/*"]\n\n[workspace.dependencies]\n',
    )
    _write(
        tmp_path / "crates" / "aaa" / "Cargo.toml",
        '[package]\nname = "aaa"\nversion = "0.1.0"\nedition = "2024"\n',
    )
    _write(
        tmp_path / "crates" / "bbb" / "Cargo.toml",
        '[package]\nname = "bbb"\nversion = "0.1.0"\nedition = "2024"\n',
    )
    _write(
        tmp_path / "pyproject.toml",
        '[project]\nname = "demo"\nversion = "0.1.0"\ndependencies = []\n\n'
        "[dependency-groups]\ndev = []\n",
    )
    _write(tmp_path / "site" / "package.json", "{}\n")
    _write(tmp_path / ADMISSION, "# a test admission\n")
    _write(tmp_path / "dependencies.toml", "admission = []\n")
    return tmp_path


def _crate(tmp_path: Path, body: str) -> None:
    _write(
        tmp_path / "crates" / "aaa" / "Cargo.toml",
        '[package]\nname = "aaa"\nversion = "0.1.0"\nedition = "2024"\n' + body,
    )


def _ledger(tmp_path: Path, entries: list[dict[str, object]]) -> None:
    lines: list[str] = []
    for entry in entries:
        lines.append("[[admission]]")
        for field in ("ecosystem", "manifest", "name", "category", "admission", "usage"):
            lines.append(f"{field} = {json.dumps(entry[field])}")
        if entry.get("baseline"):
            lines.append("baseline = true")
        lines.append("")
    _write(tmp_path / "dependencies.toml", "\n".join(lines) or "admission = []\n")


def _entry(
    ecosystem: str,
    manifest: str,
    name: str,
    category: str,
    admission: str = ADMISSION,
    baseline: bool = False,
) -> dict[str, object]:
    return {
        "ecosystem": ecosystem,
        "manifest": manifest,
        "name": name,
        "category": category,
        "admission": admission,
        "usage": "the test job",
        "baseline": baseline,
    }


def _problems(tmp_path: Path) -> list[str]:
    return admissions.problems_for(tmp_path, frozenset())


def test_a_direct_addition_without_a_ledger_entry_fails(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _crate(tmp_path, '\n[dependencies]\nleftpad = "1"\n')

    problems = _problems(tmp_path)

    assert len(problems) == 1
    assert "rust crates/aaa/Cargo.toml leftpad runtime" in problems[0]
    assert "no entry in dependencies.toml" in problems[0]
    assert "admitting ADR" in problems[0]


def test_the_same_addition_with_a_valid_entry_passes(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _crate(tmp_path, '\n[dependencies]\nleftpad = "1"\n')
    _ledger(
        tmp_path,
        [_entry("rust", "crates/aaa/Cargo.toml", "leftpad", "runtime")],
    )

    assert _problems(tmp_path) == []


def test_a_baseline_entry_for_a_new_runtime_dependency_fails(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _crate(tmp_path, '\n[dependencies]\nleftpad = "1"\n')
    _ledger(
        tmp_path,
        [
            _entry(
                "rust",
                "crates/aaa/Cargo.toml",
                "leftpad",
                "runtime",
                admission="baseline",
                baseline=True,
            )
        ],
    )

    problems = _problems(tmp_path)

    assert any("seeded baseline" in problem for problem in problems)


def test_a_dev_only_admission_for_a_new_runtime_dependency_fails(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _write(tmp_path / DEV_ONLY, "# a dev-only admission\n")
    _write(
        tmp_path / "pyproject.toml",
        '[project]\nname = "demo"\nversion = "0.1.0"\ndependencies = ["requests>=2"]\n\n'
        "[dependency-groups]\ndev = []\n",
    )
    _ledger(
        tmp_path,
        [_entry("python", "pyproject.toml", "requests", "runtime", admission=DEV_ONLY)],
    )

    problems = _problems(tmp_path)

    assert any("dev-group" in problem for problem in problems)


def test_a_dev_only_admission_for_a_new_rust_runtime_dependency_fails(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _write(tmp_path / DEV_ONLY_RUST, "# a dev-only admission\n")
    _crate(tmp_path, '\n[dependencies]\nleftpad = "1"\n')
    _ledger(
        tmp_path,
        [_entry("rust", "crates/aaa/Cargo.toml", "leftpad", "runtime", admission=DEV_ONLY_RUST)],
    )

    problems = _problems(tmp_path)

    assert any("dev-group" in problem for problem in problems)


def test_a_renamed_rust_dependency_keys_on_its_real_name(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _crate(tmp_path, '\n[dependencies]\nalias = { package = "real-name", version = "1" }\n')

    assert ("rust", "crates/aaa/Cargo.toml", "real-name", "runtime") in admissions.manifest_keys(
        tmp_path
    )
    _ledger(tmp_path, [_entry("rust", "crates/aaa/Cargo.toml", "real-name", "runtime")])
    assert _problems(tmp_path) == []


def test_a_target_specific_rust_dependency_is_seen(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _crate(
        tmp_path,
        "\n[target.'cfg(windows)'.dependencies]\nwinthing = \"1\"\n",
    )

    assert ("rust", "crates/aaa/Cargo.toml", "winthing", "runtime") in admissions.manifest_keys(
        tmp_path
    )


def test_a_workspace_dependency_is_charged_to_the_consuming_crate(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _write(
        tmp_path / "Cargo.toml",
        '[workspace]\nresolver = "3"\nmembers = ["crates/*"]\n\n'
        '[workspace.dependencies]\nshareddep = "1"\n',
    )
    _crate(tmp_path, "\n[dependencies]\nshareddep.workspace = true\n")

    assert ("rust", "crates/aaa/Cargo.toml", "shareddep", "runtime") in admissions.manifest_keys(
        tmp_path
    )
    _ledger(tmp_path, [_entry("rust", "crates/aaa/Cargo.toml", "shareddep", "runtime")])
    assert _problems(tmp_path) == []


def test_a_path_only_internal_crate_gets_no_entry(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _crate(tmp_path, '\n[dependencies]\nbbb = { path = "../bbb" }\n')

    assert admissions.manifest_keys(tmp_path) == set()
    assert _problems(tmp_path) == []


def test_a_python_group_addition_is_seen_under_its_group_name(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _write(
        tmp_path / "pyproject.toml",
        '[project]\nname = "demo"\nversion = "0.1.0"\ndependencies = []\n\n'
        '[dependency-groups]\ndev = ["Some_Pkg[extra]>=1"]\n',
    )

    assert ("python", "pyproject.toml", "some-pkg", "dev") in admissions.manifest_keys(tmp_path)
    assert any("some-pkg" in problem for problem in _problems(tmp_path))
    _ledger(tmp_path, [_entry("python", "pyproject.toml", "some-pkg", "dev")])
    assert _problems(tmp_path) == []


def test_a_site_npm_addition_is_seen_and_an_override_is_not(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _write(
        tmp_path / "site" / "package.json",
        json.dumps(
            {
                "dependencies": {"newpkg": "1.0.0"},
                "devDependencies": {"newtool": "1.0.0"},
                "overrides": {"pinned": "1.0.0"},
            }
        ),
    )

    keys = admissions.manifest_keys(tmp_path)

    assert ("npm", "site/package.json", "newpkg", "runtime") in keys
    assert ("npm", "site/package.json", "newtool", "dev") in keys
    assert not any(name == "pinned" for _eco, _man, name, _cat in keys)


def test_a_stale_ledger_entry_fails(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _ledger(tmp_path, [_entry("rust", "crates/aaa/Cargo.toml", "ghost", "runtime")])

    problems = _problems(tmp_path)

    assert len(problems) == 1
    assert "ghost" in problems[0]
    assert "stale" in problems[0]


def test_a_version_bump_and_lockfile_churn_pass_without_a_ledger_change(tmp_path: Path) -> None:
    _workspace(tmp_path)
    _crate(tmp_path, '\n[dependencies]\nleftpad = "1"\n')
    _ledger(tmp_path, [_entry("rust", "crates/aaa/Cargo.toml", "leftpad", "runtime")])
    assert _problems(tmp_path) == []

    _crate(tmp_path, '\n[dependencies]\nleftpad = "2"\n')
    _write(tmp_path / "Cargo.lock", 'version = 4\nname = "leftpad"\n')
    _write(tmp_path / "uv.lock", "version = 1\n")

    assert _problems(tmp_path) == []


def test_the_live_repository_matches_its_ledger() -> None:
    """The seeded ledger matches today's manifests exactly, in both directions."""
    assert (ROOT / "crates").is_dir()
    member_manifests = sorted((ROOT / "crates").glob("*/Cargo.toml"))
    assert member_manifests, "the live workspace members are under crates/"

    assert admissions.problems_for(ROOT, BASELINE_KEYS) == []


def test_the_baseline_set_is_pinned() -> None:
    """Every baseline entry in the live ledger is in the seeded set, and vice versa."""
    baseline = {entry.key for entry in admissions.ledger_entries(ROOT) if entry.baseline}
    assert baseline == BASELINE_KEYS
