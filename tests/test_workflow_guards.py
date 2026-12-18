"""Secret-bearing workflows keep their secrets to `main` (defense-in-depth).

`workflow_dispatch` can select a branch, and a run on a branch checks out that branch's code.
The R2 staging steps, the pace token, the `check-films` job and the project-sync PAT job
therefore require `github.ref == 'refs/heads/main'`. For the R2 credentials that guard is
defense-in-depth only: the `stage` job's `r2-staging` protected environment, restricted to
the main branch in the repository settings, is the hard boundary, and `build` references
no R2 secret; the repository-level copies stay until cutover step 4 (#2596).
The project-sync guard remains defense-in-depth only, so its protected environment is
the hard boundary there too (#2612).
The workflows are read as text, like `tests/test_ci_scope.py`; no YAML parser is a dependency.

The CodeQL workflow is pinned the same way (#2601): a pull-request trigger to
`main` alongside the weekly schedule (no `push` trigger), a top-level
`contents: read` default, and the analyze job's own upload permissions.
"""

from __future__ import annotations

import re
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

PAGES = (REPO_ROOT / ".github" / "workflows" / "pages.yml").read_text(encoding="utf-8")
PROJECT_SYNC = (REPO_ROOT / ".github" / "workflows" / "project-sync.yml").read_text(
    encoding="utf-8"
)
CODEQL = (REPO_ROOT / ".github" / "workflows" / "codeql.yml").read_text(encoding="utf-8")
BUDGET = (REPO_ROOT / ".github" / "workflows" / "open-model-budget.yml").read_text(encoding="utf-8")

_MAIN = "github.ref == 'refs/heads/main'"


def _job(workflow: str, name: str) -> str:
    """The block of job `name`: its key line through the line before the next job's key."""
    jobs = workflow[workflow.index("\njobs:\n") :]
    start = re.search(rf"^  {re.escape(name)}:\n", jobs, re.MULTILINE)
    assert start is not None, f"no job {name!r}"
    following = re.search(r"^  [\w-]+:\n", jobs[start.end() :], re.MULTILINE)
    end = start.end() + following.start() if following else len(jobs)
    return jobs[start.start() : end]


def _job_if(block: str) -> str:
    """The job-level `if:` of a job block (indented four spaces), or an empty string."""
    found = re.search(r"^    if: (.+)$", block, re.MULTILINE)
    return found.group(1) if found else ""


def _step(block: str, marker: str) -> str:
    """The step of `block` that contains `marker`, from its `- ` line to the next step's."""
    at = block.index(marker)
    start = block.rindex("\n      - ", 0, at)
    following = block.find("\n      - ", at)
    return block[start : following if following != -1 else len(block)]


def _needs(block: str) -> str:
    """The job-level `needs:` of a job block (indented four spaces), or an empty string."""
    found = re.search(r"^    needs: (.+)$", block, re.MULTILINE)
    return found.group(1).strip() if found else ""


def _step_if(step: str) -> str:
    """The step-level `if:` (indented eight spaces), or an empty string."""
    found = re.search(r"^        if: (.+)$", step, re.MULTILINE)
    return found.group(1) if found else ""


def test_project_sync_secret_job_runs_only_on_main() -> None:
    sync = _job(PROJECT_SYNC, "sync")
    assert _job_if(sync) == _MAIN, "project-sync's secret job is guarded to main"
    assert "GH_TOKEN: ${{ secrets.PROJECT_TOKEN }}" in sync


def test_pages_r2_staging_steps_run_only_on_main() -> None:
    build = _job(PAGES, "build")
    stage = _job(PAGES, "stage")
    for name in ("Stage the PLAYONE kit", "Stage the community film scripts"):
        assert name not in build, name
        step = _step(stage, name)
        condition = _step_if(step)
        assert "github.event_name != 'pull_request'" in condition, name
        assert _MAIN in condition, name
        assert "secrets.R2_ACCOUNT_ID" in step, name


def test_pages_build_has_no_r2_secrets_and_stage_is_the_protected_boundary() -> None:
    build = _job(PAGES, "build")
    stage = _job(PAGES, "stage")
    assert "secrets.R2_" not in build, "build must stay credential-free on pull requests"
    assert "environment:" not in build, "build must not bind any environment"
    assert _job_if(stage) == f"github.event_name != 'pull_request' && {_MAIN}"
    assert re.search(r"^    environment:\n      name: r2-staging\n", stage, re.MULTILINE), (
        "stage must declare the r2-staging environment"
    )
    for secret in ("R2_ACCOUNT_ID", "R2_ACCESS_KEY_ID", "R2_SECRET_ACCESS_KEY"):
        assert f"secrets.{secret}" in stage, secret


def test_pages_artifact_flow_and_job_dependencies() -> None:
    build = _job(PAGES, "build")
    stage = _job(PAGES, "stage")
    deploy = _job(PAGES, "deploy")
    check = _job(PAGES, "check-films")
    assert "actions/upload-artifact@" in build
    assert "name: site-dist" in build, "build uploads the site-dist intermediate artifact"
    assert "actions/download-artifact@" in stage
    assert "name: site-dist" in stage, "stage downloads the site-dist intermediate artifact"
    assert _needs(stage) == "build"
    assert _needs(deploy) == "stage"
    assert _needs(check) == "deploy"


def test_pages_stage_orders_sbom_and_checksums_after_staging() -> None:
    build = _job(PAGES, "build")
    stage = _job(PAGES, "stage")
    kit = stage.index("Stage the PLAYONE kit")
    films = stage.index("Stage the community film scripts")
    sbom = stage.index("Generate the Rust SBOM")
    sums = stage.index("Write SHA256SUMS")
    attest = stage.index("Attest the SBOM and checksum manifest")
    upload = stage.index("actions/upload-pages-artifact@")
    assert kit < sbom, "SBOM generation follows the kit staging step"
    assert films < sbom, "SBOM generation follows the film staging step"
    assert sbom < sums < attest < upload, "checksums, attestation and upload follow the SBOM"
    assert "attestations: write" in stage
    assert "attestations: write" not in build
    assert "actions/upload-pages-artifact@" not in build


def test_pages_pace_token_is_main_only() -> None:
    build = _job(PAGES, "build")
    line = re.search(r"^\s*SITE_PACE_TOKEN: (.+)$", build, re.MULTILINE)
    assert line is not None, "build sets SITE_PACE_TOKEN"
    assert "github.event_name != 'pull_request'" in line.group(1)
    assert _MAIN in line.group(1)


def test_pages_check_films_job_runs_only_on_main() -> None:
    check = _job(PAGES, "check-films")
    assert _job_if(check) == _MAIN, "check-films's job is guarded to main"
    assert "secrets.R2_" not in check, "check needs no R2 credentials"
    assert "environment:" not in check, "check-films must not bind the r2-staging environment"
    assert "R2 secrets unset" not in check, "the credential-only skip probe is gone"


def _codeql_on_block() -> str:
    """The top-level `on:` block of codeql.yml, up to the next top-level key."""
    found = re.search(r"^on:\n(.*?)(?=^\w)", CODEQL, re.MULTILINE | re.DOTALL)
    assert found is not None, "codeql.yml has an on: block"
    return found.group(1)


def test_codeql_runs_on_pull_requests_and_schedule_not_push() -> None:
    on = _codeql_on_block()
    assert "  pull_request:\n    branches: [main]\n" in on
    assert "  schedule:\n    - cron: '20 19 * * 5'\n" in on
    assert not re.search(r"^  push:", on, re.MULTILINE), "no push trigger (#2601)"


def test_codeql_top_level_permissions_are_contents_read_only() -> None:
    assert CODEQL.count("\npermissions:\n") == 1, "one top-level permissions block"
    assert "\npermissions:\n  contents: read\n\njobs:\n" in CODEQL


def test_codeql_analyze_job_keeps_its_upload_permissions() -> None:
    analyze = _job(CODEQL, "analyze")
    for permission in (
        "security-events: write",
        "packages: read",
        "actions: read",
        "contents: read",
    ):
        assert f"      {permission}\n" in analyze, permission


def test_open_model_budget_compares_with_the_base_copy_and_committed_baseline() -> None:
    """#2656: the pull request only measures; the base revision's script compares against the
    committed trusted baseline, and no cache entry stands in for that baseline."""
    budget = _job(BUDGET, "budget")
    measure = _step(budget, "Measure the pull request")
    assert 'mise run open-model-budget -- --save "$RUNNER_TEMP/head-figures.json"' in measure
    assert "--gate" not in measure
    assert "--baseline" not in measure
    assert "ref: ${{ github.event.pull_request.base.sha }}" in budget
    assert "path: .trusted-base" in budget
    # The measure step ran pull request code in this workspace, so any .trusted-base it
    # left behind is removed before the trusted checkout fills that path.
    assert budget.index("Measure the pull request") < budget.index("rm -rf .trusted-base")
    assert budget.index("rm -rf .trusted-base") < budget.index("path: .trusted-base")
    compare = _step(budget, "Compare with main")
    # The script lives at python/scripts/ in the base checkout; the buggy `python scripts/`
    # path was the Errno 2 failure at 90e9cc1, after mise setup.
    assert "uv run --locked python python/scripts/open_model_budget.py --compare-head" in compare
    assert "python scripts/open_model_budget.py" not in compare
    assert "--baseline data/open/rules/baseline.json" in compare
    assert "--require-baseline" in compare
    # Bootstrap (#2656 at 90e9cc1): the base revision predates --compare-head, so the base
    # copy's own help gates the invocation and its absence fails distinctly at exit 2,
    # naming the trusted baseline, instead of an unrecognized-arguments error.
    assert "uv run --locked python python/scripts/open_model_budget.py --help" in compare
    assert compare.index("open_model_budget.py --help") < compare.index(
        "open_model_budget.py --compare-head"
    )
    assert "trusted baseline data/open/rules/baseline.json: missing on the base revision" in compare
    assert "exit 2" in compare
    assert "open-model-budget-main" not in budget, "no cache-keyed shared baseline"
    assert "Restore main's figures" not in budget
    assert "Save main's figures" not in budget


def test_codeql_matrix_languages_build_mode_none() -> None:
    analyze = _job(CODEQL, "analyze")
    assert re.findall(r"- language: (\w+)\n\s+build-mode: none", analyze) == [
        "actions",
        "python",
        "rust",
    ]
