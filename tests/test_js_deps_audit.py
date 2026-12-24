"""The JavaScript installs are locked and audited (#2600).

CI audits the research site's `bun.lock` and the glTF validator's npm lockfile at high severity
or above, the Pages workflow installs Playwright with `npm ci` from the committed lockfile, and
the `glb-check` task installs its validator itself. The workflows are read as text, as
`tests/test_ci_scope.py` reads them; the manifests and lockfiles as JSON.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python" / "scripts"))

import glb_check  # noqa: E402

CI = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
PAGES = (ROOT / ".github" / "workflows" / "pages.yml").read_text(encoding="utf-8")


def _job(workflow: str, name: str) -> str:
    """The block of job *name*: its key line through the line before the next job's key."""
    jobs = workflow[workflow.index("\njobs:\n") :]
    start = re.search(rf"^  {re.escape(name)}:\n", jobs, re.MULTILINE)
    assert start is not None, f"no job {name!r}"
    following = re.search(r"^  [\w-]+:\n", jobs[start.end() :], re.MULTILINE)
    end = start.end() + following.start() if following else len(jobs)
    return jobs[start.start() : end]


def _json(relative: str) -> dict[str, Any]:
    data: dict[str, Any] = json.loads((ROOT / relative).read_text(encoding="utf-8"))
    return data


def test_the_deny_job_audits_site_and_validator_at_high_or_above() -> None:
    deny = _job(CI, "deny")
    assert "install_args: bun rust" in deny
    assert "mise exec -- bun audit --cwd site --audit-level=high" in deny
    assert "working-directory: tools/glb-check" in deny
    assert "npm audit --audit-level=high --package-lock-only" in deny
    assert "continue-on-error" not in deny, "both audits fail the job"


def test_pages_installs_playwright_locked_from_the_committed_pair() -> None:
    assert "npm install" not in PAGES, "no floating registry install remains"
    assert "playwright@1.63.0" not in PAGES
    assert "npm ci --prefix tools/open-model-budget" in PAGES
    assert "tools/open-model-budget/node_modules/.bin/playwright" in PAGES


def test_the_browser_package_pair_is_committed_and_pinned() -> None:
    manifest = _json("tools/open-model-budget/package.json")
    lock = _json("tools/open-model-budget/package-lock.json")
    assert lock["name"] == manifest["name"]
    assert lock["packages"][""]["dependencies"] == manifest["dependencies"]
    version = manifest["dependencies"]["playwright"]
    assert re.fullmatch(r"\d+\.\d+\.\d+", version), version
    assert lock["packages"]["node_modules/playwright"]["version"] == version
    assert lock["packages"]["node_modules/playwright-core"]["version"] == version


def test_the_validator_lockfile_matches_its_manifest() -> None:
    manifest = _json("tools/glb-check/package.json")
    lock = _json("tools/glb-check/package-lock.json")
    assert lock["name"] == manifest["name"]
    assert lock["packages"][""]["dependencies"] == manifest["dependencies"]
    assert (
        lock["packages"]["node_modules/gltf-validator"]["version"]
        == manifest["dependencies"]["gltf-validator"]
    )


def test_glb_check_installs_a_missing_validator_with_npm_ci(
    tmp_path: Path, monkeypatch: Any
) -> None:
    calls: list[list[str]] = []

    def fake_run(argv: list[str], *, capture: bool = False) -> subprocess.CompletedProcess[str]:
        calls.append(argv)
        if argv[:2] == ["/usr/bin/npm", "ci"]:
            assert not capture, "the install streams its output"
            (tmp_path / "node_modules" / "gltf-validator").mkdir(parents=True, exist_ok=True)
        return subprocess.CompletedProcess(
            argv,
            0,
            '{"numErrors": 0, "numWarnings": 0, "numInfos": 0, "numHints": 0}',
            "",
        )

    monkeypatch.setattr(glb_check, "TOOL_DIR", tmp_path)
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(glb_check, "_run", fake_run)
    out = tmp_path / "x.validation.json"
    assert glb_check.validate(tmp_path / "x.glb", out) == 0
    assert calls[0] == ["/usr/bin/npm", "ci", "--prefix", str(tmp_path)]
    assert calls[1][0] == "/usr/bin/node"
    assert out.is_file()


def test_glb_check_reports_a_failed_npm_ci(tmp_path: Path, monkeypatch: Any) -> None:
    def fake_run(argv: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        return subprocess.CompletedProcess(argv, 1, "", "npm ERR!")

    monkeypatch.setattr(glb_check, "TOOL_DIR", tmp_path)
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(glb_check, "_run", fake_run)
    assert glb_check.validate(tmp_path / "x.glb", tmp_path / "x.validation.json") == 2
